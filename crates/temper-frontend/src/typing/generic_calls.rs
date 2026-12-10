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
use crate::types::{ANY_VALUE, NEVER, NULL, Param, TypeData, TypeId, UNKNOWN, VOID, show_result};
use temper_syntax::ast::{Builtin as SyntaxBuiltin, Value};
use temper_syntax::tree::{NodeId, NodeKind, Span};

/// A call of a generic function, solved.
pub(super) struct Solved {
    /// The function's signature, with its type parameters as written.
    sig: TypeId,
    /// Its type parameters.
    formals: Vec<SymbolId>,
    /// What each type parameter binds to at this call, unknown where the
    /// call doesn't say.
    actuals: Vec<TypeId>,
    /// Whether each type parameter is unknown as the call says too much:
    /// arguments bind it two ways, or it has the wrong number of type
    /// arguments.
    ambiguous: Vec<bool>,
    /// The call.
    call: NodeId,
    /// The call's arguments, without type arguments.
    args: Vec<NodeId>,
    /// For an instance's method, the receiver's type, as
    /// [`super::members::GenericMethod::this`] says.
    this: Option<(TypeId, TypeId)>,
    /// Whether the call has type arguments, as `id<Int>(x)`.
    has_type_args: bool,
}

impl Settle {
    /// Solves a call of a generic function declared by `let`, as `id(1)`
    /// or `id<Int>(x)`: from its type arguments, if there are as many as
    /// the function has type parameters (else not at all), unless Kotlin
    /// Temper would fold the call; otherwise from its arguments' types
    /// ([`crate::types::Types::unify`]), leaving a type parameter that's
    /// solved two different ways unknown, as Kotlin may find a common
    /// supertype. A function literal argument binds by the types it
    /// declares, if it declares its result's, as `ls.map { (x): Int => -x
    /// }` binds `O` to `Int32` (one that doesn't isn't used yet); the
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
        let (sig, formals, type_args, args, foldable) = match self.generic_fn(callee) {
            Some(f) => {
                let Some((type_args, args)) = self.split_type_args(args) else {
                    return Ok(None);
                };
                (
                    self.fn_signature(f),
                    self.own_formals(f),
                    type_args,
                    args,
                    true,
                )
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
                (method.sig, method.formals, type_args, args, false)
            }
            None => match self.generic_new(callee, args) {
                Some((class, type_args)) => {
                    converts = (self.lib.tree.data(class) & CLASS_FUN != 0).then_some(class);
                    let formals = self.own_formals(class);
                    let params = self.constructor_type(class);
                    let made = formals.iter().map(|&f| self.type_param_type(f)).collect();
                    let ret = self.generic_class_type(class, made);
                    let sig = self.typing.types.intern(TypeData::Fn {
                        params,
                        ret,
                        throws: false,
                    });
                    (sig, formals, type_args, args[1..].to_vec(), false)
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
                        (method.sig, method.formals, type_args, values, false)
                    }
                    None => return Ok(None),
                },
            },
        };
        let TypeData::Fn { params, .. } = self.typing.types.get(sig).clone() else {
            return Ok(None);
        };
        let mut actuals = vec![UNKNOWN; formals.len()];
        let mut ambiguous = vec![false; formals.len()];
        // Kotlin Temper folds a call of constants to its value before
        // checking it, so its type arguments go unchecked: `let s: String
        // = id<Int>("a")` passes, as the value is a `String`. It doesn't
        // fold a constructor's call.
        // Not one given a function value, which its type arguments
        // target (F5 `target-typed-values`), as `keep<Pred>(isPos)`.
        let mut folds = foldable && self.may_fold(call, 0);
        for &arg in &args {
            if folds
                && (self.lib.tree.kind(arg) == NodeKind::Fn || self.is_fn_reference(arg, forced)?)
            {
                folds = false;
            }
        }
        // An instance extension's call, `x.name<A>(…)`, may give only the
        // type parameters its receiver's type doesn't name, as a method's
        // own; the receiver binds the rest.
        let own: Vec<usize> = match params.first() {
            Some(receiver) if self.typing.extension_calls.contains(&call) => (0..formals.len())
                .filter(|&i| !self.typing.types.mentions(receiver.ty, &formals[i..=i]))
                .collect(),
            _ => Vec::new(),
        };
        let as_method = !type_args.is_empty()
            && type_args.len() != formals.len()
            && type_args.len() == own.len();
        if !type_args.is_empty() && !folds && !as_method {
            if type_args.len() == formals.len() {
                for (actual, &t) in actuals.iter_mut().zip(&type_args) {
                    *actual = self.eval_type(t);
                }
            } else {
                ambiguous.fill(true);
            }
        } else if as_method && !folds {
            for (&i, &t) in own.iter().zip(&type_args) {
                actuals[i] = self.eval_type(t);
            }
            let receiver = match args.first() {
                Some(&first) => self.expr_type(first, forced)?,
                None => UNKNOWN,
            };
            let mut bound = actuals.clone();
            let types = &mut self.typing.types;
            types.unify(params[0].ty, receiver, &formals, &mut bound, &mut ambiguous);
            for (i, actual) in actuals.iter_mut().enumerate() {
                if !own.contains(&i) {
                    *actual = if ambiguous[i] { UNKNOWN } else { bound[i] };
                }
            }
        } else if let Some(wanted) = self.converted_type_args(call, converts, forced)? {
            // The function need only fit the interface wanted, so it binds
            // nothing: the place does.
            actuals = wanted;
        } else {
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
                let bare = matches!(
                    self.typing.types.get(self.non_null(param.ty)),
                    TypeData::Param(_)
                );
                if bare
                    && (self.lib.tree.kind(arg) == NodeKind::Fn
                        || self.is_fn_reference(arg, forced)?)
                    && self.wanted_type(call, forced)?.is_some()
                {
                    continue;
                }
                // A function literal binds only by what it declares: its
                // result, and its parameters' types, if any.
                let t = match self.lib.tree.kind(arg) {
                    NodeKind::Fn if !self.declares_result(arg) => continue,
                    // `[]` takes its type from the solution
                    // ([`Settle::wanted_type`]), and another list literal
                    // binds by its elements' common type, as its own type
                    // is what the solution wants.
                    _ if self.is_empty_list(arg) => continue,
                    _ if self.is_list_literal(arg) => {
                        let elements = self.lib.tree.children(arg)[1..].to_vec();
                        let mut types = Vec::with_capacity(elements.len());
                        for &element in &elements {
                            types.push(self.expr_type(element, forced)?);
                        }
                        let element = self.common_element(&elements, &types);
                        self.typing.types.list_of(element)
                    }
                    NodeKind::Fn => self.fn_type(arg),
                    // A declared function's reference binds by its own
                    // type, which the solution then targets.
                    _ if self.is_fn_reference(arg, forced)? => self.reference_type(arg, forced)?,
                    _ => self.expr_type(arg, forced)?,
                };
                let types = &mut self.typing.types;
                types.unify(param.ty, t, &formals, &mut actuals, &mut ambiguous);
            }
            self.bind_references(&references, &formals, &mut actuals, &mut ambiguous);
            for (actual, &conflict) in actuals.iter_mut().zip(&ambiguous) {
                if conflict {
                    *actual = UNKNOWN;
                }
            }
            // A folded call's type arguments still bind those no
            // parameter mentions, as `T` in `mk<Int>()`, which its value
            // would show.
            if folds && type_args.len() == formals.len() {
                for (i, &t) in type_args.iter().enumerate() {
                    let types = &self.typing.types;
                    let mentioned = (params.iter()).any(|p| types.mentions(p.ty, &formals[i..=i]));
                    if !mentioned {
                        actuals[i] = self.eval_type(t);
                    }
                }
            }
        }
        Ok(Some(Solved {
            sig,
            formals,
            actuals,
            ambiguous,
            call,
            args,
            this,
            has_type_args: !type_args.is_empty(),
        }))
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
        actuals: &mut [TypeId],
        ambiguous: &mut [bool],
    ) {
        for (r, param) in references {
            let types = &mut self.typing.types;
            let want = types.substitute(*param, formals, actuals);
            let want = match types.get(want) {
                TypeData::Fn { .. } => Some(want),
                _ => types.as_fn(want),
            };
            let Some(want) = want else {
                continue;
            };
            let own = self.solve_reference(r, want);
            let types = &mut self.typing.types;
            if own.iter().all(|&a| types.is_known(a)) {
                let t = types.substitute(r.sig, &r.formals, &own);
                types.unify(*param, t, formals, actuals, ambiguous);
            }
        }
    }

    /// A solved call's type: its function's result with the solution
    /// put in, unknown where it isn't solved.
    pub(super) fn solved_result(&mut self, solved: &Solved) -> TypeId {
        let TypeData::Fn { ret, .. } = *self.typing.types.get(solved.sig) else {
            return UNKNOWN;
        };
        let types = &mut self.typing.types;
        types.substitute(ret, &solved.formals, &solved.actuals)
    }

    /// Whether a function literal declares its result type, and isn't a
    /// generator's.
    fn declares_result(&self, f: NodeId) -> bool {
        let tree = &self.lib.tree;
        core::fn_parts(tree, f).1.is_some() && core::fn_supers(tree, f).is_empty()
    }

    /// A solved call's type, with the type parameters its arguments leave
    /// unknown bound by the type its place wants, where the call has no
    /// type arguments, as Kotlin Temper's solver binds them: `new
    /// ListBuilder()` where a `ListBuilder<Int>` is wanted is one.
    pub(super) fn solved_type(
        &mut self,
        solved: &mut Solved,
        forced: bool,
    ) -> Result<TypeId, Fact> {
        let t = self.solved_result(solved);
        if self.typing.types.is_known(t) || solved.has_type_args {
            return Ok(t);
        }
        let Some(wanted) = self.wanted_type(solved.call, forced)? else {
            self.literal_results(solved, forced)?;
            return Ok(self.solved_result(solved));
        };
        let TypeData::Fn { ret, .. } = *self.typing.types.get(solved.sig) else {
            return Ok(t);
        };
        let wanted = match (self.typing.types.get(wanted), self.typing.types.get(ret)) {
            (&TypeData::Nullable(inner), ret) if !matches!(ret, TypeData::Nullable(_)) => inner,
            _ => wanted,
        };
        let bindings = self.wanted_bindings(ret, wanted, &solved.formals);
        for (actual, b) in solved.actuals.iter_mut().zip(bindings) {
            if *actual == UNKNOWN {
                *actual = b;
            }
        }
        self.literal_results(solved, forced)?;
        Ok(self.solved_result(solved))
    }

    /// Binds each type parameter still unknown that only a function literal
    /// argument without a declared result gives, as its parameter's result:
    /// to the literal's body's type, with its parameters typed from the
    /// rest of the call, so `ls.map { x => x.toString() }` is a
    /// `List<String>` (F5 `target-typed-values`); else, where the body's
    /// type isn't a value's, to its bound, as Kotlin Temper does, so
    /// `ls.map { x => console.log(x) }` maps to `AnyValue`s
    /// (notes/typing.md, "Function literals and target typing"). A
    /// literal's body is typed with the call marked as solving
    /// ([`Typing::solving_literals`]), so its parameters' types, which ask
    /// for the call's solution, see the rest of it.
    fn literal_results(&mut self, solved: &mut Solved, forced: bool) -> Result<(), Fact> {
        if solved.has_type_args {
            return Ok(());
        }
        let TypeData::Fn { params, .. } = self.typing.types.get(solved.sig).clone() else {
            return Ok(());
        };
        let solving = self.typing.solving_literals.contains(&solved.call);
        let placed = self.placed_params(&params, &solved.args);
        let mut open = vec![false; solved.formals.len()];
        for (&arg, &i) in solved.args.iter().zip(&placed) {
            let literal = self.lib.tree.kind(arg) == NodeKind::Fn && !self.declares_result(arg);
            let Some(param) = params.get(i).filter(|_| literal) else {
                continue;
            };
            let ty = self.non_null(param.ty);
            let Some(TypeData::Fn {
                params: takes, ret, ..
            }) = (self.typing.types.as_fn(ty)).map(|f| self.typing.types.get(f).clone())
            else {
                continue;
            };
            let types = &self.typing.types;
            let mut binds = vec![false; solved.formals.len()];
            for (k, &formal) in solved.formals.iter().enumerate() {
                let unknown = solved.actuals[k] == UNKNOWN && !solved.ambiguous[k];
                // Only a type parameter its parameters don't name, which
                // the literal's own parameters would need.
                let in_params = takes.iter().any(|p| types.mentions(p.ty, &[formal]));
                binds[k] = unknown && !in_params && types.mentions(ret, &[formal]);
                open[k] |= unknown && types.mentions(ret, &[formal]);
            }
            let body = core::fn_parts(&self.lib.tree, arg).2;
            let (Some(body), false, true) = (body, solving, binds.contains(&true)) else {
                continue;
            };
            self.typing.solving_literals.push(solved.call);
            let made = self.expr_type(body, forced);
            self.typing.solving_literals.pop();
            let made = made?;
            if !self.typing.types.is_known(made) || matches!(made, NULL | VOID | NEVER) {
                continue;
            }
            let (mut bound, mut conflicts) = (solved.actuals.clone(), solved.ambiguous.clone());
            let types = &mut self.typing.types;
            types.unify(ret, made, &solved.formals, &mut bound, &mut conflicts);
            for k in 0..solved.formals.len() {
                if binds[k] && !conflicts[k] && types.is_known(bound[k]) {
                    solved.actuals[k] = bound[k];
                }
            }
        }
        if solving {
            // The body being typed sees no result wanted for these.
            return Ok(());
        }
        let bounds = self.unsolved_as_bounds(solved);
        for (k, bound) in bounds.into_iter().enumerate() {
            if open[k] && solved.actuals[k] == UNKNOWN && !solved.ambiguous[k] {
                solved.actuals[k] = bound;
            }
        }
        Ok(())
    }

    /// Checks a call of a generic function, as Kotlin Temper's solver
    /// does, at its positions: a type parameter bound to a type outside
    /// its bound, "Type formal <T extends Animal> cannot bind to Int32
    /// which does not fit upper bounds [Animal]", at the call; the wrong
    /// number of arguments, "No callee matches inputs [Int32] among [<T
    /// extends AnyValue>(T, Int32) -> T]", at the call; and arguments
    /// that don't fit the solved signature, "Actual arguments do not match
    /// signature: <T extends AnyValue>(T, Int32) -> T expected [String,
    /// Int32], but got [Int32, String]", from the first that doesn't to
    /// the last. Returns whether the call was of a generic function.
    pub(super) fn check_generic_call(&mut self, call: NodeId) -> bool {
        let Ok(Some(solved)) = self.solve_call(call, false) else {
            return false;
        };
        let span = self.lib.tree.span(call);
        for (&formal, &actual) in solved.formals.iter().zip(&solved.actuals) {
            let types = &mut self.typing.types;
            let param = types.param(formal);
            let bound = types.upper(param);
            // A bound may name the call's own type parameters, as `K
            // extends MapKey<K>` does, so it's checked with what they're
            // bound to put in; the message shows it as declared.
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
        true
    }

    /// Reports a generic call's arguments that don't fit what the type
    /// its place wants binds, as Kotlin Temper's solver does, where `let
    /// xs: List<String> = wrap(1)` is "Actual arguments do not match
    /// signature: <T extends AnyValue>(T) -> List<T> expected [String],
    /// but got [Int32]", at the argument, rather than an error at the
    /// place. Only where the call's result isn't a bare type parameter
    /// (`T` or `T?`), which Kotlin solves from the arguments, and the call
    /// has no type arguments. Returns whether it reported an error.
    pub(super) fn check_generic_wanted(&mut self, call: NodeId, wanted: TypeId) -> bool {
        let Ok(Some(mut solved)) = self.solve_call(call, false) else {
            return false;
        };
        let TypeData::Fn { ret, .. } = *self.typing.types.get(solved.sig) else {
            return false;
        };
        let types = &mut self.typing.types;
        let bare = match *types.get(ret) {
            TypeData::Nullable(inner) => matches!(types.get(inner), TypeData::Param(_)),
            TypeData::Param(_) => true,
            _ => false,
        };
        if bare || solved.has_type_args {
            return false;
        }
        let mut any = false;
        let bindings = self.wanted_bindings(ret, wanted, &solved.formals);
        for (actual, b) in solved.actuals.iter_mut().zip(bindings) {
            if b != UNKNOWN {
                *actual = b;
                any = true;
            }
        }
        any && self.check_generic_args(&solved)
    }

    /// What the type wanted where a generic call's value goes binds each
    /// of its type parameters to, its result `ret` matched against it part
    /// by part, unknown where it binds none or two ways.
    fn wanted_bindings(
        &mut self,
        ret: TypeId,
        wanted: TypeId,
        formals: &[SymbolId],
    ) -> Vec<TypeId> {
        let types = &mut self.typing.types;
        // `List<T>` where a `Listed<String>` is wanted is a `Listed<T>`.
        let ret = types.as_supertype(ret, wanted);
        let n = formals.len();
        let (mut bound, mut conflicts) = (vec![UNKNOWN; n], vec![false; n]);
        types.unify(ret, wanted, formals, &mut bound, &mut conflicts);
        (bound.into_iter().zip(conflicts))
            .map(|(b, conflict)| if conflict { UNKNOWN } else { b })
            .collect()
    }

    /// The parameters of a generic call that has a function literal
    /// argument, with what's solved put in, as Kotlin Temper types the
    /// literal once it has solved the call: each type parameter from the
    /// other arguments and type arguments ([`Settle::solve_call`]), and
    /// what they leave unknown, where the call has no type arguments, from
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
        let TypeData::Fn { params, ret, .. } = self.typing.types.get(solved.sig).clone() else {
            return Ok(None);
        };
        let wanted = match solved.has_type_args {
            true => None,
            false => self.wanted_type(call, forced)?,
        };
        if let Some(wanted) = wanted {
            let types = &self.typing.types;
            let bare = matches!(types.get(self.non_null(ret)), TypeData::Param(_));
            let bindings = self.wanted_bindings(ret, wanted, &solved.formals);
            for ((actual, b), &ambiguous) in
                (solved.actuals.iter_mut().zip(bindings)).zip(&solved.ambiguous)
            {
                if b != UNKNOWN && !ambiguous && (*actual == UNKNOWN || !bare) {
                    *actual = b;
                }
            }
        }
        self.literal_results(&mut solved, forced)?;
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
        let ret = types.list_of(param);
        let params = vec![
            Param {
                ty: param,
                optional: false,
            };
            args.len()
        ];
        let sig = types.intern(TypeData::Fn {
            params,
            ret,
            throws: false,
        });
        self.check_generic_args(&Solved {
            sig,
            formals: vec![formal],
            actuals: vec![element],
            ambiguous: vec![false],
            call: list,
            args,
            this: None,
            has_type_args: false,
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
        // A function literal only if it declares its result, as Kotlin
        // then checks it, and not yet where a trailing block moves.
        let literals = (solved.args.iter()).filter(|&&a| self.lib.tree.kind(a) == NodeKind::Fn);
        if literals.clone().next().is_some() {
            let placed = self.placed_params(&params, &solved.args);
            let in_place = placed.iter().enumerate().all(|(i, &p)| i == p);
            if !in_place || !literals.copied().all(|f| self.declares_result(f)) {
                return false;
            }
        }
        let arg_types: Vec<TypeId> = solved.args.iter().map(|&a| self.known_type(a)).collect();
        let required = params.iter().filter(|p| !p.optional).count();
        if !(required..=params.len()).contains(&solved.args.len()) {
            if arg_types.iter().all(|&t| self.typing.types.is_known(t)) {
                let this = solved.this.map(|(_, actual)| actual);
                let inputs: Vec<String> = (this.iter().chain(&arg_types))
                    .map(|&t| self.show(t))
                    .collect();
                let among = self.show_generic_sig(solved);
                let message = Message::NoCalleeMatches(inputs.join(", "), among);
                self.lib.report(Level::Error, message, span);
                return true;
            }
            return false;
        }
        // Kotlin's solver binds a type parameter that no argument binds to
        // its bound, so `ls.map(1)` wants a `fn (Int32): AnyValue`; but
        // tempest doesn't bind one to null or `Void`, which Kotlin reports
        // otherwise, nor to an argument whose type it doesn't know.
        let bounds = self.unsolved_as_bounds(solved);
        let plain =
            (arg_types.iter()).all(|&t| self.typing.types.is_known(t) && t != NULL && t != VOID);
        let checked: Vec<TypeId> = (0..bounds.len())
            .map(|i| match solved.actuals[i] {
                UNKNOWN if plain && !solved.ambiguous[i] => bounds[i],
                actual => actual,
            })
            .collect();
        let wanted: Vec<TypeId> = (params.iter().take(solved.args.len()))
            .map(|p| {
                let types = &mut self.typing.types;
                types.substitute(p.ty, &solved.formals, &checked)
            })
            .collect();
        for (i, &arg) in solved.args.iter().enumerate().take(wanted.len()) {
            if arg_types[i] == NULL {
                self.null_in_place(arg, wanted[i]);
            }
        }
        // A `Void` argument is "Void expressions cannot be used as values"
        // ([`Settle::check_not_void`]), not a mismatch too.
        let unfit: Vec<usize> = (0..wanted.len())
            .filter(|&i| {
                !self.typing.types.is_void_like(arg_types[i])
                    && self.misfits(arg_types[i], wanted[i], solved.args[i])
            })
            .collect();
        let (Some(&first), Some(&last)) = (unfit.first(), unfit.last()) else {
            return false;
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
        // Kotlin's solver gives `null` the type wanted, made nullable.
        let got: Vec<String> = (solved.this.map(|(_, actual)| self.show(actual)).into_iter())
            .chain((arg_types.iter().zip(&wanted)).map(|(&t, &w)| match t {
                NULL => format!("{}?", self.show(w)),
                _ => self.show(t),
            }))
            .collect();
        // It shows a type parameter it couldn't solve as its bound.
        let shown: Vec<TypeId> = (params.iter().take(solved.args.len()))
            .map(|p| (self.typing.types).substitute(p.ty, &solved.formals, &bounds))
            .collect();
        let expected: Vec<String> = (solved.this.map(|(declared, _)| self.show(declared)))
            .into_iter()
            .chain(shown.iter().map(|&t| self.show(t)))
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
        let types = &mut self.typing.types;
        (solved.formals.iter().zip(&solved.actuals))
            .map(|(&formal, &actual)| {
                let param = types.param(formal);
                let bound = types.upper(param);
                let usable = types.is_known(bound) && !types.mentions(bound, &solved.formals);
                match (actual, usable) {
                    (UNKNOWN, true) => bound,
                    _ => actual,
                }
            })
            .collect()
    }

    /// A solved call's type arguments, settled for tmpl: what the call
    /// binds, and for a type parameter that appears in none of the
    /// function's parameters' types nor its result's, so nothing at the
    /// call can bind it (`CONTEXT` in `combine<CONTEXT extends Context,
    /// T>(x: T): T`), its bound, or `AnyValue` if it has none, as Kotlin
    /// Temper's solver binds it, with the other type parameters put in.
    /// Others still unknown stay so.
    pub(super) fn settled_type_args(&mut self, solved: &Solved) -> Vec<TypeId> {
        let TypeData::Fn { params, ret, .. } = self.typing.types.get(solved.sig).clone() else {
            return solved.actuals.clone();
        };
        let mut settled = solved.actuals.clone();
        for (k, &formal) in solved.formals.iter().enumerate() {
            let only = &solved.formals[k..=k];
            let types = &self.typing.types;
            let used =
                types.mentions(ret, only) || params.iter().any(|p| types.mentions(p.ty, only));
            if settled[k] != UNKNOWN || solved.ambiguous[k] || used {
                continue;
            }
            let bound = self.declared_bound(formal);
            let types = &mut self.typing.types;
            let bound = types.substitute(bound, &solved.formals, &solved.actuals);
            if types.is_known(bound) {
                settled[k] = bound;
            }
        }
        settled
    }

    /// Whether a value of type `s` can't be passed where a `t` is wanted,
    /// as [`Settle::check_value`] judges it.
    pub(super) fn misfits(&mut self, s: TypeId, t: TypeId, value: NodeId) -> bool {
        if s == NULL {
            return self.is_mismatch(NULL, t);
        }
        if !self.is_mismatch(s, t) {
            return false;
        }
        match self.typing.types.get(s).clone() {
            TypeData::Nullable(inner) if !self.is_mismatch(inner, t) => {
                t != ANY_VALUE && !self.may_fold(value, 0)
            }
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

    /// A type parameter with its bound, as Kotlin Temper writes it: `T
    /// extends AnyValue`.
    pub(super) fn show_formal(&mut self, formal: SymbolId) -> String {
        let types = &mut self.typing.types;
        let param = types.param(formal);
        let bound = types.upper(param);
        format!("{} extends {}", self.show(param), self.show(bound))
    }

    /// A generic function's signature, as Kotlin Temper writes it: `<T
    /// extends AnyValue>(T, Int32) -> T`, with an instance's method's
    /// receiver first, `<T extends AnyValue>(Order, List<T>) -> T`.
    fn show_generic_sig(&mut self, solved: &Solved) -> String {
        let formals: Vec<String> = (solved.formals.iter())
            .map(|&f| self.show_formal(f))
            .collect();
        let TypeData::Fn {
            params,
            ret,
            throws,
        } = self.typing.types.get(solved.sig).clone()
        else {
            return String::new();
        };
        let params: Vec<String> = (solved.this.map(|(declared, _)| declared).into_iter())
            .chain(params.iter().map(|p| p.ty))
            .map(|t| self.show(t))
            .collect();
        let ret = show_result(self.show(ret), throws);
        format!("<{}>({}) -> {ret}", formals.join(", "), params.join(", "))
    }
}
