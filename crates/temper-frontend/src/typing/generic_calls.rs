//! Calls of generic functions, solved per call (notes/typing.md, "Generic
//! calls"): `id(1)` for `let id<T>(x: T): T` binds `T` to `Int32` from
//! its argument, and `id<Int>(x)` binds it as written, so the call is an
//! `Int32`, and its arguments and `T`'s bound are checked as Kotlin
//! Temper's solver reports them. A generic class's constructor is solved
//! the same way, as a function `<T>(T) -> Box<T>`, so `new Box(1)` is a
//! `Box<Int32>`, and so is a generic method, `o.first(xs)` for
//! `first<T>(items: List<T>): T`, with its class's type parameters as
//! the receiver binds them, or a builtin type's, as `ls.map(f)` for
//! core's `Listed.map<O>`. Only calls naming a function declared by
//! `let`, a generic class, or a method are solved; the rest see a generic
//! function's own type parameters as unknown. A list literal's elements
//! are checked against the element type wanted as Kotlin's solver checks
//! them, as a call of `<listT>(listT, …) -> List<listT>`.

use crate::builtins::{Builtin, Function};
use crate::core::{self, CLASS_FUN};
use crate::library::{Level, Message};
use crate::scope::{SymbolId, SymbolKind};
use crate::settle::{Fact, Settle};
use crate::types::{ANY_VALUE, NEVER, NULL, Param, Solution, TypeData, TypeId, UNKNOWN, VOID};
use temper_syntax::ast::{Builtin as SyntaxBuiltin, Value};
use temper_syntax::tree::{NodeId, NodeKind, Span};

/// A call of a generic function, solved.
#[derive(Clone)]
pub(super) struct Solved {
    /// The function's signature, with its type parameters as written.
    sig: TypeId,
    /// Its type parameters.
    formals: Vec<SymbolId>,
    /// What each type parameter binds to at this call, unknown where the
    /// call doesn't say, or has too many type arguments.
    pub(super) actuals: Vec<TypeId>,
    /// A type parameter its arguments bind to types whose join is none of
    /// them and goes above a type core marks `@mayDowncastTo(false)`,
    /// with two of those types ([`crate::types::Types::joined_apart`]).
    clash: Option<(usize, TypeId, TypeId)>,
    /// Which type parameters an argument whose type isn't known, as an
    /// error leaves one, may bind; they stay unknown rather than take
    /// their bound ([`Settle::bind_unsolved`]).
    blocked: Vec<bool>,
    /// Each type parameter that only null is passed for, where a bare
    /// `T` is wanted, and no type argument gives; it binds to what it's
    /// solved as, made nullable, so the call still translates, and null
    /// is reported as not one ([`Settle::check_generic_args`]).
    nulled: Vec<bool>,
    /// The call.
    call: NodeId,
    /// The call's arguments, without type arguments.
    args: Vec<NodeId>,
    /// For an instance's method, the receiver's type, as
    /// [`super::members::GenericMethod::this`] says.
    this: Option<(TypeId, TypeId)>,
    /// How many type arguments the call has, as one in `id<Int>(x)`.
    type_args: usize,
    /// Whether a type argument gives each type parameter: the leading
    /// ones, or an instance extension's own ([`Settle::solve_call`]).
    by_type_arg: Vec<bool>,
    /// Each type parameter whose type argument names a generic type
    /// without its type arguments, as `List` in `id<List>(xs)`: the type
    /// argument, the type's base, and how many it takes. Such a type
    /// parameter is solved as if no type argument gave it, and must be
    /// solved as that type ([`Settle::check_bare_type_args`]).
    bare: Vec<Option<(NodeId, TypeId, usize)>>,
}

impl Solved {
    /// Whether the call's type arguments give each of its type
    /// parameters, as `id<Int>(x)`, or there are too many.
    fn has_type_args(&self) -> bool {
        self.wrong_type_arity() || (self.type_args > 0 && self.by_type_arg.iter().all(|&b| b))
    }

    /// Whether the call has more type arguments than type parameters.
    fn wrong_type_arity(&self) -> bool {
        self.type_args > self.formals.len()
    }
}

impl Settle {
    /// Solves a call of a generic function declared by `let`, as `id(1)`
    /// or `id<Int>(x)`: from its type arguments, if there are no more than
    /// the function has type parameters (else not at all), as written,
    /// but for a generic type named bare (`id<List>(xs)`); those they
    /// leave, the trailing ones, as `B` in `pair<Int>(1, "s")`, from its
    /// arguments' types
    /// ([`crate::types::Types::unify`]), one solved two different ways
    /// bound to their common supertype, as Kotlin's solver binds it, so
    /// `new Two(1, "s")` for `class Two<T>(a: T, b: T)` is a
    /// `Two<AnyValue>`. A function literal argument binds by the types it
    /// declares, if it declares its result's, as `ls.map { (x): Int => -x
    /// }` binds `O` to `Int32` (one that doesn't binds later, by its
    /// body, [`Settle::bind_literal_results`]); the
    /// arguments are matched against the parameters they're placed at, as a
    /// trailing block moves them ([`Settle::placed_params`]). `None` if
    /// the call isn't of such a function, nor of a generic class's
    /// constructor ([`Settle::generic_new`]).
    pub(super) fn solve_call(
        &mut self,
        call: NodeId,
        forced: bool,
    ) -> Result<Option<Solved>, Fact> {
        let children = self.lib.tree.children(call).to_vec();
        let Some((&callee, args)) = children.split_first() else {
            return Ok(None);
        };
        let mut this = None;
        // A `@fun` interface's `new`, which converts a function to it.
        let mut converts = None;
        let (sig, formals, type_args, args) = match self.generic_fn(callee) {
            Some(f) => {
                let Some((type_args, args)) = self.split_type_args(args) else {
                    return Ok(None);
                };
                (self.fn_signature(f), self.own_formals(f), type_args, args)
            }
            None if self.scopes.resolved_builtin(callee).is_none() => {
                let method = match self.generic_method(callee, forced)? {
                    Some(method) => Some(method),
                    None => self.core_generic_method(callee, forced)?,
                };
                let (Some(method), Some((type_args, args))) = (method, self.split_type_args(args))
                else {
                    return Ok(None);
                };
                this = method.this;
                (method.sig, method.formals, type_args, args)
            }
            None => match self.generic_new(callee, args) {
                Some((class, type_args)) => {
                    converts = (self.lib.tree.data(class) & CLASS_FUN != 0).then_some(class);
                    let formals = self.own_formals(class);
                    let params = self.constructor_type(class);
                    let made = formals.iter().map(|&f| self.type_param_type(f)).collect();
                    let made = self.generic_class_type(class, made);
                    // What its constructor `throws`, which may be one of
                    // the class's type parameters, solved per call.
                    let result = match self.constructor_error(class) {
                        Some(fail) => self.typing.types.result(made, fail),
                        None => made,
                    };
                    let sig = self.typing.types.intern(TypeData::Fn { params, result });
                    (sig, formals, type_args, args[1..].to_vec())
                }
                None if self.scopes.resolved_builtin(callee)
                    != Some(Builtin::Function(Function::New)) =>
                {
                    return Ok(None);
                }
                None => match self.core_generic_new(args) {
                    Some((method, type_args)) => {
                        let values = self.split_type_args(&args[1..]).map(|(_, v)| v);
                        let Some(values) = values else {
                            return Ok(None);
                        };
                        (method.sig, method.formals, type_args, values)
                    }
                    None => return Ok(None),
                },
            },
        };
        let TypeData::Fn { params, .. } = self.typing.types.get(sig).clone() else {
            return Ok(None);
        };
        let mut solution = Solution::new(formals.len());
        let mut blocked = vec![false; formals.len()];
        let mut nulled = vec![false; formals.len()];
        // An instance extension's call, `x.name<A>(…)`, may give only the
        // type parameters its receiver's type doesn't name, as a method's
        // own; the arguments, the receiver among them, bind the rest.
        // Otherwise type arguments give the leading type parameters. Fewer
        // than all leave out error parameters (RFC 164) first, which the
        // arguments solve, so `xs.map<String> { … }` gives `O` of
        // `listedMap<T, O, E>`.
        let types = &mut self.typing.types;
        let failing: Vec<bool> = (0..formals.len())
            .map(|k| types.fails_with(sig, &formals[k..=k]))
            .collect();
        let plain_first = |ks: Vec<usize>| -> Vec<usize> {
            let (plain, errors): (Vec<usize>, Vec<usize>) =
                ks.into_iter().partition(|&k| !failing[k]);
            plain.into_iter().chain(errors).collect()
        };
        let own: Vec<usize> = match params.first() {
            Some(receiver) if self.typing.extension_calls.contains(&call) => (0..formals.len())
                .filter(|&i| !self.typing.types.mentions(receiver.ty, &formals[i..=i]))
                .collect(),
            _ => Vec::new(),
        };
        let own_plain = own.iter().filter(|&&k| !failing[k]).count();
        let as_method = !type_args.is_empty()
            && type_args.len() != formals.len()
            && (type_args.len() == own.len() || type_args.len() == own_plain);
        let given_at: Vec<usize> = match as_method {
            true => plain_first(own),
            false if type_args.len() < formals.len() => plain_first((0..formals.len()).collect()),
            false => (0..type_args.len()).collect(),
        };
        let given = &type_args[..];
        let mut bare = vec![None; formals.len()];
        if given.len() <= formals.len() {
            for (&k, &t) in given_at.iter().zip(given) {
                bare[k] = self.bare_generic(t).map(|(base, n)| (t, base, n));
            }
        }
        let bare_count = bare.iter().flatten().count();
        let converted = match given.is_empty() {
            true => self.converted_type_args(call, converts, forced)?,
            false => None,
        };
        if let Some(wanted) = converted {
            // The function need only fit the interface wanted, so it binds
            // nothing: the place does.
            solution.actuals = wanted;
        } else if given.len() - bare_count.min(given.len()) < formals.len() {
            let placed = self.placed_params(&params, &args);
            let mut references = Vec::new();
            for (&arg, &i) in args.iter().zip(&placed) {
                let Some(param) = params.get(i) else {
                    continue;
                };
                // A generic function's reference binds once the others
                // have ([`Settle::bind_references`]).
                if let Some(r) = self.generic_reference(arg, forced)? {
                    if r.given.is_empty() {
                        references.push((r, param.ty));
                        continue;
                    }
                }
                // A function value has no type of its own (F5
                // `target-typed-values`): where the call has a type wanted,
                // that binds a bare type parameter, as `T` in `keep<T>(x:
                // T)`, as it does for `[]` and `null`, not the value.
                let bare_param = matches!(
                    self.typing.types.get(self.non_null(param.ty)),
                    TypeData::Param(_)
                );
                if bare_param
                    && (self.lib.tree.kind(arg) == NodeKind::Fn
                        || self.is_fn_reference(arg, forced)?)
                    && self.wanted_type(call, forced)?.is_some()
                {
                    continue;
                }
                // A function literal binds only by what it declares: its
                // result, and its parameters' types, if any; one in a
                // branch, as in `p ?? fn (x) { … }`, binds nothing, as its
                // type comes from the solution.
                if self.lib.tree.kind(arg) != NodeKind::Fn && self.branches_to_fn_literal(arg) {
                    continue;
                }
                let mut apart = None;
                let list = self.is_list_literal(arg);
                let t = match self.lib.tree.kind(arg) {
                    NodeKind::Fn if !self.declares_result(arg) => continue,
                    // `[]` takes its type from the solution
                    // ([`Settle::wanted_type`]), and another list literal
                    // binds by its elements' common type, as its own type
                    // is what the solution wants.
                    _ if self.is_empty_list(arg) => continue,
                    _ if list => {
                        let elements = self.lib.tree.children(arg)[1..].to_vec();
                        let mut types = Vec::with_capacity(elements.len());
                        for &element in &elements {
                            types.push(self.expr_type(element, forced)?);
                        }
                        apart = self.common_type_apart(&types).1;
                        let element = self.common_element(&elements, &types);
                        self.typing.types.list_of(element)
                    }
                    NodeKind::Fn => self.fn_type(arg),
                    // A declared function's reference binds by its own
                    // type, which the solution then targets.
                    _ if self.is_fn_reference(arg, forced)? => self.reference_type(arg, forced)?,
                    _ => self.expr_type(arg, forced)?,
                };
                let unknown = match self.lib.tree.kind(arg) {
                    NodeKind::Fn => !self.declared_known(arg, t),
                    _ => !self.typing.types.is_known(t),
                };
                let types = &mut self.typing.types;
                if unknown {
                    for (b, &formal) in blocked.iter_mut().zip(&formals) {
                        *b |= types.mentions(param.ty, &[formal]);
                    }
                }
                if t == NULL {
                    if let TypeData::Param(symbol) = *types.get(param.ty) {
                        let k = formals.iter().position(|&f| f == symbol);
                        k.into_iter().for_each(|k| nulled[k] = true);
                    }
                }
                if !list {
                    types.unify_arg(param.ty, t, &formals, &mut solution, &failing);
                    continue;
                }
                types.unify_list_literal(param.ty, t, &formals, &mut solution);
                // Elements that can't be told apart once joined, as in
                // `["a", 3]`, are a clash of what each would bind, as
                // `List<String>` and `List<Int32>` for a whole `T`.
                if let Some((a, b)) = apart {
                    let (a, b) = (types.list_of(a), types.list_of(b));
                    let (mut x, mut y) =
                        (Solution::new(formals.len()), Solution::new(formals.len()));
                    types.unify_list_literal(param.ty, a, &formals, &mut x);
                    types.unify_list_literal(param.ty, b, &formals, &mut y);
                    let k = (0..formals.len()).find(|&k| x.actuals[k] != y.actuals[k]);
                    if let Some(k) = k {
                        solution
                            .clash
                            .get_or_insert((k, x.actuals[k], y.actuals[k]));
                    }
                }
            }
            self.bind_references(&references, &formals, &mut solution, &failing);
            // Null alone doesn't bind one, which Kotlin reports where it's
            // passed for a bare `T` ([`Settle::check_generic_args`]).
            for (k, actual) in solution.actuals.iter_mut().enumerate() {
                nulled[k] &= *actual == NULL;
                if *actual == NULL {
                    *actual = UNKNOWN;
                }
            }
            self.bind_by_bounds(&formals, &mut solution);
        }
        let Solution {
            mut actuals,
            mut clash,
            ..
        } = solution;
        if given.len() <= formals.len() {
            for (&k, &t) in given_at.iter().zip(given) {
                match bare[k] {
                    // As the arguments see the type named.
                    Some((_, base, _)) => {
                        let types = &mut self.typing.types;
                        actuals[k] = types.supertype_as(actuals[k], base).unwrap_or(UNKNOWN);
                    }
                    None => actuals[k] = self.eval_type(t),
                }
            }
        }
        // Type arguments bind as written, and are never limited, even
        // where Kotlin Temper would fold a call of constants to its value
        // and ignore them, as in `id<Int>("a")`.
        let mut by_type_arg = vec![false; formals.len()];
        for &k in
            (given_at.iter().take(given.len())).filter(|&&k| k < formals.len() && bare[k].is_none())
        {
            by_type_arg[k] = true;
            nulled[k] = false;
        }
        clash = clash.filter(|&(k, ..)| !by_type_arg[k]);
        let mut solved = Solved {
            sig,
            formals,
            actuals,
            clash,
            blocked,
            nulled,
            call,
            args,
            this,
            type_args: type_args.len(),
            by_type_arg,
            bare,
        };
        // An error parameter the arguments leave unsolved is `Never<…>`,
        // so nothing passed may fail (RFC 164), unless a function literal's
        // body may solve it ([`Settle::solve_fully`]).
        if !solved.has_type_args() {
            let inferred = self.literal_formals(&solved);
            self.no_error_where(&mut solved, &inferred, false);
        }
        Ok(Some(solved))
    }

    /// Makes each error parameter of a solved call that's still unknown
    /// `Never<…>` ([`crate::types::Types::no_error`]), so the call can't
    /// fail by it; with `inferred` (by index) only where it's `inferred`.
    fn no_error_where(&mut self, solved: &mut Solved, inferred: &[bool], only: bool) {
        let types = &mut self.typing.types;
        for (k, actual) in solved.actuals.iter_mut().enumerate() {
            let unsolved = *actual == UNKNOWN && !solved.blocked[k] && inferred[k] == only;
            if unsolved && types.fails_with(solved.sig, &solved.formals[k..=k]) {
                *actual = types.no_error();
            }
        }
    }

    /// A call solved in full, for what its function literals are and
    /// whether it fails: as for its type ([`Settle::bind_wanted`]), then
    /// each error parameter from what its function literals' bodies may
    /// fail with ([`Settle::infer_literal_errors`]), or `Never<…>`, so a
    /// call can't fail where none of them may.
    pub(super) fn solve_fully(
        &mut self,
        call: NodeId,
        forced: bool,
    ) -> Result<Option<Solved>, Fact> {
        let Some(mut solved) = self.solve_call(call, forced)? else {
            return Ok(None);
        };
        self.bind_wanted(&mut solved, forced)?;
        if !solved.has_type_args() {
            self.infer_literal_errors(&mut solved, forced)?;
            let inferred = self.literal_formals(&solved);
            self.no_error_where(&mut solved, &inferred, true);
        }
        Ok(Some(solved))
    }

    /// A solved call's function literal arguments that don't declare
    /// their result (nor are generators'), each with the function type of
    /// the parameter it's placed at, as the function declares it, a
    /// `@fun` interface's as the function type it stands for.
    fn literal_params(&mut self, solved: &Solved) -> Vec<(NodeId, TypeId)> {
        let TypeData::Fn { params, .. } = self.typing.types.get(solved.sig).clone() else {
            return Vec::new();
        };
        let placed = self.placed_params(&params, &solved.args);
        let mut found = Vec::new();
        for (&arg, &i) in solved.args.iter().zip(&placed) {
            let Some(param) = params.get(i).filter(|_| self.infers_result(arg)) else {
                continue;
            };
            let ty = self.non_null(param.ty);
            if let Some(f) = self.typing.types.as_fn(ty) {
                found.push((arg, f));
            }
        }
        found
    }

    /// Whether a node is a function literal whose result comes from its
    /// body where its place doesn't say it: one without a declared result
    /// type that isn't a generator's, nor a `for … of` body, whose
    /// errors are its function's, not its loop's `forEach` call's.
    pub(super) fn infers_result(&self, f: NodeId) -> bool {
        let tree = &self.lib.tree;
        tree.kind(f) == NodeKind::Fn
            && core::fn_parts(tree, f).1.is_none()
            && core::fn_supers(tree, f).is_empty()
            && tree.data(f) & core::FN_LOOP_BODY == 0
    }

    /// Which of a solved call's type parameters (by index) its function
    /// literals without a declared result give from their bodies: those
    /// in the result of the function type such a literal is placed at,
    /// as `O` and `E` in `map`'s `Mapper<T, O, E>`, but in none of those
    /// function types' parameters, so a literal's parameters never wait
    /// for a literal's body (notes/typing.md, "Function literals' results
    /// from their bodies"). None for a call with type arguments.
    pub(super) fn literal_formals(&mut self, solved: &Solved) -> Vec<bool> {
        let n = solved.formals.len();
        let (mut in_result, mut in_params) = (vec![false; n], vec![false; n]);
        if solved.has_type_args() {
            return in_result;
        }
        for (_, f) in self.literal_params(solved) {
            let types = &self.typing.types;
            let TypeData::Fn { params, result } = types.get(f) else {
                continue;
            };
            for (k, formal) in solved.formals.iter().enumerate() {
                let only = std::slice::from_ref(formal);
                in_result[k] |= types.mentions(*result, only);
                in_params[k] |= params.iter().any(|p| types.mentions(p.ty, only));
            }
        }
        (in_result.into_iter().zip(in_params))
            .map(|(result, params)| result && !params)
            .collect()
    }

    /// Solves the error parameters still unknown that a call's function
    /// literals give ([`Settle::literal_formals`]) from what their bodies
    /// may fail with ([`Settle::literal_error`]), one literal at a time,
    /// in order. A solution outside its type parameter's bound isn't
    /// taken, so the literal is checked against the bound, as before.
    fn infer_literal_errors(&mut self, solved: &mut Solved, forced: bool) -> Result<(), Fact> {
        let inferred = self.literal_formals(solved);
        let n = solved.formals.len();
        for (arg, f) in self.literal_params(solved) {
            let TypeData::Fn { result, .. } = *self.typing.types.get(f) else {
                continue;
            };
            let Some(fail) = self.typing.types.fail(result) else {
                continue;
            };
            let types = &self.typing.types;
            let open: Vec<usize> = (0..n)
                .filter(|&k| {
                    inferred[k]
                        && solved.actuals[k] == UNKNOWN
                        && !solved.blocked[k]
                        && types.mentions(fail, &solved.formals[k..=k])
                })
                .collect();
            if open.is_empty() {
                continue;
            }
            let Some(error) = self.literal_error(arg, forced)? else {
                continue;
            };
            let mut found = Solution::new(n);
            let types = &mut self.typing.types;
            types.unify(fail, error, &solved.formals, &mut found);
            for k in open {
                if found.actuals[k] != UNKNOWN && self.fits_bound(solved, k, found.actuals[k]) {
                    solved.actuals[k] = found.actuals[k];
                }
            }
        }
        Ok(())
    }

    /// Why a function literal's place, a generic call's error
    /// parameter, can't fail, so a literal whose body may fail is an
    /// error there, at the literal: the call's type arguments give it as
    /// a `Never` ([`Message::ErrorGivenNever`]), as `E` in
    /// `apply<Int, Int, Never<Oops>>(n) { x => f(x) }`; or else its body
    /// can't give it, as the literal's parameters' types need it too
    /// ([`Settle::literal_formals`]), as `E` for `retry { again => … }`
    /// and `retry<E>(f: Retried<E>): Int throws E` with `@fun interface
    /// Retried<E>(again: Thunk<E>): Int throws E`, so it's `Never<…>`
    /// unless the call's other arguments give it
    /// ([`Message::ErrorNotInferred`]).
    pub(super) fn unfailing_place(&mut self, f: NodeId) -> Option<Message> {
        let call = self.typing.parent(f)?;
        if !self.infers_result(f) || self.lib.tree.kind(call) != NodeKind::Call {
            return None;
        }
        let solved = self.solve_call(call, false).ok()??;
        let inferred = self.literal_formals(&solved);
        let (_, t) = (self.literal_params(&solved).into_iter()).find(|&(arg, _)| arg == f)?;
        let TypeData::Fn { result, .. } = *self.typing.types.get(t) else {
            return None;
        };
        let fail = self.typing.types.fail(result)?;
        let no_error = self.typing.types.no_error();
        let has_type_args = solved.has_type_args();
        let k = (0..solved.formals.len()).find(|&k| {
            let types = &self.typing.types;
            let never = match has_type_args {
                true => matches!(
                    types.get(solved.actuals[k]),
                    TypeData::Never | TypeData::NeverOf(_)
                ),
                false => !inferred[k] && solved.actuals[k] == no_error,
            };
            never && types.mentions(fail, &solved.formals[k..=k])
        })?;
        let param = self.typing.types.param(solved.formals[k]);
        let param = self.show(param);
        Some(match has_type_args {
            true => Message::ErrorGivenNever(param, self.show(solved.actuals[k])),
            false => Message::ErrorNotInferred(param),
        })
    }

    /// Whether `actual` fits the bound of a solved call's `k`th type
    /// parameter, with what's solved put in, as
    /// [`Settle::check_generic_call`] checks it.
    fn fits_bound(&mut self, solved: &Solved, k: usize, actual: TypeId) -> bool {
        let types = &mut self.typing.types;
        let param = types.param(solved.formals[k]);
        let bound = types.upper(param);
        let wanted = types.substitute(bound, &solved.formals, &solved.actuals);
        types.fits_bound(actual, wanted)
    }

    /// The function type a function literal argument of a generic call
    /// has once the call is solved in full ([`Settle::solve_fully`]), as
    /// the parameter it's placed at gives it: with what its body gives
    /// put in. `None` if it isn't such an argument.
    pub(super) fn solved_literal_fn(
        &mut self,
        f: NodeId,
        forced: bool,
    ) -> Result<Option<TypeId>, Fact> {
        let Some(call) =
            (self.typing.parent(f)).filter(|&c| self.lib.tree.kind(c) == NodeKind::Call)
        else {
            return Ok(None);
        };
        let Some(solved) = self.solve_fully(call, forced)? else {
            return Ok(None);
        };
        let Some(index) = solved.args.iter().position(|&a| a == f) else {
            return Ok(None);
        };
        let TypeData::Fn { params, .. } = self.typing.types.get(solved.sig).clone() else {
            return Ok(None);
        };
        let placed = self.placed_params(&params, &solved.args);
        let Some(param) = params.get(placed[index]) else {
            return Ok(None);
        };
        let types = &mut self.typing.types;
        let ty = types.substitute(param.ty, &solved.formals, &solved.actuals);
        let ty = self.non_null(ty);
        Ok(self.typing.types.as_fn(ty))
    }

    /// Binds the type parameters a solved type parameter's bound names,
    /// where the arguments bind them too, by what it's solved as, as an
    /// argument would: `T` in `f(new Dog(), new Cat())` for `f<T, U
    /// extends T>(x: T, y: U)` is `Animal`, as `Cat` binds it with
    /// `Dog`. Not one nothing else binds, which the type wanted or its own
    /// bound may ([`Settle::bind_wanted`]). The last first, so a chain, as
    /// `<T, U extends T, V extends U>`, binds all the way up.
    fn bind_by_bounds(&mut self, formals: &[SymbolId], solution: &mut Solution) {
        for k in (0..formals.len()).rev() {
            let bound = self.declared_bound(formals[k]);
            let actual = solution.actuals[k];
            let types = &mut self.typing.types;
            let named: Vec<usize> = (0..formals.len())
                .filter(|&j| types.mentions(bound, &formals[j..=j]))
                .collect();
            let bindable = !named.contains(&k)
                && !named.is_empty()
                && named.iter().all(|&j| solution.actuals[j] != UNKNOWN);
            if bindable && types.is_known(actual) {
                types.unify(bound, actual, formals, solution);
            }
        }
    }

    /// Whether `call` converts a function value to a `@fun` interface,
    /// as `new Check(p)` or `new Mapper<A, B>(f)`, as `Check(p)` becomes.
    pub(super) fn is_conversion(&self, call: NodeId) -> bool {
        let tree = &self.lib.tree;
        let [callee, target, ..] = *tree.children(call) else {
            return false;
        };
        if self.scopes.resolved_builtin(callee) != Some(Builtin::Function(Function::New)) {
            return false;
        }
        let head = match *tree.children(target) {
            [angle, head, ..]
                if self.lib.value(angle) == Some(&Value::Builtin(SyntaxBuiltin::Angle))
                    || self.scopes.resolved_builtin(angle)
                        == Some(Builtin::Function(Function::Angle)) =>
            {
                head
            }
            _ => target,
        };
        let decl = self.scopes.resolved(head).and_then(|b| self.type_decl(b));
        decl.is_some_and(|d| tree.data(d) & CLASS_FUN != 0)
    }

    /// The type arguments of the interface `call` converts to, if it's a
    /// `@fun` interface `class`'s `new` without type arguments, as `new
    /// Mapper(f)`, where the same interface is wanted, as a
    /// `Mapper<String, Boolean>`: then `f` need only fit that type, as
    /// interfaces don't vary.
    fn converted_type_args(
        &mut self,
        call: NodeId,
        class: Option<NodeId>,
        forced: bool,
    ) -> Result<Option<Vec<TypeId>>, Fact> {
        let Some(class) = class else {
            return Ok(None);
        };
        let Some(wanted) = self.wanted_type(call, forced)? else {
            return Ok(None);
        };
        let wanted = self.non_null(wanted);
        let types = &self.typing.types;
        let same = match *types.get(types.base(wanted)) {
            TypeData::Class(symbol) => self.type_decl(symbol) == Some(class),
            _ => false,
        };
        let args = self.typing.types.args(wanted).to_vec();
        Ok(same.then_some(args))
    }

    /// Binds a generic call's type parameters by its arguments that are
    /// generic functions' references, each with its parameter's type, as
    /// `id` in `ns.map(id)` for `map<O>(f: Mapper<T, O>)`: each reference
    /// is solved from what the other arguments bound
    /// ([`Settle::solve_reference`]), so `id<Int32>`, and then binds as
    /// a function of that type would, so `O` is `Int32`.
    fn bind_references(
        &mut self,
        references: &[(super::fun_interfaces::GenericRef, TypeId)],
        formals: &[SymbolId],
        solution: &mut Solution,
        failing: &[bool],
    ) {
        for (r, param) in references {
            // A nullable parameter's interface, as `Mapper<Int, T>?`'s.
            let param = self.non_null(*param);
            let types = &mut self.typing.types;
            let want = types.substitute(param, formals, &solution.actuals);
            let Some(want) = types.as_fn(want) else {
                continue;
            };
            let own = self.solve_reference(r, want);
            let types = &mut self.typing.types;
            if own.iter().all(|&a| types.is_known(a)) {
                let t = types.substitute(r.sig, &r.formals, &own);
                types.unify_arg(param, t, formals, solution, failing);
            }
        }
    }

    /// Whether `arg`, one of a solved call's arguments, has a parameter
    /// to go to, where a trailing block moves it ([`Settle::placed_params`]),
    /// as one past the last doesn't ("Wrong number of arguments").
    pub(super) fn has_param_for(&mut self, solved: &Solved, arg: NodeId) -> bool {
        let TypeData::Fn { params, .. } = self.typing.types.get(solved.sig).clone() else {
            return true;
        };
        let placed = self.placed_params(&params, &solved.args);
        (solved.args.iter().zip(&placed)).any(|(&a, &i)| a == arg && i < params.len())
    }

    /// A solved call's type: its function's result's pass type with the
    /// solution put in, unknown where it isn't solved.
    pub(super) fn solved_result(&mut self, solved: &Solved) -> TypeId {
        let TypeData::Fn { result, .. } = *self.typing.types.get(solved.sig) else {
            return UNKNOWN;
        };
        let types = &mut self.typing.types;
        let result = types.substitute(result, &solved.formals, &solved.actuals);
        types.pass(result)
    }

    /// Whether a function literal declares its result type, and isn't a
    /// generator's.
    fn declares_result(&self, f: NodeId) -> bool {
        let tree = &self.lib.tree;
        core::fn_parts(tree, f).1.is_some() && core::fn_supers(tree, f).is_empty()
    }

    /// Whether what a function literal declares is known in `t`, its
    /// type: its result, and each parameter's type it writes. One it
    /// leaves out comes from its place, so it's no error that blocks a
    /// type parameter, as `E` for `xs.filter { (x): Boolean => … }`.
    fn declared_known(&self, f: NodeId, t: TypeId) -> bool {
        let types = &self.typing.types;
        let TypeData::Fn { params, result } = types.get(t) else {
            return types.is_known(t);
        };
        let tree = &self.lib.tree;
        let (declared, ..) = core::fn_parts(tree, f);
        let written = declared
            .iter()
            .map(|&p| tree.kind(p) == NodeKind::Let && core::let_parts(tree, p).1.is_some());
        types.is_known(*result)
            && (params.iter().zip(written)).all(|(p, written)| !written || types.is_known(p.ty))
    }

    /// Binds the type parameters a solved call's arguments leave
    /// unknown, or bind in a clash, by the type its place wants, where
    /// the call's type arguments don't give them, as Kotlin Temper's
    /// solver binds them: `new ListBuilder()` where a `ListBuilder<Int>`
    /// is wanted is one, and so is `new Two(1, "s")` where a
    /// `Two<AnyValue>` is.
    pub(super) fn bind_wanted(&mut self, solved: &mut Solved, forced: bool) -> Result<(), Fact> {
        let t = self.solved_result(solved);
        if (self.typing.types.is_known(t) && solved.clash.is_none()) || solved.has_type_args() {
            return Ok(());
        }
        let Some(wanted) = self.wanted_type(solved.call, forced)? else {
            return self.bind_literal_results(solved, forced);
        };
        let TypeData::Fn { result, .. } = *self.typing.types.get(solved.sig) else {
            return Ok(());
        };
        let ret = self.typing.types.pass(result);
        let wanted = match (self.typing.types.get(wanted), self.typing.types.get(ret)) {
            (&TypeData::Nullable(inner), ret) if !matches!(ret, TypeData::Nullable(_)) => inner,
            _ => wanted,
        };
        let bindings = self.wanted_bindings(ret, wanted, &solved.formals);
        if let Some((k, ..)) = solved.clash.filter(|&(k, ..)| bindings[k] != UNKNOWN) {
            solved.actuals[k] = UNKNOWN;
            solved.clash = None;
        }
        for (actual, b) in solved.actuals.iter_mut().zip(bindings) {
            if *actual == UNKNOWN {
                *actual = b;
            }
        }
        self.bind_literal_results(solved, forced)
    }

    /// Binds each type parameter still unknown that a function literal
    /// argument without a declared result would give, its parameter's
    /// result: by the literal's result ([`Settle::literal_result`]), once
    /// the types its parameters take are solved, so `ls.map { x =>
    /// x.toString() }`, with nothing wanted, is a `List<String>`, and the
    /// literal a `fn (Int32): String`; else to its bound, as Kotlin Temper
    /// does, so `ls.map { x => console.log("") }` is a `List<AnyValue>`
    /// (notes/typing.md, "Function literals and target typing"). Not
    /// while typing those literals' bodies for this call, which ask for
    /// their parameters' types, which the call gives: there, still the
    /// bound.
    fn bind_literal_results(&mut self, solved: &mut Solved, forced: bool) -> Result<(), Fact> {
        if solved.has_type_args() {
            return Ok(());
        }
        let TypeData::Fn { params, .. } = self.typing.types.get(solved.sig).clone() else {
            return Ok(());
        };
        let placed = self.placed_params(&params, &solved.args);
        let mut open = vec![false; solved.formals.len()];
        let mut literals = Vec::new();
        for (&arg, &i) in solved.args.iter().zip(&placed) {
            let literal = self.lib.tree.kind(arg) == NodeKind::Fn && !self.declares_result(arg);
            let Some(param) = params.get(i).filter(|_| literal) else {
                continue;
            };
            // A `@fun` interface's place as the function type it stands for.
            let ty = self.non_null(param.ty);
            let Some(f) = self.typing.types.as_fn(ty) else {
                continue;
            };
            let TypeData::Fn { params, result } = self.typing.types.get(f).clone() else {
                continue;
            };
            // What it passes; what it may fail with is solved in full
            // only ([`Settle::solve_fully`]).
            let ret = self.typing.types.pass(result);
            for (k, &formal) in solved.formals.iter().enumerate() {
                open[k] |=
                    solved.actuals[k] == UNKNOWN && self.typing.types.mentions(ret, &[formal]);
            }
            literals.push((arg, params, ret));
        }
        let call = solved.call;
        if open.contains(&true) && !self.typing.typing_literal_results.contains(&call) {
            self.typing.typing_literal_results.push(call);
            let results = self.literal_results(solved, &literals, &open, forced);
            self.typing.typing_literal_results.pop();
            let Solution { actuals, clash, .. } = results?;
            for (k, t) in actuals.into_iter().enumerate() {
                if open[k] && t != UNKNOWN {
                    solved.actuals[k] = t;
                }
            }
            // Literals' results that can't be told apart once joined clash
            // as other arguments' types do, as `Int32` and `String` from
            // `fnj(fn { 1 }, fn { "s" })`.
            if solved.clash.is_none() {
                solved.clash = clash.filter(|&(k, ..)| open[k]);
            }
        }
        let bounds = self.unsolved_as_bounds(solved);
        for (k, bound) in bounds.into_iter().enumerate() {
            if open[k] && solved.actuals[k] == UNKNOWN {
                solved.actuals[k] = bound;
            }
        }
        Ok(())
    }

    /// What function literal arguments' results bind a solved call's
    /// `open` type parameters, those only such a result gives, to, unknown
    /// where none, and any clash between them, as for other arguments
    /// ([`Settle::solve_call`]): each literal's place's function type's
    /// result, `ret`, matched against the literal's result. Only literals
    /// whose place's parameters, `params`, name no open type parameter, so
    /// the literal's parameters' types are known.
    fn literal_results(
        &mut self,
        solved: &Solved,
        literals: &[(NodeId, Vec<Param>, TypeId)],
        open: &[bool],
        forced: bool,
    ) -> Result<Solution, Fact> {
        let open_formals: Vec<SymbolId> = (solved.formals.iter().zip(open))
            .filter(|&(_, &o)| o)
            .map(|(&f, _)| f)
            .collect();
        let mut solution = Solution::new(solved.formals.len());
        for (f, params, ret) in literals {
            let types = &self.typing.types;
            if params.iter().any(|p| types.mentions(p.ty, &open_formals)) {
                continue;
            }
            if let Some(result) = self.literal_result(*f, forced)? {
                let types = &mut self.typing.types;
                types.unify(*ret, result, &solved.formals, &mut solution);
            }
        }
        Ok(solution)
    }

    /// A function literal's result without a declared type, as its body
    /// gives it: the body's result, its last expression, joined with the
    /// values its `return`s give ([`crate::types::Types::join`]), as
    /// `String` for `{ x => if (x > 1) { return "big"; } x.toString() }`.
    /// `None` where that's not a known type, or is `Void` or only null.
    fn literal_result(&mut self, f: NodeId, forced: bool) -> Result<Option<TypeId>, Fact> {
        let Some(body) = core::fn_parts(&self.lib.tree, f).2 else {
            return Ok(None);
        };
        let mut result = self.expr_type(body, forced)?;
        let mut stack = self.lib.tree.children(body).to_vec();
        while let Some(node) = stack.pop() {
            let tree = &self.lib.tree;
            match tree.kind(node) {
                NodeKind::Fn => continue,
                NodeKind::Return if NodeId(tree.data(node)) == f => {
                    let t = match tree.children(node).first() {
                        Some(&value) => self.expr_type(value, forced)?,
                        None => VOID,
                    };
                    result = self.typing.types.join(result, t);
                }
                _ => stack.extend_from_slice(tree.children(node)),
            }
        }
        let types = &self.typing.types;
        let usable = types.is_known(result) && !matches!(result, VOID | NULL | NEVER);
        Ok(usable.then_some(result))
    }

    /// Checks a call of a generic function, as Kotlin Temper's solver
    /// does, at its positions: a type parameter its arguments bind two
    /// ways whose join would go above a type core marks
    /// `@mayDowncastTo(false)`, "T is bound to both Int32 and String, which
    /// can't be told apart once joined; give T explicitly", at the call,
    /// which Kotlin accepts; a type parameter bound to a type outside
    /// its bound, "Type formal <T extends Animal> cannot bind to Int32
    /// which does not fit upper bounds [Animal]", at the call; the wrong
    /// number of arguments, "No callee matches inputs [Int32] among [<T
    /// extends AnyValue>(T, Int32) -> T]", at the call; and arguments
    /// that don't fit the solved signature, "Actual arguments do not match
    /// signature: <T extends AnyValue>(T, Int32) -> T expected [String,
    /// Int32], but got [Int32, String]", from the first that doesn't to
    /// the last. And more type arguments than type parameters, "pick
    /// takes 1 type argument, as pick<T>", at the call, which Kotlin
    /// misses; its type parameters stay unknown. Returns
    /// whether the call was of a generic function.
    pub(super) fn check_generic_call(&mut self, call: NodeId) -> bool {
        let Ok(Some(mut solved)) = self.solve_call(call, false) else {
            return false;
        };
        // Checked against the solution that types the call, with what its
        // arguments leave unknown bound by the type wanted, as `T` in `let
        // b: Box<List<String>> = new Box(["a", 3])`.
        if self.bind_wanted(&mut solved, false).is_err() {
            return true;
        }
        let span = self.lib.tree.span(call);
        if solved.wrong_type_arity() {
            let name = self.callee_name(call);
            let message =
                Message::TypeArityMismatch(name, self.formal_names(&solved.formals), None);
            self.lib.report(Level::Error, message, span);
            return true;
        }
        // The number of arguments first, as an error parameter they don't
        // solve is `Never<…>`, which may be outside its bound.
        let TypeData::Fn { params, .. } = self.typing.types.get(solved.sig) else {
            return false;
        };
        let required = params.iter().filter(|p| !p.optional).count();
        if !(required..=params.len()).contains(&solved.args.len()) {
            self.check_generic_args(&solved);
            return true;
        }
        if self.check_bare_type_args(&solved) {
            return true;
        }
        if let Some((k, a, b)) = solved.clash {
            let formal = self.formal_type(solved.formals[k]);
            let message = Message::JoinedApart(self.show(formal), self.show(a), self.show(b));
            self.lib.report(Level::Error, message, span);
            return true;
        }
        if self.check_unbindable(&solved) {
            return true;
        }
        for (&formal, &actual) in solved.formals.iter().zip(&solved.actuals) {
            let bound = self.declared_bound(formal);
            let types = &mut self.typing.types;
            // A bound may name the call's own type parameters, as `K
            // extends MapKey<K>` or `U extends T` do, so it's checked with
            // what they're bound to put in; the message shows it as
            // declared.
            let wanted = types.substitute(bound, &solved.formals, &solved.actuals);
            // As Kotlin's check, a nullable type fits `AnyValue`, so `new
            // PromiseBuilder<String?>()` and `f<Int?>(null)` for `<T
            // extends AnyValue>` (or `<T>`) pass.
            if types.fits_bound(actual, wanted) {
                continue;
            }
            let message = Message::TypeFormalBound(
                self.show_formal(formal),
                self.show(actual),
                self.show(bound),
            );
            self.lib.report(Level::Error, message, span);
            return true;
        }
        self.check_generic_args(&solved);
        self.note_error_args(&solved);
        true
    }

    /// Notes a solved call's error parameters, solved in full
    /// ([`Settle::solve_fully`]), if its function has any: what its
    /// function literals' bodies may fail with counts there, which the
    /// call's type doesn't need
    /// ([`Typing::type_args`](super::Typing::type_args)).
    fn note_error_args(&mut self, solved: &Solved) {
        let types = &mut self.typing.types;
        let failing: Vec<usize> = (0..solved.formals.len())
            .filter(|&k| types.fails_with(solved.sig, &solved.formals[k..=k]))
            .collect();
        if failing.is_empty() {
            return;
        }
        let Ok(Some(full)) = self.solve_fully(solved.call, false) else {
            return;
        };
        let args = failing.into_iter().map(|k| (k, full.actuals[k])).collect();
        self.typing.error_args.insert(solved.call, args);
    }

    /// Reports a type argument that names a generic type without its type
    /// arguments, as `List` in `id<List>(1)`, where neither the call's
    /// arguments nor the type wanted solve its type parameter as that
    /// type: "List takes 1 type argument, as List<T>", at it, as for such
    /// a type written elsewhere ([`Settle::check_bare_generics`]).
    /// Returns whether it reported one.
    fn check_bare_type_args(&mut self, solved: &Solved) -> bool {
        let mut reported = false;
        for (k, bare) in solved.bare.iter().enumerate() {
            let Some((arg, base, _)) = *bare else {
                continue;
            };
            let actual = solved.actuals[k];
            let types = &self.typing.types;
            if types.is_known(actual) && types.base(actual) == base {
                continue;
            }
            // Named as a type, so `bare_generic` found it.
            let Some(message) = self.type_arity_mismatch(arg, None) else {
                continue;
            };
            let span = self.lib.tree.span(arg);
            self.lib.report(Level::Error, message, span);
            reported = true;
        }
        reported
    }

    /// Reports a solved call with a type parameter that nothing binds and
    /// that can't take its bound, which names it, as `T` in `none()` for
    /// `none<T extends Ord<T>>(): List<T>`, as Kotlin Temper does: "Could
    /// not infer type actuals for <T extends Ord<T>>() -> List<T> given []
    /// in context unknown", at the call, with the type wanted as the
    /// context. Not one an argument whose type isn't known may bind.
    /// Returns whether it reported it.
    fn check_unbindable(&mut self, solved: &Solved) -> bool {
        let mut bound = solved.clone();
        self.bind_unsolved(&mut bound);
        // Not an error parameter, which is solved in full only
        // ([`Settle::solve_fully`]).
        let types = &mut self.typing.types;
        let unbound = (0..bound.formals.len()).any(|k| {
            bound.actuals[k] == UNKNOWN
                && !bound.blocked[k]
                && !types.fails_with(bound.sig, &bound.formals[k..=k])
        });
        if !unbound {
            return false;
        }
        let this = solved.this.map(|(_, actual)| actual);
        let args: Vec<TypeId> = solved.args.iter().map(|&a| self.known_type(a)).collect();
        let given: Vec<String> = this
            .iter()
            .chain(&args)
            .map(|&t| self.show_listed(t))
            .collect();
        let context = match self.wanted_type(solved.call, false) {
            Ok(Some(t)) => self.show(t),
            _ => "unknown".to_string(),
        };
        let sig = self.show_generic_sig(solved);
        let message = Message::CouldNotInfer(sig, format!("[{}]", given.join(", ")), context);
        let span = self.lib.tree.span(solved.call);
        self.lib.report(Level::Error, message, span);
        true
    }

    /// Reports a generic call's arguments that don't fit what the type
    /// its place wants binds, as Kotlin Temper's solver does, where `let
    /// xs: List<String> = wrap(1)` is "Actual arguments do not match
    /// signature: <T extends AnyValue>(T) -> List<T> expected [String],
    /// but got [Int32]", at the argument, rather than an error at the
    /// place. Only where the call's result isn't a bare type parameter
    /// (`T` or `T?`), which Kotlin solves from the arguments, and for the
    /// type parameters the call's type arguments don't give. Returns
    /// whether it reported an error.
    pub(super) fn check_generic_wanted(&mut self, call: NodeId, wanted: TypeId) -> bool {
        let Ok(Some(mut solved)) = self.solve_call(call, false) else {
            return false;
        };
        let TypeData::Fn { result, .. } = *self.typing.types.get(solved.sig) else {
            return false;
        };
        let ret = self.typing.types.pass(result);
        let types = &mut self.typing.types;
        let bare = match *types.get(ret) {
            TypeData::Nullable(inner) => matches!(types.get(inner), TypeData::Param(_)),
            TypeData::Param(_) => true,
            _ => false,
        };
        if bare || solved.has_type_args() {
            return false;
        }
        let mut any = false;
        let bindings = self.wanted_bindings(ret, wanted, &solved.formals);
        for (k, (actual, b)) in solved.actuals.iter_mut().zip(bindings).enumerate() {
            if !solved.by_type_arg[k] && b != UNKNOWN {
                *actual = b;
                any = true;
            }
        }
        any && self.check_generic_args(&solved)
    }

    /// What the type wanted where a generic call's value goes binds each
    /// of its type parameters to, its result `ret` matched against it part
    /// by part, unknown where it binds none.
    fn wanted_bindings(
        &mut self,
        ret: TypeId,
        wanted: TypeId,
        formals: &[SymbolId],
    ) -> Vec<TypeId> {
        let types = &mut self.typing.types;
        // `List<T>` where a `Listed<String>` is wanted is a `Listed<T>`.
        let ret = types.as_supertype(ret, wanted);
        let mut solution = Solution::new(formals.len());
        types.unify(ret, wanted, formals, &mut solution);
        solution.actuals
    }

    /// The parameters of a generic call that has a function literal
    /// argument, with what's solved put in, as Kotlin Temper types the
    /// literal once it has solved the call: each type parameter from the
    /// other arguments and type arguments ([`Settle::solve_call`]), and
    /// what they leave unknown, but for those type arguments give, from
    /// the type its place wants, which binds first where the call's
    /// result isn't a bare type parameter, as for
    /// [`Settle::check_generic_wanted`]; unknown where none of them says.
    /// `None` if the call isn't solved.
    pub(super) fn wanted_literal_arg(
        &mut self,
        call: NodeId,
        forced: bool,
    ) -> Result<Option<Vec<Param>>, Fact> {
        let Some(mut solved) = self.solve_call(call, forced)? else {
            return Ok(None);
        };
        let TypeData::Fn { params, result } = self.typing.types.get(solved.sig).clone() else {
            return Ok(None);
        };
        let ret = self.typing.types.pass(result);
        let wanted = match solved.has_type_args() {
            true => None,
            false => self.wanted_type(call, forced)?,
        };
        if let Some(wanted) = wanted {
            let types = &self.typing.types;
            let bare = matches!(types.get(self.non_null(ret)), TypeData::Param(_));
            let bindings = self.wanted_bindings(ret, wanted, &solved.formals);
            for (k, (actual, b)) in solved.actuals.iter_mut().zip(bindings).enumerate() {
                if !solved.by_type_arg[k] && b != UNKNOWN && (*actual == UNKNOWN || !bare) {
                    *actual = b;
                }
            }
        }
        self.bind_literal_results(&mut solved, forced)?;
        let types = &mut self.typing.types;
        Ok(Some(
            (params.iter())
                .map(|p| Param {
                    ty: types.substitute(p.ty, &solved.formals, &solved.actuals),
                    optional: p.optional,
                })
                .collect(),
        ))
    }

    /// Reports a list literal's elements that don't fit the element type
    /// of the list its place wants, as Kotlin Temper's solver does for
    /// what it sees as a call of `<listT extends AnyValue>(listT, listT)
    /// -> List<listT>`, so `let xs: List<String> = [1, "a"]` is "Actual
    /// arguments do not match signature: <listT extends AnyValue>(listT,
    /// listT) -> List<listT> expected [String, String], but got [Int32,
    /// String]", at the `1`. Returns whether it reported an error.
    pub(super) fn check_list_wanted(&mut self, list: NodeId, wanted: TypeId) -> bool {
        let Some(element) = self.wanted_element(wanted) else {
            return false;
        };
        let formal = match self.typing.list_formal {
            Some(formal) => formal,
            None => {
                let name = self.lib.names.intern("listT");
                let formal = self.scopes.unnamed_type_param(name);
                self.typing.types.set_bound(formal, ANY_VALUE);
                self.typing.list_formal = Some(formal);
                formal
            }
        };
        let args = self.lib.tree.children(list)[1..].to_vec();
        let types = &mut self.typing.types;
        let param = types.param(formal);
        let result = types.list_of(param);
        let params = vec![
            Param {
                ty: param,
                optional: false,
            };
            args.len()
        ];
        let sig = types.intern(TypeData::Fn { params, result });
        self.check_generic_args(&Solved {
            sig,
            formals: vec![formal],
            actuals: vec![element],
            clash: None,
            blocked: vec![false],
            nulled: vec![false],
            call: list,
            args,
            this: None,
            // The element type wanted gives `listT`, as a type argument
            // would, so a null that doesn't fit it misfits as any element
            // does, as Kotlin reports it.
            type_args: 1,
            by_type_arg: vec![true],
            bare: vec![None],
        })
    }

    /// Reports a solved call's arguments that don't fit its signature
    /// with the solution put in, as [`Settle::check_generic_call`] says.
    /// Returns whether it reported an error.
    fn check_generic_args(&mut self, solved: &Solved) -> bool {
        let span = self.lib.tree.span(solved.call);
        let TypeData::Fn { params, .. } = self.typing.types.get(solved.sig).clone() else {
            return false;
        };
        // Each argument as it's placed, as a trailing block moves; a
        // function literal's type is what it declares, with the rest from
        // its place ([`Settle::literal_type`]), so it's checked as far as
        // it declares types.
        let placed = self.placed_params(&params, &solved.args);
        let arg_types: Vec<TypeId> = solved.args.iter().map(|&a| self.known_type(a)).collect();
        let required = params.iter().filter(|p| !p.optional).count();
        if !(required..=params.len()).contains(&solved.args.len()) {
            // As for any call, where an argument's type isn't known, as a
            // function literal's past the parameters.
            let message = match arg_types.iter().all(|&t| self.typing.types.is_known(t)) {
                true => {
                    let this = solved.this.map(|(_, actual)| actual);
                    let inputs: Vec<String> = (this.iter().chain(&arg_types))
                        .map(|&t| self.show_listed(t))
                        .collect();
                    let among = self.show_generic_sig(solved);
                    Message::NoCalleeMatches(inputs.join(", "), among)
                }
                false => Message::ArityMismatch(params.len()),
            };
            self.lib.report(Level::Error, message, span);
            return true;
        }
        // Kotlin's solver binds a type parameter that no argument binds to
        // its bound, so `ls.map(1)` wants a `fn (Int32): AnyValue`; but
        // tempest doesn't bind one for `Void`, which Kotlin reports
        // otherwise, nor for an argument whose type it doesn't know.
        let bounds = self.unsolved_as_bounds(solved);
        let plain = (arg_types.iter()).all(|&t| self.typing.types.is_known(t) && t != VOID);
        let checked: Vec<TypeId> = (0..bounds.len())
            .map(|i| match solved.actuals[i] {
                UNKNOWN if plain => bounds[i],
                actual => actual,
            })
            .collect();
        // Null passed for a bare `T`, which it doesn't bind, where `T` is
        // solved as a type that isn't nullable, its bound if nothing else
        // binds it: "Expected subtype of AnyValue, but got AnyValue?" for
        // `id(null)`, at the null, as Kotlin reports it. Not for `T` as
        // type arguments give it, which misfits as any other argument.
        let mut reported = false;
        let mut nulls = vec![false; solved.args.len()];
        for (i, &p) in placed.iter().enumerate() {
            let param = params.get(p).map(|p| self.typing.types.get(p.ty));
            let (NULL, Some(&TypeData::Param(symbol))) = (arg_types[i], param) else {
                continue;
            };
            let Some(k) = solved.formals.iter().position(|&f| f == symbol) else {
                continue;
            };
            let types = &mut self.typing.types;
            let t = checked[k];
            let nullable = matches!(types.get(t), TypeData::Nullable(_));
            if solved.by_type_arg[k] || !types.is_known(t) || nullable {
                continue;
            }
            self.report_null_here(solved.args[i], t);
            (nulls[i], reported) = (true, true);
        }
        // What each argument's place wants, in argument order.
        let wanted: Vec<TypeId> = (placed.iter())
            .map(|&p| {
                let types = &mut self.typing.types;
                types.substitute(params[p].ty, &solved.formals, &checked)
            })
            .collect();
        for (i, &arg) in solved.args.iter().enumerate() {
            if arg_types[i] == NULL {
                self.null_in_place(arg, wanted[i]);
            }
        }
        // A list literal whose elements have no common type, or none
        // that keeps them apart ([`Settle::list_apart`]), as `["a", 3]`,
        // is checked element by element ([`Settle::check_list_wanted`]).
        let mut done = nulls;
        for (i, &arg) in solved.args.iter().enumerate() {
            let unknown = !self.typing.types.is_known(arg_types[i]);
            if !self.is_list_literal(arg) || !(unknown || self.list_apart(arg)) {
                continue;
            }
            if self.check_list_wanted(arg, wanted[i]) {
                (done[i], reported) = (true, true);
            }
        }
        // A `Void` argument is "Void expressions cannot be used as values"
        // ([`Settle::check_not_void`]), not a mismatch too.
        let unfit: Vec<usize> = (0..wanted.len())
            .filter(|&i| {
                !done[i]
                    && !self.typing.types.is_void_like(arg_types[i])
                    && self.misfits(arg_types[i], wanted[i])
            })
            .collect();
        let (Some(&first), Some(&last)) = (unfit.first(), unfit.last()) else {
            return reported;
        };
        // A `@fun` interface's value where another's is wanted, alone.
        if let [i] = unfit[..] {
            let (arg, arg_span) = (solved.args[i], self.lib.tree.span(solved.args[i]));
            if self.check_fun_adapter(arg_types[i], wanted[i], arg, arg_span) {
                return true;
            }
        }
        // A conversion, `Mapper(f)`, as a non-generic one's is: its
        // signature is the compiler's, not one written.
        if self.is_conversion(solved.call) {
            for i in unfit {
                let (expected, got) = self.show_mismatch(wanted[i], arg_types[i]);
                let message = Message::ExpectedSubType(expected, got);
                let at = self.lib.tree.span(solved.args[i]);
                self.lib.report(Level::Error, message, at);
            }
            return true;
        }
        let span = Span {
            start: self.lib.tree.span(solved.args[first]).start,
            end: self.lib.tree.span(solved.args[last]).end,
        };
        // The arguments in their parameters' order, as a trailing block
        // moves them. Kotlin's solver gives `null` the type wanted, made
        // nullable.
        let mut order: Vec<usize> = (0..solved.args.len()).collect();
        order.sort_by_key(|&i| placed[i]);
        let got: Vec<String> = (solved.this.map(|(_, actual)| self.show(actual)).into_iter())
            .chain(order.iter().map(|&i| match arg_types[i] {
                NULL => {
                    let w = self.typing.types.nullable(wanted[i]);
                    self.show_listed(w)
                }
                t => self.show_listed(t),
            }))
            .collect();
        // It shows a type parameter it couldn't solve as its bound.
        let shown: Vec<TypeId> = (order.iter())
            .map(|&i| {
                let p = params[placed[i]].ty;
                (self.typing.types).substitute(p, &solved.formals, &bounds)
            })
            .collect();
        let expected: Vec<String> = (solved.this.map(|(declared, _)| self.show(declared)))
            .into_iter()
            .chain(shown.iter().map(|&t| self.show_listed(t)))
            .collect();
        let message = Message::SignatureMismatch(
            self.show_generic_sig(solved),
            format!("[{}]", expected.join(", ")),
            format!("[{}]", got.join(", ")),
        );
        self.lib.report(Level::Error, message, span);
        true
    }

    /// A solved call's bindings, with each type parameter it leaves
    /// unknown bound to its bound, where that's known and doesn't name the
    /// function's type parameters.
    fn unsolved_as_bounds(&mut self, solved: &Solved) -> Vec<TypeId> {
        (solved.formals.iter().zip(&solved.actuals))
            .map(|(&formal, &actual)| {
                let bound = self.formal_bound(formal);
                let types = &mut self.typing.types;
                let usable = types.is_known(bound) && !types.mentions(bound, &solved.formals);
                match (actual, usable) {
                    (UNKNOWN, true) => bound,
                    _ => actual,
                }
            })
            .collect()
    }

    /// Binds each type parameter a solved call still leaves unknown to
    /// its bound, as Kotlin Temper's solver does: the bound as declared,
    /// or `AnyValue`, with what the others bind put in, so `make(1)` and
    /// `make<Int>(1)` for `make<A, B>(a: A): P<A, B?>` are a `P<Int32,
    /// AnyValue?>`, `U` in `<T, U extends T>` binds to what `T` does, and
    /// a type parameter nothing at the call can bind (`CONTEXT` in
    /// `combine<CONTEXT extends Context, T>(x: T): T`) to its bound too.
    /// Not one that an argument whose type isn't known may bind, nor any
    /// where the call has too many type arguments, as those are errors
    /// of their own, nor one whose bound names it (`K extends
    /// MapKey<K>`).
    pub(super) fn bind_unsolved(&mut self, solved: &mut Solved) {
        if solved.wrong_type_arity() {
            return;
        }
        for k in 0..solved.formals.len() {
            // An error parameter is solved in full or not at all
            // ([`Settle::solve_fully`]), never as its bound, `Error`.
            let types = &mut self.typing.types;
            let failing = types.fails_with(solved.sig, &solved.formals[k..=k]);
            if solved.actuals[k] != UNKNOWN || solved.blocked[k] || failing {
                continue;
            }
            // Core leaves a bound it doesn't write unknown, as `T` in
            // `ListBuilder<T>` may be nullable; a call binds it to
            // `AnyValue`, which a nullable type fits as a bound.
            let bound = match self.declared_bound(solved.formals[k]) {
                UNKNOWN => ANY_VALUE,
                bound => bound,
            };
            let types = &mut self.typing.types;
            let bound = types.substitute(bound, &solved.formals, &solved.actuals);
            if types.is_known(bound) {
                solved.actuals[k] = bound;
            }
        }
        // One only null is passed for, as `T` in `id(null)`, an error, as
        // what it's solved as made nullable, which null is.
        for (actual, &nulled) in solved.actuals.iter_mut().zip(&solved.nulled) {
            if nulled && self.typing.types.is_known(*actual) {
                *actual = self.typing.types.nullable(*actual);
            }
        }
    }

    /// A solved call's function type, with the solution put in.
    pub(super) fn solved_sig(&mut self, solved: &Solved) -> TypeId {
        let types = &mut self.typing.types;
        types.substitute(solved.sig, &solved.formals, &solved.actuals)
    }

    /// Whether a value of type `s` can't be passed where a `t` is wanted,
    /// as [`Settle::check_value`] judges it.
    pub(super) fn misfits(&mut self, s: TypeId, t: TypeId) -> bool {
        if s == NULL {
            return self.is_mismatch(NULL, t);
        }
        if !self.is_mismatch(s, t) {
            return false;
        }
        match self.typing.types.get(s).clone() {
            TypeData::Nullable(inner) if !self.is_mismatch(inner, t) => t != ANY_VALUE,
            _ => true,
        }
    }

    /// The generic function a callee names: one declared by `let` (not
    /// `var`), with type parameters and no declared type.
    pub(super) fn generic_fn(&self, callee: NodeId) -> Option<NodeId> {
        let tree = &self.lib.tree;
        let mut callee = callee;
        // Through another name for it, as an import makes
        // (`listJsonAdapter` for std's).
        for _ in 0..8 {
            if tree.kind(callee) != NodeKind::RightName {
                return None;
            }
            let symbol = self.scopes.symbol(self.scopes.resolved(callee)?);
            if !matches!(symbol.kind, SymbolKind::TopLevel | SymbolKind::Local) || symbol.mutable {
                return None;
            }
            let decl = symbol.decl.filter(|&d| tree.kind(d) == NodeKind::Let)?;
            let (_, ty, init) = core::let_parts(tree, decl);
            let init = init.filter(|_| ty.is_none())?;
            if tree.kind(init) == NodeKind::RightName {
                callee = init;
                continue;
            }
            let f = Some(init).filter(|&f| tree.kind(f) == NodeKind::Fn)?;
            return (!core::type_params(tree, f).is_empty()).then_some(f);
        }
        None
    }

    /// What a generic call calls, for messages: the name of the function
    /// or method as written, as `pick` or `both` in `b.both(1, 2)`, or the
    /// type `new` makes, as `Box`.
    pub(super) fn callee_name(&mut self, call: NodeId) -> String {
        let tree = &self.lib.tree;
        let Some((&callee, args)) = tree.children(call).split_first() else {
            return "This".into();
        };
        let new = self.scopes.resolved_builtin(callee) == Some(Builtin::Function(Function::New));
        let key = match args.first() {
            // `new Box<Int, Int>(…)` names `Box`.
            Some(&made) if new => match tree.kind(made) {
                NodeKind::Call => tree.children(made).get(1).copied().unwrap_or(made),
                _ => made,
            },
            _ => self.dot_parts(callee).map_or(callee, |(_, key)| key),
        };
        let base = match new {
            true => (self.scopes.resolved(key)).and_then(|b| self.named_base(b)),
            false => None,
        };
        if let Some(base) = base {
            return self.show(base);
        }
        let name = (self.lib.name(key)).or_else(|| self.lib.symbol(key));
        name.map_or_else(|| "This".into(), |n| self.lib.names.get(n).to_string())
    }

    /// The generic class a call `new Box(…)` or `new Box<Int>(…)` makes,
    /// with its type arguments, if typing knows it: not an interface, nor
    /// one of core's builtin types.
    fn generic_new(&self, callee: NodeId, args: &[NodeId]) -> Option<(NodeId, Vec<NodeId>)> {
        if self.scopes.resolved_builtin(callee) != Some(Builtin::Function(Function::New)) {
            return None;
        }
        let tree = &self.lib.tree;
        let mut made = *args.first()?;
        // `new Alias(…)`, for `let Alias = C<Int>;`, is `new C<Int>(…)`.
        let mut aliases = 0;
        let (class, type_args) = loop {
            let (name, type_args) = match tree.kind(made) {
                NodeKind::RightName => (made, Vec::new()),
                NodeKind::Call => match tree.children(made) {
                    [angle, name, type_args @ ..]
                        if self.scopes.resolved_builtin(*angle)
                            == Some(Builtin::Function(Function::Angle)) =>
                    {
                        (*name, type_args.to_vec())
                    }
                    _ => return None,
                },
                _ => return None,
            };
            let b = self.scopes.resolved(name)?;
            match self.type_decl(b) {
                Some(class) => break (class, type_args),
                None if type_args.is_empty() && aliases < 8 => {
                    aliases += 1;
                    made = self.alias_init(b)?;
                }
                None => return None,
            }
        };
        let generic = !core::type_params(tree, class).is_empty();
        let builtin = self.declares_builtin(class);
        (generic && !builtin && super::members::is_newable(tree.data(class)))
            .then_some((class, type_args))
    }

    /// A call's type arguments, as `Int` in `f<Int>(x)`, and its other
    /// arguments; `None` if it has other symbols among them.
    pub(super) fn split_type_args(&self, args: &[NodeId]) -> Option<(Vec<NodeId>, Vec<NodeId>)> {
        let (mut type_args, mut values) = (Vec::new(), Vec::new());
        let mut rest = args;
        while let Some((&arg, more)) = rest.split_first() {
            rest = more;
            match self.lib.symbol(arg) {
                Some(key) if self.lib.names.get(key) == "typeArg" => {
                    let (&t, more) = rest.split_first()?;
                    type_args.push(t);
                    rest = more;
                }
                Some(_) => return None,
                None => values.push(arg),
            }
        }
        Some((type_args, values))
    }

    /// A generic function's type parameter's type, with its bound set
    /// ([`Settle::type_param_type`]), whatever was typed first.
    fn formal_type(&mut self, formal: SymbolId) -> TypeId {
        self.type_param_type(formal);
        self.typing.types.param(formal)
    }

    /// A type parameter with its bound, as Kotlin Temper writes it: `T
    /// extends AnyValue`, as for one of core's whose bound isn't written.
    pub(super) fn show_formal(&mut self, formal: SymbolId) -> String {
        let param = self.formal_type(formal);
        // As declared, `U extends T` too.
        let bound = match self.declared_bound(formal) {
            UNKNOWN => ANY_VALUE,
            bound => bound,
        };
        format!("{} extends {}", self.show(param), self.show(bound))
    }

    /// A generic function's type parameter's upper bound
    /// ([`crate::types::Types::upper`]), `AnyValue` for one of core's
    /// whose bound isn't written, which core leaves unknown
    /// ([`Settle::declared_bound`]).
    fn formal_bound(&mut self, formal: SymbolId) -> TypeId {
        let param = self.formal_type(formal);
        match self.typing.types.upper(param) {
            UNKNOWN => ANY_VALUE,
            bound => bound,
        }
    }

    /// A generic function's signature, as Kotlin Temper writes it: `<T
    /// extends AnyValue>(T, Int32) -> T`, with an instance's method's
    /// receiver first, `<T extends AnyValue>(Order, List<T>) -> T`.
    fn show_generic_sig(&mut self, solved: &Solved) -> String {
        let formals: Vec<String> = (solved.formals.iter())
            .map(|&f| self.show_formal(f))
            .collect();
        let TypeData::Fn { params, result } = self.typing.types.get(solved.sig).clone() else {
            return String::new();
        };
        let params: Vec<String> = (solved.this.map(|(declared, _)| declared).into_iter())
            .chain(params.iter().map(|p| p.ty))
            .map(|t| self.show_listed(t))
            .collect();
        let ret = self.show(result);
        format!("<{}>({}) -> {ret}", formals.join(", "), params.join(", "))
    }
}
