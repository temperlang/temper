//! Nullable values, `orelse`, and `catch`.
//!
//! `T?` is `Option<T>`, as Kotlin's (`String?` parameters are
//! `Option<impl ToArcString>`, mapped to `Option<Arc<String>>`, as
//! Kotlin's are): `null` is `None`, a value where a nullable one is
//! wanted `Some(x)`, a null check `x.is_none()` (`x.is_some()` negated),
//! and a value that a null check narrowed `x.unwrap()`, cloned first if
//! its place wants one of its own, else borrowed (`x.as_ref().unwrap()`);
//! an `if` on a null check of a local that reads it only narrowed is
//! `if let Some(x) = &x`, and one picking it or a fallback
//! `x.unwrap_or(d)`, as clippy wants. A call that binds a type parameter
//! `T` to a nullable type flattens its `T?`s, `Option<Option<A>>`s
//! (`.flatten()`, `.map(Some)`), and a null check on a bare `T` is
//! refused, as Rust can't tell whether a `T` is an `Option`
//! (notes/tmpl/nodes.md, "Nullable type parameters").
//! `==` with a side that may be null compares the `Option`s, which Rust
//! does by value, or `x.is_none()` against `null`; `Float64`'s, which
//! orders NaN as Temper does, zips them.
//!
//! `orelse` runs its body where it may fail: a single failing call
//! as the `Result` it returns, else a closure returning one, and takes
//! the fallback with `unwrap_or` (a literal or a name) or
//! `unwrap_or_else`; standing alone, `if body.is_err() { fallback }`.
//! Kotlin writes labeled blocks with a result local for each. A fallback
//! that fails or jumps, which can't run in a closure, follows `if let
//! Ok(v) = attempt { v } else`, the attempt held in a local first where
//! it takes lines.
//!
//! A `catch` (RFC 164) runs its body so too, as a `Result` of exactly
//! what it may fail with ([`Translator::handled`]), then handles its
//! `Err` ([`Translator::catch`]), never a panic: no `catch_unwind`.

use super::{Frame, R, Translator, Want, not_yet};
use crate::ops::{self, Spelling};
use crate::tree::{Bin, Block, Expr, Fail, Stmt, Unary, panic_caused_by};
use temper_tmpl::analysis::{binds_nullable, checks_type_param, walk};
use temper_tmpl::declared_errors::{errors_under, join};
use temper_tmpl::{DeclId, Flags, Node, NodeId, TypeId};

impl Translator<'_> {
    /// An argument `e` (node `a`) of `call` for a parameter typed `T?`,
    /// where the call binds `T` to a nullable type, so the parameter is
    /// an `Option<Option<A>>` (`analysis::binds_nullable`): a value
    /// wrapped as it's made, `Some(Some(x))`, else `e.map(Some)`, so a
    /// `null` is the parameter's `None`, as Temper's `A??` is `A?`; and
    /// `None` as it is.
    pub(crate) fn nested_arg(
        &self,
        call: NodeId,
        param: Option<TypeId>,
        a: NodeId,
        e: Expr,
    ) -> Expr {
        if !param.is_some_and(|t| binds_nullable(self.p, call, t)) {
            return e;
        }
        match self.p.nodes.get(a) {
            Node::Null {} | Node::Omitted {} => e,
            Node::AsNullable { .. } => Expr::path("Some").call(vec![e]),
            _ => e.method("map", vec![Expr::path("Some")]),
        }
    }

    /// A call `e` of `callee` whose result is a `T?` where the call binds
    /// `T` to a nullable type, an `Option<Option<A>>`, flattened to the
    /// `Option<A>` that the call's type is (`analysis::binds_nullable`).
    pub(crate) fn flattened(&self, call: NodeId, callee: DeclId, e: Expr) -> Expr {
        let result = self.p.signature(callee).map(|s| s.pass);
        if result.is_some_and(|t| binds_nullable(self.p, call, t)) {
            e.method("flatten", Vec::new())
        } else {
            e
        }
    }

    /// Refuses a null check of a value of a bare type parameter, as `x ==
    /// null` for `x: T` (`analysis::checks_type_param`): whether it's
    /// null depends on whether `T` is bound to an `Option`, which a
    /// generic function can't tell, where `Some(x).is_none()` was always
    /// false.
    pub(crate) fn checkable(&self, value: NodeId) -> R<()> {
        if checks_type_param(self.p, value) {
            return not_yet(
                "a null check of a value of a type parameter, which Rust can't make, as `T` may be \
                 bound to a nullable type or not; take a `T?` instead (RFC 684, \"Flat options\")",
            );
        }
        Ok(())
    }

    /// A nullable value narrowed to its type.
    pub(crate) fn non_null(&mut self, id: NodeId, value: NodeId, want: Want) -> R<Expr> {
        let ty = self.p.nodes.ty(id);
        if let Node::Local { local } = self.p.nodes.get(value) {
            if let Some(&copy) = self.narrowed.get(&local) {
                // Bound by `if let`: the value, or a reference to it.
                let name = Expr::path(self.name(local));
                return Ok(match want {
                    Want::Owned | Want::IntoArc if !copy => name.method("clone", Vec::new()),
                    _ => name,
                });
            }
        }
        if self.is_copy(ty) {
            return Ok(self
                .expr(value, Want::Borrowed)?
                .method("unwrap", Vec::new()));
        }
        Ok(match want {
            Want::Owned | Want::IntoArc => {
                self.expr(value, Want::Owned)?.method("unwrap", Vec::new())
            }
            Want::Borrowed | Want::Display => self
                .expr(value, Want::Borrowed)?
                .method("as_ref", Vec::new())
                .method("unwrap", Vec::new()),
        })
    }

    /// An `Omitted` argument for an optional parameter of the program's
    /// own, typed `T?`, as Kotlin's: `None`, typed for an `Option<impl
    /// ToArcString>`, whose type Rust can't infer.
    pub(crate) fn omitted(&mut self, param: Option<TypeId>) -> R<Expr> {
        match param {
            Some(t) if self.is_nullable_string(t) => {
                self.uses.insert("std::sync::Arc");
                Ok(Expr::path("None::<Arc<String>>"))
            }
            Some(t) if self.p.types.is_nullable(t) => Ok(Expr::path("None")),
            _ => not_yet("an argument left out of a parameter that isn't nullable"),
        }
    }

    /// `coalesce(x, d)`, a parameter's default: `x.unwrap_or(d)` where
    /// `d` is a literal or a name, `x.unwrap_or_else(|| d)` where it may
    /// run in a closure, else `if let Some(x) = x { x } else { d }`; or
    /// for a nullable default, `x.or(d)` and so on, and `x` alone for
    /// null. A parameter's value is moved, its only read.
    pub(crate) fn coalesce(&mut self, left: NodeId, right: NodeId) -> R<Expr> {
        self.checkable(left)?;
        let p = self.p;
        let x = match p.nodes.get(left) {
            Node::Local { local } if p.decls.get(local).kind == temper_tmpl::DeclKind::Param => {
                Expr::path(self.name(local))
            }
            _ => self.expr(left, Want::Owned)?,
        };
        if matches!(p.nodes.get(right), Node::Null {}) {
            return Ok(x);
        }
        let d = self.expr(right, Want::Owned)?;
        let nullable = p.types.is_nullable(p.nodes.ty(right));
        let (eager, lazy) = if nullable {
            ("or", "or_else")
        } else {
            ("unwrap_or", "unwrap_or_else")
        };
        if simple(&d) {
            return Ok(x.method(eager, vec![d]));
        }
        if closure_safe(&d) {
            // A call of nothing is a function's name, as clippy wants.
            let f = match d {
                Expr::Call(f, args) if args.is_empty() && matches!(*f, Expr::Path(_)) => *f,
                d => Expr::Closure(Vec::new(), Block::of(d)),
            };
            return Ok(x.method(lazy, vec![f]));
        }
        let Expr::Path(name) = &x else {
            return not_yet("a coalesced value that isn't a name");
        };
        let value = if nullable {
            Expr::path("Some").call(vec![Expr::path(name)])
        } else {
            Expr::path(name)
        };
        Ok(Expr::If(
            Box::new(Expr::path(format!("let Some({name}) = {name}"))),
            Block::of(value),
            Block::of(d),
        ))
    }

    /// `left == right`, either maybe null.
    pub(crate) fn eq_nullable(
        &mut self,
        op: temper_tmpl::ops::Op,
        left: NodeId,
        right: NodeId,
    ) -> R<Expr> {
        let p = self.p;
        let null = |n: NodeId| matches!(p.nodes.get(n), Node::Null {});
        if null(left) && null(right) {
            return Ok(Expr::path("true"));
        }
        self.checkable(left)?;
        self.checkable(right)?;
        if null(right) {
            return Ok(self
                .expr(left, Want::Borrowed)?
                .method("is_none", Vec::new()));
        }
        if null(left) {
            return Ok(self
                .expr(right, Want::Borrowed)?
                .method("is_none", Vec::new()));
        }
        match ops::spelling(op) {
            Some(Spelling::Bin(Bin::Eq) | Spelling::StrBin(Bin::Eq)) => {
                let side = |t: &mut Self, n: NodeId| match p.nodes.get(n) {
                    Node::AsNullable { .. } => t.expr(n, Want::Owned),
                    _ => t.expr(n, Want::Borrowed),
                };
                let a = side(self, left)?;
                let b = side(self, right)?;
                Ok(Expr::bin(Bin::Eq, a, b))
            }
            Some(Spelling::FloatCmp(Some(Bin::Eq))) => {
                // `a.zip(b).map_or(a.is_none() && b.is_none(), |(a, b)| …)`,
                // for names, which may be read twice.
                let plain = |n: NodeId| matches!(p.nodes.get(n), Node::Local { .. });
                if !plain(left) || !plain(right) {
                    return not_yet("Float64's == of nullable values that aren't locals");
                }
                let a = self.expr(left, Want::Borrowed)?;
                let b = self.expr(right, Want::Borrowed)?;
                let both = Expr::bin(
                    Bin::And,
                    a.clone().method("is_none", Vec::new()),
                    b.clone().method("is_none", Vec::new()),
                );
                let eq = ops::apply(
                    Spelling::FloatCmp(Some(Bin::Eq)),
                    vec![Expr::path("a"), Expr::path("b")],
                )
                .unwrap_or_else(|| Expr::path("false"));
                let f = Expr::Closure(vec!["(a, b)".into()], Block::of(eq));
                Ok(a.method("zip", vec![b]).method("map_or", vec![both, f]))
            }
            _ => not_yet("== of nullable values of this type"),
        }
    }

    /// Whether anything under `id`, not `id` itself, may fail, or
    /// returns, but in a function literal, whose errors and returns are
    /// its own.
    fn fails_below(&self, id: NodeId) -> bool {
        let p = self.p;
        let fails = |n: NodeId| {
            p.nodes.flags(n).contains(Flags::MAY_FAIL)
                || matches!(p.nodes.get(n), Node::Return { .. })
        };
        (p.nodes.kids(id).iter()).any(|&k| match p.nodes.get(k) {
            Node::FunctionLiteral { .. } => false,
            _ => fails(k) || self.fails_below(k),
        })
    }

    /// Whether an `orelse`'s body may fail to its fallback: something in
    /// it fails, outside an `orelse` of its own and function literals.
    fn may_fail(&self, id: NodeId) -> bool {
        let p = self.p;
        if p.nodes.flags(id).contains(Flags::MAY_FAIL) {
            return true;
        }
        match p.nodes.get(id) {
            Node::OrElse { fallback, .. } | Node::Catch { fallback, .. } => self.may_fail(fallback),
            Node::FunctionLiteral { .. } => false,
            _ => p.nodes.kids(id).iter().any(|&k| self.may_fail(k)),
        }
    }

    /// Whether code may fail, return, or jump anywhere in it, so it
    /// can't run in a closure.
    fn escapes(&self, id: NodeId) -> bool {
        let p = self.p;
        let mut found = false;
        walk(p, id, &mut |n| {
            found |= p.nodes.flags(n).contains(Flags::MAY_FAIL)
                || matches!(
                    p.nodes.get(n),
                    Node::Return { .. } | Node::Break { .. } | Node::Continue { .. }
                );
        });
        found
    }

    /// What a handler around `body` handles, its body's `Result`'s
    /// error: the error type nearest above all its errors
    /// (`temper_tmpl::declared_errors::join`), so a handler catches exactly
    /// those, never a panic.
    pub(crate) fn handled(&self, body: NodeId) -> R<TypeId> {
        let p = self.p;
        let fails: Vec<TypeId> = (errors_under(p, body).into_iter())
            .map(|(_, f)| f)
            .collect();
        match join(p, self.error_root, &fails) {
            Some(fail) => Ok(fail),
            // Backends drop handlers whose bodies can't fail first.
            None => not_yet("a handler whose body can't fail"),
        }
    }

    /// An `orelse`'s or a `catch`'s body as a `Result`.
    fn attempt(&mut self, body: NodeId) -> R<Expr> {
        let fail = self.handled(body)?;
        let outer = std::mem::replace(&mut self.fails, Some(fail));
        let orelse = std::mem::take(&mut self.orelse);
        let result = self.attempt_inner(body);
        self.fails = outer;
        self.orelse = orelse;
        result
    }

    /// Whether `body` returns, breaks, or continues, which a closure
    /// around it can't.
    fn jumps(&self, body: NodeId) -> bool {
        jumps_out(self.p, body)
    }

    /// A Void body's statements: a block's, its value too unless it's
    /// `void`.
    fn body_stmts(&mut self, body: NodeId, out: &mut Vec<Stmt>) -> R<()> {
        let p = self.p;
        match p.nodes.get(body) {
            Node::BlockValue { stmts, value } => {
                for &s in p.nodes.list(stmts) {
                    self.stmt(s, out)?;
                }
                match p.nodes.get(value) {
                    Node::VoidLit {} => {}
                    _ => {
                        let v = self.expr(value, Want::Owned)?;
                        out.push(Stmt::Expr(v));
                    }
                }
                Ok(())
            }
            _ => self.stmt(body, out),
        }
    }

    /// A statement `orelse` or `catch` whose body jumps, as a `break` of
    /// a loop around it: the body in place, in a labeled
    /// block that an error breaks out of to the fallback, and that a body
    /// run to its end skips the fallback from: `'ok: { 'orelse: { …;
    /// break 'ok; } fallback; }`. A `?` in the body (outside its
    /// closures) is `if let Ok(v) = e { v } else { break 'orelse; }`; in
    /// a `catch`'s, `match e { Ok(v) => v, Err(failure) => { local =
    /// Into::into(failure); break 'catch; } }` (`failure` a name nothing
    /// else has), its local declared first
    /// (`let local: E;`). With `orelse panic()`, the body alone, whose
    /// errors panic in place, saying their error ([`Fail::Panic`]).
    fn in_place(
        &mut self,
        body: NodeId,
        local: Option<DeclId>,
        fallback: NodeId,
        out: &mut Vec<Stmt>,
    ) -> R<()> {
        let depth = self.orelse.len();
        let suffix = if depth == 0 {
            String::new()
        } else {
            (depth + 1).to_string()
        };
        let label = match local {
            Some(_) => format!("'catch{suffix}"),
            None => format!("'orelse{suffix}"),
        };
        let ok = format!("'ok{suffix}");
        if !self.may_fail(body) {
            // Its fallback never runs: std's `parseJsonNumber`'s `do { … }
            // orelse panic()`, whose one error has an `orelse` of its own.
            return self.body_stmts(body, out);
        }
        let caught = match local {
            Some(local) if self.is_cell(local) => return not_yet("a cell caught in place"),
            Some(local) => Some((self.name(local), self.ty(self.p.decls.get(local).ty)?)),
            None => None,
        };
        let fail = self.handled(body)?;
        let caught_name = caught.as_ref().map(|(name, _)| name.clone());
        self.orelse
            .push((label.clone(), caught_name.clone().map(|n| (n, fail))));
        // A frame of no loop, so jumps out of it name their loops, as
        // Rust's labeled blocks need ([`Translator::plan_labels`]).
        self.loops.push(Frame {
            label: DeclId::NONE,
            labeled_body: false,
            body,
        });
        let mut stmts = Vec::new();
        let result = self.body_stmts(body, &mut stmts);
        self.loops.pop();
        self.orelse.pop();
        result?;
        // `orelse panic()` panics where the body fails, its error the
        // cause, so the body needs no block to break out of.
        if matches!(self.p.nodes.get(fallback), Node::Panic {}) {
            crate::tree::retarget_tries(&mut stmts, Fail::Panic(&label));
            out.append(&mut stmts);
            return Ok(());
        }
        let bound = self.free_name("failure");
        let retarget = match &caught_name {
            Some(name) => Fail::Catch(&label, name, &bound),
            None => Fail::Break(&label),
        };
        if !crate::tree::retarget_tries(&mut stmts, retarget) {
            return not_yet("an error too long for a line in a handler's body that jumps");
        }
        // A body that ends in a `return` on every path (std's
        // `parseJsonObject`) needs no `break` past the fallback, nor the
        // block it would break out of.
        let diverges = crate::tree::diverges(&stmts);
        if !diverges {
            stmts.push(Stmt::Break(Some(ok.clone())));
        }
        let mut fallback_stmts = Vec::new();
        if let Some((name, ty)) = caught {
            fallback_stmts.push(Stmt::Let {
                name,
                mutable: false,
                ty: Some(ty),
                value: None,
            });
        }
        fallback_stmts.push(Stmt::Labeled {
            label,
            body: Block::new(stmts, None),
        });
        match local {
            Some(_) => self.body_stmts(fallback, &mut fallback_stmts)?,
            None => {
                let f = self.expr(fallback, Want::Owned)?;
                fallback_stmts.push(Stmt::Expr(f));
            }
        }
        if diverges {
            out.append(&mut fallback_stmts);
        } else {
            out.push(Stmt::Labeled {
                label: ok,
                body: Block::new(fallback_stmts, None),
            });
        }
        Ok(())
    }

    fn attempt_inner(&mut self, body: NodeId) -> R<Expr> {
        let p = self.p;
        if p.nodes.flags(body).contains(Flags::MAY_FAIL)
            && !self.fails_below(body)
            && self.try_strips(body)
        {
            if let Expr::Try(inner) = self.expr(body, Want::Owned)? {
                return Ok(*inner);
            }
        }
        if self.jumps(body) {
            return not_yet("a jump out of an orelse's body, as a value");
        }
        let ty = p.nodes.ty(body);
        let mut stmts = Vec::new();
        // Whether a statement before the value may fail, with a `?`, and
        // whether one before the last may.
        let (mut stmts_fail, mut before_last_fail) = (false, false);
        let value = match p.nodes.get(body) {
            Node::BlockValue { stmts: kids, value } => {
                for &s in p.nodes.list(kids) {
                    before_last_fail = stmts_fail;
                    walk(p, s, &mut |n| {
                        stmts_fail |= p.nodes.flags(n).contains(Flags::MAY_FAIL);
                    });
                    self.stmt(s, &mut stmts)?;
                }
                value
            }
            _ => body,
        };
        let v = if self.p.nodes.ty(value) == TypeId::VOID && ty == TypeId::VOID {
            // `void` itself is no statement (clippy's `no_effect`).
            if !matches!(p.nodes.get(value), Node::VoidLit {}) {
                let v = self.expr(value, Want::Owned)?;
                stmts.push(Stmt::Expr(v));
            }
            // A body that ends in a `throw` gives its error, typed, as
            // nothing follows it (rustc's `unreachable_code`).
            if let Some(Stmt::Return(Some(Expr::Call(f, x)))) = stmts.last() {
                if **f == Expr::path("Err") {
                    let fail = self.error_ty(self.handled(body)?)?;
                    let failed = Expr::path(format!("Err::<(), {fail}>")).call(x.clone());
                    stmts.pop();
                    // With no `?` before it, a block (clippy's
                    // `redundant_closure_call`).
                    if stmts.is_empty() {
                        return Ok(failed);
                    }
                    let block = Block::new(stmts, Some(failed));
                    return Ok(match before_last_fail {
                        true => Expr::Closure(Vec::new(), block).call(Vec::new()),
                        false => Expr::Block(block),
                    });
                }
            }
            Expr::path("()")
        } else {
            self.expr(value, Want::Owned)?
        };
        // `Ok(e?)` is `e`, after statements too (clippy's
        // `needless_question_mark`); `e`'s type gives the closure's. With
        // no other `?`, a block will do (clippy's `redundant_closure_call`).
        // A `?` inside `e` itself, as `div(to_int(x)? as f64, 100.0)`,
        // needs the closure too, or it would be the function's.
        let inner_fails = self.fails_below(value);
        // Only where what `e` fails with is the closure's, which `?`
        // converts it into otherwise.
        let strips = self.try_strips(value);
        let tail = match v {
            Expr::Try(e) if strips && stmts.is_empty() && !inner_fails => return Ok(*e),
            Expr::Try(e) if strips && !stmts_fail && !inner_fails => {
                return Ok(Expr::Block(Block::new(stmts, Some(*e))));
            }
            Expr::Try(e) if strips => *e,
            // A `throw`, `return Err(…)`, gives the closure's result,
            // `Err(…)` (`Ok(return …)` is `unreachable_code`, and a tail
            // `return` clippy's `needless_return`), or the block's, with
            // no `?` before it.
            Expr::Return(Some(e)) if !stmts_fail && !inner_fails => {
                return Ok(Expr::Block(Block::new(stmts, Some(*e))));
            }
            Expr::Return(Some(e)) => *e,
            v => {
                let Some(fail) = self.fails else {
                    return not_yet("an orelse's body that can't fail");
                };
                Expr::path(format!("Ok::<_, {}>", self.error_ty(fail)?)).call(vec![v])
            }
        };
        let closure = Expr::Closure(Vec::new(), Block::new(stmts, Some(tail)));
        Ok(closure.call(Vec::new()))
    }

    /// `body orelse fallback` as a value.
    pub(crate) fn or_else(&mut self, ty: TypeId, body: NodeId, fallback: NodeId) -> R<Expr> {
        if ty == TypeId::VOID {
            return not_yet("an orelse of type Void as a value");
        }
        // A fallback that never runs, as `(a orelse 2) orelse 3`'s `3`.
        if !self.may_fail(body) {
            return self.expr(body, Want::Owned);
        }
        let attempt = self.attempt(body)?;
        let f = self.expr(fallback, Want::Owned)?;
        if self.escapes(fallback) {
            // `if let Ok(v) = attempt { v } else { fallback }`, where the
            // fallback's `?` or jump is the function's, not a closure's
            // (std's `JsonNumericToken.asInt32`).
            let mut els = match f {
                Expr::Block(b) => b,
                f => Block::of(f),
            };
            // A `return` ending it is a statement, as rustfmt writes it.
            if let Some(Expr::Return(v)) = els.tail.as_deref() {
                els.stmts.push(Stmt::Return(v.as_deref().cloned()));
                els.tail = None;
            }
            if let Some(made) = crate::tree::if_ok(&attempt, els.clone()) {
                return Ok(made);
            }
            // An attempt on lines, which the `let` can't take, is held
            // first, under a name no declaration has: `{ let attempt = …;
            // if let Ok(v) = attempt { v } else { fallback } }`.
            let held = self.free_name("attempt");
            let Some(made) = crate::tree::if_ok(&Expr::path(held.as_str()), els) else {
                return not_yet("an orelse whose fallback fails or jumps, held");
            };
            let stmts = vec![Stmt::Let {
                name: held,
                mutable: false,
                ty: None,
                value: Some(attempt),
            }];
            return Ok(Expr::Block(Block::new(stmts, Some(made))));
        }
        Ok(if simple(&f) {
            attempt.method("unwrap_or", vec![f])
        } else if matches!(self.p.nodes.get(fallback), Node::Panic {}) {
            let f = Expr::Closure(vec!["e".into()], Block::of(panic_caused_by("{e}")));
            attempt.method("unwrap_or_else", vec![f])
        } else {
            let f = Expr::Closure(vec!["_".into()], Block::of(f));
            attempt.method("unwrap_or_else", vec![f])
        })
    }

    /// `body orelse fallback` standing alone: `if body.is_err() {
    /// fallback }`.
    pub(crate) fn or_else_stmt(
        &mut self,
        body: NodeId,
        fallback: NodeId,
        out: &mut Vec<Stmt>,
    ) -> R<()> {
        if self.jumps(body) {
            return self.in_place(body, None, fallback, out);
        }
        let attempt = self.attempt(body)?;
        // A closure called in place that can't fail, as a state machine's
        // step with nothing that fails left, is its statements (clippy's
        // `redundant_closure_call`).
        if let Expr::Call(f, args) = &attempt {
            if let (Expr::Closure(params, block), true) = (&**f, args.is_empty()) {
                let fail = self.handled(body)?;
                let error = self.error_ty(fail)?;
                let unit = Expr::path(format!("Ok::<_, {error}>")).call(vec![Expr::path("()")]);
                if params.is_empty()
                    && block.tail.as_deref() == Some(&unit)
                    && !crate::tree::leave_early(&block.stmts)
                {
                    out.extend(block.stmts.iter().cloned());
                    return Ok(());
                }
            }
        }
        let mut then = Vec::new();
        match self.p.nodes.get(fallback) {
            Node::VoidLit {} => {
                out.push(Stmt::Let {
                    name: "_".into(),
                    mutable: false,
                    ty: None,
                    value: Some(attempt),
                });
                return Ok(());
            }
            Node::Panic {} => {
                out.push(Stmt::If {
                    cond: Expr::Let("Err(e)".into(), Box::new(attempt)),
                    then: Block::new(vec![Stmt::Expr(panic_caused_by("{e}"))], None),
                    els: None,
                });
                return Ok(());
            }
            _ => {
                let f = self.expr(fallback, Want::Owned)?;
                then.push(Stmt::Expr(f));
            }
        }
        out.push(Stmt::If {
            cond: attempt.method("is_err", Vec::new()),
            then: Block::new(then, None),
            els: None,
        });
        Ok(())
    }

    /// `body catch (local) { fallback }` as a value: `attempt
    /// .unwrap_or_else(|e| fallback)`; where the fallback throws,
    /// `attempt.map_err(|e| thrown)?`; and where it may fail otherwise,
    /// `attempt.or_else(|e| fallback's attempt)?`, its errors the code's
    /// own. A fallback that jumps (`return`, `break`, `continue`) is
    /// never a value: `to_tmpl` makes it a statement ([`Self::catch_stmt`]).
    pub(crate) fn catch(
        &mut self,
        ty: TypeId,
        local: DeclId,
        body: NodeId,
        fallback: NodeId,
    ) -> R<Expr> {
        if ty == TypeId::VOID {
            return not_yet("a catch of type Void as a value");
        }
        if self.jumps(fallback) {
            return not_yet("a catch's fallback that jumps, as a value");
        }
        if self.jumps(body) {
            return not_yet("a catch whose body jumps, as a value");
        }
        let attempt = self.attempt(body)?;
        let e = vec![self.name(local)];
        if let Node::Throw { value, cause, .. } = self.p.nodes.get(fallback) {
            let thrown = self.thrown(value, cause)?;
            let f = Expr::Closure(e, Block::of(thrown));
            return Ok(attempt.method("map_err", vec![f]).try_());
        }
        if self.escapes(fallback) {
            // A closure called in place for one value is that value.
            let mut handler = self.attempt(fallback)?;
            if let Expr::Call(f, args) = &handler {
                if let (Expr::Closure(params, block), true) = (&**f, args.is_empty()) {
                    if params.is_empty() && block.stmts.is_empty() {
                        if let Some(tail) = &block.tail {
                            handler = (**tail).clone();
                        }
                    }
                }
            }
            // A handler that always throws, after statements or not, maps
            // the error (clippy's `bind_instead_of_map`).
            let thrown = |tail: &Expr| match tail {
                Expr::Call(f, args) if **f == Expr::path("Err") && args.len() == 1 => {
                    Some(args[0].clone())
                }
                _ => None,
            };
            let mapped = match &handler {
                Expr::Block(b) => (b.tail.as_deref())
                    .and_then(thrown)
                    .map(|x| Block::new(b.stmts.clone(), Some(x))),
                h => thrown(h).map(Block::of),
            };
            if let Some(block) = mapped {
                let f = Expr::Closure(e, block);
                return Ok(attempt.method("map_err", vec![f]).try_());
            }
            let f = Expr::Closure(e, Block::of(handler));
            return Ok(attempt.method("or_else", vec![f]).try_());
        }
        let f = Expr::Closure(e, Block::of(self.expr(fallback, Want::Owned)?));
        Ok(attempt.method("unwrap_or_else", vec![f]))
    }

    /// `body catch (local) { fallback }` standing alone: `if let Err(e) =
    /// body { fallback }`, where the fallback may jump too, as `to_tmpl`
    /// makes one whose fallback keeps the error for code after it.
    pub(crate) fn catch_stmt(
        &mut self,
        local: DeclId,
        body: NodeId,
        fallback: NodeId,
        out: &mut Vec<Stmt>,
    ) -> R<()> {
        if self.jumps(body) {
            return self.in_place(body, Some(local), fallback, out);
        }
        let attempt = self.attempt(body)?;
        let mut then = Vec::new();
        self.body_stmts(fallback, &mut then)?;
        let bound = format!("Err({})", self.name(local));
        out.push(Stmt::If {
            cond: Expr::Let(bound, Box::new(attempt)),
            then: Block::new(then, None),
            els: None,
        });
        Ok(())
    }

    /// For an `if` on a null check of a local, `if (x == null) … else …`
    /// or `if (x != null) …`, whose branch where it isn't null reads it
    /// only narrowed and doesn't assign it: the local, and whether that
    /// branch is `then`. It's written `if let Some(x) = &x`, as clippy
    /// wants, rather than `x.unwrap()` after `x.is_none()`.
    pub(crate) fn if_let(
        &self,
        cond: NodeId,
        then: NodeId,
        els: Option<NodeId>,
    ) -> Option<(DeclId, bool)> {
        let p = self.p;
        let checked = |n: NodeId| match p.nodes.get(n) {
            Node::IsNull { value } => match p.nodes.get(value) {
                Node::Local { local } => Some(local),
                _ => None,
            },
            _ => None,
        };
        // `is StringIndex` on a string index option, an `Option<usize>`,
        // checks that it isn't `None` as a null check does, as `is
        // ValueResult` does on a generator's step's result.
        let is_index = |n: NodeId| match p.nodes.get(n) {
            Node::Is { ty, value }
                if self.string_index(ty) == Some(true) || self.step_result(ty) == Some(true) =>
            {
                match p.nodes.get(value) {
                    Node::Local { local } => Some(local),
                    _ => None,
                }
            }
            _ => None,
        };
        let (local, branch, narrowed_then) = match p.nodes.get(cond) {
            Node::IsNull { .. } => (checked(cond)?, els?, false),
            Node::Is { .. } => (is_index(cond)?, then, true),
            Node::Op { op, args, .. } if ops::spelling(op) == Some(Spelling::Unary(Unary::Not)) => {
                let [arg] = p.nodes.list(args) else {
                    return None;
                };
                match is_index(*arg) {
                    Some(local) => (local, els?, false),
                    None => (checked(*arg)?, then, true),
                }
            }
            _ => return None,
        };
        // A cell, as a state machine's locals are, is read under its lock.
        if self.narrowed.contains_key(&local) || self.is_cell(local) {
            return None;
        }
        let (mut reads, mut narrowed, mut assigned) = (0, 0, false);
        walk(p, branch, &mut |n| match p.nodes.get(n) {
            Node::Local { local: l } if l == local => reads += 1,
            Node::NonNull { value } | Node::Downcast { value } => {
                if matches!(p.nodes.get(value), Node::Local { local: l } if l == local) {
                    narrowed += 1;
                }
            }
            Node::Assign { local: l, .. } if l == local => assigned = true,
            _ => {}
        });
        (reads == narrowed && narrowed > 0 && !assigned).then_some((local, narrowed_then))
    }

    /// `let Some(x) = &x`, or `= x` for a `Copy` value.
    pub(crate) fn let_some(&self, local: DeclId) -> Expr {
        let name = self.name(local);
        let by = if self.is_copy(self.p.decls.get(local).ty) {
            ""
        } else {
            "&"
        };
        Expr::path(format!("let Some({name}) = {by}{name}"))
    }

    /// `x as T` where `x` is `T?`: `x.unwrap()`, which panics on null.
    pub(crate) fn as_non_null(&mut self, value: NodeId) -> R<Expr> {
        let v = self.expr(value, Want::Owned)?;
        Ok(v.method("unwrap", Vec::new()))
    }

    /// `!isNull(x)` as `x.is_some()`.
    pub(crate) fn is_some(&mut self, args: &[NodeId]) -> R<Option<Expr>> {
        if let [arg] = args {
            if let Node::IsNull { value } = self.p.nodes.get(*arg) {
                self.checkable(value)?;
                let v = self.expr(value, Want::Borrowed)?;
                return Ok(Some(v.method("is_some", Vec::new())));
            }
        }
        Ok(None)
    }
}

/// `if let Some(x) = x { x } else { d }` as `x.unwrap_or(d)`, as clippy
/// wants it (`&x` and `x.clone()` as `x.clone()…`), with
/// `unwrap_or_else(|| d)` where `d` isn't [`simple`]; else `e` as it is.
pub(crate) fn unwrap_or(e: Expr) -> Expr {
    let Expr::If(cond, then, els) = &e else {
        return e;
    };
    let Expr::Path(cond) = &**cond else {
        return e;
    };
    let Some(rest) = cond.strip_prefix("let Some(") else {
        return e;
    };
    let Some((name, scrutinee)) = rest.split_once(") = ") else {
        return e;
    };
    let by_ref = scrutinee.starts_with('&');
    let (Some(t), Some(d)) = (then.tail.as_deref(), els.tail.as_deref()) else {
        return e;
    };
    if !then.stmts.is_empty() || !els.stmts.is_empty() || !closure_safe(d) {
        return e;
    }
    // `if let Some(x) = x { Some(f(x)) } else { None }` as `x.map(|x| f(x))`.
    if let (Expr::Call(f, args), Expr::Path(none)) = (t, d) {
        if matches!(&**f, Expr::Path(s) if s == "Some")
            && none == "None"
            && args.len() == 1
            && closure_safe(&args[0])
        {
            let scrutinee = Expr::path(scrutinee.trim_start_matches('&'));
            let scrutinee = if by_ref {
                scrutinee.method("as_ref", Vec::new())
            } else {
                scrutinee
            };
            // `x.map(f)` where the closure only calls `f` with `x`, as
            // clippy's `redundant_closure` wants.
            let f = match &args[0] {
                Expr::Call(g, xs)
                    if matches!(&**g, Expr::Path(_))
                        && matches!(&xs[..], [Expr::Path(x)] if x == name) =>
                {
                    (**g).clone()
                }
                body => Expr::Closure(vec![name.to_string()], Block::of(body.clone())),
            };
            return scrutinee.method("map", vec![f]);
        }
    }
    let value = Expr::path(name);
    let fits = if by_ref {
        *t == value.clone().method("clone", Vec::new())
    } else {
        *t == value
    };
    if !fits {
        return e;
    }
    let x = if by_ref {
        value.method("clone", Vec::new())
    } else {
        value
    };
    if simple(d) {
        x.method("unwrap_or", vec![d.clone()])
    } else {
        let f = Expr::Closure(Vec::new(), Block::of(d.clone()));
        x.method("unwrap_or_else", vec![f])
    }
}

/// Whether an expression may run in a closure: it doesn't return, try,
/// or hold statements.
fn closure_safe(e: &Expr) -> bool {
    match e {
        Expr::Path(_) | Expr::Lit(_) | Expr::Str(_) => true,
        Expr::Call(f, args) => closure_safe(f) && args.iter().all(closure_safe),
        Expr::Method(r, _, args) => closure_safe(r) && args.iter().all(closure_safe),
        Expr::Macro(_, args) => args.iter().all(closure_safe),
        Expr::Bin(_, a, b) => closure_safe(a) && closure_safe(b),
        Expr::Unary(_, x) | Expr::Cast(x, _) | Expr::Field(x, _) => closure_safe(x),
        _ => false,
    }
}

/// A fallback cheap enough to compute whether it's needed or not: a
/// literal, a name, or `None`, as clippy's `unnecessary_lazy_evaluations`
/// wants them.
fn simple(e: &Expr) -> bool {
    match e {
        Expr::Lit(_) | Expr::Str(_) | Expr::Path(_) => true,
        Expr::Unary(Unary::Neg, x) => simple(x),
        Expr::Call(f, args) => {
            matches!(&**f, Expr::Path(s) if s == "Some") && args.len() == 1 && simple(&args[0])
        }
        _ => false,
    }
}

/// Whether `body` returns, breaks, or continues out of itself.
pub(crate) fn jumps_out(p: &temper_tmpl::Program, body: NodeId) -> bool {
    fn visit(p: &temper_tmpl::Program, id: NodeId, inner: &mut Vec<DeclId>) -> bool {
        match p.nodes.get(id) {
            // A function literal's jumps are its own.
            Node::FunctionLiteral { .. } => return false,
            Node::Return { .. } => return true,
            Node::Break { label } | Node::Continue { label } => return !inner.contains(&label),
            // Loops in it, whose own jumps stay in it.
            Node::While { label, .. } | Node::DoWhile { label, .. } => inner.push(label),
            _ => {}
        }
        p.nodes.kids(id).iter().any(|&k| visit(p, k, inner))
    }
    visit(p, body, &mut Vec::new())
}
