//! Unused values (RFC 698's `statement-position` and `unused-results`;
//! docs/language/builtins.md, "Unused results"): a value is dropped
//! where it's a block's statement but the last, or the last of a block
//! whose own value is dropped, as a loop's body, an `if`'s branch, an
//! `orelse`'s side, or the body of a function whose result is `Void`. A
//! file's last top-level expression is its value, as the REPL shows, so
//! it's used. Anything else uses it: an initializer, an argument, an
//! operand, an assigned or returned value, a condition.
//!
//! A dropped call whose result isn't `Void`, and that doesn't return
//! `Never`, is an error unless the declaration it calls is marked
//! `@mayIgnoreResult`, or overrides one that is, or it calls through a
//! `@fun` interface whose `apply` is; `_ = f()` uses it. Operators,
//! `as` and `is`, indexing, and `new` are calls, and so are `&&`, `||`,
//! and `??`, though expansion lowers them to an `if` or a block: one
//! error at the operator, and none for values in the lowering. A
//! dropped name, literal, list literal, string template, or member read
//! has no effect, which is an error too; values that expansion makes, as
//! the `null` of `a?.b` or a temporary that holds an old value, aren't
//! checked. `if`, `when`, blocks, and `orelse` aren't checked
//! themselves, but the values they drop are.

use super::Resolved;
use super::core_members::core_may_ignore_result;
use crate::builtins::{Builtin, Function};
use crate::core::{self, class_parts};
use crate::library::{Level, Message};
use crate::settle::Settle;
use crate::types::{TypeData, TypeId, UNKNOWN, VOID};
use temper_syntax::ast::Value;
use temper_syntax::tree::{NodeId, NodeKind};

/// Where a node's value goes.
#[derive(Clone, Copy, PartialEq)]
enum Place {
    /// Somewhere that uses it.
    Used,
    /// Nowhere: it's checked.
    Dropped,
    /// Nowhere, as a declared `Void` function's result, or an `if`'s
    /// branch there, which typing already reports ("Cannot assign to
    /// Void"), so it isn't checked again, though what it drops is.
    VoidResult,
}

impl Settle {
    /// Reports each dropped value under the round's roots that isn't
    /// `Void` and that may not be dropped, once calls are resolved.
    pub(super) fn check_unused_values(&mut self) {
        let mut stack: Vec<(NodeId, Place)> = (self.round_roots().into_iter().rev())
            .map(|r| (r, Place::Used))
            .collect();
        while let Some((node, place)) = stack.pop() {
            if place == Place::Dropped {
                self.check_dropped(node);
            }
            let children = self.lib.tree.children(node).to_vec();
            let places = self.child_places(node, place, &children);
            stack.extend(children.into_iter().zip(places).rev());
        }
    }

    /// Where each of a node's children's values goes, the node's going
    /// to `place`. A file's root is a block whose value is used, so its
    /// statements but the last are dropped.
    fn child_places(&mut self, node: NodeId, place: Place, children: &[NodeId]) -> Vec<Place> {
        let tree = &self.lib.tree;
        let last = children.len().wrapping_sub(1);
        // A lowered operator's parts are its operands and what lowering
        // made of them: none is a statement.
        if self.lowered_operators.contains_key(&node) {
            return vec![Place::Used; children.len()];
        }
        match tree.kind(node) {
            NodeKind::Block => (0..children.len())
                .map(|i| if i == last { place } else { Place::Dropped })
                .collect(),
            NodeKind::If => (0..children.len())
                .map(|i| if i == 0 { Place::Used } else { place })
                .collect(),
            NodeKind::Orelse => vec![place; children.len()],
            NodeKind::Loop => vec![Place::Dropped; children.len()],
            NodeKind::Fn => {
                let body = core::fn_parts(tree, node).2;
                let declared = core::fn_parts(tree, node).1.is_some();
                let generator = !core::fn_supers(tree, node).is_empty();
                let void = !generator
                    && body.is_some()
                    && self.fn_result(node, true).ok().flatten() == Some(VOID);
                let body_place = match (void, declared) {
                    (false, _) => Place::Used,
                    (true, true) => Place::VoidResult,
                    (true, false) => Place::Dropped,
                };
                (children.iter())
                    .map(|&c| {
                        if Some(c) == body {
                            body_place
                        } else {
                            Place::Used
                        }
                    })
                    .collect()
            }
            _ => vec![Place::Used; children.len()],
        }
    }

    /// Reports a dropped value that has no effect, or a call's result
    /// that may not be dropped.
    fn check_dropped(&mut self, node: NodeId) {
        if self.reported.contains(&node) {
            return;
        }
        let tree = &self.lib.tree;
        let no_effect = match tree.kind(node) {
            NodeKind::Block | NodeKind::If => {
                if let Some(&op) = self.lowered_operators.get(&node) {
                    self.check_result(node, format!("`{op}`"), None);
                }
                return;
            }
            NodeKind::Call => {
                let callee = tree.children(node)[0];
                match self.scopes.resolved_builtin(callee) {
                    // A list literal, a string template, or a member's read.
                    Some(Builtin::Function(Function::List | Function::Cat | Function::Dot)) => true,
                    _ => return self.check_dropped_call(node),
                }
            }
            NodeKind::RightName => {
                (self.lib.name(node)).is_some_and(|n| !self.lib.names.is_temporary(n))
            }
            // What expansion makes, as `#null`, isn't written.
            NodeKind::Value => matches!(
                self.lib.value(node),
                Some(Value::Int32(_) | Value::Int64(_) | Value::Float64(_) | Value::String(_))
            ),
            _ => false,
        };
        // `void`, as an arm's `-> void`, is a `Void` value.
        if no_effect && self.known_type(node) != VOID {
            let span = self.lib.tree.span(node);
            self.lib.report(Level::Error, Message::NoEffect, span);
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
            Some(Resolved::Decl(_)) => Some(name),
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
        if self.lib.may_ignore_results.contains(&decl) {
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
                self.lib.may_ignore_results.contains(&m) && self.overriding_key(m) == Some(key)
            })
        })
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

    /// What a call calls, as written: `f`, the member's name for `c.m()`
    /// or `c.g`, or an operator.
    fn called_name(&self, call: NodeId) -> Option<String> {
        let tree = &self.lib.tree;
        let callee = *tree.children(call).first()?;
        let member = |c: NodeId| self.dot_parts(c).and_then(|(_, key)| self.lib.symbol(key));
        let name = match tree.kind(callee) {
            NodeKind::Call => member(callee),
            _ => match member(call) {
                Some(n) => Some(n),
                None => self.lib.name(callee),
            },
        }?;
        Some(self.lib.names.get(name).to_string())
    }
}
