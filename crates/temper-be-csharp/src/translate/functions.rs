//! Function values in C#, as .NET's design guidelines have them: a
//! `@fun` interface, a library's or core's, is the `Func` or `Action`
//! delegate of its signature, `Func<int, int>`, or `Action<string>` for
//! one that returns `Void`, so two interfaces of one shape are one C#
//! type; but core's `Comparator` is `Comparison<T>`, which .NET's sorts
//! take ([`ROLES`]). Their names live on in the parameters that take
//! them, and in the code: each file names a non-generic one, its
//! library's or another's, by a `using` alias of its delegate after its
//! namespace, `using IntOp = Func<int, int>;`, where nothing else of that
//! name would clash ([`fun_aliases`]). An alias is only a file's, so
//! callers still see `Func<int, int>`; a generic one is its delegate, as
//! C#'s aliases take no type parameters.
//!
//! A function type's own parameters and result are where it is
//! ([`Translator::ty_at`]): at the top level (a parameter's, a result's,
//! a field's, a local's, or another function type's there), an `X?` of
//! theirs is C#'s own, `Func<string, IReadOnlyList<int>?>`, as any
//! top-level `X?` is. In a type argument, a slot its interface writes
//! whole is so too, as generic code sees the interface only whole
//! ([`Translator::own_slots`]), so a `List<IntMaybe>` is an
//! `IReadOnlyList<Func<int, int?>>`; but an `X?` from its type
//! parameters is `Optional<X>`, as generic code's `Mapper<T, T?>` has
//! it, so a `List<Mapper<Int, Int?>>` is an `IReadOnlyList<Func<int,
//! Optional<int>>>`, as a list can't convert. Where generic code's
//! `Func<T, Optional<T>>` meets a caller's `Func<int, int?>`, the value
//! is wrapped ([`Translator::convert`]). `Func` and `Action` take at most 16
//! parameters, so an interface with more is a `delegate` of its own,
//! `public delegate int Wide(int a1, …, int a17);`, in a file of its own
//! as a class is ([`Translator::delegate_decl`]). A literal is a lambda,
//! `(int x) => f(f(x))`, or with statements, a local function declared
//! before the statement it's in; a reference to a function is its method
//! group; a call of a value invokes it; and a value of one delegate where
//! another is wanted is wrapped, `new Comparison<T>(f)`. C#'s lambdas
//! capture locals themselves, so an assigned capture needs nothing more.
//!
//! Prettier and safer than Kotlin's: a lambda's parameters are typed,
//! so C# infers a generic callee's type arguments from it (Kotlin's
//! `makeHi { (i: Int): Int => i + j }` didn't compile), and a method
//! group goes as it is, but cast to its delegate where it's an argument of
//! a generic method, which can't infer from it, as Kotlin casts every one.

use super::{Added, NAMESPACES, R, Translator, not_yet, yield_breaks, yields};
use crate::tree::{Expr, Stmt};
use std::collections::HashMap;
use temper_tmpl::naming::NameMap;
use temper_tmpl::{DeclId, DeclKind, Facts, Kids, Node, NodeId, Program, TypeData, TypeId};

/// Core's role names whose meaning .NET names apart from `Func` and
/// `Action`: each by its qname, and the delegate, of the role's type
/// arguments. The rest are their signatures' `Func` or `Action`.
const ROLES: &[(&str, &str)] = &[("core.type Comparator", "Comparison")];

/// The delegate of a core role in [`ROLES`], by the role's qname.
pub(super) fn role(qname: &str) -> Option<&'static str> {
    ROLES.iter().find(|r| r.0 == qname).map(|r| r.1)
}

/// How many parameters .NET's `Func` and `Action` take at most.
const MOST_PARAMS: usize = 16;

/// The `@fun` interfaces that files name by a `using` alias, with the
/// alias's name, the interface's: each that isn't generic, whose name
/// nothing else in the program takes, nor a namespace's part, a
/// module's class, or a .NET or runtime class the code names, as a
/// file's alias hides each of these where it's used.
pub(super) fn fun_aliases(
    p: &Program,
    names: &NameMap,
    module_namespaces: &[String],
) -> HashMap<DeclId, String> {
    let decls: Vec<DeclId> = (p.decls.ids()).filter(|&d| p.decls.contains(d)).collect();
    let mut counts: HashMap<&str, usize> = HashMap::new();
    for &d in &decls {
        *counts
            .entry(names.get(d).trim_start_matches('@'))
            .or_default() += 1;
    }
    let mut used: Vec<String> = (module_namespaces.iter())
        .flat_map(|n| n.split('.'))
        .flat_map(|part| {
            [
                part.to_string(),
                format!("{part}Global"),
                format!("{part}Tests"),
            ]
        })
        .collect();
    let classes = (NAMESPACES.iter().map(|(n, _)| *n))
        .chain(crate::connected::TYPES.iter().map(|(_, c)| c.name))
        .chain(["Action", "Comparison", "Func", "Program", "Support"]);
    used.extend(classes.map(str::to_string));
    (decls.into_iter())
        .filter(|&d| {
            let decl = p.decls.get(d);
            decl.kind == DeclKind::Interface
                && decl.facts.contains(Facts::FUN)
                && p.decls.type_params(d).is_empty()
                && !wide_fun(p, d)
        })
        .filter_map(|d| {
            let name = names.get(d);
            let alone = counts.get(name) == Some(&1) && !name.starts_with('@');
            (alone && !used.iter().any(|u| u == name)).then(|| (d, name.to_string()))
        })
        .collect()
}

/// Whether `@fun` interface `decl`'s `apply` takes more parameters than
/// `Func` and `Action` do, so it's a `delegate` of its own.
fn wide_fun(p: &Program, decl: DeclId) -> bool {
    let apply = temper_tmpl::analysis::fun_apply(p, decl);
    (apply.and_then(|a| p.signature(a))).is_some_and(|s| s.params.len() > MOST_PARAMS)
}

impl Translator<'_> {
    /// Whether `@fun` interface `decl` is a `delegate` of its own
    /// ([`wide_fun`]).
    pub(crate) fn wide_fun(&self, decl: DeclId) -> bool {
        wide_fun(self.p, decl)
    }

    /// The `delegate` declaration of a `@fun` interface past `Func`'s and
    /// `Action`'s parameters, with its type parameters, and its
    /// `apply`'s parameters' names: `public delegate int Wide(int a1, …,
    /// int a17);`.
    pub(crate) fn delegate_decl(&mut self, decl: DeclId) -> R<crate::tree::TypeDecl> {
        let p = self.p;
        let Some(apply) = temper_tmpl::analysis::fun_apply(p, decl) else {
            return not_yet("a @fun interface without apply");
        };
        let Some(sig) = p.signature(apply) else {
            return not_yet("a @fun interface's apply without a signature");
        };
        let usings = std::mem::take(&mut self.usings);
        let aliases = std::mem::take(&mut self.aliases);
        let names = temper_tmpl::analysis::param_names(p, apply);
        let made = (|| -> R<_> {
            let mut params = Vec::new();
            for (&t, n) in sig.params.iter().zip(names) {
                params.push((self.ty(t)?, raw_name(&n)));
            }
            let result = match sig.result == TypeId::VOID {
                true => "void".to_string(),
                false => self.ty(sig.result)?,
            };
            Ok((result, params, self.type_params(decl)?))
        })();
        let own = made.and_then(|made| Ok((made, self.file_usings()?)));
        self.usings = usings;
        self.aliases = aliases;
        let ((result, params, (generics, constraints)), own) = own?;
        Ok(crate::tree::TypeDecl {
            usings: own,
            namespace: self.namespace.clone(),
            access: match self.exported(decl) {
                true => crate::tree::Access::Public,
                false => crate::tree::Access::Internal,
            },
            interface: false,
            name: self.simple_type_name(decl),
            generics,
            constraints,
            bases: Vec::new(),
            members: Vec::new(),
            delegate: Some((result, params)),
        })
    }

    /// A `@fun` interface type, `decl`'s, at the top level or `nested`
    /// ([`Self::ty_at`]): its alias, which the file then declares
    /// ([`Self::file_usings`]), where it has one ([`fun_aliases`]); else
    /// its delegate. Only a non-generic one has an alias, whose slots
    /// are all its own ([`Self::own_slots`]), so its delegate is the same
    /// nested or not.
    pub(crate) fn fun_type(&mut self, decl: DeclId, ty: TypeId, nested: bool) -> R<String> {
        let alias = self.whole.fun_aliases.get(&decl);
        let Some(name) = alias.filter(|_| !self.unaliased).cloned() else {
            return self.delegate(ty, nested);
        };
        if self.aliases.insert(name.clone(), ty).is_none() {
            self.added(Added::Alias(name.clone()));
        }
        Ok(name)
    }

    /// The file's `using`s: its namespaces', then its aliases', `IntOp =
    /// Func<int, int>` ([`crate::tree`] writes them after the namespace).
    /// An alias's delegate names its classes as the code does, but only
    /// through the namespaces the code imports, adding none, as a new one
    /// could make another name ambiguous (`System.Attribute` beside a
    /// library's `Attribute`): `System.Func<int, int>` where nothing else
    /// imports `System`.
    pub(crate) fn file_usings(&mut self) -> R<Vec<String>> {
        let mut out: Vec<String> = self.usings.iter().cloned().collect();
        for (name, ty) in std::mem::take(&mut self.aliases) {
            let shape = self.unaliased(|t| t.delegate(ty, false))?;
            out.push(format!("{name} = {shape}"));
        }
        Ok(out)
    }

    /// What `f` gives as an alias's delegate is written
    /// ([`Self::file_usings`]): each `@fun` interface as its delegate, as
    /// C# resolves an alias without the other aliases beside it, and
    /// adding no `using`s. Aliases follow the file's namespace, where its
    /// `using`s reach them, so the rest is written as the code's types
    /// are, but outside any type, so each is the same whatever used it.
    fn unaliased<T>(&mut self, f: impl FnOnce(&mut Self) -> R<T>) -> R<T> {
        let was = std::mem::replace(&mut self.unaliased, true);
        let in_type = self.in_type.take();
        let out = f(self);
        self.unaliased = was;
        self.in_type = in_type;
        out
    }

    /// A function value's delegate type, at the top level or `nested`
    /// ([`Self::ty_at`]): its signature's `Func` or `Action`
    /// ([`Self::shape_delegate`]), but a core role name in [`ROLES`] that
    /// delegate.
    pub(crate) fn delegate(&mut self, ty: TypeId, nested: bool) -> R<String> {
        let p = self.p;
        if let TypeData::Nominal { decl, .. } = p.types.get(ty) {
            if self.wide_fun(decl) {
                return self.ty_at(ty, nested);
            }
        }
        if let TypeData::Nominal { decl, args } = p.types.get(ty) {
            let qname = self.qname(decl);
            if let Some(&(_, name)) = ROLES.iter().find(|r| r.0 == qname) {
                let name = match self.class(name) {
                    Expr::Name(n) => n,
                    _ => name.to_string(),
                };
                // A role's type arguments are its parameters' types.
                let mut texts = Vec::new();
                for &t in p.types.list(args) {
                    texts.push(self.ty_at(t, nested)?);
                }
                return Ok(format!("{name}<{}>", texts.join(", ")));
            }
        }
        self.shape_delegate(ty, nested)
    }

    /// The XML doc comment of a function, method, or constructor `decl`
    /// whose parameters are `params`, written as `written` names them:
    /// its Temper doc comment as its summary, where it has one, for each
    /// parameter of a `@fun` interface's type a `<param>` with its
    /// signature ([`Self::fun_shape`]), and a `<returns>` with it where
    /// the result is of one.
    pub(crate) fn fun_docs(
        &mut self,
        decl: DeclId,
        params: Kids,
        written: &[(String, String)],
    ) -> Vec<String> {
        let p = self.p;
        let mut out = self.summary(decl);
        for (&param, (_, name)) in p.nodes.list(params).iter().zip(written) {
            let Node::Param { decl: d } = p.nodes.get(param) else {
                continue;
            };
            if let Some(shape) = self.fun_shape(p.decls.get(d).ty) {
                // As C# names it, without `@` or a default.
                let name = name.split(" = ").next().unwrap_or(name);
                let name = name.trim_start_matches('@');
                out.push(format!("<param name=\"{name}\">{shape}</param>"));
            }
        }
        if let Some(shape) = p.signature(decl).and_then(|s| self.fun_shape(s.result)) {
            out.push(format!("<returns>{shape}</returns>"));
        }
        out
    }

    /// The XML doc comment of a property of type `ty` whose declaration
    /// is `decl`: [`Self::fun_docs`]'s, its value's for a `@fun`
    /// interface.
    pub(crate) fn property_docs(&mut self, decl: DeclId, ty: TypeId) -> Vec<String> {
        let mut out = self.summary(decl);
        if let Some(shape) = self.fun_shape(ty) {
            out.push(format!("<value>{shape}</value>"));
        }
        out
    }

    /// A declaration's Temper doc comment, or nothing.
    fn doc(&self, decl: DeclId) -> &str {
        let doc = self.p.decls.get(decl).doc;
        match doc == temper_tmpl::StrId::NONE {
            true => "",
            false => self.p.strings.get(doc).trim(),
        }
    }

    /// A declaration's Temper doc comment as a `<summary>`, if it has one.
    fn summary(&self, decl: DeclId) -> Vec<String> {
        let text = self.doc(decl);
        if text.is_empty() {
            return Vec::new();
        }
        let mut out = vec!["<summary>".to_string()];
        out.extend(text.lines().map(|l| xml_escaped(l.trim_end())));
        out.push("</summary>".to_string());
        out
    }

    /// A `@fun` interface type's signature as C# writes a delegate's,
    /// for a doc comment, as its `Func` or `Action` drops the
    /// interface's name and its parameters' names: `<c>int IntOp(int
    /// x)</c>`, `void` for an `Action`, a generic one with the type
    /// arguments this use binds, `<c>int Pick&lt;int&gt;(int a, int
    /// b)</c>`; then the interface's own doc comment and its `apply`'s,
    /// where they have them. `None` for another type.
    fn fun_shape(&mut self, ty: TypeId) -> Option<String> {
        let p = self.p;
        let ty = p.types.non_null(ty);
        let TypeData::Nominal { decl, args } = p.types.get(ty) else {
            return None;
        };
        let apply = temper_tmpl::analysis::fun_apply(p, decl)?;
        let sig = temper_tmpl::analysis::fun_signature(p, ty)?;
        let sig = p.types.signature(sig)?;
        // Types as the code writes them, but leaving the file's `using`s
        // as the code alone needs them.
        let usings = self.usings.clone();
        let aliases = self.aliases.clone();
        let mut types = || -> R<_> {
            // As the Temper type reads, at the top level, as its
            // parameters and result are.
            let args = (p.types.list(args).iter()).map(|&a| self.ty(a));
            let args = args.collect::<R<Vec<_>>>()?;
            let params = sig.params.iter().map(|&t| self.ty(t));
            let params = params.collect::<R<Vec<_>>>()?;
            let result = match sig.result == TypeId::VOID {
                true => "void".to_string(),
                false => self.ty(sig.result)?,
            };
            Ok((args, params, result))
        };
        let types = types();
        self.usings = usings;
        self.aliases = aliases;
        let (args, params, result) = types.ok()?;
        let names = temper_tmpl::analysis::param_names(p, apply);
        let params: Vec<String> = (params.iter().zip(names))
            .map(|(t, n)| format!("{t} {}", raw_name(&n)))
            .collect();
        let args = match args.is_empty() {
            true => String::new(),
            false => format!("<{}>", args.join(", ")),
        };
        let name = p.name(decl);
        let signature = format!("{result} {name}{args}({})", params.join(", "));
        let mut text = format!("<c>{}</c>", xml_escaped(&signature));
        for doc in [self.doc(decl), self.doc(apply)] {
            if !doc.is_empty() {
                let doc = doc.split_whitespace().collect::<Vec<_>>().join(" ");
                text = format!("{text} {}", xml_escaped(&doc));
            }
        }
        Some(text)
    }

    /// Which of function type `ty`'s parameters and result (last) its
    /// `@fun` interface writes whole in its own declaration, mentioning
    /// no type parameter: `IntMaybe(i: Int): Int?`'s both, and
    /// `Mixed<T>(x: T?): Int?`'s result. As interfaces are nominal,
    /// generic code sees one only whole, as a type argument, never its
    /// slots, so such a slot is written as at the top level wherever the
    /// type is, the same in generic and concrete code. A plain function
    /// type has none, as generic code may write its slots
    /// (`Mapper<T, T?>`'s are its type parameters').
    pub(crate) fn own_slots(&self, ty: TypeId) -> Vec<bool> {
        let p = self.p;
        let fun_sig = temper_tmpl::analysis::fun_signature(p, ty);
        let count = fun_sig
            .and_then(|s| p.types.signature(s))
            .map_or(0, |s| s.params.len());
        let mut own = vec![false; count + 1];
        let TypeData::Nominal { decl, .. } = p.types.get(ty) else {
            return own;
        };
        let apply = temper_tmpl::analysis::fun_apply(p, decl);
        let Some(sig) = apply.and_then(|a| p.signature(a)) else {
            return own;
        };
        let slots = sig.params.iter().chain([&sig.result]);
        for (o, &t) in own.iter_mut().zip(slots) {
            *o = !p.types.is_generic(t);
        }
        own
    }

    /// A delegate type from a signature: `Func<A, R>`, or `Action<A>`
    /// (`Action` alone) for one that returns `Void`, its parameters and
    /// result where it is, at the top level or `nested`.
    pub(crate) fn shape_delegate(&mut self, ty: TypeId, nested: bool) -> R<String> {
        let Some(sig) = temper_tmpl::analysis::fun_signature(self.p, ty) else {
            return not_yet("a delegate for another type");
        };
        let Some(s) = self.p.types.signature(sig) else {
            return not_yet("a function type without a signature");
        };
        if s.optional.contains(&true) {
            return not_yet("a function type with optional parameters");
        }
        if s.params.len() > MOST_PARAMS {
            return not_yet(format!(
                "a function type of more than {MOST_PARAMS} parameters, which Func and Action can't take"
            ));
        }
        let (params, result) = (s.params.to_vec(), s.result);
        let own = self.own_slots(ty);
        let mut texts = Vec::new();
        for (i, t) in params.into_iter().enumerate() {
            texts.push(self.ty_at(t, nested && !own[i])?);
        }
        let name = if result == TypeId::VOID {
            "Action"
        } else {
            texts.push(self.ty_at(result, nested && !own[own.len() - 1])?);
            "Func"
        };
        let name = match self.class(name) {
            Expr::Name(n) => n,
            _ => name.to_string(),
        };
        Ok(if texts.is_empty() {
            name
        } else {
            format!("{name}<{}>", texts.join(", "))
        })
    }

    /// A function literal: a lambda, its parameters typed, where its body
    /// is one `return` of an expression (or for `Void`, one call) that
    /// needs no statements; else a local function declared before the
    /// statement it's in, named `name` if given.
    pub(crate) fn literal(
        &mut self,
        id: NodeId,
        decl: DeclId,
        params: Kids,
        body: NodeId,
        name: Option<String>,
    ) -> R<Expr> {
        let p = self.p;
        let stmts = match p.nodes.get(body) {
            Node::Block { stmts } => p.nodes.list(stmts).to_vec(),
            _ => Vec::new(),
        };
        let void = p.signature(decl).is_some_and(|s| s.result == TypeId::VOID);
        // The function around it, whose state its own replaces.
        let saved = (
            std::mem::take(&mut self.loops),
            std::mem::take(&mut self.labels),
            self.result.clone(),
            self.in_function,
            self.in_generator,
            self.yielded,
        );
        let generator = p.decls.get(decl).facts.contains(Facts::GENERATOR);
        self.in_generator = generator;
        self.yielded = match p.signature(decl).map(|s| p.types.get(s.result)) {
            Some(TypeData::Nominal { args, .. }) if generator => {
                p.types.list(args).first().copied()
            }
            _ => None,
        };
        // One that converts where it's given is a local function, which
        // the conversion's wrapper calls, rather than a lambda cast to
        // its own delegate ([`Translator::convert`]).
        let local_fn = name.is_none() && self.slots.contains_key(&id);
        let result = (|| -> R<Expr> {
            if generator {
                let local = name.clone().unwrap_or_else(|| self.name(decl));
                return self.generator(id, decl, params, body, local);
            }
            if let ([ret], None, false) = (stmts.as_slice(), &name, local_fn) {
                let value = match p.nodes.get(*ret) {
                    Node::Return { value: Some(value) } => Some(value),
                    Node::ExprStatement { expr } if void => Some(expr),
                    _ => None,
                };
                // A value with statements of its own, as an `orelse`, needs
                // a body: a local function's, below.
                if let Some(value) = value.filter(|&v| !has_statements(p, v)) {
                    let outer = std::mem::take(&mut self.pre);
                    self.in_function = true;
                    let e = self.expr(value);
                    let pre = std::mem::replace(&mut self.pre, outer);
                    let e = e?;
                    if pre.is_empty() && (!void || e.is_statement()) {
                        let mut ps = Vec::new();
                        for &param in p.nodes.list(params) {
                            if let Node::Param { decl } = p.nodes.get(param) {
                                let ty = self.ty(p.decls.get(decl).ty)?;
                                ps.push(format!("{ty} {}", self.name(decl)));
                            }
                        }
                        // Typed parameters need parentheses, even one.
                        let head = format!("({})", ps.join(", "));
                        return Ok(Expr::Lambda(vec![head], Box::new(e)));
                    }
                }
            }
            let (result, ps, body) = self.callable(id, decl, params, Some(body))?;
            let local = name.unwrap_or_else(|| self.name(decl));
            self.pre.push(Stmt::LocalFunction {
                result,
                name: local.clone(),
                params: ps,
                body: body.unwrap_or_default(),
            });
            Ok(Expr::name(local))
        })();
        let (loops, labels, result_ty, in_function, in_generator, yielded) = saved;
        self.yielded = yielded;
        self.loops = loops;
        self.labels = labels;
        self.result = result_ty;
        self.in_function = in_function;
        self.in_generator = in_generator;
        result
    }

    /// A generator's literal, as Kotlin's: an iterator, a local function
    /// whose body `yield return`s, `IEnumerable<T> fnSteps() { … }`, and
    /// the factory, `IGenerator<T> fn() { return
    /// Core.AdaptGenerator<T>(fnSteps); }`, the literal's value; with
    /// parameters, `Core.AdaptGenerator<T>(() => fnSteps(x))`.
    fn generator(
        &mut self,
        id: NodeId,
        decl: DeclId,
        params: Kids,
        body: NodeId,
        local: String,
    ) -> R<Expr> {
        let p = self.p;
        let (result, ps, stmts) = self.callable(id, decl, params, Some(body))?;
        let mut stmts = stmts.unwrap_or_default();
        yield_breaks(&mut stmts);
        if stmts.last() == Some(&Stmt::YieldBreak) {
            stmts.pop();
        }
        // An iterator yields somewhere, if only at its end.
        if !yields(&stmts) {
            stmts.push(Stmt::YieldBreak);
        }
        let yielded = match p.signature(decl).map(|s| p.types.get(s.result)) {
            Some(TypeData::Nominal { args, .. }) => match p.types.list(args) {
                [t] => self.ty_in(*t)?,
                _ => return not_yet("a generator's yield type"),
            },
            _ => return not_yet("a generator's yield type"),
        };
        let steps = self.temporary(&format!("{local}Steps"));
        self.pre.push(Stmt::LocalFunction {
            result,
            name: steps.clone(),
            params: ps.clone(),
            body: stmts,
        });
        let make = match ps.is_empty() {
            true => Expr::name(steps),
            false => {
                let args = (ps.iter())
                    .map(|(_, n)| {
                        Expr::name(n.trim_end_matches(" = null").trim_end_matches(" = default"))
                    })
                    .collect();
                Expr::Lambda(vec!["()".into()], Box::new(Expr::name(steps).call(args)))
            }
        };
        let adapt = self
            .class("Core")
            .method(format!("AdaptGenerator<{yielded}>"), vec![make]);
        let generator = self.class("IGenerator");
        let generator = match generator {
            Expr::Name(n) => n,
            _ => "IGenerator".into(),
        };
        self.pre.push(Stmt::LocalFunction {
            result: format!("{generator}<{yielded}>"),
            name: local.clone(),
            params: ps,
            body: vec![Stmt::Return(Some(adapt))],
        });
        Ok(Expr::name(local))
    }

    /// A declared function or static method as its method group:
    /// `AddOne`, `Scaler.Triple`, or another module's through its class.
    pub(crate) fn function_ref(&mut self, target: DeclId) -> R<Expr> {
        let p = self.p;
        let owner = p.decls.get(target).owner;
        let static_member = p.decls.contains(owner)
            && matches!(
                p.decls.get(owner).kind,
                temper_tmpl::DeclKind::Class | temper_tmpl::DeclKind::Interface
            );
        if static_member {
            let name = self.member_name(target);
            if self.in_type == Some(owner) {
                return Ok(Expr::name(name));
            }
            let ty = self.type_name(owner);
            return Ok(Expr::name(ty).member(name));
        }
        Ok(match self.owner_class(target) {
            Some(class) => Expr::name(class).member(self.name(target)),
            None => Expr::name(self.name(target)),
        })
    }

    /// A function value as the delegate `want` is: as it is where it's a
    /// lambda or method group, which C# types by where it goes, or its
    /// delegate is the same; else wrapped, `new Comparison<T>(f)`.
    pub(crate) fn as_delegate(&mut self, value: NodeId, e: Expr, want: TypeId) -> R<Expr> {
        let p = self.p;
        let group = matches!(
            p.nodes.get(value),
            Node::FunctionRef { .. } | Node::FunctionLiteral { .. }
        );
        if group || matches!(e, Expr::Lambda(..)) {
            return Ok(e);
        }
        let have = self.delegate(p.nodes.ty(value), false)?;
        if have == self.delegate(want, false)? {
            return Ok(e);
        }
        // As the code names it, by its alias if it has one.
        let want = self.ty(want)?;
        Ok(Expr::name(format!("new {want}")).call(vec![e]))
    }

    /// Arguments for a generic method, which C# can't infer type
    /// arguments from a method group for: each method group (a reference,
    /// or a literal declared as a local function) cast to its delegate.
    pub(crate) fn cast_groups(&mut self, args: &[NodeId], exprs: Vec<Expr>) -> R<Vec<Expr>> {
        let p = self.p;
        let mut out = Vec::new();
        for (i, e) in exprs.into_iter().enumerate() {
            let group = args.get(i).is_some_and(|&a| {
                matches!(
                    p.nodes.get(a),
                    Node::FunctionRef { .. } | Node::FunctionLiteral { .. }
                )
            }) && !matches!(e, Expr::Lambda(..));
            out.push(if group {
                let ty = self.ty(p.nodes.ty(args[i]))?;
                Expr::Cast(ty, Box::new(e))
            } else {
                e
            });
        }
        Ok(out)
    }
}

/// Whether a value has an `orelse` or a block's value in it, outside
/// function literals, which C# writes as statements.
fn has_statements(p: &temper_tmpl::Program, id: NodeId) -> bool {
    match p.nodes.get(id) {
        Node::OrElse { .. } | Node::BlockValue { .. } => true,
        Node::FunctionLiteral { .. } => false,
        _ => p.nodes.kids(id).iter().any(|&k| has_statements(p, k)),
    }
}

/// A name as C# writes it where it's a keyword, `@base`, as Temper's
/// own parameters' names are ([`crate::names::RULES`]).
pub(super) fn raw_name(name: &str) -> String {
    match crate::names::KEYWORDS.binary_search(&name) {
        Ok(_) => format!("@{name}"),
        Err(_) => name.to_string(),
    }
}

/// Text escaped for an XML doc comment.
fn xml_escaped(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
}
