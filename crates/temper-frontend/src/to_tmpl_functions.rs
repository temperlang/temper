//! Function values in [`to_tmpl`](super): function literals with their
//! captures, references to declared functions and static methods, calls
//! of function values, and core's `forEach`, which Kotlin Temper inlines
//! (its parameter is `@inlineUnrealizedGoal`), as `for … of` loops are
//! (notes/tmpl/nodes.md, "Function values").

use super::{Translator, Tx};

/// What an adapter ([`Translator::adapter`]) calls: a declared function,
/// with its type arguments if it's generic; a method, with its own, on a
/// receiver; or a function value.
pub(super) enum Callee {
    Function(DeclId, Vec<TypeId>),
    Method(DeclId, Vec<TypeId>, NodeId),
    Value(NodeId),
}
use crate::core::{self, LET_VAR};
use crate::typing::Resolved;
use temper_syntax::tree::{NodeId as FNode, NodeKind};
use temper_tmpl::{DeclId, DeclKind, Facts, NodeId, Span, TypeData, TypeId};

impl Translator<'_> {
    /// A function literal, `fn (x) { … }` or a trailing block, typed as
    /// typing gives it, a `@fun` interface or a function type, with the
    /// locals around it that it uses as its captures.
    pub(super) fn literal(&mut self, f: FNode) -> Tx<NodeId> {
        if !core::fn_supers(&self.s.library.tree, f).is_empty() {
            return self.generator_literal(f);
        }
        let ty = self.expr_ty(f)?;
        let Some(sig) = self.b.fun_signature(ty) else {
            return self.not_yet(f, "a function literal of another type");
        };
        let decl = self
            .b
            .declare_made(DeclKind::Lambda, &["fn"], self.owner, sig);
        let span = self.span(f);
        self.b.set_decl_spans(decl, span, span);
        let (params, body) = self.function_parts(f, decl)?;
        let made = self.b.function_literal(ty, decl, &params, body);
        let captures = temper_tmpl::analysis::captures(self.b.program(), made);
        self.b.set_captures(decl, &captures);
        Ok(self.own(made, f))
    }

    /// A generator's literal, `{ (x: T): GeneratorResult<Y> extends
    /// GeneratorFn => … }`: a factory, typed `fn (T): SafeGenerator<Y>`
    /// as typing gives it (`fn (T): Generator<Y>` where the body may
    /// throw), or the `@fun` interface its place wants, as
    /// `Supplier<SafeGenerator<Y>>`, marked [`Facts::GENERATOR`], whose
    /// body may `await` and `yield`. A body that may fail is in a `catch`
    /// that throws core's `BrokenGenerator` with what it caught as its
    /// cause (RFC 164's `boundary-wrapping`), so `next()` wraps only what
    /// the body declares, on every target, and a panic or a host's
    /// exception passes.
    pub(super) fn generator_literal(&mut self, f: FNode) -> Tx<NodeId> {
        let ty = self.expr_ty(f)?;
        let Some(sig) = self.b.fun_signature(ty) else {
            return self.not_yet(f, "a generator of unknown type");
        };
        let made = self.b.program().types.signature(sig).map(|s| s.pass);
        let yields = made.and_then(|m| self.b.program().types.args(m).first().copied());
        if yields.is_none() {
            return self.not_yet(f, "a generator of unknown type");
        }
        let generator = self.core_decl("Generator");
        let fails = made.and_then(|m| temper_tmpl::analysis::nominal_decl(self.b.program(), m))
            == generator;
        if let Some(missing) = self.generator_helpers(fails) {
            return self.not_yet(f, format!("core's {missing}"));
        }
        let decl = self
            .b
            .declare_made(DeclKind::Lambda, &["fn"], self.owner, sig);
        self.b.add_facts(decl, Facts::GENERATOR);
        let span = self.span(f);
        self.b.set_decl_spans(decl, span, span);
        let (params, body) = self.function_parts_with(f, decl, TypeId::VOID)?;
        let body = self.broken_generator(decl, body);
        // A step reads its parameters as captures, which can't change.
        let p = self.b.program();
        if (params.iter()).any(|&q| match p.nodes.get(q) {
            temper_tmpl::Node::Param { decl: d } => p.decls.get(d).facts.contains(Facts::VAR),
            _ => false,
        }) {
            return self.not_yet(f, "a generator's var parameter");
        }
        let made = self.b.function_literal(ty, decl, &params, body);
        let captures = temper_tmpl::analysis::captures(self.b.program(), made);
        self.b.set_captures(decl, &captures);
        Ok(self.own(made, f))
    }

    /// A generator's body, in a `catch` that throws a `BrokenGenerator`
    /// caused by what it caught where it may fail
    /// ([`Self::generator_literal`]).
    fn broken_generator(&mut self, literal: DeclId, body: NodeId) -> NodeId {
        let p = self.b.program();
        let fails: Vec<TypeId> = (temper_tmpl::declared_errors::errors_under(p, body).iter())
            .map(|&(_, f)| f)
            .collect();
        let root = temper_tmpl::declared_errors::root(p);
        let Some(caught_ty) = temper_tmpl::declared_errors::join(p, root, &fails) else {
            return body;
        };
        let span = p.nodes.span(body);
        let ctor = self.core_decl("BrokenGenerator.constructor");
        let ctor = ctor.expect("BrokenGenerator, which generator_helpers checks");
        let b = &mut self.b;
        let caught = b.declare_made(DeclKind::Local, &["caught"], literal, caught_ty);
        let void = b.void();
        let tried = b.block_value(TypeId::VOID, &[body], void);
        let made = b.new_object(ctor, &[]);
        let cause = b.local(caught);
        let thrown = b.throw(TypeId::VOID, made, Some(cause));
        let handler = b.catch(TypeId::VOID, caught, tried, thrown);
        let stmt = b.expr_statement(handler);
        let wrapped = b.block(&[stmt]);
        for made in [void, tried, made, cause, thrown, handler, stmt, wrapped] {
            b.set_span(made, span, true);
        }
        b.set_decl_spans(caught, span, span);
        wrapped
    }

    /// Declares what backends that write generators as state machines
    /// call (`temper_tmpl::coroutines`): for a `Generator<Y>`, whose body
    /// may fail, `adaptGeneratorFn`, and what wraps the body's errors
    /// ([`Self::broken_generator`]), `BrokenGenerator`'s constructor and
    /// `Error`, a join's root. The first core lacks, if any.
    pub(super) fn generator_helpers(&mut self, fails: bool) -> Option<&'static str> {
        let failing: &[&'static str] = if fails {
            &["adaptGeneratorFn", "Error", "BrokenGenerator.constructor"]
        } else {
            &[]
        };
        [
            "ValueResult.constructor",
            "doneResult",
            "empty",
            "safeAdaptGeneratorFn",
            "awakeUpon",
            "getPromiseResultSync",
        ]
        .iter()
        .chain(failing)
        .find(|&&helper| self.core_decl(helper).is_none())
        .copied()
    }

    /// What the generator literal being translated yields, `Y`, if its
    /// factory makes a `SafeGenerator<Y>` whose `Y` isn't `Empty`.
    pub(super) fn yielded_type(&mut self) -> Option<TypeId> {
        let empty = self.core_decl("Empty");
        let p = self.b.program();
        let made = p.signature(self.owner)?.pass;
        let &y = p.types.args(made).first()?;
        match p.types.get(y) {
            TypeData::Nominal { decl, .. } if Some(decl) == empty => None,
            _ => Some(y),
        }
    }

    /// `async { … }`: core's `async`, called with the generator's factory.
    pub(super) fn async_call(&mut self, node: FNode, args: &[FNode]) -> Tx<NodeId> {
        let [f] = args[..] else {
            return self.not_yet(node, "async's arguments");
        };
        let Some(launch) = self.core_decl("async") else {
            return self.not_yet(node, "builtin async");
        };
        let factory = self.expr(f)?;
        let made = self.b.call(launch, &[factory]);
        Ok(self.own(made, node))
    }

    /// `await promise`, which throws core's `BrokenPromise`, declared with
    /// it, if the promise is broken.
    pub(super) fn await_expr(&mut self, node: FNode) -> Tx<NodeId> {
        let Some(&promise) = self.children(node).first() else {
            return self.not_yet(node, "an await's form");
        };
        if self.core_decl("BrokenPromise").is_none() {
            return self.not_yet(node, "core's BrokenPromise");
        }
        let promise = self.expr(promise)?;
        // The promise's `T`, which typing leaves to it.
        let p = self.b.program();
        let ty = p.types.args(p.nodes.ty(promise)).first().copied();
        let Some(ty) = ty else {
            return self.not_yet(node, "an await of other than a promise");
        };
        let made = self.b.await_promise(ty, promise);
        Ok(self.own(made, node))
    }

    /// A declared function or static method as a value, typed as its place
    /// wants, as typing gives it; one whose signature only fits that type,
    /// as `fn (Int?): Int` for an `IntOp(x: Int): Int`, through an adapter
    /// that calls it ([`Self::adapter`]), as hosts without variance need.
    /// So is a generic one, with the type arguments typing solved for it
    /// from that type (F5 `target-typed-values`), as `id<String>` for a
    /// `Mapper<String, String>`, so no function value is itself generic,
    /// as hosts' can't be (Java's and C#'s lambdas, C++'s
    /// `std::function`).
    pub(super) fn function_ref(&mut self, decl: DeclId, node: FNode) -> Tx<NodeId> {
        let ty = self.expr_ty(node)?;
        let type_args = self.call_type_args(node, decl)?;
        let sig = self.b.program().decls.get(decl).ty;
        if !type_args.is_empty() || self.b.fun_signature(ty) != Some(sig) {
            let span = self.span(node);
            let made = self.adapter(Callee::Function(decl, type_args), ty, span);
            return Ok(self.made(made, node));
        }
        let made = self.b.function_ref(ty, decl);
        Ok(self.own(made, node))
    }

    /// A method of `receiver` as a value, as `box.pairWith`, or a bare
    /// `pairWith` in its class: an adapter that calls it on the receiver,
    /// computed once, where the reference is, with the type arguments
    /// typing solved for it, if it's generic, as [`Self::function_ref`]
    /// says.
    pub(super) fn method_ref(
        &mut self,
        method: DeclId,
        receiver: NodeId,
        node: FNode,
    ) -> Tx<NodeId> {
        let ty = self.expr_ty(node)?;
        if self.b.fun_signature(ty).is_none() {
            return self.not_yet(node, "a method as a value of another type");
        }
        let type_args = self.call_type_args(node, method)?;
        let span = self.span(node);
        let made = self.adapter(Callee::Method(method, type_args, receiver), ty, span);
        Ok(self.made(made, node))
    }

    /// `id<Int>`, a generic function or method given its type arguments,
    /// as a value: as [`Self::function_ref`] or [`Self::method_ref`]
    /// makes it, typed and with type arguments as typing gives them at
    /// `node`.
    pub(super) fn given_type_args(&mut self, node: FNode, base: FNode) -> Tx<NodeId> {
        if self.kind(base) == NodeKind::RightName {
            let decl = match self.declaration(base) {
                Some(d) if self.decls.contains_key(&d) => Some(self.decls[&d]),
                Some(d) => self.top_decl(d, base)?,
                None => None,
            };
            if let Some(decl) = decl {
                if self.b.program().decls.get(decl).kind == DeclKind::Function {
                    return self.function_ref(decl, node);
                }
            }
        }
        if let Some(&Resolved::Decl(m)) = self.s.typing.resolved(base) {
            if let Some(object) = self.dot_object(base) {
                let (m, object) = (self.chase(m), self.static_object(object));
                return self.read_member(m, object, node);
            }
        }
        self.not_yet(node, "type arguments of another value")
    }

    /// An adapter: a function literal of `want`'s signature that calls
    /// `callee` with its parameters and gives back what it does, each
    /// widened as the callee's signature wants (an `Int32` as an
    /// `Int32?`, a class as an interface it implements), for a function
    /// whose signature only fits `want`'s, a generic function specialized,
    /// or a method bound to its receiver. A value other than a reference,
    /// or a receiver other than `this`, is kept in a local first, so it's
    /// computed once, where the conversion or reference is: `do { let f =
    /// g; fn (x) { f(x) } }`.
    pub(super) fn adapter(&mut self, callee: Callee, want: TypeId, span: Span) -> NodeId {
        let Some(sig) = self.b.fun_signature(want) else {
            return match callee {
                Callee::Value(value) => value,
                Callee::Function(decl, _) => self.b.function_ref(want, decl),
                // Never: [`Self::method_ref`] checks first.
                Callee::Method(_, _, receiver) => receiver,
            };
        };
        let p = self.b.program();
        let (params, result) = (p.types.signature(sig)).map_or_else(
            || (Vec::new(), TypeId::VOID),
            |s| (s.params.to_vec(), s.returns),
        );
        // Its parameters' names, as the interface's `apply` has them.
        let names = (temper_tmpl::analysis::nominal_decl(p, want))
            .and_then(|d| temper_tmpl::analysis::fun_apply(p, d))
            .map(|apply| temper_tmpl::analysis::param_names(p, apply))
            .unwrap_or_default();
        let mut stmts = Vec::new();
        let kept = match callee {
            // `this`, which the literal captures as it is.
            Callee::Method(_, _, receiver)
                if self.b.program().nodes.kind(receiver) == temper_tmpl::Kind::This =>
            {
                None
            }
            Callee::Value(value) | Callee::Method(_, _, value) => {
                let name = match callee {
                    Callee::Value(_) => "f",
                    _ => "receiver",
                };
                let ty = self.b.program().nodes.ty(value);
                let local = self
                    .b
                    .declare_made(DeclKind::Local, &[name], self.owner, ty);
                self.b.set_decl_spans(local, span, span);
                stmts.push(self.b.let_stmt(local, Some(value)));
                Some(local)
            }
            Callee::Function(..) => None,
        };
        let decl = self
            .b
            .declare_made(DeclKind::Lambda, &["fn"], self.owner, sig);
        self.b.set_decl_spans(decl, span, span);
        let mut param_nodes = Vec::new();
        let mut args = Vec::new();
        for (i, &t) in params.iter().enumerate() {
            let name = names.get(i).cloned().unwrap_or_else(|| format!("arg{i}"));
            let d = self.b.declare_made(DeclKind::Param, &[&name], decl, t);
            self.b.set_decl_spans(d, span, span);
            param_nodes.push(self.b.param(d));
            args.push(self.b.local(d));
        }
        let call = match (callee, kept) {
            (Callee::Function(target, type_args), _) => {
                let args = self.fit_args_with(target, None, &type_args, args);
                self.b.call_generic(target, &type_args, &args)
            }
            (Callee::Method(method, type_args, receiver), kept) => {
                let receiver = match kept {
                    Some(local) => self.b.local(local),
                    None => receiver,
                };
                let args = self.fit_args_with(method, Some(receiver), &type_args, args);
                self.b
                    .call_method_generic(method, &type_args, receiver, &args)
            }
            (Callee::Value(_), Some(local)) => {
                let f = self.b.local(local);
                let fty = self.b.program().nodes.ty(f);
                let wants = (self.b.fun_signature(fty))
                    .and_then(|s| {
                        self.b
                            .program()
                            .types
                            .signature(s)
                            .map(|s| s.params.to_vec())
                    })
                    .unwrap_or_default();
                let args: Vec<NodeId> = (args.into_iter().enumerate())
                    .map(|(i, a)| match wants.get(i) {
                        Some(&t) => self.fit(a, t),
                        None => a,
                    })
                    .collect();
                self.b.call_value(f, &args)
            }
            (Callee::Value(value), None) => value,
        };
        let body = match result == TypeId::VOID {
            true => self.b.expr_statement(call),
            false => {
                let value = self.fit(call, result);
                self.b.return_stmt(Some(value))
            }
        };
        let body = self.b.block(&[body]);
        let made = self.b.function_literal(want, decl, &param_nodes, body);
        let captures = temper_tmpl::analysis::captures(self.b.program(), made);
        self.b.set_captures(decl, &captures);
        let made = match stmts.is_empty() {
            true => made,
            false => self.b.block_value(want, &stmts, made),
        };
        // Its nodes point at the reference or conversion they stand for.
        let mut unspanned = Vec::new();
        temper_tmpl::analysis::walk(self.b.program(), made, &mut |id| {
            unspanned.push(id);
        });
        for id in unspanned {
            if !self.b.program().nodes.span(id).is_known() {
                self.b.set_span(id, span, true);
            }
        }
        made
    }

    /// A call of a function value: a local, parameter, field, or call
    /// result whose type is a `@fun` interface or a function type.
    pub(super) fn call_value(&mut self, node: FNode, callee: FNode, args: &[FNode]) -> Tx<NodeId> {
        let args = self.plain_args(node, args)?;
        let f = self.expr(callee)?;
        self.call_value_of(node, f, &args)
    }

    /// A call of `f`, a function value already translated, with `args`.
    pub(super) fn call_value_of(&mut self, node: FNode, f: NodeId, args: &[FNode]) -> Tx<NodeId> {
        let fty = self.b.program().nodes.ty(f);
        let Some(sig) = self.b.fun_signature(fty) else {
            return self.not_yet(node, "a call of a value of another type");
        };
        let (params, optional) = (self.b.program().types.signature(sig))
            .map_or_else(Default::default, |s| {
                (s.params.to_vec(), s.optional.to_vec())
            });
        let rest = self.omit_rest(&params, &optional, args.len(), node)?;
        let mut values = Vec::new();
        for (&arg, &ty) in args.iter().zip(&params) {
            let value = self.expr(arg)?;
            values.push(self.fit(value, ty));
        }
        values.extend(rest);
        let made = self.b.call_value(f, &values);
        Ok(self.own(made, node))
    }

    /// `xs.forEach(f)`'s list (or string) and function, if `call` is a
    /// call of core's `List.forEach` or `String.forEach`.
    pub(super) fn for_each_parts(&self, call: FNode) -> Option<(FNode, FNode)> {
        if self.kind(call) != NodeKind::Call {
            return None;
        }
        let Some(Resolved::Builtin(key)) = self.s.typing.resolved(call) else {
            return None;
        };
        if key != "List.forEach" && key != "String.forEach" {
            return None;
        }
        let children = self.children(call);
        let object = self.dot_object(children[0])?;
        match children[1..] {
            [f] if self.s.library.symbol(f).is_none() => Some((object, f)),
            _ => None,
        }
    }

    /// `xs.forEach(f)`, inlined as core's own body, as Kotlin Temper does:
    /// `let n = xs.length; var i = 0; while (i < n) { let x = xs[i]; i +=
    /// 1; … }`, where a literal's parameter is `x` and its body follows,
    /// in the function around it (so `return` returns from that, as
    /// Kotlin's does), and another value is called with `x`. `xs` is
    /// held in a local first unless it's a `let`'s read. A `for … of`
    /// loop (`each`) gives its label, which its `break` and `continue`
    /// name.
    ///
    /// A string's, `s.forEach(f)`, is as its core body too, with its
    /// step before the body, as a list's is: `var i = String.begin; while
    /// (s.hasIndex(i)) { let c = s[i]; i = s.next(i); … }`.
    pub(super) fn for_each(
        &mut self,
        call: FNode,
        object: FNode,
        f: FNode,
        each: Option<FNode>,
    ) -> Tx<NodeId> {
        let at = each.unwrap_or(call);
        let list = self.expr(object)?;
        let list_ty = self.b.program().nodes.ty(list);
        let is_string = list_ty == TypeId::STRING;
        let core = |t: &mut Self, key: &str| t.core_decl(key);
        // `length` is `hasIndex` for a string. Looked up in this order,
        // which numbers them in the output.
        let (length, get) = if is_string {
            (core(self, "String.hasIndex"), core(self, "String.get"))
        } else {
            (core(self, "List.length"), core(self, "List.get"))
        };
        let (Some(length), Some(get)) = (length, get) else {
            return self.not_yet(call, "core's List.forEach");
        };
        let (begin, next) = if is_string {
            let (Some(begin), Some(next)) = (core(self, "String.begin"), core(self, "String.next"))
            else {
                return self.not_yet(call, "core's String.forEach");
            };
            (Some(begin), Some(next))
        } else {
            (None, None)
        };
        let element = match is_string {
            true => Some(TypeId::INT32),
            false => self.b.program().types.args(list_ty).first().copied(),
        };
        let Some(element) = element else {
            return self.not_yet(call, "core's List.forEach on another type");
        };
        let mut stmts = Vec::new();
        let plain_read = match self.b.program().nodes.get(list) {
            temper_tmpl::Node::Local { local } => {
                !self.b.program().decls.get(local).facts.contains(Facts::VAR)
            }
            temper_tmpl::Node::GetModuleLet { target } => !self
                .b
                .program()
                .decls
                .get(target)
                .facts
                .contains(Facts::VAR),
            _ => false,
        };
        let list_read = |t: &mut Self, held: Option<DeclId>| -> NodeId {
            match held {
                Some(d) => {
                    let read = t.b.local(d);
                    t.made(read, object)
                }
                None => t.expr(object).expect("translated once"),
            }
        };
        let held = if plain_read {
            None
        } else {
            let names: &[&str] = if is_string { &["string"] } else { &["list"] };
            let d = self
                .b
                .declare_made(DeclKind::Local, names, self.owner, list_ty);
            let span = self.span(object);
            self.b.set_decl_spans(d, span, span);
            let init = self.b.let_stmt(d, Some(list));
            stmts.push(self.made(init, object));
            Some(d)
        };
        let index_ty = match begin {
            Some(begin) => self.b.program().decls.get(begin).ty,
            None => TypeId::INT32,
        };
        let span = self.span(at);
        let n = (!is_string).then(|| {
            let n = self
                .b
                .declare_made(DeclKind::Local, &["length"], self.owner, TypeId::INT32);
            self.b.set_decl_spans(n, span, span);
            n
        });
        let i = self
            .b
            .declare_made(DeclKind::Local, &["i"], self.owner, index_ty);
        self.b.add_facts(i, Facts::VAR);
        self.b.set_decl_spans(i, span, span);
        let receiver = if held.is_some() {
            list_read(self, held)
        } else {
            list
        };
        if let Some(begin) = begin {
            // `var i = String.begin`; the string's first read is
            // `hasIndex`'s, below.
            let start = self.b.get_static(begin);
            let start = self.made(start, at);
            let init = self.b.let_stmt(i, Some(start));
            stmts.push(self.made(init, at));
        } else if let Some(n) = n {
            let len = self.b.call_method(length, receiver, &[]);
            let len = self.made(len, at);
            let init = self.b.let_stmt(n, Some(len));
            stmts.push(self.made(init, at));
            let zero = self.b.int32(0);
            let zero = self.made(zero, at);
            let init = self.b.let_stmt(i, Some(zero));
            stmts.push(self.made(init, at));
        }
        let label = self
            .b
            .declare_made(DeclKind::Label, &["loop"], self.owner, TypeId::NONE);
        self.b.set_decl_spans(label, span, span);
        if let Some(each) = each {
            self.loops.insert(each, label);
            // A `continue` in the body leaves the body's function
            // ([`FN_LOOP_BODY`](crate::core::FN_LOOP_BODY)), so it targets
            // that, and continues the loop, its step being done already.
            if self.kind(f) == NodeKind::Fn {
                self.loops.insert(f, label);
            }
        }
        let cond = if let (true, None) = (is_string, n) {
            // `s.hasIndex(i)`.
            let ri = self.b.local(i);
            let ri = self.made(ri, at);
            self.b.call_method(length, receiver, &[ri])
        } else {
            let n = n.expect("a list's length");
            let (ri, rn) = (self.b.local(i), self.b.local(n));
            let (ri, rn) = (self.made(ri, at), self.made(rn, at));
            let lt = temper_tmpl::ops::Op::named("Int32.lt").expect("an operator");
            self.b.op(lt, &[ri, rn])
        };
        let cond = self.made(cond, at);
        let mut body = Vec::new();
        // `let x = xs[i];`, `x` being the literal's parameter if it is one.
        let literal = (self.kind(f) == NodeKind::Fn).then_some(f);
        let params = literal.map(|f| core::fn_parts(&self.s.library.tree, f).0);
        let param = match params.as_deref() {
            Some(&[p]) if self.kind(p) == NodeKind::Let => Some(p),
            Some(&[]) | None => None,
            Some(_) => return self.not_yet(f, "a forEach block's parameters"),
        };
        let x = match param {
            Some(p) => {
                let name = self
                    .name_of(core::let_parts(&self.s.library.tree, p).0)
                    .to_string();
                let d = self.b.declare(DeclKind::Local, &name, self.owner, element);
                if self.data(p) & LET_VAR != 0 {
                    self.b.add_facts(d, Facts::VAR);
                }
                self.decl_spans(d, p);
                self.decls.insert(p, d);
                d
            }
            None => {
                let d = self
                    .b
                    .declare_made(DeclKind::Local, &["item"], self.owner, element);
                self.b.set_decl_spans(d, span, span);
                d
            }
        };
        let receiver = list_read(self, held);
        let ri = self.b.local(i);
        let ri = self.made(ri, at);
        let item = self.b.call_method(get, receiver, &[ri]);
        let item = self.made(item, at);
        let init = self.b.let_stmt(x, Some(item));
        body.push(self.made(init, at));
        let next = match next {
            // `i = s.next(i)`.
            Some(next) => {
                let receiver = list_read(self, held);
                let ri = self.b.local(i);
                let ri = self.made(ri, at);
                self.b.call_method(next, receiver, &[ri])
            }
            None => {
                let (ri, one) = (self.b.local(i), self.b.int32(1));
                let (ri, one) = (self.made(ri, at), self.made(one, at));
                let add = temper_tmpl::ops::Op::named("Int32.add").expect("an operator");
                self.b.op(add, &[ri, one])
            }
        };
        let next = self.made(next, at);
        let step = self.b.assign(i, next);
        body.push(self.made(step, at));
        match literal {
            Some(f) => {
                let block = core::fn_parts(&self.s.library.tree, f).2;
                let Some(block) = block else {
                    return self.not_yet(f, "a forEach block without a body");
                };
                self.stmts(block, &mut body)?;
            }
            None => {
                let value = self.expr(f)?;
                let read = self.b.local(x);
                let read = self.made(read, f);
                let fty = self.b.program().nodes.ty(value);
                let param_ty = self
                    .b
                    .fun_signature(fty)
                    .and_then(|s| {
                        self.b
                            .program()
                            .types
                            .signature(s)
                            .map(|s| s.params.to_vec())
                    })
                    .and_then(|p| p.first().copied())
                    .unwrap_or(element);
                let read = self.fit(read, param_ty);
                let called = self.b.call_value(value, &[read]);
                let called = self.made(called, f);
                let stmt = self.b.expr_statement(called);
                body.push(self.made(stmt, f));
            }
        }
        let body = self.b.block(&body);
        let body = self.made(body, at);
        let looped = self.b.while_loop(label, cond, body);
        stmts.push(self.own(looped, at));
        let block = self.b.block(&stmts);
        Ok(self.made(block, at))
    }
}
