//! Unused values (RFC 698's `statement-position` and `unused-results`;
//! docs/language/builtins.md, "Unused results"), in one walk: `;` drops
//! a value, so every statement but a block's tail is dropped. A tail is
//! the block's value, and an `if`'s branches', an `orelse`'s sides', and
//! a `do { }`'s go where it goes. A tail that nothing uses must be
//! `Void`: a loop body's (every kind of loop), a generator's, whose call
//! makes the generator, an async block's, a module's, and a function
//! body's whose result type is `Void`, declared or wanted; else it's
//! "Cannot assign to Void from Int32: end it with `;`". A REPL input's
//! tail is its result, so it's used. Anything else uses a value too: an
//! initializer, an argument, an operand, an assigned or returned value, a
//! condition.
//!
//! A dropped call whose result isn't `Void`, and that doesn't return
//! `Never`, is an error unless the declaration it calls is marked
//! `@mayIgnoreResult`, or overrides one that is, or it calls through a
//! `@fun` interface whose `apply` is; `_ = f()` uses it. Operators,
//! `as` and `is`, indexing, `new`, and a getter's read, which no one
//! can mark, are calls, and so are `&&`, `||`, `??`, and a tagged
//! string, though expansion lowers them to an `if` or a block: one
//! error at the call, and none for values in the lowering. A dropped
//! name, `this` included, literal, list literal, string template, or
//! field read is an unused value, an error too; values that expansion
//! makes, as the `null` of `a?.b` or a temporary that holds an old
//! value, aren't checked. `if`, `when`, blocks, and `orelse` aren't
//! checked themselves, but the values they drop are, except the one a
//! written `;` drops from a block whose value is used: typing reports
//! that block's `Void`, one error for the one `;`.
//!
//! The mark goes on a function or method whose result isn't `Void`, or
//! on a short-form `@fun` interface, for its `apply`; anywhere else it's
//! an error, as is `@mayIgnoreResult()`.

use super::Resolved;
use super::core_members::{core_is_getter, core_may_ignore_result};
use crate::builtins::{Builtin, Function};
use crate::core::{self, BLOCK_STEP, CLASS_FUN, ROLE_GETTER, ROLE_MASK, ROLE_METHOD, class_parts};
use crate::library::{FileId, Level, Message};
use crate::scope::ScopeKind;
use crate::settle::{LoweredCall, Settle};
use crate::types::{TypeData, TypeId, UNKNOWN, VOID};
use temper_syntax::ast::Value;
use temper_syntax::tree::{NodeId, NodeKind, Span};

/// Where a node's value goes.
#[derive(Clone, Copy, PartialEq)]
enum Place {
    /// Somewhere that uses it.
    Used,
    /// As a REPL input's tail, shown if it's a value: `Void` is fine.
    Shown,
    /// Nowhere, after a `;`: it's checked (`unused-results`).
    Dropped,
    /// Nowhere, as a tail that nothing uses: it must be `Void`.
    VoidWanted,
}

/// Where a node's children's values go.
#[derive(Clone, Copy)]
enum Spread {
    /// Each child's goes to the same place.
    All(Place),
    /// A block's: the last child's goes where the block's does, and the
    /// rest are dropped.
    Block(Place),
    /// A used block's that ends in a `void`, as after a written `;`: its
    /// `Void` value is typing's error, so the value that `;` drops is
    /// taken as the block's, not reported again.
    VoidEnded,
    /// An `if`'s: the condition is used, and each branch's goes where
    /// the `if`'s does.
    If(Place),
    /// A loop's: its body's tail is unused, and its step's is dropped.
    Loop,
    /// A function's: its body's goes to the place, and the rest are used.
    Fn(NodeId, Place),
}

impl Spread {
    /// Where the child `child`, at `i` of children ending at `last`, goes.
    fn place(self, i: usize, last: usize, child: NodeId) -> Place {
        match self {
            Spread::All(place) => place,
            Spread::Block(place) if i == last => place,
            Spread::Block(_) => Place::Dropped,
            Spread::VoidEnded if i + 1 >= last => Place::Used,
            Spread::VoidEnded => Place::Dropped,
            Spread::If(place) if i != 0 => place,
            Spread::If(_) => Place::Used,
            Spread::Loop if i == 0 => Place::VoidWanted,
            Spread::Loop => Place::Dropped,
            Spread::Fn(body, place) if child == body => place,
            Spread::Fn(..) => Place::Used,
        }
    }
}

impl Settle {
    /// Reports each dropped value under the round's roots that isn't
    /// `Void` and that may not be dropped, and each unused tail that isn't
    /// `Void`, once calls are resolved, and each misplaced
    /// `@mayIgnoreResult`. A file's root is a block, whose tail nothing
    /// uses, but a REPL input's, which the REPL shows as its result.
    pub(super) fn check_unused_values(&mut self) {
        let first = self.round_files();
        let place = |i: usize| match self.lib.repl_inputs.contains(&FileId(i as u32)) {
            true => Place::Shown,
            false => Place::VoidWanted,
        };
        let files = self.lib.files.iter().enumerate().skip(first).rev();
        let mut stack: Vec<(NodeId, Place)> = files.map(|(i, f)| (f.root, place(i))).collect();
        while let Some((node, place)) = stack.pop() {
            match place {
                Place::Used | Place::Shown => {}
                Place::Dropped => self.check_dropped(node),
                Place::VoidWanted => self.check_void_tail(node),
            }
            if let Some(&at) = self.lib.may_ignore_results.get(&node) {
                self.check_mark(node, at);
            }
            let spread = self.spread(node, place);
            let children = self.lib.tree.children(node);
            let last = children.len().wrapping_sub(1);
            let placed = (children.iter().enumerate()).map(|(i, &c)| (c, spread.place(i, last, c)));
            stack.extend(placed.rev());
        }
    }

    /// Where a node's children's values go, the node's going to `place`.
    fn spread(&mut self, node: NodeId, place: Place) -> Spread {
        let tree = &self.lib.tree;
        // A lowered call's parts are its operands and what lowering made
        // of them: none is a statement.
        if self.lowered_calls.contains_key(&node) {
            return Spread::All(Place::Used);
        }
        match tree.kind(node) {
            // An assignment operator's lowering is one assignment.
            NodeKind::Block if tree.data(node) & BLOCK_STEP != 0 => Spread::Block(Place::Used),
            NodeKind::Block if place == Place::Used && self.ends_in_void(node) => Spread::VoidEnded,
            NodeKind::Block => Spread::Block(place),
            NodeKind::If => Spread::If(place),
            NodeKind::Orelse => Spread::All(place),
            NodeKind::Loop => Spread::Loop,
            NodeKind::Fn => {
                let (_, _, body) = core::fn_parts(tree, node);
                let Some(body) = body else {
                    return Spread::All(Place::Used);
                };
                let generator = !core::fn_supers(tree, node).is_empty();
                let body_place = match generator || self.recorded_result(node) == Some(VOID) {
                    true => Place::VoidWanted,
                    false => Place::Used,
                };
                Spread::Fn(body, body_place)
            }
            _ => Spread::All(Place::Used),
        }
    }

    /// Whether a block's last statement is a `void`, as a written `;`
    /// ending its statements makes.
    fn ends_in_void(&self, block: NodeId) -> bool {
        let last = self.lib.tree.children(block).last();
        last.is_some_and(|&l| matches!(self.lib.value(l), Some(Value::Void)))
    }

    /// Reports an unused tail that isn't `Void`, as Kotlin Temper reports
    /// a declared `Void` function's: "Cannot assign to Void from Int32:
    /// end it with `;`", a `@mayIgnoreResult` call's too. A block's, an
    /// `if`'s, or an `orelse`'s own value isn't checked, but its tails'
    /// are. A tail with a syntax error of its own, as a `when` arm's
    /// assignment body (`one-expression-arms`), has only that.
    fn check_void_tail(&mut self, node: NodeId) {
        let tree = &self.lib.tree;
        let passes_on = match tree.kind(node) {
            NodeKind::Block => tree.data(node) & BLOCK_STEP == 0,
            NodeKind::If | NodeKind::Orelse => true,
            _ => false,
        };
        if passes_on && !self.lowered_calls.contains_key(&node)
            || self.unused_check_skips.contains(&node)
        {
            return;
        }
        let t = self.known_type(node);
        if t == VOID || t == UNKNOWN || self.is_never_type(t) {
            return;
        }
        let span = self.lib.tree.span(node);
        if self.lib.syntax_error_at(span) {
            return;
        }
        let message = Message::CannotAssign(self.show(VOID), self.show(t), true);
        self.lib.report(Level::Error, message, span);
    }

    /// A function's result type, as typing recorded the function's type:
    /// a function literal's, without a result type, from what its place
    /// wants.
    fn recorded_result(&mut self, f: NodeId) -> Option<TypeId> {
        let t = self.known_type(f);
        let t = self.typing.types.as_fn(t)?;
        match *self.typing.types.get(t) {
            TypeData::Fn { ret, .. } => Some(ret),
            _ => None,
        }
    }

    /// Reports a dropped value that isn't a call, or a call's result
    /// that may not be dropped.
    fn check_dropped(&mut self, node: NodeId) {
        if self.unused_check_skips.contains(&node) {
            return;
        }
        let tree = &self.lib.tree;
        let unused_value = match tree.kind(node) {
            NodeKind::Block | NodeKind::If => {
                match self.lowered_calls.get(&node).copied() {
                    Some(LoweredCall::Operator(op)) => {
                        self.check_result(node, format!("`{op}`"), None)
                    }
                    Some(LoweredCall::Tag(tag)) => {
                        let what = self.source_name(tag);
                        self.check_result(node, what.unwrap_or_else(|| "the tag".into()), None)
                    }
                    None => {}
                }
                return;
            }
            NodeKind::Call => {
                let callee = tree.children(node)[0];
                match self.scopes.resolved_builtin(callee) {
                    // A getter's read is a call, but its author can't
                    // mark it.
                    Some(Builtin::Function(Function::Dot)) if self.reads_getter(node) => {
                        let what = self.source_name(node);
                        let what = what.unwrap_or_else(|| "the getter".into());
                        return self.check_result(node, what, None);
                    }
                    // A list literal, a string template, or a field's read.
                    Some(Builtin::Function(Function::List | Function::Cat | Function::Dot)) => true,
                    _ => return self.check_dropped_call(node),
                }
            }
            // A name, unless it's a temporary that expansion declared, as
            // one holding an old value; `this` is in the source.
            NodeKind::RightName => self.scopes.resolved(node).is_some_and(|s| {
                let symbol = self.scopes.symbol(s);
                !self.lib.names.is_temporary(symbol.name)
                    || self.scopes.get(symbol.owner).kind == ScopeKind::Class
            }),
            // What expansion makes, as `#null`, isn't in the source.
            NodeKind::Value => matches!(
                self.lib.value(node),
                Some(Value::Int32(_) | Value::Int64(_) | Value::Float64(_) | Value::String(_))
            ),
            _ => false,
        };
        // `void`, as an arm's `-> void`, is a `Void` value.
        if unused_value && self.known_type(node) != VOID {
            let span = self.lib.tree.span(node);
            self.lib.report(Level::Error, Message::UnusedValue, span);
        }
    }

    /// Whether a member read reads a getter, its class's or core's.
    fn reads_getter(&self, read: NodeId) -> bool {
        match self.typing.resolved.get(&read) {
            Some(&Resolved::Decl(d)) => self.lib.tree.data(d) & ROLE_MASK == ROLE_GETTER,
            Some(Resolved::Builtin(key)) => core_is_getter(key),
            _ => false,
        }
    }

    /// Reports a dropped call's result, unless it may be dropped.
    fn check_dropped_call(&mut self, call: NodeId) {
        let callee = self.lib.tree.children(call)[0];
        let builtin = self.scopes.resolved_builtin(callee);
        let Some(name) = self.called_name(call) else {
            return;
        };
        // An operator, as `+`, `is`, `[]`, or `new`, is quoted.
        let what = match builtin {
            Some(_) => format!("`{name}`"),
            None => name.clone(),
        };
        let author = match self.typing.resolved.get(&call).cloned() {
            Some(Resolved::Decl(d)) if self.may_ignore(d) => return,
            Some(Resolved::Builtin(key)) if core_may_ignore_result(&key) => return,
            // But a constructor's, as `new C()`, which isn't for marking.
            Some(Resolved::Decl(_)) if builtin == Some(Builtin::Function(Function::New)) => None,
            // A `@fun` interface's `apply`, as `p.apply()`, is the
            // interface's to mark.
            Some(Resolved::Decl(d)) => Some(self.fun_interface_of(d).unwrap_or(name)),
            Some(Resolved::Value) => match self.fun_apply(callee) {
                Some((_, apply)) if self.may_ignore(apply) => return,
                Some((interface, _)) => Some(interface),
                None => None,
            },
            _ => None,
        };
        self.check_result(call, what, author);
    }

    /// Reports `node`'s dropped result, unless it's `Void`, never
    /// returns (but maybe with null, as `Never<Void>?`), or isn't known.
    fn check_result(&mut self, node: NodeId, what: String, author: Option<String>) {
        let t = self.known_type(node);
        if t == VOID || t == UNKNOWN || self.is_never_type(t) {
            return;
        }
        let span = self.lib.tree.span(node);
        self.lib
            .report(Level::Error, Message::UnusedResult(what, author), span);
    }

    fn is_never_type(&self, t: TypeId) -> bool {
        let types = &self.typing.types;
        let non_null = match *types.get(t) {
            TypeData::Nullable(inner) => inner,
            _ => t,
        };
        matches!(types.get(non_null), TypeData::Never | TypeData::NeverOf(_))
    }

    /// Whether a function's or method's callers may drop its result: it's
    /// marked `@mayIgnoreResult`, or it's a method that overrides one
    /// that is, anywhere among its class's supertypes.
    fn may_ignore(&self, decl: NodeId) -> bool {
        if self.lib.may_ignore_results.contains_key(&decl) {
            return true;
        }
        let Some(class) = self.typing.parent(decl) else {
            return false;
        };
        let tree = &self.lib.tree;
        if tree.kind(class) != NodeKind::Class {
            return false;
        }
        let Some(key) = self.overriding_key(decl) else {
            return false;
        };
        (self.lineage(class).into_iter()).any(|a| {
            (class_parts(&self.lib.tree, a).2.iter()).any(|&m| {
                self.lib.may_ignore_results.contains_key(&m) && self.overriding_key(m) == Some(key)
            })
        })
    }

    /// The name of the `@fun` interface a method is a member of, if it is.
    fn fun_interface_of(&self, decl: NodeId) -> Option<String> {
        let class = self.typing.parent(decl)?;
        let tree = &self.lib.tree;
        let is_fun = tree.kind(class) == NodeKind::Class && tree.data(class) & CLASS_FUN != 0;
        let name = self.lib.name(*tree.children(class).first()?)?;
        is_fun.then(|| self.lib.names.get(name).to_string())
    }

    /// The `@fun` interface a callee's value is, by its name, and its
    /// `apply` method, which a call of the value calls.
    fn fun_apply(&mut self, callee: NodeId) -> Option<(String, NodeId)> {
        let t = self.known_type(callee);
        let types = &self.typing.types;
        let t = match *types.get(t) {
            TypeData::Nullable(inner) => inner,
            _ => t,
        };
        let TypeData::Class(symbol) = *types.get(types.base(t)) else {
            return None;
        };
        let interface = self.type_decl(symbol)?;
        let tree = &self.lib.tree;
        let apply = (class_parts(tree, interface).2.iter())
            .copied()
            .find(|&m| {
                let name = self.lib.name(tree.children(m)[0]);
                name.is_some_and(|n| self.lib.names.get(n) == "apply")
            })?;
        let name = self
            .lib
            .names
            .get(self.scopes.symbol(symbol).name)
            .to_string();
        Some((name, apply))
    }

    /// What a call calls, as the source names it: `f`, the member's
    /// name for `c.m()` or `c.g`, or an operator; for an instance
    /// extension or an overload, the call's name, as `twice` for
    /// `twiceInt`, not the one resolution chose.
    fn called_name(&self, call: NodeId) -> Option<String> {
        let callee = *self.lib.tree.children(call).first()?;
        match self.lib.tree.kind(callee) {
            NodeKind::Call => self.source_name(callee),
            _ => self.source_name(call).or_else(|| self.source_name(callee)),
        }
    }

    /// A name, or a member read's or method call's member name, as the
    /// source has it (`Typing::source_names`).
    fn source_name(&self, node: NodeId) -> Option<String> {
        let name = match self.dot_parts(node) {
            Some((_, key)) => self
                .typing
                .source_names
                .get(&key)
                .copied()
                .or_else(|| self.lib.symbol(key)),
            None => self
                .typing
                .source_names
                .get(&node)
                .copied()
                .or_else(|| self.lib.name(node)),
        }?;
        Some(self.lib.names.get(name).to_string())
    }

    /// Records `@mayIgnoreResult` on `marked`, the declaration that
    /// `decorated`, `@decorator target`, becomes, if `decorator` is the
    /// mark. With parentheses it's an error, but marks all the same.
    pub(crate) fn note_may_ignore_result(
        &mut self,
        decorated: NodeId,
        decorator: NodeId,
        marked: Option<NodeId>,
    ) {
        let tree = &self.lib.tree;
        let called = tree.kind(decorator) == NodeKind::Call;
        let name = match called {
            true => tree.children(decorator).first().copied(),
            false => Some(decorator),
        };
        let is_mark = (name.and_then(|n| self.lib.name(n)))
            .is_some_and(|n| self.lib.names.get(n) == "mayIgnoreResult");
        if !is_mark {
            return;
        }
        // From the `@` to the decorator's end.
        let at = Span {
            start: tree.span(decorated).start,
            end: tree.span(decorator).end,
        };
        if called {
            self.lib
                .report(Level::Error, Message::MayIgnoreResultCalled, at);
        }
        if let Some(marked) = marked {
            self.lib.may_ignore_results.insert(marked, at);
        }
    }

    /// Reports a `@mayIgnoreResult`, at `at`, on what isn't a function or
    /// method whose result isn't `Void`.
    fn check_mark(&mut self, decl: NodeId, at: Span) {
        let tree = &self.lib.tree;
        let f = (tree.kind(decl) == NodeKind::Let)
            .then(|| core::let_parts(tree, decl).2)
            .flatten()
            .filter(|&f| tree.kind(f) == NodeKind::Fn);
        let role = tree.data(decl) & ROLE_MASK;
        let fits = match f {
            Some(f) if role == 0 || role == ROLE_METHOD => self.recorded_result(f) != Some(VOID),
            _ => false,
        };
        if !fits {
            self.lib
                .report(Level::Error, Message::MayIgnoreResultMisplaced, at);
        }
    }
}
