//! Nullable values.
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

use super::{R, Translator, Want, not_yet};
use crate::ops::{self, Spelling};
use crate::tree::{Bin, Block, Expr, Unary};
use temper_tmpl::analysis::{binds_nullable, checks_type_param, walk};
use temper_tmpl::{DeclId, Node, NodeId, TypeId};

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
        let result = self.p.signature(callee).map(|s| s.result);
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
            // `x.map(f)` for `|x| f(x)` (clippy's `redundant_closure`).
            let f = match &args[0] {
                Expr::Call(g, xs)
                    if !by_ref
                        && matches!(&**g, Expr::Path(_))
                        && matches!(&xs[..], [Expr::Path(x)] if x == name) =>
                {
                    (**g).clone()
                }
                _ => Expr::Closure(vec![name.to_string()], Block::of(args[0].clone())),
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
