//! `Never<T>` as `T`: a shared lowering, which each backend calls with its
//! own profile ([`Features::NEVER`]; notes/tmpl/types.md, "Never").
//!
//! The frontend gives a function that never returns normally its declared
//! `Never<T>` result, and each call of it that type. A target with a
//! bottom type ([`Features::NEVER`]) keeps it as the result of a function
//! or method declaration ([`may_keep`]): one that nothing overrides and
//! that overrides nothing, so its signature needn't match another's, and
//! that isn't read as a value. Everywhere else, and everywhere for a target
//! without one, `Never<T>` becomes the `T` it stands for, as core's docs
//! say, but an error parameter's `Never<T>` argument, which says "can't
//! fail" (RFC 164), not a value's type. A call that ends its block as a statement then loses what told
//! the target that control doesn't go on, so a `panic()` follows it, as
//! the target's compiler may need for a local assigned only on the other
//! paths, a null check that leaves, or a function's end.

use std::collections::{HashMap, HashSet};

use crate::decls::DeclKind;
use crate::ids::{DeclId, NodeId, TypeId};
use crate::schema::{Kind, Node, Payload, Slot};
use crate::types::{TypeArgs, TypeData};
use crate::{Builder, Features, Lowering, Profile, Program};

/// The program with `Never<T>` as `T` but where the profile keeps it
/// ([`may_keep`]), or `None` where it has none to change.
pub fn lower(p: &Program, profile: &Profile) -> Option<Program> {
    Lowering::run(p, |l| lower_in(l, profile))
}

/// [`lower`], as a step of a [`Lowering`].
pub fn lower_in(l: &mut Lowering, profile: &Profile) {
    match profile.native.contains(Features::NEVER) {
        true => lower_where_in(l, &may_keep),
        false => lower_where_in(l, &|_, _| false),
    }
}

/// [`lower`], keeping `Never<T>` as the result of the functions and
/// methods that `keep` picks, which should be among those [`may_keep`]
/// does, as a target whose bottom type fits fewer places (Rust's `!`,
/// not in a `Result`).
pub fn lower_where(p: &Program, keep: &dyn Fn(&Program, DeclId) -> bool) -> Option<Program> {
    Lowering::run(p, |l| lower_where_in(l, keep))
}

/// [`lower_where`], as a step of a [`Lowering`].
pub fn lower_where_in(l: &mut Lowering, keep: &dyn Fn(&Program, DeclId) -> bool) {
    let p = l.program();
    let never_in = nevers(&p.types);
    let has = |t: TypeId| never_in.get(t.index()).copied().unwrap_or(false);
    let decls: Vec<DeclId> = p.decls.ids().filter(|&d| p.decls.contains(d)).collect();
    // The nodes with a `Never<T>` in their types, the only ones this
    // changes, though every program has some, if only core's
    // `Never<Error>`.
    let retyped: Vec<NodeId> = (0..p.nodes.len())
        .map(|i| NodeId(i as u32))
        .filter(|&id| has(p.nodes.ty(id)) || payload_has(p, id, &has))
        .collect();
    let typed = |id: NodeId| has(p.nodes.ty(id));
    if !decls.iter().any(|&d| has(p.decls.get(d).ty)) && !retyped.iter().any(|&id| typed(id)) {
        return;
    }
    let kept: HashSet<DeclId> = (p.decls.ids())
        .filter(|&d| p.decls.contains(d) && returns_never(p, d) && keep(p, d))
        .collect();
    // Blocks whose last statement's call never returns, before any type
    // here is lowered, where some call doesn't.
    let ends_early = |id: NodeId| p.types.is_never(p.nodes.ty(id)) && !calls_kept(p, id, &kept);
    let ends: Vec<NodeId> = match retyped.iter().any(|&id| ends_early(id)) {
        false => Vec::new(),
        true => (0..p.nodes.len())
            .map(|i| NodeId(i as u32))
            .filter(|&id| match p.nodes.get(id) {
                Node::Block { stmts } => {
                    let last = p.nodes.list(stmts).last().copied();
                    last.is_some_and(|s| match p.nodes.get(s) {
                        Node::ExprStatement { expr } => ends_early(expr),
                        _ => false,
                    })
                }
                _ => false,
            })
            .collect(),
    };
    // For each generic declaration, which of its type parameters are
    // error parameters ([`lowered_list`]).
    let error_params: HashMap<DeclId, Vec<bool>> = (p.decls.ids())
        .filter(|&d| p.decls.contains(d) && !p.decls.type_params(d).is_empty())
        .map(|d| {
            let params = p.decls.type_params(d).iter();
            let errors = params.map(|&t| crate::declared_errors::is_error_param(p, t));
            (d, errors.collect())
        })
        .collect();
    let b = l.builder();
    let mut lowered = Lowered {
        error_params,
        done: HashMap::new(),
    };
    for d in decls {
        let p = b.program();
        let (ty, supers) = (p.decls.get(d).ty, p.decls.supers(d).to_vec());
        let types = &mut b.program_mut().types;
        let ty = match kept.contains(&d) {
            true => keep_result(types, ty, &mut lowered),
            false => fallback(types, ty, &mut lowered),
        };
        let supers: Vec<TypeId> = (supers.iter())
            .map(|&s| fallback(types, s, &mut lowered))
            .collect();
        b.set_decl_type(d, ty);
        b.set_bounds(d, &supers);
    }
    for id in retyped {
        let p = b.program();
        let (ty, kept_call) = (p.nodes.ty(id), calls_kept(p, id, &kept));
        let types = &mut b.program_mut().types;
        let new_ty = match kept_call {
            true => keep_result(types, ty, &mut lowered),
            false => fallback(types, ty, &mut lowered),
        };
        let slots = payload_types(b, id, &mut lowered);
        b.retype_lowered(id, new_ty, slots);
    }
    // What told the target that control stops is gone, so a `panic()`
    // says it.
    for block in ends {
        let Node::Block { stmts } = b.program().nodes.get(block) else {
            continue;
        };
        let mut stmts = b.program().nodes.list(stmts).to_vec();
        let span = b.program().nodes.span(block);
        let panic = b.panic(TypeId::VOID, None);
        let stmt = b.expr_statement(panic);
        for made in [panic, stmt] {
            b.set_span(made, span, true);
        }
        stmts.push(stmt);
        let made = b.block(&stmts);
        b.replace_with(block, made);
    }
}

/// Whether a target with a bottom type may keep a declaration's
/// `Never<T>` result: a function or method that nothing overrides and
/// that overrides nothing, as a method of an interface or of a class
/// that implements one with a method of its name, so its signature
/// needn't match another's, which most targets require exactly; and
/// that no `FunctionRef` reads as a value, whose function type is `T`'s.
pub fn may_keep(p: &Program, decl: DeclId) -> bool {
    let d = p.decls.get(decl);
    let overriding = match d.kind {
        DeclKind::Function => false,
        DeclKind::Method => {
            let owner = p.decls.get(d.owner);
            owner.kind != DeclKind::Class
                || (crate::analysis::ancestors(p, d.owner).iter()).any(|&a| {
                    (p.decls.ids()).any(|m| {
                        p.decls.contains(m)
                            && p.decls.get(m).owner == a
                            && p.decls.get(m).kind == DeclKind::Method
                            && p.decls.get(m).name == d.name
                    })
                })
        }
        _ => return false,
    };
    let as_value = (0..p.nodes.len()).any(
        |i| matches!(p.nodes.get(NodeId(i as u32)), Node::FunctionRef { target } if target == decl),
    );
    returns_never(p, decl) && !overriding && !as_value
}

/// Whether a declaration's signature's result is `Never<T>`.
fn returns_never(p: &Program, decl: DeclId) -> bool {
    p.signature(decl).is_some_and(|s| p.types.is_never(s.pass))
}

/// Whether each type, by id, is or has `Never<T>`, as a signature's
/// result: in one pass, as a type's parts are interned before it.
fn nevers(types: &crate::TypeTable) -> Vec<bool> {
    let mut has: Vec<bool> = Vec::with_capacity(types.len());
    for i in 0..types.len() {
        let ty = TypeId(i as u32);
        let any = |ts: &[TypeId]| ts.iter().any(|t| has.get(t.index()) == Some(&true));
        let it = match types.get(ty) {
            TypeData::Never(_) => true,
            TypeData::Scalar(_) | TypeData::TypeParam { .. } | TypeData::Join(_) => false,
            TypeData::Nullable(inner) => any(&[inner]),
            TypeData::Nominal { args, .. } => any(types.list(args)),
            TypeData::Function { .. } => types
                .signature(ty)
                .is_some_and(|sig| any(sig.params) || any(&[sig.returns])),
            TypeData::Result { pass, fail } => any(&[pass, fail]),
        };
        has.push(it);
    }
    has
}

/// Whether a node's payload has a type, or type arguments, that `has`.
fn payload_has(p: &Program, id: NodeId, has: &dyn Fn(TypeId) -> bool) -> bool {
    let (a, b) = p.nodes.slots(id);
    let args = |slot: u32| p.types.args_of(TypeArgs(slot)).iter().any(|&t| has(t));
    (p.nodes.kind(id).fields().iter()).any(|field| match field.slot {
        Slot::A(Payload::Type) => has(TypeId(a)),
        Slot::B(Payload::Type) => has(TypeId(b)),
        Slot::A(Payload::Args) => args(a),
        Slot::B(Payload::Args) => args(b),
        _ => false,
    })
}

/// Whether `expr` is a call of a declaration in `kept`.
fn calls_kept(p: &Program, expr: NodeId, kept: &HashSet<DeclId>) -> bool {
    match p.nodes.get(expr) {
        Node::CallFunction { callee, .. } => kept.contains(&callee),
        Node::CallMethod { method, .. } => kept.contains(&method),
        _ => false,
    }
}

/// `ty` with each `Never<T>` in it as `T`.
fn fallback(types: &mut crate::TypeTable, ty: TypeId, done: &mut Lowered) -> TypeId {
    if !types.contains(ty) {
        return ty;
    }
    if let Some(&made) = done.done.get(&ty) {
        return made;
    }
    let made = match types.get(ty) {
        TypeData::Scalar(_) | TypeData::TypeParam { .. } | TypeData::Join(_) => ty,
        TypeData::Never(inner) => fallback(types, inner, done),
        TypeData::Nullable(inner) => {
            let inner = fallback(types, inner, done);
            types.nullable(inner)
        }
        TypeData::Nominal { decl, args } => {
            let args: Vec<TypeId> = types.list(args).to_vec();
            let args = lowered_list(types, decl, &args, done);
            types.applied(decl, &args)
        }
        TypeData::Function { .. } => {
            let sig = types.signature(ty).expect("a signature");
            let (params, optional) = (sig.params.to_vec(), sig.optional.to_vec());
            let result = sig.returns;
            let params: Vec<TypeId> = params.iter().map(|&t| fallback(types, t, done)).collect();
            let result = fallback(types, result, done);
            types.function_with(&params, &optional, result)
        }
        TypeData::Result { pass, fail } => {
            let pass = fallback(types, pass, done);
            let fail = fallback(types, fail, done);
            types.result(pass, fail)
        }
    };
    done.done.insert(ty, made);
    made
}

/// A kept call's type, or a kept declaration's signature: `Never<T>` at
/// its top, and only there, as [`fallback`] leaves the rest.
fn keep_result(types: &mut crate::TypeTable, ty: TypeId, done: &mut Lowered) -> TypeId {
    match types.get(ty) {
        TypeData::Never(inner) => {
            let inner = fallback(types, inner, done);
            types.never(inner)
        }
        TypeData::Function { .. } => {
            let sig = types.signature(ty).expect("a signature");
            let (params, optional) = (sig.params.to_vec(), sig.optional.to_vec());
            let result = sig.returns;
            let params: Vec<TypeId> = params.iter().map(|&t| fallback(types, t, done)).collect();
            let result = keep_result(types, result, done);
            types.function_with(&params, &optional, result)
        }
        TypeData::Result { pass, fail } => {
            let pass = keep_result(types, pass, done);
            let fail = fallback(types, fail, done);
            types.result(pass, fail)
        }
        _ => fallback(types, ty, done),
    }
}

/// A node's payload slots, with the types and type arguments in them
/// lowered: a call's type arguments as its callee's type parameters'
/// ([`lowered_list`]).
fn payload_types(b: &mut Builder, id: NodeId, done: &mut Lowered) -> (u32, u32) {
    let kind: Kind = b.program().nodes.kind(id);
    let (mut a, mut c) = b.program().nodes.slots(id);
    let generic = crate::declared_errors::call_generic(b.program(), id).map(|(g, _)| g);
    for field in kind.fields() {
        let types = &mut b.program_mut().types;
        match field.slot {
            Slot::A(Payload::Type) => a = fallback(types, TypeId(a), done).0,
            Slot::B(Payload::Type) => c = fallback(types, TypeId(c), done).0,
            Slot::A(Payload::Args) => a = lowered_args(types, generic, TypeArgs(a), done).0,
            Slot::B(Payload::Args) => c = lowered_args(types, generic, TypeArgs(c), done).0,
            _ => {}
        }
    }
    (a, c)
}

fn lowered_args(
    types: &mut crate::TypeTable,
    generic: Option<DeclId>,
    args: TypeArgs,
    done: &mut Lowered,
) -> TypeArgs {
    let list: Vec<TypeId> = types.args_of(args).to_vec();
    if list.is_empty() {
        return args;
    }
    let list = match generic {
        Some(g) => lowered_list(types, g, &list, done),
        None => list.iter().map(|&t| fallback(types, t, done)).collect(),
    };
    types.type_args(&list)
}

/// Type arguments for `generic`'s type parameters, lowered, but an
/// error parameter's `Never<T>`, kept as "can't fail" (RFC 164), which
/// no value has: targets with generic errors write it as an
/// uninhabited type (Rust's `Infallible`, C++'s `Never`), and the others
/// leave error parameters out (`declared_errors::erase_params`).
fn lowered_list(
    types: &mut crate::TypeTable,
    generic: DeclId,
    args: &[TypeId],
    done: &mut Lowered,
) -> Vec<TypeId> {
    let errors = (done.error_params.get(&generic)).filter(|e| e.len() == args.len());
    let errors = errors.cloned().unwrap_or_else(|| vec![false; args.len()]);
    (args.iter().zip(errors))
        .map(|(&t, error)| match error && types.is_never(t) {
            true => t,
            false => fallback(types, t, done),
        })
        .collect()
}

/// What lowering needs as it goes: which of each generic declaration's
/// type parameters are error parameters, and the types lowered so far.
struct Lowered {
    error_params: HashMap<DeclId, Vec<bool>>,
    done: HashMap<TypeId, TypeId>,
}
