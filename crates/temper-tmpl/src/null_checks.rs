//! Null checks with one outcome, folded, and what they decide: shared
//! lowerings for the frontend and backends.
//!
//! The frontend folds a null check, `?.`, or `??` only on a type formal's
//! value (RFC 684's `bounded-values`), keeping checks of other values of
//! non-nullable types, as hosts may pass null where Temper says they
//! can't. It writes such a check as `isNull(asNullable(x))`. A target
//! that writes `x`'s type as a value type, as C++'s, C#'s, and Java's
//! `int` for an `Int` or a string index, can't compare it with null (or,
//! in C#, only with an error that it's never null), and Rust's hosts
//! can't pass null at all, so there the check is its one outcome,
//! `false`, after what of `x` must still run
//! ([`discarded`](crate::analysis::discarded)) ([`fold_where`]).
//!
//! Either way, a condition that's such an outcome is reduced
//! ([`reduce`]): an `if` on one is its taken branch, a `while` on a false
//! one nothing, `!`, `&&`, and `||` on one what they then always are,
//! each after the statements that ran the check's value, as hosts reject
//! code that never runs (C#'s CS0162 under `-warnaserror+`, Java's
//! "unreachable statement").

use crate::analysis::PureCore;
use crate::ids::{NodeId, TypeId};
use crate::schema::{Kind, Node};
use crate::{Builder, Program};
use std::collections::HashSet;

/// The program with each `isNull(asNullable(x))` whose `x`'s type
/// `value_type` picks folded to `false`, and the conditions that decides
/// reduced, or `None` where it has none.
pub fn fold_where(p: &Program, value_type: &dyn Fn(TypeId) -> bool) -> Option<Program> {
    lower(p, Some(value_type), &HashSet::new())
}

/// [`fold_where`] for every type, for a target whose hosts can't pass
/// null for a value of a non-nullable type at all (Rust's), where so a
/// `let`, not a `var`, whose value a fold made never null,
/// `asNullable(x)`, as `let e = s?.isEmpty` for a `String` `s`, is never
/// null either: it's of `x`'s type, read as `asNullable(e)`, as the
/// frontend makes an inferred one of a value never null, so checks of it
/// fold too, as `e ?? true`. One whose value was so as written, as `let
/// f: F? = g`, stays nullable, on purpose.
pub fn fold_all(p: &Program) -> Option<Program> {
    let mut out: Option<Program> = None;
    // Each round may narrow lets that its folds made never null, whose
    // checks the next folds, until a round changes nothing; each that
    // does folds a check, so there are fewer rounds than nodes.
    for _ in 0..p.nodes.len() {
        let at = out.as_ref().unwrap_or(p);
        match lower_with(at, Some(&|_| true), &HashSet::new(), true) {
            Some(next) => out = Some(next),
            None => break,
        }
    }
    out
}

/// The program with the conditions that `folded`, the literals that null
/// checks folded to, decide reduced, or `None` where nothing changes.
pub fn reduce(p: &Program, folded: &HashSet<NodeId>) -> Option<Program> {
    if folded.is_empty() {
        return None;
    }
    lower(p, None, folded)
}

fn lower(
    p: &Program,
    value_type: Option<&dyn Fn(TypeId) -> bool>,
    folded: &HashSet<NodeId>,
) -> Option<Program> {
    lower_with(p, value_type, folded, false)
}

/// [`lower`], narrowing the `let`s whose values its folds made never null
/// where `narrow` ([`fold_all`]).
fn lower_with(
    p: &Program,
    value_type: Option<&dyn Fn(TypeId) -> bool>,
    folded: &HashSet<NodeId>,
    narrow: bool,
) -> Option<Program> {
    // Children before parents, so each sees its parts reduced.
    let mut order = Vec::new();
    for m in &p.modules {
        for &root in (m.items.iter().chain(&m.test_items).chain(&m.tests))
            .chain([&m.init])
            .chain(&m.test_init)
        {
            crate::analysis::walk(p, root, &mut |n| order.push(n));
        }
    }
    order.reverse();
    let mut b = Builder::from_program(p.clone());
    let mut r = Reducer {
        b: &mut b,
        known: folded.clone(),
        inlined: HashSet::new(),
        reduced: HashSet::new(),
        pure: PureCore::default(),
        changed: false,
    };
    for &id in &order {
        r.visit(id, value_type);
    }
    if !r.changed {
        return None;
    }
    if narrow {
        let reduced = std::mem::take(&mut r.reduced);
        narrow_lets(&mut b, &order, &reduced);
    }
    b.renumber();
    Some(b.finish())
}

struct Reducer<'b> {
    b: &'b mut Builder,
    /// The literals that are a folded check's outcome.
    known: HashSet<NodeId>,
    /// The statements reduced to a block, whose statements their blocks
    /// take in where it declares nothing, so `{ if (true) { s; } }` is
    /// `{ s; }`.
    inlined: HashSet<NodeId>,
    /// The values reduced to one of their parts.
    reduced: HashSet<NodeId>,
    pure: PureCore,
    changed: bool,
}

impl Reducer<'_> {
    fn visit(&mut self, id: NodeId, value_type: Option<&dyn Fn(TypeId) -> bool>) {
        let nodes = &self.b.program().nodes;
        match nodes.get(id) {
            Node::IsNull { value } => {
                let Node::AsNullable { value: x } = nodes.get(value) else {
                    return;
                };
                if !value_type.is_some_and(|f| f(nodes.ty(x))) {
                    return;
                }
                let runs = crate::analysis::discarded(self.b.program(), &mut self.pure, x);
                let span = self.b.program().nodes.span(id);
                let stmts: Vec<NodeId> = (runs.into_iter())
                    .map(|n| self.made(span, |b| b.expr_statement(n)))
                    .collect();
                self.outcome_at(id, stmts, false);
            }
            // A value made nullable and back, as a narrowed `let`'s read.
            Node::NonNull { value } => {
                if let Node::AsNullable { value: x } = nodes.get(value) {
                    self.value_at(id, Vec::new(), x);
                }
            }
            Node::Op { op, args, .. } if Some(op) == crate::ops::Op::named("Boolean.not") => {
                let [arg] = nodes.list(args)[..] else {
                    return;
                };
                if let Some((stmts, value)) = self.outcome(arg) {
                    self.outcome_at(id, stmts, !value);
                }
            }
            Node::And { left, right } | Node::Or { left, right } => {
                // `false && b` is `false`, `true || b` `true`; else `b`;
                // and `a && true` and `a || false` are `a`.
                let and = nodes.kind(id) == Kind::And;
                match (self.outcome(left), self.outcome(right)) {
                    (Some((stmts, value)), _) if value != and => self.outcome_at(id, stmts, value),
                    (Some((stmts, _)), _) => self.value_at(id, stmts, right),
                    (None, Some((stmts, value))) if stmts.is_empty() && value == and => {
                        self.value_at(id, stmts, left)
                    }
                    _ => {}
                }
            }
            Node::IfValue { cond, then, els } => {
                if let Some((stmts, value)) = self.outcome(cond) {
                    self.value_at(id, stmts, if value { then } else { els });
                }
            }
            Node::If { cond, then, els } => {
                if let Some((mut stmts, value)) = self.outcome(cond) {
                    // The branch's statements after the check's, in one
                    // block, or the branch itself.
                    let branch = if value { Some(then) } else { els };
                    match (stmts.is_empty(), branch) {
                        (true, Some(branch)) => {
                            self.b.replace_with(id, branch);
                            self.inlined.insert(id);
                            self.changed = true;
                        }
                        _ => {
                            let nodes = &self.b.program().nodes;
                            if let Some(branch) = branch {
                                match nodes.get(branch) {
                                    Node::Block { stmts: inner } => {
                                        stmts.extend_from_slice(nodes.list(inner))
                                    }
                                    _ => stmts.push(branch),
                                }
                            }
                            self.stmts_at(id, &stmts);
                        }
                    }
                }
            }
            // `{ let t = x; t }`, as `x ?? d` leaves where `x` is never
            // null, as `x`, which hosts' linters prefer (clippy's
            // `let_and_return`).
            Node::BlockValue { stmts, value } if self.reduced.contains(&value) => {
                let stmts = nodes.list(stmts);
                let (Some(&last), Node::Local { local }) = (stmts.last(), nodes.get(value)) else {
                    return;
                };
                let Node::Let {
                    local: held,
                    init: Some(init),
                } = nodes.get(last)
                else {
                    return;
                };
                if held != local {
                    return;
                }
                let rest = stmts[..stmts.len() - 1].to_vec();
                self.value_at(id, rest, init);
            }
            Node::Block { stmts } => {
                let stmts = nodes.list(stmts);
                if stmts.iter().any(|s| self.inlined.contains(s)) {
                    let mut kept = Vec::new();
                    for &s in stmts {
                        match nodes.get(s) {
                            Node::Block { stmts: inner }
                                if self.inlined.contains(&s)
                                    && (nodes.list(inner).iter())
                                        .all(|&i| nodes.kind(i) != Kind::Let) =>
                            {
                                kept.extend_from_slice(nodes.list(inner))
                            }
                            _ => kept.push(s),
                        }
                    }
                    let made = self.b.block(&kept);
                    self.b.replace_with(id, made);
                }
            }
            Node::While { cond, .. } => {
                // `while (true)` stays, and its checked value runs each
                // time round.
                if let Some((stmts, false)) = self.outcome(cond) {
                    self.stmts_at(id, &stmts);
                }
            }
            _ => {}
        }
    }

    /// The outcome `cond` always has, if it's a folded check's, with the
    /// statements that run first.
    fn outcome(&self, cond: NodeId) -> Option<(Vec<NodeId>, bool)> {
        let nodes = &self.b.program().nodes;
        match nodes.get(cond) {
            Node::BoolLit { value } if self.known.contains(&cond) => Some((Vec::new(), value)),
            Node::BlockValue { stmts, value } => {
                let (rest, outcome) = self.outcome(value)?;
                Some(([nodes.list(stmts), &rest].concat(), outcome))
            }
            _ => None,
        }
    }

    /// A new node, `make`'s, spanned as `span`.
    fn made(&mut self, span: crate::Span, make: impl FnOnce(&mut Builder) -> NodeId) -> NodeId {
        let made = make(self.b);
        self.b.set_span(made, span, true);
        made
    }

    /// Makes `id` the outcome `value`, after `stmts`.
    fn outcome_at(&mut self, id: NodeId, stmts: Vec<NodeId>, value: bool) {
        let span = self.b.program().nodes.span(id);
        let lit = self.made(span, |b| b.bool_lit(value));
        self.known.insert(lit);
        if stmts.is_empty() {
            self.known.insert(id);
        }
        self.value_at(id, stmts, lit);
    }

    /// Makes `id` the value `value`, after `stmts`, an outcome where
    /// `value` is one, as `true && (u == null)` is `u == null`'s.
    fn value_at(&mut self, id: NodeId, stmts: Vec<NodeId>, value: NodeId) {
        let span = self.b.program().nodes.span(id);
        let ty = self.b.program().nodes.ty(id);
        let made = match stmts.is_empty() {
            true => {
                if self.known.contains(&value) {
                    self.known.insert(id);
                }
                value
            }
            false => self.made(span, |b| b.block_value(ty, &stmts, value)),
        };
        self.b.replace_with(id, made);
        self.reduced.insert(id);
        self.changed = true;
    }

    /// Makes the statement `id` a block of `stmts`.
    fn stmts_at(&mut self, id: NodeId, stmts: &[NodeId]) {
        self.inlined.insert(id);
        let span = self.b.program().nodes.span(id);
        let made = self.made(span, |b| b.block(stmts));
        self.b.replace_with(id, made);
        self.changed = true;
    }
}

/// Each `let` among `order`, not a `var`, of a nullable type whose value
/// is one of the `reduced`, `asNullable(x)`, of `x`'s type, its reads
/// `asNullable(t)` ([`fold_all`]).
fn narrow_lets(b: &mut Builder, order: &[NodeId], reduced: &HashSet<NodeId>) {
    let p = b.program();
    let lets: Vec<(NodeId, crate::DeclId, NodeId)> = (order.iter().copied())
        .filter_map(|id| match p.nodes.get(id) {
            Node::Let {
                local,
                init: Some(init),
            } if reduced.contains(&init) => match p.nodes.get(init) {
                Node::AsNullable { value }
                    if p.types.is_nullable(p.decls.get(local).ty)
                        && !p.decls.get(local).facts.contains(crate::Facts::VAR) =>
                {
                    Some((id, local, value))
                }
                _ => None,
            },
            _ => None,
        })
        .collect();
    let narrowed: HashSet<crate::DeclId> = lets.iter().map(|&(_, l, _)| l).collect();
    let reads: Vec<NodeId> = (order.iter().copied())
        .filter(|&id| matches!(p.nodes.get(id), Node::Local { local } if narrowed.contains(&local)))
        .collect();
    for (stmt, local, value) in lets {
        let ty = b.program().nodes.ty(value);
        b.set_decl_type(local, ty);
        let made = b.let_stmt(local, Some(value));
        b.replace_with(stmt, made);
    }
    for read in reads {
        let Node::Local { local } = b.program().nodes.get(read) else {
            continue;
        };
        let span = b.program().nodes.span(read);
        let plain = b.local(local);
        b.set_span(plain, span, true);
        let made = b.as_nullable(plain);
        b.replace_with(read, made);
    }
}
