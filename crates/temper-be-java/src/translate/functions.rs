//! Function values in Java. A `@fun` interface is a Java interface of its
//! own name, `@FunctionalInterface`, its one method `apply` with the
//! parameters' names, as `interface IntOp { int apply(int x); }`; core's
//! role names are the JDK's interfaces of the same meaning (`Mapper` is
//! `Function`, `Predicate` `Predicate`, `Comparator` `java.util.Comparator`),
//! or for primitive type arguments, the JDK's specializations of them, as
//! `DoubleUnaryOperator` for `Mapper<Float64, Float64>` and `IntPredicate`
//! for `Predicate<Int>` ([`ROLES`]), though inside another type and
//! nullable, always the generic one ([`Translator::boxed_role`]), which
//! values going between the two are adapted to.
//!
//! A function type, which only core's internals, conversions, and local
//! functions have, is the functional interface of `java.util.function`
//! whose method's signature fits it by its parameters' and result's kinds
//! (`int`, `double`, `boolean` as a result, or an object), as Kotlin's
//! Java backend writes it: `IntUnaryOperator` for `fn (Int): Int`, which
//! core's helpers take. Where none fits, it's one of the module's own,
//! named for its kinds as the JDK names its own and generic over its
//! object kinds: `Fns.ObjIntToIntFunction<String>` for `fn (String,
//! Int): Int`. Those are members of one package-private class in the
//! module's package, `Fns` ([`holder_name`]), so they never name a class
//! their package can't see. Only the module uses them, since exports'
//! types are declared, as `@fun` interfaces or core's roles.
//!
//! A literal is a lambda, `x -> f(f(x))`, or with statements, a local of
//! its interface's type declared before what uses it; a reference to a
//! function is a method reference, `WorkGlobal::addOne`; and a call of a
//! value calls its interface's method. A function value where another
//! interface is wanted, told apart by qualified name, as a `@fun`
//! interface named as a synthesized one is, is adapted by a method
//! reference to its own method (`f::apply`), as Kotlin's.
//!
//! A local that a lambda captures and that's assigned is a cell, since
//! Java's lambdas capture only effectively final locals: an instance of
//! a local class with one field, `value`, as Kotlin's local classes hold
//! such captures.

use super::{R, Translator, not_yet};
use crate::tree::{Expr, Stmt};
use temper_tmpl::{DeclId, Facts, Kids, Node, NodeId, Scalar, TypeData, TypeId};

/// `java.util.function`'s interfaces (and `Runnable`), as Kotlin's
/// `JavaTypes.kt` lists them, and `ObjDoubleConsumer` and
/// `ObjIntConsumer`, which it doesn't: each by its signature's kinds, its
/// parameters' then its result's (`v` void, `o` an object, `b` boolean,
/// `d` double, `i` int, `l` long), and its method.
const STANDARD: &[(&str, &str, &str)] = &[
    ("BiConsumer", "oov", "accept"),
    ("BiFunction", "ooo", "apply"),
    ("BiPredicate", "oob", "test"),
    ("BooleanSupplier", "b", "getAsBoolean"),
    ("Consumer", "ov", "accept"),
    ("DoubleBinaryOperator", "ddd", "applyAsDouble"),
    ("DoubleConsumer", "dv", "accept"),
    ("DoubleFunction", "do", "apply"),
    ("DoublePredicate", "db", "test"),
    ("DoubleSupplier", "d", "getAsDouble"),
    ("DoubleToIntFunction", "di", "applyAsInt"),
    ("DoubleToLongFunction", "dl", "applyAsLong"),
    ("DoubleUnaryOperator", "dd", "applyAsDouble"),
    ("Function", "oo", "apply"),
    ("IntBinaryOperator", "iii", "applyAsInt"),
    ("IntConsumer", "iv", "accept"),
    ("IntFunction", "io", "apply"),
    ("IntPredicate", "ib", "test"),
    ("IntSupplier", "i", "getAsInt"),
    ("IntToDoubleFunction", "id", "applyAsDouble"),
    ("IntToLongFunction", "il", "applyAsLong"),
    ("IntUnaryOperator", "ii", "applyAsInt"),
    ("ObjDoubleConsumer", "odv", "accept"),
    ("ObjIntConsumer", "oiv", "accept"),
    ("Predicate", "ob", "test"),
    ("Supplier", "o", "get"),
    ("ToDoubleBiFunction", "ood", "applyAsDouble"),
    ("ToDoubleFunction", "od", "applyAsDouble"),
    ("ToIntBiFunction", "ooi", "applyAsInt"),
    ("ToIntFunction", "oi", "applyAsInt"),
    ("Runnable", "v", "run"),
];

/// Core's role names as the JDK's interfaces of the same meaning: each by
/// its qname, its interface, method, and type arguments that are the
/// interface's, in order (an `Accumulator<A, T>` is a
/// `BiFunction<A, T, A>`), then its primitive specializations, as the
/// JDK's own (`IntPredicate` for `Predicate<Int>`), each by its role's
/// type arguments' kinds ([`Translator::prim`]), `o` for any type,
/// boxed, which are its own type arguments: `oi` is `ToIntFunction<T>`
/// for `Mapper<T, Int>`. The first that fits is the role's; none, the
/// generic interface. `Comparator` has none. Core's other `@fun`
/// interfaces, internal ones, are their function types' interfaces.
type Role = (
    &'static str,
    &'static str,
    &'static str,
    &'static [usize],
    &'static [(&'static str, &'static str, &'static str)],
);
const ROLES: &[Role] = &[
    (
        "core.type Accumulator",
        "BiFunction",
        "apply",
        &[0, 1, 0],
        &[
            ("dd", "DoubleBinaryOperator", "applyAsDouble"),
            ("ii", "IntBinaryOperator", "applyAsInt"),
            ("ll", "LongBinaryOperator", "applyAsLong"),
        ],
    ),
    (
        "core.type Comparator",
        "java.util.Comparator",
        "compare",
        &[0],
        &[],
    ),
    (
        "core.type Consumer",
        "Consumer",
        "accept",
        &[0],
        &[
            ("d", "DoubleConsumer", "accept"),
            ("i", "IntConsumer", "accept"),
            ("l", "LongConsumer", "accept"),
        ],
    ),
    (
        "core.type EntryConsumer",
        "BiConsumer",
        "accept",
        &[0, 1],
        &[
            ("od", "ObjDoubleConsumer", "accept"),
            ("oi", "ObjIntConsumer", "accept"),
            ("ol", "ObjLongConsumer", "accept"),
        ],
    ),
    (
        "core.type EntryMapper",
        "BiFunction",
        "apply",
        &[0, 1, 2],
        &[
            ("ddd", "DoubleBinaryOperator", "applyAsDouble"),
            ("iii", "IntBinaryOperator", "applyAsInt"),
            ("lll", "LongBinaryOperator", "applyAsLong"),
            ("ood", "ToDoubleBiFunction", "applyAsDouble"),
            ("ooi", "ToIntBiFunction", "applyAsInt"),
            ("ool", "ToLongBiFunction", "applyAsLong"),
        ],
    ),
    (
        "core.type Mapper",
        "Function",
        "apply",
        &[0, 1],
        &[
            ("dd", "DoubleUnaryOperator", "applyAsDouble"),
            ("di", "DoubleToIntFunction", "applyAsInt"),
            ("dl", "DoubleToLongFunction", "applyAsLong"),
            ("id", "IntToDoubleFunction", "applyAsDouble"),
            ("ii", "IntUnaryOperator", "applyAsInt"),
            ("il", "IntToLongFunction", "applyAsLong"),
            ("ld", "LongToDoubleFunction", "applyAsDouble"),
            ("li", "LongToIntFunction", "applyAsInt"),
            ("ll", "LongUnaryOperator", "applyAsLong"),
            ("do", "DoubleFunction", "apply"),
            ("io", "IntFunction", "apply"),
            ("lo", "LongFunction", "apply"),
            ("od", "ToDoubleFunction", "applyAsDouble"),
            ("oi", "ToIntFunction", "applyAsInt"),
            ("ol", "ToLongFunction", "applyAsLong"),
        ],
    ),
    (
        "core.type Predicate",
        "Predicate",
        "test",
        &[0],
        &[
            ("d", "DoublePredicate", "test"),
            ("i", "IntPredicate", "test"),
            ("l", "LongPredicate", "test"),
        ],
    ),
    (
        "core.type Supplier",
        "Supplier",
        "get",
        &[0],
        &[
            ("b", "BooleanSupplier", "getAsBoolean"),
            ("d", "DoubleSupplier", "getAsDouble"),
            ("i", "IntSupplier", "getAsInt"),
            ("l", "LongSupplier", "getAsLong"),
        ],
    ),
];

/// A functional interface: its type as written, its qualified name,
/// which tells it from another of its simple name, and its method.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct Sam {
    pub ty: String,
    pub class: String,
    pub method: &'static str,
}

impl Translator<'_> {
    /// A parameter's or result's kind, as `JavaTypes.kt`'s
    /// `simpleType`: a boolean parameter is an object.
    fn kind(&self, ty: TypeId, result: bool) -> char {
        match self.p.types.get(ty) {
            TypeData::Scalar(Scalar::Void) if result => 'v',
            TypeData::Scalar(Scalar::Boolean) if result => 'b',
            TypeData::Scalar(Scalar::Int32) => 'i',
            TypeData::Scalar(Scalar::Float64) => 'd',
            _ => 'o',
        }
    }

    /// A role's type argument's kind: `b` boolean, `d` double, `i` int,
    /// `l` long, or `o` an object.
    fn prim(&self, ty: TypeId) -> char {
        match self.p.types.get(ty) {
            TypeData::Scalar(Scalar::Boolean) => 'b',
            TypeData::Scalar(Scalar::Float64) => 'd',
            TypeData::Scalar(Scalar::Int32) => 'i',
            TypeData::Scalar(Scalar::Int64) => 'l',
            _ => 'o',
        }
    }

    /// A core role's interface for its type arguments: the primitive
    /// specialization that fits `kinds`, its type arguments' as written
    /// ([`Self::prim`]), or its generic interface ([`ROLES`]).
    fn role_sam(&mut self, role: &Role, args: &[TypeId], kinds: &[char]) -> R<Sam> {
        let &(qname, generic, generic_method, picks, variants) = role;
        if let Some(&t) = picks.iter().find(|&&i| i >= args.len()) {
            return not_yet(format!("{qname} without its type argument {t}"));
        }
        let fits = |pattern: &str| {
            (pattern.chars().zip(kinds)).all(|(want, &have)| want == 'o' || want == have)
        };
        let (class, method, picks): (_, _, Vec<usize>) =
            match variants.iter().find(|(pattern, ..)| fits(pattern)) {
                Some(&(pattern, class, method)) => {
                    let objects = pattern.char_indices().filter(|&(_, c)| c == 'o');
                    (class, method, objects.map(|(i, _)| i).collect())
                }
                None => (generic, generic_method, picks.to_vec()),
            };
        let mut texts = Vec::new();
        for i in picks {
            texts.push(self.type_arg(args[i])?);
        }
        let qualified = match class.contains('.') {
            true => class.to_string(),
            false => format!("java.util.function.{class}"),
        };
        let name = self.class_ref(&qualified);
        let ty = match texts.is_empty() {
            true => name,
            false => format!("{name}<{}>", texts.join(", ")),
        };
        Ok(Sam {
            ty,
            class: qualified,
            method,
        })
    }

    /// A type's core role, if it's one: its [`ROLES`] entry and type
    /// arguments.
    pub(crate) fn role_of(&self, ty: TypeId) -> Option<(&'static Role, Vec<TypeId>)> {
        let p = self.p;
        let TypeData::Nominal { decl, args } = p.types.get(ty) else {
            return None;
        };
        if !p.decls.get(decl).facts.contains(Facts::FUN) {
            return None;
        }
        let qname = self.qname(decl);
        let role = ROLES.iter().find(|r| r.0 == qname)?;
        Some((role, p.types.list(args).to_vec()))
    }

    /// A role's generic interface, never a primitive one, as a value
    /// inside another type has it, as a type argument (`List<Function<
    /// Integer, Integer>>`), or nullable (`@Nullable Function<Integer,
    /// Integer>`, as an `Int?` is an `Integer`): a list's items are then
    /// the list's to hand out, and nothing needs copying. None for any
    /// other type.
    pub(crate) fn boxed_role(&mut self, ty: TypeId) -> R<Option<Sam>> {
        let Some((role, args)) = self.role_of(ty) else {
            return Ok(None);
        };
        let kinds = vec!['o'; args.len()];
        Ok(Some(self.role_sam(role, &args, &kinds)?))
    }

    /// Whether values of a type are functions, nullable or not.
    pub(crate) fn is_fun(&self, ty: TypeId) -> bool {
        let p = self.p;
        temper_tmpl::analysis::fun_signature(p, p.types.non_null(ty)).is_some()
    }

    /// The interface of a function value of a type, as a value typed so
    /// is held: its type's ([`Self::sam`]), or a nullable role's generic
    /// one ([`Self::boxed_role`]).
    pub(crate) fn form(&mut self, ty: TypeId) -> R<Sam> {
        if let TypeData::Nullable(inner) = self.p.types.get(ty) {
            if let Some(sam) = self.boxed_role(inner)? {
                return Ok(sam);
            }
            return self.sam(inner);
        }
        self.sam(ty)
    }

    /// The interface of a function value of type `ty` that a declaration
    /// of type `declared` gives, which differs from its type's
    /// ([`Self::form`]) at primitive type arguments: as a type parameter,
    /// a role's generic interface (a list's `get`, a generic field); as a
    /// role of type parameters, the variant its kinds as written fit
    /// (`Mapper<T, T>` is `Function<T, T>` at `Int` too).
    fn held_sam(&mut self, ty: TypeId, declared: TypeId) -> R<Sam> {
        let p = self.p;
        match p.types.get(declared) {
            TypeData::TypeParam { .. } => match self.boxed_role(p.types.non_null(ty))? {
                Some(sam) => Ok(sam),
                None => self.form(ty),
            },
            TypeData::Nominal {
                decl,
                args: written,
            } => match (self.role_of(ty), p.types.get(ty)) {
                (Some((role, args)), TypeData::Nominal { decl: d, .. }) if d == decl => {
                    let kinds: Vec<char> = (p.types.list(written).iter())
                        .map(|&t| self.prim(t))
                        .collect();
                    self.role_sam(role, &args, &kinds)
                }
                _ => self.form(ty),
            },
            _ => self.form(ty),
        }
    }

    /// A function value given where `want` is its interface: as it is if
    /// it's a lambda or method reference, which Java types by where it
    /// goes, or `null`, or if its own ([`Self::form`]) is the same; else
    /// adapted, `f::applyAsInt`. A conditional's branches are adapted
    /// each, as Java types a conditional of lambdas only by where it
    /// goes, never as a method reference's receiver.
    pub(crate) fn adapt_to(&mut self, e: Expr, ty: TypeId, want: &Sam) -> R<Expr> {
        if let Expr::Cond { cond, then, els } = e {
            return Ok(Expr::Cond {
                cond,
                then: Box::new(self.adapt_to(*then, ty, want)?),
                els: Box::new(self.adapt_to(*els, ty, want)?),
            });
        }
        let fits = matches!(&e, Expr::Lambda(..) | Expr::MethodRef(..))
            || matches!(&e, Expr::Name(n) if n == "null");
        if fits || !self.is_fun(ty) {
            return Ok(e);
        }
        let have = self.probe(|t| t.form(ty))?;
        Ok(match have.class == want.class {
            true => e,
            false => Expr::MethodRef(Box::new(e), have.method.to_string()),
        })
    }

    /// What `f` finds out of interfaces, without importing or
    /// synthesizing those it names, which the code may not write.
    pub(crate) fn probe<T>(&mut self, f: impl FnOnce(&mut Self) -> R<T>) -> R<T> {
        let (imports, sams) = (self.imports.clone(), self.sams.len());
        let out = f(self);
        self.imports = imports;
        self.sams.truncate(sams);
        out
    }

    /// Whether a type's function values are in another interface as type
    /// arguments ([`Self::boxed_role`]), at primitive types.
    pub(crate) fn boxes(&mut self, ty: TypeId) -> bool {
        if !self.is_fun(ty) {
            return false;
        }
        let non_null = self.p.types.non_null(ty);
        let differs = self.probe(|t| match t.boxed_role(non_null)? {
            Some(boxed) => Ok(boxed.class != t.form(ty)?.class),
            None => Ok(false),
        });
        differs.unwrap_or(false)
    }

    /// A function value going inside another type, as a list's item or a
    /// type parameter's argument: a role's in its generic interface
    /// ([`Self::boxed_role`]).
    pub(crate) fn as_type_arg(&mut self, e: Expr, ty: TypeId) -> R<Expr> {
        let non_null = self.p.types.non_null(ty);
        match self.probe(|t| t.boxed_role(non_null))? {
            Some(want) => self.adapt_to(e, ty, &want),
            None => Ok(e),
        }
    }

    /// The interfaces that a function value of a type has its parameters
    /// and result in, each where it differs from its type's
    /// ([`Self::form`]): a role's or a function type's are its interface's
    /// type arguments, so roles there are generic (`ToIntFunction<
    /// Function<Integer, Integer>>` for `Mapper<Mapper<Int, Int>, Int>`);
    /// a `@fun` interface's own are as its `apply` declares them.
    pub(crate) fn fun_slots(&mut self, ty: TypeId) -> R<(Vec<Option<Sam>>, Option<Sam>)> {
        self.probe(|t| t.slots_of(ty))
    }

    fn slots_of(&mut self, ty: TypeId) -> R<(Vec<Option<Sam>>, Option<Sam>)> {
        let p = self.p;
        let ty = p.types.non_null(ty);
        let Some(sig) = temper_tmpl::analysis::fun_signature(p, ty) else {
            return Ok((Vec::new(), None));
        };
        let Some(s) = p.types.signature(sig) else {
            return Ok((Vec::new(), None));
        };
        let (params, result) = (s.params.to_vec(), s.result);
        let declared = match p.types.get(ty) {
            TypeData::Nominal { decl, .. } if self.role_of(ty).is_none() => {
                temper_tmpl::analysis::fun_apply(p, decl)
                    .and_then(|apply| p.signature(apply))
                    .map(|s| (s.params.to_vec(), s.result))
            }
            _ => None,
        };
        let slot = |t: &mut Self, ty: TypeId, written: Option<TypeId>| -> R<Option<Sam>> {
            if !t.is_fun(ty) {
                return Ok(None);
            }
            let held = match written {
                Some(w) => t.held_sam(ty, w)?,
                None => match t.boxed_role(p.types.non_null(ty))? {
                    Some(sam) => sam,
                    None => return Ok(None),
                },
            };
            Ok((held.class != t.form(ty)?.class).then_some(held))
        };
        let mut out = Vec::new();
        for (i, &param) in params.iter().enumerate() {
            let written = declared.as_ref().and_then(|(ps, _)| ps.get(i).copied());
            out.push(slot(self, param, written)?);
        }
        let result = slot(self, result, declared.map(|(_, r)| r))?;
        Ok((out, result))
    }

    /// The interface Java gives a value, where it differs from its type's
    /// ([`Self::form`]), which [`Self::expr`] adapts it to (`::apply`),
    /// though it's called as it is: a call's or field's whose
    /// declaration's type is a type parameter or a role of them
    /// ([`Self::held_sam`]), as a generic function's `Mapper<T, T>`
    /// result at `Int`, a `Function<Integer, Integer>`, not an
    /// `IntUnaryOperator`, or a list's item; or a function value's
    /// parameter or result that its interface has so ([`Self::fun_slots`]).
    /// A call of a generic function then names its type arguments,
    /// `Global.<Integer>sameOf()`, which javac infers only from where a
    /// value goes, and a receiver goes nowhere.
    pub(crate) fn declared_sam(&mut self, id: NodeId) -> R<Option<Sam>> {
        // Most values aren't functions: no probe, which copies the imports.
        if !self.is_fun(self.p.nodes.ty(id)) {
            return Ok(None);
        }
        self.probe(|t| t.held_of(id))
    }

    /// [`Self::declared_sam`] of a function value.
    fn held_of(&mut self, id: NodeId) -> R<Option<Sam>> {
        let p = self.p;
        let ty = p.nodes.ty(id);
        let have = match p.nodes.get(id) {
            Node::CallFunction { callee: d, .. } | Node::CallMethod { method: d, .. } => {
                match p.signature(d) {
                    Some(s) => self.held_sam(ty, s.result)?,
                    None => return Ok(None),
                }
            }
            Node::GetField { field, .. } => self.held_sam(ty, p.decls.get(field).ty)?,
            Node::Local { local } => match self.held.get(&local) {
                Some(sam) => sam.clone(),
                None => return Ok(None),
            },
            Node::NonNull { value } | Node::AsNullable { value } => self.form(p.nodes.ty(value))?,
            Node::CallValue { callee, .. } => match self.fun_slots(p.nodes.ty(callee))?.1 {
                Some(sam) => sam,
                None => return Ok(None),
            },
            _ => return Ok(None),
        };
        Ok((have.class != self.form(ty)?.class).then_some(have))
    }

    /// The type arguments that a call written with them names in Java,
    /// `<Integer>`, where javac can't infer them: from where its value
    /// goes when it's a receiver ([`Self::declared_sam`]), or from a
    /// method reference given for a type parameter (`marked`,
    /// [`Self::as_type_arg`]); else none.
    pub(crate) fn call_type_args(&mut self, id: NodeId, marked: bool) -> R<String> {
        let p = self.p;
        let (Node::CallFunction { type_args, .. } | Node::CallMethod { type_args, .. }) =
            p.nodes.get(id)
        else {
            return Ok(String::new());
        };
        let args = p.types.args_of(type_args).to_vec();
        if args.is_empty() || !marked && self.declared_sam(id)?.is_none() {
            return Ok(String::new());
        }
        let mut texts = Vec::new();
        for t in args {
            texts.push(self.type_arg(t)?);
        }
        Ok(format!("<{}>", texts.join(", ")))
    }

    /// The functional interface for a function value's type: a `@fun`
    /// interface's own, or for a core role name, the JDK's; a function
    /// type's, or a core internal one's, by its kinds ([`Self::shape_sam`]).
    pub(crate) fn sam(&mut self, ty: TypeId) -> R<Sam> {
        let p = self.p;
        if let TypeData::Nominal { decl, args } = p.types.get(ty)
            && p.decls.get(decl).facts.contains(Facts::FUN)
        {
            let args = p.types.list(args).to_vec();
            let qname = self.qname(decl);
            if let Some(role) = ROLES.iter().find(|r| r.0 == qname) {
                let kinds: Vec<char> = args.iter().map(|&t| self.prim(t)).collect();
                return self.role_sam(role, &args, &kinds);
            }
            if !temper_tmpl::qname::is_external(p, decl)
                || temper_tmpl::qname::library_of(p, decl) != "core"
            {
                let qualified = self.class_qname(decl);
                let name = self.class_ref(&qualified);
                let mut texts = Vec::new();
                for t in args {
                    texts.push(self.type_arg(t)?);
                }
                let ty = match texts.is_empty() {
                    true => name,
                    false => format!("{name}<{}>", texts.join(", ")),
                };
                return Ok(Sam {
                    ty,
                    class: qualified,
                    method: "apply",
                });
            }
        }
        self.shape_sam(ty)
    }

    /// The functional interface of `java.util.function` that fits a
    /// function value's signature by its kinds, as Kotlin's, which core's
    /// helpers take, or one the module synthesizes for those kinds
    /// ([`Self::synthetic_sam`]); either way, its type arguments are its
    /// object kinds' types.
    pub(crate) fn shape_sam(&mut self, ty: TypeId) -> R<Sam> {
        let Some(sig) = temper_tmpl::analysis::fun_signature(self.p, ty) else {
            return not_yet("a functional interface for another type");
        };
        let Some(s) = self.p.types.signature(sig) else {
            return not_yet("a function type without a signature");
        };
        if s.optional.contains(&true) {
            return not_yet("a function type with optional parameters");
        }
        let (params, result) = (s.params.to_vec(), s.result);
        let mut code: String = params.iter().map(|&t| self.kind(t, false)).collect();
        code.push(self.kind(result, true));
        let mut args = Vec::new();
        for (&t, c) in params.iter().chain([&result]).zip(code.chars()) {
            if c == 'o' {
                args.push(self.type_arg(t)?);
            }
        }
        let (class, name, method) = match STANDARD.iter().find(|(_, c, _)| *c == code) {
            Some(&("Runnable", _, method)) => {
                ("Runnable".to_string(), "java.lang.Runnable".into(), method)
            }
            Some(&(name, _, method)) => {
                let qualified = format!("java.util.function.{name}");
                (self.class_ref(&qualified), qualified, method)
            }
            None => {
                let (name, method) = self.synthetic_sam(&code);
                let holder = format!("{}.{}", self.package, self.whole.holder);
                let class = format!("{}.{name}", self.class_ref(&holder));
                (class, format!("{holder}.{name}"), method)
            }
        };
        let ty = match args.is_empty() {
            true => class,
            false => format!("{class}<{}>", args.join(", ")),
        };
        Ok(Sam {
            ty,
            class: name,
            method,
        })
    }

    /// One of the module's own functional interfaces, for kinds that none
    /// of `java.util.function`'s fits, a member of its holder class
    /// ([`Self::synthesized`]): named as the JDK names its
    /// specializations, for its parameters' kinds and its result's, as
    /// `ObjIntToIntFunction`, with a type parameter for each object kind,
    /// by its parameter's place, or `R` for the result's, so a class
    /// appears only in its type arguments where it's used, and one
    /// interface serves every signature of its kinds, the module's
    /// classes' or type parameters' alike, as `ObjObjObjFunction<T1, T2,
    /// T3, R>`.
    fn synthetic_sam(&mut self, code: &str) -> (String, &'static str) {
        let (params, result) = code.split_at(code.len() - 1);
        let mut name: String = (params.chars())
            .map(|c| match c {
                'i' => "Int",
                'd' => "Double",
                _ => "Obj",
            })
            .collect();
        let (suffix, method, result_ty) = match result {
            "v" => ("Consumer", "accept", "void"),
            "b" => ("Predicate", "test", "boolean"),
            "i" => ("ToIntFunction", "applyAsInt", "int"),
            "d" => ("ToDoubleFunction", "applyAsDouble", "double"),
            _ => ("Function", "apply", "R"),
        };
        name.push_str(suffix);
        if !self.sams.iter().any(|(n, _)| *n == name) {
            let mut formals = Vec::new();
            let mut ps = Vec::new();
            for (i, c) in params.chars().enumerate() {
                let n = i + 1;
                ps.push(match c {
                    'i' => format!("int arg{n}"),
                    'd' => format!("double arg{n}"),
                    _ => {
                        formals.push(format!("T{n}"));
                        format!("T{n} arg{n}")
                    }
                });
            }
            if result_ty == "R" {
                formals.push("R".into());
            }
            let formals = match formals.is_empty() {
                true => String::new(),
                false => {
                    let bounded: Vec<String> = (formals.iter())
                        .map(|t| format!("{t} extends @Nullable Object"))
                        .collect();
                    format!("<{}>", bounded.join(", "))
                }
            };
            let text = format!(
                "    interface {name}{formals} {{\n        {result_ty} {method}({});\n    }}\n",
                ps.join(", "),
            );
            self.sams.push((name.clone(), text));
        }
        (name, method)
    }

    /// The module's holder class of the functional interfaces it
    /// synthesized, as a file, its path from the module's package's
    /// directory and its text, if it has any: one class, package-private
    /// and final, in the module's package, whose member interfaces,
    /// implicitly static, are package-private too, as Java 8 has them,
    /// `final class Fns { interface ObjObjObjFunction<…> { … } }`. It's
    /// the library's, with all of them, if its library parts synthesized
    /// any; else, with `tests`, its test sources', for its test parts'.
    pub fn synthesized(&self, tests: bool) -> Option<(String, String)> {
        let library = self.library_sams.min(self.sams.len()) > 0;
        if self.sams.is_empty() || tests == library {
            return None;
        }
        let mut sams: Vec<&(String, String)> = self.sams.iter().collect();
        sams.sort();
        let members: Vec<&str> = sams.iter().map(|(_, text)| text.as_str()).collect();
        let imports = match members.iter().any(|m| m.contains("@Nullable")) {
            true => "import temper.core.Nullable;\n\n",
            false => "",
        };
        let holder = &self.whole.holder;
        let text = format!(
            "package {};\n\n{imports}final class {holder} {{\n{}}}\n",
            self.package,
            members.join("\n"),
        );
        Some((format!("{holder}.java"), text))
    }

    /// A function literal: a lambda where its body is one `return` of an
    /// expression that needs no statements; else a local of its
    /// interface's type, declared before the statement it's in.
    pub(crate) fn literal(
        &mut self,
        id: NodeId,
        decl: DeclId,
        params: Kids,
        body: NodeId,
        name: Option<String>,
    ) -> R<Expr> {
        let p = self.p;
        let names: Vec<String> = (p.nodes.list(params).iter())
            .filter_map(|&param| match p.nodes.get(param) {
                Node::Param { decl } => Some(self.names.get(decl).to_string()),
                _ => None,
            })
            .collect();
        let stmts = match p.nodes.get(body) {
            Node::Block { stmts } => p.nodes.list(stmts).to_vec(),
            _ => Vec::new(),
        };
        // Its parameters and result, as its interface has them
        // ([`Self::fun_slots`]).
        let (slots, returns) = self.fun_slots(p.nodes.ty(id))?;
        for (&param, slot) in p.nodes.list(params).iter().zip(slots) {
            if let (Node::Param { decl }, Some(sam)) = (p.nodes.get(param), slot) {
                self.held.insert(decl, sam);
            }
        }
        // The function around it, whose loops, labels, and result its own
        // replace.
        let saved = (
            std::mem::take(&mut self.loops),
            std::mem::take(&mut self.labels),
            std::mem::replace(&mut self.returns, returns),
        );
        let void = p.signature(decl).is_some_and(|s| s.result == TypeId::VOID);
        let result = (|| -> R<Expr> {
            if let ([ret], None) = (stmts.as_slice(), &name) {
                let value = match p.nodes.get(*ret) {
                    Node::Return { value: Some(value) } => Some(value),
                    Node::ExprStatement { expr } if void => Some(expr),
                    _ => None,
                };
                // A value with statements of its own, as an `orelse`, needs
                // a body: a lambda local's, below.
                if let Some(value) = value.filter(|&v| !has_statements(p, v)) {
                    let outer = std::mem::take(&mut self.pre);
                    let e = self.returned(value);
                    let pre = std::mem::replace(&mut self.pre, outer);
                    let e = e?;
                    // A void lambda's body must be a statement expression.
                    let fits = !void || e.is_statement();
                    if pre.is_empty() && fits {
                        return Ok(Expr::Lambda(names.clone(), Box::new(e)));
                    }
                }
            }
            let sam = self.sam(p.nodes.ty(id))?;
            let mut out = self.stmts(body)?;
            if void && out.last() == Some(&Stmt::Return(None)) {
                out.pop();
            }
            let local = name.unwrap_or_else(|| self.names.get(decl).to_string());
            self.pre.push(Stmt::LambdaLocal {
                ty: sam.ty,
                name: local.clone(),
                params: names.clone(),
                body: out,
            });
            Ok(Expr::name(local))
        })();
        (self.loops, self.labels, self.returns) = saved;
        result
    }

    /// A value stored where `declared` is the type written, as a
    /// generic class's field: a function value in the interface that
    /// gives it ([`Self::held_sam`]).
    pub(crate) fn stored(&mut self, value: NodeId, declared: TypeId) -> R<Expr> {
        let e = self.expr(value)?;
        let ty = self.p.nodes.ty(value);
        if !self.is_fun(ty) {
            return Ok(e);
        }
        let want = self.probe(|t| t.held_sam(ty, declared))?;
        self.adapt_to(e, ty, &want)
    }

    /// A value returned, in the interface its function's result is in,
    /// where that differs from its type's ([`Self::fun_slots`]).
    pub(crate) fn returned(&mut self, value: NodeId) -> R<Expr> {
        let e = self.expr(value)?;
        match self.returns.clone() {
            Some(want) => self.adapt_to(e, self.p.nodes.ty(value), &want),
            None => Ok(e),
        }
    }

    /// A declared function or static method as a method reference:
    /// `WorkGlobal::addOne`, `Scaler::triple`, where Kotlin's names the
    /// static method alone, which isn't a value.
    pub(crate) fn function_ref(&mut self, target: DeclId) -> R<Expr> {
        let p = self.p;
        let owner = p.decls.get(target).owner;
        let class = if super::is_type(p, owner) {
            self.class_name(owner)
        } else {
            self.owner_class(target)
                .unwrap_or_else(|| self.class.clone())
        };
        Ok(Expr::MethodRef(
            Box::new(Expr::name(class)),
            self.names.get(target).to_string(),
        ))
    }

    /// A call of a function value: its interface's method.
    pub(crate) fn call_value(&mut self, callee: NodeId, args: Kids) -> R<Expr> {
        let p = self.p;
        if let Node::Local { local } = p.nodes.get(callee)
            && self.group_of(local).is_some()
        {
            // A group's function, called as its method.
            let mut out = Vec::new();
            for &a in p.nodes.list(args) {
                out.push(self.expr(a)?);
            }
            return Ok(Expr::name(self.name(local)).call(out));
        }
        let (sam, f) = match self.declared_sam(callee)? {
            Some(sam) if !self.spilled.contains_key(&callee) => (sam, self.declared_expr(callee)?),
            _ => (self.sam(p.nodes.ty(callee))?, self.expr(callee)?),
        };
        let (slots, _) = self.fun_slots(p.nodes.ty(callee))?;
        let mut out = Vec::new();
        for (i, &a) in p.nodes.list(args).iter().enumerate() {
            let e = self.expr(a)?;
            out.push(match slots.get(i) {
                Some(Some(want)) => self.adapt_to(e, p.nodes.ty(a), want)?,
                _ => e,
            });
        }
        Ok(f.method(sam.method, out))
    }

    /// A function value given where `want`, a parameter's declared type,
    /// is wanted: in its declared interface ([`Self::adapt_to`]). One
    /// for a type parameter is a type argument ([`Self::expr`]).
    pub(crate) fn adapt(&mut self, e: Expr, have: TypeId, want: TypeId) -> R<Expr> {
        if !self.is_fun(have) {
            return Ok(e);
        }
        if temper_tmpl::analysis::fun_signature(self.p, want).is_none() {
            return Ok(e);
        }
        let want = self.probe(|t| t.sam(want))?;
        self.adapt_to(e, have, &want)
    }

    /// Arguments for a call of `callee`, each function value adapted to
    /// its parameter's declared interface.
    pub(crate) fn adapted_args(
        &mut self,
        callee: DeclId,
        args: &[NodeId],
        exprs: Vec<Expr>,
    ) -> R<Vec<Expr>> {
        let params = self
            .p
            .signature(callee)
            .map(|s| s.params.to_vec())
            .unwrap_or_default();
        let mut out = Vec::new();
        for (i, e) in exprs.into_iter().enumerate() {
            let have = args.get(i).map(|&a| self.p.nodes.ty(a));
            out.push(match (have, params.get(i)) {
                (Some(have), Some(&want)) => self.adapt(e, have, want)?,
                _ => e,
            });
        }
        Ok(out)
    }

    /// Whether a local is a cell: captured by a lambda and assigned.
    pub(crate) fn is_cell(&self, decl: DeclId) -> bool {
        self.whole.cells.contains(&decl)
    }

    /// Whether a cell is late ([`super::late_cells`]): of its type
    /// without null, and not set to null first.
    pub(crate) fn is_late(&self, decl: DeclId) -> bool {
        self.whole.late.contains(&decl)
    }

    /// A cell's local class's name: `CountCell` for `count`.
    pub(crate) fn cell_class(&self, decl: DeclId) -> String {
        let name = self.names.get(decl);
        let mut chars = name.chars();
        let first = chars.next().map(|c| c.to_ascii_uppercase());
        format!(
            "{}{}Cell",
            first.map(String::from).unwrap_or_default(),
            chars.as_str()
        )
    }

    /// A cell's declaration: `class CountCell { int value; }` and `final
    /// CountCell count = new CountCell();`, then its value if given. Its
    /// value is `@LateInit` where it's of a type that isn't primitive or
    /// nullable: it's set right after this, or later, as the local is,
    /// before it's read.
    pub(crate) fn declare_cell(&mut self, decl: DeclId, ty: String, out: &mut Vec<Stmt>) {
        let class = self.cell_class(decl);
        let ty = match super::classes::unset_is_null(&ty) {
            false => ty,
            true => {
                self.import("temper.core.LateInit");
                format!("@LateInit {ty}")
            }
        };
        out.push(Stmt::LocalClass {
            name: class.clone(),
            fields: vec![(ty, "value".into())],
        });
        out.push(Stmt::Local {
            ty: format!("final {class}"),
            name: self.names.get(decl).to_string(),
            value: Some(Expr::New(class, Vec::new())),
        });
    }
}

/// Whether a value has an `orelse` or a block's value in it, outside
/// function literals, which Java writes as statements.
fn has_statements(p: &temper_tmpl::Program, id: NodeId) -> bool {
    match p.nodes.get(id) {
        Node::OrElse { .. } | Node::BlockValue { .. } => true,
        Node::FunctionLiteral { .. } => false,
        _ => p.nodes.kids(id).iter().any(|&k| has_statements(p, k)),
    }
}

/// The name of every module's holder class of its synthesized
/// functional interfaces ([`Translator::synthesized`]): `Fns`, with `_`
/// after it while any declaration's name is that, as a user's class
/// `Fns` or another library's, or a host code file's (`Fns.java`), or a
/// part of a module's package, as a child module `Fns`'s is, which a
/// class of its name would clash with; so it hides nothing and nothing
/// hides it but a type parameter, which [`Translator::class_ref`] writes
/// it in full past. The program's own names never change for it.
pub(crate) fn holder_name(
    p: &temper_tmpl::Program,
    names: &temper_tmpl::naming::NameMap,
) -> String {
    let host = temper_tmpl::host::files(p, &[".java"]);
    let stem = |path: &str| {
        let name = path.rsplit('/').next().unwrap_or(path);
        name.strip_suffix(".java").unwrap_or(name).to_string()
    };
    let mut taken: Vec<String> = host.iter().map(|f| stem(&f.path)).collect();
    for module in &p.modules {
        let package = super::module_package(p, module.decl);
        taken.extend(package.split('.').map(str::to_string));
    }
    let mut name = "Fns".to_string();
    while names.has_name(&name) || taken.contains(&name) {
        name.push('_');
    }
    name
}
