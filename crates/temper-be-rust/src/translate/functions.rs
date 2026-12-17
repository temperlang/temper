//! Function values in Rust, as Kotlin's Rust backend writes them: a
//! function type, or a `@fun` interface, is `Arc<dyn Fn(A) -> R + Send +
//! Sync>`; a literal is a `move` closure in an `Arc`, after clones of what
//! it captures that isn't `Copy` (so the closure is `'static`, and its
//! captures stay usable outside it); a reference to a function is the
//! function in an `Arc`; and a call of a value calls it. A local that a
//! literal captures and that's assigned is a cell, `Arc<RwLock<T>>`, read
//! with `temper_core::read_locked` and written under its lock, so the
//! closure and the function around it share it, where Kotlin's groups
//! captures in a struct.
//!
//! Prettier than Kotlin's: core's members that take a function take `&dyn
//! Fn`, so a literal there is a plain closure, borrowing what it uses,
//! and a function by name is passed as itself; where Kotlin hoists such
//! literals to top-level functions.

use super::{R, Translator, Want, not_yet};
use crate::tree::{Block, Expr, FnType, Stmt, Unary};
use temper_tmpl::{DeclId, DeclKind, Kids, Node, NodeId, TypeId};

impl Translator<'_> {
    /// A function value's type, a function type's or a `@fun`
    /// interface's, `Arc<dyn Fn(A, B) -> R + Send + Sync>`: `R` a
    /// `Result` if it may fail, or if an error parameter of its
    /// interface is given `Never<…>`, `Result<R, Infallible>`, as generic
    /// code calling it expects (`declared_errors::value_error`), and left out
    /// if `Void` and it can't; but not a host-facing parameter's, a plain
    /// function type by then (`temper_tmpl::plain_roles`).
    pub(crate) fn fn_type(&mut self, ty: TypeId) -> R<String> {
        Ok(self.fn_parts(ty)?.text())
    }

    /// A function value's type's parts, as [`Self::fn_type`] spells them.
    pub(crate) fn fn_parts(&mut self, ty: TypeId) -> R<FnType> {
        let s = self.fun_sig(ty).and_then(|sig| self.p.types.signature(sig));
        let Some(s) = s else {
            return not_yet("a function type without a signature");
        };
        if s.optional.contains(&true) {
            return not_yet("a function type with optional parameters");
        }
        let (params, result) = (s.params.to_vec(), s.pass);
        let fail = temper_tmpl::declared_errors::value_error(self.p, ty);
        let mut texts = Vec::new();
        for t in params {
            texts.push(self.ty(t)?);
        }
        let pass = match result == TypeId::VOID {
            true => None,
            false => Some(self.ty(result)?),
        };
        let result = match (pass, fail) {
            (pass, None) => pass,
            (pass, Some(fail)) => Some(self.result_of(pass, fail)?),
        };
        self.uses.insert("std::sync::Arc");
        Ok(FnType {
            params: texts,
            result,
        })
    }

    /// The signature of a function value's type, a function type or a
    /// `@fun` interface.
    pub(crate) fn fun_sig(&self, ty: TypeId) -> Option<TypeId> {
        temper_tmpl::analysis::fun_signature(self.p, ty)
    }

    /// Whether a local is a cell: captured by a literal and assigned.
    pub(crate) fn is_cell(&self, decl: DeclId) -> bool {
        self.cells.contains(&decl)
    }

    /// A cell's value: `temper_core::read_locked(&x)`.
    pub(crate) fn read_cell(&self, decl: DeclId) -> Expr {
        let name = Expr::path(self.name(decl));
        Expr::path("temper_core::read_locked").call(vec![Expr::unary(Unary::Ref, name)])
    }

    /// `*x.write().unwrap() = value;`, a cell's assignment.
    pub(crate) fn write_cell(&self, decl: DeclId, value: Expr) -> Stmt {
        let lock = Expr::path(self.name(decl))
            .method("write", Vec::new())
            .method("unwrap", Vec::new());
        Stmt::Assign(Expr::unary(Unary::Deref, lock), value)
    }

    /// A new cell holding `value`: `Arc::new(RwLock::new(value))`.
    pub(crate) fn new_cell(&mut self, value: Expr) -> Expr {
        self.uses.insert("std::sync::RwLock");
        let lock = Expr::path("RwLock::new").call(vec![value]);
        self.arc(lock)
    }

    /// A cell's type, `Arc<RwLock<T>>`.
    pub(crate) fn cell_type(&mut self, ty: TypeId) -> R<String> {
        self.uses.insert("std::sync::RwLock");
        self.uses.insert("std::sync::Arc");
        Ok(format!("Arc<RwLock<{}>>", self.ty(ty)?))
    }

    /// A function literal as a value of its own: `{ let x = x.clone();
    /// Arc::new(move |a: A| …) }`.
    pub(crate) fn literal(
        &mut self,
        id: NodeId,
        decl: DeclId,
        params: Kids,
        body: NodeId,
    ) -> R<Expr> {
        let p = self.p;
        let mut clones = Vec::new();
        for &c in p.decls.captures(decl) {
            if self.group_member(c) {
                // A group's function, from the method it's in.
                let here = self.group.clone().unwrap();
                clones.push(Stmt::Let {
                    name: self.name(c),
                    mutable: false,
                    ty: None,
                    value: Some(self.member_closure(c, &here, true)?),
                });
            } else if self.is_cell(c) || !self.is_copy(p.decls.get(c).ty) {
                let name = self.name(c);
                clones.push(Stmt::Let {
                    name: name.clone(),
                    mutable: false,
                    ty: None,
                    value: Some(Expr::path(name).method("clone", Vec::new())),
                });
            }
        }
        let saved_this = self.this.clone();
        if self.uses_this(body) {
            match self.this {
                super::This::Class | super::This::Group => {
                    let value = self.this(Want::Owned)?;
                    clones.push(Stmt::Let {
                        name: "this".into(),
                        mutable: false,
                        ty: None,
                        value: Some(value),
                    });
                    self.this = super::This::Local("this".into());
                }
                super::This::Local(_) => {}
                _ => return not_yet("`this` in a function literal in an interface"),
            }
        }
        // Its body reaches a group's functions by its own closures.
        let group = self.group.take();
        let closure = self.closure(id, decl, params, body);
        self.group = group;
        self.this = saved_this;
        let closure = match called_alone(closure?) {
            Ok(f) => f,
            Err(closure) => Expr::Move(Box::new(closure)),
        };
        let closure = self.arc(closure);
        Ok(if clones.is_empty() {
            closure
        } else {
            Expr::Block(Block::new(clones, Some(closure)))
        })
    }

    /// Whether a literal's body uses `this`.
    pub(crate) fn uses_this(&self, body: NodeId) -> bool {
        let mut found = false;
        temper_tmpl::analysis::walk(self.p, body, &mut |id| {
            found |= matches!(self.p.nodes.get(id), Node::This {});
        });
        found
    }

    /// A function literal's closure, `|a: A| body`, its body translated
    /// as a function's of its own.
    pub(crate) fn closure(
        &mut self,
        id: NodeId,
        decl: DeclId,
        params: Kids,
        body: NodeId,
    ) -> R<Expr> {
        let (ps, _, body) = self.closure_parts(id, decl, params, body, false)?;
        Ok(Expr::Closure(ps, body))
    }

    /// A function literal's parameters, result type (only if `typed`, so
    /// a closure that doesn't write it `use`s nothing for it), and body,
    /// translated as a function's of its own.
    pub(crate) fn closure_parts(
        &mut self,
        id: NodeId,
        decl: DeclId,
        params: Kids,
        body: NodeId,
        typed: bool,
    ) -> R<(Vec<String>, Option<String>, Block)> {
        let p = self.p;
        let Some(sig) = p.signature(decl) else {
            return not_yet("a function literal without a signature");
        };
        // A literal that can't fail, where its type's error parameter
        // is given `Never<…>`, returns `Ok`s of `Infallible` (`fn_type`).
        // One written as core's member's callback in its plain form
        // doesn't (`declared_errors::plain_callbacks`).
        let plain = self.plain_callbacks.contains(&id);
        let fails = (sig.fail)
            .or_else(|| match plain {
                true => None,
                false => temper_tmpl::declared_errors::value_error(p, p.nodes.ty(id)),
            })
            .or_else(|| self.ok_results.get(&id).copied());
        let (void, result) = (sig.pass == TypeId::VOID, sig.pass);
        // The function around it, which its body's own state replaces.
        let saved = (
            self.scope,
            self.fails,
            std::mem::take(&mut self.loops),
            std::mem::take(&mut self.labels),
            std::mem::take(&mut self.body_labels),
            self.guard.take(),
            std::mem::take(&mut self.orelse),
        );
        let scope = id;
        self.begin(scope, fails);
        let result = (|| -> R<(Vec<String>, Option<String>, Block)> {
            let mut ps = Vec::new();
            let mut stmts = Vec::new();
            self.params_into(scope, params, super::Params::Trait, &mut ps, &mut stmts)?;
            self.block_into(body, &mut stmts)?;
            let ty = if void || !typed {
                None
            } else {
                Some(self.ty(result)?)
            };
            let (result, body) = self.finish_body(stmts, ty, void, typed)?;
            Ok((ps, result, body))
        })();
        let (scope, fails, loops, labels, body_labels, guard, orelse) = saved;
        self.orelse = orelse;
        self.scope = scope;
        self.fails = fails;
        self.loops = loops;
        self.labels = labels;
        self.body_labels = body_labels;
        self.guard = guard;
        result
    }

    /// A declared function or static method as a value of type `ty`:
    /// `Arc::new(f)`, or `Arc::new(|a: Arc<String>| f(a))` where it takes
    /// its parameters as Kotlin's do, `impl ToArcString` and the like,
    /// which a closure gives concrete types, or where it can't fail and
    /// `ty` returns a result that can't (`fn_type`): `Arc::new(|a0: i32|
    /// Ok(f(a0)))`.
    pub(crate) fn function_ref(&mut self, id: NodeId, target: DeclId, ty: TypeId) -> R<Expr> {
        let fails = self.ref_returns_result(id, ty);
        let f = self.function_value(target, fails)?;
        Ok(self.arc(f))
    }

    /// Whether a function by name, `id`, of type `ty`, is a value that
    /// returns a result ([`Self::fn_type`]): not where it's core's
    /// member's callback in its plain form
    /// (`declared_errors::plain_callbacks`).
    fn ref_returns_result(&self, id: NodeId, ty: TypeId) -> bool {
        !self.plain_callbacks.contains(&id)
            && (temper_tmpl::declared_errors::value_error(self.p, ty).is_some()
                || self.ok_results.contains_key(&id))
    }

    /// A conversion of a function value to another function value's type
    /// (`declared_errors::conversion`): the value as it is, where both
    /// return results or neither does; else a literal or a function by
    /// name as the conversion's type has it, and another value wrapped,
    /// `{ let f = f.clone(); Arc::new(move |a0: A| Ok(f(a0))) }`, or
    /// `temper_core::into_ok(f(a0))` the other way.
    pub(crate) fn conversion(&mut self, id: NodeId, want: Want) -> R<Expr> {
        let p = self.p;
        let Some((value, from, to)) = temper_tmpl::declared_errors::conversion(p, id) else {
            return not_yet("a conversion of another node");
        };
        if from == to {
            return self.expr(value, want);
        }
        if matches!(
            p.nodes.get(value),
            Node::FunctionLiteral { .. } | Node::FunctionRef { .. }
        ) {
            match temper_tmpl::declared_errors::value_error(p, p.nodes.ty(id)) {
                Some(fail) => self.ok_results.insert(value, fail),
                None => return self.plain_value(value),
            };
            return self.expr(value, Want::Owned);
        }
        let wrap = |call: Expr, void: bool| match to {
            true => ok_of(call, void),
            false => Expr::path("temper_core::into_ok").call(vec![call]),
        };
        self.wrapped(value, wrap)
    }

    /// A literal or a function by name as a plain function, though its
    /// type's error parameter makes its value return a result elsewhere.
    fn plain_value(&mut self, value: NodeId) -> R<Expr> {
        self.plain_callbacks.insert(value);
        self.expr(value, Want::Owned)
    }

    /// A function value `a` in a closure that calls it, its call given
    /// to `wrap`, with whether it returns nothing: `{ let f = a;
    /// Arc::new(move |a0: A| wrap(f(a0))) }`.
    fn wrapped(&mut self, a: NodeId, wrap: impl Fn(Expr, bool) -> Expr) -> R<Expr> {
        let f = self.expr(a, Want::Owned)?;
        self.wrapped_value(f, self.p.nodes.ty(a), wrap)
    }

    /// [`Self::wrapped`] for a value already written, of type `ty`; one
    /// named `f` already, as a parameter, is moved in as it is.
    fn wrapped_value(&mut self, f: Expr, ty: TypeId, wrap: impl Fn(Expr, bool) -> Expr) -> R<Expr> {
        let p = self.p;
        let Some(sig) = self.fun_sig(ty).and_then(|t| p.types.signature(t)) else {
            return not_yet("a function value without a signature");
        };
        let (params, void) = (sig.params.to_vec(), sig.pass == TypeId::VOID);
        let mut names = Vec::new();
        let mut args = Vec::new();
        for (i, &t) in params.iter().enumerate() {
            let name = format!("a{i}");
            names.push(format!("{name}: {}", self.ty(t)?));
            args.push(Expr::path(name));
        }
        let call = wrap(Expr::path("f").call(args), void);
        let closure = self.arc(Expr::Move(Box::new(Expr::Closure(names, Block::of(call)))));
        if matches!(&f, Expr::Path(name) if name == "f") {
            return Ok(closure);
        }
        let bind = Stmt::Let {
            name: "f".into(),
            mutable: false,
            ty: None,
            value: Some(f),
        };
        Ok(Expr::Block(Block::new(vec![bind], Some(closure))))
    }

    /// The arguments of an implementation of `slot` that calls `own`,
    /// each in `own`'s form where `slot` takes it in another
    /// (`temper_tmpl::plain_roles::bridged`): a plain function wrapped
    /// to return `Ok`s, or a role's value to return its results' values.
    pub(crate) fn bridged_args(
        &mut self,
        slot: DeclId,
        own: DeclId,
        mut args: Vec<Expr>,
    ) -> R<Vec<Expr>> {
        let p = self.p;
        for (i, plain) in temper_tmpl::plain_roles::bridged(p, slot, own) {
            let Some(ty) = p.signature(own).and_then(|s| s.params.get(i).copied()) else {
                continue;
            };
            let Some(arg) = args.get_mut(i) else {
                continue;
            };
            let f = std::mem::replace(arg, Expr::path("()"));
            *arg = match plain {
                true => self.wrapped_value(f, ty, ok_of)?,
                false => self.wrapped_value(f, ty, |call, _| {
                    Expr::path("temper_core::into_ok").call(vec![call])
                })?,
            };
        }
        Ok(args)
    }

    /// A function as what a value of its type calls: its path, or a
    /// closure calling it where its parameters aren't concrete, or where
    /// that value returns a result (`as_result`) and it doesn't.
    fn function_value(&mut self, target: DeclId, as_result: bool) -> R<Expr> {
        let p = self.p;
        if is_core(p, target) {
            return not_yet("core's function as a value");
        }
        let path = match self.static_fn_path(target)? {
            Some(path) => path,
            None => self.top_path(target)?,
        };
        let Some(sig) = p.signature(target) else {
            return not_yet("a function without a signature");
        };
        let params = sig.params.to_vec();
        let concrete = params.iter().all(|&t| {
            t != TypeId::STRING && !self.is_nullable_string(t) && self.list_param(t).is_none()
        });
        let ok = as_result && sig.fail.is_none();
        if concrete && !ok {
            return Ok(Expr::path(path));
        }
        let mut names = Vec::new();
        let mut args = Vec::new();
        for (i, &t) in params.iter().enumerate() {
            let name = format!("a{i}");
            names.push(format!("{name}: {}", self.ty(t)?));
            args.push(Expr::path(name));
        }
        let call = Expr::path(path).call(args);
        let call = if ok {
            ok_of(call, sig.pass == TypeId::VOID)
        } else {
            call
        };
        Ok(Expr::Closure(names, Block::of(call)))
    }

    /// The error, `Never<…>`, that makes a parameter of type `param`
    /// of a call of `callee` given `type_args` return a result, where
    /// argument `a` can't fail: the parameter's function type fails with
    /// an error parameter (RFC 164), given `Never<…>`, as only an
    /// argument that can't fail gives it. A `@fun` value given `Never`
    /// returns a result already (`declared_errors::value_error`).
    pub(crate) fn result_wanted(
        &self,
        callee: DeclId,
        type_args: temper_tmpl::TypeArgs,
        param: TypeId,
        a: NodeId,
    ) -> Option<TypeId> {
        let p = self.p;
        if temper_tmpl::declared_errors::value_error(p, p.nodes.ty(a)).is_some() {
            return None;
        }
        let fail = temper_tmpl::declared_errors::value_error(p, param)?;
        let from = temper_tmpl::analysis::type_param_types(p, callee);
        let fail = p
            .types
            .substituted(fail, &from, p.types.args_of(type_args))?;
        p.types.is_never(fail).then_some(fail)
    }

    /// A function value that can't fail where one returning a result of
    /// `fail` is wanted ([`Self::result_wanted`]): a literal or a
    /// function by name returning `Ok`s, another value called by a
    /// closure that does, `{ let f = f.clone(); Arc::new(move |a0: A|
    /// Ok(f(a0))) }`.
    pub(crate) fn ok_fn_arg(&mut self, a: NodeId, fail: TypeId) -> R<Expr> {
        let p = self.p;
        if matches!(
            p.nodes.get(a),
            Node::FunctionLiteral { .. } | Node::FunctionRef { .. }
        ) {
            self.ok_results.insert(a, fail);
            return self.expr(a, Want::Owned);
        }
        self.wrapped(a, ok_of)
    }

    /// A function value where core's member takes a `&dyn Fn`: a literal
    /// as a closure that borrows what it uses, a function by name as
    /// itself, and another value as `&*f`.
    pub(crate) fn fn_arg(&mut self, a: NodeId) -> R<Expr> {
        let p = self.p;
        match p.nodes.get(a) {
            Node::FunctionLiteral { decl, params, body } => {
                if self.uses_this(body) {
                    let closure = self.literal(a, decl, params, body)?;
                    return Ok(Expr::unary(Unary::Ref, Expr::unary(Unary::Deref, closure)));
                }
                let closure = self.closure(a, decl, params, body)?;
                let f = called_alone(closure).unwrap_or_else(|closure| closure);
                Ok(Expr::unary(Unary::Ref, f))
            }
            Node::FunctionRef { target } => {
                let result = self.ref_returns_result(a, p.nodes.ty(a));
                let f = self.function_value(target, result)?;
                Ok(Expr::unary(Unary::Ref, f))
            }
            // One in core's member's plain form is the value it converts
            // (`declared_errors::plain_callbacks`).
            Node::ToFun { .. } | Node::FromFun { .. } if self.plain_callbacks.contains(&a) => {
                self.fn_arg(temper_tmpl::declared_errors::converted(p, a))
            }
            _ => {
                // `if let Some(f) = &f`'s `f` is a reference already: `&**f`.
                let bound_ref = self.bound_ref(a);
                let f = self.expr(a, Want::Borrowed)?;
                let f = match bound_ref {
                    true => Expr::unary(Unary::Deref, f),
                    false => f,
                };
                Ok(Expr::unary(Unary::Ref, Expr::unary(Unary::Deref, f)))
            }
        }
    }

    /// Whether core's `decl` takes a function, as `&dyn Fn`, for its
    /// parameter `i` (after its receiver): a function type, or a `@fun`
    /// interface, as `Mapper`, which stands for one.
    pub(crate) fn takes_fn(&self, decl: DeclId, i: usize) -> bool {
        let p = self.p;
        (p.signature(decl).and_then(|s| s.params.get(i).copied()))
            .is_some_and(|t| temper_tmpl::analysis::fun_signature(p, t).is_some())
    }

    /// A call of a function value: `f(a)`, or `(self.0.f)(a)` for a
    /// field's.
    pub(crate) fn call_value(&mut self, callee: NodeId, args: Kids) -> R<Expr> {
        let p = self.p;
        if let Node::Local { local } = p.nodes.get(callee) {
            if self.group_member(local) {
                // A group's function, called as a method.
                let mut out = Vec::new();
                for &a in p.nodes.list(args) {
                    out.push(self.expr(a, Want::Owned)?);
                }
                let here = self.group.clone().unwrap();
                return Ok(self.member_call(&here, &here.access, local, out));
            }
        }
        let f = self.expr(callee, Want::Borrowed)?;
        let f = match f {
            e @ (Expr::Path(_) | Expr::Field(..)) => e,
            Expr::Method(r, name, a) if name == "clone" && a.is_empty() => *r,
            e => e,
        };
        let mut out = Vec::new();
        for &a in p.nodes.list(args) {
            out.push(self.expr(a, Want::Owned)?);
        }
        Ok(f.call(out))
    }
}

/// Whether a declaration is core's.
fn is_core(p: &temper_tmpl::Program, decl: DeclId) -> bool {
    temper_tmpl::qname::is_external(p, decl) && temper_tmpl::qname::library_of(p, decl) == "core"
        || p.decls.get(decl).kind == DeclKind::Removed
}

/// The function a closure of no parameters only calls, with nothing, as
/// `nothing::<T>` for `|| nothing::<T>()`, which tmpl's adapter for a
/// generic function's reference makes, and which clippy's
/// `redundant_closure` wants as the function itself; else the closure.
fn called_alone(closure: Expr) -> Result<Expr, Expr> {
    match &closure {
        Expr::Closure(params, body) if params.is_empty() && body.stmts.is_empty() => {
            match body.tail.as_deref() {
                Some(Expr::Call(f, args)) if args.is_empty() && matches!(**f, Expr::Path(_)) => {
                    Ok((**f).clone())
                }
                _ => Err(closure),
            }
        }
        _ => Err(closure),
    }
}

/// `Ok(call)`, or `{ call; Ok(()) }` where the call returns nothing, as
/// clippy's `unit_arg` wants.
fn ok_of(call: Expr, void: bool) -> Expr {
    let unit = || Expr::path("Ok").call(vec![Expr::path("()")]);
    match void {
        true => Expr::Block(Block::new(vec![Stmt::Expr(call)], Some(unit()))),
        false => Expr::path("Ok").call(vec![call]),
    }
}
