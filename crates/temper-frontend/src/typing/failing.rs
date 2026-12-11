//! What may fail where it can't: each call that may fail, `throw`, and
//! `await` in the body of a function whose return type doesn't let it,
//! other than in an `orelse`'s body. A `for … of` body counts as part of
//! the function around it; other functions are checked on their own, if
//! they declare a return type, or, for a function literal without one, if
//! its place wants a function type, which gives it its own.
//!
//! What may fail: `throw`, a call of a function whose type `throws` (with
//! error parameters as the call solves them), and `await` of a broken
//! promise, which throws core's `BrokenPromise`. (`x as T` that fails and
//! `/` or `%` of integers by zero panic; floats' give IEEE 754's
//! infinities and NaN.) Nothing is folded first: a branch that a
//! constant condition rules out is checked like any other.
//!
//! What propagates needs a `try` ([`Settle::check_tried`]).

use crate::builtins::{Builtin, Constant, Function};
use crate::core;
use crate::library::{FailingOwner, FailingPlace, HiddenCall, Level, Library, Message};
use crate::scope::{Scopes, SymbolKind};
use crate::settle::{Fact, Settle};
use crate::types::{ERROR, STRING, TypeData, TypeId, UNKNOWN};
use temper_syntax::ast::Value;
use temper_syntax::tree::{NodeId, NodeKind};

/// An integer constant's value, as Kotlin folds it: a literal, `+`,
/// `-`, `*`, `/`, and `%` of constants, wrapping as `Int` does, and a
/// name whose `let` is set once to a constant, as a module's `let x =
/// 3;`. What makes a division one that can't fail, to typing and to
/// `to_tmpl`.
pub(crate) fn fold_int(
    lib: &Library,
    scopes: &Scopes,
    typing: &super::Typing,
    node: NodeId,
) -> Option<i64> {
    fold(lib, scopes, typing, node, 0).map(|(n, _)| n)
}

/// [`fold_int`]'s value, and whether it's an `Int64`'s.
fn fold(
    lib: &Library,
    scopes: &Scopes,
    typing: &super::Typing,
    node: NodeId,
    depth: u32,
) -> Option<(i64, bool)> {
    let tree = &lib.tree;
    if depth > 16 {
        return None;
    }
    let again = |n: NodeId| fold(lib, scopes, typing, n, depth + 1);
    match tree.kind(node) {
        NodeKind::Value => match lib.value(node)? {
            Value::Int32(n) => Some((i64::from(*n), false)),
            Value::Int64(n) => Some((*n, true)),
            _ => None,
        },
        NodeKind::RightName => {
            let symbol = scopes.symbol(scopes.resolved(node)?);
            let decl = symbol.decl?;
            let fixed = !symbol.mutable || !typing.assigned.contains(&decl);
            let local = matches!(symbol.kind, SymbolKind::Local | SymbolKind::TopLevel);
            if !(fixed && local && tree.kind(decl) == NodeKind::Let) {
                return None;
            }
            again(core::let_parts(tree, decl).2?)
        }
        NodeKind::Call => {
            let (&callee, args) = tree.children(node).split_first()?;
            let Some(Builtin::Function(f)) = scopes.resolved_builtin(callee) else {
                return None;
            };
            let values = (args.iter().map(|&a| again(a))).collect::<Option<Vec<_>>>()?;
            let (n, wide) = match (f, &values[..]) {
                (Function::Sub, &[(a, wide)]) => (a.wrapping_neg(), wide),
                (_, &[(a, x), (b, y)]) => {
                    let n = match f {
                        Function::Add => a.wrapping_add(b),
                        Function::Sub => a.wrapping_sub(b),
                        Function::Mul => a.wrapping_mul(b),
                        Function::Div | Function::Mod if b == 0 => return None,
                        Function::Div => a.wrapping_div(b),
                        Function::Mod => a.wrapping_rem(b),
                        _ => return None,
                    };
                    (n, x || y)
                }
                _ => return None,
            };
            // `Int` wraps at 32 bits.
            Some(if wide {
                (n, true)
            } else {
                (i64::from(n as i32), false)
            })
        }
        _ => None,
    }
}

/// A `Float64` constant's value, as Kotlin folds it: a literal, `-`, and
/// `+`, `-`, `*`, `/`, and `%` of constants, and a name whose `let` is
/// set once to a constant. What makes a float division, as `1.0 / 2.4`,
/// one that can't fail, so `to_tmpl` writes its value.
pub(crate) fn fold_float(
    lib: &Library,
    scopes: &Scopes,
    typing: &super::Typing,
    node: NodeId,
) -> Option<f64> {
    fold_float_at(lib, scopes, typing, node, 0)
}

fn fold_float_at(
    lib: &Library,
    scopes: &Scopes,
    typing: &super::Typing,
    node: NodeId,
    depth: u32,
) -> Option<f64> {
    let tree = &lib.tree;
    if depth > 16 {
        return None;
    }
    let again = |n: NodeId| fold_float_at(lib, scopes, typing, n, depth + 1);
    match tree.kind(node) {
        NodeKind::Value => match lib.value(node)? {
            Value::Float64(n) => Some(*n),
            _ => None,
        },
        NodeKind::RightName => {
            let symbol = scopes.symbol(scopes.resolved(node)?);
            let decl = symbol.decl?;
            let fixed = !symbol.mutable || !typing.assigned.contains(&decl);
            let local = matches!(symbol.kind, SymbolKind::Local | SymbolKind::TopLevel);
            if !(fixed && local && tree.kind(decl) == NodeKind::Let) {
                return None;
            }
            again(core::let_parts(tree, decl).2?)
        }
        NodeKind::Call => {
            let (&callee, args) = tree.children(node).split_first()?;
            let Some(Builtin::Function(f)) = scopes.resolved_builtin(callee) else {
                return None;
            };
            let values = (args.iter().map(|&a| again(a))).collect::<Option<Vec<_>>>()?;
            match (f, &values[..]) {
                (Function::Sub, &[a]) => Some(-a),
                (_, &[a, b]) => match f {
                    Function::Add => Some(a + b),
                    Function::Sub => Some(a - b),
                    Function::Mul => Some(a * b),
                    Function::Div => Some(a / b),
                    Function::Mod => Some(a % b),
                    _ => None,
                },
                _ => None,
            }
        }
        _ => None,
    }
}

/// What a function may fail with, as its result type says
/// ([`Settle::allowed_error`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Allowed {
    /// Not checked on its own: a `for … of` body, part of the function
    /// around it, or a function literal whose type isn't worked out.
    Unchecked,
    /// It can't fail.
    Nothing,
    /// It may fail with this: a declared error type, or an error
    /// parameter.
    Only(TypeId),
}

impl Settle {
    /// Reports what may fail in a function, in its parameters' defaults
    /// and its body, but its result type doesn't let it
    /// ([`Settle::allowed_error`]): any error where it can't fail,
    /// and otherwise one that isn't of its error type (notes/typing.md,
    /// "Declared errors"). A test without a result type of its own may
    /// throw any error: what its body throws is its error type.
    pub(super) fn check_errors(&mut self, f: NodeId) {
        // A test may throw any error, its body's, which fails it.
        if self.test_fns.contains(&f) {
            let fails = self.fails_in(f);
            self.check_tried(f, &fails);
            if let Some(joined) = self.join_errors(&fails) {
                // Where it's unknown, as for an undeclared type, any error.
                let types = &self.typing.types;
                let joined = match joined == ERROR || types.is_error(joined) {
                    true => joined,
                    false => ERROR,
                };
                self.typing.test_errors.insert(f, joined);
            }
            return;
        }
        match self.allowed_error(f) {
            Allowed::Unchecked => {}
            Allowed::Nothing => match self.unfailing_place(f) {
                Some(message) => {
                    if !self.fails_in(f).is_empty() {
                        let span = self.lib.tree.span(f);
                        self.lib.report(Level::Error, message, span);
                    }
                }
                None => self.check_no_errors(f),
            },
            Allowed::Only(allowed) => {
                let mut fit = Vec::new();
                for (node, fail) in self.fails_in(f) {
                    match self.misfit_error(node, fail, allowed) {
                        Some(message) => {
                            let span = self.lib.tree.span(node);
                            self.lib.report(Level::Error, message, span);
                        }
                        None => fit.push((node, fail)),
                    }
                }
                self.check_tried(f, &fit);
            }
        }
    }

    /// Reports each call or `await` in function `f` that may fail, of
    /// `fails`, what propagates out of it, without a `try` that covers
    /// it, one before it or before an expression that holds it, in `f`
    /// itself. `throw` needs none.
    fn check_tried(&mut self, f: NodeId, fails: &[(NodeId, TypeId)]) {
        for &(node, fail) in fails {
            let kind = self.lib.tree.kind(node);
            if fail == UNKNOWN || kind == NodeKind::Fail {
                continue;
            }
            let span = self.lib.tree.span(node);
            let mut at = Some(node);
            let mut tried = false;
            // A compound assignment's own read or write, which shares
            // its span, where `try` can only go around it.
            let mut assignment = None;
            while let Some(n) = at.filter(|&n| n != f) {
                tried = self.lib.tried.contains(&n);
                if tried {
                    break;
                }
                if self.lib.compound_assignments.contains(&n) && self.lib.tree.span(n) == span {
                    assignment = Some(n);
                }
                at = self.typing.parent(n);
            }
            if !tried {
                let message = match assignment {
                    Some(_) => Message::TryRequiredAssignment(
                        self.show(fail),
                        self.lib.source_snippet(span),
                    ),
                    None => Message::TryRequired(kind != NodeKind::Await, self.show(fail)),
                };
                self.lib.report(Level::Error, message, span);
            }
        }
    }

    /// Reports a `try` whose operand may fail, with every error it marks
    /// handled by an `orelse` or `catch` around it in the same function
    /// (`try-marks-propagation`), as `try f() orelse 0` or `do { try f()
    /// } orelse 0`: it marks nothing that leaves. One over nothing that
    /// may fail is fine, so a callee may stop failing without breaking
    /// its callers. A handler takes every error its operand throws, so
    /// the innermost one around the `try` takes all it marks.
    pub(super) fn check_useless_try(&mut self, tried: NodeId) {
        let Some(handler) = self.handler_around(tried) else {
            return;
        };
        let marks = (self.errors_under(tried).into_iter())
            .any(|(node, fail)| fail != UNKNOWN && self.lib.tree.kind(node) != NodeKind::Fail);
        if marks {
            // `try (x orelse y)` would do only where the `try` is the
            // handler's operand and no other handler is around it.
            let tree = &self.lib.tree;
            let wrap = tree.children(handler).first() == Some(&tried)
                && self.handler_around(handler).is_none();
            let caught = tree.data(handler) & core::ORELSE_CATCH != 0;
            let span = tree.span(tried);
            self.lib
                .report(Level::Error, Message::UselessTry(caught, wrap), span);
        }
    }

    /// The innermost `orelse` or `catch` whose operand holds `node`, in
    /// the same function: a `for … of` body is part of the function
    /// around it, but no other function is.
    fn handler_around(&self, node: NodeId) -> Option<NodeId> {
        let tree = &self.lib.tree;
        let mut at = node;
        while let Some(parent) = self.typing.parent(at) {
            match tree.kind(parent) {
                NodeKind::Orelse if tree.children(parent).first() == Some(&at) => {
                    return Some(parent);
                }
                NodeKind::Fn if tree.data(parent) & core::FN_LOOP_BODY == 0 => return None,
                _ => at = parent,
            }
        }
        None
    }

    /// Reports each place in a handler's body, or a generator's, that
    /// may fail with an error parameter, which hosts that erase it can't
    /// check, so neither a handler nor a generator's `next()`, which
    /// wraps what its body throws, can tell it from other errors: not
    /// yet (RFC 670 may let them); or with core's `Error` itself, of no
    /// known type, which they can't check either.
    pub(super) fn check_generic_errors(&mut self, fails: Vec<(NodeId, TypeId)>, generator: bool) {
        for (node, fail) in fails {
            let message = match self.typing.types.get(fail) {
                TypeData::Param(_) if generator => Message::GenericGeneratorError(self.show(fail)),
                TypeData::Param(_) => Message::GenericHandler(self.show(fail)),
                _ if fail == ERROR => Message::RootHandled(generator),
                _ => continue,
            };
            let span = self.lib.tree.span(node);
            self.lib.report(Level::Error, message, span);
        }
    }

    /// Reports what may fail in a function that can't, in its parameters'
    /// defaults and its body: "Cannot throw …". What fails with what's
    /// unknown is reported where that's worked out: a `throw` of what
    /// isn't an error, or a callee's `throws` of what isn't one.
    pub(super) fn check_no_errors(&mut self, f: NodeId) {
        let fails = self.fails_in(f);
        let owner = self.failing_owner(f);
        self.report_undeclared(&fails, &owner);
    }

    /// What a message says can't fail, for function `f`: a member Temper
    /// calls with no call written, whose body can't fail as it can't
    /// declare `throws` (`no-hidden-failures`); a class's own
    /// constructor, which runs its fields' initializers too; or a
    /// function.
    fn failing_owner(&self, f: NodeId) -> FailingOwner {
        let tree = &self.lib.tree;
        let member = self.typing.parent(f);
        let in_class = |m: NodeId| {
            self.typing
                .parent(m)
                .is_some_and(|c| tree.kind(c) == NodeKind::Class)
        };
        if let Some(hidden) = member
            .filter(|&m| in_class(m))
            .and_then(|m| self.hidden_call(m))
        {
            return FailingOwner::Hidden(hidden);
        }
        match self.constructor_class(f) {
            Some(_) => FailingOwner::Constructor,
            None => FailingOwner::Function,
        }
    }

    /// Reports each of `fails`, places that may fail where nothing may,
    /// in what `owner` says.
    fn report_undeclared(&mut self, fails: &[(NodeId, TypeId)], owner: &FailingOwner) {
        for &(node, fail) in fails {
            let message = match fail {
                UNKNOWN => continue,
                ERROR => Message::UnhandledRootError,
                _ => match self.join_passed(fail) {
                    Some(message) => message,
                    None => {
                        Message::UndeclaredError(self.place(node), self.show(fail), owner.clone())
                    }
                },
            };
            let span = self.lib.tree.span(node);
            self.lib.report(Level::Error, message, span);
        }
    }

    /// Reports what may fail in the constructor a class without one of
    /// its own implies, which can't fail: its instance fields'
    /// initializers and its header's parameters' defaults.
    pub(super) fn check_implied_constructor(&mut self, class: NodeId) {
        let tree = &self.lib.tree;
        if tree.data(class) & core::CLASS_INTERFACE != 0 || core::constructor(tree, class).is_some()
        {
            return;
        }
        let mut fails = Vec::new();
        for init in self.constructor_parts(class) {
            self.find_errors(init, &mut fails);
        }
        self.report_undeclared(&fails, &FailingOwner::ImpliedConstructor);
    }

    /// The expressions a class's constructor runs before its body: its
    /// instance fields' initializers and, for the constructor it implies
    /// where it has none of its own, its header's parameters' defaults.
    fn constructor_parts(&self, class: NodeId) -> Vec<NodeId> {
        let tree = &self.lib.tree;
        let members = core::class_parts(tree, class).2;
        let is_instance = |m: NodeId| tree.data(m) & core::MEMBER_STATIC == 0;
        (members.iter().copied())
            .filter(|&m| is_instance(m) && tree.kind(m) == NodeKind::Let)
            .filter(|&m| matches!(tree.data(m) & core::ROLE_MASK, 0 | core::ROLE_PARAM))
            .filter_map(|m| core::let_parts(tree, m).2)
            .collect()
    }

    /// How a message names a place that may fail.
    fn place(&self, node: NodeId) -> FailingPlace {
        match self.lib.tree.kind(node) {
            NodeKind::Fail => FailingPlace::Throw,
            NodeKind::Await => FailingPlace::Await,
            _ => FailingPlace::Call,
        }
    }

    /// Why an error of type `fail`, at `node`, can't pass through a
    /// function that may fail with `allowed`, if it can't.
    fn misfit_error(&mut self, node: NodeId, fail: TypeId, allowed: TypeId) -> Option<Message> {
        if fail == UNKNOWN || allowed == UNKNOWN || fail == allowed || allowed == ERROR {
            return None;
        }
        if let Some(message) = self.join_passed(fail) {
            return Some(message);
        }
        let misfit = self.typing.types.is_subtype(fail, allowed) == Some(false);
        let place = self.place(node);
        misfit.then(|| Message::ErrorMismatch(place, self.show(fail), self.show(allowed)))
    }

    /// "Cannot throw errors of several libraries …", for a join of
    /// errors, which no function may throw.
    fn join_passed(&self, fail: TypeId) -> Option<Message> {
        let TypeData::Join(roots) = self.typing.types.get(fail) else {
            return None;
        };
        let names: Vec<String> = roots.iter().map(|&r| self.show(r)).collect();
        Some(Message::JoinPassed(match &names[..] {
            [a, b] => format!("{a} and {b}"),
            [rest @ .., last] => format!("{}, and {last}", rest.join(", ")),
            [] => String::new(),
        }))
    }

    /// What may fail in a function's parameters' defaults and body, each
    /// with what it may fail with ([`Settle::error_of`]); for a
    /// constructor, in its class's instance fields' initializers too,
    /// which it runs.
    pub(super) fn fails_in(&mut self, f: NodeId) -> Vec<(NodeId, TypeId)> {
        let (params, _, body) = core::fn_parts(&self.lib.tree, f);
        let mut found = Vec::new();
        if let Some(class) = self.constructor_class(f) {
            for init in self.constructor_parts(class) {
                self.find_errors(init, &mut found);
            }
        }
        for param in params {
            if self.lib.tree.kind(param) == NodeKind::Let {
                if let Some(default) = core::let_parts(&self.lib.tree, param).2 {
                    self.find_errors(default, &mut found);
                }
            }
        }
        if let Some(body) = body {
            self.find_errors(body, &mut found);
        }
        found
    }

    /// The class whose own constructor `f` is, if it's one.
    fn constructor_class(&self, f: NodeId) -> Option<NodeId> {
        let tree = &self.lib.tree;
        let member = self.typing.parent(f)?;
        let class = self.typing.parent(member)?;
        let data = tree.data(member);
        let is_constructor = tree.kind(member) == NodeKind::Let
            && data & core::ROLE_MASK == core::ROLE_CONSTRUCTOR
            && data & core::MEMBER_STATIC == 0;
        (is_constructor && tree.kind(class) == NodeKind::Class).then_some(class)
    }

    /// What may fail in an expression and isn't handled in it, as a
    /// `catch`'s operand: each place, with what it may fail with.
    pub(super) fn errors_under(&mut self, node: NodeId) -> Vec<(NodeId, TypeId)> {
        let mut found = Vec::new();
        self.find_errors(node, &mut found);
        found
    }

    /// One type for what several places may fail with: declared
    /// errors' join, or the root where they
    /// have no closer common type; unknown if one is; `None` for none.
    pub(super) fn join_errors(&mut self, fails: &[(NodeId, TypeId)]) -> Option<TypeId> {
        let mut joined: Option<TypeId> = None;
        for &(_, fail) in fails {
            joined = Some(match joined {
                None => fail,
                Some(so_far) => self.typing.types.join_errors(so_far, fail),
            });
        }
        joined
    }

    /// Waits for the types of the expressions under `node` and of their
    /// callees, which finding what may fail there reads, unless typing's
    /// round is over.
    fn wait_for_failures(&mut self, node: NodeId, forced: bool) -> Result<(), Fact> {
        if self.typing.checking {
            return Ok(());
        }
        let exprs = super::exprs::Exprs::new(&self.lib, &self.scopes).under(node);
        for expr in exprs {
            self.expr_type(expr.node, forced)?;
            let tree = &self.lib.tree;
            if tree.kind(expr.node) == NodeKind::Call {
                let callee = tree.children(expr.node)[0];
                if self.scopes.resolved_builtin(callee).is_none() {
                    self.callee_type(callee, forced)?;
                }
            }
        }
        Ok(())
    }

    /// What a function literal without a declared result may fail with,
    /// from its body ([`Settle::fails_in`], [`Settle::join_errors`]),
    /// if anything. Before checking, it waits for the types of its body's
    /// expressions and callees, which the search reads.
    pub(super) fn literal_error(
        &mut self,
        f: NodeId,
        forced: bool,
    ) -> Result<Option<TypeId>, Fact> {
        if let Some(&fail) = self.typing.literal_errors.get(&f) {
            return Ok(fail);
        }
        if let Some(body) = core::fn_parts(&self.lib.tree, f).2 {
            self.wait_for_failures(body, forced)?;
        }
        let failures = self.fails_in(f);
        let fail = self.join_errors(&failures);
        if !forced {
            self.typing.literal_errors.insert(f, fail);
        }
        Ok(fail)
    }

    /// The error a `catch (e)` binds, the hidden `caught()` call in the
    /// `let e = caught();` that starts its block: what the `Orelse`'s
    /// body may fail with ([`Settle::join_errors`]); unknown where
    /// nothing may fail.
    pub(super) fn caught_type(&mut self, caught: NodeId, forced: bool) -> Result<TypeId, Fact> {
        let Some(body) = self.caught_from(caught) else {
            return Ok(UNKNOWN);
        };
        self.wait_for_failures(body, forced)?;
        let failures = self.errors_under(body);
        Ok(self.join_errors(&failures).unwrap_or(UNKNOWN))
    }

    /// The operand of the `Orelse` whose error a `caught()` call binds:
    /// the call is the value of the `let` that starts the `Orelse`'s
    /// fallback block.
    fn caught_from(&self, caught: NodeId) -> Option<NodeId> {
        let tree = &self.lib.tree;
        let bind = self.typing.parent(caught)?;
        let block = self.typing.parent(bind)?;
        let handler = self.typing.parent(block)?;
        let fits = tree.kind(bind) == NodeKind::Let
            && tree.kind(block) == NodeKind::Block
            && tree.children(block).first() == Some(&bind)
            && tree.kind(handler) == NodeKind::Orelse
            && tree.children(handler).get(1) == Some(&block);
        fits.then(|| tree.children(handler)[0])
    }

    /// What a function may fail with, as its result type says: its
    /// declared one's error type, or for a function literal without
    /// one, its type's ([`Settle::literal_type`]), from the function type
    /// its place wants, as Kotlin Temper types the literal, or where its
    /// place is a generic call's error parameter, from its body. A
    /// generator, as an `async` block, can't fail unless its result says
    /// `throws`; a `for … of` body isn't checked on its own.
    pub(super) fn allowed_error(&mut self, f: NodeId) -> Allowed {
        let tree = &self.lib.tree;
        if tree.data(f) & core::FN_LOOP_BODY != 0 {
            return Allowed::Unchecked;
        }
        let result = match core::fn_parts(tree, f).1 {
            Some(out_type) if !self.is_throws(out_type) => return Allowed::Nothing,
            Some(out_type) => self.eval_result(out_type),
            None => match self.wanted_fn(f, false) {
                Ok(Some(_)) => match self.literal_type(f, false) {
                    Ok(t) => match *self.typing.types.get(t) {
                        TypeData::Fn { result, .. } => result,
                        _ => return Allowed::Unchecked,
                    },
                    Err(_) => return Allowed::Unchecked,
                },
                _ => return Allowed::Unchecked,
            },
        };
        match self.typing.types.fail(result) {
            Some(fail) => Allowed::Only(fail),
            None => Allowed::Nothing,
        }
    }

    /// Checks a class or interface that extends an error type, or the
    /// root, against the rules for error types (notes/typing.md,
    /// "Declared errors"): it has no type parameters; an interface is
    /// sealed, so every interface between an error class and its root
    /// is; a class doesn't extend the root itself, which only a library's
    /// own roots, sealed interfaces, do; and it extends one error type
    /// or the root, of its own library, so each error type has one root,
    /// as backends make an error type a class under one other.
    pub(super) fn check_error_class(&mut self, class: NodeId) {
        let (name, supers, _) = core::class_parts(&self.lib.tree, class);
        let supers = supers.to_vec();
        let mut parents = Vec::new();
        for sup in supers {
            let t = self.eval_type(sup);
            match *self.typing.types.get(self.typing.types.base(t)) {
                TypeData::Class(symbol) if self.typing.types.is_error_class(symbol) => {}
                _ if t == ERROR => {}
                _ => continue,
            }
            parents.push((sup, t));
        }
        if parents.is_empty() {
            return;
        }
        let text = self.member_text(class).to_string();
        let tree = &self.lib.tree;
        let source = |n: NodeId| self.lib.source_text(self.lib.tree.span(n)).to_string();
        let mut problems = Vec::new();
        if !core::type_params(tree, class).is_empty() {
            problems.push(Message::GenericErrorType(text.clone()));
        }
        let data = tree.data(class);
        let is_interface = data & core::CLASS_INTERFACE != 0;
        if is_interface && data & core::CLASS_SEALED == 0 {
            problems.push(Message::UnsealedErrorInterface(text.clone()));
        }
        match parents[..] {
            [(a, _), (b, _), ..] => {
                problems.push(Message::TwoErrorParents(text, source(a), source(b)));
            }
            [(_, ERROR)] if !is_interface => {
                problems.push(Message::ErrorClassExtendsRoot(text));
            }
            _ => {}
        }
        let span = self.lib.tree.span(name);
        for message in problems {
            self.lib.report(Level::Error, message, span);
        }
        self.check_error_members(class);
    }

    /// Checks an error type's own `message` and `cause`, which every error
    /// has: its own message is a `String`, as a field or getter, and its
    /// cause is the runtime's, set only where it's thrown in a handler.
    fn check_error_members(&mut self, class: NodeId) {
        let text = self.member_text(class).to_string();
        let members = core::class_parts(&self.lib.tree, class).2.to_vec();
        for member in members {
            let tree = &self.lib.tree;
            let data = tree.data(member);
            if data & core::MEMBER_STATIC != 0 {
                continue;
            }
            let (_, ty, init) = core::let_parts(tree, member);
            let message = match (self.member_text(member), data & core::ROLE_MASK) {
                ("cause", _) => Message::ErrorCauseDeclared(text.clone()),
                ("message", 0 | core::ROLE_PARAM) => match ty.map(|t| self.eval_type(t)) {
                    Some(STRING) | None => continue,
                    Some(_) => Message::ErrorMessageNotString(text.clone()),
                },
                ("message", core::ROLE_GETTER) => {
                    let out_type = init.and_then(|f| core::fn_parts(&self.lib.tree, f).1);
                    match out_type.map(|t| self.eval_result(t)) {
                        Some(STRING) | None => continue,
                        Some(_) => Message::ErrorMessageNotString(text.clone()),
                    }
                }
                ("message", _) => Message::ErrorMessageNotString(text.clone()),
                _ => continue,
            };
            let span = self.lib.tree.span(member);
            self.lib.report(Level::Error, message, span);
        }
    }

    /// Reports each member of a class or interface that Temper calls with
    /// no call written ([`Settle::hidden_call`]) but that declares
    /// `throws`, which no `try` could mark (`no-hidden-failures`).
    pub(super) fn check_hidden_failures(&mut self, class: NodeId) {
        let members = core::class_parts(&self.lib.tree, class).2.to_vec();
        for member in members {
            let Some(hidden) = self.hidden_call(member) else {
                continue;
            };
            let tree = &self.lib.tree;
            let f = core::let_parts(tree, member).2;
            let out_type = f.and_then(|f| core::fn_parts(tree, f).1);
            let Some(out_type) = out_type.filter(|&t| self.is_throws(t)) else {
                continue;
            };
            let span = self.lib.tree.span(out_type);
            self.lib
                .report(Level::Error, Message::HiddenFailure(hidden), span);
        }
    }

    /// How Temper calls a class's or interface's member with no call
    /// written, if it does (`no-hidden-failures`): a getter, for a
    /// property read; a setter, for a property assignment; and a
    /// `toString` that string interpolation calls
    /// ([`Settle::is_shown_to_string`]), which hosts' own string
    /// conversions can't declare to fail.
    pub(super) fn hidden_call(&self, member: NodeId) -> Option<HiddenCall> {
        let tree = &self.lib.tree;
        let f = (core::let_parts(tree, member).2).filter(|&f| tree.kind(f) == NodeKind::Fn)?;
        let name = self.member_text(member);
        match tree.data(member) & core::ROLE_MASK {
            core::ROLE_GETTER => Some(HiddenCall::Getter(name.to_string())),
            core::ROLE_SETTER => {
                let param = core::fn_parts(tree, f)
                    .0
                    .first()
                    .map(|&p| core::let_parts(tree, p).0);
                let param = param
                    .and_then(|p| self.lib.name(p))
                    .map(|p| self.lib.names.get(p));
                Some(HiddenCall::Setter(
                    name.to_string(),
                    param.unwrap_or("value").to_string(),
                ))
            }
            _ if self.is_shown_to_string(member) => Some(HiddenCall::ToString),
            _ => None,
        }
    }

    /// Whether a class's or interface's member is a `toString` that string
    /// interpolation calls: a method, not static, named `toString`, that
    /// takes no arguments, as each of its parameters is optional.
    pub(crate) fn is_shown_to_string(&self, member: NodeId) -> bool {
        let tree = &self.lib.tree;
        let data = tree.data(member);
        let method = tree.kind(member) == NodeKind::Let
            && data & core::ROLE_MASK == core::ROLE_METHOD
            && data & core::MEMBER_STATIC == 0
            && self.member_text(member) == "toString";
        let f = (core::let_parts(tree, member).2).filter(|&f| tree.kind(f) == NodeKind::Fn);
        let optional =
            |p: &NodeId| tree.kind(*p) != NodeKind::Let || core::let_parts(tree, *p).2.is_some();
        method && f.is_none_or(|f| core::fn_parts(tree, f).0.iter().all(optional))
    }

    /// Whether a type expression is `T throws E`.
    pub(super) fn is_throws(&self, ty: NodeId) -> bool {
        self.lib.tree.kind(ty) == NodeKind::Call
            && self.lib.tree.children(ty).first().is_some_and(|&callee| {
                self.scopes.resolved_builtin(callee) == Some(Builtin::Function(Function::Throws))
            })
    }

    fn find_errors(&mut self, node: NodeId, found: &mut Vec<(NodeId, TypeId)>) {
        let tree = &self.lib.tree;
        let children = tree.children(node).to_vec();
        match (tree.kind(node), children.as_slice()) {
            (NodeKind::Fn, _) if tree.data(node) & core::FN_LOOP_BODY != 0 => {
                if let Some(body) = core::fn_parts(tree, node).2 {
                    self.find_errors(body, found);
                }
            }
            (NodeKind::Fn, _) => {}
            // What fails in the body goes to the fallback.
            (NodeKind::Orelse, [_, fallback]) => self.find_errors(*fallback, found),
            // `throw x` fails with `x`, if it's an error.
            (NodeKind::Fail, [value]) => {
                self.find_errors(*value, found);
                let t = self.known_type(*value);
                let is_error = self.typing.types.is_subtype(t, ERROR) == Some(true);
                found.push((node, if is_error { t } else { UNKNOWN }));
            }
            // `await` of a broken promise throws core's `BrokenPromise`.
            (NodeKind::Await, _) => {
                for child in children {
                    self.find_errors(child, found);
                }
                found.push((node, self.typing.types.broken_promise()));
            }
            _ => {
                // A call may fail itself, after its arguments.
                let fail = match tree.kind(node) {
                    NodeKind::Call => self.call_error(node),
                    _ => None,
                };
                for child in children {
                    self.find_errors(child, found);
                }
                found.extend(fail.map(|f| (node, f)));
            }
        }
    }

    /// Whether a call may fail, other than through its arguments.
    pub(super) fn call_fails(&mut self, call: NodeId) -> bool {
        self.call_error(call).is_some()
    }

    /// What a call may fail with, other than through its arguments.
    fn call_error(&mut self, call: NodeId) -> Option<TypeId> {
        let children = self.lib.tree.children(call).to_vec();
        let (&callee, args) = children.split_first()?;
        match self.scopes.resolved_builtin(callee) {
            // `new` of a generic class fails as the call solves the
            // class's error parameters, as a generic function's call does
            // below; of another class, as its constructor declares.
            Some(Builtin::Function(Function::New)) => match self.solve_fully(call, false) {
                Ok(Some(solved)) => {
                    let t = self.solved_sig(&solved);
                    self.fn_call_error(t, &args[1..])
                }
                _ => self.new_error(args),
            },
            // `a[i]` calls `a.get(i)`.
            Some(Builtin::Function(Function::Index)) if !args.is_empty() => {
                let t = self.known_index_callee_type(args[0]);
                self.fn_call_error(t, &args[1..])
            }
            Some(_) => None,
            // A generic function's as the call solves it, so it fails as
            // its error parameters' solutions do, its function literals'
            // from their bodies.
            None => {
                let t = match self.solve_fully(call, false) {
                    Ok(Some(solved)) => self.solved_sig(&solved),
                    _ => self.known_callee_type(callee),
                };
                self.fn_call_error(t, args)
            }
        }
    }

    /// What a call of a function of type `t` with `args` may fail with.
    fn fn_call_error(&mut self, t: TypeId, args: &[NodeId]) -> Option<TypeId> {
        let TypeData::Fn { params, result } = self.typing.types.get(t) else {
            return None;
        };
        let fail = self.typing.types.fail(*result)?;
        // Kotlin can't pick a callee for the wrong number of arguments.
        let required = params.iter().filter(|p| !p.optional).count();
        (required..=params.len())
            .contains(&args.len())
            .then_some(fail)
    }

    /// What `new C(…)` of a class that isn't generic may fail with: what
    /// `C`'s constructor says it `throws`, if it takes that many
    /// arguments. Kotlin reports it whatever the arguments are, constants
    /// too.
    fn new_error(&mut self, args: &[NodeId]) -> Option<TypeId> {
        let tree = &self.lib.tree;
        let (&made, args) = args.split_first()?;
        // `new C<T>(…)` names `C` inside the angle brackets.
        let base = match (tree.kind(made), tree.children(made)) {
            (NodeKind::Call, [angle, base, ..])
                if self.scopes.resolved_builtin(*angle)
                    == Some(Builtin::Function(Function::Angle)) =>
            {
                *base
            }
            _ => made,
        };
        let class = (self.scopes.resolved(base)).and_then(|b| self.type_decl(b))?;
        let params = core::constructor_params(tree, class);
        let optional = |p: &&NodeId| core::let_parts(tree, **p).2.is_some();
        let required = params.iter().filter(|p| !optional(p)).count();
        if !(required..=params.len()).contains(&args.len()) {
            return None;
        }
        self.constructor_error(class)
    }

    /// What a class's own constructor says it `throws`, if anything.
    pub(super) fn constructor_error(&mut self, class: NodeId) -> Option<TypeId> {
        let tree = &self.lib.tree;
        let constructor = core::constructor(tree, class)?;
        let f = core::let_parts(tree, constructor).2?;
        if tree.kind(f) != NodeKind::Fn {
            return None;
        }
        let out_type = core::fn_parts(tree, f).1.filter(|&t| self.is_throws(t))?;
        let result = self.eval_result(out_type);
        self.typing.types.fail(result)
    }

    /// `true` or `false`, written as such.
    pub(crate) fn constant_bool(&self, node: NodeId) -> Option<bool> {
        match self.lib.tree.kind(node) {
            NodeKind::Value => match self.lib.value(node)? {
                Value::Bool(b) => Some(*b),
                _ => None,
            },
            NodeKind::RightName => match self.scopes.resolved_builtin(node)? {
                Builtin::Value(Constant::True) => Some(true),
                Builtin::Value(Constant::False) => Some(false),
                _ => None,
            },
            _ => None,
        }
    }
}
