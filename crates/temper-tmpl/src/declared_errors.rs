//! Declared errors (RFC 164; notes/tmpl/nodes.md, "Declared errors"):
//! what makes an error type, what each node may fail with, and where a
//! program first uses them, for targets that don't have them yet.
//!
//! An error type is a class or interface below core's `Error`, the root,
//! which a program has as an external interface where it uses errors.

use crate::analysis::{ancestors, bindings, nominal_decl, walk};
use crate::decls::DeclKind;
use crate::ids::{DeclId, NodeId, TypeId};
use crate::qname::{is_external, library_of};
use crate::schema::{Kind, Node, Payload, Slot};
use crate::types::{TypeArgs, TypeData};
use crate::{Lowering, Program};
use std::ops::ControlFlow;

/// Core's `Error`, the root of error types, if the program has it.
pub fn root(p: &Program) -> Option<DeclId> {
    p.decls.ids().find(|&d| is_root(p, d))
}

/// Core's `Error`'s type, if the program has it: how targets write a
/// join of errors ([`TypeData::Join`]) where a type goes, as only their
/// handlers check its roots.
pub fn root_type(p: &Program) -> Option<TypeId> {
    root(p).map(|r| p.decls.get(r).ty)
}

/// Whether a declaration is core's `Error`.
fn is_root(p: &Program, d: DeclId) -> bool {
    p.decls.contains(d)
        && p.decls.get(d).kind == DeclKind::Interface
        && p.name(d) == "Error"
        && is_external(p, d)
        && library_of(p, d) == "core"
}

/// One of core's declarations, by its name, if the program has it.
fn core_decl(p: &Program, name: &str) -> Option<DeclId> {
    let is_it = |d: DeclId| {
        p.decls.contains(d) && p.name(d) == name && is_external(p, d) && library_of(p, d) == "core"
    };
    p.decls.ids().find(|&d| is_it(d))
}

/// The name of one of core's own error types (`CoreError`, and those
/// below it, as `MissingKey`), if `decl` is one: each target's runtime
/// has a class of that name, so none lists them. Not core's `Error`,
/// any error, which no runtime has as its own class.
pub fn core_error_name(p: &Program, decl: DeclId) -> Option<&str> {
    let is_core = p.decls.contains(decl) && is_external(p, decl) && library_of(p, decl) == "core";
    let is_type = is_core
        && matches!(
            p.decls.get(decl).kind,
            DeclKind::Class | DeclKind::Interface
        );
    (is_type && is_below_root(p, decl)).then(|| p.name(decl))
}

/// Core's `BrokenPromise`, what `await` of a broken promise throws, if
/// the program has it, as one that awaits does.
pub fn broken_promise(p: &Program) -> Option<TypeId> {
    core_decl(p, "BrokenPromise").map(|d| p.decls.get(d).ty)
}

/// What a generator literal's body may fail with, for its factory's
/// signature: core's `BrokenGenerator` where the factory makes core's
/// `Generator<Y>`, as the frontend puts a body that may fail in a
/// `catch` that throws one, caused by what the body declares; nothing
/// where it makes a `SafeGenerator<Y>`, which can't fail.
pub fn generator_error(p: &Program, factory: DeclId) -> Option<TypeId> {
    let made = p.signature(factory)?.pass;
    let decl = nominal_decl(p, made)?;
    let is_generator =
        p.name(decl) == "Generator" && is_external(p, decl) && library_of(p, decl) == "core";
    Some(
        p.decls
            .get(core_decl(p, "BrokenGenerator").filter(|_| is_generator)?)
            .ty,
    )
}

/// Whether a node reads a compiler-made local that a handler sets and a
/// check of another local guards, so a target's checker can't narrow it
/// from null: a `catch`'s `~caught`, the error it keeps for a fallback
/// that runs after it ([`is_kept_error`]), and a `~held`
/// `GeneratorResult`, which a flag guards, as some hosts write its
/// `DoneResult` as null. Targets read either as not null (`!`, a cast).
pub fn is_guarded_elsewhere(p: &Program, id: NodeId) -> bool {
    is_kept_error(p, id)
        || held_of(p, id)
            .is_some_and(|c| p.name(c) == "GeneratorResult" && library_of(p, c) == "core")
}

/// Whether a node reads a `catch`'s `~caught`, the error it keeps for
/// a fallback that runs after it (notes/tmpl/nodes.md, "Declared
/// errors"), which it reads as not null: a compiler-made `var`
/// ([`held_of`]) of an error type.
pub fn is_kept_error(p: &Program, id: NodeId) -> bool {
    held_of(p, id).is_some_and(|c| is_error_decl(p, root(p), c))
}

/// The class or interface of the local a node reads, as its non-null
/// type has it, where that's a compiler-made `var`, as a handler's
/// `~caught` and `~held` are, which another local's check guards.
fn held_of(p: &Program, id: NodeId) -> Option<DeclId> {
    let Node::Local { local } = p.nodes.get(id) else {
        return None;
    };
    let d = p.decls.get(local);
    let held = crate::decls::Facts::COMPILER_MADE | crate::decls::Facts::VAR;
    (d.facts.contains(held))
        .then(|| nominal_decl(p, p.types.non_null(d.ty)))
        .flatten()
}

/// Whether a declaration is an error class or interface of the program's
/// own, not another library's, which targets whose errors are classes
/// declare as classes.
pub fn is_own_error_type(p: &Program, decl: DeclId) -> bool {
    p.decls.contains(decl)
        && matches!(
            p.decls.get(decl).kind,
            DeclKind::Class | DeclKind::Interface
        )
        && !is_external(p, decl)
        && is_error_decl(p, root(p), decl)
}

/// Whether `ty` is core's `Error`, any error: what a test may fail
/// with.
pub fn is_root_type(p: &Program, ty: TypeId) -> bool {
    nominal_decl(p, ty).is_some_and(|d| is_root(p, d))
}

/// Whether a class or interface is an error type below the root, found
/// through its supertypes alone, without the root at hand.
pub fn is_below_root(p: &Program, decl: DeclId) -> bool {
    ancestors(p, decl).iter().any(|&a| is_root(p, a))
}

/// Whether a declaration is one of a library's roots: an error type
/// right under core's `Error` (`root`, as [`root`] finds it), a sealed
/// interface in the source, which targets make their own exception type,
/// so host code catches no Temper type (RFC 164, "host presentation").
pub fn is_library_root(p: &Program, root: Option<DeclId>, decl: DeclId) -> bool {
    let Some(root) = root else {
        return false;
    };
    let is_type = matches!(
        p.decls.get(decl).kind,
        DeclKind::Class | DeclKind::Interface
    );
    is_type && (p.decls.supers(decl).iter()).any(|&s| nominal_decl(p, s) == Some(root))
}

/// Whether a class or interface is an error type: the root (`root`, as
/// [`root`] finds it), or below it.
pub fn is_error_decl(p: &Program, root: Option<DeclId>, decl: DeclId) -> bool {
    let Some(root) = root else {
        return false;
    };
    decl == root || ancestors(p, decl).contains(&root)
}

/// Whether `ty` is an error type's: a class's or interface's that's
/// [`is_error_decl`], or an error parameter ([`is_error_param`]).
pub fn is_error_type(p: &Program, root: Option<DeclId>, ty: TypeId) -> bool {
    match p.types.get(ty) {
        TypeData::TypeParam { decl } => root.is_some() && is_error_param(p, decl),
        TypeData::Join(_) => root.is_some(),
        _ => nominal_decl(p, ty).is_some_and(|d| is_error_decl(p, root, d)),
    }
}

/// Whether a type parameter is an error parameter (RFC 164): one bound
/// by an error type, as `E extends Error`, which the frontend gives one
/// that a signature fails with.
pub fn is_error_param(p: &Program, decl: DeclId) -> bool {
    p.decls.contains(decl)
        && p.decls.get(decl).kind == DeclKind::TypeParam
        && p.decls.supers(decl).iter().any(|&b| is_nominal_error(p, b))
}

/// Whether `ty` is an error class's or interface's, core's `Error`
/// among them, found without the root at hand.
fn is_nominal_error(p: &Program, ty: TypeId) -> bool {
    nominal_decl(p, ty).is_some_and(|d| is_root(p, d) || is_below_root(p, d))
}

/// The error type a function or method declares, as targets document
/// it (a `throws` clause, a doc comment): an error class's or
/// interface's, never an error parameter, which exceptions
/// leave unchecked.
pub fn declared(p: &Program, decl: DeclId) -> Option<TypeId> {
    let fail = p.signature(decl)?.fail?;
    is_nominal_error(p, fail).then_some(fail)
}

/// A generic declaration's type parameters as targets whose errors are
/// unchecked exceptions write them, without error parameters
/// ([`erase_params`]).
pub fn unchecked_type_params(p: &Program, decl: DeclId) -> Vec<DeclId> {
    (p.decls.type_params(decl).iter().copied())
        .filter(|&t| !is_error_param(p, t))
        .collect()
}

/// Type arguments for a generic declaration's type parameters, as
/// [`unchecked_type_params`] leaves them: without error parameters'.
pub fn unchecked_args(p: &Program, decl: DeclId, args: &[TypeId]) -> Vec<TypeId> {
    let params = p.decls.type_params(decl);
    if params.len() != args.len() {
        return args.to_vec();
    }
    (params.iter().zip(args))
        .filter(|&(&t, _)| !is_error_param(p, t))
        .map(|(_, &a)| a)
        .collect()
}

/// What a node may fail with, if anything: a failing call's callee's
/// error type, with its type arguments put in, so nothing where an
/// error parameter is given `Never<…>` ([`declared_error`]); a
/// `throw`'s value's type; and core's `BrokenPromise` for an `await`.
/// `Error` nodes panic.
pub fn node_error(p: &Program, id: NodeId) -> Option<TypeId> {
    match p.nodes.get(id) {
        Node::CallFunction { may_fail: true, .. }
        | Node::New { may_fail: true, .. }
        | Node::CallMethod { may_fail: true, .. }
        | Node::CallValue { may_fail: true, .. } => {
            declared_error(p, id).filter(|&f| !p.types.is_never(f))
        }
        Node::Throw { value, .. } => Some(p.nodes.ty(value)),
        Node::Await { may_fail: true, .. } => broken_promise(p),
        _ => None,
    }
}

/// What a call's callee declares it fails with, its type arguments put
/// in, or a function value's type ([`value_error`]): `Never<…>` where
/// an error parameter is given it, so the call can't fail, but where
/// targets whose error parameters are generic (Rust, C++) still see a
/// result, which can't be an error.
pub fn declared_error(p: &Program, id: NodeId) -> Option<TypeId> {
    if let Node::CallValue { callee, .. } = p.nodes.get(id) {
        return value_error(p, p.nodes.ty(callee));
    }
    let (callee, args) = call_generic(p, id)?;
    let callee = match p.nodes.get(id) {
        Node::New { ctor, .. } => ctor,
        _ => callee,
    };
    let fail = p.signature(callee)?.fail?;
    let receiver = match p.nodes.get(id) {
        Node::CallMethod { receiver, .. } => Some(p.nodes.ty(receiver)),
        _ => None,
    };
    let (from, to) = bindings(p, callee, receiver, p.types.args_of(args));
    Some(p.types.substituted(fail, &from, &to).unwrap_or(fail))
}

/// What a function value of type `ty` declares it fails with: a function
/// type's error, or a `@fun` interface's `apply`'s with the
/// interface's type arguments put in, as an error parameter's
/// `Never<…>`, "can't fail", which a function type leaves out. Targets
/// whose error parameters are generic (Rust, C++) write a value of
/// `Mapper<Int, Int, Never<Error>>` as one that returns a result, as
/// generic code calling it expects.
pub fn value_error(p: &Program, ty: TypeId) -> Option<TypeId> {
    match p.types.contains(ty).then(|| p.types.get(ty))? {
        TypeData::Function { .. } => p.types.signature(ty)?.fail,
        TypeData::Nominal { decl, args } => {
            let apply = crate::analysis::fun_apply(p, decl)?;
            let fail = p.signature(apply)?.fail?;
            let from = crate::analysis::type_param_types(p, decl);
            let to = p.types.list(args).to_vec();
            Some(p.types.substituted(fail, &from, &to).unwrap_or(fail))
        }
        _ => None,
    }
}

/// Whether any of a call's arguments is a callback that returns a result
/// where error parameters are generic (Rust, C++) ([`returns_result`]).
/// A call of core's member that takes callbacks is its form for callbacks
/// that return results then. `args` are `callee`'s from its `first`
/// parameter on (past an extension's receiver); only one at a callback's
/// parameter counts, not a function value as `getOr`'s `V`.
pub fn passes_results(p: &Program, callee: DeclId, first: usize, args: &[NodeId]) -> bool {
    callbacks(p, callee, first, args).any(|a| returns_result(p, a))
}

/// The function literals and functions by name written as a call's
/// callbacks, as [`passes_results`] has them, where the call passes no
/// results, and conversions there, with the literal or function inside
/// one: each is a plain function there, though its type's error
/// parameter is given `Never<…>`, so core's member takes its plain form
/// (`sorted`, not `try_sorted`), as where nothing has error parameters.
/// A conversion there is the value it converts, which returns no result.
pub fn plain_callbacks(p: &Program, callee: DeclId, first: usize, args: &[NodeId]) -> Vec<NodeId> {
    if passes_results(p, callee, first, args) {
        return Vec::new();
    }
    let mut plain = Vec::new();
    for a in callbacks(p, callee, first, args) {
        let value = converted(p, a);
        if value != a {
            plain.push(a);
        }
        if is_written(p, value) {
            plain.push(value);
        }
    }
    plain
}

/// A call's arguments at its callbacks' parameters, a function type's or
/// a `@fun` interface's, as [`passes_results`] has them.
fn callbacks<'a>(
    p: &'a Program,
    callee: DeclId,
    first: usize,
    args: &'a [NodeId],
) -> impl Iterator<Item = NodeId> + 'a {
    let params = p.signature(callee).map(|s| s.params).unwrap_or_default();
    let callback = move |i: usize| {
        params.get(first + i).is_none_or(|&t| {
            let t = p.types.non_null(t);
            p.types.contains(t)
                && match p.types.get(t) {
                    TypeData::Function { .. } => true,
                    TypeData::Nominal { decl, .. } => crate::analysis::fun_apply(p, decl).is_some(),
                    _ => false,
                }
        })
    };
    (args.iter().enumerate())
        .filter(move |&(i, _)| callback(i))
        .map(|(_, &a)| a)
}

/// Whether a function value `a`, a call's callback, past conversions,
/// returns a result where error parameters are generic (Rust, C++): a
/// value of a `@fun` interface with an error parameter does, wherever it
/// is ([`value_error`]), so generic code over its error type takes it, in
/// a list or a builder it shares too; but a function literal or a
/// function by name written there does only if it may fail.
pub fn returns_result(p: &Program, a: NodeId) -> bool {
    let a = converted(p, a);
    let fail = value_error(p, p.nodes.ty(a));
    match is_written(p, a) {
        true => fail.is_some_and(|f| !p.types.is_never(f)),
        false => fail.is_some(),
    }
}

/// The value that `id` converts, past conversions (`ToFun`, `FromFun`),
/// or `id` itself.
pub fn converted(p: &Program, id: NodeId) -> NodeId {
    let mut value = id;
    while let Node::ToFun { value: v } | Node::FromFun { value: v } = p.nodes.get(value) {
        value = v;
    }
    value
}

/// Whether `a` is a function literal or a function by name, written
/// where it's used.
fn is_written(p: &Program, a: NodeId) -> bool {
    matches!(
        p.nodes.get(a),
        Node::FunctionLiteral { .. } | Node::FunctionRef { .. }
    )
}

/// A conversion of a function value to another function value's type
/// (`ToFun`, `FromFun`, and those inside it), as targets whose error
/// parameters are generic (Rust, C++) write it: the value converted,
/// and whether it and the conversion return results ([`value_error`]).
/// Where one does and the other doesn't, the function is wrapped, to
/// return an `Ok` of its result or the result's value, which functions,
/// being immutable, always allow.
pub fn conversion(p: &Program, id: NodeId) -> Option<(NodeId, bool, bool)> {
    let value = converted(p, id);
    if value == id {
        return None;
    }
    let from = value_error(p, p.nodes.ty(value)).is_some();
    let to = value_error(p, p.nodes.ty(id)).is_some();
    Some((value, from, to))
}

/// What may fail under `id` and pass out of it, each node with what it
/// may fail with ([`node_error`]): not what a handler's body passes to
/// its handler, and not what's in a function literal.
pub fn errors_under(p: &Program, id: NodeId) -> Vec<(NodeId, TypeId)> {
    let mut found = Vec::new();
    let _ = find(p, id, &mut |n, fail| {
        found.push((n, fail));
        ControlFlow::Continue(())
    });
    found
}

/// Whether anything may fail under `id` and pass out of it
/// ([`errors_under`]), found at the first.
pub fn may_fail(p: &Program, id: NodeId) -> bool {
    find(p, id, &mut |_, _| ControlFlow::Break(())).is_break()
}

/// The program with each `orelse` and `catch` whose body can't fail
/// ([`may_fail`]) as that body alone, its fallback dead, as `to_tmpl`
/// writes one, so no backend sees one; `None` where there's none. A
/// handler's body has its type, but in a `Void` one, whose place drops
/// any value.
pub fn drop_dead_handlers(p: &Program) -> Option<Program> {
    Lowering::run(p, drop_dead_handlers_in)
}

/// [`drop_dead_handlers`], as a step of a [`Lowering`].
pub fn drop_dead_handlers_in(l: &mut Lowering) {
    let p = l.program();
    let mut dead = Vec::new();
    for root in p.modules.iter().flat_map(|m| m.roots()) {
        walk(p, root, &mut |n| match p.nodes.get(n) {
            Node::OrElse { body, .. } | Node::Catch { body, .. } if !may_fail(p, body) => {
                dead.push((n, body));
            }
            _ => {}
        });
    }
    if dead.is_empty() {
        return;
    }
    let b = l.builder();
    // Inner ones first, so an outer one copies its body as it ends up.
    for &(handler, body) in dead.iter().rev() {
        b.replace_with(handler, body);
    }
}

/// The program with each `orelse panic()`'s panic caused by the error
/// it handles, for targets whose errors are exceptions, as a `throw new`
/// in a handler's fallback is ([`Node::Throw`]'s `cause`): a handler
/// whose whole fallback is `panic()` binds its error, in a `catch`
/// (an `orelse`'s in a compiler-made local, `failure`), which the panic
/// reads as its `cause`. `None` where there's none. Targets whose errors
/// are results (Rust, C++) read the error from the result.
pub fn cause_panics(p: &Program) -> Option<Program> {
    Lowering::run(p, cause_panics_in)
}

/// [`cause_panics`], as a step of a [`Lowering`].
pub fn cause_panics_in(l: &mut Lowering) {
    let p = l.program();
    let mut found = Vec::new();
    for m in &p.modules {
        for root in m.roots() {
            find_panics(p, root, m.decl, &mut found);
        }
    }
    if found.is_empty() {
        return;
    }
    let b = l.builder();
    for (handler, owner) in found {
        let p = b.program();
        let (body, fallback, local) = match p.nodes.get(handler) {
            Node::Catch {
                local,
                body,
                fallback,
            } => (body, fallback, Some(local)),
            Node::OrElse { body, fallback } => (body, fallback, None),
            _ => continue,
        };
        let span = p.nodes.span(fallback);
        let (fallback_ty, fallback_flags) = (p.nodes.ty(fallback), p.nodes.flags(fallback));
        let (handler_ty, handler_flags) = (p.nodes.ty(handler), p.nodes.flags(handler));
        let local = match local {
            Some(local) => local,
            None => {
                let ty = handled_type(p, body).unwrap_or(TypeId::NONE);
                let local = b.declare_made(DeclKind::Local, &["failure"], owner, ty);
                b.set_decl_spans(local, span, span);
                local
            }
        };
        // Each in place of what it replaces, keeping its span and flags.
        let cause = b.local(local);
        b.set_span(cause, span, true);
        let panic = b.raw(Kind::Panic, fallback_ty, (0, 0), fallback_flags, &[cause]);
        b.replace_with(fallback, panic);
        let caught = b.raw(
            Kind::Catch,
            handler_ty,
            (local.0, 0),
            handler_flags,
            &[body, fallback],
        );
        b.replace_with(handler, caught);
    }
}

/// Finds, under `id`, the handlers whose whole fallback is a `panic()`
/// without a cause ([`cause_panics`]), each with the function (or
/// module) that would own a local holding its error.
fn find_panics(p: &Program, id: NodeId, owner: DeclId, found: &mut Vec<(NodeId, DeclId)>) {
    let owner = match p.nodes.get(id) {
        Node::Function { decl, .. }
        | Node::Test { decl, .. }
        | Node::Method { decl, .. }
        | Node::FunctionLiteral { decl, .. } => decl,
        Node::OrElse { fallback, .. } | Node::Catch { fallback, .. }
            if matches!(p.nodes.get(fallback), Node::Panic { cause: None }) =>
        {
            found.push((id, owner));
            owner
        }
        _ => owner,
    };
    for &kid in p.nodes.kids(id) {
        find_panics(p, kid, owner, found);
    }
}

/// Calls `found` with each node under `id` that may fail and pass out of
/// it ([`errors_under`]), with what it may fail with, until it breaks.
fn find(
    p: &Program,
    id: NodeId,
    found: &mut impl FnMut(NodeId, TypeId) -> ControlFlow<()>,
) -> ControlFlow<()> {
    if let Some(fail) = node_error(p, id) {
        found(id, fail)?;
    }
    match p.nodes.get(id) {
        // Only the fallback passes errors on.
        Node::OrElse { fallback, .. } | Node::Catch { fallback, .. } => find(p, fallback, found),
        Node::FunctionLiteral { .. } => ControlFlow::Continue(()),
        _ => (p.nodes.kids(id).iter()).try_for_each(|&kid| find(p, kid, found)),
    }
}

/// One type for what several places may fail with, as the frontend joins
/// them: the closest error type every one is (itself, or one of its supertypes, nearest first), or the root
/// (`root`'s type) where there's none closer; `None` for none.
pub fn join(p: &Program, root: Option<DeclId>, fails: &[TypeId]) -> Option<TypeId> {
    let (&first, rest) = fails.split_first()?;
    if rest.iter().all(|&f| f == first) {
        return Some(first);
    }
    let fits_all = |ty: TypeId| fails.iter().all(|&f| crate::analysis::is_subtype(p, f, ty));
    let candidates = nominal_decl(p, first).map_or(Vec::new(), |d| ancestors(p, d));
    for decl in candidates {
        let ty = p.decls.get(decl).ty;
        if is_error_decl(p, root, decl) && fits_all(ty) {
            return Some(ty);
        }
    }
    root.map(|r| p.decls.get(r).ty)
}

/// What a handler around `body` catches, for targets whose errors are
/// exceptions, which check what's thrown by its class: the classes of
/// the types its body declares it fails with, never a host's own
/// exceptions, which pass, as panics do. That's one error type's, the
/// join below core's `Error`, or for errors of several libraries, as a
/// generic call's error parameter solved to their join
/// ([`TypeData::Join`]) fails with, each library root's. Never empty.
/// (The frontend lets no handler's body fail with core's `Error` itself,
/// nor with an error parameter, which hosts that erase it can't check.)
pub fn handled(p: &Program, body: NodeId) -> Vec<TypeId> {
    let fails: Vec<TypeId> = errors_under(p, body).iter().map(|&(_, f)| f).collect();
    handled_of(p, &fails)
}

/// The one type a handler around `body` handles, the join of what it
/// may fail with ([`join`]); `None` where it can't fail, which a
/// backend never sees, as [`drop_dead_handlers`] drops such handlers.
pub fn handled_type(p: &Program, body: NodeId) -> Option<TypeId> {
    let fails: Vec<TypeId> = errors_under(p, body).iter().map(|&(_, f)| f).collect();
    join(p, root(p), &fails)
}

/// What a handler catches of `fails` ([`handled`]), which aren't none.
fn handled_of(p: &Program, fails: &[TypeId]) -> Vec<TypeId> {
    let root = root(p);
    let joined = join(p, root, fails).expect("a handler whose body may fail (drop_dead_handlers)");
    if nominal_decl(p, joined).is_some_and(|d| Some(d) != root) {
        return vec![joined];
    }
    // Errors of several libraries: each one's root, or a join's.
    let mut roots = Vec::new();
    for &f in fails {
        let found = match p.types.get(f) {
            TypeData::Join(list) => p.types.list(list).to_vec(),
            _ => {
                let decl = nominal_decl(p, f);
                let mut up = decl
                    .into_iter()
                    .chain(decl.map_or(Vec::new(), |d| ancestors(p, d)));
                up.find(|&d| is_library_root(p, root, d))
                    .map(|d| p.decls.get(d).ty)
                    .into_iter()
                    .collect()
            }
        };
        for ty in found {
            if !roots.contains(&ty) {
                roots.push(ty);
            }
        }
    }
    roots
}

/// Whether a handler's body jumps out of itself, as a closure or lambda
/// around it can't: a `return`, or a `break` or `continue` of a loop
/// around it; a function literal's are its own.
pub fn jumps_out(p: &Program, body: NodeId) -> bool {
    fn visit(p: &Program, id: NodeId, inner: &mut Vec<DeclId>) -> bool {
        match p.nodes.get(id) {
            Node::FunctionLiteral { .. } => false,
            Node::Return { .. } => true,
            Node::Break { label } | Node::Continue { label } => !inner.contains(&label),
            Node::While { label, .. } | Node::DoWhile { label, .. } => {
                inner.push(label);
                let found = p.nodes.kids(id).iter().any(|&k| visit(p, k, inner));
                inner.pop();
                found
            }
            _ => p.nodes.kids(id).iter().any(|&k| visit(p, k, inner)),
        }
    }
    visit(p, body, &mut Vec::new())
}

/// The program with error parameters (RFC 164) erased to their bounds
/// in code, for targets whose errors are unchecked exceptions, where
/// generic code passes them on (a handler of one is the frontend's error
/// for now, as nothing could check it); `None` where it has none. Every node's
/// type, type argument, and type payload changes, and the types of what
/// code declares (locals, a `catch`'s, function literals and their
/// parameters), but not declarations' signatures, so calls of a generic
/// function still fail with what they give it: outside it, nothing
/// mentions its error parameters, and inside it, they're their bounds.
/// Targets leave error parameters out of what they write
/// ([`unchecked_type_params`], [`unchecked_args`]): exceptions are
/// unchecked, so no host signature needs one. Not yet, so an error: a
/// signature that names one other than as what something fails with, as
/// `e: E`, which a host would need it for.
pub fn erase_params(p: &Program) -> Result<Option<Program>, String> {
    Lowering::try_run(p, erase_params_in)
}

/// [`erase_params`], as a step of a [`Lowering`].
pub fn erase_params_in(l: &mut Lowering) -> Result<(), String> {
    let p = l.program();
    let Some(root) = root(p) else {
        return Ok(());
    };
    let (mut from, mut to) = (Vec::new(), Vec::new());
    for d in p.decls.ids().filter(|&d| is_error_param(p, d)) {
        let bound = (p.decls.supers(d).iter().copied()).find(|&b| is_error_type(p, Some(root), b));
        from.push(p.decls.get(d).ty);
        to.push(bound.unwrap_or(p.decls.get(root).ty));
    }
    if from.is_empty() {
        return Ok(());
    }
    let signature = |d: DeclId| {
        p.decls.contains(d)
            && matches!(
                p.decls.get(d).kind,
                DeclKind::Function
                    | DeclKind::Method
                    | DeclKind::Getter
                    | DeclKind::Setter
                    | DeclKind::Constructor
                    | DeclKind::Field
                    | DeclKind::StaticField
            )
    };
    if let Some(d) = p
        .decls
        .ids()
        .find(|&d| signature(d) && names_as_value(p, p.decls.get(d).ty))
    {
        return Err(format!(
            "error parameters: {}'s signature names one other than as what it fails with",
            p.name(d)
        ));
    }
    let in_code = |d: DeclId| match p.decls.get(d).kind {
        DeclKind::Local | DeclKind::Lambda => true,
        DeclKind::Param => p.decls.get(p.decls.get(d).owner).kind == DeclKind::Lambda,
        _ => false,
    };
    let in_code: Vec<(DeclId, TypeId)> = (p.decls.ids())
        .filter(|&d| p.decls.contains(d) && in_code(d))
        .map(|d| (d, p.decls.get(d).ty))
        .collect();
    let nodes = p.nodes.len();
    let b = l.builder();
    for (d, ty) in in_code {
        let ty = b.program_mut().types.substitute(ty, &from, &to);
        b.set_decl_type(d, ty);
    }
    for id in (0..nodes).map(|i| NodeId(i as u32)) {
        let p = b.program();
        let (ty, kind, (mut a, mut c)) = (p.nodes.ty(id), p.nodes.kind(id), p.nodes.slots(id));
        let types = &mut b.program_mut().types;
        let ty = types.substitute(ty, &from, &to);
        for field in kind.fields() {
            let erased = |types: &mut crate::TypeTable, slot: u32, payload: Payload| match payload {
                Payload::Type => types.substitute(TypeId(slot), &from, &to).0,
                Payload::Args => {
                    let args = types.args_of(TypeArgs(slot)).to_vec();
                    let args: Vec<TypeId> = args
                        .iter()
                        .map(|&t| types.substitute(t, &from, &to))
                        .collect();
                    types.type_args(&args).0
                }
                _ => slot,
            };
            match field.slot {
                Slot::A(payload) => a = erased(types, a, payload),
                Slot::B(payload) => c = erased(types, c, payload),
                _ => {}
            }
        }
        b.retype_lowered(id, ty, (a, c));
    }
    Ok(())
}

/// Whether a type names an error parameter other than as what something
/// fails with, or as another error parameter's type argument.
fn names_as_value(p: &Program, ty: TypeId) -> bool {
    if !p.types.contains(ty) {
        return false;
    }
    match p.types.get(ty) {
        TypeData::TypeParam { decl } => is_error_param(p, decl),
        TypeData::Scalar(_) | TypeData::Join(_) => false,
        TypeData::Nullable(inner) | TypeData::Never(inner) => names_as_value(p, inner),
        TypeData::Result { pass, .. } => names_as_value(p, pass),
        TypeData::Nominal { decl, args } => {
            let args = p.types.list(args);
            unchecked_args(p, decl, args)
                .iter()
                .any(|&a| names_as_value(p, a))
        }
        TypeData::Function { .. } => p.types.signature(ty).is_some_and(|sig| {
            (sig.params.iter().chain([&sig.returns])).any(|&t| names_as_value(p, t))
        }),
    }
}

/// A call's generic declaration, whose type parameters its type
/// arguments are for (a constructor's class), with those arguments.
pub fn call_generic(p: &Program, id: NodeId) -> Option<(DeclId, TypeArgs)> {
    match p.nodes.get(id) {
        Node::CallFunction {
            callee, type_args, ..
        } => Some((callee, type_args)),
        Node::CallMethod {
            method, type_args, ..
        } => Some((method, type_args)),
        Node::New {
            ctor, type_args, ..
        } => Some((p.decls.get(ctor).owner, type_args)),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PROGRAM: &str = "tmpl 1 model 1 library t 0.1.0

uses `temper-core`#20 0.1.0 {
  interface Error#21 {
    connected get message#22(): String;
    connected get cause#23(): Error#21?;
  }
}

module t#0 {
  export interface TError#1 extends Error#21 {}

  export interface SignError#2 extends TError#1 {}

  export class BadSign#3 extends SignError#2 {
    constructor constructor#6(): BadSign#3 {}
  }

  export class EmptyText#4 extends SignError#2 {
    constructor constructor#7(): EmptyText#4 {}
  }

  export class NotFound#5 extends TError#1 {
    constructor constructor#8(): NotFound#5 {}
  }

  fn f#9(): Int32 throws SignError#2 {
    return (orelse((throw(new constructor#8())^): Int32, (throw(new constructor#6())^): Int32)): Int32;
  }

  init {}
}
";

    /// A join is the nearest error type above them all, the root where
    /// there's none closer; errors under a handler's body are its own,
    /// and only its fallback passes them on.
    #[test]
    fn joins_and_errors_under() {
        let p = crate::text::read(PROGRAM).unwrap();
        let ty = |d: u32| p.decls.get(DeclId(d)).ty;
        let root = root(&p);
        assert_eq!(root, Some(DeclId(21)));
        assert_eq!(join(&p, root, &[]), None);
        assert_eq!(join(&p, root, &[ty(3), ty(3)]), Some(ty(3)));
        assert_eq!(join(&p, root, &[ty(3), ty(4)]), Some(ty(2)));
        assert_eq!(join(&p, root, &[ty(3), ty(5)]), Some(ty(1)));
        assert!(is_error_type(&p, root, ty(1)) && !is_error_type(&p, root, TypeId::INT32));
        assert!(is_library_root(&p, root, DeclId(1)) && !is_library_root(&p, root, DeclId(2)));
        let module = &p.modules[0];
        let under = errors_under(&p, module.items[5]);
        let failed: Vec<TypeId> = under.iter().map(|&(_, f)| f).collect();
        assert_eq!(failed, [ty(3)]);
        // A node may fail just where something under it does.
        for n in (0..p.nodes.len() as u32).map(NodeId) {
            assert_eq!(may_fail(&p, n), !errors_under(&p, n).is_empty(), "{n:?}");
        }
        assert!(may_fail(&p, module.items[5]));
    }

    /// A handler of errors from below two roots catches each root's
    /// class, as one of their join does; one of one type, that class.
    #[test]
    fn handled_roots() {
        let text = PROGRAM
            .replace(
                "  fn f#9",
                "  export interface UError#10 extends Error#21 {}\n\n  \
                 export class Gone#11 extends UError#10 {\n    \
                 constructor constructor#12(): Gone#11 {}\n  }\n\n  fn f#9",
            )
            .replace("new constructor#6()", "new constructor#12()")
            .replace("throws SignError#2", "throws Error#21");
        let p = crate::text::read(&text).unwrap();
        let ty = |d: u32| p.decls.get(DeclId(d)).ty;
        let handlers: Vec<Vec<TypeId>> = (0..p.nodes.len() as u32)
            .map(NodeId)
            .filter_map(|n| match p.nodes.get(n) {
                Node::OrElse { body, fallback } => Some((body, fallback)),
                _ => None,
            })
            .flat_map(|(body, fallback)| [handled(&p, body), handled(&p, fallback)])
            .collect();
        assert_eq!(handlers, [[ty(5)], [ty(11)]]);
        let roots = vec![ty(1), ty(10)];
        assert_eq!(handled_of(&p, &[ty(5), ty(11), ty(3)]), roots);
        let (one, five, ten) = (ty(1), ty(5), ty(10));
        let mut p = p;
        let join = p.types.join(&[ten, one]);
        assert_eq!(handled_of(&p, &[join]), roots);
        assert_eq!(handled_of(&p, &[five, join]), roots);
    }

    /// `orelse panic()`'s panic is caused by the error it handles, which
    /// its handler binds: an `orelse`'s in a compiler-made `failure`, in
    /// a `catch` then, a `catch`'s in its own; a panic in a fallback
    /// that's more isn't one. The text says so, and reads it back.
    #[test]
    fn panics_caused() {
        let text = PROGRAM.replace(
            "  init {}",
            "  fn g#10(): Int32 {\n    \
             let a#11: Int32 = (orelse((throw(new constructor#6())^): Int32, (panic()): Int32)): Int32;\n    \
             let b#12: Int32 = (catch((throw(new constructor#7())^): Int32, e#13: EmptyText#4, (panic()): Int32)): Int32;\n    \
             return (orelse((throw(new constructor#6())^): Int32, (if (true) (panic()): Int32 else 1): Int32)): Int32;\n  \
             }\n\n  init {}",
        );
        let p = crate::text::read(&text).unwrap();
        assert!(crate::validate(&p, &crate::Profile::full()).is_empty());
        let caused = cause_panics(&p).unwrap();
        assert!(crate::validate(&caused, &crate::Profile::full()).is_empty());
        let written = crate::text::write(&caused);
        let failure = (caused.decls.ids())
            .find(|&d| caused.decls.contains(d) && caused.name(d) == "failure")
            .unwrap();
        let expected = [
            format!(
                "catch((throw(new constructor#6())^): Int32, ~failure#{0}: BadSign#3, \
                 (panic(~failure#{0})): Int32)",
                failure.0
            ),
            "catch((throw(new constructor#7())^): Int32, e#13: EmptyText#4, (panic(e#13)): Int32)".to_string(),
            "orelse((throw(new constructor#6())^): Int32, (if (true) (panic()): Int32 else 1): Int32)".to_string(),
        ];
        for e in expected {
            assert!(written.contains(&e), "{e} in\n{written}");
        }
        assert_eq!(
            crate::text::read(&written).map(|p| crate::text::write(&p)),
            Ok(written)
        );
        assert!(cause_panics(&caused).is_none());
        assert!(cause_panics(&crate::text::read(PROGRAM).unwrap()).is_none());
    }

    const GENERIC: &str = "tmpl 1 model 1 library t 0.1.0

uses `temper-core`#20 0.1.0 {
  interface Error#21 {
    connected get message#22(): String;
    connected get cause#23(): Error#21?;
  }
}

module t#0 {
  export interface TError#1 extends Error#21 {}

  export class NotFound#2 extends TError#1 {
    constructor constructor#5(): NotFound#2 {}
  }

  export fn again#3<E#6 extends Error#21>(f#7: fn (): Int32 throws E#6): Int32 throws E#6 {
    return f#7()^;
  }

  fn lookup#4(): Int32 throws NotFound#2 {
    return (throw(new constructor#5())^): Int32;
  }

  init {
    let a#9: Int32 = (orelse(again#3<NotFound#2>((fn ~fn#10(): Int32 throws NotFound#2 {
      return lookup#4()^;
    }): fn (): Int32 throws NotFound#2)^, 0)): Int32;
  }
}
";

    /// Erasing error parameters changes code in generic functions, which
    /// passes their bounds on, but not signatures, so a call still fails
    /// with what it gives the parameter.
    #[test]
    fn erased_error_parameters() {
        let p = crate::text::read(GENERIC).unwrap();
        assert!(crate::validate(&p, &crate::Profile::full()).is_empty());
        let root = root(&p);
        assert!(is_error_param(&p, DeclId(6)));
        assert!(is_error_type(&p, root, p.decls.get(DeclId(6)).ty));
        let e = erase_params(&p).unwrap().unwrap();
        let error = e.decls.get(DeclId(21)).ty;
        assert_eq!(e.decls.get(DeclId(3)).ty, p.decls.get(DeclId(3)).ty);
        let module = &e.modules[0];
        let fails = |item: NodeId| -> Vec<TypeId> {
            errors_under(&e, item).iter().map(|&(_, f)| f).collect()
        };
        // `again`'s call of `f`, now failing with `Error`; the call in
        // the init block still fails with `NotFound`, and its handler's
        // body too.
        assert_eq!(fails(module.items[2]), [error]);
        let calls: Vec<TypeId> = (0..e.nodes.len() as u32)
            .map(NodeId)
            .filter(|&n| matches!(e.nodes.get(n), Node::CallFunction { callee, .. } if callee == DeclId(3)))
            .filter_map(|n| node_error(&e, n))
            .collect();
        assert_eq!(calls, [p.decls.get(DeclId(2)).ty]);
        // The init block's handler catches `NotFound`'s class.
        let handlers: Vec<Vec<TypeId>> = (0..e.nodes.len() as u32)
            .map(NodeId)
            .filter_map(|n| match e.nodes.get(n) {
                Node::Catch { body, .. } | Node::OrElse { body, .. } => Some(handled(&e, body)),
                _ => None,
            })
            .collect();
        let not_found = p.decls.get(DeclId(2)).ty;
        assert_eq!(handlers, [[not_found]]);
        assert_eq!(erase_params(&crate::text::read(PROGRAM).unwrap()), Ok(None));
        // An error parameter as a parameter's type: not yet.
        let start = GENERIC.find("module t#0").unwrap();
        let named = format!(
            "{}module t#0 {{\n  fn keep#1<E#2 extends Error#21>(e#3: E#2): E#2 {{\n    \
             return e#3;\n  }}\n\n  init {{}}\n}}\n",
            &GENERIC[..start]
        );
        let named = crate::text::read(&named).unwrap();
        assert!(
            erase_params(&named)
                .unwrap_err()
                .contains("keep's signature")
        );
    }
}
