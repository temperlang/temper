//! Named `@fun` interfaces as nominal types (notes/typing.md, "Fun
//! interfaces"): a function literal, or a reference to a declared
//! function or method, takes the interface its place wants, as Java types
//! a lambda or a method reference; a value of one `@fun` interface where
//! another is wanted is an error that suggests the function literal that
//! adapts it; a function literal that initializes a `let` without a type
//! is an error, as nothing gives it an interface; and a `@fun` interface's
//! declaration keeps to the rules Kotlin Temper documents for one (its
//! `FunDecorator.kt`), as is and as checks do.

use crate::builtins::{Builtin, Function};
use crate::core::{self, CLASS_FUN, LET_VAR, MEMBER_STATIC, ROLE_GETTER, ROLE_MASK, ROLE_METHOD};
use crate::core::{ROLE_CONSTRUCTOR, ROLE_SETTER};
use crate::library::{FunRule, Level, Message};
use crate::scope::SymbolKind;
use crate::settle::{Fact, Settle};
use crate::types::{ANY_VALUE, BOOLEAN, INT32, TypeData, TypeId, VOID};
use temper_syntax::tree::{NodeId, NodeKind, Span};

impl Settle {
    /// The type of `node`, of type `t`, where it's a function literal or a
    /// reference to a declared function or method of a function type:
    /// the `@fun` interface its place wants, if `t` fits it, so it's that
    /// interface's value with no adapter. Otherwise `t`.
    pub(super) fn target_fun(
        &mut self,
        node: NodeId,
        t: TypeId,
        forced: bool,
    ) -> Result<TypeId, Fact> {
        if !matches!(self.typing.types.get(t), TypeData::Fn { .. }) {
            return Ok(t);
        }
        let is_literal = self.lib.tree.kind(node) == NodeKind::Fn;
        if !is_literal && !self.is_fn_reference(node, forced)? {
            return Ok(t);
        }
        let Some(wanted) = self.wanted_type(node, forced)? else {
            return Ok(t);
        };
        let wanted = self.non_null(wanted);
        let types = &mut self.typing.types;
        let fits = types.is_fun_interface(wanted)
            && types.is_known(wanted)
            && types.is_subtype(t, wanted) != Some(false);
        Ok(if fits { wanted } else { t })
    }

    /// Whether `node` reads a declared function, as `isPos` for `let
    /// isPos(x: Int): Boolean { … }`, or a method, as `c.m` or a bare `m`
    /// in its class, but not a callee.
    fn is_fn_reference(&mut self, node: NodeId, forced: bool) -> Result<bool, Fact> {
        let parent = self.typing.parent(node);
        let tree = &self.lib.tree;
        if (parent.filter(|&p| tree.kind(p) == NodeKind::Call))
            .is_some_and(|p| tree.children(p).first() == Some(&node))
        {
            return Ok(false);
        }
        if tree.kind(node) == NodeKind::RightName {
            let Some(b) = self.scopes.resolved(node) else {
                return Ok(false);
            };
            let symbol = *self.scopes.symbol(b);
            let Some(decl) = symbol.decl else {
                return Ok(false);
            };
            return Ok(match symbol.kind {
                SymbolKind::TopLevel | SymbolKind::Local => {
                    tree.kind(decl) == NodeKind::Let
                        && tree.data(decl) & LET_VAR == 0
                        && (core::let_parts(tree, decl).2)
                            .is_some_and(|init| tree.kind(init) == NodeKind::Fn)
                }
                SymbolKind::Member => self.bare_member_decl(b).is_some_and(|m| self.is_method(m)),
                _ => false,
            });
        }
        Ok(match self.dot_member_decl(node, forced)? {
            Some(m) => self.is_method(m),
            None => false,
        })
    }

    /// Whether a member is a method, not a constructor.
    fn is_method(&self, m: NodeId) -> bool {
        self.lib.tree.data(m) & ROLE_MASK == ROLE_METHOD
    }

    /// Reports a value of `@fun` interface type `s` where another, `t`, is
    /// wanted, or the same with other type arguments, whose function type
    /// it would fit, at `span`, with the call that converts it, as
    /// `Check(p)`; returns whether it did. Named function types are nominal
    /// and invariant, so a `Pred` isn't a `Check` even where their
    /// `apply`s' signatures match; Kotlin Temper accepts it.
    pub(super) fn check_fun_adapter(
        &mut self,
        s: TypeId,
        t: TypeId,
        value: NodeId,
        span: Span,
    ) -> bool {
        let nullable = |x: TypeId| matches!(self.typing.types.get(x), TypeData::Nullable(_));
        if nullable(s) && !nullable(t) {
            return false;
        }
        let (s, t) = (self.non_null(s), self.non_null(t));
        if !self.typing.types.fun_adaptable(s, t) {
            return false;
        }
        let base = self.typing.types.base(t);
        let name = self.show(base);
        let text = self.lib.source_text(self.lib.tree.span(value));
        let conversion = format!("{name}({text})");
        let message = Message::FunNotOther(self.show(s), self.show(t), conversion);
        self.lib.report(Level::Error, message, span);
        true
    }

    /// Reports a function literal, `fn (…) { … }` or `{ x => … }`, or a
    /// reference to a declared function or method, that initializes a
    /// `let` or `var` without a declared type, `decl`: no type is wanted
    /// there, so nothing gives it its interface. Not an import's binding,
    /// `let { f } = import(…)`, whose value is the name it binds.
    pub(super) fn check_untyped_fun_literal(&mut self, decl: NodeId, init: NodeId) {
        let tree = &self.lib.tree;
        let what = if tree.kind(init) == NodeKind::Fn {
            if !self.is_literal_syntax(init) {
                return;
            }
            "literal"
        } else {
            let imported = tree.span(init) == tree.span(tree.children(decl)[0]);
            if imported || !self.is_fn_reference(init, true).unwrap_or(false) {
                return;
            }
            "reference"
        };
        let name = self.member_text(decl).to_string();
        let span = self.lib.tree.span(init);
        let message = Message::UntypedFunLiteral(name, what);
        self.lib.report(Level::Error, message, span);
    }

    /// Whether a function is written as a literal, `fn (…) { … }` or a
    /// block lambda, rather than declared, as `let f(…) { … }`, which
    /// gives the same tree.
    fn is_literal_syntax(&self, f: NodeId) -> bool {
        let text = self.lib.source_text(self.lib.tree.span(f));
        text.starts_with('{')
            || (text.strip_prefix("fn"))
                .is_some_and(|rest| !rest.starts_with(|c: char| c.is_alphanumeric() || c == '_'))
    }

    /// Reports a bare function type, as `fn (Int): Boolean`, which isn't
    /// a type now that function types are named (F1), suggesting the
    /// role name of core's that fits its shape, if one does
    /// ([`Settle::role_for_shape`]). It's still typed as the function type
    /// it would be, so checking goes on.
    pub(super) fn check_bare_fn_type(&mut self, call: NodeId) {
        let tree = &self.lib.tree;
        let Some((&callee, parts)) = tree.children(call).split_first() else {
            return;
        };
        if self.scopes.resolved_builtin(callee) != Some(Builtin::Function(Function::FnType)) {
            return;
        }
        let parts = parts.to_vec();
        let role = self.role_for_shape(&parts);
        let span = self.lib.tree.span(call);
        let written = self.lib.source_text(span).to_string();
        self.lib
            .report(Level::Error, Message::BareFnType(written, role), span);
    }

    /// Core's role name, as written for a function type's `parts`, its
    /// parameters' types and then its result's, that fits its shape: a
    /// `Supplier<R>` for `fn (): R`; a `Predicate<T>`, `Consumer<T>`, or
    /// `Mapper<T, R>` for one parameter, by its result (`Boolean`, `Void`,
    /// or else); and for two, an `EntryConsumer<K, V>` for a `Void`
    /// result, a `Comparator<T>` for an `Int` from two of a type, an
    /// `Accumulator<A, T>` for an `A` from an `A` first, and else an
    /// `EntryMapper<K, V, R>`. None for more parameters, for `fn (): Void`,
    /// or for one that may bubble, as no role name can yet.
    fn role_for_shape(&mut self, parts: &[NodeId]) -> Option<String> {
        let (&ret, params) = parts.split_last()?;
        if self.is_throws(ret) {
            return None;
        }
        let text = |s: &Self, n: NodeId| s.lib.source_text(s.lib.tree.span(n)).to_string();
        let r = self.eval_type(ret);
        let ts: Vec<TypeId> = params.iter().map(|&p| self.eval_type(p)).collect();
        let (rt, ps): (String, Vec<String>) = (
            text(self, ret),
            params.iter().map(|&p| text(self, p)).collect(),
        );
        Some(match ps.as_slice() {
            [] if r == VOID => return None,
            [] => format!("Supplier<{rt}>"),
            [t] if r == BOOLEAN => format!("Predicate<{t}>"),
            [t] if r == VOID => format!("Consumer<{t}>"),
            [t] => format!("Mapper<{t}, {rt}>"),
            [k, v] if r == VOID => format!("EntryConsumer<{k}, {v}>"),
            [t, _] if r == INT32 && ts[0] == ts[1] => format!("Comparator<{t}>"),
            [a, t] if r == ts[0] => format!("Accumulator<{a}, {t}>"),
            [k, v] => format!("EntryMapper<{k}, {v}, {rt}>"),
            _ => return None,
        })
    }

    /// Reports how a `@fun` interface's declaration breaks the rules
    /// Kotlin Temper documents for one, which it doesn't check: a
    /// supertype other than `AnyValue`, a member other than one method
    /// named `apply` (properties, getters, setters, and statics included),
    /// or no `apply`. A type parameter of `apply` is reported as for any
    /// interface's method, in Kotlin's words.
    pub(super) fn check_fun_interface(&mut self, class: NodeId) {
        let tree = &self.lib.tree;
        if tree.data(class) & CLASS_FUN == 0 {
            return;
        }
        let name = self.member_text(class).to_string();
        let (name_node, supers, members) = core::class_parts(tree, class);
        let (supers, members) = (supers.to_vec(), members.to_vec());
        for s in supers {
            if self.eval_type(s) != ANY_VALUE {
                let span = self.lib.tree.span(s);
                let written = self.lib.source_text(span).to_string();
                let message = Message::FunInterfaceRule(name.clone(), FunRule::Supertype(written));
                self.lib.report(Level::Error, message, span);
            }
        }
        let mut has_apply = false;
        for m in members {
            let tree = &self.lib.tree;
            if tree.kind(m) != NodeKind::Let {
                continue;
            }
            let data = tree.data(m);
            let member = self.member_text(m).to_string();
            let what = match data & ROLE_MASK {
                _ if data & MEMBER_STATIC != 0 => format!("static {member}"),
                ROLE_METHOD if member == "apply" && !has_apply => {
                    has_apply = true;
                    continue;
                }
                ROLE_METHOD => format!("method {member}"),
                ROLE_GETTER => format!("getter {member}"),
                ROLE_SETTER => format!("setter {member}"),
                ROLE_CONSTRUCTOR => "a constructor".to_string(),
                _ => format!("property {member}"),
            };
            let span = self.lib.tree.span(tree.children(m)[0]);
            let message = Message::FunInterfaceRule(name.clone(), FunRule::Member(what));
            self.lib.report(Level::Error, message, span);
        }
        if !has_apply {
            let span = self.lib.tree.span(name_node);
            let message = Message::FunInterfaceRule(name, FunRule::NoApply);
            self.lib.report(Level::Error, message, span);
        }
    }
}
