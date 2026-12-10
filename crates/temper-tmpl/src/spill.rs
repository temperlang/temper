//! Spilling operands before what's hoisted: a lowering for backends that
//! write an `orelse` or a block's value as statements before the
//! statement it's in, and so can't let an operand that runs before it
//! stay in place where that operand does anything: step 1 of the
//! hoisting pass (notes/tmpl/profiles.md, "Statements out of
//! expressions"), shared.
//!
//! `f(a(), b() orelse c)` runs `a()` first, but a backend that hoists the
//! `orelse` runs `b()` first. Spilled, it's `f({ let t = a(); t }, b()
//! orelse c)`: each operand before the last that hoists that isn't
//! simple (literals, locals that what a later operand hoists doesn't
//! assign and no closure assigns, `this`, functions, module `let`s and
//! statics that aren't
//! `var`, `orelse`s and blocks' values with such values, which the
//! backend hoists in order already, and operators and choices on those
//! that can't fail) becomes a block's value of its own, which
//! the backend hoists too, in order. An operand hoists if it has an
//! `orelse` or a block's value in it, outside function literals.
//!
//! `&&`, `||`, `if` values, and `orelse` choose what runs, so their own
//! parts are left to the backend, as are a block's value's; but where a
//! part of theirs that runs only sometimes hoists, they become statements
//! that run it only then, in a block's value: `a && b` is `{ let t = a;
//! if (t) { t = b; } t }`. A `while` loop's condition that hoists runs as
//! statements each time round: `while (true) { if (!c) break; … }`.
//!
//! A backend whose own lowering puts statements before an expression in
//! more places marks those expressions too ([`spill_with`]): C++, which
//! evaluates operands in any order, holds in temporaries those whose
//! order shows, so a choice's part or a loop's condition that needs one
//! becomes statements as an `orelse` in it would.

use crate::analysis::{Subtrees, assigned_captures, holding, walk_owned};
use crate::decls::DeclKind;
use crate::ids::{DeclId, NodeId};
use crate::schema::{Family, Kind, Node};
use crate::{Builder, Program};
use std::collections::HashSet;

/// The program with operands spilled, or `None` where nothing changes.
pub fn spill(p: &Program) -> Option<Program> {
    spill_with(p, &|_| false)
}

/// [`spill`], where `also` marks the expressions that the backend puts
/// statements before, besides `orelse`s and blocks' values, so a choice's
/// part or a loop's condition holding one becomes statements too. Each
/// marks itself only, not what holds it; operands before one aren't held
/// first, since the backend holds them itself.
pub fn spill_with(p: &Program, also: &dyn Fn(NodeId) -> bool) -> Option<Program> {
    let mut sites = Vec::new();
    let mut loops = Vec::new();
    let mut choices = Vec::new();
    let (hoists, hoists_with) = (hoisting(p, &|_| false), hoisting(p, also));
    let captured = assigned_captures(p);
    for m in &p.modules {
        for &root in (m.items.iter().chain(&m.test_items).chain(&m.tests))
            .chain([&m.init])
            .chain(&m.test_init)
        {
            walk_owned(p, root, m.decl, &mut |n, owner| {
                find(p, n, owner, &hoists, &captured, &mut sites);
                if chooses(p, n, &hoists_with) {
                    choices.push((n, owner));
                }
                if let Node::While { cond, .. } = p.nodes.get(n) {
                    if hoists_with.of(cond) {
                        loops.push(n);
                    }
                }
            });
        }
    }
    if sites.is_empty() && loops.is_empty() && choices.is_empty() {
        return None;
    }
    let mut b = Builder::from_program(p.clone());
    // `a && b`, `a || b`, and `if (c) a else b`, where a part that runs
    // only sometimes hoists, as statements that run it only then: `{ let
    // t = a; if (t) { t = b; } t }`, `{ let t = a; if (!t) { t = b; } t
    // }`, and `{ let t; if (c) { t = a; } else { t = b; } t }`.
    for (node, owner) in choices {
        let span = b.program().nodes.span(node);
        let ty = b.program().nodes.ty(node);
        let hints = crate::naming::hints(b.program(), node);
        let hints: Vec<&str> = hints.iter().map(String::as_str).collect();
        let local = b.declare_made(DeclKind::Local, &hints, owner, ty);
        b.add_facts(local, crate::decls::Facts::VAR);
        b.set_decl_spans(local, span, span);
        let mut made = Vec::new();
        let read = |b: &mut Builder, made: &mut Vec<NodeId>| {
            let read = b.local(local);
            made.push(read);
            read
        };
        let set = |b: &mut Builder, made: &mut Vec<NodeId>, value: NodeId| {
            let stmt = b.assign(local, value);
            let block = b.block(&[stmt]);
            made.extend([stmt, block]);
            block
        };
        let stmts = match b.program().nodes.get(node) {
            Node::And { left, right } | Node::Or { left, right } => {
                let and = b.program().nodes.kind(node) == Kind::And;
                let first = b.let_stmt(local, Some(left));
                let cond = read(&mut b, &mut made);
                let cond = if and {
                    cond
                } else {
                    let not = crate::ops::Op::named("Boolean.not").expect("core's Boolean.not");
                    let not = b.op(not, &[cond]);
                    made.push(not);
                    not
                };
                let then = set(&mut b, &mut made, right);
                let check = b.if_stmt(cond, then, None);
                made.extend([first, check]);
                vec![first, check]
            }
            Node::IfValue { cond, then, els } => {
                let first = b.let_stmt(local, None);
                let then = set(&mut b, &mut made, then);
                let els = set(&mut b, &mut made, els);
                let check = b.if_stmt(cond, then, Some(els));
                made.extend([first, check]);
                vec![first, check]
            }
            _ => continue,
        };
        let value = read(&mut b, &mut made);
        let whole = b.block_value(ty, &stmts, value);
        for n in made {
            b.set_span(n, span, true);
        }
        b.replace_with(node, whole);
    }
    // `while (c) { … }`, where `c` hoists, as `while (true) { if (!c)
    // break; … }`, so `c` runs as statements each time round.
    for w in loops {
        let Node::While { label, cond, body } = b.program().nodes.get(w) else {
            continue;
        };
        let span = b.program().nodes.span(w);
        let stmts = match b.program().nodes.get(body) {
            Node::Block { stmts } => b.program().nodes.list(stmts).to_vec(),
            _ => vec![body],
        };
        let not = crate::ops::Op::named("Boolean.not").expect("core's Boolean.not");
        let not = b.op(not, &[cond]);
        let stop = b.break_loop(label);
        let then = b.block(&[stop]);
        let check = b.if_stmt(not, then, None);
        let body = b.block(&[[check].as_slice(), &stmts].concat());
        let yes = b.bool_lit(true);
        let made = b.while_loop(label, yes, body);
        for n in [not, stop, then, check, body, yes] {
            b.set_span(n, span, true);
        }
        b.replace_with(w, made);
    }
    for (node, owner) in sites {
        let span = b.program().nodes.span(node);
        let ty = b.program().nodes.ty(node);
        let hints = crate::naming::hints(b.program(), node);
        let hints: Vec<&str> = hints.iter().map(String::as_str).collect();
        let value = b.moved(node);
        let local = b.declare_made(DeclKind::Local, &hints, owner, ty);
        b.set_decl_spans(local, span, span);
        let stmt = b.let_stmt(local, Some(value));
        b.set_span(stmt, span, true);
        let read = b.local(local);
        b.set_span(read, span, true);
        let made = b.block_value(ty, &[stmt], read);
        b.replace_with(node, made);
    }
    b.renumber();
    Some(b.finish())
}

/// Finds, among `id`'s operands, those to spill, each with the function
/// (or module) whose local will hold it, `owner`.
fn find(
    p: &Program,
    id: NodeId,
    owner: DeclId,
    hoists: &Subtrees<bool>,
    captured: &HashSet<DeclId>,
    sites: &mut Vec<(NodeId, DeclId)>,
) {
    let chooses = matches!(
        p.nodes.kind(id),
        Kind::And | Kind::Or | Kind::IfValue | Kind::OrElse | Kind::BlockValue
    );
    let kids = p.nodes.kids(id);
    if !chooses && p.nodes.kind(id) != Kind::FunctionLiteral {
        let operands: Vec<NodeId> = (kids.iter().copied())
            .filter(|&k| p.nodes.kind(k).family() == Family::Expr)
            .collect();
        // Only where operands come before the last that hoists.
        let last = operands.iter().rposition(|&k| hoists.of(k));
        if let Some(last) = last.filter(|&last| last > 0) {
            // A local that a later operand's hoisted statements assign
            // isn't simple before it.
            let mut assigned = Vec::new();
            let mut found = Vec::new();
            for i in (0..last).rev() {
                let next = operands[i + 1];
                if hoists.of(next) {
                    crate::analysis::walk(p, next, &mut |n| {
                        if let Node::Assign { local, .. } = p.nodes.get(n) {
                            assigned.push(local);
                        }
                    });
                }
                if !simple(p, operands[i], &assigned, captured) {
                    found.push((operands[i], owner));
                }
            }
            sites.extend(found.into_iter().rev());
        }
    }
}

/// Whether `id` is an `&&`, `||`, or `if` value whose parts that run only
/// sometimes hoist.
fn chooses(p: &Program, id: NodeId, hoists: &Subtrees<bool>) -> bool {
    match p.nodes.get(id) {
        Node::And { right, .. } | Node::Or { right, .. } => hoists.of(right),
        Node::IfValue { then, els, .. } => hoists.of(then) || hoists.of(els),
        _ => false,
    }
}

/// Whether each expression has an `orelse` or a block's value in it, or
/// an expression that `also` marks, outside function literals: worked
/// out once per node, since [`find`] asks at every level.
fn hoisting<'p>(p: &'p Program, also: &'p dyn Fn(NodeId) -> bool) -> Subtrees<'p, bool> {
    let closed = |id| p.nodes.kind(id) == Kind::FunctionLiteral;
    holding(
        p,
        move |id| match p.nodes.kind(id) {
            Kind::OrElse | Kind::BlockValue => true,
            Kind::FunctionLiteral => false,
            _ => also(id),
        },
        closed,
    )
}

/// Whether an operand does nothing that running it later could show:
/// literals, locals (but those in `assigned`, and those in `captured`,
/// which a closure a later operand calls may assign), `this`, functions,
/// module `let`s and statics that aren't `var`, and operators that can't
/// fail, choices, null checks, and conversions of those; and an `orelse`,
/// which the backend hoists whole, in order, into a temporary of its own,
/// and a block's value, whose statements it hoists in order, with a value
/// of these. A call, or anything else, may.
fn simple(p: &Program, id: NodeId, assigned: &[DeclId], captured: &HashSet<DeclId>) -> bool {
    let var = |d: DeclId| p.decls.get(d).facts.contains(crate::decls::Facts::VAR);
    let parts = |p: &Program| {
        (p.nodes.kids(id).iter()).all(|&k| simple(p, k, assigned, captured))
    };
    match p.nodes.get(id) {
        Node::OrElse { .. } => true,
        Node::BlockValue { value, .. } => simple(p, value, assigned, captured),
        Node::Local { local } => !assigned.contains(&local) && !captured.contains(&local),
        Node::GetModuleLet { target } | Node::GetStatic { target } => !var(target),
        Node::Op { .. } => !p.nodes.flags(id).contains(crate::nodes::Flags::MAY_BUBBLE) && parts(p),
        Node::IsNull { .. }
        | Node::IfValue { .. }
        | Node::And { .. }
        | Node::Or { .. }
        | Node::NonNull { .. }
        | Node::Upcast { .. }
        | Node::AsNullable { .. } => parts(p),
        _ => matches!(
            p.nodes.kind(id),
            Kind::This
                | Kind::Null
                | Kind::BoolLit
                | Kind::Int32Lit
                | Kind::Int64Lit
                | Kind::Float64Lit
                | Kind::StringLit
                | Kind::BytesLit
                | Kind::VoidLit
                | Kind::TypeValue
                | Kind::FunctionLiteral
                | Kind::FunctionRef
        ),
    }
}
