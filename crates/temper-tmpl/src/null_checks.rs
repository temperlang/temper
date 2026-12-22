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
//! one nothing, on a true one `while (true)`, `!`, `&&`, and `||` on one
//! what they then always are, each after the statements that ran the
//! check's value, as hosts reject code that never runs (C#'s CS0162 under
//! `-warnaserror+`, Java's "unreachable statement"). So are what they
//! leave: statements after a `while (true)` with no `break`, a `do` on a
//! false condition, and `a || true` or `a && false`, as `a`'s effects and
//! the constant, where the constant runs nothing first (what it runs
//! first runs only where `a` doesn't decide, so that stays).

use crate::analysis::PureCore;
use crate::ids::NodeId;
use crate::schema::{Kind, Node};
use crate::{Builder, Program};
use std::collections::HashSet;

/// Picks the values whose null checks [`fold_where`] folds.
pub type Picked<'a> = &'a dyn Fn(&Program, NodeId) -> bool;

/// The program with each `isNull(asNullable(x))` whose `x` `picked`
/// picks folded to `false`, and the conditions that decides reduced, or
/// `None` where it has none. `picked` sees the value, not only its type,
/// as a target may hold one value of a type as a value type and another
/// boxed (Java's `int` local and a generic call's `Integer`).
pub fn fold_where(p: &Program, picked: Picked<'_>) -> Option<Program> {
    lower(p, Some(picked), &HashSet::new(), false)
}

/// [`fold_where`] for every value, for a target whose hosts can't pass
/// null for a value of a non-nullable type at all (Rust's), where so a
/// `let`, not a `var`, whose value a fold made never null,
/// `asNullable(x)`, as `let e = s?.isEmpty` for a `String` `s`, is never
/// null either: it's of `x`'s type, read as `asNullable(e)`, as the
/// frontend makes an inferred one of a value never null, so checks of it
/// fold too, as `e ?? true`, in the same pass, as a `let` comes before
/// its reads. One whose value was so as written, as `let f: F? = g`,
/// stays nullable, on purpose.
pub fn fold_all(p: &Program) -> Option<Program> {
    lower(p, Some(&|_, _| true), &HashSet::new(), true)
}

/// The program with the conditions that `folded`, the literals that null
/// checks folded to, decide reduced, or `None` where nothing changes.
pub fn reduce(p: &Program, folded: &HashSet<NodeId>) -> Option<Program> {
    if folded.is_empty() {
        return None;
    }
    lower(p, None, folded, false)
}

/// Folds the checks `picked` picks, reduces what they and `folded`
/// decide, and narrows `let`s where `narrow` ([`fold_all`]).
fn lower(
    p: &Program,
    picked: Option<Picked<'_>>,
    folded: &HashSet<NodeId>,
    narrow: bool,
) -> Option<Program> {
    // Children before parents, so each sees its parts reduced, and left
    // to right, so a `let` before its reads.
    let mut order = Vec::new();
    for m in &p.modules {
        for &root in (m.items.iter().chain(&m.test_items).chain(&m.tests))
            .chain([&m.init])
            .chain(&m.test_init)
        {
            post_order(p, root, &mut order);
        }
    }
    // Nothing to fold or reduce, as where the frontend's own `if`s took
    // every folded literal apart, and no copy of the program.
    let checks = |n: NodeId| picked.is_some() && p.nodes.kind(n) == Kind::IsNull;
    if !order.iter().any(|&n| folded.contains(&n) || checks(n)) {
        return None;
    }
    let mut b = Builder::from_program(p.clone());
    let mut r = Reducer {
        b: &mut b,
        picked,
        narrow,
        known: folded.clone(),
        inlined: HashSet::new(),
        reduced: HashSet::new(),
        read: HashSet::new(),
        narrowed: HashSet::new(),
        pure: PureCore::default(),
        changed: false,
    };
    for &id in &order {
        r.visit(id);
    }
    if !r.changed {
        return None;
    }
    b.renumber();
    Some(b.finish())
}

/// `id`'s subtree, each node after its kids, left to right.
fn post_order(p: &Program, id: NodeId, order: &mut Vec<NodeId>) {
    for &kid in p.nodes.kids(id) {
        post_order(p, kid, order);
    }
    order.push(id);
}

struct Reducer<'b, 'f> {
    b: &'b mut Builder,
    /// Picks the values whose checks fold, if any.
    picked: Option<Picked<'f>>,
    /// Whether to narrow `let`s that folds made never null ([`fold_all`]).
    narrow: bool,
    /// The literals that are a folded check's outcome.
    known: HashSet<NodeId>,
    /// The statements reduced to a block, whose statements their blocks
    /// take in where it declares nothing, so `{ if (true) { s; } }` is
    /// `{ s; }`.
    inlined: HashSet<NodeId>,
    /// The values reduced to one of their parts.
    reduced: HashSet<NodeId>,
    /// The locals read so far.
    read: HashSet<crate::DeclId>,
    /// The `let`s narrowed, whose later reads are `asNullable(t)`.
    narrowed: HashSet<crate::DeclId>,
    pure: PureCore,
    changed: bool,
}

impl Reducer<'_, '_> {
    fn visit(&mut self, id: NodeId) {
        let nodes = &self.b.program().nodes;
        match nodes.get(id) {
            // A `let` of a nullable type, not a `var`, whose value a fold
            // made never null, `asNullable(x)`, as `x`'s type.
            Node::Let {
                local,
                init: Some(init),
            } if self.narrow && self.reduced.contains(&init) && !self.read.contains(&local) => {
                let Node::AsNullable { value } = nodes.get(init) else {
                    return;
                };
                let decl = self.b.program().decls.get(local);
                if !self.b.program().types.is_nullable(decl.ty)
                    || decl.facts.contains(crate::Facts::VAR)
                {
                    return;
                }
                let ty = nodes.ty(value);
                self.b.set_decl_type(local, ty);
                let made = self.b.let_stmt(local, Some(value));
                self.b.replace_with(id, made);
                self.narrowed.insert(local);
            }
            Node::Local { local } => {
                self.read.insert(local);
                if self.narrowed.contains(&local) {
                    let span = nodes.span(id);
                    let plain = self.made(span, |b| b.local(local));
                    let made = self.b.as_nullable(plain);
                    self.b.replace_with(id, made);
                }
            }
            Node::IsNull { value } => {
                let Node::AsNullable { value: x } = nodes.get(value) else {
                    return;
                };
                if !self.picked.is_some_and(|f| f(self.b.program(), x)) {
                    return;
                }
                let stmts = self.runs(id, x);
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
                // `a && true` and `a || false` are `a`; and `a && false`
                // and `a || true` their outcome, after what of `a` must
                // run, as hosts' linters reject `if a { true } else {
                // true }` (clippy's `needless_bool`). A right side that
                // runs statements first runs them only where `a` doesn't
                // decide, so it stays.
                let and = nodes.kind(id) == Kind::And;
                match (self.outcome(left), self.outcome(right)) {
                    (Some((stmts, value)), _) if value != and => self.outcome_at(id, stmts, value),
                    (Some((stmts, _)), _) => self.value_at(id, stmts, right),
                    (None, Some((stmts, value))) if stmts.is_empty() && value == and => {
                        self.value_at(id, stmts, left)
                    }
                    (None, Some((stmts, value))) if stmts.is_empty() => {
                        let runs = self.runs(id, left);
                        self.outcome_at(id, runs, value)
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
            // null, as `x` ([`let_then_read`]).
            Node::BlockValue { stmts, value } if self.reduced.contains(&value) => {
                let stmts = nodes.list(stmts);
                if let Some(init) = let_then_read(self.b.program(), stmts, value) {
                    let rest = stmts[..stmts.len() - 1].to_vec();
                    self.value_at(id, rest, init);
                }
            }
            // Reduced statements' blocks taken in, and what follows a
            // loop that a folded check made endless dropped, as hosts
            // reject code that never runs (rustc's `unreachable_code`).
            Node::Block { stmts } => {
                let stmts = nodes.list(stmts);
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
                if let Some(at) = kept.iter().position(|&s| self.endless(s)) {
                    kept.truncate(at + 1);
                }
                if kept != stmts {
                    let made = self.b.block(&kept);
                    self.b.replace_with(id, made);
                    self.changed = true;
                }
            }
            // `while (true)` stays, and one whose checked value runs
            // first, `while ({ s; true }) b`, is `while (true) { s; b }`,
            // which hosts see as endless, as they don't `while ({ s;
            // true })` (Java's "missing return statement" for what
            // follows it), and runs `s` each time round still, a
            // `continue` too.
            Node::While { label, cond, body } => match self.outcome(cond) {
                Some((stmts, false)) => self.stmts_at(id, &stmts),
                Some((mut stmts, true)) if !stmts.is_empty() => {
                    let span = nodes.span(id);
                    match nodes.get(body) {
                        Node::Block { stmts: inner } => stmts.extend_from_slice(nodes.list(inner)),
                        _ => stmts.push(body),
                    }
                    let lit = self.made(span, |b| b.bool_lit(true));
                    self.known.insert(lit);
                    let body = self.made(span, |b| b.block(&stmts));
                    let made = self.made(span, |b| b.while_loop(label, lit, body));
                    self.b.replace_with(id, made);
                    self.changed = true;
                }
                _ => {}
            },
            // `do { b } while (false)` is `b` once, but where `b` breaks
            // or continues it.
            Node::DoWhile { label, body, cond } => {
                if let Some((stmts, false)) = self.outcome(cond) {
                    if self.jumps_to(body, label) {
                        return;
                    }
                    let nodes = &self.b.program().nodes;
                    let mut all = match nodes.get(body) {
                        Node::Block { stmts } => nodes.list(stmts).to_vec(),
                        _ => vec![body],
                    };
                    if !stmts.is_empty() {
                        // The body's own locals stay in its scope.
                        all = vec![body];
                        all.extend(stmts);
                    }
                    self.stmts_at(id, &all);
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

    /// Whether `stmt` is a `while` on a folded check's `true` that
    /// nothing breaks out of, so never ends but by a `return` or a throw.
    /// Not where statements run before the `true`, which hosts don't see
    /// as endless, though none do once the `while` is reduced.
    fn endless(&self, stmt: NodeId) -> bool {
        let Node::While { label, cond, body } = self.b.program().nodes.get(stmt) else {
            return false;
        };
        matches!(self.outcome(cond), Some((stmts, true)) if stmts.is_empty())
            && !self.breaks(body, label)
    }

    /// Whether something under `body` breaks out of the loop `label`.
    fn breaks(&self, body: NodeId, label: crate::DeclId) -> bool {
        let p = self.b.program();
        let mut found = false;
        crate::analysis::walk(p, body, &mut |n| {
            found |= matches!(p.nodes.get(n), Node::Break { label: l } if l == label);
        });
        found
    }

    /// Whether something under `body` breaks out of or continues the
    /// loop `label`.
    fn jumps_to(&self, body: NodeId, label: crate::DeclId) -> bool {
        let p = self.b.program();
        let mut found = false;
        crate::analysis::walk(p, body, &mut |n| {
            found |= matches!(p.nodes.get(n),
                Node::Break { label: l } | Node::Continue { label: l } if l == label);
        });
        found
    }

    /// The statements that run what of `x` must still run, its value
    /// dropped ([`discarded`](crate::analysis::discarded)), spanned as
    /// `id`.
    fn runs(&mut self, id: NodeId, x: NodeId) -> Vec<NodeId> {
        let runs = crate::analysis::discarded(self.b.program(), &mut self.pure, x);
        let span = self.b.program().nodes.span(id);
        (runs.into_iter())
            .map(|n| self.made(span, |b| b.expr_statement(n)))
            .collect()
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

/// A block's value, `x` after `let x = v` last of its statements
/// `stmts`, as `x ?? d` leaves once its check folds, as `v` alone, which
/// hosts' linters want (clippy's `let_and_return`): `v`, unless the
/// statements before read `x`.
pub fn let_then_read(p: &Program, stmts: &[NodeId], value: NodeId) -> Option<NodeId> {
    let (&last, before) = stmts.split_last()?;
    let Node::Let {
        local,
        init: Some(init),
    } = p.nodes.get(last)
    else {
        return None;
    };
    let reads = |n: NodeId| matches!(p.nodes.get(n), Node::Local { local: l } if l == local);
    if !reads(value) {
        return None;
    }
    let mut read = false;
    for &s in before {
        crate::analysis::walk(p, s, &mut |n| read |= reads(n));
    }
    (!read).then_some(init)
}
