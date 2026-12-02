//! Unused results (docs/language/builtins.md, "ignore"): a call whose
//! value is dropped, as a statement, is an error unless its type is
//! `Void` (or it never returns), or what it calls is marked
//! `@ignoredResult`, by the declaration the call resolves to;
//! `ignore(f())`, or `_ = f()`, the same, uses it. A value is dropped
//! where it's a block's statement but the last, or the last of a block
//! whose own value is dropped, as an `if`'s branch, a loop's body, or
//! the body of a function literal whose type wants `Void`; a declared
//! `Void` function's result that isn't `Void` is already an error.
//! Anything else uses it: an initializer, an argument, an operand, an
//! assigned or returned value, a condition. A file's last top-level
//! expression is its value, as the REPL shows, so it's used. Only calls
//! are checked, operators, member reads, and `new` among them: a bare
//! name or a literal, a list literal too, does nothing, and lowering
//! leaves some, as the `null` of `a?.b` as a statement.

use super::Resolved;
use super::core_members::core_ignores_result;
use crate::builtins::{Builtin, Function};
use crate::library::{Level, Message};
use crate::settle::Settle;
use crate::types::{TypeData, UNKNOWN, VOID};
use temper_syntax::tree::{NodeId, NodeKind};

impl Settle {
    /// Reports each call under the round's roots whose result is
    /// dropped, once calls are resolved.
    pub(super) fn check_unused_results(&mut self) {
        let mut stack = self.round_roots();
        stack.reverse();
        while let Some(node) = stack.pop() {
            stack.extend(self.lib.tree.children(node).iter().rev());
            if self.lib.tree.kind(node) == NodeKind::Call && self.dropped(node) {
                self.check_unused(node);
            }
        }
    }

    /// Whether a node's value is dropped where it is.
    fn dropped(&mut self, node: NodeId) -> bool {
        let Some(parent) = self.typing.parent(node) else {
            return false;
        };
        let tree = &self.lib.tree;
        let children = tree.children(parent);
        match tree.kind(parent) {
            NodeKind::Block => children.last() != Some(&node) || self.dropped(parent),
            NodeKind::If => children.first() != Some(&node) && self.dropped(parent),
            NodeKind::Loop => true,
            // A declared `Void` function's result is already an error,
            // as Kotlin Temper reports it ([`Settle::check_node`]).
            NodeKind::Fn if self.declared_result(parent).is_none() => {
                self.fn_result(parent, true).ok().flatten() == Some(VOID)
            }
            _ => false,
        }
    }

    /// Reports a dropped call's result, unless it's `Void`, never
    /// returns (but maybe with null, as `Never<Void>?`), isn't known,
    /// is a list literal, or what it calls lets it be dropped.
    fn check_unused(&mut self, call: NodeId) {
        let t = self.known_type(call);
        let types = &self.typing.types;
        let non_null = match *types.get(t) {
            TypeData::Nullable(inner) => inner,
            _ => t,
        };
        let never = matches!(types.get(non_null), TypeData::Never | TypeData::NeverOf(_));
        let callee = self.lib.tree.children(call)[0];
        let builtin = self.scopes.resolved_builtin(callee);
        // A list literal, as `[1, 2]`, does nothing, as other literals.
        let literal = builtin == Some(Builtin::Function(Function::List));
        if never || literal || t == VOID || t == UNKNOWN {
            return;
        }
        let declared = match self.typing.resolved.get(&call) {
            Some(Resolved::Decl(d)) if self.lib.ignored_results.contains(d) => return,
            Some(Resolved::Builtin(key)) if core_ignores_result(key) => return,
            // But a constructor's, as `new C()`, which isn't for marking.
            Some(Resolved::Decl(_)) => builtin != Some(Builtin::Function(Function::New)),
            _ => false,
        };
        let message = Message::UnusedResult(self.called_name(call), declared);
        let span = self.lib.tree.span(call);
        self.lib.report(Level::Error, message, span);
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
