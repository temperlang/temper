//! Named `@fun` interfaces as nominal types (notes/typing.md, "Fun
//! interfaces"): a function literal, or a reference to a declared
//! function or method, takes the interface its place wants, as Java types
//! a lambda or a method reference, and one where no interface is wanted
//! is an error (F5 `target-typed-values`); a value of one `@fun`
//! interface where another is wanted is an error that suggests the
//! conversion, `Check(p)` (F4 `strictly-nominal`, F7
//! `explicit-conversion`); and a `@fun` interface's declaration keeps to
//! the rules Kotlin Temper documents for one (its `FunDecorator.kt`), as
//! is and as checks do.

use crate::builtins::{Builtin, Function};
use crate::core::{self, CLASS_FUN, MEMBER_STATIC, ROLE_GETTER, ROLE_MASK, ROLE_METHOD};
use crate::core::{ROLE_CONSTRUCTOR, ROLE_SETTER};
use crate::library::{FunRule, Level, Message};
use crate::scope::{SymbolId, SymbolKind};
use crate::settle::{Fact, Settle, Settled};
use crate::types::{ANY_VALUE, Solution, TypeData, TypeId, UNKNOWN};
use std::collections::HashSet;
use temper_syntax::tree::{NodeId, NodeKind, Span};

/// A reference to a generic function or method as a value
/// ([`Settle::generic_reference`]).
pub(super) struct GenericRef {
    /// Its signature, with its own type parameters as written, and a
    /// method's receiver's type arguments put in.
    pub sig: TypeId,
    /// Its own type parameters.
    pub formals: Vec<SymbolId>,
    /// The type arguments written for it, if any.
    pub given: Vec<NodeId>,
    /// The reference without them: `id`, or `C.make`.
    base: NodeId,
}

/// A generic function's reference's type arguments, given or solved
/// ([`Settle::reference_type_args`]), with the `@fun` interface wanted,
/// if one is.
struct Specialized {
    type_args: Vec<TypeId>,
    interface: Option<TypeId>,
}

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
        let explicit = self.angle_parts(node).is_some();
        if !explicit && !matches!(self.typing.types.get(t), TypeData::Fn { .. }) {
            return Ok(t);
        }
        if let Some(r) = self.generic_reference(node, forced)? {
            return self.target_generic(node, r, forced);
        }
        if explicit {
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

    /// A reference to a generic function or method as a value (F5
    /// `target-typed-values`), as `id`, `C.make`, `c.pick`, or
    /// `id<Int>`, its type arguments given, but not a callee, nor the
    /// `id` in `id<Int>`.
    pub(super) fn generic_reference(
        &mut self,
        node: NodeId,
        forced: bool,
    ) -> Result<Option<GenericRef>, Fact> {
        let tree = &self.lib.tree;
        let parent = self
            .typing
            .parent(node)
            .filter(|&p| tree.kind(p) == NodeKind::Call);
        if parent.is_some_and(|p| {
            let children = tree.children(p);
            children.first() == Some(&node)
                || (children.get(1) == Some(&node) && self.angle_parts(p).is_some())
        }) {
            return Ok(None);
        }
        let (base, given) = self.angle_parts(node).unwrap_or((node, Vec::new()));
        if let Some(f) = self.generic_fn(base) {
            let sig = self.fn_signature(f);
            let formals = self.own_formals(f);
            return Ok(Some(GenericRef {
                sig,
                formals,
                given,
                base,
            }));
        }
        let tree = &self.lib.tree;
        let member = match tree.kind(base) {
            NodeKind::RightName => (self.scopes.resolved(base))
                .is_some_and(|b| self.scopes.symbol(b).kind == SymbolKind::Member),
            NodeKind::Call => self.dot_parts(base).is_some(),
            _ => false,
        };
        if !member {
            return Ok(None);
        }
        Ok((self.generic_method(base, forced)?).map(|m| GenericRef {
            sig: m.sig,
            formals: m.formals,
            given,
            base,
        }))
    }

    /// `id<Int>`'s parts, `id` and its type arguments, if `node` is a
    /// generic type's or function's name given type arguments.
    fn angle_parts(&self, node: NodeId) -> Option<(NodeId, Vec<NodeId>)> {
        let tree = &self.lib.tree;
        if tree.kind(node) != NodeKind::Call {
            return None;
        }
        let (&angle, rest) = tree.children(node).split_first()?;
        let (&base, args) = rest.split_first()?;
        (self.scopes.resolved_builtin(angle) == Some(Builtin::Function(Function::Angle)))
            .then(|| (base, args.to_vec()))
    }

    /// The type of `r`, a generic function's reference at `node`,
    /// specialized (F5 `target-typed-values`) as
    /// [`Settle::reference_type_args`] says, which is kept for tmpl. It's
    /// the `@fun` interface wanted if the function so specialized fits
    /// it, else the function's type, which the place reports. With
    /// nothing wanted, or a type parameter left unsolved, which
    /// [`Settle::check_generic_reference`] reports, its type parameters
    /// are unknown, as an unsolved call's are, so it reports nothing
    /// more.
    fn target_generic(
        &mut self,
        node: NodeId,
        r: GenericRef,
        forced: bool,
    ) -> Result<TypeId, Fact> {
        let erased = self.typing.types.erase(r.sig, &r.formals);
        let Some(Specialized {
            type_args: actuals,
            interface,
        }) = self.reference_type_args(node, &r, forced)?
        else {
            return Ok(erased);
        };
        if !forced {
            self.typing.type_args.insert(node, actuals.clone());
        }
        let types = &mut self.typing.types;
        if !actuals.iter().all(|&a| types.is_known(a)) {
            return Ok(interface.unwrap_or(erased));
        }
        let specialized = types.substitute(r.sig, &r.formals, &actuals);
        Ok(match interface {
            Some(w) if types.is_subtype(specialized, w) != Some(false) => w,
            _ => specialized,
        })
    }

    /// The type arguments of `r`, a generic function's reference at
    /// `node`, as given, or else solved from the function type its place
    /// wants ([`Settle::solve_reference`]), with the `@fun` interface
    /// wanted, if one is. None with neither, or the wrong number given.
    fn reference_type_args(
        &mut self,
        node: NodeId,
        r: &GenericRef,
        forced: bool,
    ) -> Result<Option<Specialized>, Fact> {
        let wanted = (self.wanted_type(node, forced)?).map(|w| self.non_null(w));
        // A generic call's argument may want an interface it hasn't all
        // solved, as `Mapper<Int32, O>` for `ns.map(id)`: what it has
        // solved still solves the reference.
        let types = &mut self.typing.types;
        let fun = wanted.filter(|&w| types.is_fun_interface(w));
        let interface = fun.filter(|&w| types.is_known(w));
        let want_fn = match wanted {
            Some(w) if matches!(types.get(w), TypeData::Fn { .. }) => Some(w),
            _ => fun.and_then(|w| types.as_fn(w)),
        };
        if !r.given.is_empty() {
            if r.given.len() != r.formals.len() {
                return Ok(None);
            }
            let type_args = r.given.iter().map(|&t| self.eval_type(t)).collect();
            return Ok(Some(Specialized {
                type_args,
                interface,
            }));
        }
        Ok(want_fn.map(|want| Specialized {
            type_args: self.solve_reference(r, want),
            interface,
        }))
    }

    /// The type arguments of `r`, a generic function's reference, that
    /// fit it to `want`, a function type, as a call's are solved from its
    /// arguments: from `want`'s parameters first, as what it's given, one
    /// they bind two ways to the types' join, as for a call
    /// ([`crate::types::Types::unify`]), and for those they leave unknown,
    /// from its result. Unknown where neither binds one, or the
    /// parameters bind it to types that can't be told apart once joined.
    /// So `id` for a `Mapper<Int, String>` is `id<Int>`, which then
    /// doesn't fit.
    pub(super) fn solve_reference(&mut self, r: &GenericRef, want: TypeId) -> Vec<TypeId> {
        let types = &mut self.typing.types;
        let n = r.formals.len();
        let mut given = Solution::new(n);
        let (
            TypeData::Fn { params, ret, .. },
            TypeData::Fn {
                params: wanted,
                ret: result,
                ..
            },
        ) = (types.get(r.sig).clone(), types.get(want).clone())
        else {
            return given.actuals;
        };
        for (p, w) in params.iter().zip(&wanted) {
            types.unify(p.ty, w.ty, &r.formals, &mut given);
        }
        let mut late = Solution::new(n);
        types.unify(ret, result, &r.formals, &mut late);
        let mut actuals = given.actuals;
        for (i, actual) in actuals.iter_mut().enumerate() {
            if given.clash.is_some_and(|(k, ..)| k == i) {
                *actual = UNKNOWN;
            } else if *actual == UNKNOWN && late.clash.is_none_or(|(k, ..)| k != i) {
                *actual = late.actuals[i];
            }
        }
        actuals
    }

    /// A name's or member's checks as a function's reference
    /// ([`Settle::check_generic_reference`], [`Settle::check_fun_wanted`]),
    /// which find whether it's a generic one once, and only for what may
    /// be one ([`Settle::may_reference`]).
    pub(super) fn check_reference(&mut self, node: NodeId) {
        if !self.may_reference(node) {
            return;
        }
        let r = self.generic_reference(node, true).ok().flatten();
        let generic = r.is_some();
        self.check_generic_reference(node, r);
        self.check_fun_wanted(node, generic);
    }

    /// Whether `node` may be a function's reference: a name of a
    /// top-level or local declaration or of a member, a member's read
    /// (`c.m`), or one given type arguments (`id<Int>`). This rules out
    /// most names and calls more cheaply than [`Settle::generic_reference`]
    /// and [`Settle::is_fn_reference`] do.
    fn may_reference(&self, node: NodeId) -> bool {
        use Function::{Angle, Dot};
        use SymbolKind::{Local, Member, TopLevel};
        match self.lib.tree.kind(node) {
            NodeKind::RightName => {
                let kind = (self.scopes.resolved(node)).map(|b| self.scopes.symbol(b).kind);
                matches!(kind, Some(TopLevel | Local | Member))
            }
            NodeKind::Call => {
                let callee = self.lib.tree.children(node).first();
                let builtin = callee.and_then(|&c| self.scopes.resolved_builtin(c));
                matches!(builtin, Some(Builtin::Function(Dot | Angle)))
            }
            _ => false,
        }
    }

    /// Reports a generic function's reference whose type parameters the
    /// interface wanted doesn't solve, asking for type arguments, or
    /// solves outside a bound, as a call's are reported
    /// ([`Settle::check_generic_call`]).
    fn check_generic_reference(&mut self, node: NodeId, r: Option<GenericRef>) {
        let Some(r) = r else {
            return;
        };
        let Ok(Some(Specialized {
            type_args: actuals, ..
        })) = self.reference_type_args(node, &r, true)
        else {
            return;
        };
        let span = self.lib.tree.span(node);
        if let Some(i) = actuals.iter().position(|&a| !self.typing.types.is_known(a)) {
            let Ok(Some(wanted)) = self.wanted_type(node, true) else {
                return;
            };
            let name = self.lib.source_text(self.lib.tree.span(r.base)).to_string();
            let param = self.typing.types.param(r.formals[i]);
            let message = Message::FunRefUnsolved(self.show(wanted), name, self.show(param));
            self.lib.report(Level::Error, message, span);
            return;
        }
        for (&formal, &actual) in r.formals.iter().zip(&actuals) {
            let types = &mut self.typing.types;
            let param = types.param(formal);
            let bound = types.upper(param);
            let wanted = types.substitute(bound, &r.formals, &actuals);
            if types.fits_bound(actual, wanted) {
                continue;
            }
            let message = Message::TypeFormalBound(
                self.show_formal(formal),
                self.show(actual),
                self.show(bound),
            );
            self.lib.report(Level::Error, message, span);
            return;
        }
    }

    /// Whether `node` reads a declared function, as `isPos` for `let
    /// isPos(x: Int): Boolean { … }`, or a method, as `c.m` or a bare `m`
    /// in its class, but not a callee.
    pub(super) fn is_fn_reference(&mut self, node: NodeId, forced: bool) -> Result<bool, Fact> {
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
                SymbolKind::TopLevel | SymbolKind::Local => core::declared_fn(tree, decl).is_some(),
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

    /// Reports a member of a `@fun` interface's value other than a call
    /// of `apply` (F2 `only-apply`), as `p.toString()`, or `p.apply` not
    /// called, which is `p` itself.
    pub(super) fn check_fun_member(&mut self, node: NodeId) {
        let Some((object, key)) = self.dot_parts(node) else {
            return;
        };
        let Some(name) = self.lib.symbol(key) else {
            return;
        };
        let tree = &self.lib.tree;
        let callee = (self.typing.parent(node))
            .is_some_and(|p| tree.kind(p) == NodeKind::Call && tree.children(p)[0] == node);
        self.check_fun_member_of(object, name, callee, self.lib.tree.span(node));
    }

    /// [`Settle::check_fun_member`] for `object.name`, called if
    /// `callee`, reported at `span`; returns whether `object` is a `@fun`
    /// value.
    pub(super) fn check_fun_member_of(
        &mut self,
        object: NodeId,
        name: temper_syntax::names::NameId,
        callee: bool,
        span: Span,
    ) -> bool {
        let names_type = self.lib.tree.kind(object) == NodeKind::RightName
            && (self.builtin_type_named(object).is_some()
                || (self.scopes.resolved(object)).is_some_and(|b| self.type_decl(b).is_some()));
        let t = self.known_type(object);
        let t = self.non_null(t);
        if names_type || !self.typing.types.is_fun_interface(t) {
            return false;
        }
        let member = self.lib.names.get(name).to_string();
        let message = match (member == "apply", callee) {
            (true, true) => return true,
            (true, false) => {
                let text = self.lib.source_text(self.lib.tree.span(object));
                Message::FunApplyUncalled(text.to_string())
            }
            _ => Message::FunMember(self.show(t), member),
        };
        self.lib.report(Level::Error, message, span);
        true
    }

    /// Reports a function literal, `fn (…) { … }` or `{ x => … }`, that
    /// initializes a `var` without a declared type, `decl`, or a reference
    /// to a declared function or method that initializes a `let` or `var`
    /// without one: no type is wanted there, so nothing gives it its
    /// interface. An untyped `let` of a literal declares a function, as
    /// `let f(…) { … }` does (F6 `literals-in-lets`;
    /// [`core::declared_fn`]). Not an import's binding, `let { f } =
    /// import(…)`, whose value is the name it binds. Also an export whose
    /// inferred type has a function type in it, as `export let f =
    /// same(three)` makes it ([`Settle::has_fn_type`]).
    pub(super) fn check_untyped_fun_literal(&mut self, decl: NodeId, init: NodeId) {
        let tree = &self.lib.tree;
        let name_node = tree.children(decl)[0];
        let (what, at) = if tree.kind(init) == NodeKind::Fn {
            if core::declared_fn(tree, decl).is_some() || !self.is_literal_syntax(init) {
                return;
            }
            ("literal", init)
        } else if tree.span(init) == tree.span(name_node) {
            return;
        } else if self.is_fn_reference(init, true).unwrap_or(false) {
            ("reference", init)
        } else if self.exports_fn_type(decl, name_node) {
            ("value", name_node)
        } else {
            return;
        };
        let name = self.member_text(decl).to_string();
        let span = self.lib.tree.span(at);
        let message = Message::UntypedFunLiteral(name, what);
        self.lib.report(Level::Error, message, span);
    }

    /// Whether a top-level declaration is exported and its inferred type
    /// has a function type in it.
    fn exports_fn_type(&self, decl: NodeId, name: NodeId) -> bool {
        let exported = (self.scopes.resolved(name)).is_some_and(|b| {
            let symbol = self.scopes.symbol(b);
            symbol.exported && symbol.kind == SymbolKind::TopLevel
        });
        exported && (self.typing.decls.get(&decl)).is_some_and(|&t| self.has_fn_type(t, 0))
    }

    /// Reports a generic function literal, `fn<T>(…) { … }`, anywhere
    /// but as an untyped `let`'s value, where it declares a generic
    /// function (F6 `literals-in-lets`), since no function value is
    /// generic. Reports a function literal, or a reference to a declared
    /// function or method, where no `@fun` interface is wanted, which
    /// would give it its type (F5 `target-typed-values`): where
    /// `AnyValue` is wanted, in an untyped list literal, or for a type
    /// parameter nothing else solves, as `keep(f)` for `keep<T>(x: T)`.
    /// Not a conversion's argument, a callee, a builtin's block, as
    /// `doPure { … }`, a test's body, a declared function, a generator's
    /// factory, an untyped `let`'s or `var`'s value, which
    /// [`Settle::check_untyped_fun_literal`] reports by name, nor where
    /// an interface or another type it can't be is wanted, as a mismatch
    /// there is reported as one.
    pub(super) fn check_fun_wanted(&mut self, node: NodeId, generic: bool) {
        let parent = self.typing.parent(node);
        let what = match self.lib.tree.kind(node) {
            NodeKind::Fn => {
                let tree = &self.lib.tree;
                let declared = parent.is_some_and(|p| core::declared_fn(tree, p) == Some(node));
                if declared
                    || !self.is_literal_syntax(node)
                    || !core::fn_supers(tree, node).is_empty()
                {
                    return;
                }
                // Only an untyped `let`'s, which declares a function.
                if !core::type_params(tree, node).is_empty() {
                    let span = tree.span(node);
                    self.lib
                        .report(Level::Error, Message::FunGenericLiteral, span);
                    return;
                }
                "A function literal".to_string()
            }
            NodeKind::RightName | NodeKind::Call => {
                if !generic && !self.is_fn_reference(node, true).unwrap_or(false) {
                    return;
                }
                self.lib.source_text(self.lib.tree.span(node)).to_string()
            }
            _ => return,
        };
        let tree = &self.lib.tree;
        let Some(parent) = parent else {
            return;
        };
        let in_call = tree.kind(parent) == NodeKind::Call;
        let callee = in_call && tree.children(parent)[0] == node;
        // A builtin's block, as `doPure { … }`'s, but not a list's element
        // or a constructor's argument.
        let builtin = match self.scopes.resolved_builtin(tree.children(parent)[0]) {
            _ if !in_call => false,
            Some(Builtin::Function(Function::List | Function::New)) | None => false,
            Some(_) => true,
        };
        // The REPL's own functions' arguments, as `help(greet)`'s.
        let repl_special = in_call
            && (self.scopes.resolved(tree.children(parent)[0]))
                .is_some_and(|s| Some(self.scopes.symbol(s).owner) == self.repl_prelude);
        let untyped_let = tree.kind(parent) == NodeKind::Let && {
            let (_, ty, init) = core::let_parts(tree, parent);
            ty.is_none() && init == Some(node)
        };
        // A call that's an error already, as `new Predicate<Int>(f)`.
        let erroneous =
            in_call && (tree.children(parent).iter()).any(|&c| tree.kind(c) == NodeKind::Error);
        // A test's body, in the `Pair` that `test(…) { … }` makes, which
        // std's runner takes as a `TestFun` (`testing`).
        let test = (self.typing.parent(parent)).is_some_and(|p| {
            tree.kind(p) == NodeKind::Let
                && (self.tests.iter()).any(|&(_, name)| tree.children(p).first() == Some(&name))
        });
        if callee || builtin || repl_special || untyped_let || erroneous || test {
            return;
        }
        let t = self.known_type(node);
        if !matches!(self.typing.types.get(t), TypeData::Fn { .. }) {
            return;
        }
        // A conversion's argument, as `Check(isPos)`, through branches
        // too, need only fit.
        let place = self.value_place(node);
        let converts = self.lib.tree.kind(place) == NodeKind::Call
            && (self.is_conversion(place)
                || matches!(self.builtin_conversion_type(place, true), Ok(Some(_))));
        if converts {
            return;
        }
        let wanted = self.wanted_type(node, true).unwrap_or(None);
        let wanted = wanted.map(|w| self.non_null(w));
        let types = &mut self.typing.types;
        let shown = match wanted {
            // A mismatch there is reported as one.
            Some(w) if types.is_fun_interface(w) || types.is_subtype(t, w) == Some(false) => {
                return;
            }
            // A bare function type written, an error already (F1
            // `only-fun-interfaces`), as a result's `fn (Int): Int`.
            Some(w) if matches!(types.get(w), TypeData::Fn { .. }) => return,
            Some(w) if types.is_known(w) && !matches!(types.get(w), TypeData::Fn { .. }) => {
                Some(self.show(w))
            }
            _ => None,
        };
        // An argument whose parameter wants no interface: only a generic
        // call's, for a bare type parameter, as `keep(f)`; a function type
        // there is an internal one, as a macro's call has. Not one past
        // the parameters, which the call's arity error covers.
        if shown.is_none() && in_call && !self.is_list_literal(parent) {
            match self.solve_call(parent, true) {
                Ok(Some(solved)) if self.has_param_for(&solved, node) => {}
                _ => return,
            }
        }
        let span = self.lib.tree.span(node);
        let message = Message::FunUnwanted(what, shown);
        self.lib.report(Level::Error, message, span);
    }

    /// Where `node`'s value goes: the node it becomes a child's value of,
    /// through blocks' last statements, `if`s' branches, and `orelse`s,
    /// as a conversion `Check(if (c) { f } else { g })` takes `f`'s.
    fn value_place(&self, node: NodeId) -> NodeId {
        let mut child = node;
        while let Some(parent) = self.typing.parent(child) {
            let tree = &self.lib.tree;
            let children = tree.children(parent);
            let passes = match tree.kind(parent) {
                NodeKind::Block => children.last() == Some(&child),
                NodeKind::If => children.len() == 3 && children[0] != child,
                NodeKind::Orelse => true,
                _ => false,
            };
            if !passes {
                return parent;
            }
            child = parent;
        }
        child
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
    /// a type, as function types are named (F1 `only-fun-interfaces`).
    /// It's still typed as the function type it would be, so checking
    /// goes on.
    pub(super) fn check_bare_fn_type(&mut self, call: NodeId) {
        let tree = &self.lib.tree;
        let Some(&callee) = tree.children(call).first() else {
            return;
        };
        if self.scopes.resolved_builtin(callee) != Some(Builtin::Function(Function::FnType)) {
            return;
        }
        let span = self.lib.tree.span(call);
        let written = self.lib.source_text(span).to_string();
        self.lib
            .report(Level::Error, Message::BareFnType(written), span);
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
                    self.check_apply(&name, m);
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
            return;
        }
        let Some(symbol) = self.class_symbol(class) else {
            return;
        };
        let sig = (self.typing.types.class_info(symbol)).and_then(|c| c.fun_sig);
        let Some(path) = sig.and_then(|sig| self.fun_path(sig, symbol, &mut HashSet::new())) else {
            return;
        };
        let via = path.map(|s| self.lib.names.get(self.scopes.symbol(s).name).to_string());
        let span = self.lib.tree.span(name_node);
        let message = Message::FunInterfaceRule(name, FunRule::Recursive(via));
        self.lib.report(Level::Error, message, span);
    }

    /// Reports a body on a `@fun` interface's `apply`, `m`, which is
    /// abstract, and each optional parameter of it, which hosts' function
    /// types can't have.
    fn check_apply(&mut self, name: &str, m: NodeId) {
        let tree = &self.lib.tree;
        if core::member_fn(tree, m).is_some() {
            let span = tree.span(tree.children(m)[0]);
            let message = Message::FunInterfaceRule(name.to_string(), FunRule::Body);
            self.lib.report(Level::Error, message, span);
        }
        let tree = &self.lib.tree;
        let Some(f) = core::let_parts(tree, m)
            .2
            .filter(|&f| tree.kind(f) == NodeKind::Fn)
        else {
            return;
        };
        for p in core::fn_parts(tree, f).0 {
            let tree = &self.lib.tree;
            let (param, _, default) = core::let_parts(tree, p);
            if default.is_none() {
                continue;
            }
            let span = tree.span(param);
            let written = self.lib.source_text(span).to_string();
            let message = Message::FunInterfaceRule(name.to_string(), FunRule::Optional(written));
            self.lib.report(Level::Error, message, span);
        }
    }

    /// Whether `t`, in a `@fun` interface's signature, names `target`, the
    /// interface, directly (`Some(None)`) or through another `@fun`
    /// interface's signature (`Some(Some(it))`, the first on the way),
    /// type arguments included, but not a class's members. `seen` holds
    /// the interfaces already followed.
    fn fun_path(
        &self,
        t: TypeId,
        target: SymbolId,
        seen: &mut HashSet<SymbolId>,
    ) -> Option<Option<SymbolId>> {
        let types = &self.typing.types;
        match types.get(t) {
            &TypeData::Class(s) if s == target => Some(None),
            &TypeData::Class(s) => {
                let sig = types.class_info(s).and_then(|c| c.fun_sig)?;
                seen.insert(s).then_some(())?;
                self.fun_path(sig, target, seen).map(|_| Some(s))
            }
            TypeData::Applied { base, args } => {
                (std::iter::once(base).chain(args)).find_map(|&a| self.fun_path(a, target, seen))
            }
            &(TypeData::Nullable(inner) | TypeData::NeverOf(inner)) => {
                self.fun_path(inner, target, seen)
            }
            TypeData::Fn { params, ret, .. } => (params.iter().map(|p| &p.ty))
                .chain(std::iter::once(ret))
                .find_map(|&a| self.fun_path(a, target, seen)),
            _ => None,
        }
    }
}

impl Settled {
    /// `p` in a call `p.apply(…)` of a `@fun` interface's value, which is
    /// the call `p(…)` (F2 `only-apply`), for tmpl and the interpreter.
    pub fn applied_fun(&self, call: NodeId) -> Option<NodeId> {
        let tree = &self.library.tree;
        let &callee = tree.children(call).first()?;
        if tree.kind(callee) != NodeKind::Call {
            return None;
        }
        let [dot, object, name] = *tree.children(callee) else {
            return None;
        };
        let applies = self.scopes.resolved_builtin(dot) == Some(Builtin::Function(Function::Dot))
            && self.library.symbol(name).map(|n| self.library.names.get(n)) == Some("apply");
        let t = self.typing.expr(object).filter(|_| applies)?;
        let types = &self.typing.types;
        let t = match *types.get(t) {
            TypeData::Nullable(inner) => inner,
            _ => t,
        };
        types.is_fun_interface(t).then_some(object)
    }
}
