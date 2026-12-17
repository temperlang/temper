//! Kotlin Temper's errors for run-time type checks, `x is T` and `x as T`
//! (its `TypeFuns.kt`, `problems`; notes/typing.md, "Run-time type
//! checks"): checks that can never succeed, between unrelated types, to a
//! type that may not be distinct on every backend, to a `@connected` type
//! but from a sealed supertype, or to a type parameter, and, as
//! information, checks that are unnecessary.

use crate::builtins::{Builtin, Function, TYPES};
use crate::core::{self, CLASS_CONNECTED, CLASS_INTERFACE, CLASS_SEALED};
use crate::library::{Level, Message, RttiProblem};
use crate::settle::Settle;
use crate::types::{ANY_VALUE, NEVER, NULL, TypeData, TypeId, UNKNOWN, VOID};
use temper_syntax::tree::{NodeId, NodeKind};

impl Settle {
    /// Checks `subject is target` or `subject as target`, the call `call`,
    /// where both types are known as Kotlin knows them. The errors judge
    /// the check's non-null part, `x`'s type and the target without their
    /// `?`; whether it's unnecessary also counts null, which `T?` passes.
    pub(super) fn check_rtti(&mut self, call: NodeId, f: Function, args: &[NodeId]) {
        let &[subject, target] = args else { return };
        let s = self.folded_type(subject, 0);
        // The subject is an `AnyValue?` argument.
        if s == VOID {
            let message = Message::ExpectedSubType("AnyValue?".into(), self.show(VOID));
            let span = self.lib.tree.span(subject);
            self.lib.report(Level::Error, message, span);
        }
        if self.check_formal_rtti(call, f, s) {
            return;
        }
        let s_inner = self.non_null(s);
        // A type parameter's value is checked as its bound's, all that's
        // known of it at run time, as `x is Dog` for `x: T` and `T extends
        // Animal` is a downcast of `Animal`.
        let s_judged = self.typing.types.upper(s_inner);
        // A `@fun` interface, whatever the subject: Kotlin Temper documents
        // this as not allowed, but doesn't check it.
        let fun_target = self.eval_type(self.strip_nullable(target));
        self.typing.rtti_targets.insert(call, fun_target);
        if self.typing.types.is_fun_interface(fun_target) {
            let problem = RttiProblem::FunInterface;
            let message = Message::IllegalRttiCheck(problem, self.show(fun_target), self.show(s));
            let span = self.lib.tree.span(call);
            self.lib.report(Level::Error, message, span);
            return;
        }
        if !self.is_nominal(s_judged) {
            return;
        }
        let span = self.lib.tree.span(call);
        let written = target;
        let target = self.strip_nullable(target);
        let or_null = target != written;
        if let Some((name, bound)) = self.type_param_bound(target) {
            // `T` is a subtype of its bound, so checking for it is a
            // downcast only from a supertype of that.
            let problem = match self.rtti_subtype(bound, s_judged) {
                _ if self.eval_type(target) == s_inner => None,
                Some(true) => Some(RttiProblem::Formals),
                Some(false) => Some(RttiProblem::Unrelated),
                None => return,
            };
            if let Some(problem) = problem {
                let message = Message::IllegalRttiCheck(problem, name, self.show(s));
                self.lib.report(Level::Error, message, span);
                return;
            }
        }
        let t = self.eval_type(target);
        // A `Never<T>` has no values (core's docs), so no check finds one,
        // though Kotlin Temper allows it.
        let never = matches!(self.typing.types.get(t), TypeData::NeverOf(_));
        if never && !or_null && t != s_inner {
            let message = Message::ImpossibleRttiCheck(self.show(s_inner), self.show(t));
            self.lib.report(Level::Error, message, span);
            return;
        }
        if !self.is_nominal(t) && t != s_inner {
            return;
        }
        let types = &self.typing.types;
        if self.is_concrete(s_judged)
            && self.is_concrete(t)
            && types.base(s_judged) != types.base(t)
        {
            let message = Message::ImpossibleRttiCheck(self.show(s_inner), self.show(t));
            self.lib.report(Level::Error, message, span);
            return;
        }
        // Kotlin says nothing of `x is AnyValue` but for an `AnyValue` x.
        if t == ANY_VALUE && s_judged != ANY_VALUE {
            return;
        }
        // Where typing can't tell whether it's a downcast, as for core's
        // non-generic classes from `AnyValue`, a `@connected` type is
        // still checked for, as Kotlin checks it whenever the check
        // isn't an upcast.
        let unknown = |this: &mut Self, is_up: Option<bool>| match is_up {
            None => true,
            Some(true) => false,
            Some(false) => this.rtti_subtype(t, s_judged).is_none(),
        };
        let is_up = self.rtti_subtype(s_inner, t);
        if unknown(self, is_up)
            && !self.typing.types.no_downcast(t)
            && self.connected_apart(s_judged, t)
        {
            let problem = RttiProblem::Connected;
            let message = Message::IllegalRttiCheck(problem, self.show(t), self.show(s));
            self.lib.report(Level::Error, message, span);
            return;
        }
        let Some(is_up) = is_up else {
            return;
        };
        let is_down = match is_up {
            true => false,
            false => match self.rtti_subtype(t, s_judged) {
                Some(is_down) => is_down,
                None => return,
            },
        };
        let problem = if is_down {
            if self.typing.types.no_downcast(t) {
                RttiProblem::MayDowncast
            } else if self.introduces_args(s_judged, t) {
                RttiProblem::Actuals
            } else if self.connected_apart(s_judged, t) {
                RttiProblem::Connected
            } else {
                return;
            }
        } else if !is_up {
            RttiProblem::Unrelated
        } else {
            // Not said where flow facts narrowed the subject: they may
            // have where Kotlin Temper doesn't, as after an early return.
            let needs_null_check = s != s_inner && !or_null;
            let narrowed = self.typing.non_null.contains(&subject);
            let t = if or_null { self.eval_type(written) } else { t };
            if !needs_null_check && !narrowed && (f == Function::Is || s == t) {
                let message = Message::UnnecessaryRttiCheck(self.show(t), self.show(s));
                self.lib.report(Level::Hint, message, span);
            }
            return;
        };
        let message = Message::IllegalRttiCheck(problem, self.show(t), self.show(s));
        self.lib.report(Level::Error, message, span);
    }

    /// Whether checking for `t`, a subtype of `s`, would check a type
    /// argument that `s` doesn't give, which erasure leaves no way to, as
    /// Kotlin Temper's `IllegalRttiCheckActuals` says: one of `t`'s type
    /// parameters that [`Settle::checked_args`] doesn't find, as for
    /// `Box<Int>` from `AnyValue`, or `C<Int>` from `I<Int>` for `class
    /// C<X> extends I<Int>`, as a `C<String>` is an `I<Int>` too. Kotlin
    /// asks only that each of `t`'s arguments be one of `s`'s, so accepts
    /// that.
    fn introduces_args(&mut self, s: TypeId, t: TypeId) -> bool {
        let n = self.typing.types.args(t).len();
        let checked = self.checked_args(s, self.typing.types.base(t));
        checked.len() != n || checked.contains(&None)
    }

    /// The type a generic type named bare as the target of `subject is
    /// target` or `subject as target` would be, if `subject`'s type gives
    /// all its type arguments: as its supertype, as `Pair<Int32, String>`
    /// for a `Pair<Int, String>`, or as its subtype that it may check
    /// for, as `D<String, Int32>` for a `J<Int, String>` ([`Settle::checked_args`]).
    pub(super) fn rtti_here(&mut self, subject: NodeId, target: NodeId) -> Option<TypeId> {
        let b = self.scopes.resolved(target)?;
        let base = self.named_base(b)?;
        let s = self.known_type(subject);
        let s = self.non_null(s);
        let s = self.typing.types.upper(s);
        if !self.typing.types.is_known(s) {
            return None;
        }
        if let Some(up) = self.typing.types.supertype_as(s, base) {
            return Some(up);
        }
        let args = self
            .checked_args(s, base)
            .into_iter()
            .collect::<Option<Vec<_>>>()?;
        Some(self.typing.types.intern(TypeData::Applied { base, args }))
    }

    /// What `s`'s type arguments say of each type parameter of the generic
    /// type with base `base`, for a check from `s` for one: the argument
    /// at the place the type puts it in `s`'s base, through the types it
    /// extends, as `String` and `Int32` for `class D<X, Y> extends J<Y,
    /// X>` from a `J<Int, String>`; `None` where `s`'s arguments don't
    /// give it, as for `class E<X, Y> extends K<X>`'s `Y` from a `K<Int>`.
    pub(super) fn checked_args(&mut self, s: TypeId, base: TypeId) -> Vec<Option<TypeId>> {
        let formals = self.base_formals(base);
        let types = &mut self.typing.types;
        let own: Vec<TypeId> = formals.iter().map(|&f| types.param(f)).collect();
        if own.is_empty() {
            return Vec::new();
        }
        let target = types.intern(TypeData::Applied {
            base,
            args: own.clone(),
        });
        let at = match types.supertype_as(target, types.base(s)) {
            Some(lifted) => types.args(lifted).to_vec(),
            None => Vec::new(),
        };
        let have = types.args(s);
        (own.iter())
            .map(|p| (at.iter().position(|a| a == p)).and_then(|i| have.get(i).copied()))
            .collect()
    }

    /// Whether `subject as target` may bubble: when it's allowed and
    /// checks something, a downcast or that the subject isn't null, and
    /// Kotlin Temper can't fold it. Not where either type isn't fully
    /// known. Null passes a nullable target, as `x as T?`.
    pub(super) fn cast_bubbles(&mut self, args: &[NodeId]) -> bool {
        let &[subject, target] = args else {
            return false;
        };
        if self.may_fold(subject, 0) {
            return false;
        }
        let written = target;
        let target = self.strip_nullable(target);
        let s = self.known_type(subject);
        let s_inner = self.non_null(s);
        let s_judged = self.typing.types.upper(s_inner);
        let t = self.eval_type(target);
        let never = matches!(self.typing.types.get(t), TypeData::NeverOf(_));
        if never || !self.is_nominal(s_judged) || !self.is_nominal(t) {
            return false;
        }
        let types = &self.typing.types;
        if self.is_concrete(s_judged)
            && self.is_concrete(t)
            && types.base(s_judged) != types.base(t)
        {
            return false;
        }
        if self.rtti_subtype(s_inner, t) == Some(true) {
            return s != s_inner && target == written;
        }
        // Not where the check is an error.
        !self.typing.types.no_downcast(t)
            && self.rtti_subtype(t, s_judged) == Some(true)
            && !self.introduces_args(s_judged, t)
            && !self.connected_apart(s_judged, t)
    }

    /// Whether `t` is a `@connected` type, core's or a user's, that a
    /// downcast from `s` can't check for, as Kotlin Temper's
    /// `IllegalRttiCheckConnected` finds them: several Temper types may
    /// connect to one host type, so only a sealed `s`, which tells its
    /// subtypes apart, may check for one, and only one that reaches it
    /// through sealed supertypes, as `DoneResult<T>` from
    /// `GeneratorResult<T>`. Not a type core marks `@mayDowncastTo`, which
    /// says itself whether it may be checked for.
    fn connected_apart(&mut self, s: TypeId, t: TypeId) -> bool {
        let (s, t) = (self.typing.types.base(s), self.typing.types.base(t));
        let Some((true, _, None)) = self.declared_as(t) else {
            return false;
        };
        let sealed =
            |this: &Self, t: TypeId| this.declared_as(t).is_some_and(|(_, sealed, _)| sealed);
        if !sealed(self, s) {
            return true;
        }
        // From `t` up to `s` through sealed supertypes only.
        let mut stack = vec![t];
        let mut seen = Vec::new();
        while let Some(at) = stack.pop() {
            if at == s {
                return false;
            }
            if seen.contains(&at) {
                continue;
            }
            seen.push(at);
            let ups = self.direct_supers(at);
            stack.extend(ups.into_iter().filter(|&up| sealed(self, up)));
        }
        true
    }

    /// What a class's, interface's, or builtin type's declaration says of
    /// it: whether it's `@connected` and `sealed`, and what its
    /// `@mayDowncastTo` says, if core marks it.
    fn declared_as(&self, t: TypeId) -> Option<(bool, bool, Option<bool>)> {
        let types = &self.typing.types;
        match *types.get(t) {
            TypeData::Class(symbol) => self.type_decl(symbol).map(|c| {
                let data = self.lib.tree.data(c);
                (data & CLASS_CONNECTED != 0, data & CLASS_SEALED != 0, None)
            }),
            _ => (types.builtin_name(t))
                .and_then(super::core_shape)
                .map(|shape| (shape.connected, shape.sealed, shape.may_downcast)),
        }
    }

    /// The bases of the types a class, interface, or builtin type
    /// directly extends, as `GeneratorResult` for `DoneResult`.
    fn direct_supers(&mut self, t: TypeId) -> Vec<TypeId> {
        let types = &mut self.typing.types;
        match *types.get(t) {
            TypeData::Class(symbol) => match types.class_info(symbol) {
                Some(info) => info
                    .supers
                    .clone()
                    .into_iter()
                    .map(|up| types.base(up))
                    .collect(),
                None => Vec::new(),
            },
            _ => {
                let up = (types.builtin_name(t)).and_then(crate::types::builtin_supertype);
                let index = up.and_then(|up| TYPES.iter().position(|&n| n == up));
                index.map(|i| types.builtin(i as u8)).into_iter().collect()
            }
        }
    }

    /// An expression's type, or for a name Kotlin Temper folds to a
    /// literal, as `s` after `let s: AnyValue = "a"`, the literal's type,
    /// as Kotlin checks that. Not one it might fold to an object, as
    /// after `let s: I = new C()`, which it may not.
    fn folded_type(&mut self, node: NodeId, depth: u32) -> TypeId {
        let tree = &self.lib.tree;
        let decl = (self.scopes.resolved(node))
            .filter(|_| tree.kind(node) == NodeKind::RightName && depth < 8)
            .and_then(|b| self.scopes.symbol(b).decl)
            .filter(|&decl| tree.kind(decl) == NodeKind::Let);
        match decl.and_then(|decl| core::let_parts(tree, decl).2) {
            Some(init)
                if matches!(tree.kind(init), NodeKind::Value | NodeKind::RightName)
                    && self.may_fold(node, 0) =>
            {
                self.folded_type(init, depth + 1)
            }
            _ => self.known_type(node),
        }
    }

    /// `t` without its `?`, as `String` for `String?`.
    pub(super) fn non_null(&self, t: TypeId) -> TypeId {
        match self.typing.types.get(t) {
            TypeData::Nullable(inner) => *inner,
            _ => t,
        }
    }

    /// A type expression without its `?`, as `String` for `String?`.
    pub(super) fn strip_nullable(&self, node: NodeId) -> NodeId {
        let tree = &self.lib.tree;
        match tree.children(node) {
            &[callee, inner]
                if tree.kind(node) == NodeKind::Call
                    && self.scopes.resolved_builtin(callee)
                        == Some(Builtin::Function(Function::Nullable)) =>
            {
                inner
            }
            _ => node,
        }
    }

    /// Whether these checks reason about a type: one fully known (a
    /// builtin type, a class or interface, a generic type given arguments,
    /// or a function type), other than null's and `Never`, and not a type
    /// parameter's.
    fn is_nominal(&self, t: TypeId) -> bool {
        let types = &self.typing.types;
        t != NEVER && t != NULL && types.is_known(t) && !matches!(types.get(t), TypeData::Param(_))
    }

    /// Whether no other type's values can be a `t`'s: a builtin class
    /// (not `AnyValue`), or a class, which Temper doesn't let other
    /// classes extend, or a generic type whose base is one of those.
    fn is_concrete(&self, t: TypeId) -> bool {
        let types = &self.typing.types;
        match *types.get(types.base(t)) {
            TypeData::Class(symbol) => self
                .type_decl(symbol)
                .is_some_and(|c| self.lib.tree.data(c) & CLASS_INTERFACE == 0),
            _ => types.is_builtin_class(t),
        }
    }

    /// Whether `a` is a subtype of `b`, by declarations only, as Kotlin
    /// Temper's checks see it: `AnyValue` is no other type's, nor `Void`
    /// an `AnyValue`, nor `Bubble`, as core says
    /// ([`crate::types::Types::is_subtype`]), though Kotlin's checks
    /// allow `is Bubble`.
    fn rtti_subtype(&mut self, a: TypeId, b: TypeId) -> Option<bool> {
        match (a, b) {
            _ if a == b => Some(true),
            (ANY_VALUE, _) | (VOID, ANY_VALUE) => Some(false),
            _ => self.typing.types.is_subtype(a, b),
        }
    }

    /// The name and bound of the type parameter a type expression names,
    /// itself or through an alias, if it does: `AnyValue` for none, or
    /// the one type it `extends`, if typing knows it.
    fn type_param_bound(&mut self, node: NodeId) -> Option<(String, TypeId)> {
        let t = self.eval_type(node);
        let TypeData::Param(symbol) = *self.typing.types.get(t) else {
            return None;
        };
        // One with no bound may be any value's (`no-implicit-bound`).
        let bound = match self.declared_bound(symbol) {
            UNKNOWN if self.type_param_decl(symbol).is_some() => ANY_VALUE,
            bound => bound,
        };
        let name = self
            .lib
            .names
            .get(self.scopes.symbol(symbol).name)
            .to_string();
        self.typing.types.is_known(bound).then_some((name, bound))
    }
}
