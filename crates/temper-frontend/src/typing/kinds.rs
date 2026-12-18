//! The three kinds of type formals, by their bounds (RFC 684, flat
//! options; docs/language/types.md, "Nullable type formals"): agnostic
//! `<T>`, which may or may not be nullable, nullable `<V extends Bar?>`,
//! and non-nullable `<U extends Bar>`. A nullable formal is a hidden
//! non-nullable one used as `N?` ([`crate::types::Kind::Nullable`]), so
//! narrowing, bounds, and bindings follow from types; this module checks
//! what's left: bounds of one kind (`pick-a-lane`), not cyclic
//! (`no-cyclic-bounds`), no `T?` or `V?`, null checks on `T`, bindings
//! by kind, what an agnostic or bounded value allows, and defaults.

use crate::builtins::{Builtin, Function};
use crate::core::{self, ROLE_MASK, ROLE_TYPE_PARAM};
use crate::library::{KindMessage, Level, Message};
use crate::scope::{SymbolId, SymbolKind};
use crate::settle::Settle;
use crate::types::{ANY_VALUE, Kind, NULL, STRING, TypeData, TypeId, UNKNOWN};
use temper_syntax::tree::{NodeId, NodeKind, Span};

impl Settle {
    fn report_kind(&mut self, message: KindMessage, span: Span) {
        self.lib.report(Level::Error, Message::Kinds(message), span);
    }

    /// The type parameter a type expression names, as `T` or `T?` (the
    /// `?` stripped), if it names one declared by a `let`.
    fn named_formal(&self, node: NodeId) -> Option<SymbolId> {
        let node = self.strip_nullable(node);
        if self.lib.tree.kind(node) != NodeKind::RightName {
            return None;
        }
        let b = self.scopes.resolved(node)?;
        let b = self.scopes.type_symbol(&self.lib.tree, b);
        (self.scopes.symbol(b).kind == SymbolKind::TypeParam).then_some(b)
    }

    /// Whether a node is a type formal's bound, or part of one, as `A &
    /// B` in `T extends A & B`.
    pub(super) fn in_bounds(&self, node: NodeId) -> bool {
        let tree = &self.lib.tree;
        let mut node = node;
        while let Some(parent) = self.typing.parent(node) {
            match tree.kind(parent) {
                NodeKind::Let => {
                    return tree.data(parent) & ROLE_MASK == ROLE_TYPE_PARAM
                        && core::let_parts(tree, parent).1 == Some(node);
                }
                NodeKind::Call => node = parent,
                _ => return false,
            }
        }
        false
    }

    /// A formal's name as written.
    fn formal_name(&self, formal: SymbolId) -> String {
        self.lib
            .names
            .get(self.scopes.symbol(formal).name)
            .to_string()
    }

    /// Whether a formal's bounds lead back to it, through bounds that are
    /// formals, maybe with `?` (`no-cyclic-bounds`).
    pub(super) fn is_cyclic(&self, formal: SymbolId) -> bool {
        let mut seen = Vec::new();
        let mut stack = vec![formal];
        while let Some(f) = stack.pop() {
            let Some(decl) = self.type_param_decl(f) else {
                continue;
            };
            for part in self.bound_parts(decl) {
                match self.named_formal(part) {
                    Some(g) if g == formal => return true,
                    Some(g) if !seen.contains(&g) => {
                        seen.push(g);
                        stack.push(g);
                    }
                    _ => {}
                }
            }
        }
        false
    }

    /// Checks a type formal's declaration, `T extends …`: its bounds lead
    /// back to it (`no-cyclic-bounds`), or are of different kinds
    /// (`pick-a-lane`).
    pub(super) fn check_formal(&mut self, decl: NodeId) {
        let name = core::let_parts(&self.lib.tree, decl).0;
        let Some(formal) = self.scopes.resolved(name) else {
            return;
        };
        let span = self.lib.tree.span(decl);
        let shown = self.formal_name(formal);
        if self.is_cyclic(formal) {
            self.report_kind(KindMessage::CyclicBound(shown), span);
            return;
        }
        let parts = self.bound_parts(decl);
        let mut kinds = Vec::new();
        for &part in &parts {
            let t = self.eval_type(part);
            kinds.push(self.typing.types.bound_kind(t));
        }
        let has = |k| kinds.contains(&Some(k));
        let words: Vec<&str> = [
            (Kind::Agnostic, "agnostic"),
            (Kind::Nullable, "nullable"),
            (Kind::NonNullable, "non-nullable"),
        ]
        .into_iter()
        .filter(|&(k, _)| has(k))
        .map(|(_, w)| w)
        .collect();
        let mixed = match words[..] {
            [_] | [] => return,
            [a, b] => format!("{a} and {b}"),
            [a, b, c, ..] => format!("{a}, {b}, and {c}"),
        };
        let fix = if !has(Kind::Agnostic) {
            // Without an agnostic bound, making each nullable fixes it.
            let shown: Vec<String> = (parts.iter().zip(&kinds))
                .map(|(&p, &k)| {
                    let text = self.lib.source_text(self.lib.tree.span(p)).to_string();
                    match k {
                        Some(Kind::Nullable) => text,
                        _ => format!("{text}?"),
                    }
                })
                .collect();
            Some(format!(
                "make every bound nullable, as {}, or none",
                shown.join(" & ")
            ))
        } else if words.len() == 2 {
            // An agnostic bound is a formal, which joins the other lane
            // where it's declared so, unless it's in a cycle.
            let bound = if has(Kind::Nullable) {
                "AnyValue?"
            } else {
                "AnyValue"
            };
            let agnostic: Option<Vec<String>> = (parts.iter().zip(&kinds))
                .filter(|&(_, &k)| k == Some(Kind::Agnostic))
                .map(|(&p, _)| {
                    let f = self.named_formal(p).filter(|&f| !self.is_cyclic(f))?;
                    Some(format!("<{} extends {bound}>", self.formal_name(f)))
                })
                .collect();
            agnostic.map(|declared| format!("declare {}", declared.join(" and ")))
        } else {
            None
        };
        self.report_kind(KindMessage::PickALane(shown, mixed, fix), span);
    }

    /// Checks a type written `X?`: no `T?` for an agnostic formal
    /// (`question-on-formals`) nor `V?` for a nullable one
    /// (`question-on-formals`). Not in a cyclic formal's bound, an error
    /// of its own.
    pub(super) fn check_question(&mut self, node: NodeId) {
        let tree = &self.lib.tree;
        let &[callee, inner] = tree.children(node) else {
            return;
        };
        if self.scopes.resolved_builtin(callee) != Some(Builtin::Function(Function::Nullable))
            || self.strip_nullable(inner) != inner
        {
            return;
        }
        let Some(formal) = self.named_formal(inner) else {
            return;
        };
        if self.is_cyclic(formal) {
            return;
        }
        self.type_param_type(formal);
        let shown = self.formal_name(formal);
        let span = self.lib.tree.span(node);
        match self.typing.types.kind(formal) {
            Kind::Agnostic => self.report_kind(KindMessage::AgnosticQuestion(shown), span),
            Kind::Nullable => self.report_kind(KindMessage::NullableQuestion(shown), span),
            Kind::NonNullable => {}
        }
    }

    /// Reports a null check, `x == null`, `null != x`, or one `??` or
    /// `?.` makes, on a value that's an agnostic formal's, which may or
    /// may not be nullable (`agnostic-values`); not a non-nullable formal's,
    /// which is never null, as for any non-nullable type. Returns whether
    /// it reported one.
    pub(super) fn check_null_check(&mut self, call: NodeId, args: &[NodeId]) -> bool {
        let &[a, b] = args else {
            return false;
        };
        let value = match (self.is_null(a), self.is_null(b)) {
            (false, true) => a,
            (true, false) => b,
            _ => return false,
        };
        // A `??` on an agnostic `T` whose other side is null makes a `T?`,
        // reported where it does instead ([`Settle::check_made_question`]).
        let made = (self.typing.parent(call)).is_some_and(|p| {
            self.lib.tree.kind(p) == NodeKind::If && self.makes_question(p).is_some()
        });
        let t = self.known_type(value);
        made || self.check_checked(t, call)
    }

    /// Reports a null check, at `call`, of a value of type `t`, if it's an
    /// agnostic formal's ([`Settle::check_null_check`]).
    fn check_checked(&mut self, t: TypeId, call: NodeId) -> bool {
        let TypeData::Param(formal) = *self.typing.types.get(t) else {
            return false;
        };
        if self.typing.types.kind(formal) != Kind::Agnostic {
            return false;
        }
        let message = KindMessage::AgnosticNullCheck(self.formal_name(formal));
        let span = self.lib.tree.span(call);
        self.report_kind(message, span);
        true
    }

    /// Reports `x is X` or `x as X` on an agnostic formal's value
    /// (`agnostic-values`), or `x is X?`, a null check, on it
    /// (`agnostic-values`). Returns whether it did.
    pub(super) fn check_formal_rtti(&mut self, call: NodeId, f: Function, s: TypeId) -> bool {
        let tree = &self.lib.tree;
        let target = *tree.children(call).last().unwrap_or(&call);
        let or_null = f == Function::Is && self.strip_nullable(target) != target;
        if or_null {
            return self.check_checked(s, call);
        }
        if !self.typing.types.is_agnostic(s) {
            return false;
        }
        let shown = self.show(s);
        let span = self.lib.tree.span(call);
        self.report_kind(KindMessage::AgnosticIsAs(shown), span);
        true
    }

    /// Reports `a == b` or `a != b` on an agnostic formal's values, which
    /// would compare differently by whether it binds an option
    /// (`agnostic-values`). Returns whether it did.
    pub(super) fn check_agnostic_eq(&mut self, call: NodeId, args: &[NodeId]) -> bool {
        let types: Vec<TypeId> = args.iter().map(|&a| self.known_type(a)).collect();
        let Some(t) = types
            .into_iter()
            .find(|&t| self.typing.types.is_agnostic(t))
        else {
            return false;
        };
        let shown = self.show(t);
        let span = self.lib.tree.span(call);
        self.report_kind(KindMessage::AgnosticEq(shown), span);
        true
    }

    /// Reports an agnostic formal's value shown in a string template,
    /// which shows differently by whether it binds an option
    /// (`agnostic-values`). Returns whether it did.
    pub(super) fn check_agnostic_show(&mut self, part: NodeId) -> bool {
        let t = self.known_type(part);
        if !self.typing.types.is_agnostic(t) {
            return false;
        }
        let shown = self.show(t);
        let span = self.lib.tree.span(part);
        self.report_kind(KindMessage::AgnosticShow(shown), span);
        true
    }

    /// Reports `a == b` or `a != b` with a nullable or non-nullable
    /// formal's value on either side, as no bound gives it an `==` every
    /// backend can call yet, which waits on RFC 670's type-associated
    /// operators (`bounded-values`): even `b == a` for a `b` whose class's
    /// `==` takes an `a`, so both sides behave the same. Not in core,
    /// whose `@connected` bodies, as `Mapped.get`'s `key == entry.key`,
    /// only the interpreter runs, each backend connecting its own. Returns
    /// whether it did.
    pub(super) fn check_formal_eq(&mut self, call: NodeId, args: &[NodeId]) -> bool {
        if self.lib.in_core(self.lib.tree.span(call).start) {
            return false;
        }
        let types: Vec<TypeId> = args.iter().map(|&a| self.known_type(a)).collect();
        if types.contains(&NULL) {
            return false;
        }
        let Some(t) = (types.into_iter())
            .map(|t| self.non_null(t))
            .find(|&t| matches!(self.typing.types.get(t), TypeData::Param(_)))
        else {
            return false;
        };
        let shown = self.show(t);
        let span = self.lib.tree.span(call);
        self.report_kind(KindMessage::FormalEq(shown), span);
        true
    }

    /// Reports a nullable or non-nullable formal's value shown in a string
    /// template, unless a bound gives it a `toString()`
    /// (`bounded-values`). Returns whether it did.
    pub(super) fn check_formal_show(&mut self, part: NodeId) -> bool {
        let t = self.known_type(part);
        let t = self.non_null(t);
        let TypeData::Param(formal) = *self.typing.types.get(t) else {
            return false;
        };
        if self.formal_shows(formal) {
            return false;
        }
        let shown = self.show(t);
        let span = self.lib.tree.span(part);
        self.report_kind(KindMessage::FormalShow(shown), span);
        true
    }

    /// Whether one of a formal's bounds, or of theirs where they're
    /// formals, has a `toString()` taking nothing and giving a `String`,
    /// which a string template calls.
    fn formal_shows(&mut self, formal: SymbolId) -> bool {
        let to_string = self.lib.names.intern("toString");
        let mut formals = vec![formal];
        let mut next = 0;
        while let Some(&f) = formals.get(next) {
            next += 1;
            let types = &self.typing.types;
            let bounds: Vec<TypeId> = (types.bound_of(f).into_iter())
                .chain(types.more_bounds(f).iter().copied())
                .collect();
            for b in bounds {
                let b = self.non_null(b);
                if let TypeData::Param(g) = *self.typing.types.get(b) {
                    if !formals.contains(&g) {
                        formals.push(g);
                    }
                    continue;
                }
                let Some(receiver) = self.receiver(b) else {
                    continue;
                };
                let Some(m) = self.member_named(receiver.class, to_string, false, true) else {
                    continue;
                };
                let sig = self.member_type(m);
                if matches!(self.typing.types.get(sig),
                    TypeData::Fn { params, ret, .. } if params.is_empty() && *ret == STRING)
                {
                    return true;
                }
            }
        }
        false
    }

    /// The agnostic `T` whose `T?` an `if`, `orelse`, or call makes, if
    /// it does (`question-on-formals`): one anywhere in its type, or in
    /// what a generic call binds its type parameters to, that none of its
    /// parts has, as there it's reported where made or written, and that
    /// its place doesn't want, as there it's written. So `x ?? null`, `f()
    /// orelse null`, `if (c) { x } else { null }`, `[x, null]`, and
    /// `pair(x, null)` for `pair<X>(a: X, b: X): List<X>`, but not `[y]`
    /// for a `y: T?`.
    fn makes_question(&mut self, node: NodeId) -> Option<TypeId> {
        // As typing found it, not typing what it left alone, as an `if`
        // used as a statement; but a call, which binds its type arguments
        // and makes its value even there, as `feed(x, null, fn (y) {});`.
        let t = match self.lib.tree.kind(node) {
            NodeKind::Call => Some(self.known_type(node)),
            _ => self.typing.expr(node),
        };
        // A list literal checked against a list type wanted, as
        // `List<AnyValue?>` for `[t, null]`, element by element, makes
        // none: its elements are what's wrong, if anything.
        if self.is_list_literal(node) {
            if let Ok(Some(w)) = self.wanted_type(node, false) {
                if matches!(self.typing.types.get(w), TypeData::Applied { .. }) {
                    return None;
                }
            }
        }
        let types = &self.typing.types;
        let bound = self.typing.type_args(node).unwrap_or(&[]);
        let made = (t.and_then(|t| types.agnostic_question(t)))
            .or_else(|| bound.iter().find_map(|&a| types.agnostic_question(a)))?;
        if self.parts_hold_question(node) {
            return None;
        }
        (!self.wants_question(node)).then_some(made)
    }

    /// Whether one of a node's parts has a `T?` of an agnostic formal:
    /// a type written, reported there, or a value that has it from
    /// itself, not only from its place, as a function literal given to
    /// `feed(x, null, fn (y) {})` for `feed<X>(a: X, b: X, sink: Sink<X>)`
    /// has it from the call that makes it.
    fn parts_hold_question(&mut self, node: NodeId) -> bool {
        let (written, values) = self.typed_parts(node);
        for ty in written {
            let t = self.eval_type(ty);
            if self.typing.types.agnostic_question(t).is_some() {
                return true;
            }
        }
        for value in values {
            let t = self.known_type(value);
            if self.typing.types.agnostic_question(t).is_some()
                && (!self.wants_question(value) || self.parts_hold_question(value))
            {
                return true;
            }
        }
        false
    }

    /// A node's parts that give its type: the types written, as `T?` in
    /// `pair<T?>(x, null)`, `Two<T?>` in `new Two<T?>(x, null)`, or a
    /// function literal's or declaration's; and the values. Not a
    /// function literal's parameters without types, which take theirs from
    /// its place.
    fn typed_parts(&self, node: NodeId) -> (Vec<NodeId>, Vec<NodeId>) {
        let tree = &self.lib.tree;
        let children = tree.children(node);
        match tree.kind(node) {
            NodeKind::Fn => {
                let (params, out, body) = core::fn_parts(tree, node);
                let written = (params.iter())
                    .filter(|&&p| tree.kind(p) == NodeKind::Let)
                    .filter_map(|&p| core::let_parts(tree, p).1)
                    .chain(out)
                    .collect();
                (written, body.into_iter().collect())
            }
            NodeKind::Let => {
                let (_, ty, init) = core::let_parts(tree, node);
                (ty.into_iter().collect(), init.into_iter().collect())
            }
            NodeKind::Call => {
                let Some((&callee, args)) = children.split_first() else {
                    return (Vec::new(), Vec::new());
                };
                let new = Some(Builtin::Function(Function::New));
                match args.split_first() {
                    Some((&made, args)) if self.scopes.resolved_builtin(callee) == new => {
                        (vec![made], args.to_vec())
                    }
                    _ => match self.split_type_args(args) {
                        Some((written, values)) => (written, [&[callee], &values[..]].concat()),
                        None => (Vec::new(), children.to_vec()),
                    },
                }
            }
            _ => (Vec::new(), children.to_vec()),
        }
    }

    /// Whether the type a value's place wants has an agnostic formal's
    /// `T?` in it.
    fn wants_question(&mut self, node: NodeId) -> bool {
        matches!(self.wanted_type(node, false),
            Ok(Some(w)) if self.typing.types.agnostic_question(w).is_some())
    }

    /// Reports an `if`, `orelse`, or call that makes a `T?`
    /// ([`Settle::makes_question`]), at it (`question-on-formals`).
    pub(super) fn check_made_question(&mut self, node: NodeId) {
        let Some(inner) = self.makes_question(node) else {
            return;
        };
        let shown = self.show(inner);
        let span = self.lib.tree.span(node);
        self.report_kind(KindMessage::AgnosticQuestion(shown), span);
    }

    /// Reports a value of an agnostic formal's type `s` used where an
    /// `AnyValue` or `AnyValue?` is wanted, which every other value may
    /// be, but converting a `T` to needs to know whether it's nullable
    /// (`agnostic-values`). Returns whether it did.
    pub(super) fn check_agnostic_value(&mut self, s: TypeId, t: TypeId, value: NodeId) -> bool {
        let types = &mut self.typing.types;
        let any = types.nullable(ANY_VALUE);
        if !types.is_agnostic(s) || (t != ANY_VALUE && t != any) {
            return false;
        }
        let (shown, other) = (self.show(s), self.show(t));
        let span = self.lib.tree.span(value);
        self.report_kind(KindMessage::AgnosticAs(shown, other), span);
        true
    }

    /// Reports a parameter of an agnostic formal's type with a default,
    /// which is a `T?` underneath (`parameter-defaults`).
    pub(super) fn check_param_default(&mut self, decl: NodeId) {
        let tree = &self.lib.tree;
        let (_, ty, init) = core::let_parts(tree, decl);
        let (Some(ty), Some(_)) = (ty, init) else {
            return;
        };
        if tree.data(decl) & ROLE_MASK != 0 || !self.is_param_decl(decl) {
            return;
        }
        // Its declared type, which translation reads, though nothing else
        // may: an unread `y: U? = null`'s isn't its default's.
        self.known_decl_type(decl);
        let t = self.eval_type(ty);
        if !self.typing.types.is_agnostic(t) {
            return;
        }
        let shown = self.show(t);
        let span = self.lib.tree.span(decl);
        self.report_kind(KindMessage::AgnosticDefault(shown), span);
    }

    /// Whether a `let` declares a function's parameter.
    fn is_param_decl(&self, decl: NodeId) -> bool {
        let name = core::let_parts(&self.lib.tree, decl).0;
        (self.scopes.resolved(name))
            .is_some_and(|b| self.scopes.symbol(b).kind == SymbolKind::Parameter)
    }

    /// A formal with its bounds made nullable, as `U extends Foo?` for
    /// `U extends Foo`, or with `bounds` in place of its own.
    fn formal_with(&mut self, formal: SymbolId, bounds: &str) -> String {
        match bounds.is_empty() {
            true => self.formal_name(formal),
            false => format!("{} extends {bounds}", self.formal_name(formal)),
        }
    }

    /// A formal's bounds as written, made nullable where `nullable`, as
    /// `Foo? & Bar?`; empty for none.
    fn bounds_text(&mut self, formal: SymbolId, nullable: bool) -> String {
        let bounds: Vec<TypeId> = match self.type_param_decl(formal) {
            Some(decl) => (self.bound_parts(decl).into_iter())
                .map(|b| self.eval_type(b))
                .collect(),
            None => (self.typing.types.bound_of(formal).into_iter())
                .filter(|&b| b != UNKNOWN)
                .collect(),
        };
        let mut shown = Vec::with_capacity(bounds.len());
        for b in bounds {
            let b = match nullable {
                true => self.typing.types.nullable(b),
                false => self.non_null(b),
            };
            shown.push(self.show(b));
        }
        shown.join(" & ")
    }

    /// Reports a binding of type formal `formal` to `actual` that its
    /// kind doesn't allow, at `span`, `written` if a type argument gives
    /// it: a nullable type or a formal that may be one for a non-nullable
    /// formal (`formal-bindings`); an agnostic formal for a nullable
    /// one, or a non-nullable type written (`formal-bindings`); and, for
    /// a formal bound by another, `W extends T`, a non-nullable type
    /// written where `T` binds a nullable one (`formal-bindings`).
    /// `formals` and `actuals` are the call's or type's. Returns whether
    /// it reported one.
    pub(super) fn check_binding(
        &mut self,
        formals: &[SymbolId],
        actuals: &[TypeId],
        k: usize,
        written: bool,
        span: Span,
    ) -> bool {
        let (formal, actual) = (formals[k], actuals[k]);
        // Core's builtin types' formals have no declaration here.
        let decl = self.type_param_decl(formal);
        self.type_param_type(formal);
        let types = &self.typing.types;
        let (kind, form) = (types.kind(formal), types.bound_kind(actual));
        let shown = self.show_formal(formal);
        let message = match (kind, form) {
            (_, None) => return false,
            (Kind::NonNullable, Some(Kind::Nullable)) => {
                let inner = self.non_null(actual);
                match *self.typing.types.get(inner) {
                    // A nullable formal's value, `W`.
                    // A nullable formal's value, `W`: its own bounds
                    // without `?` make it non-nullable.
                    TypeData::Param(w) if self.typing.types.kind(w) == Kind::Nullable => {
                        let bounds = self.bounds_text(w, false);
                        let declare = self.formal_with(w, &bounds);
                        KindMessage::NonNullableBindsFormal(shown, self.show(actual), true, declare)
                    }
                    _ => {
                        let bounds = self.bounds_text(formal, true);
                        let declare = self.formal_with(formal, &bounds);
                        // Not core's or std's, which a user can't change,
                        // builtins' among them; nor one whose bounds name
                        // it, as `<K extends MapKey<K>>`, which made
                        // nullable would pass a nullable `K` to its bound.
                        let pos = decl.map(|d| self.lib.tree.span(d).start);
                        let theirs = pos.is_none_or(|p| {
                            self.lib.in_core(p)
                                || (self.lib.in_std(p) && self.lib.std_dir.is_none())
                        });
                        let bounds = self.declared_bounds(formal);
                        let types = &self.typing.types;
                        let own = bounds.iter().any(|&b| types.mentions(b, &[formal]));
                        let declare = (!theirs && !own).then_some(declare);
                        let (a, inner) = (self.show(actual), self.show(inner));
                        KindMessage::NonNullableBinding(shown, a, inner, declare)
                    }
                }
            }
            (Kind::NonNullable, Some(Kind::Agnostic)) => {
                let TypeData::Param(w) = *self.typing.types.get(actual) else {
                    return false;
                };
                let bounds = self.bounds_text(formal, false);
                let declare = self.formal_with(w, &bounds);
                KindMessage::NonNullableBindsFormal(shown, self.show(actual), false, declare)
            }
            (Kind::Nullable, Some(Kind::Agnostic)) => {
                let TypeData::Param(w) = *self.typing.types.get(actual) else {
                    return false;
                };
                let bounds = self.bounds_text(formal, true);
                let declare = self.formal_with(w, &bounds);
                KindMessage::NullableBindsAgnostic(shown, self.show(actual), declare)
            }
            (Kind::Nullable, Some(Kind::NonNullable)) if written => {
                let t = self.typing.types.nullable(actual);
                KindMessage::WriteNullable(shown, self.show(t))
            }
            (Kind::Agnostic, Some(Kind::NonNullable)) if written => {
                let Some(j) = self.nullable_bound_formal(formal, formals, actuals) else {
                    return false;
                };
                let t = self.typing.types.nullable(actual);
                let (w, by) = (self.formal_name(formal), self.formal_name(formals[j]));
                KindMessage::BoundOnFormal(w, by, self.show(actuals[j]), self.show(t))
            }
            _ => return false,
        };
        self.report_kind(message, span);
        true
    }

    /// The index among `formals` of the first formal that `formal` is
    /// bounded by and that `actuals` binds a nullable type, as `T` for `W
    /// extends T` with `T` bound to `String?`, or `S` or `T` for `W
    /// extends S & T` (`formal-bindings`).
    fn nullable_bound_formal(
        &mut self,
        formal: SymbolId,
        formals: &[SymbolId],
        actuals: &[TypeId],
    ) -> Option<usize> {
        let bounds = self.declared_bounds(formal);
        let types = &self.typing.types;
        bounds.into_iter().find_map(|b| {
            let TypeData::Param(by) = *types.get(b) else {
                return None;
            };
            let j = formals.iter().position(|&f| f == by)?;
            (types.bound_kind(actuals[j]) == Some(Kind::Nullable)).then_some(j)
        })
    }

    /// Reports an argument of type `s`, for a parameter of type `param`,
    /// that would fit but for a formal that inference made nullable
    /// (`formal-bindings`), where that's inside a type, as `List<String>`
    /// for `List<V>`: only a value converts to its nullable form, not a
    /// list or other generic type of it.
    /// `actuals` are the call's, with given ones marked in `given`.
    /// Returns whether it did.
    pub(super) fn check_promoted_arg(
        &mut self,
        (formals, actuals, given): (&[SymbolId], &[TypeId], &[bool]),
        param: TypeId,
        s: TypeId,
        arg: NodeId,
    ) -> bool {
        for k in 0..formals.len() {
            let TypeData::Nullable(inner) = *self.typing.types.get(actuals[k]) else {
                continue;
            };
            if given.get(k) == Some(&true) {
                continue;
            }
            let (formal, binds) = (formals[k], self.show(actuals[k]));
            let name = self.formal_name(formal);
            let why = match self.typing.types.kind(formal) {
                Kind::Nullable => format!("{name} is nullable, so it binds {binds}"),
                Kind::Agnostic => {
                    let Some(j) = self.nullable_bound_formal(formal, formals, actuals) else {
                        continue;
                    };
                    let (by, by_binds) = (self.formal_name(formals[j]), self.show(actuals[j]));
                    format!(
                        "{name} extends {by}, which binds {by_binds}, so {name} binds {binds} too"
                    )
                }
                Kind::NonNullable => continue,
            };
            let mut unpromoted = actuals.to_vec();
            unpromoted[k] = inner;
            let types = &mut self.typing.types;
            let wanted = types.substitute(param, formals, actuals);
            let loose = types.substitute(param, formals, &unpromoted);
            if wanted == loose || self.misfits(s, loose, arg) {
                continue;
            }
            let message = KindMessage::NoNestedPromotion(why, self.show(s), self.show(wanted));
            let span = self.lib.tree.span(arg);
            self.report_kind(message, span);
            return true;
        }
        false
    }

    /// The indices of `formals` in the order their bounds settle: each
    /// after the formals its bounds name, whatever the order declared, as
    /// `T`, `W`, `X` for `<X extends W, W extends T, T>`
    /// (`formal-bindings`). A cycle, an error of its own
    /// (`no-cyclic-bounds`), is cut where it closes.
    pub(super) fn bound_order(&mut self, formals: &[SymbolId]) -> Vec<usize> {
        let mut named = Vec::with_capacity(formals.len());
        for &f in formals {
            let bounds = self.declared_bounds(f);
            let types = &self.typing.types;
            let by: Vec<usize> = (0..formals.len())
                .filter(|&j| (bounds.iter()).any(|&b| types.mentions(b, &formals[j..=j])))
                .collect();
            named.push(by);
        }
        fn visit(k: usize, named: &[Vec<usize>], seen: &mut [bool], order: &mut Vec<usize>) {
            if std::mem::replace(&mut seen[k], true) {
                return;
            }
            for &j in &named[k] {
                visit(j, named, seen, order);
            }
            order.push(k);
        }
        let (mut seen, mut order) = (vec![false; formals.len()], Vec::new());
        for k in 0..formals.len() {
            visit(k, &named, &mut seen, &mut order);
        }
        order
    }

    /// Makes nullable each binding of an agnostic formal bounded by
    /// formals, not given by a type argument, where one of those binds a
    /// nullable type, as `W` in `<T, W extends T>` for `T = String?`, as
    /// generic code can't wrap a `W` where a `T` is wanted
    /// (`formal-bindings`): in [`Settle::bound_order`], so it carries
    /// down a chain.
    pub(super) fn promote_bound_formals(
        &mut self,
        formals: &[SymbolId],
        actuals: &mut [TypeId],
        given: &[bool],
    ) {
        for k in self.bound_order(formals) {
            let types = &self.typing.types;
            if given.get(k) == Some(&true)
                || types.kind(formals[k]) != Kind::Agnostic
                || types.bound_kind(actuals[k]) != Some(Kind::NonNullable)
                || self
                    .nullable_bound_formal(formals[k], formals, actuals)
                    .is_none()
            {
                continue;
            }
            actuals[k] = self.typing.types.nullable(actuals[k]);
        }
    }
}
