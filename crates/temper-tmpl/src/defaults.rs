//! Nullable arguments for defaulted parameters that aren't nullable: a
//! lowering for targets that can't pass null there.
//!
//! Null for a parameter with a default, computed or not, takes the
//! default (RFC 684's `parameter-defaults`). A Temper function's such
//! parameter is nullable, `T?`, and its body applies the default, but a
//! connected one's, as core's `Int32.toString(radix)` or
//! `ListBuilder.add(at)`, may be of a type that isn't, which tmpl lets a
//! nullable argument have (the validator's T3). Each target names the
//! connected members its host writes so it can't take null there
//! ([`lower_for`]), as Java's `int` radix; a call of one of those, of a
//! Temper function, or of a function value is a choice between the call
//! without the argument, `Omitted`, and the call with its non-null
//! value, and other calls stay as they are:
//!
//! ```text
//! 5.toString(r())  =>  { let t = r(); if (isNull(t)) 5.toString(omitted) else 5.toString(nonNull(t)) }
//! ```
//!
//! The receiver and arguments that may do anything are held in locals
//! first, in order, so each runs once, where it did; a call that's a
//! statement, whose value is dropped, is an `if` statement, as hosts
//! write no conditional expression as a statement (Java, C#).

use crate::analysis::{bindings, fun_signature, walk};
use crate::decls::{DeclKind, Facts};
use crate::ids::{DeclId, NodeId, TypeId};
use crate::schema::{Kind, Node};
use crate::{Builder, Program};
use std::collections::HashMap;

/// Whether a target writes a connected callee's parameter, by its index,
/// in a way that can't take null, as JS's `n.toString(radix)`, where
/// the call is to be a choice; elsewhere the nullable is passed through,
/// as runtimes take null for the default.
pub type Native<'a> = &'a dyn Fn(&Program, DeclId, usize) -> bool;

/// The program with each call that passes a nullable argument for a
/// defaulted parameter that isn't nullable, where `native` names it (or
/// a function value's), as a choice of calls, or `None` where it has
/// none.
pub fn lower(p: &Program, native: Native<'_>) -> Option<Program> {
    let mut found = Vec::new();
    for m in &p.modules {
        for &root in (m.items.iter().chain(&m.test_items).chain(&m.tests))
            .chain([&m.init])
            .chain(&m.test_init)
        {
            find(p, root, m.decl, native, &mut found);
        }
    }
    if found.is_empty() {
        return None;
    }
    // A call's statement, to be an `if` statement instead.
    let mut statements = HashMap::new();
    for m in &p.modules {
        for &root in (m.items.iter().chain(&m.test_items).chain(&m.tests))
            .chain([&m.init])
            .chain(&m.test_init)
        {
            walk(p, root, &mut |n| {
                if let Node::ExprStatement { expr } = p.nodes.get(n) {
                    statements.insert(expr, n);
                }
            });
        }
    }
    let mut b = Builder::from_program(p.clone());
    // Innermost first, so an argument's own call is lowered before the
    // call it's in is taken apart.
    for (call, owner, defaulted) in found.into_iter().rev() {
        let at = statements.get(&call).copied();
        lower_call(&mut b, call, owner, &defaulted, at);
    }
    b.renumber();
    Some(b.finish())
}

/// Whether an argument of type `have` is a nullable one for a parameter
/// of type `param` that has a default (`optional`) and isn't nullable,
/// as a connected one's may be: null for it, computed or not, takes the
/// default, which tmpl allows (the validator's T3), and which this module
/// lowers where a target needs.
pub fn nullable_for_default(p: &Program, optional: bool, have: TypeId, param: TypeId) -> bool {
    optional && p.types.is_nullable(have) && !p.types.is_nullable(param)
}

/// [`lower`] for the connected members named by qname, each of whose
/// defaulted parameters the target writes natively, as
/// `"core.type Int32.toString()"`, the list being the target's own.
pub fn lower_for(p: &Program, natives: &[&str]) -> Option<Program> {
    let qnames = (!natives.is_empty()).then(|| crate::QNames::derive(p));
    let named = |_: &Program, d: DeclId, _: usize| {
        (qnames.as_ref().and_then(|q| q.get(d)))
            .is_some_and(|q| natives.contains(&q.to_string().as_str()))
    };
    lower(p, &named)
}

/// Finds, under `id`, the calls to lower, each with the function (or
/// module) whose locals will hold its parts, and the indices of its
/// arguments to choose on, outer calls first.
fn find(
    p: &Program,
    id: NodeId,
    owner: DeclId,
    native: Native<'_>,
    found: &mut Vec<(NodeId, DeclId, Vec<usize>)>,
) {
    let owner = match p.nodes.get(id) {
        Node::Function { decl, .. }
        | Node::Test { decl, .. }
        | Node::Method { decl, .. }
        | Node::FunctionLiteral { decl, .. } => decl,
        _ => owner,
    };
    let defaulted = defaulted_args(p, id, native);
    if !defaulted.is_empty() {
        found.push((id, owner, defaulted));
    }
    for &kid in p.nodes.kids(id) {
        find(p, kid, owner, native, found);
    }
}

/// The indices, among a call's arguments, of those that may be null for
/// a defaulted parameter whose type, with the call's type arguments put
/// in, isn't nullable, and that `native` names (a function value's
/// always).
fn defaulted_args(p: &Program, id: NodeId, native: Native<'_>) -> Vec<usize> {
    let (callee, (sig, binds, args)) = match p.nodes.get(id) {
        Node::CallFunction {
            callee,
            type_args,
            args,
            ..
        } => {
            let type_args = p.types.args_of(type_args);
            let sig = p.signature(callee);
            (
                Some(callee),
                (sig, bindings(p, callee, None, type_args), args),
            )
        }
        Node::New {
            ctor,
            type_args,
            args,
            ..
        } => {
            let type_args = p.types.args_of(type_args);
            (
                Some(ctor),
                (p.signature(ctor), bindings(p, ctor, None, type_args), args),
            )
        }
        Node::CallMethod {
            method,
            type_args,
            receiver,
            args,
            ..
        } => {
            let type_args = p.types.args_of(type_args);
            let receiver = Some(p.nodes.ty(receiver));
            let binds = bindings(p, method, receiver, type_args);
            (Some(method), (p.signature(method), binds, args))
        }
        Node::CallValue { callee, args, .. } => {
            let sig = fun_signature(p, p.nodes.ty(callee)).and_then(|s| p.types.signature(s));
            (None, (sig, Default::default(), args))
        }
        _ => return Vec::new(),
    };
    let Some(sig) = sig else {
        return Vec::new();
    };
    let (from, to) = binds;
    (p.nodes.list(args).iter().enumerate())
        .filter(|&(i, &arg)| {
            let optional = sig.optional.get(i).copied().unwrap_or(false);
            let param = sig.params.get(i).copied().unwrap_or(TypeId::NONE);
            let param = p.types.substituted(param, &from, &to).unwrap_or(param);
            let have = p.types.fallback(p.nodes.ty(arg));
            nullable_for_default(p, optional, have, param) && callee.is_none_or(|d| native(p, d, i))
        })
        .map(|(i, _)| i)
        .collect()
}

/// Makes `call` a choice on its `defaulted` arguments, holding its parts
/// in locals of `owner`'s; or the statement `at`, where it's the call's,
/// an `if` statement.
fn lower_call(
    b: &mut Builder,
    call: NodeId,
    owner: DeclId,
    defaulted: &[usize],
    at: Option<NodeId>,
) {
    let p = b.program();
    let span = p.nodes.span(call);
    let (kind, ty, slots, flags) = (
        p.nodes.kind(call),
        p.nodes.ty(call),
        p.nodes.slots(call),
        p.nodes.flags(call),
    );
    let kids = p.nodes.kids(call).to_vec();
    // The receiver or callee value, if any, comes first.
    let first = kids.len() - p.nodes.list(args_of(p, call)).len();
    let mut stmts = Vec::new();
    let mut parts = Vec::new();
    for (k, &kid) in kids.iter().enumerate() {
        let chosen = k >= first && defaulted.contains(&(k - first));
        let local = match b.program().nodes.get(kid) {
            Node::Local { local } if settled(b.program(), kid) => Some(local),
            _ => None,
        };
        let part = match (settled(b.program(), kid), chosen, local) {
            (true, false, _) => Part::Copied(kid),
            // A local that nothing changes meanwhile is chosen on as it is.
            (_, true, Some(local)) => Part::Held(local, true),
            _ => {
                let ty = b.program().nodes.ty(kid);
                let hints = crate::naming::hints(b.program(), kid);
                let hints: Vec<&str> = hints.iter().map(String::as_str).collect();
                let local = b.declare_made(DeclKind::Local, &hints, owner, ty);
                b.set_decl_spans(local, span, span);
                let stmt = b.let_stmt(local, Some(kid));
                b.set_span(stmt, span, true);
                stmts.push(stmt);
                Part::Held(local, chosen)
            }
        };
        parts.push(part);
    }
    let mut made = Vec::new();
    let choice = choose(
        b,
        &parts,
        0,
        &mut made,
        &|b, kids| b.raw(kind, ty, slots, flags, kids),
        at.is_some(),
    );
    for n in made {
        b.set_span(n, span, true);
    }
    match at {
        Some(stmt) => {
            stmts.push(choice);
            let block = b.block(&stmts);
            b.set_span(block, span, true);
            b.replace_with(stmt, block);
        }
        None => {
            let whole = b.block_value(ty, &stmts, choice);
            b.set_span(whole, span, true);
            b.replace_with(call, whole);
        }
    }
}

/// A call's part: as it is, read again in each choice; held in a local,
/// which is chosen on if `true`; or, once chosen on, left out, of the
/// type given, or the local's value, not null.
#[derive(Clone, Copy)]
enum Part {
    Copied(NodeId),
    Held(DeclId, bool),
    Omitted(TypeId),
    NonNull(DeclId),
}

/// The call, `make`'s, with `parts` from `from` on chosen on in order:
/// for each held one chosen on, `isNull(t)`'s choice of the call with it
/// `Omitted` and with `nonNull(t)`. Each choice makes its parts afresh,
/// so no node has two parents. As statements where `stmt`.
fn choose(
    b: &mut Builder,
    parts: &[Part],
    from: usize,
    made: &mut Vec<NodeId>,
    make: &dyn Fn(&mut Builder, &[NodeId]) -> NodeId,
    stmt: bool,
) -> NodeId {
    let next = (from..parts.len()).find(|&k| matches!(parts[k], Part::Held(_, true)));
    let Some(k) = next else {
        let mut kids = Vec::new();
        for part in parts {
            let n = match *part {
                Part::Copied(n) => copy(b, n),
                Part::Held(local, _) => b.local(local),
                Part::Omitted(ty) => b.omitted(ty),
                Part::NonNull(local) => {
                    let read = b.local(local);
                    made.push(read);
                    b.non_null(read)
                }
            };
            made.push(n);
            kids.push(n);
        }
        let call = make(b, &kids);
        made.push(call);
        if stmt {
            let s = b.expr_statement(call);
            let block = b.block(&[s]);
            made.extend([s, block]);
            return block;
        }
        return call;
    };
    let Part::Held(local, _) = parts[k] else {
        unreachable!("a held part")
    };
    let plain = b.program().types.non_null(b.program().decls.get(local).ty);
    let (mut without, mut with) = (parts.to_vec(), parts.to_vec());
    without[k] = Part::Omitted(plain);
    with[k] = Part::NonNull(local);
    let no = choose(b, &without, k + 1, made, make, stmt);
    let yes = choose(b, &with, k + 1, made, make, stmt);
    let read = b.local(local);
    let cond = b.is_null(read);
    made.extend([read, cond]);
    let choice = match stmt {
        true => b.if_stmt(cond, no, Some(yes)),
        false => {
            let ty = b.program().nodes.ty(no);
            b.if_value(ty, cond, no, yes)
        }
    };
    made.push(choice);
    choice
}

/// A copy of a settled part ([`settled`]), its own parts copied too, so
/// no node has two parents.
fn copy(b: &mut Builder, n: NodeId) -> NodeId {
    let kids = b.program().nodes.kids(n).to_vec();
    if kids.is_empty() {
        return b.moved(n);
    }
    let kids: Vec<NodeId> = kids.into_iter().map(|k| copy(b, k)).collect();
    let nodes = &b.program().nodes;
    let (kind, ty, slots, flags, span) = (
        nodes.kind(n),
        nodes.ty(n),
        nodes.slots(n),
        nodes.flags(n),
        nodes.span(n),
    );
    let made = b.raw(kind, ty, slots, flags, &kids);
    b.set_span(made, span, false);
    made
}

/// Whether a part may be read again in each choice, after the parts
/// held before it: one with no parts that does nothing but give a value
/// that nothing changes meanwhile, a literal, `this`, or a read of a
/// local or module value that isn't a `var`, or one of those made
/// nullable or upcast.
fn settled(p: &Program, n: NodeId) -> bool {
    let var = |d: DeclId| p.decls.get(d).facts.contains(Facts::VAR);
    match p.nodes.get(n) {
        Node::AsNullable { value } | Node::Upcast { value } => settled(p, value),
        Node::Local { local } => !var(local),
        Node::GetModuleLet { target } => !var(target),
        _ => matches!(
            p.nodes.kind(n),
            Kind::This
                | Kind::Null
                | Kind::Omitted
                | Kind::BoolLit
                | Kind::Int32Lit
                | Kind::Int64Lit
                | Kind::Float64Lit
                | Kind::StringLit
                | Kind::VoidLit
                | Kind::TypeValue
                | Kind::FunctionRef
        ),
    }
}

/// A call's arguments.
fn args_of(p: &Program, call: NodeId) -> crate::Kids {
    match p.nodes.get(call) {
        Node::CallFunction { args, .. }
        | Node::New { args, .. }
        | Node::CallMethod { args, .. }
        | Node::CallValue { args, .. } => args,
        _ => unreachable!("a call"),
    }
}
