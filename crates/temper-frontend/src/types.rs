//! Static types, interned: each [`TypeId`] stands for one [`TypeData`],
//! so comparing types is comparing ids.
//!
//! Only some types are known well enough to reject a value: the final
//! builtin types ([`Types::is_final`]: `Boolean`, `Int32`, `Int64`,
//! `Float64`, `String` and `Void`), `AnyValue`, null, function types, and
//! classes and interfaces, whose supertypes typing registers
//! ([`Types::set_class`]), type parameters, which are subtypes of their bounds
//! only, and generic types given arguments, as `List<Int>`, as far as their
//! arguments tell them apart (notes/typing.md, "Generic types"). Anything
//! else may have subtypes that typing doesn't know about yet, so a value is
//! never rejected for it ([`Types::is_subtype`] answers `None`).
//! [`UNKNOWN`] stands for a type not worked out, and never causes an error
//! either.

use crate::builtins::{CORE_ERRORS, ERROR_ROOT, TYPES};
use crate::scope::SymbolId;
use std::collections::HashMap;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TypeId(pub u32);

/// A type.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub enum TypeData {
    /// Not worked out: anything may be assigned to it or from it.
    Unknown,
    /// The type of what never completes, as `panic()` or `return`; a
    /// subtype of every type.
    Never,
    /// `Never<T>`, as a function that never returns declares its result:
    /// it never completes either, but stands for a `T`, so it's a subtype
    /// only of what `T` is a subtype of, and of `Never<U>` for each such
    /// `U` (core's docs), and translates to `T`. Made by
    /// [`Types::never_of`], so `T` is neither nullable nor a `Never`.
    NeverOf(TypeId),
    /// A builtin type, by its index in [`TYPES`]. `Int` is `Int32`.
    Builtin(u8),
    /// A class or interface without type parameters, by the symbol its
    /// declaration declares.
    Class(SymbolId),
    /// A type parameter, as `T` in `let f<T>(x: T)` or `class Box<T>`, by
    /// the symbol its declaration declares; its bound is in [`Types`].
    Param(SymbolId),
    /// A generic type given arguments, as `List<Int>` or `Box<String>`:
    /// `base` is a [`TypeData::Builtin`] or [`TypeData::Class`].
    Applied { base: TypeId, args: Vec<TypeId> },
    /// `T?`: a type or null. `T` isn't nullable itself. `Never?` is
    /// [`NULL`], null's type where one is needed: null has no type of its
    /// own, but takes the nullable type its place wants (notes/typing.md,
    /// "Null").
    Nullable(TypeId),
    /// `fn (A, B): R`. A parameter with a default is optional. `result`
    /// is a [`TypeData::Result`] if the function may fail, as `fn (A, B):
    /// R throws E`.
    Fn { params: Vec<Param>, result: TypeId },
    /// `T throws E`, a function's result where it may fail with an `E`
    /// (notes/typing.md, "Results"): `pass` is what a call gives when it
    /// doesn't. Only ever a [`TypeData::Fn`]'s result, so no value has
    /// one, and Temper code can't name one. Made by [`Types::result`], so
    /// `pass` isn't a result and `E` isn't a `Never`.
    Result { pass: TypeId, fail: TypeId },
    /// Errors of several libraries, what joins them: an `Error` that's
    /// one of these roots' errors, two or more, sorted, so a handler
    /// checks each root (notes/typing.md, "Joins of errors"). Its members
    /// are `Error`'s; no source can write one, nor may a function throw
    /// one, as it throws one type. Made by [`Types::join_errors`].
    Join(Vec<TypeId>),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Param {
    pub ty: TypeId,
    pub optional: bool,
}

pub const UNKNOWN: TypeId = TypeId(0);
pub const NEVER: TypeId = TypeId(1);
/// `Never?`, the nullable bottom: a subtype of every `T?`, and the type
/// typing gives a bare `null`, which has none of its own.
pub const NULL: TypeId = TypeId(2);
pub const VOID: TypeId = TypeId(3);
pub const BOOLEAN: TypeId = TypeId(4);
pub const INT32: TypeId = TypeId(5);
pub const INT64: TypeId = TypeId(6);
pub const FLOAT64: TypeId = TypeId(7);
pub const STRING: TypeId = TypeId(8);
pub const ANY_VALUE: TypeId = TypeId(9);
/// Core's root of declared error types ([`ERROR_ROOT`], `Error`),
/// which error classes and sealed error interfaces extend
/// (notes/typing.md, "Declared errors").
pub const ERROR: TypeId = TypeId(10);

/// The builtin types with fixed ids, from [`VOID`] to [`ERROR`].
const WELL_KNOWN: [&str; 8] = [
    "Void", "Boolean", "Int32", "Int64", "Float64", "String", "AnyValue", ERROR_ROOT,
];

/// What subtyping needs to know of a class or interface.
#[derive(Clone, Debug, Default)]
pub struct ClassInfo {
    /// Its supertypes, theirs and so on.
    pub ancestors: Vec<SymbolId>,
    /// The non-generic builtin types among them, as core's `Console`,
    /// which have no class symbol of their own.
    pub builtin_ancestors: Vec<TypeId>,
    /// Its type parameters, as `T` in `class Sub<T>`.
    pub formals: Vec<SymbolId>,
    /// The types it extends, as written, naming its type parameters, as
    /// `Sup<T>` in `class Sub<T> extends Sup<T>`; [`UNKNOWN`] where not
    /// worked out.
    pub supers: Vec<TypeId>,
    /// For a `@fun` interface, its `apply`'s signature, a function type
    /// naming its type parameters, as `fn (A): B` for `@fun interface
    /// Mapper<A, B>(a: A): B;`.
    pub fun_sig: Option<TypeId>,
}

/// The interner.
#[derive(Debug)]
pub struct Types {
    data: Vec<TypeData>,
    ids: HashMap<TypeData, TypeId>,
    classes: HashMap<SymbolId, ClassInfo>,
    /// Type parameters' bounds, [`UNKNOWN`] where not worked out.
    bounds: HashMap<SymbolId, TypeId>,
}

/// Builtin generic types and the generic types they extend, with the
/// same type arguments, as `class List<T> extends Listed<T>` in core; the
/// types that are `MapKey`s or `Equatable`s of themselves, as `class
/// String extends MapKey<String>`; and `StringIndex` and `NoStringIndex`,
/// which extend `StringIndexOption`; and `CoreError`, under the root. Each
/// extends one, as core declares (`core_capabilities.rs`'s
/// `builtin_supertypes_are_cores` checks); with core's own errors
/// ([`CORE_ERRORS`]) under `CoreError`, [`builtin_supertypes`].
const BUILTIN_SUPERTYPES: [(&str, &str); 18] = [
    ("Boolean", "Equatable"),
    ("Int64", "Equatable"),
    ("Float64", "Equatable"),
    ("Empty", "Equatable"),
    ("MapKey", "Equatable"),
    ("StringIndexOption", "Equatable"),
    ("List", "Listed"),
    ("ListBuilder", "Listed"),
    ("Map", "Mapped"),
    ("MapBuilder", "Mapped"),
    ("SafeGenerator", "Generator"),
    ("ValueResult", "GeneratorResult"),
    ("DoneResult", "GeneratorResult"),
    ("Int32", "MapKey"),
    ("String", "MapKey"),
    ("StringIndex", "StringIndexOption"),
    ("NoStringIndex", "StringIndexOption"),
    ("CoreError", ERROR_ROOT),
];

/// Each builtin type with the type it extends ([`BUILTIN_SUPERTYPES`]),
/// core's own errors ([`CORE_ERRORS`]) `CoreError`.
pub fn builtin_supertypes() -> impl Iterator<Item = (&'static str, &'static str)> {
    (BUILTIN_SUPERTYPES.into_iter()).chain(CORE_ERRORS.map(|e| (e, "CoreError")))
}

/// What builtin type `name` extends, then what that extends, and so on,
/// as `CoreError` and `Error` for `MissingKey`.
fn builtin_ancestors(name: &str) -> impl Iterator<Item = &'static str> {
    let up = |n: &str| {
        builtin_supertypes()
            .find(|&(sub, _)| sub == n)
            .map(|(_, sup)| sup)
    };
    std::iter::successors(up(name), move |&n| up(n))
}

/// The builtin generic type that builtin generic type `name` extends with
/// the same type arguments, as `Listed` for `List`, if any.
pub fn builtin_supertype(name: &str) -> Option<&'static str> {
    builtin_supertypes()
        .find(|&(sub, _)| sub == name && !WELL_KNOWN.contains(&sub))
        .map(|(_, sup)| sup)
}

/// Core's non-generic classes and interface beyond the final types:
/// `StringIndex` and `NoStringIndex` extend the sealed `StringIndexOption`,
/// core's own errors ([`CORE_ERRORS`]) the sealed `CoreError`, and
/// nothing else extends any of them, so each is a subtype of only itself
/// and what core says it extends ([`Types::is_subtype`]). `Type` is what
/// a type named as a value is.
const CORE_NOMINAL: [&str; 6] = [
    "CoreError",
    "NoStringIndex",
    "StringBuilder",
    "StringIndex",
    "StringIndexOption",
    "Type",
];

/// Builtin generic types that core declares as classes, which no class
/// extends.
const BUILTIN_GENERIC_CLASSES: [&str; 9] = [
    "List",
    "ListBuilder",
    "Map",
    "MapBuilder",
    "DoneResult",
    "Pair",
    "Promise",
    "PromiseBuilder",
    "ValueResult",
];

/// What a call's arguments bind its type parameters to, so far
/// ([`Types::unify`]).
#[derive(Clone, Debug)]
pub struct Solution {
    /// Each type parameter's solution, unknown where none.
    pub actuals: Vec<TypeId>,
    /// A type parameter bound to types whose join is none of them and
    /// goes above a type core marks `@mayDowncastTo(false)`, with two of
    /// those types ([`Types::joined_apart`]).
    pub clash: Option<(usize, TypeId, TypeId)>,
    /// Whether each was bound inside another type, as in `List<T>`, so a
    /// solution that differs isn't joined with it.
    nested: Vec<bool>,
    /// The whole types each was bound to, joined, whose final join
    /// decides a clash ([`Types::joined_apart`]).
    seen: Vec<Vec<TypeId>>,
}

impl Solution {
    /// No type parameter of `n` solved.
    pub fn new(n: usize) -> Self {
        Solution {
            actuals: vec![UNKNOWN; n],
            clash: None,
            nested: vec![false; n],
            seen: vec![Vec::new(); n],
        }
    }
}

/// How deep [`Types::is_subtype`] looks, through type parameters' bounds
/// and type arguments, before giving up.
const MAX_SUBTYPE_DEPTH: u32 = 16;

impl Default for Types {
    fn default() -> Types {
        Types::new()
    }
}

impl Types {
    pub fn new() -> Types {
        let mut types = Types {
            data: Vec::new(),
            ids: HashMap::new(),
            classes: HashMap::new(),
            bounds: HashMap::new(),
        };
        for data in [
            TypeData::Unknown,
            TypeData::Never,
            TypeData::Nullable(NEVER),
        ] {
            types.intern(data);
        }
        for name in WELL_KNOWN {
            let index = TYPES.iter().position(|&t| t == name).unwrap();
            types.intern(TypeData::Builtin(index as u8));
        }
        debug_assert_eq!(types.data.len() as u32, ERROR.0 + 1);
        types
    }

    pub fn intern(&mut self, data: TypeData) -> TypeId {
        if let Some(&id) = self.ids.get(&data) {
            return id;
        }
        let id = TypeId(self.data.len() as u32);
        self.data.push(data.clone());
        self.ids.insert(data, id);
        id
    }

    pub fn get(&self, id: TypeId) -> &TypeData {
        &self.data[id.0 as usize]
    }

    /// Tells what subtyping needs to know of a class or interface.
    pub fn set_class(&mut self, symbol: SymbolId, info: ClassInfo) {
        self.classes.insert(symbol, info);
    }

    /// What [`Types::set_class`] was told about a class.
    pub fn class_info(&self, symbol: SymbolId) -> Option<&ClassInfo> {
        self.classes.get(&symbol)
    }

    /// Whether [`Types::set_class`] has been told about a class.
    pub fn knows_class(&self, symbol: SymbolId) -> bool {
        self.classes.contains_key(&symbol)
    }

    /// A type parameter's type. Its bound is set by
    /// [`Types::set_bound`], unknown until then, however early the type is
    /// made.
    pub fn param(&mut self, symbol: SymbolId) -> TypeId {
        self.intern(TypeData::Param(symbol))
    }

    /// Sets a type parameter's bound: `AnyValue` if it has none. It may
    /// be another type parameter, as `T` in `<T, U extends T>`.
    pub fn set_bound(&mut self, symbol: SymbolId, bound: TypeId) {
        self.bounds.insert(symbol, bound);
    }

    /// A type parameter's bound, if set ([`Types::set_bound`]), as
    /// declared, maybe another type parameter.
    pub fn bound_of(&self, symbol: SymbolId) -> Option<TypeId> {
        self.bounds.get(&symbol).copied()
    }

    /// What a type is known to be a subtype of: a type parameter's bound,
    /// on through a bound that's another type parameter, as `Dog` for `U`
    /// in `<T extends Dog, U extends T>`, unknown for bounds that lead
    /// around in a circle; `Error` for a join of errors; or the type
    /// itself.
    pub fn upper(&self, t: TypeId) -> TypeId {
        let mut t = t;
        for _ in 0..=MAX_SUBTYPE_DEPTH {
            match self.get(t) {
                TypeData::Param(symbol) => t = self.bounds.get(symbol).copied().unwrap_or(UNKNOWN),
                TypeData::Join(_) => return ERROR,
                _ => return t,
            }
        }
        UNKNOWN
    }

    /// `t` with the type parameters `formals` unknown, as a generic
    /// function's signature is seen where its calls aren't solved.
    pub fn erase(&mut self, t: TypeId, formals: &[SymbolId]) -> TypeId {
        self.substitute(t, formals, &vec![UNKNOWN; formals.len()])
    }

    /// `t` with each of the type parameters `formals` replaced by the
    /// type at its index in `actuals`, as a generic call's solution gives
    /// them.
    pub fn substitute(&mut self, t: TypeId, formals: &[SymbolId], actuals: &[TypeId]) -> TypeId {
        if formals.is_empty() {
            return t;
        }
        match self.get(t).clone() {
            TypeData::Param(symbol) => match formals.iter().position(|&f| f == symbol) {
                Some(i) => actuals[i],
                None => t,
            },
            TypeData::Nullable(inner) => {
                let inner = self.substitute(inner, formals, actuals);
                self.nullable(inner)
            }
            TypeData::NeverOf(inner) => {
                let inner = self.substitute(inner, formals, actuals);
                self.never_of(inner)
            }
            TypeData::Applied { base, args } => {
                let args = (args.iter())
                    .map(|&a| self.substitute(a, formals, actuals))
                    .collect();
                self.intern(TypeData::Applied { base, args })
            }
            TypeData::Fn { params, result } => {
                let params = (params.iter())
                    .map(|p| Param {
                        ty: self.substitute(p.ty, formals, actuals),
                        optional: p.optional,
                    })
                    .collect();
                let result = self.substitute(result, formals, actuals);
                self.intern(TypeData::Fn { params, result })
            }
            TypeData::Result { pass, fail } => {
                let pass = self.substitute(pass, formals, actuals);
                let fail = self.substitute(fail, formals, actuals);
                self.result(pass, fail)
            }
            _ => t,
        }
    }

    /// Whether `t` mentions one of the type parameters `formals`.
    pub fn mentions(&self, t: TypeId, formals: &[SymbolId]) -> bool {
        match self.get(t) {
            TypeData::Param(symbol) => formals.contains(symbol),
            TypeData::Nullable(inner) | TypeData::NeverOf(inner) => self.mentions(*inner, formals),
            TypeData::Applied { args, .. } => args.iter().any(|&a| self.mentions(a, formals)),
            TypeData::Fn { params, result } => {
                params.iter().any(|p| self.mentions(p.ty, formals))
                    || self.mentions(*result, formals)
            }
            TypeData::Result { pass, fail } => {
                self.mentions(*pass, formals) || self.mentions(*fail, formals)
            }
            _ => false,
        }
    }

    /// Solves the type parameters `formals` from a value of type `actual`
    /// passed where a `pattern` is wanted, part by part: `T` from `Int32`,
    /// `List<T>` from `List<Int32>`, or from a subtype as it sees that
    /// supertype ([`Types::supertype_as`]), as `ListBuilder<Int32>` or a
    /// `Sub<Int32>` for `class Sub<T> extends Sup<T>` where a `Sup<T>` is
    /// wanted, `T?` from `Int32?` or `Int32`, and function types'
    /// parameters and results, with a `@fun` interface's type as the
    /// function type it stands for, unless both are of one interface.
    /// Each solution goes into `solution`'s actuals at the formal's index.
    /// Where the pattern's whole type is the formal (`T` or `T?`), it's
    /// joined with what's there as Kotlin Temper's solver joins them
    /// ([`Types::join_or_any`]): `Dog?` for `Dog` and `Dog?` or null,
    /// `Animal` for `Dog` and `Cat`, `AnyValue` for `Int32` and `String`.
    /// Where the join of all of them, in any order, is none of them and
    /// goes above a type core marks `@mayDowncastTo(false)`
    /// ([`Types::joined_apart`]), as that `AnyValue` does, whose values
    /// may not be told apart once joined, the first such formal goes into
    /// the clash with two of its types. Inside
    /// another type, as `List<T>` or `fn (): T`, where type parameters are
    /// invariant, a solution isn't joined: the first stays, against whole
    /// ones before or after it too, so the other arguments don't fit it,
    /// whatever their order.
    /// Only fully known types are solutions, and not `Never` or `Void`;
    /// null alone solves as null, which callers drop; a nullable type is
    /// one for a bare `T`, as for Kotlin Temper, whose bound check takes
    /// it as fitting only `AnyValue`. A
    /// `Never<A>` passed where no `Never` is wanted solves as its `A`, as
    /// Kotlin's reconciliation unpacks it. Results solve part by part, and
    /// a result where no result is wanted as its pass type.
    pub fn unify(
        &mut self,
        pattern: TypeId,
        actual: TypeId,
        formals: &[SymbolId],
        solution: &mut Solution,
    ) {
        self.unify_at(pattern, actual, formals, solution, true, false);
    }

    /// [`Types::unify`] for a generic call's argument, where `failing`
    /// marks the call's error parameters (RFC 164): each is the join of
    /// what the arguments give it ([`Types::join_errors`]), as `E` is
    /// `AppError` for `both(find, check)` whose callbacks fail with
    /// `Missing` and `Bad`, never a clash.
    pub fn unify_arg(
        &mut self,
        pattern: TypeId,
        actual: TypeId,
        formals: &[SymbolId],
        solution: &mut Solution,
        failing: &[bool],
    ) {
        let before = solution.actuals.clone();
        for (k, _) in failing.iter().enumerate().filter(|(_, f)| **f) {
            solution.actuals[k] = UNKNOWN;
        }
        self.unify(pattern, actual, formals, solution);
        for (k, _) in failing.iter().enumerate().filter(|(_, f)| **f) {
            solution.actuals[k] = match (before[k], solution.actuals[k]) {
                (UNKNOWN, given) | (given, UNKNOWN) => given,
                (so_far, given) => self.join_errors(so_far, given),
            };
        }
    }

    /// Judges the `i`th type parameter's whole bindings, joined as
    /// `joined`, on that join of them all, whatever their order
    /// ([`Types::joined_apart`]); the clash kept is the first type
    /// parameter's to clash.
    fn judge_join(&mut self, i: usize, joined: TypeId, solution: &mut Solution) {
        let seen = solution.seen[i].clone();
        match self.joined_apart(&seen, joined) {
            Some((a, b)) if solution.clash.is_none_or(|(k, ..)| k == i) => {
                solution.clash = Some((i, a, b));
            }
            Some(_) => {}
            None => solution.clash = solution.clash.filter(|&(k, ..)| k != i),
        }
    }

    /// [`Types::unify`] for a list literal's type, `actual`, whose element
    /// type is as a whole type, as the literal is typed as it's wanted:
    /// `[new Dog()]` and `[new Cat()]` where `List<T>`s are wanted bind
    /// `T` to `Animal`.
    pub fn unify_list_literal(
        &mut self,
        pattern: TypeId,
        actual: TypeId,
        formals: &[SymbolId],
        solution: &mut Solution,
    ) {
        self.unify_at(pattern, actual, formals, solution, true, true);
    }

    /// [`Types::unify`] at a part of the pattern that's the whole of it,
    /// or of a list literal's elements (`whole`), or one inside another
    /// type; `literal` while `actual` is a list literal's type.
    fn unify_at(
        &mut self,
        pattern: TypeId,
        actual: TypeId,
        formals: &[SymbolId],
        solution: &mut Solution,
        whole: bool,
        literal: bool,
    ) {
        use TypeData::*;
        match (self.get(pattern).clone(), self.get(actual).clone()) {
            (NeverOf(p), NeverOf(a)) => self.unify_at(p, a, formals, solution, whole, literal),
            // An error parameter's "can't fail" ([`Types::no_error`])
            // solves nothing, as one left unsolved is that anyway.
            (_, NeverOf(ERROR)) => {}
            (_, NeverOf(a)) => self.unify_at(pattern, a, formals, solution, whole, literal),
            // Results solve part by part; only a result's pass type solves
            // a pattern that isn't one, so no type parameter but an error
            // type's stands for a result or its error.
            (Result { pass: p, fail: e }, Result { pass: a, fail: f }) => {
                self.unify_at(p, a, formals, solution, whole, literal);
                self.unify_at(e, f, formals, solution, whole, literal);
            }
            (Result { pass: p, .. }, _) => {
                self.unify_at(p, actual, formals, solution, whole, literal)
            }
            (_, Result { pass: a, .. }) => {
                self.unify_at(pattern, a, formals, solution, whole, literal)
            }
            (Param(symbol), _) => {
                let Some(i) = formals.iter().position(|&f| f == symbol) else {
                    return;
                };
                if matches!(self.get(actual), Never) || actual == VOID || !self.is_known(actual) {
                    return;
                }
                let solved = solution.actuals[i];
                if whole {
                    solution.seen[i].push(actual);
                }
                if solved == UNKNOWN {
                    solution.actuals[i] = actual;
                    solution.nested[i] = !whole;
                } else if solved == actual || solution.nested[i] {
                    solution.nested[i] |= !whole;
                    if whole && !solution.nested[i] {
                        self.judge_join(i, solved, solution);
                    }
                } else if !whole {
                    // The first binding inside another type pins it, and
                    // whole ones before it are checked against it.
                    solution.actuals[i] = actual;
                    solution.nested[i] = true;
                    solution.clash = solution.clash.filter(|&(k, ..)| k != i);
                } else {
                    let joined = self.join_or_any(solved, actual);
                    self.judge_join(i, joined, solution);
                    solution.actuals[i] = joined;
                }
            }
            (Nullable(p), Nullable(a)) => self.unify_at(p, a, formals, solution, whole, literal),
            (Nullable(p), _) => self.unify_at(p, actual, formals, solution, whole, literal),
            _ if self.base(pattern) != self.base(actual) && self.is_fun_pair(pattern, actual) => {
                if let (Some(p), Some(a)) = (self.as_fn(pattern), self.as_fn(actual)) {
                    self.unify_at(p, a, formals, solution, false, false);
                }
            }
            (Applied { base, args: x }, _) => {
                let Some(seen) = self.supertype_as(actual, base) else {
                    return;
                };
                let y = self.args(seen).to_vec();
                if x.len() == y.len() {
                    for (&x, &y) in x.iter().zip(&y) {
                        self.unify_at(x, y, formals, solution, literal, false);
                    }
                }
            }
            (
                Fn {
                    params: x,
                    result: p,
                },
                Fn {
                    params: y,
                    result: a,
                },
            ) if x.len() == y.len() => {
                for (x, y) in x.iter().zip(&y) {
                    self.unify_at(x.ty, y.ty, formals, solution, false, false);
                }
                self.unify_at(p, a, formals, solution, false, false);
            }
            _ => {}
        }
    }

    /// `t` as the generic type `wanted`'s base sees it, if that's one of
    /// its supertypes ([`Types::supertype_as`]), as `Listed<T>` for a
    /// `List<T>` where a `Listed<String>` is wanted; else `t`.
    pub fn as_supertype(&mut self, t: TypeId, wanted: TypeId) -> TypeId {
        match self.get(wanted) {
            TypeData::Applied { base, .. } => self.supertype_as(t, *base).unwrap_or(t),
            _ => t,
        }
    }

    /// `t` as its supertype with base `base` sees it, with `t`'s type
    /// arguments put in for its class's type parameters, if `t` is known to
    /// have one: `t` itself if `base` is its base; `Sup<Int32>` for a
    /// `Sub<Int32>`, `class Sub<T> extends Sup<T>`, and for a `Sub4`,
    /// `class Sub4 extends Sup<Int>`; `Listed<Int32>` for a `List<Int32>`;
    /// and `MapKey<String>` for a `String`. Of several ways up, the first,
    /// depth-first in `extends` order.
    pub fn supertype_as(&mut self, t: TypeId, base: TypeId) -> Option<TypeId> {
        self.supertype_at(t, base, 0)
    }

    fn supertype_at(&mut self, t: TypeId, base: TypeId, depth: u32) -> Option<TypeId> {
        let own = self.base(t);
        if own == base {
            return Some(t);
        }
        if depth > MAX_SUBTYPE_DEPTH {
            return None;
        }
        match *self.get(own) {
            TypeData::Builtin(i) => {
                // `String` is a `MapKey<String>`, and so an
                // `Equatable<String>`; `List<T>`, a `Listed<T>`;
                // `StringIndex`, a `StringIndexOption`; and `MissingKey`,
                // a `CoreError`, and so an `Error`, neither generic.
                let up = builtin_supertypes()
                    .find(|&(sub, _)| sub == TYPES[i as usize])
                    .map(|(_, up)| up)?;
                let index = TYPES.iter().position(|&n| n == up)?;
                let up = self.builtin(index as u8);
                let sup = match (
                    self.is_core_nominal(up) || up == ERROR,
                    self.args(t).is_empty(),
                ) {
                    (true, _) => up,
                    (false, true) => self.intern(TypeData::Applied {
                        base: up,
                        args: vec![t],
                    }),
                    (false, false) => {
                        let args = self.args(t).to_vec();
                        self.intern(TypeData::Applied { base: up, args })
                    }
                };
                match up == base {
                    true => Some(sup),
                    false => self.supertype_at(sup, base, depth + 1),
                }
            }
            TypeData::Class(symbol) => {
                let info = self.classes.get(&symbol)?;
                let (formals, supers) = (info.formals.clone(), info.supers.clone());
                let args = self.args(t).to_vec();
                if args.len() != formals.len() {
                    return None;
                }
                (supers.into_iter()).find_map(|sup| {
                    let sup = self.substitute(sup, &formals, &args);
                    self.supertype_at(sup, base, depth + 1)
                })
            }
            _ => None,
        }
    }

    /// Whether a type mentions a type parameter or type arguments.
    pub fn is_generic(&self, t: TypeId) -> bool {
        match self.get(t) {
            TypeData::Param(_) | TypeData::Applied { .. } => true,
            TypeData::Nullable(t) | TypeData::NeverOf(t) => self.is_generic(*t),
            TypeData::Fn { params, result } => {
                params.iter().any(|p| self.is_generic(p.ty)) || self.is_generic(*result)
            }
            TypeData::Result { pass, fail } => self.is_generic(*pass) || self.is_generic(*fail),
            _ => false,
        }
    }

    /// A builtin type's name, if `t` is one.
    pub fn builtin_name(&self, t: TypeId) -> Option<&'static str> {
        match self.get(t) {
            TypeData::Builtin(i) => Some(TYPES[*i as usize]),
            _ => None,
        }
    }

    /// Whether `t`, or a generic type's base, is a builtin class, which no
    /// class extends: a final builtin type or one of core's generic
    /// classes, as `List`.
    pub fn is_builtin_class(&self, t: TypeId) -> bool {
        let base = self.base(t);
        self.is_final(base)
            || (self.builtin_name(base)).is_some_and(|n| BUILTIN_GENERIC_CLASSES.contains(&n))
    }

    /// Whether core marks `t`, or a generic type's base,
    /// `@mayDowncastTo(false)`, as it does the final builtin types other
    /// than `Void`, and `List`, `Map` and their builders
    /// ([`crate::typing::core_shape`]).
    pub fn no_downcast(&self, t: TypeId) -> bool {
        (self.builtin_name(self.base(t)))
            .and_then(crate::typing::core_shape)
            .is_some_and(|shape| shape.may_downcast == Some(false))
    }

    /// A generic type's base, as `List` for `List<Int>`, or `t` itself.
    pub fn base(&self, t: TypeId) -> TypeId {
        match self.get(t) {
            TypeData::Applied { base, .. } => *base,
            _ => t,
        }
    }

    /// A generic type's arguments, none for another type.
    pub fn args(&self, t: TypeId) -> &[TypeId] {
        match self.get(t) {
            TypeData::Applied { args, .. } => args,
            _ => &[],
        }
    }

    /// A builtin type by its index in [`TYPES`].
    pub fn builtin(&mut self, index: u8) -> TypeId {
        match TYPES[index as usize] {
            "Int" => INT32,
            "Never" => NEVER,
            _ => self.intern(TypeData::Builtin(index)),
        }
    }

    /// Core's `BrokenPromise`, what `await` of a broken promise throws.
    pub fn broken_promise(&mut self) -> TypeId {
        let index = TYPES.iter().position(|&t| t == "BrokenPromise").unwrap();
        self.builtin(index as u8)
    }

    /// `List<t>`.
    pub fn list_of(&mut self, t: TypeId) -> TypeId {
        let list = TYPES.iter().position(|&t| t == "List").unwrap();
        let base = self.builtin(list as u8);
        self.intern(TypeData::Applied {
            base,
            args: vec![t],
        })
    }

    /// `Never<t>` ([`TypeData::NeverOf`]), as Kotlin Temper normalizes
    /// it: `Never<T?>` is `Never<T>?`, `Never<Never<T>>` is `Never<T>`,
    /// and `Never<…>` of what never completes, that.
    pub fn never_of(&mut self, t: TypeId) -> TypeId {
        match *self.get(t) {
            TypeData::Never | TypeData::NeverOf(_) => t,
            TypeData::Nullable(inner) => {
                let never = self.never_of(inner);
                self.nullable(never)
            }
            _ => self.intern(TypeData::NeverOf(t)),
        }
    }

    /// `pass throws fail` ([`TypeData::Result`]), or just `pass` where
    /// `fail` is a `Never`, which can't happen: `fn (): T throws
    /// Never<Error>` is `fn (): T`. `pass` mustn't be a result.
    pub fn result(&mut self, pass: TypeId, fail: TypeId) -> TypeId {
        debug_assert!(self.fail(pass).is_none(), "a result of a result");
        match self.get(fail) {
            TypeData::Never | TypeData::NeverOf(_) => pass,
            _ => self.intern(TypeData::Result { pass, fail }),
        }
    }

    /// What a call gives, for a function whose result is `t`: a result's
    /// pass type, or `t` itself. Every reader of a function's result
    /// unwraps it so, as no value has a result type.
    pub fn pass(&self, t: TypeId) -> TypeId {
        match *self.get(t) {
            TypeData::Result { pass, .. } => pass,
            _ => t,
        }
    }

    /// A result that fails as `result` does, if it does, but passes
    /// `pass`, as a constructor's call gives its class.
    pub fn with_pass(&mut self, result: TypeId, pass: TypeId) -> TypeId {
        match self.fail(result) {
            Some(fail) => self.result(pass, fail),
            None => pass,
        }
    }

    /// What a call of a function of type `t` gives: its result's pass
    /// type ([`Types::pass`]); unknown if `t` isn't a function type.
    pub fn call_pass(&self, t: TypeId) -> TypeId {
        match *self.get(t) {
            TypeData::Fn { result, .. } => self.pass(result),
            _ => UNKNOWN,
        }
    }

    /// One type for what two places may fail with: unknown if either is,
    /// else their join; for errors of several libraries, the set of
    /// their roots ([`TypeData::Join`]); or the root, `Error`, where one
    /// has no root, as an error parameter.
    pub fn join_errors(&mut self, a: TypeId, b: TypeId) -> TypeId {
        match (a, b) {
            (UNKNOWN, _) | (_, UNKNOWN) => UNKNOWN,
            _ => match self.join(a, b) {
                UNKNOWN | ERROR => {
                    let (Some(mut roots), Some(more)) = (self.roots(a), self.roots(b)) else {
                        return ERROR;
                    };
                    roots.extend(more);
                    roots.sort_by_key(|r| r.0);
                    roots.dedup();
                    self.intern(TypeData::Join(roots))
                }
                t => t,
            },
        }
    }

    /// The roots an error type, or a join of them, is under: those right
    /// under `Error`, as `CoreError` for `MissingKey`; `None` for `Error`
    /// itself or what isn't an error type.
    fn roots(&mut self, t: TypeId) -> Option<Vec<TypeId>> {
        let under_root = |name: &str| builtin_ancestors(name).next() == Some(ERROR_ROOT);
        match self.get(t).clone() {
            TypeData::Join(roots) => Some(roots),
            TypeData::Builtin(i) => {
                let name = TYPES[i as usize];
                let root = std::iter::once(name)
                    .chain(builtin_ancestors(name))
                    .find(|&n| under_root(n))?;
                let index = TYPES.iter().position(|&n| n == root)?;
                Some(vec![self.builtin(index as u8)])
            }
            _ => {
                let is_root = |c: &TypeId| match self.get(*c) {
                    TypeData::Class(s) => {
                        (self.classes.get(s)).is_some_and(|i| i.supers.contains(&ERROR))
                    }
                    _ => false,
                };
                let root = self.bases_above(t).into_iter().find(is_root)?;
                Some(vec![root])
            }
        }
    }

    /// What an error parameter is where nothing it's solved from may
    /// fail: `Never<Error>`, which [`Types::result`] drops.
    pub fn no_error(&mut self) -> TypeId {
        self.never_of(ERROR)
    }

    /// Whether class or interface `symbol` extends the error root
    /// ([`ERROR`]), itself or through what it extends: an error class or
    /// error interface (notes/typing.md, "Declared errors").
    pub fn is_error_class(&self, symbol: SymbolId) -> bool {
        let extends_root =
            |s: &SymbolId| (self.classes.get(s)).is_some_and(|i| i.supers.contains(&ERROR));
        extends_root(&symbol)
            || (self.classes.get(&symbol)).is_some_and(|i| i.ancestors.iter().any(extends_root))
    }

    /// Whether `t` is a declared error type, one a function may throw:
    /// a non-generic class's or interface's that extends the root, not
    /// the root itself.
    pub fn is_error(&self, t: TypeId) -> bool {
        match *self.get(t) {
            TypeData::Class(symbol) => self.is_error_class(symbol),
            TypeData::Builtin(i) => builtin_ancestors(TYPES[i as usize]).any(|a| a == ERROR_ROOT),
            _ => false,
        }
    }

    /// Whether one of the type parameters `formals` is what something in
    /// `t` may fail with, an error parameter, as `E` in `fn (T): R throws
    /// E`, or in a `@fun` interface's type that stands for one.
    pub fn fails_with(&mut self, t: TypeId, formals: &[SymbolId]) -> bool {
        match self.get(t).clone() {
            TypeData::Result { pass, fail } => {
                self.mentions(fail, formals) || self.fails_with(pass, formals)
            }
            TypeData::Nullable(inner) | TypeData::NeverOf(inner) => self.fails_with(inner, formals),
            TypeData::Fn { params, result } => {
                params.iter().any(|p| self.fails_with(p.ty, formals))
                    || self.fails_with(result, formals)
            }
            TypeData::Applied { args, .. } => match self.as_fn(t) {
                Some(f) if f != t => self.fails_with(f, formals),
                _ => args.iter().any(|&a| self.fails_with(a, formals)),
            },
            _ => false,
        }
    }

    /// What a function whose result is `t` may fail with, if anything.
    pub fn fail(&self, t: TypeId) -> Option<TypeId> {
        match *self.get(t) {
            TypeData::Result { fail, .. } => Some(fail),
            _ => None,
        }
    }

    /// Builtin type `base` given `args`, as `List<Int32>`, or `Never<T>`
    /// ([`Types::never_of`]); unknown for one that takes no arguments, as
    /// `AnyValue` or a final type, or for `Never` given more than one.
    pub fn apply_builtin(&mut self, base: TypeId, args: Vec<TypeId>) -> TypeId {
        match (base, &args[..]) {
            (NEVER, &[t]) => self.never_of(t),
            (NEVER | ANY_VALUE, _) => UNKNOWN,
            _ if self.is_final(base) => UNKNOWN,
            _ => self.intern(TypeData::Applied { base, args }),
        }
    }

    /// Whether a value of type `t` is used as Kotlin Temper uses `Void`'s:
    /// `Void`, or `Never<Void>`, which stands for it.
    pub fn is_void_like(&self, t: TypeId) -> bool {
        t == VOID || *self.get(t) == TypeData::NeverOf(VOID)
    }

    /// `t?`.
    pub fn nullable(&mut self, t: TypeId) -> TypeId {
        match self.get(t) {
            TypeData::Unknown | TypeData::Nullable(_) => t,
            _ => self.intern(TypeData::Nullable(t)),
        }
    }

    /// The type of a value that may come from either of two branches: for
    /// two classes or interfaces, the one supertype of both that's below
    /// every other, as Kotlin Temper's least upper bound finds it (`E`
    /// for an `A` and a `B` that both extend `E`), the same for both in
    /// its type arguments; else unknown.
    pub fn join(&mut self, a: TypeId, b: TypeId) -> TypeId {
        match (self.get(a).clone(), self.get(b).clone()) {
            _ if a == b => a,
            (TypeData::Unknown, _) | (_, TypeData::Unknown) => UNKNOWN,
            (TypeData::Never, _) => b,
            (_, TypeData::Never) => a,
            // As Kotlin's least upper bound unpacks a `Never<T>` beside
            // another type: `Int32` for an `Int32` and a `Never<Int32>`.
            (TypeData::NeverOf(x), TypeData::NeverOf(y)) => match self.join(x, y) {
                UNKNOWN => UNKNOWN,
                t => self.never_of(t),
            },
            (TypeData::NeverOf(x), _) => self.join(x, b),
            (_, TypeData::NeverOf(y)) => self.join(a, y),
            (TypeData::Nullable(x), _) if x == b => a,
            (_, TypeData::Nullable(x)) if x == a => b,
            (TypeData::Nullable(x), _) => match self.join(x, b) {
                UNKNOWN => UNKNOWN,
                t => self.nullable(t),
            },
            (_, TypeData::Nullable(y)) => match self.join(a, y) {
                UNKNOWN => UNKNOWN,
                t => self.nullable(t),
            },
            // A join of errors is an `Error` beside what isn't under it.
            (TypeData::Join(_), _) | (_, TypeData::Join(_)) => {
                if self.is_subtype(a, b) == Some(true) {
                    b
                } else if self.is_subtype(b, a) == Some(true) {
                    a
                } else {
                    let (x, y) = (self.upper(a), self.upper(b));
                    self.join(x, y)
                }
            }
            _ => self.common_supertype(a, b).unwrap_or(UNKNOWN),
        }
    }

    /// [`Types::join`], or where that finds no common type, `AnyValue`,
    /// nullable if either is, as Kotlin Temper's least upper bound gives
    /// for `Int32` and `String`.
    pub fn join_or_any(&mut self, a: TypeId, b: TypeId) -> TypeId {
        match self.join(a, b) {
            UNKNOWN
                if [a, b]
                    .iter()
                    .any(|&t| matches!(self.get(t), TypeData::Nullable(_))) =>
            {
                self.nullable(ANY_VALUE)
            }
            UNKNOWN => ANY_VALUE,
            t => t,
        }
    }

    /// Whether types whose join ([`Types::join_or_any`]) is `joined`
    /// can't be told apart once joined, judged on that final join alone,
    /// so in any order, nullability aside: the join is none of them, and
    /// core marks one that isn't it `@mayDowncastTo(false)`, as `AnyValue`
    /// for `Int32` and `String`. A join that's one of them loses nothing,
    /// as `AnyValue` for `Int32`, `String`, and `AnyValue`, or
    /// `Listed<Int32>` for a `List<Int32>` and a `Listed<Int32>`. If so,
    /// two of them to say so with, in their order: that one, and the
    /// first it joins with above both, else the first other one.
    pub fn joined_apart(&mut self, types: &[TypeId], joined: TypeId) -> Option<(TypeId, TypeId)> {
        let inner = |t| match *self.get(t) {
            TypeData::Nullable(inner) | TypeData::NeverOf(inner) => inner,
            _ => t,
        };
        let j = inner(joined);
        let (shown, types): (Vec<TypeId>, Vec<TypeId>) = (types.iter())
            .map(|&t| (t, inner(t)))
            .filter(|&(_, t)| !matches!(t, NULL | NEVER))
            .unzip();
        if types.contains(&j) {
            return None;
        }
        let c = types.iter().position(|&t| t != j && self.no_downcast(t))?;
        let others = || (0..types.len()).filter(|&o| types[o] != types[c]);
        let above = others().find(|&o| {
            let both = self.join_or_any(types[c], types[o]);
            both != types[c] && both != types[o]
        });
        let o = above.or_else(|| others().next())?;
        Some((shown[c.min(o)], shown[c.max(o)]))
    }

    /// The least common supertype of two class, interface, or builtin
    /// types, if there's exactly one ([`Types::join`]).
    fn common_supertype(&mut self, a: TypeId, b: TypeId) -> Option<TypeId> {
        let (above_a, above_b) = (self.bases_above(a), self.bases_above(b));
        let common: Vec<TypeId> = (above_a.iter().copied())
            .filter(|t| above_b.contains(t))
            .collect();
        // Those no other common one is below.
        let least: Vec<TypeId> = (common.iter().copied())
            .filter(|&c| (common.iter()).all(|&d| d == c || !self.bases_above(d).contains(&c)))
            .collect();
        let [base] = least[..] else {
            return None;
        };
        let (x, y) = (self.supertype_as(a, base)?, self.supertype_as(b, base)?);
        (x == y).then_some(x)
    }

    /// The bases of a type and of all its supertypes: its class and those
    /// it extends, or a builtin type and the one it extends.
    fn bases_above(&self, t: TypeId) -> Vec<TypeId> {
        let base = self.base(t);
        let mut out = vec![base];
        match self.get(base) {
            TypeData::Class(symbol) => {
                for ancestor in self.classes.get(symbol).map_or(&[][..], |i| &i.ancestors) {
                    if let Some(&id) = self.ids.get(&TypeData::Class(*ancestor)) {
                        out.push(id);
                    }
                }
                if self.is_error_class(*symbol) {
                    out.push(ERROR);
                }
            }
            TypeData::Builtin(i) => {
                for sup in builtin_ancestors(TYPES[*i as usize]) {
                    let index = TYPES.iter().position(|&n| n == sup);
                    if let Some(&id) = index.and_then(|i| self.ids.get(&TypeData::Builtin(i as u8)))
                    {
                        out.push(id);
                    }
                }
            }
            _ => return Vec::new(),
        }
        out
    }

    /// A final builtin type, which no other type extends.
    pub fn is_final(&self, t: TypeId) -> bool {
        (VOID.0..=STRING.0).contains(&t.0)
    }

    /// Whether every part of a type is worked out.
    pub fn is_known(&self, t: TypeId) -> bool {
        match self.get(t) {
            TypeData::Unknown => false,
            TypeData::Nullable(t) | TypeData::NeverOf(t) => self.is_known(*t),
            TypeData::Applied { base, args } => {
                self.is_known(*base) && args.iter().all(|&a| self.is_known(a))
            }
            TypeData::Fn { params, result } => {
                params.iter().all(|p| self.is_known(p.ty)) && self.is_known(*result)
            }
            TypeData::Result { pass, fail } => self.is_known(*pass) && self.is_known(*fail),
            _ => true,
        }
    }

    /// Whether a type argument `actual` fits a type parameter's bound
    /// `wanted`, a bound naming type parameters given theirs: as a type,
    /// not a value, so `AnyValue`, though a value of it may hold any
    /// other, fits `AnyValue` alone, and `MapKey<String>` doesn't fit
    /// `MapKey<MapKey<String>>`; but, as Kotlin Temper's check does, a
    /// nullable type fits `AnyValue`. What isn't known fits.
    pub fn fits_bound(&mut self, actual: TypeId, wanted: TypeId) -> bool {
        let actual = match *self.get(actual) {
            TypeData::Nullable(inner) if wanted == ANY_VALUE => inner,
            _ => actual,
        };
        if !self.is_known(wanted) {
            return true;
        }
        if actual == ANY_VALUE {
            return wanted == ANY_VALUE;
        }
        self.is_subtype(actual, wanted) != Some(false)
    }

    /// Whether a value of type `s` may be used as a `t`, if that's known.
    /// One generic type given arguments is another's only if, as its
    /// supertype with the other's base sees it, they're the same, as type
    /// parameters are invariant (notes/typing.md, "Generic types"); one
    /// function type is another only if they're the same, but is reported
    /// as not only where Kotlin Temper's variance rejects it too
    /// ([`Types::fn_subtype`]). A `Never<A>` is a `Never<B>` where an `A`
    /// is a `B`, by its own rule. A type parameter is a subtype of its
    /// bound. A class or interface is a subtype of what it extends, and
    /// nothing else, even if a value of an interface may be of a class that
    /// extends another type too: an `is` check narrows it to that. A
    /// function is a `@fun` interface's value, and such a value a function,
    /// where the function types they are fit, but no other `@fun`
    /// interface's value ([`Types::fun_subtype`]); a function is no other
    /// class's or interface's value, nor theirs a function. An `AnyValue`
    /// is no narrower type, though it may hold one.
    pub fn is_subtype(&mut self, s: TypeId, t: TypeId) -> Option<bool> {
        self.subtype(s, t, 0)
    }

    fn subtype(&mut self, s: TypeId, t: TypeId, depth: u32) -> Option<bool> {
        use TypeData::*;
        if depth > MAX_SUBTYPE_DEPTH {
            return None;
        }
        let depth = depth + 1;
        match (self.get(s).clone(), self.get(t).clone()) {
            _ if s == t => Some(true),
            (Unknown, _) | (_, Unknown) => None,
            (Never, _) => Some(true),
            // The one rule for results: a function that may fail with an
            // `E` may give whatever its pass type takes, and a result is
            // only another result with parts that are.
            (Result { pass: a, fail: e }, Result { pass: b, fail: f }) => {
                both(self.subtype(a, b, depth), self.subtype(e, f, depth))
            }
            (Result { .. }, _) => Some(false),
            (_, Result { pass: b, .. }) => self.subtype(s, b, depth),
            // No value is a `Void`, so it's no other type, not even an
            // `AnyValue` (t854).
            _ if s == VOID => Some(false),
            // Only null, and what never completes, is a `Never?`.
            _ if t == NULL => match self.get(s) {
                Nullable(_) => Some(false),
                NeverOf(a) => self.subtype(*a, t, depth),
                Param(_) => self.param_subtype(s, t, depth),
                _ => (self.is_definite(s)
                    || self.is_class_like(s)
                    || self.is_core_nominal(s)
                    || s == ANY_VALUE
                    || s == ERROR)
                    .then_some(false),
            },
            // Null is every nullable type's value.
            (_, Nullable(_)) if s == NULL => Some(true),
            (Nullable(a), Nullable(b)) => self.subtype(a, b, depth),
            (_, Nullable(b)) => self.subtype(s, b, depth),
            // `Never<A>` is what an `A` is, and is a `Never<B>` if `A` is a
            // `B`: it has no values, so nothing can go wrong, and a backend
            // without a bottom type upcasts its `A` to its `B`. This is
            // `Never`'s own rule, not variance. Nothing else is a
            // `Never<B>` but what never completes.
            (NeverOf(a), NeverOf(b)) => self.subtype(a, b, depth),
            (NeverOf(a), _) => self.subtype(a, t, depth),
            (_, NeverOf(_)) => Some(false),
            // A join of errors is an `Error`, and what's under its roots
            // is one of it.
            (Join(a), Join(b)) => Some(a.iter().all(|r| b.contains(r))),
            (Join(_), _) => self.subtype(ERROR, t, depth),
            (_, Join(roots)) => {
                Some((self.roots(s)).is_some_and(|r| r.iter().all(|x| roots.contains(x))))
            }
            // Unless its bound is nullable, `T` isn't.
            (Nullable(_), Param(_)) if self.subtype(NULL, self.upper(t), depth) != Some(false) => {
                None
            }
            (Nullable(_), _) => (self.is_definite(t)
                || self.is_class_like(t)
                || self.is_core_nominal(t)
                || t == ANY_VALUE
                || t == ERROR)
                .then_some(false),
            // A type parameter is a subtype of its bound only, and nothing
            // but itself and `Never` is a subtype of it.
            (Param(_), _) => self.param_subtype(s, t, depth),
            (_, Param(_)) => Some(false),
            _ if t == ANY_VALUE => (s != VOID
                && (self.is_definite(s) || self.is_class_like(s) || s == ERROR))
                .then_some(true),
            // The error root is what extends it, and no builtin type,
            // nor anything but `AnyValue` the root itself.
            _ if t == ERROR => match (self.supertype_as(s, ERROR), self.get(s).clone()) {
                (Some(_), _) => Some(true),
                (None, Class(a)) => self.supers_known(a, 0).then_some(false),
                (None, Applied { base, .. }) => match *self.get(base) {
                    Class(a) => self.supers_known(a, 0).then_some(false),
                    _ => Some(false),
                },
                (None, _) => Some(false),
            },
            _ if s == ERROR => Some(false),
            // Nor is an `AnyValue` a narrower type, as for Kotlin Temper:
            // "Cannot assign to Int32 from AnyValue".
            _ if s == ANY_VALUE => {
                (self.is_definite(t) || self.is_class_like(t) || self.is_core_nominal(t))
                    .then_some(false)
            }
            _ if self.is_fun_pair(s, t) => self.fun_subtype(s, t, depth),
            // Core's non-generic classes, as `StringBuilder`, are only what
            // core says they extend, and no other type is one of them.
            _ if self.is_core_nominal(s) || self.is_core_nominal(t) => {
                Some(self.builtin_extends(s, t))
            }
            (Applied { .. }, _) | (_, Applied { .. }) => self.generic_subtype(s, t, depth),
            (Class(a), Class(b)) => Some(self.classes.get(&a)?.ancestors.contains(&b)),
            // A class or interface is a non-generic builtin type, as core's
            // `Console`, only if it extends it, and no builtin type extends
            // a library's.
            (Class(a), Builtin(_)) => Some(self.classes.get(&a)?.builtin_ancestors.contains(&t)),
            (Builtin(_), Class(_)) => Some(false),
            (Class(_), _) if self.is_final(t) => Some(false),
            (_, Class(_)) if self.is_final(s) => Some(false),
            (Fn { .. }, Fn { .. }) => self.fn_subtype(s, t, depth),
            // A function and a class or interface that isn't `@fun`.
            (Fn { .. }, Class(_)) | (Class(_), Fn { .. }) => Some(false),
            _ => (self.is_definite(s) && self.is_definite(t)).then_some(false),
        }
    }

    /// [`Types::subtype`] for a type parameter `s`: a subtype of its bound
    /// only, as declared, so `U` is a `T` for `<T, U extends T>`.
    fn param_subtype(&mut self, s: TypeId, t: TypeId, depth: u32) -> Option<bool> {
        let bound = match *self.get(s) {
            TypeData::Param(symbol) => self.bounds.get(&symbol).copied().unwrap_or(UNKNOWN),
            _ => UNKNOWN,
        };
        match (bound, self.subtype(bound, t, depth)) {
            // What an `AnyValue` may hold, a `T` needn't.
            (ANY_VALUE, None) => Some(false),
            (_, known) => known,
        }
    }

    /// [`Types::subtype`] for two different function types, compared part
    /// by part, with parameters contravariant and results covariant: `s`
    /// isn't a `t` if it may fail and `t` doesn't, if they take different
    /// numbers of parameters (counting `s`'s optional ones), or if a
    /// parameter of `t` doesn't fit `s`'s in its place, or `s`'s result
    /// `t`'s ([`Types::part_fits`]). Otherwise it fits, as `fn (Animal):
    /// Dog` for a `fn (Dog): Animal`, which a function literal or
    /// reference may take as its type, but isn't known to be one, as types
    /// don't vary (notes/typing.md, "Function types").
    fn fn_subtype(&mut self, s: TypeId, t: TypeId, depth: u32) -> Option<bool> {
        let (
            TypeData::Fn {
                params: x,
                result: r,
            },
            TypeData::Fn {
                params: y,
                result: q,
            },
        ) = (self.get(s).clone(), self.get(t).clone())
        else {
            return None;
        };
        // Even where `t`'s pass type isn't worked out.
        let fails = |x: TypeId| self.fail(x).is_some();
        if (fails(r) && !fails(q)) || x.len() != y.len() {
            return Some(false);
        }
        // Kotlin lets a function with optional parameters be one that
        // takes them all; one whose parameter is optional, which no type
        // written out has, isn't compared.
        if (x.iter().zip(&y)).any(|(x, y)| y.optional && !x.optional) {
            return None;
        }
        let parts = (x.iter().zip(&y)).map(|(x, y)| (y.ty, x.ty));
        let apart = (parts.chain([(r, q)]))
            .any(|(sub, sup)| self.part_fits(sub, sup, depth) == Some(false));
        apart.then_some(false)
    }

    /// Whether a function type's part `sub`, a parameter of the type
    /// wanted or the result of the type given, fits `sup`, the other's in
    /// its place: soundly, so only where it's known to be a subtype, or,
    /// if both are function types, maybe nullable, where it fits as one
    /// ([`Types::fn_subtype`]). Unknown if either isn't known, as typing
    /// reports what's missing elsewhere. So `AnyValue` doesn't fit
    /// `String`, though an `AnyValue` may hold one, where Kotlin Temper
    /// accepts it (2026-12-02).
    fn part_fits(&mut self, sub: TypeId, sup: TypeId, depth: u32) -> Option<bool> {
        let functional = |types: &Self, t: TypeId| match *types.get(t) {
            TypeData::Nullable(inner) => types.is_functional(inner),
            _ => types.is_functional(t),
        };
        match self.subtype(sub, sup, depth) {
            Some(fits) => Some(fits),
            None if functional(self, sub) && functional(self, sup) => None,
            None if self.is_known(sub) && self.is_known(sup) => Some(false),
            None => None,
        }
    }

    /// Whether one of `s` and `t` is a `@fun` interface's type and the
    /// other is too, or is a function type.
    fn is_fun_pair(&self, s: TypeId, t: TypeId) -> bool {
        let is_fn = |x: TypeId| matches!(self.get(x), TypeData::Fn { .. });
        let (s_fun, t_fun) = (self.is_fun_interface(s), self.is_fun_interface(t));
        (s_fun && (t_fun || is_fn(t))) || (t_fun && is_fn(s))
    }

    /// [`Types::subtype`] where [`Types::is_fun_pair`] says: a `@fun`
    /// interface's type and a function type part by part
    /// ([`Types::fn_subtype`]), as the function type the first stands for
    /// ([`Types::fun_sig`]), as Kotlin Temper compares them; two `@fun`
    /// interfaces' types of one declaration as generic types are; and of
    /// two declarations, never each other's, even where they stand for
    /// the same function type, as named function types are nominal
    /// (notes/typing.md, "Fun interfaces"), where Kotlin compares them as
    /// those function types.
    fn fun_subtype(&mut self, s: TypeId, t: TypeId, depth: u32) -> Option<bool> {
        let both_fun = self.is_fun_interface(s) && self.is_fun_interface(t);
        match both_fun {
            true if self.base(s) == self.base(t) => self.generic_subtype(s, t, depth),
            true => Some(false),
            false => {
                let (x, y) = (self.as_fn(s)?, self.as_fn(t)?);
                self.fn_subtype(x, y, depth)
            }
        }
    }

    /// Whether a value of one `@fun` interface's type, `s`, would fit
    /// where another's, `t`, is wanted, or the same interface's with other
    /// type arguments, if it weren't for their names and invariance:
    /// whether the function type it stands for may be the one `t` stands
    /// for, fitting it soundly, so `Check(p)` converts it.
    pub fn fun_adaptable(&mut self, s: TypeId, t: TypeId) -> bool {
        if !(s != t && self.is_fun_interface(s) && self.is_fun_interface(t)) {
            return false;
        }
        match (self.as_fn(s), self.as_fn(t)) {
            (Some(x), Some(y)) => self.fn_subtype(x, y, 0) != Some(false),
            _ => false,
        }
    }

    /// Whether `t` is a `@fun` interface's type, a library's or core's,
    /// as `Pred` or `Mapper<Int32, String>`.
    pub fn is_fun_interface(&self, t: TypeId) -> bool {
        match self.get(self.base(t)) {
            TypeData::Class(symbol) => {
                (self.classes.get(symbol)).is_some_and(|c| c.fun_sig.is_some())
            }
            TypeData::Builtin(i) => crate::typing::is_core_fun_interface(*i),
            _ => false,
        }
    }

    /// Whether `t` is a function type or a `@fun` interface's type.
    pub fn is_functional(&self, t: TypeId) -> bool {
        matches!(self.get(t), TypeData::Fn { .. }) || self.is_fun_interface(t)
    }

    /// The function type a `@fun` interface's type stands for, its
    /// `apply`'s signature with the type's arguments put in, as `fn
    /// (Int32): String` for a `Mapper<Int32, String>`, for `@fun interface
    /// Mapper<A, B>(a: A): B;`. `None` for other types.
    pub fn fun_sig(&mut self, t: TypeId) -> Option<TypeId> {
        let symbol = match *self.get(self.base(t)) {
            TypeData::Class(symbol) => symbol,
            TypeData::Builtin(i) if self.is_fun_interface(t) => {
                let args = self.args(t).to_vec();
                return crate::typing::builtin_fun_sig(self, i, &args);
            }
            _ => return None,
        };
        let info = self.classes.get(&symbol)?;
        let (sig, formals) = (info.fun_sig?, info.formals.clone());
        let args = self.args(t).to_vec();
        (args.len() == formals.len()).then(|| self.substitute(sig, &formals, &args))
    }

    /// The function type a value of type `t` is called as: `t` itself if
    /// it's one, or what a `@fun` interface's type stands for
    /// ([`Types::fun_sig`]).
    pub fn as_fn(&mut self, t: TypeId) -> Option<TypeId> {
        match self.get(t) {
            TypeData::Fn { .. } => Some(t),
            _ => self.fun_sig(t),
        }
    }

    /// [`Types::subtype`] where `s` or `t` is a generic type given
    /// arguments, neither of them null, nullable, a type parameter, or
    /// `AnyValue` for `t`. `s` is compared as its supertype with `t`'s base
    /// sees it ([`Types::supertype_as`]): with the same arguments, it's a
    /// `t`, and with others it isn't, as type parameters are invariant,
    /// unless some argument isn't worked out, which may yet make them the
    /// same. Without such a supertype, it isn't one where its declaration
    /// says what it extends: a builtin type, which extends only builtin
    /// types core says it does, or a user's class or interface that
    /// doesn't extend `t`'s.
    fn generic_subtype(&mut self, s: TypeId, t: TypeId, depth: u32) -> Option<bool> {
        let (s_base, t_base) = (self.base(s), self.base(t));
        if let Some(seen) = self.supertype_as(s, t_base) {
            if seen == t {
                return Some(true);
            }
            let (x, y) = (self.args(seen).to_vec(), self.args(t).to_vec());
            if x.len() != y.len() {
                return None;
            }
            // Type parameters are invariant, so it's a `t` only with the
            // same arguments; where some aren't worked out, only one that
            // can't be the other tells.
            let apart = (self.is_known(seen) && self.is_known(t))
                || (x.iter().zip(&y)).any(|(&x, &y)| {
                    self.subtype(x, y, depth) == Some(false)
                        || self.subtype(y, x, depth) == Some(false)
                });
            return apart.then_some(false);
        }
        let is_applied = |x: TypeId| matches!(self.get(x), TypeData::Applied { .. });
        match (self.get(s_base), self.get(t_base)) {
            // A builtin type is no other type than those core says it
            // extends, and no user's class or interface. Not `AnyValue`,
            // which may hold any value.
            (TypeData::Builtin(_), TypeData::Builtin(_) | TypeData::Class(_))
                if s != ANY_VALUE
                    && (is_applied(t) || matches!(self.get(t), TypeData::Class(_))) =>
            {
                Some(false)
            }
            _ if self.is_definite(s) || self.is_definite(t) => Some(false),
            (&TypeData::Class(a), &TypeData::Class(b)) => {
                let info = self.classes.get(&a)?;
                (!info.ancestors.contains(&b)).then_some(false)
            }
            // A class or interface whose every supertype is known, and
            // none of them `t`'s base, isn't a `t`: a `Name` isn't a
            // `List<Boolean>`, so of `@overload`s taking each, a `Name`
            // goes to the first.
            (&TypeData::Class(a), TypeData::Builtin(_)) => self.supers_known(a, 0).then_some(false),
            _ => None,
        }
    }

    /// Whether every type a class or interface extends, and each of
    /// those extends, and so on, is worked out.
    fn supers_known(&self, class: SymbolId, depth: u32) -> bool {
        let Some(info) = self.classes.get(&class) else {
            return false;
        };
        depth <= MAX_SUBTYPE_DEPTH
            && (info.supers.iter()).all(|&sup| match self.get(self.base(sup)) {
                TypeData::Class(c) => self.supers_known(*c, depth + 1),
                TypeData::Builtin(_) => true,
                _ => false,
            })
    }

    /// Whether values of type `x` are never null, nor of another such
    /// type: a final builtin type's or a function type's.
    fn is_definite(&self, x: TypeId) -> bool {
        self.is_final(x) || matches!(self.get(x), TypeData::Fn { .. })
    }

    /// Whether `x` is one of core's non-generic classes or interfaces
    /// beyond the final types ([`CORE_NOMINAL`]).
    fn is_core_nominal(&self, x: TypeId) -> bool {
        self.builtin_name(x)
            .is_some_and(|n| CORE_NOMINAL.contains(&n) || CORE_ERRORS.contains(&n))
    }

    /// Whether `x` is a class's or interface's type, a type parameter, or
    /// a generic type given arguments.
    fn is_class_like(&self, x: TypeId) -> bool {
        matches!(
            self.get(x),
            TypeData::Class(_) | TypeData::Param(_) | TypeData::Applied { .. }
        )
    }

    /// Whether builtin type `sub` extends builtin type `sup`, directly or
    /// through another, both bases of generic types, and so takes the same
    /// type arguments, or is a final type that's a `MapKey` of itself, as
    /// core declares them.
    fn builtin_extends(&self, sub: TypeId, sup: TypeId) -> bool {
        let (TypeData::Builtin(sub), TypeData::Builtin(sup)) = (self.get(sub), self.get(sup))
        else {
            return false;
        };
        let sup = TYPES[*sup as usize];
        builtin_ancestors(TYPES[*sub as usize]).any(|a| a == sup)
    }

    /// A type as Kotlin Temper writes it: `Int32`, `String?`,
    /// `fn (Int32): Boolean`, and `fn: Int32` with no parameters, but one
    /// that throws as Temper's syntax does, `fn (Int32): Int32 throws E`,
    /// as editors show a function's signature. Classes are named by
    /// `class_name`.
    pub fn display(&self, t: TypeId, class_name: &dyn Fn(SymbolId) -> String) -> String {
        self.render(t, class_name, false)
    }

    /// A type as messages show it: as [`Types::display`], but a function
    /// type, which Temper has no syntax for now that function types are
    /// named, in words, as `a function of Int32 returning Boolean`.
    pub fn display_in_words(&self, t: TypeId, class_name: &dyn Fn(SymbolId) -> String) -> String {
        self.render(t, class_name, true)
    }

    fn render(&self, t: TypeId, class_name: &dyn Fn(SymbolId) -> String, words: bool) -> String {
        let show = |t: TypeId| self.render(t, class_name, words);
        match self.get(t) {
            TypeData::Unknown => "?".into(),
            TypeData::Never => "Never".into(),
            TypeData::NeverOf(t) => format!("Never<{}>", show(*t)),
            TypeData::Builtin(i) => TYPES[*i as usize].into(),
            TypeData::Class(symbol) | TypeData::Param(symbol) => class_name(*symbol),
            TypeData::Applied { base, args } => {
                // A core role that can't fail, as it's written: its error
                // parameter left out, `Mapper<Int32, Int32>`.
                let role = matches!(self.get(*base),
                    TypeData::Builtin(i) if crate::typing::is_core_fun_interface(*i));
                let args = match args.split_last() {
                    Some((&last, rest))
                        if role
                            && matches!(self.get(last), TypeData::NeverOf(e) if *e == ERROR) =>
                    {
                        rest
                    }
                    _ => &args[..],
                };
                let args: Vec<String> = args.iter().map(|&a| show(a)).collect();
                format!("{}<{}>", show(*base), args.join(", "))
            }
            TypeData::Nullable(inner) => match self.get(*inner) {
                TypeData::Fn { .. } if words => format!("{}, or null", show(*inner)),
                TypeData::Fn { .. } => format!("({})?", show(*inner)),
                _ => format!("{}?", show(*inner)),
            },
            TypeData::Fn { params, result } if words => {
                let params: Vec<String> = (params.iter())
                    .map(|p| match p.optional {
                        true => format!("an optional {}", show(p.ty)),
                        false => show(p.ty),
                    })
                    .collect();
                let taking = match params.as_slice() {
                    [] => "nothing".to_string(),
                    [one] => one.clone(),
                    [first, second] => format!("{first} and {second}"),
                    [rest @ .., last] => format!("{}, and {last}", rest.join(", ")),
                };
                let returning = match self.get(*result) {
                    TypeData::Result { pass, fail } => {
                        format!("{} or failing with {}", show(*pass), show(*fail))
                    }
                    _ => show(*result),
                };
                format!("a function of {taking} returning {returning}")
            }
            TypeData::Fn { params, result } => {
                let params: Vec<String> = (params.iter())
                    .map(|p| match p.optional {
                        true => format!("_?: {}", show(p.ty)),
                        false => show(p.ty),
                    })
                    .collect();
                let ret = show(*result);
                if params.is_empty() {
                    format!("fn: {ret}")
                } else {
                    format!("fn ({}): {ret}", params.join(", "))
                }
            }
            TypeData::Result { pass, fail } => format!("{} throws {}", show(*pass), show(*fail)),
            TypeData::Join(_) => ERROR_ROOT.into(),
        }
    }
}

/// Both of two subtyping answers: no if either is, yes if both are.
fn both(a: Option<bool>, b: Option<bool>) -> Option<bool> {
    match (a, b) {
        (Some(false), _) | (_, Some(false)) => Some(false),
        (Some(true), Some(true)) => Some(true),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A class's type, with the classes it extends and theirs.
    fn class(types: &mut Types, symbol: u32, ancestors: Vec<SymbolId>) -> TypeId {
        let info = ClassInfo {
            ancestors,
            ..ClassInfo::default()
        };
        types.set_class(SymbolId(symbol), info);
        types.intern(TypeData::Class(SymbolId(symbol)))
    }

    /// Declared error types: what extends the root is an error, a
    /// subtype of it, and joins under it; nothing else is.
    #[test]
    fn error_root() {
        let mut types = Types::new();
        let sealed = |types: &mut Types, symbol: u32, supers: Vec<TypeId>| {
            let info = ClassInfo {
                supers,
                ..ClassInfo::default()
            };
            types.set_class(SymbolId(symbol), info);
            types.intern(TypeData::Class(SymbolId(symbol)))
        };
        let sign = sealed(&mut types, 1, vec![ERROR]);
        let bad = sealed(&mut types, 2, vec![sign]);
        types.set_class(
            SymbolId(2),
            ClassInfo {
                ancestors: vec![SymbolId(1)],
                supers: vec![sign],
                ..ClassInfo::default()
            },
        );
        let found = sealed(&mut types, 3, vec![ERROR]);
        let plain = sealed(&mut types, 4, vec![]);
        for t in [sign, bad, found] {
            assert!(types.is_error(t));
            assert_eq!(types.is_subtype(t, ERROR), Some(true));
        }
        assert!(!types.is_error(plain) && !types.is_error(ERROR));
        assert_eq!(types.is_subtype(plain, ERROR), Some(false));
        assert_eq!(types.is_subtype(STRING, ERROR), Some(false));
        assert_eq!(types.is_subtype(NULL, ERROR), Some(false));
        assert_eq!(types.is_subtype(ERROR, found), Some(false));
        assert_eq!(types.is_subtype(ERROR, ANY_VALUE), Some(true));
        assert_eq!(types.join(bad, sign), sign);
        assert_eq!(types.join(bad, found), ERROR);
        let none = types.no_error();
        assert_eq!(types.result(INT32, none), INT32);
    }

    #[test]
    fn subtypes() {
        let mut types = Types::new();
        let int_or_null = types.nullable(INT32);
        assert_eq!(types.is_subtype(INT32, int_or_null), Some(true));
        assert_eq!(types.is_subtype(NULL, int_or_null), Some(true));
        assert_eq!(types.is_subtype(int_or_null, INT32), Some(false));
        assert_eq!(types.is_subtype(INT32, FLOAT64), Some(false));
        assert_eq!(types.is_subtype(NEVER, STRING), Some(true));
        assert_eq!(types.is_subtype(STRING, ANY_VALUE), Some(true));
        assert_eq!(types.is_subtype(NULL, ANY_VALUE), Some(false));
        // AnyValue may hold an Int32, but isn't one without a cast.
        assert_eq!(types.is_subtype(ANY_VALUE, INT32), Some(false));
        assert_eq!(types.is_subtype(UNKNOWN, STRING), None);
        // A class or interface is only what it extends.
        let interface = class(&mut types, 2, Vec::new());
        let other = class(&mut types, 3, Vec::new());
        let extends = class(&mut types, 4, vec![SymbolId(2)]);
        assert_eq!(types.is_subtype(extends, interface), Some(true));
        assert_eq!(types.is_subtype(extends, other), Some(false));
        assert_eq!(types.is_subtype(interface, extends), Some(false));
        assert_eq!(types.is_subtype(interface, other), Some(false));
        assert_eq!(types.is_subtype(extends, STRING), Some(false));
        assert_eq!(types.is_subtype(STRING, interface), Some(false));
        assert_eq!(types.is_subtype(NULL, interface), Some(false));
        let f = types.intern(TypeData::Fn {
            params: vec![Param {
                ty: INT32,
                optional: false,
            }],
            result: BOOLEAN,
        });
        assert_eq!(types.is_subtype(f, INT32), Some(false));
        assert_eq!(types.display(f, &|_| String::new()), "fn (Int32): Boolean");
        let result = types.result(INT32, ERROR);
        let g = types.intern(TypeData::Fn {
            params: Vec::new(),
            result,
        });
        assert_eq!(
            types.display(g, &|_| String::new()),
            "fn: Int32 throws Error"
        );
        assert_eq!(types.join(NULL, INT32), int_or_null);
        assert_eq!(types.join(NEVER, STRING), STRING);
        assert_eq!(types.join(INT32, STRING), UNKNOWN);
    }

    #[test]
    fn function_subtypes() {
        /// `fn (param): ret`, or `fn (_?: param): ret` if `optional`.
        fn fn_type(types: &mut Types, param: TypeId, optional: bool, ret: TypeId) -> TypeId {
            fn_throws(types, param, optional, ret, false)
        }
        /// The same, ending `throws Error` if `throws`.
        fn fn_throws(
            types: &mut Types,
            param: TypeId,
            optional: bool,
            ret: TypeId,
            throws: bool,
        ) -> TypeId {
            let params = vec![Param {
                ty: param,
                optional,
            }];
            let result = match throws {
                true => types.result(ret, ERROR),
                false => ret,
            };
            types.intern(TypeData::Fn { params, result })
        }
        let mut types = Types::new();
        let types = &mut types;
        let int_to_bool = fn_type(types, INT32, false, BOOLEAN);
        let string_to_bool = fn_type(types, STRING, false, BOOLEAN);
        let int_to_value = fn_type(types, INT32, false, ANY_VALUE);
        let int_to_string = fn_type(types, INT32, false, STRING);
        let maybe_int_to_bool = fn_type(types, INT32, true, BOOLEAN);
        let int_or_null = types.nullable(INT32);
        let int_or_null_to_bool = fn_type(types, int_or_null, false, BOOLEAN);
        let int_to_bool_throws = fn_throws(types, INT32, false, BOOLEAN, true);
        let no_params = types.intern(TypeData::Fn {
            params: Vec::new(),
            result: BOOLEAN,
        });
        assert_eq!(types.is_subtype(string_to_bool, int_to_bool), Some(false));
        assert_eq!(types.is_subtype(int_to_string, int_to_bool), Some(false));
        assert_eq!(
            types.is_subtype(int_to_bool_throws, int_to_bool),
            Some(false)
        );
        assert_eq!(types.is_subtype(int_to_bool, no_params), Some(false));
        assert_eq!(
            types.is_subtype(int_to_bool, int_or_null_to_bool),
            Some(false)
        );
        // What only Kotlin Temper's variance accepts isn't reported.
        assert_eq!(types.is_subtype(int_to_bool, int_to_value), None);
        assert_eq!(types.is_subtype(int_or_null_to_bool, int_to_bool), None);
        assert_eq!(types.is_subtype(int_to_bool, int_to_bool_throws), None);
        assert_eq!(types.is_subtype(maybe_int_to_bool, int_to_bool), None);
        assert_eq!(
            types.display(maybe_int_to_bool, &|_| String::new()),
            "fn (_?: Int32): Boolean"
        );
        // Even where a result's pass type isn't worked out, a function
        // that may fail isn't one that doesn't.
        let unknown_throws = fn_throws(types, INT32, false, UNKNOWN, true);
        let int_to_unknown = fn_type(types, INT32, false, UNKNOWN);
        assert_eq!(
            types.is_subtype(unknown_throws, int_to_unknown),
            Some(false)
        );
        assert_eq!(types.is_subtype(int_to_unknown, unknown_throws), None);
    }

    /// `T throws E` is a result type (notes/typing.md, "Results"): made
    /// and read through [`Types::result`], [`Types::pass`] and
    /// [`Types::fail`], never a value's type, and handled part by part by
    /// substitution, unification, and the one assignability rule.
    #[test]
    fn results() {
        let mut types = Types::new();
        let types = &mut types;
        let int_throws = types.result(INT32, ERROR);
        assert_eq!(types.result(INT32, ERROR), int_throws);
        assert_eq!(types.pass(int_throws), INT32);
        assert_eq!(types.fail(int_throws), Some(ERROR));
        assert_eq!((types.pass(INT32), types.fail(INT32)), (INT32, None));
        assert_eq!(
            types.display(int_throws, &|_| String::new()),
            "Int32 throws Error"
        );
        // An error that can't happen goes: `T throws Never<Error>` is `T`.
        assert_eq!(types.result(INT32, NEVER), INT32);
        let never_error = types.never_of(ERROR);
        assert_eq!(types.result(INT32, never_error), INT32);

        // What a result's pass type takes fits it; a result is no value's
        // type, so it fits nothing but a result.
        assert_eq!(types.is_subtype(INT32, int_throws), Some(true));
        assert_eq!(types.is_subtype(NEVER, int_throws), Some(true));
        assert_eq!(types.is_subtype(STRING, int_throws), Some(false));
        assert_eq!(types.is_subtype(int_throws, INT32), Some(false));
        assert_eq!(types.is_subtype(int_throws, ANY_VALUE), Some(false));
        let int_or_null = types.nullable(INT32);
        assert_eq!(types.is_subtype(int_throws, int_or_null), Some(false));
        let maybe_throws = types.result(int_or_null, ERROR);
        assert_eq!(types.is_subtype(NULL, maybe_throws), Some(true));
        assert_eq!(types.is_subtype(int_throws, maybe_throws), Some(true));
        assert_eq!(types.is_subtype(maybe_throws, int_throws), Some(false));
        let string_throws = types.result(STRING, ERROR);
        assert_eq!(types.join(INT32, int_throws), UNKNOWN);
        assert_eq!(types.is_subtype(string_throws, int_throws), Some(false));

        // A function type with a result is no more generic than its parts.
        let f = types.intern(TypeData::Fn {
            params: Vec::new(),
            result: int_throws,
        });
        assert!(!types.is_generic(f) && types.is_known(f));
        let unknown_throws = types.result(UNKNOWN, ERROR);
        assert!(!types.is_known(unknown_throws));

        // Type parameters inside results: `T throws E`.
        let (t, e) = (SymbolId(7), SymbolId(8));
        let (t_type, e_type) = (types.param(t), types.param(e));
        let t_throws_e = types.result(t_type, e_type);
        assert!(types.is_generic(t_throws_e));
        assert!(types.mentions(t_throws_e, &[t]) && types.mentions(t_throws_e, &[e]));
        assert_eq!(
            types.substitute(t_throws_e, &[t, e], &[INT32, ERROR]),
            int_throws
        );
        // An `E` that can't happen leaves the pass type alone.
        assert_eq!(types.substitute(t_throws_e, &[e], &[NEVER]), t_type);
        let solve = |types: &mut Types, pattern: TypeId, actual: TypeId| {
            let mut solution = Solution::new(2);
            types.unify(pattern, actual, &[t, e], &mut solution);
            assert_eq!(solution.clash, None);
            [solution.actuals[0], solution.actuals[1]]
        };
        assert_eq!(solve(types, t_throws_e, int_throws), [INT32, ERROR]);
        assert_eq!(solve(types, t_throws_e, INT32), [INT32, UNKNOWN]);
        // A result never solves an ordinary type parameter; its pass type
        // does.
        assert_eq!(solve(types, t_type, int_throws), [INT32, UNKNOWN]);
        let g = types.intern(TypeData::Fn {
            params: Vec::new(),
            result: t_type,
        });
        assert_eq!(solve(types, g, f), [INT32, UNKNOWN]);
    }

    #[test]
    fn builtin_supertypes_are_cores() {
        let core = crate::corelib::code();
        for (sub, sup) in builtin_supertypes() {
            let declared = core.lines().any(|line| {
                let line = line.trim_start().trim_start_matches("export ");
                let declares = ["class ", "interface ", "sealed interface "]
                    .iter()
                    .any(|kind| line.starts_with(&format!("{kind}{sub}")));
                let extends = [format!(" extends {sup}<"), format!(" extends {sup} ")];
                declares && extends.iter().any(|e| line.contains(e.as_str()))
            });
            assert!(declared, "{sub} extends {sup}");
        }
    }

    #[test]
    fn builtin_generics_are_cores() {
        let core = crate::corelib::code();
        let mut classes = Vec::new();
        for line in core.lines().map(str::trim_start) {
            let decl = line.trim_start_matches("export ");
            let decl = decl.trim_start_matches("sealed ");
            let (is_class, rest) =
                match (decl.strip_prefix("class "), decl.strip_prefix("interface ")) {
                    (Some(rest), _) => (true, rest),
                    (_, Some(rest)) => (false, rest),
                    _ => continue,
                };
            let Some((name, _)) = rest.split_once('<') else {
                continue;
            };
            if !line.starts_with("export") || !name.chars().all(char::is_alphanumeric) {
                continue;
            }
            if is_class {
                classes.push(name);
            }
        }
        let sorted = |mut v: Vec<&'static str>| {
            v.sort();
            v
        };
        assert_eq!(sorted(classes), sorted(BUILTIN_GENERIC_CLASSES.to_vec()));
    }

    #[test]
    fn generic_subtypes() {
        let mut types = Types::new();
        let list = TYPES.iter().position(|&t| t == "List").unwrap();
        let list = types.builtin(list as u8);
        let applied = |types: &mut Types, arg| {
            types.intern(TypeData::Applied {
                base: list,
                args: vec![arg],
            })
        };
        let ints = applied(&mut types, INT32);
        let strings = applied(&mut types, STRING);
        let values = applied(&mut types, ANY_VALUE);
        assert_eq!(types.is_subtype(ints, strings), Some(false));
        // Type parameters are invariant, `List`'s too.
        assert_eq!(types.is_subtype(ints, values), Some(false));
        assert_eq!(types.is_subtype(ints, ANY_VALUE), Some(true));
        assert_eq!(types.is_subtype(ints, STRING), Some(false));
        assert_eq!(types.display(ints, &|_| String::new()), "List<Int32>");
        // A type parameter is a subtype of its bound only.
        let t = types.param(SymbolId(5));
        types.set_bound(SymbolId(5), ANY_VALUE);
        let u = types.param(SymbolId(6));
        assert_eq!(types.is_subtype(t, ANY_VALUE), Some(true));
        assert_eq!(types.is_subtype(t, INT32), Some(false));
        assert_eq!(types.is_subtype(INT32, t), Some(false));
        assert_eq!(types.is_subtype(NULL, t), Some(false));
        // `u`'s bound isn't known.
        assert_eq!(types.is_subtype(u, INT32), None);
        assert_eq!(types.is_subtype(u, t), None);
        let ts = applied(&mut types, t);
        assert_eq!(types.is_subtype(ts, ints), Some(false));
        // Builtin generic types extend those core says they do.
        let index = |name: &str| TYPES.iter().position(|&t| t == name).unwrap() as u8;
        let (listed, builder, map_key) = (
            types.builtin(index("Listed")),
            types.builtin(index("ListBuilder")),
            types.builtin(index("MapKey")),
        );
        let listed_strings = types.intern(TypeData::Applied {
            base: listed,
            args: vec![STRING],
        });
        let listed_ints = types.intern(TypeData::Applied {
            base: listed,
            args: vec![INT32],
        });
        let built_ints = types.intern(TypeData::Applied {
            base: builder,
            args: vec![INT32],
        });
        assert_eq!(types.is_subtype(ints, listed_ints), Some(true));
        assert_eq!(types.is_subtype(ints, listed_strings), Some(false));
        assert_eq!(types.is_subtype(built_ints, ints), Some(false));
        assert_eq!(types.is_subtype(listed_ints, ints), Some(false));
        // Nor is a `List<Int32>` a `Listed<Int32?>` or a `List<Int32?>`.
        let int_or_null = types.nullable(INT32);
        let (listed_maybe, maybe) = (
            types.intern(TypeData::Applied {
                base: listed,
                args: vec![int_or_null],
            }),
            applied(&mut types, int_or_null),
        );
        assert_eq!(types.is_subtype(ints, listed_maybe), Some(false));
        assert_eq!(types.is_subtype(ints, maybe), Some(false));
        let string_key = types.intern(TypeData::Applied {
            base: map_key,
            args: vec![STRING],
        });
        let int_key = types.intern(TypeData::Applied {
            base: map_key,
            args: vec![INT32],
        });
        assert_eq!(types.is_subtype(STRING, string_key), Some(true));
        assert_eq!(types.is_subtype(STRING, int_key), Some(false));
        assert_eq!(types.is_subtype(FLOAT64, int_key), Some(false));
        assert_eq!(
            types.erase(ts, &[SymbolId(5)]),
            types.intern(TypeData::Applied {
                base: list,
                args: vec![UNKNOWN]
            })
        );
    }

    #[test]
    fn users_generic_supertypes() {
        // `interface Sup<T>`, `class Sub<U> extends Sup<U>`, `interface
        // Sup2<V, W> extends Sup<W>`, `class Sub2<X> extends Sup2<X,
        // String>`, and `class Sub4 extends Sup<String>`.
        let mut types = Types::new();
        let [sup, t, sub, u, sup2, v, w, sub2, x, sub4] = [10, 11, 12, 13, 14, 15, 16, 17, 18, 19];
        let param = |types: &mut Types, symbol: u32| {
            let p = types.param(SymbolId(symbol));
            types.set_bound(SymbolId(symbol), ANY_VALUE);
            p
        };
        let (pt, pu, pw, px) = (
            param(&mut types, t),
            param(&mut types, u),
            param(&mut types, w),
            param(&mut types, x),
        );
        let base = |types: &mut Types, symbol: u32| types.intern(TypeData::Class(SymbolId(symbol)));
        let applied = |types: &mut Types, symbol: u32, args: Vec<TypeId>| {
            let base = base(types, symbol);
            types.intern(TypeData::Applied { base, args })
        };
        let declare = |types: &mut Types, symbol: u32, formals: &[u32], supers: Vec<TypeId>| {
            let ancestors = match symbol {
                12 | 14 | 19 => vec![SymbolId(sup)],
                17 => vec![SymbolId(sup2), SymbolId(sup)],
                _ => Vec::new(),
            };
            let formals = formals.iter().map(|&f| SymbolId(f)).collect();
            let info = ClassInfo {
                ancestors,
                formals,
                supers,
                ..ClassInfo::default()
            };
            types.set_class(SymbolId(symbol), info);
        };
        declare(&mut types, sup, &[t], Vec::new());
        let sup_u = applied(&mut types, sup, vec![pu]);
        declare(&mut types, sub, &[u], vec![sup_u]);
        let sup_w = applied(&mut types, sup, vec![pw]);
        declare(&mut types, sup2, &[v, w], vec![sup_w]);
        let sup2_x_string = applied(&mut types, sup2, vec![px, STRING]);
        declare(&mut types, sub2, &[x], vec![sup2_x_string]);
        let sup_string = applied(&mut types, sup, vec![STRING]);
        declare(&mut types, sub4, &[], vec![sup_string]);
        let sub_string = applied(&mut types, sub, vec![STRING]);
        let sub_int = applied(&mut types, sub, vec![INT32]);
        let sup_int = applied(&mut types, sup, vec![INT32]);
        let sup_t = applied(&mut types, sup, vec![pt]);
        let sub2_t = applied(&mut types, sub2, vec![pt]);
        let sub4_type = base(&mut types, sub4);
        assert_eq!(types.is_subtype(sub_string, sup_string), Some(true));
        assert_eq!(types.is_subtype(sub_string, sup_int), Some(false));
        assert_eq!(types.is_subtype(sub_int, sup_int), Some(true));
        assert_eq!(types.is_subtype(sub4_type, sup_string), Some(true));
        assert_eq!(types.is_subtype(sub4_type, sup_int), Some(false));
        assert_eq!(types.is_subtype(sub4_type, sub_string), Some(false));
        assert_eq!(types.is_subtype(sup_string, sub_string), Some(false));
        assert_eq!(types.is_subtype(sup_string, sub4_type), Some(false));
        // Through `Sup2<T, String>`, a `Sub2<T>` is a `Sup<String>`.
        assert_eq!(types.is_subtype(sub2_t, sup_string), Some(true));
        assert_eq!(types.is_subtype(sub2_t, sup_t), Some(false));
        let (sup_base, sub_base) = (base(&mut types, sup), base(&mut types, sub));
        assert_eq!(types.supertype_as(sub2_t, sup_base), Some(sup_string));
        assert_eq!(types.supertype_as(sup_string, sub_base), None);
        // `T` is solved from a `Sub4` where a `Sup<T>` is wanted.
        let mut solution = Solution::new(1);
        types.unify(sup_t, sub4_type, &[SymbolId(t)], &mut solution);
        assert_eq!(solution.actuals, [STRING]);
    }
}
