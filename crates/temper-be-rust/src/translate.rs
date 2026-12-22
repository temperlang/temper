//! The translation from tmpl to Rust's output tree, classes and
//! interfaces in `translate/classes.rs`, and nullable values and
//! `orelse` in `translate/nullables.rs`.
//!
//! Module state, as Kotlin's Rust backend keeps it, and safe across
//! threads: a module `let` or `var` that a function or test reads or
//! writes, or that's exported, is a `static` with a getter function of
//! its name, as Kotlin's "toppers" are: a `let` a
//! [`OnceLock`](std::sync::OnceLock) set once by the module's init, a `var` an
//! [`RwLock`](std::sync::RwLock) of an `Option`, `None` until init sets
//! it. Every other module `let` and `var` is a local of the init, which
//! runs once (`INIT_ONCE`). A getter reads its static through
//! [`initialized`](Translator::initialized), which initializes the
//! library first where it isn't yet, so `init` is optional, as Kotlin's
//! since #636. One improvement on Kotlin: a `var` assigned
//! from itself (`count = count + 1`) is read and written under one write
//! lock, so concurrent updates aren't lost, where Kotlin reads and then
//! writes under separate locks. That holds only while the value reads no
//! other module state and calls nothing, which could take another lock
//! or this one again; other assignments evaluate their value first, then
//! take the lock just to store it, as Kotlin's do.
//!
//! What only tests reach (`temper_tmpl::reach`, which the program is
//! partitioned by) is `#[cfg(test)]`: functions, classes and interfaces
//! (all their items), and module values, statics and getters, with the
//! test init, which sets them, in a `#[cfg(test)]` block at the end of
//! the init, in its scope; the `use`s only they need too. A library
//! value that only tests read has its getter only for tests, and one
//! nothing reads has none. What's kept for host code (`@keep`, and
//! `@keepTest` for its tests') but not exported is `#[allow(dead_code)]`,
//! since no Temper code may use it. So a crate builds without tests
//! with no dead code of what tests use, where Kotlin's writes everything
//! for the library, warnings hidden by `#![allow(warnings)]`.
//!
//! Modules: each of the library's modules is a Rust module of its own
//! (the root, `r#mod`), and another module's declarations, or another
//! library's, are named by their paths, as Kotlin's are
//! (`crate::helpers::twice`, `modules::sum`, `temper_std::testing::Test`);
//! another module's `let`s and `var`s by their getters, so a read is
//! current. A module's tests are `#[test]` functions in a `tests` module
//! of its file ([`Translator::tests`]).

mod classes;
mod functions;
mod groups;
pub mod host;
mod nullables;

use crate::NotYet;
use crate::connected::{self, Connection, TypeConnection};
use crate::names::{RAW_KEYWORDS, static_name};
use crate::ops::{self, Spelling};
use crate::tree::{Bin, Block, Expr, Item, Stmt, Unary};
use classes::This;
use std::collections::{BTreeSet, HashMap, HashSet};
use temper_tmpl::analysis::{home, module_refs, module_state, reads_only_itself, walk};
use temper_tmpl::naming::{NameMap, snake_case};
use temper_tmpl::qname::{is_external, library_of};
use temper_tmpl::{
    DeclId, DeclKind, Facts, Module, Node, NodeId, Program, QNames, Scalar, TypeData, TypeId,
};

type R<T> = Result<T, NotYet>;

/// What only tests build.
const CFG_TEST: &str = "#[cfg(test)]";

fn not_yet<T>(what: impl Into<String>) -> R<T> {
    Err(NotYet::new(what))
}

/// What a place wants of the value written there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Want {
    /// A value of its own: a local that isn't `Copy` is cloned.
    Owned,
    /// A borrow will do, as for a method's receiver or `==`'s operands.
    Borrowed,
    /// Anything that displays as the value: a format string's argument,
    /// where a string literal may stay `&str`.
    Display,
    /// An argument for an `impl ToArcString` parameter, which takes
    /// `&str` as well as `Arc<String>`.
    IntoArc,
}

/// How a callable takes its parameters.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Params {
    /// A function's, or a static one's.
    Free,
    /// A method's, after `&self`.
    Method,
    /// A trait method's, after `&self`, with concrete types, as a trait
    /// object's methods must have: `Arc<String>`, not `impl ToArcString`.
    Trait,
}

/// An enclosing loop.
struct Frame {
    label: DeclId,
    /// A `do … while` with a `continue`, whose body is a labeled block
    /// that a `continue` leaves.
    labeled_body: bool,
    /// The loop's body, where its locals are assigned.
    body: NodeId,
}

pub struct Translator<'a> {
    p: &'a Program,
    names: &'a NameMap,
    qnames: QNames,
    /// Module `let`s kept in statics.
    statics: HashSet<DeclId>,
    /// The locals, parameters, and module `let`s that something reads;
    /// the others, of locals, private module `let`s, and parameters of
    /// what has a body ([`Translator::bodied`]), are named with a
    /// leading `_`, as Rust's `unused_variables` wants: one a folded
    /// null check left unread too (`temper_tmpl::null_checks`).
    read: HashSet<DeclId>,
    /// The parameters of functions, methods, and function literals,
    /// which have bodies, unlike an interface's abstract method's or a
    /// connected function's; not a test's `Test`, which what the backend
    /// writes for the test reads.
    bodied: HashSet<DeclId>,
    /// The module `let`s that the library's parts read, and those that
    /// the tests' parts read (`temper_tmpl::reach`): a static's getter is
    /// only for tests where only they read it, since it'd be dead code
    /// outside them, and isn't written where nothing reads it.
    reads: HashSet<DeclId>,
    test_reads: HashSet<DeclId>,
    /// Whether translating what only tests build: a test, or what only
    /// tests reach ([`Translator::for_tests`]), and the `use`s that
    /// needs.
    for_tests: bool,
    test_uses: BTreeSet<&'static str>,
    /// Module `let`s of an erased type, which aren't declared.
    erased: HashSet<DeclId>,
    /// `use`d names, as paths.
    uses: BTreeSet<&'static str>,
    /// Whether a read initializes the library on first use
    /// ([`initialized`](Self::initialized)), outside tests and in them,
    /// so the crate needs `init_on_first_use`.
    pub first_use: bool,
    pub first_use_in_tests: bool,
    /// Whether the code being translated returns a `Result`.
    bubbles: bool,
    /// The labels of the `orelse`s whose bodies run in place, in labeled
    /// blocks, innermost last, which a bubble breaks out of
    /// (`or_else_in_place`).
    orelse: Vec<String>,
    /// The enclosing loops, innermost last.
    loops: Vec<Frame>,
    /// Labels printed, by loop: each loop's, and a labeled body's.
    labels: HashMap<DeclId, String>,
    body_labels: HashMap<DeclId, String>,
    /// The module `var` or field read and written under one lock, and
    /// its guard's name.
    guard: Option<(DeclId, String)>,
    /// The function or init block being translated, which says what's
    /// assigned where.
    scope: NodeId,
    /// What's assigned in each scope asked about, a function, an init
    /// block, or a loop's body ([`assignments`]).
    assignments: HashMap<NodeId, Assignments>,
    /// The module being translated.
    here: DeclId,
    /// Whether in its `tests` module, which names its items `super::…`.
    pub(crate) in_tests: bool,
    /// What `this` is here.
    this: This,
    /// In a constructor before it makes its instance, the locals that
    /// hold fields it has set and reads again.
    ctor_fields: HashMap<DeclId, String>,
    /// Every class and interface, by declaration.
    classes: HashMap<DeclId, NodeId>,
    /// The fields whose getters and setters the module defines.
    getters: HashSet<DeclId>,
    setters: HashSet<DeclId>,
    /// The module's builders, for its `builders` module.
    builders: Vec<Item>,
    /// The classes the module constructs, the interfaces it makes
    /// handles of, and those whose default methods use `clone_boxed`.
    constructed: HashSet<DeclId>,
    wrapped: HashSet<DeclId>,
    boxed: HashSet<DeclId>,
    /// Nullable locals bound by `if let Some(x) = &x`, and whether
    /// they're `Copy`, so that `x` there is the value.
    narrowed: HashMap<DeclId, bool>,
    /// Type parameters written as other types, as an interface's in a
    /// class's `impl` of its trait.
    pub(crate) subst: HashMap<DeclId, TypeId>,
    /// Locals that function literals capture and that are assigned,
    /// which are cells ([`functions`]).
    cells: HashSet<DeclId>,
    /// Whether it runs `async` blocks, whose runner the crate's support
    /// module gives (`run_async`).
    pub(crate) runs_async: bool,
    /// The paths of the modules whose items take host code ([`host`]),
    /// so the crate declares their `_connected` modules.
    pub host_dirs: BTreeSet<String>,
    /// What code splits under ([`crate::tree::Limits`]): the variant's.
    pub limits: crate::tree::Limits,
    /// The group of local functions whose method is being translated
    /// ([`groups`]).
    group: Option<groups::GroupHere>,
    /// The module's `@fun` aliases that a type names, outside tests and
    /// in them, so a private one only conversions use (none named) is
    /// `#[allow(dead_code)]`.
    named_aliases: HashSet<DeclId>,
    named_aliases_in_tests: HashSet<DeclId>,
}

impl<'a> Translator<'a> {
    pub fn new(p: &'a Program, names: &'a NameMap) -> Translator<'a> {
        Translator {
            p,
            names,
            qnames: QNames::derive(p),
            statics: HashSet::new(),
            read: (0..p.nodes.len())
                .filter_map(|i| match p.nodes.get(NodeId(i as u32)) {
                    Node::Local { local } | Node::GetModuleLet { target: local } => Some(local),
                    _ => None,
                })
                .collect(),
            bodied: (0..p.nodes.len())
                .flat_map(|i| match p.nodes.get(NodeId(i as u32)) {
                    Node::Function { params, .. }
                    | Node::Method { params, .. }
                    | Node::FunctionLiteral { params, .. } => p.nodes.list(params).to_vec(),
                    _ => Vec::new(),
                })
                .filter_map(|n| match p.nodes.get(n) {
                    Node::Param { decl } => Some(decl),
                    _ => None,
                })
                .collect(),
            reads: module_reads(p, p.modules.iter().flat_map(library_roots)),
            test_reads: module_reads(p, p.modules.iter().flat_map(Module::test_roots)),
            for_tests: false,
            test_uses: BTreeSet::new(),
            erased: HashSet::new(),
            uses: BTreeSet::new(),
            first_use: false,
            first_use_in_tests: false,
            bubbles: false,
            orelse: Vec::new(),
            loops: Vec::new(),
            labels: HashMap::new(),
            body_labels: HashMap::new(),
            guard: None,
            scope: NodeId(0),
            here: DeclId::NONE,
            in_tests: false,
            this: This::None,
            ctor_fields: HashMap::new(),
            classes: classes::index(p),
            getters: HashSet::new(),
            setters: HashSet::new(),
            builders: Vec::new(),
            constructed: HashSet::new(),
            wrapped: HashSet::new(),
            boxed: HashSet::new(),
            narrowed: HashMap::new(),
            subst: HashMap::new(),
            assignments: HashMap::new(),
            cells: temper_tmpl::analysis::assigned_captures(p),
            runs_async: false,
            host_dirs: BTreeSet::new(),
            limits: crate::tree::LIMITS,
            group: None,
            named_aliases: HashSet::new(),
            named_aliases_in_tests: HashSet::new(),
        }
    }

    /// A module's path: the root's `crate::r#mod`, another's
    /// `crate::helpers::deep`, and another library's from its crate,
    /// as `modules::helpers` (its root, `modules`); `None` for core's.
    pub fn module_path(&self, module: DeclId) -> Option<String> {
        let p = self.p;
        let d = p.decls.get(module);
        if d.kind == DeclKind::Library {
            return (library_of(p, module) != "core").then(|| library_crate(p, p.name(module)));
        }
        let (start, path) = if d.owner.is_none() {
            let path = p.modules.iter().find(|m| m.decl == module)?.path.as_str();
            if path.is_empty() {
                return Some("crate::r#mod".into());
            }
            ("crate".to_string(), path)
        } else {
            (library_crate(p, p.name(d.owner)), p.name(module))
        };
        let mut out = start;
        for part in path.split('/').filter(|s| !s.is_empty()) {
            out.push_str("::");
            out.push_str(&module_name(part));
        }
        Some(out)
    }

    /// How code here names a module-level declaration: by its name in its
    /// own module (`super::` it from the tests), else by its path.
    fn top_path(&self, decl: DeclId) -> R<String> {
        let name = self.name(decl);
        let from = home(self.p, decl).unwrap_or(DeclId::NONE);
        if from == self.here {
            return Ok(if self.in_tests {
                format!("super::{name}")
            } else {
                name
            });
        }
        match self.module_path(from) {
            Some(path) => Ok(format!("{path}::{name}")),
            None => not_yet(format!("a path for {}", self.qname(decl))),
        }
    }

    /// Whether a declaration is another module's, or another library's
    /// (not core's).
    fn elsewhere(&self, decl: DeclId) -> bool {
        let from = home(self.p, decl).unwrap_or(DeclId::NONE);
        from != self.here && !(is_external(self.p, decl) && library_of(self.p, decl) == "core")
    }

    /// A static's path, `super::` it from the tests.
    fn static_path(&self, decl: DeclId) -> String {
        let stat = static_name(&self.name(decl));
        if self.in_tests {
            format!("super::{stat}")
        } else {
            stat
        }
    }

    /// A node's type.
    pub(crate) fn p_ty(&self, id: NodeId) -> TypeId {
        self.p.nodes.ty(id)
    }

    /// Whether a node's type is nullable.
    pub(crate) fn p_nullable(&self, id: NodeId) -> bool {
        self.p.types.is_nullable(self.p.nodes.ty(id))
    }

    pub(crate) fn node(&self, id: NodeId) -> Node {
        self.p.nodes.get(id)
    }

    fn name(&self, decl: DeclId) -> String {
        let name = self.names.get(decl);
        // A local, or a parameter of what has a body; one that only what
        // the backend writes for it reads, as a string's conversion,
        // reads it by this name too.
        let d = self.p.decls.get(decl);
        // A module `let` nothing reads is a local of the init too
        // (`types/list/operations`' `typed`, read only by `ignore`).
        let local = d.kind == DeclKind::Local
            || (d.kind == DeclKind::ModuleLet
                && !d.facts.contains(Facts::EXPORTED)
                && !temper_tmpl::qname::is_external(self.p, decl))
            || (d.kind == DeclKind::Param && self.bodied.contains(&decl));
        if local && !self.read.contains(&decl) && !name.is_empty() && !name.starts_with('_') {
            // A raw identifier's text, which isn't a keyword after `_`
            // (`r#match` gives `_match`).
            return format!("_{}", name.trim_start_matches("r#"));
        }
        name.to_string()
    }

    fn qname(&self, decl: DeclId) -> String {
        self.qnames
            .get(decl)
            .map(|q| q.to_string())
            .unwrap_or_default()
    }

    fn type_connection(&self, ty: TypeId) -> Option<TypeConnection> {
        match self.p.types.get(ty) {
            TypeData::Nominal { decl, .. } => connected::lookup_type(&self.qname(decl)),
            _ => None,
        }
    }

    /// Whether a node reads a declaration that isn't kept, or calls a
    /// function whose result isn't.
    pub(crate) fn is_erased(&self, id: NodeId) -> bool {
        match self.node(id) {
            Node::GetModuleLet { target } => self.erased.contains(&target),
            Node::CallFunction { callee, .. } => {
                matches!(
                    connected::lookup(&self.qname(callee)),
                    Some(Connection::Erased)
                )
            }
            _ => false,
        }
    }

    fn is_copy(&self, ty: TypeId) -> bool {
        match self.p.types.get(ty) {
            TypeData::Nullable(inner) => self.is_copy(inner),
            // A step's result, `Option<T>`, or its narrowed `T` or `()`.
            TypeData::Nominal { .. } if self.step_result(ty).is_some() => {
                (self.p.types.args(ty).iter()).all(|&t| self.is_copy(t))
            }
            TypeData::Nominal { .. } if self.type_qname(ty) == "core.type GeneratorResult" => {
                (self.p.types.args(ty).iter()).all(|&t| self.is_copy(t))
            }
            // `usize`, `Option<usize>`, and `()`.
            TypeData::Nominal { .. } => matches!(
                self.type_qname(ty).as_str(),
                "core.type StringIndex"
                    | "core.type StringIndexOption"
                    | "core.type NoStringIndex"
                    | "core.type Empty"
            ),
            t => matches!(
                t,
                TypeData::Scalar(
                    Scalar::Void
                        | Scalar::Boolean
                        | Scalar::Int32
                        | Scalar::Int64
                        | Scalar::Float64
                        | Scalar::Type
                )
            ),
        }
    }

    /// `::<A, B>`, a generic call's type arguments, all of them, where
    /// Rust can't infer them from the arguments `args`, as when a type
    /// parameter appears in no parameter's type, or only where the
    /// argument is `None` or left out, or a `None` is given where one
    /// appears (`analysis::infers_type_args_at`), or an empty list
    /// literal is given, whose `vec![]` says nothing of its items, or a
    /// function or function literal is given for a bare type parameter
    /// ([`Self::fresh_funs_for_type_params`]); otherwise nothing, leaving
    /// them to Rust.
    fn turbofish(
        &mut self,
        callee: DeclId,
        type_args: temper_tmpl::TypeArgs,
        args: &[NodeId],
    ) -> R<String> {
        let p = self.p;
        let empty_list = |&a: &NodeId| matches!(p.nodes.get(a), Node::ListLit { items } if p.nodes.list(items).is_empty());
        let fresh = self.fresh_funs_for_type_params(callee, args);
        if temper_tmpl::analysis::infers_type_args_at(p, callee, args)
            && !args.iter().any(empty_list)
            && !fresh
        {
            return Ok(String::new());
        }
        let mut texts = Vec::new();
        for &a in self.p.types.args_of(type_args) {
            texts.push(self.ty(a)?);
        }
        if texts.is_empty() {
            return Ok(String::new());
        }
        Ok(format!("::<{}>", texts.join(", ")))
    }

    /// A type as Rust writes it.
    fn ty(&mut self, ty: TypeId) -> R<String> {
        Ok(match self.p.types.get(ty) {
            // `temper_tmpl::nevers` made each `Never<T>` the `T` it stands
            // for, as this profile has no bottom type.
            TypeData::Never(t) => return self.ty(t),
            TypeData::Scalar(s) => match s {
                Scalar::Void => "()",
                Scalar::Boolean => "bool",
                Scalar::Int32 => "i32",
                Scalar::Int64 => "i64",
                Scalar::Float64 => "f64",
                Scalar::String => {
                    self.uses.insert("std::sync::Arc");
                    "Arc<String>"
                }
                Scalar::AnyValue => "temper_core::AnyValue",
                Scalar::Type => "std::any::TypeId",
            }
            .to_string(),
            // A `@fun` interface is its alias of its function type.
            TypeData::Nominal { decl, args } if self.fun_alias(decl) => {
                match self.in_tests || self.for_tests {
                    true => self.named_aliases_in_tests.insert(decl),
                    false => self.named_aliases.insert(decl),
                };
                let mut texts = Vec::new();
                for &a in self.p.types.list(args) {
                    texts.push(self.ty(a)?);
                }
                let path = self.top_path(decl)?;
                match texts.is_empty() {
                    true => path,
                    false => format!("{path}<{}>", texts.join(", ")),
                }
            }
            TypeData::Nominal { decl, .. } if self.p.decls.get(decl).facts.contains(Facts::FUN) => {
                // Core's, or one with a type parameter its function type
                // doesn't name, is its function type, as Kotlin's.
                match self.fun_sig(ty) {
                    Some(sig) => self.fn_type(sig)?,
                    None => return not_yet("a @fun interface's signature"),
                }
            }
            TypeData::Nominal { decl, args } => {
                let mut texts = Vec::new();
                for &a in self.p.types.list(args) {
                    texts.push(self.ty(a)?);
                }
                let path = if self.connected_type(decl) {
                    // std's, connected to the runtime's own type.
                    let key = temper_tmpl::qname::std_key(self.p, decl);
                    match key.as_deref().and_then(connected::std_type) {
                        Some(path) => path.into(),
                        None => return not_yet(format!("a type for {key:?}")),
                    }
                } else if self.elsewhere(decl) || self.own(decl) {
                    self.top_path(decl)?
                } else {
                    match self.qname(decl).as_str() {
                        "core.type List" => "temper_core::List".into(),
                        "core.type Listed" => "temper_core::Listed".into(),
                        "core.type ListBuilder" => "temper_core::ListBuilder".into(),
                        "core.type Map" => "temper_core::Map".into(),
                        "core.type Mapped" => "temper_core::Mapped".into(),
                        "core.type MapBuilder" => "temper_core::MapBuilder".into(),
                        // A tuple, as Kotlin's.
                        "core.type Pair" => return Ok(format!("({})", texts.join(", "))),
                        // String indices are byte offsets, and no index is
                        // `None`, as Kotlin's.
                        "core.type StringIndex" => return Ok("usize".into()),
                        "core.type StringIndexOption" => return Ok("Option<usize>".into()),
                        "core.type NoStringIndex" | "core.type Empty" => return Ok("()".into()),
                        "core.type StringBuilder" => {
                            self.uses.insert("std::sync::Arc");
                            return Ok("Arc<std::sync::RwLock<String>>".into());
                        }
                        "core.type Promise" => "temper_core::Promise".into(),
                        "core.type PromiseBuilder" => "temper_core::PromiseBuilder".into(),
                        "core.type SafeGenerator" => "temper_core::SafeGenerator".into(),
                        // A generator's step's result: `Some(value)`, or
                        // `None` when it's done, as Kotlin's.
                        "core.type GeneratorResult" => {
                            return Ok(format!("Option<{}>", texts.join(", ")));
                        }
                        // Narrowed by an `is` check: the value itself, or
                        // nothing (`step_result`).
                        "core.type ValueResult" => return Ok(texts.join(", ")),
                        "core.type DoneResult" => return Ok("()".into()),
                        q => return not_yet(format!("a type for {q}")),
                    }
                };
                if texts.is_empty() {
                    path
                } else {
                    format!("{path}<{}>", texts.join(", "))
                }
            }
            TypeData::Function { .. } => self.fn_type(ty)?,
            TypeData::Nullable(inner) => format!("Option<{}>", self.ty(inner)?),
            TypeData::TypeParam { decl } => match self.subst.get(&decl) {
                Some(&t) => {
                    let saved = self.subst.remove(&decl);
                    let text = self.ty(t);
                    if let Some(s) = saved {
                        self.subst.insert(decl, s);
                    }
                    text?
                }
                None => self.p.name(decl).to_string(),
            },
        })
    }

    /// A generic declaration's type parameters, declared with their
    /// bounds (`<T: Clone + Send + Sync + 'static>`, as Kotlin's), and as
    /// used (`<T>`); both empty if it has none. A bound that's an
    /// interface is its trait; one that's a class (whose only instances
    /// are its own, since classes aren't extended) converts `Into` it;
    /// `MapKey` is `Eq + Hash`, and core's `Listed` and `Mapped` are their
    /// traits (`ListedTrait<T>`), which lists and maps implement.
    pub(crate) fn type_params(&mut self, decl: DeclId) -> R<(String, String)> {
        let p = self.p;
        let params = p.decls.type_params(decl).to_vec();
        if params.is_empty() {
            return Ok((String::new(), String::new()));
        }
        let mut decls = Vec::new();
        let mut uses = Vec::new();
        for t in params {
            let name = p.name(t).to_string();
            let mut bounds = vec![
                "Clone".to_string(),
                "Send".into(),
                "Sync".into(),
                "'static".into(),
            ];
            for b in transitive_bounds(p, t) {
                // Every type is an `AnyValue`'s, and another type
                // parameter's values convert to it as a class's do.
                if b == TypeId::ANY_VALUE {
                    continue;
                }
                if let TypeData::TypeParam { .. } = p.types.get(b) {
                    bounds.push(format!("Into<{}>", self.ty(b)?));
                    continue;
                }
                let Some(bd) = temper_tmpl::analysis::nominal_decl(p, b) else {
                    return not_yet("a type parameter bounded by a non-class");
                };
                if self.qname(bd) == "core.type MapKey" {
                    bounds.push("Eq".into());
                    bounds.push("std::hash::Hash".into());
                    continue;
                }
                // Core's `Listed` and `Mapped` are traits, as interfaces are.
                let traits = matches!(
                    self.qname(bd).as_str(),
                    "core.type Listed" | "core.type Mapped"
                );
                if !traits && !self.own(bd) && !self.elsewhere(bd) {
                    return not_yet(format!("a type parameter bounded by {}", self.qname(bd)));
                }
                let ty = self.ty(b)?;
                match p.decls.get(bd).kind {
                    DeclKind::Interface => {
                        let (path, args) = match ty.split_once('<') {
                            Some((path, args)) => (path.to_string(), format!("<{args}")),
                            None => (ty, String::new()),
                        };
                        bounds.insert(0, format!("{path}Trait{args}"));
                    }
                    _ => bounds.push(format!("Into<{ty}>")),
                }
            }
            decls.push(format!("{name}: {}", bounds.join(" + ")));
            uses.push(name);
        }
        Ok((
            format!("<{}>", decls.join(", ")),
            format!("<{}>", uses.join(", ")),
        ))
    }

    /// The extra bounds of a declaration's type parameters, beyond
    /// `Clone + Send + Sync + 'static`, as a `where` clause, or empty.
    pub(crate) fn extra_bounds(&mut self, decl: DeclId) -> R<String> {
        let (decls, _) = self.type_params(decl)?;
        let inner = (decls.strip_prefix('<'))
            .and_then(|d| d.strip_suffix('>'))
            .unwrap_or_default();
        let mut clauses = Vec::new();
        for part in split_top(inner) {
            let (name, bounds) = part.split_once(": ").unwrap_or((part, ""));
            let extra: Vec<&str> = bounds
                .split(" + ")
                .filter(|b| !matches!(*b, "Clone" | "Send" | "Sync" | "'static"))
                .collect();
            if !extra.is_empty() {
                clauses.push(format!("{name}: {}", extra.join(" + ")));
            }
        }
        Ok(if clauses.is_empty() {
            String::new()
        } else {
            format!(" where {}", clauses.join(", "))
        })
    }

    /// Whether a call gives a function or function literal for a bare
    /// type parameter (`same(f)` for `same<U>(x: U?)`), where `Arc::new(f)`
    /// keeps `f`'s own type and Rust infers that, not the `Arc<dyn Fn…>`
    /// it would coerce to. (A list literal with one says its item type
    /// itself.) `args` is aligned with the callee's last parameters.
    fn fresh_funs_for_type_params(&self, callee: DeclId, args: &[NodeId]) -> bool {
        let p = self.p;
        let Some(sig) = p.signature(callee) else {
            return false;
        };
        let bare =
            |t: TypeId| matches!(p.types.get(p.types.non_null(t)), TypeData::TypeParam { .. });
        let skip = sig.params.len().saturating_sub(args.len());
        let given = args
            .iter()
            .skip(args.len().saturating_sub(sig.params.len()));
        (sig.params[skip..].iter().zip(given)).any(|(&t, &a)| bare(t) && self.fresh_fun(a))
    }

    /// Whether a `let` of a nullable type takes a function or function
    /// literal, whose `Some(Arc::new(f))` coerces to the `Arc<dyn Fn…>`
    /// only where the `let` names its type.
    fn optional_fun(&self, ty: TypeId, value: NodeId) -> bool {
        self.p.types.non_null(ty) != ty && self.fresh_fun(value)
    }

    /// Whether a value is a function or function literal, as `Arc::new(f)`
    /// has `f`'s own type until something wants an `Arc<dyn Fn…>`.
    fn fresh_fun(&self, value: NodeId) -> bool {
        let p = self.p;
        match p.nodes.get(value) {
            Node::FunctionRef { .. } | Node::FunctionLiteral { .. } => true,
            Node::ToFun { value } | Node::FromFun { value } | Node::AsNullable { value } => {
                self.fresh_fun(value)
            }
            _ => false,
        }
    }

    /// Whether a value is an `if` with a function literal for a branch,
    /// whose closures differ in type unless the `let` gives the one
    /// they coerce to, `Arc<dyn Fn…>`.
    fn branch_literals(&self, value: NodeId) -> bool {
        let p = self.p;
        let literal = |id: NodeId| match p.nodes.get(id) {
            Node::FunctionLiteral { .. } => true,
            Node::IfValue { .. } | Node::ToFun { .. } | Node::FromFun { .. } => {
                self.branch_literals(id)
            }
            _ => false,
        };
        match p.nodes.get(value) {
            Node::IfValue { then, els, .. } => literal(then) || literal(els),
            Node::ToFun { value } | Node::FromFun { value } => self.branch_literals(value),
            _ => false,
        }
    }

    /// Whether a type is one of core's with type arguments, or a generic
    /// class's or interface's, whose `let`s Rust may need annotated.
    pub(crate) fn has_args(&self, ty: TypeId) -> bool {
        match self.p.types.get(ty) {
            TypeData::Nominal { args, .. } => !self.p.types.list(args).is_empty(),
            TypeData::Nullable(inner) => self.has_args(inner),
            _ => false,
        }
    }

    /// The qname of a type's class or interface, if it has one.
    pub(crate) fn type_qname(&self, ty: TypeId) -> String {
        match self.p.types.get(ty) {
            TypeData::Nominal { decl, .. } => self.qname(decl),
            _ => String::new(),
        }
    }

    /// `Arc::new(e)`.
    pub(crate) fn arc(&mut self, e: Expr) -> Expr {
        self.uses.insert("std::sync::Arc");
        Expr::path("Arc::new").call(vec![e])
    }

    /// The module's items, and its `use`s first.
    pub fn module(&mut self, module: &Module) -> R<Vec<Item>> {
        let p = self.p;
        self.here = module.decl;
        self.uses.clear();
        self.test_uses.clear();
        // Which module `let`s are erased, and which are statics: those
        // that functions and tests use, and the library's that the test
        // init reads, whose init locals would be unused without tests.
        let mut state = module_state(p, module);
        for d in Translator::class_refs(p, module) {
            if p.decls.get(d).kind == DeclKind::ModuleLet {
                state.used_by_functions.insert(d);
            }
        }
        self.getters.clear();
        self.setters.clear();
        self.builders.clear();
        self.constructed.clear();
        self.wrapped.clear();
        self.boxed.clear();
        self.plan_accessors(module);
        for &test in &module.tests {
            for d in module_refs(p, test) {
                if p.decls.get(d).kind == DeclKind::ModuleLet {
                    state.used_by_functions.insert(d);
                }
            }
        }
        // Those this backend takes from host code.
        let mut host = HashSet::new();
        for item in module.all_items() {
            match p.nodes.get(item) {
                Node::ModuleLet { decl } => {
                    if self.type_connection(p.decls.get(decl).ty) == Some(TypeConnection::Erased) {
                        self.erased.insert(decl);
                    } else if state.used_by_functions.contains(&decl)
                        || p.decls.get(decl).facts.contains(Facts::EXPORTED)
                        || !state.initialized_at_top.contains(&decl)
                        || (self.test_reads.contains(&decl) && module.items.contains(&item))
                    {
                        self.statics.insert(decl);
                    }
                }
                Node::Function { decl, .. }
                | Node::BodilessFunction { decl, .. }
                | Node::Class { decl, .. }
                    if self.takes_host(module, decl)? =>
                {
                    host.insert(decl);
                }
                // std's, which its support code has (`send_request`).
                Node::BodilessFunction { decl, .. }
                    if temper_tmpl::qname::by_connection(
                        p,
                        decl,
                        crate::connected::connects_std,
                    ) => {}
                Node::BodilessFunction { decl, .. } => {
                    return not_yet(format!("a connected function, {}", p.name(decl)));
                }
                _ => {}
            }
        }

        self.named_aliases.clear();
        self.named_aliases_in_tests.clear();
        let init = self.init(module.init, module.test_init)?;
        let mut made = Vec::new();
        for item in module.all_items() {
            let tests = module.test_items.contains(&item);
            made.push(match tests {
                true => (
                    item,
                    tests,
                    self.for_tests(|t| t.item(module, item, &host))?,
                ),
                false => (item, tests, self.item(module, item, &host)?),
            });
        }
        // The tests first, as the attributes need every alias they name.
        let tests = self.tests(module)?;
        let mut items = vec![init];
        for (item, tests, made) in made {
            let attrs = self.item_attrs(item, tests);
            items.extend(made.into_iter().map(|made| attributed(&attrs, made)));
        }
        if !self.builders.is_empty() {
            let mut inner = vec![Item::Use("super::*".into())];
            inner.append(&mut self.builders);
            items.push(Item::InlineMod {
                vis: "pub",
                name: "builders".into(),
                items: inner,
            });
        }
        // The `use`s, and those only tests build use.
        let mut uses = use_items(&self.uses);
        let test_uses = use_items(&self.test_uses.difference(&self.uses).copied().collect());
        uses.extend(test_uses.into_iter().map(|u| attributed(&[CFG_TEST], u)));
        uses.extend(items);
        uses.extend(tests);
        Ok(uses)
    }

    /// What a module's item is written as.
    fn item(&mut self, module: &Module, item: NodeId, host: &HashSet<DeclId>) -> R<Vec<Item>> {
        Ok(match self.p.nodes.get(item) {
            Node::Function { decl, params, .. } | Node::BodilessFunction { decl, params }
                if host.contains(&decl) =>
            {
                vec![self.host_wrapper(module, item, decl, params)?]
            }
            Node::Class { decl, .. } if host.contains(&decl) => {
                vec![self.host_class(module, decl)]
            }
            Node::Function { .. } => vec![self.function(item)?],
            Node::ModuleLet { decl } if self.statics.contains(&decl) => self.static_items(decl)?,
            // A `@fun` interface is an alias of its function type, or where
            // it can't be, only its function type.
            Node::Interface { decl, .. } if self.fun_alias(decl) => {
                let Some(apply) = temper_tmpl::analysis::fun_apply(self.p, decl) else {
                    return not_yet("a @fun interface without its apply");
                };
                let ty = self.fn_parts(self.p.decls.get(apply).ty)?;
                let names: Vec<&str> = (self.p.decls.type_params(decl).iter())
                    .map(|&t| self.p.name(t))
                    .collect();
                vec![Item::TypeAlias {
                    doc: fun_alias_doc(self.p, apply),
                    vis: self.vis(decl),
                    name: self.name(decl),
                    generics: match names.is_empty() {
                        true => String::new(),
                        false => format!("<{}>", names.join(", ")),
                    },
                    ty,
                }]
            }
            Node::Interface { decl, .. } if self.p.decls.get(decl).facts.contains(Facts::FUN) => {
                Vec::new()
            }
            // std's connected to the runtime's own type (`Queue`).
            Node::Class { decl, .. } if self.connected_type(decl) => Vec::new(),
            Node::Class { .. } => self.class(item)?,
            Node::Interface { .. } => self.interface(item)?,
            _ => Vec::new(),
        })
    }

    /// Whether a class is std's, connected to a type of the runtime's
    /// own (`qname::connected_type`), as `Queue` is `temper_core::Queue`.
    fn connected_type(&self, decl: DeclId) -> bool {
        temper_tmpl::qname::connected_type(self.p, decl, crate::connected::connects_std)
    }

    /// `f`'s result, translating what only tests build, whose `use`s
    /// are only for tests too where nothing else needs them.
    fn for_tests<T>(&mut self, f: impl FnOnce(&mut Self) -> T) -> T {
        let outer = std::mem::take(&mut self.uses);
        self.for_tests = true;
        let made = f(self);
        self.for_tests = false;
        let inner = std::mem::replace(&mut self.uses, outer);
        self.test_uses.extend(inner);
        made
    }

    /// The attributes of what an item is written as: `#[cfg(test)]` for
    /// what only tests reach (`temper_tmpl::reach`), and
    /// `#[allow(dead_code)]` for what's kept for host code (`@keep`, and
    /// `@keepTest` for the tests'), which Temper code may not use, unless
    /// it's exported, and for a private `@fun` alias no type names, as
    /// where only conversions use it.
    fn item_attrs(&self, item: NodeId, tests: bool) -> Vec<&'static str> {
        let decl = match self.p.nodes.get(item) {
            Node::Function { decl, .. }
            | Node::BodilessFunction { decl, .. }
            | Node::ModuleLet { decl }
            | Node::Class { decl, .. }
            | Node::Interface { decl, .. } => decl,
            _ => return Vec::new(),
        };
        let facts = self.p.decls.get(decl).facts;
        let mut attrs = Vec::new();
        if tests {
            attrs.push(CFG_TEST);
        }
        let kept = facts.contains(Facts::KEEP) || facts.contains(Facts::KEEP_TEST);
        let unnamed_alias = facts.contains(Facts::FUN)
            && self.fun_alias(decl)
            && !self.named_aliases.contains(&decl)
            && !(tests && self.named_aliases_in_tests.contains(&decl));
        if (kept || unnamed_alias) && !facts.contains(Facts::EXPORTED) {
            attrs.push("#[allow(dead_code)]");
        }
        attrs
    }

    /// A module's tests, as Kotlin's: each a `#[test]` function that
    /// initializes the library and std, makes std's `Test`, runs the
    /// test's body, which may bubble, and ends with `soft_fail_to_hard`,
    /// which fails it if the `Test` has failures. Named for the test, in
    /// snake case, ASCII letters, digits, and `_` only.
    fn tests(&mut self, module: &Module) -> R<Option<Item>> {
        if module.tests.is_empty() {
            return Ok(None);
        }
        let p = self.p;
        let outer = std::mem::take(&mut self.uses);
        self.in_tests = true;
        let mut tests = Vec::new();
        let mut used = BTreeSet::new();
        for &test in &module.tests {
            let Node::Test {
                name, params, body, ..
            } = p.nodes.get(test)
            else {
                continue;
            };
            let [param] = p.nodes.list(params)[..] else {
                return not_yet("a test without one parameter");
            };
            let Node::Param { decl: param } = p.nodes.get(param) else {
                return not_yet("a test's parameter");
            };
            let class = match p.types.get(p.decls.get(param).ty) {
                TypeData::Nominal { decl, .. } if self.elsewhere(decl) => self.top_path(decl)?,
                _ => return not_yet("a test's parameter that isn't std's Test"),
            };
            let std = class.split("::").next().unwrap_or_default().to_string();
            self.begin(test, true);
            let mut stmts = vec![
                Stmt::Expr(
                    Expr::path("crate::init")
                        .call(vec![Expr::path("None")])
                        .try_(),
                ),
                Stmt::Expr(
                    Expr::path(format!("{std}::init"))
                        .call(vec![Expr::path("None")])
                        .try_(),
                ),
            ];
            let var = self.name(param);
            stmts.push(Stmt::Let {
                name: var.clone(),
                mutable: false,
                ty: None,
                value: Some(Expr::path(format!("{class}::new")).call(Vec::new())),
            });
            self.block_into(body, &mut stmts)?;
            let tail = Expr::path(var).method("soft_fail_to_hard", Vec::new());
            let name = test_name(p.strings.get(name), &mut used);
            tests.push((name, Block::new(stmts, Some(tail))));
        }
        self.in_tests = false;
        let inner = std::mem::replace(&mut self.uses, outer);
        Ok(Some(Item::Tests {
            uses: inner.iter().map(|u| u.to_string()).collect(),
            tests,
        }))
    }

    /// Whether a `@fun` interface is a `type` alias of its function type,
    /// `pub type IntOp = Arc<dyn Fn(i32) -> i32 + Send + Sync>;`, so host
    /// code passes any closure in an `Arc`: all but core's, and one with
    /// a type parameter its `apply` doesn't name, which an alias can't
    /// have.
    pub(crate) fn fun_alias(&self, decl: DeclId) -> bool {
        let p = self.p;
        if !p.decls.get(decl).facts.contains(Facts::FUN)
            || (is_external(p, decl) && library_of(p, decl) == "core")
        {
            return false;
        }
        let Some(s) = (temper_tmpl::analysis::fun_apply(p, decl)).and_then(|a| p.signature(a))
        else {
            return false;
        };
        (temper_tmpl::analysis::type_param_types(p, decl).iter()).all(|&t| {
            p.types.mentions(s.result, t) || s.params.iter().any(|&x| p.types.mentions(x, t))
        })
    }

    fn vis(&self, decl: DeclId) -> &'static str {
        if self.p.decls.get(decl).facts.contains(Facts::EXPORTED) {
            "pub"
        } else {
            "pub(crate)"
        }
    }

    /// `vis`, with clippy's `extra_unused_type_parameters` allowed where
    /// a type parameter of function or method `decl` appears in neither
    /// its parameters' types nor its result's as Rust writes them, as
    /// Temper allows
    /// (`CONTEXT` in `combine<CONTEXT extends Context, T>(x: T): T`),
    /// which its calls spell out ([`Translator::turbofish`]).
    pub(crate) fn allow_unused_type_params(&self, decl: DeclId, vis: &'static str) -> &'static str {
        let p = self.p;
        let Some(sig) = p.signature(decl) else {
            return vis;
        };
        // As hosts see them: a `@fun` interface's alias only by its
        // `apply`, which needn't use its type parameters (`Tagged<T>`).
        let unused = (temper_tmpl::analysis::type_param_types(p, decl).iter()).any(|&f| {
            let host = |t| temper_tmpl::analysis::host_mentions(p, t, f);
            !host(sig.result) && !sig.params.iter().any(|&t| host(t))
        });
        match (unused, vis) {
            (true, "pub") => "#[allow(clippy::extra_unused_type_parameters)]\npub",
            (true, "pub(crate)") => "#[allow(clippy::extra_unused_type_parameters)]\npub(crate)",
            (true, "") => "#[allow(clippy::extra_unused_type_parameters)]\n",
            _ => vis,
        }
    }

    /// A module `let`'s static and its getter: only for tests where only
    /// they read it, and none where nothing reads it, as when only
    /// functions write it.
    fn static_items(&mut self, decl: DeclId) -> R<Vec<Item>> {
        let d = self.p.decls.get(decl);
        let ty = self.ty(d.ty)?;
        let name = self.name(decl);
        let stat = static_name(&name);
        let var = d.facts.contains(Facts::VAR);
        let (static_ty, value) = if var {
            self.uses.insert("std::sync::RwLock");
            (
                format!("RwLock<Option<{ty}>>"),
                Expr::path("RwLock::new").call(vec![Expr::path("None")]),
            )
        } else {
            self.uses.insert("std::sync::OnceLock");
            (
                format!("OnceLock<{ty}>"),
                Expr::path("OnceLock::new").call(Vec::new()),
            )
        };
        let mut items = vec![Item::Static {
            vis: "",
            name: stat.clone(),
            ty: static_ty,
            value,
        }];
        let tests_only = if d.facts.contains(Facts::EXPORTED) || self.reads.contains(&decl) {
            false
        } else if self.test_reads.contains(&decl) {
            true
        } else {
            return Ok(items);
        };
        let copy = self.is_copy(d.ty);
        let read = if var {
            let read = Expr::path(&stat)
                .method("read", Vec::new())
                .method("unwrap", Vec::new());
            let read = if copy {
                Expr::unary(Unary::Deref, read)
            } else {
                read.method("clone", Vec::new())
            };
            self.initialized(Block::of(read), tests_only)
        } else {
            let get = self.initialized(
                Block::of(Expr::path(&stat).method("get", Vec::new())),
                tests_only,
            );
            if copy {
                Expr::unary(Unary::Deref, get)
            } else {
                get.method("clone", Vec::new())
            }
        };
        let getter = Item::Fn {
            vis: self.vis(decl),
            name,
            params: Vec::new(),
            result: Some(ty),
            body: Block::of(read),
        };
        // What only tests reach is all for tests already.
        items.push(match tests_only && !self.for_tests {
            true => attributed(&[CFG_TEST], getter),
            false => getter,
        });
        Ok(items)
    }

    /// `crate::support::initialized(|| read)`: the value `read` gives, an
    /// `Option`, through `temper_core::initialized(|| read,
    /// crate::init_on_first_use)`, which initializes the library first
    /// where it's `None`, as Kotlin's, so users needn't call `init`; a
    /// read while the library initializes, of a value not set yet,
    /// panics. Where Kotlin's reads a value as soon as it's set, the
    /// crate's `initialized` waits for the library's whole init on other
    /// threads (`lib.rs`, `SUPPORT_FIRST`). `test` if only tests read it.
    pub(crate) fn initialized(&mut self, read: Block, test: bool) -> Expr {
        match test || self.in_tests || self.for_tests {
            true => self.first_use_in_tests = true,
            false => self.first_use = true,
        }
        Expr::path("crate::support::initialized").call(vec![Expr::Closure(Vec::new(), read)])
    }

    /// `init`, which runs the init block once, as Kotlin's, and then,
    /// in a block only tests build, the test init, which continues it in
    /// its scope (`temper_tmpl::reach`), unless the init never finishes.
    fn init(&mut self, block: NodeId, test_init: Option<NodeId>) -> R<Item> {
        self.uses.insert("std::sync::OnceLock");
        self.begin(block, true);
        let mut stmts = Vec::new();
        self.block_into(block, &mut stmts)?;
        if let Some(test_init) = test_init.filter(|_| !crate::tree::diverges(&stmts)) {
            let mut tests = Vec::new();
            self.for_tests(|t| t.block_into(test_init, &mut tests))?;
            stmts.push(Stmt::TestsOnly(Block::new(tests, None)));
        }
        let result = "temper_core::Result<()>".to_string();
        // No `Ok(())` after an init that fails on every path (rustc's
        // `unreachable_code`), as `semantics/broken`'s.
        let tail = match stmts.last() {
            _ if !crate::tree::diverges(&stmts) => Some(Expr::path("()").ok()),
            // `Err(…)` as its value, not `return Err(…);` (clippy's
            // `needless_return`).
            Some(Stmt::Return(Some(_))) => match stmts.pop() {
                Some(Stmt::Return(e)) => e,
                _ => None,
            },
            _ => None,
        };
        let run = Expr::Closure(
            Vec::new(),
            Block::new(crate::tree::group_runs(stmts, &self.limits), tail),
        );
        let call = Expr::path("INIT_ONCE")
            .method("get_or_init", vec![run])
            .method("clone", Vec::new());
        Ok(Item::Fn {
            vis: "pub(crate)",
            name: "init".into(),
            params: Vec::new(),
            result: Some(result.clone()),
            body: Block::new(
                vec![Stmt::Static {
                    name: "INIT_ONCE".into(),
                    ty: format!("OnceLock<{result}>"),
                    value: Expr::path("OnceLock::new").call(Vec::new()),
                }],
                Some(call),
            ),
        })
    }

    /// Starts translating a function or the init block.
    fn begin(&mut self, scope: NodeId, bubbles: bool) {
        self.scope = scope;
        self.bubbles = bubbles;
        self.orelse.clear();
        self.loops.clear();
        self.labels.clear();
        self.body_labels.clear();
        self.plan_labels(scope);
    }

    fn function(&mut self, item: NodeId) -> R<Item> {
        let Node::Function { decl, params, body } = self.p.nodes.get(item) else {
            return not_yet("a function that isn't one");
        };
        let (params, result, body) = self.callable(item, decl, params, body, Params::Free)?;
        let (generics, _) = self.type_params(decl)?;
        Ok(Item::Fn {
            vis: self.allow_unused_type_params(decl, self.vis(decl)),
            name: format!("{}{generics}", self.name(decl)),
            params,
            result,
            body,
        })
    }

    /// A function's or method's parameters, written out, result, and
    /// body.
    pub(crate) fn callable(
        &mut self,
        item: NodeId,
        decl: DeclId,
        params: temper_tmpl::Kids,
        body: NodeId,
        style: Params,
    ) -> R<(Vec<String>, Option<String>, Block)> {
        let p = self.p;
        let Some(sig) = p.signature(decl) else {
            return not_yet("a function without a signature");
        };
        self.begin(item, sig.bubbles);
        let mut ps = Vec::new();
        if style != Params::Free {
            ps.push("&self".to_string());
        }
        let mut stmts = Vec::new();
        self.params_into(item, params, style, &mut ps, &mut stmts)?;
        self.block_into(body, &mut stmts)?;
        let void = sig.result == TypeId::VOID;
        let result = if void {
            None
        } else {
            Some(self.ty(sig.result)?)
        };
        let (result, body) = self.finish_body(stmts, result, void);
        Ok((ps, result, body))
    }

    /// Parameters written out, and the statements that make a string's
    /// an `Arc<String>`.
    pub(crate) fn params_into(
        &mut self,
        item: NodeId,
        params: temper_tmpl::Kids,
        style: Params,
        ps: &mut Vec<String>,
        stmts: &mut Vec<Stmt>,
    ) -> R<()> {
        let p = self.p;
        for &param in p.nodes.list(params) {
            let Node::Param { decl: d } = p.nodes.get(param) else {
                continue;
            };
            let name = self.name(d);
            let ty = p.decls.get(d).ty;
            let mutable = self.assigned(item, d) >= 1;
            // A conversion only for a parameter something reads or sets.
            let converts = mutable || self.read.contains(&d);
            let held = stmts.len();
            if ty == TypeId::STRING && style != Params::Trait {
                // As Kotlin's: callers may pass `&str` or `Arc<String>`.
                self.uses.insert("temper_core::ToArcString");
                ps.push(format!("{name}: impl ToArcString"));
                stmts.push(Stmt::Let {
                    name: name.clone(),
                    mutable,
                    ty: None,
                    value: Some(Expr::path(&name).method("to_arc_string", Vec::new())),
                });
            } else if self.is_nullable_string(ty) && style != Params::Trait {
                // As Kotlin's: `Option<impl ToArcString>`, mapped.
                self.uses.insert("temper_core::ToArcString");
                ps.push(format!("{name}: Option<impl ToArcString>"));
                let to_arc = Expr::Closure(
                    vec!["x".into()],
                    Block::of(Expr::path("x").method("to_arc_string", Vec::new())),
                );
                stmts.push(Stmt::Let {
                    name: name.clone(),
                    mutable,
                    ty: None,
                    value: Some(Expr::path(&name).method("map", vec![to_arc])),
                });
            } else if let (Some(conv), false) = (self.list_param(ty), style == Params::Trait) {
                // As Kotlin's: `impl temper_core::ToList<T>`, converted.
                let elem = self.ty(self.p.types.args(ty)[0])?;
                let (to, method) = conv;
                ps.push(format!("{name}: impl temper_core::{to}<{elem}>"));
                stmts.push(Stmt::Let {
                    name: name.clone(),
                    mutable,
                    ty: None,
                    value: Some(Expr::path(&name).method(method, Vec::new())),
                });
            } else {
                let m = if mutable { "mut " } else { "" };
                ps.push(format!("{m}{name}: {}", self.ty(ty)?));
            }
            if !converts {
                stmts.truncate(held);
            }
        }
        Ok(())
    }

    /// For a parameter of core's `List` or `Listed`, the trait it takes
    /// instead and its conversion, as Kotlin's.
    pub(crate) fn list_param(&self, ty: TypeId) -> Option<(&'static str, &'static str)> {
        match self.type_qname(ty).as_str() {
            "core.type List" => Some(("ToList", "to_list")),
            "core.type Listed" => Some(("ToListed", "to_listed")),
            _ => None,
        }
    }

    /// A body's statements as a function's block, ending in its value
    /// where it can, and its result type, a `Result` if it bubbles.
    pub(crate) fn finish_body(
        &mut self,
        mut stmts: Vec<Stmt>,
        mut result: Option<String>,
        void: bool,
    ) -> (Option<String>, Block) {
        // A block that ends the function needn't end before it does.
        if let Some(Stmt::Block(b)) = stmts.last() {
            if b.tail.is_none() {
                let Some(Stmt::Block(b)) = stmts.pop() else {
                    unreachable!()
                };
                stmts.extend(b.stmts);
            }
        }
        let mut tail = tail_of(&mut stmts);
        if let Some(Stmt::Return(None)) = stmts.last() {
            stmts.pop();
        }
        // `let x = e; x` is `e`, as clippy wants.
        if let (
            Some(Stmt::Let {
                name,
                value: Some(_),
                ..
            }),
            Some(Expr::Path(read)),
        ) = (stmts.last(), &tail)
        {
            if name == read {
                if let Some(Stmt::Let { value, .. }) = stmts.pop() {
                    tail = value;
                }
            }
        }
        tail = tail.map(tail_returns);
        if self.bubbles {
            result = Some(format!(
                "temper_core::Result<{}>",
                result.unwrap_or_else(|| "()".into())
            ));
            if void && tail.is_none() {
                tail = Some(Expr::path("()").ok());
            }
        }
        (result, Block::new(stmts, tail))
    }

    /// How many times `decl` may be assigned on one path through `id`: 0,
    /// 1, or 2 for more, or for any assignment in a loop. Counted for
    /// every declaration at once, and kept, so a function with many
    /// locals takes linear time.
    fn assigned(&mut self, id: NodeId, decl: DeclId) -> u32 {
        if let Some(counts) = self.assignments.get(&id) {
            return counts.get(&decl).copied().unwrap_or(0);
        }
        let counts = assignments(self, id);
        let n = counts.get(&decl).copied().unwrap_or(0);
        self.assignments.insert(id, counts);
        n
    }

    /// Whether `id` assigns a local, or a module `var` that's a local of
    /// the init ([`Translator::plain_local`]), its own value (`a = a;`),
    /// which does nothing, so it's left out, as newer rustc's `dead_code`
    /// wants.
    fn self_assignment(&self, id: NodeId) -> bool {
        match self.p.nodes.get(id) {
            Node::Assign {
                local: target,
                value,
            }
            | Node::SetModuleLet { target, value } => self.plain_local(value) == Some(target),
            _ => false,
        }
    }

    /// Whether a local needs `mut`: assigned at all after its
    /// initializer, or, without one, more than once on some path.
    fn is_mut(&mut self, decl: DeclId, initialized: bool) -> bool {
        // A local declared in a loop's body is a new one each time round,
        // so only that body's assignments count.
        let scope = self.loops.last().map_or(self.scope, |f| f.body);
        let n = self.assigned(scope, decl);
        if initialized { n >= 1 } else { n >= 2 }
    }

    /// Whether a jump to `label` from here needs it: a loop's, unless
    /// it's the innermost loop's and that loop's body isn't a labeled
    /// block, inside which Rust allows only labeled jumps.
    fn jump_needs_label(loops: &[Frame], label: DeclId) -> bool {
        match loops.last() {
            Some(f) => f.label != label || f.labeled_body,
            None => true,
        }
    }

    /// Finds which loops need labels, and the labels of `do … while`
    /// bodies that a `continue` leaves.
    fn plan_labels(&mut self, scope: NodeId) {
        let p = self.p;
        let mut loops: Vec<Frame> = Vec::new();
        let mut labeled: Vec<DeclId> = Vec::new();
        let mut bodies: Vec<DeclId> = Vec::new();
        fn visit(
            p: &Program,
            id: NodeId,
            loops: &mut Vec<Frame>,
            labeled: &mut Vec<DeclId>,
            bodies: &mut Vec<DeclId>,
        ) {
            match p.nodes.get(id) {
                Node::While { label, .. } | Node::DoWhile { label, .. } => {
                    let dw = matches!(p.nodes.get(id), Node::DoWhile { .. });
                    let labeled_body = dw && continues(p, id, label);
                    if labeled_body {
                        bodies.push(label);
                    }
                    loops.push(Frame {
                        label,
                        labeled_body,
                        body: id,
                    });
                    for &kid in p.nodes.kids(id) {
                        visit(p, kid, loops, labeled, bodies);
                    }
                    loops.pop();
                }
                Node::Break { label } | Node::Continue { label } => {
                    let to_body = matches!(p.nodes.get(id), Node::Continue { .. })
                        && loops.iter().any(|f| f.label == label && f.labeled_body);
                    if !to_body
                        && Translator::jump_needs_label(loops, label)
                        && !labeled.contains(&label)
                    {
                        labeled.push(label);
                    }
                }
                _ => {
                    for &kid in p.nodes.kids(id) {
                        visit(p, kid, loops, labeled, bodies);
                    }
                }
            }
        }
        visit(p, scope, &mut loops, &mut labeled, &mut bodies);
        // A label's source name, else `'outer`, or for a body `'body`;
        // numbered only if taken.
        let mut taken: HashSet<String> = HashSet::new();
        let mut name = |base: String| {
            let base = if RAW_KEYWORDS.contains(&base.as_str()) || base == "static" {
                format!("{base}_")
            } else {
                base
            };
            let name = (1..)
                .map(|n| match n {
                    1 => format!("'{base}"),
                    n => format!("'{base}{n}"),
                })
                .find(|n| !taken.contains(n))
                .unwrap_or_default();
            taken.insert(name.clone());
            name
        };
        for l in labeled {
            let d = p.decls.get(l);
            let base = if d.facts.contains(Facts::COMPILER_MADE) || p.name(l).is_empty() {
                "outer".to_string()
            } else {
                snake_case(p.name(l))
            };
            self.labels.insert(l, name(base));
        }
        for l in bodies {
            self.body_labels.insert(l, name("body".into()));
        }
    }

    fn block_into(&mut self, id: NodeId, out: &mut Vec<Stmt>) -> R<()> {
        match self.p.nodes.get(id) {
            Node::Block { stmts } => {
                let stmts = self.p.nodes.list(stmts);
                let groups = self.groups_of(stmts);
                let grouped: Vec<NodeId> = groups.values().flat_map(|g| g.lets.clone()).collect();
                let mut i = 0;
                while i < stmts.len() {
                    if let Some(group) = groups.get(&stmts[i]) {
                        self.group(group, &stmts[i + 1..], out)?;
                        i += 1;
                        continue;
                    }
                    if grouped.contains(&stmts[i]) {
                        i += 1;
                        continue;
                    }
                    if let Some(&next) = stmts.get(i + 1).filter(|&&n| self.late_init(stmts[i], n))
                    {
                        self.late_let(stmts[i], next, out)?;
                        i += 2;
                        continue;
                    }
                    self.stmt(stmts[i], out)?;
                    // What follows a `return` or `panic!()`, as a
                    // connected call may be written, can't run, and rustc
                    // warns of it (`unreachable_code`).
                    if crate::tree::diverges(out) {
                        break;
                    }
                    i += 1;
                }
                Ok(())
            }
            _ => self.stmt(id, out),
        }
    }

    /// Whether `next`, right after `stmt`, which declares a local without
    /// a value, initializes it, so it can be declared with that value, as
    /// clippy's `needless_late_init` wants ([`Translator::late_let`]):
    /// `next` assigns it, or is an `if` whose branches each end by
    /// assigning it, or in such an `if`, or don't name it; naming it
    /// nowhere else ([`Translator::inits`]).
    fn late_init(&self, stmt: NodeId, next: NodeId) -> bool {
        let Node::Let { local, init: None } = self.p.nodes.get(stmt) else {
            return false;
        };
        !self.is_cell(local) && self.inits(local, &self.name(local), next) == Some(true)
    }

    /// Whether `id` initializes `local`, named `name`: `Some(true)` if
    /// it's an assignment of it, a block ending in one, or an `if` whose
    /// branches each end so or don't name it; `Some(false)` if it doesn't
    /// name it; else `None`, as where a block on the way declares another
    /// local of its name, which an assignment after would be of in Rust.
    /// One pass, each node looked at once, so a long `else if` chain
    /// takes linear work.
    fn inits(&self, local: DeclId, name: &str, id: NodeId) -> Option<bool> {
        let p = self.p;
        let untouched = |n: NodeId| {
            let mut found = false;
            walk(p, n, &mut |k| {
                found |= matches!(p.nodes.get(k),
                    Node::Local { local: l } | Node::Assign { local: l, .. } if l == local);
            });
            (!found).then_some(false)
        };
        match p.nodes.get(id) {
            Node::Assign { local: l, value } if l == local => untouched(value).map(|_| true),
            Node::Block { stmts } => match p.nodes.list(stmts).split_last() {
                Some((&last, rest)) => {
                    for &s in rest {
                        untouched(s)?;
                        if matches!(p.nodes.get(s), Node::Let { local: l, .. } if self.name(l) == name)
                        {
                            return None;
                        }
                    }
                    self.inits(local, name, last)
                }
                None => Some(false),
            },
            Node::If { cond, then, els } => {
                untouched(cond)?;
                let then = self.inits(local, name, then)?;
                match els {
                    Some(els) => Some(then | self.inits(local, name, els)?),
                    None => (!then).then_some(false),
                }
            }
            _ => untouched(id),
        }
    }

    /// A local declared with the value that the statement after
    /// initializes it with ([`Translator::late_init`]), `let c = 1;` for
    /// `let c: i32; c = 1;`, or `let x = if c { a } else { b };`
    /// ([`crate::tree::if_value`]); or both as they were where the
    /// translation doesn't fit. Annotated where the value leaves its type
    /// open, `mut` only if it's assigned again.
    fn late_let(&mut self, stmt: NodeId, next: NodeId, out: &mut Vec<Stmt>) -> R<()> {
        let Node::Let { local, .. } = self.p.nodes.get(stmt) else {
            unreachable!()
        };
        let mut chain = Vec::new();
        self.stmt(next, &mut chain)?;
        let name = self.name(local);
        let Some(value) = crate::tree::if_value(&mut chain, &name) else {
            self.stmt(stmt, out)?;
            out.append(&mut chain);
            return Ok(());
        };
        let ty = self.p.decls.get(local).ty;
        let annotate = self.has_args(ty) || numeric_value(&value) || open_option(&value);
        out.push(Stmt::Let {
            name,
            mutable: self.is_mut(local, false),
            ty: if annotate { Some(self.ty(ty)?) } else { None },
            value: Some(value),
        });
        Ok(())
    }

    fn block(&mut self, id: NodeId) -> R<Block> {
        let mut stmts = Vec::new();
        self.block_into(id, &mut stmts)?;
        Ok(Block::new(stmts, None))
    }

    /// A loop's body, with its frame pushed.
    fn loop_body(&mut self, label: DeclId, labeled_body: bool, body: NodeId) -> R<Block> {
        self.loops.push(Frame {
            label,
            labeled_body,
            body,
        });
        let b = self.block(body);
        self.loops.pop();
        b
    }

    /// A `return` with its value, `Ok` if the code returns a `Result`.
    fn ret(&mut self, value: Option<Expr>) -> Stmt {
        // `return (return e)` is `return e`, as for `bubble()`.
        let value = match value {
            Some(Expr::Return(e)) => return Stmt::Return(e.map(|e| *e)),
            value => value,
        };
        if self.bubbles {
            Stmt::Return(Some(match value {
                // `Ok(e?)` is `e`.
                Some(Expr::Try(e)) => *e,
                Some(e) => e.ok(),
                None => Expr::path("()").ok(),
            }))
        } else {
            Stmt::Return(value)
        }
    }

    /// Whether a `let` is a parameter's value coalesced with null, under
    /// the parameter's name.
    fn null_default(&self, local: DeclId, init: NodeId) -> bool {
        let p = self.p;
        let Node::Coalesce { left, right } = p.nodes.get(init) else {
            return false;
        };
        matches!(p.nodes.get(left), Node::Local { local: l } if self.name(l) == self.name(local))
            && matches!(p.nodes.get(right), Node::Null {})
    }

    /// A not-yet error from translating `id`, given `id`'s place unless
    /// a node inside it gave its own.
    fn placed<T>(&self, id: NodeId, made: R<T>) -> R<T> {
        made.map_err(|mut e| {
            if e.at.is_none() {
                e.at = self.p.location(self.p.nodes.span(id));
            }
            e
        })
    }

    fn stmt(&mut self, id: NodeId, out: &mut Vec<Stmt>) -> R<()> {
        let made = self.stmt_of(id, out);
        self.placed(id, made)
    }

    fn stmt_of(&mut self, id: NodeId, out: &mut Vec<Stmt>) -> R<()> {
        let p = self.p;
        match p.nodes.get(id) {
            Node::Block { .. } => {
                let b = self.block(id)?;
                out.push(Stmt::Block(b));
            }
            Node::Let {
                local,
                init: Some(init),
            } if self.is_cell(local) => {
                let value = self.expr(init, Want::Owned)?;
                let value = self.new_cell(value);
                let ty = self.cell_type(p.decls.get(local).ty)?;
                out.push(Stmt::Let {
                    name: self.name(local),
                    mutable: false,
                    ty: Some(ty),
                    value: Some(value),
                });
            }
            Node::Let { local, .. } if self.is_cell(local) => {
                return not_yet("a captured local assigned without an initializer");
            }
            Node::Assign { .. } | Node::SetModuleLet { .. } if self.self_assignment(id) => {}
            // A parameter's null default, where the local keeps the
            // parameter's name: nothing to do.
            Node::Let {
                local,
                init: Some(init),
            } if !self.is_mut(local, true) && self.null_default(local, init) => {}
            Node::Let { local, init } => {
                let value = init.map(|v| self.expr(v, Want::Owned)).transpose()?;
                let ty = p.decls.get(local).ty;
                // A `var` of a `@fun` interface holds any closure, so its
                // type is the interface's, not its first value's.
                let fun_var = self.is_mut(local, init.is_some())
                    && temper_tmpl::analysis::fun_signature(p, ty).is_some();
                let annotate = self.has_args(ty)
                    || fun_var
                    || init.is_some_and(|v| self.branch_literals(v) || self.optional_fun(ty, v))
                    || value
                        .as_ref()
                        .is_none_or(|v| numeric_value(v) || open_option(v));
                let ty = if annotate { Some(self.ty(ty)?) } else { None };
                out.push(Stmt::Let {
                    name: self.name(local),
                    mutable: self.is_mut(local, init.is_some()),
                    ty,
                    value,
                });
            }
            Node::Assign { local, value } => {
                let value = self.expr(value, Want::Owned)?;
                if self.is_cell(local) {
                    if p.decls.get(local).kind == DeclKind::Param {
                        return not_yet("a captured parameter assigned");
                    }
                    out.push(self.write_cell(local, value));
                } else {
                    out.push(Stmt::Assign(Expr::path(self.name(local)), value));
                }
            }
            Node::SetModuleLet { target, value } => {
                if self.elsewhere(target) {
                    return not_yet("assigning another module's `var`");
                }
                if self.statics.contains(&target) {
                    out.push(self.write_var(target, value)?);
                } else {
                    let value = self.expr(value, Want::Owned)?;
                    out.push(Stmt::Assign(Expr::path(self.name(target)), value));
                }
            }
            Node::InitLet { target, value } => {
                if self.erased.contains(&target) {
                    if !self.is_erased(value) {
                        return not_yet("a console from elsewhere than `getConsole()`");
                    }
                } else if !self.statics.contains(&target) {
                    let v = self.expr(value, Want::Owned)?;
                    let ty = if numeric_value(&v)
                        || self.has_args(p.decls.get(target).ty)
                        || self.branch_literals(value)
                        || self.optional_fun(p.decls.get(target).ty, value)
                    {
                        Some(self.ty(p.decls.get(target).ty)?)
                    } else {
                        None
                    };
                    out.push(Stmt::Let {
                        name: self.name(target),
                        mutable: self.is_mut(target, true),
                        ty,
                        value: Some(v),
                    });
                } else if p.decls.get(target).facts.contains(Facts::VAR) {
                    out.push(self.write_var(target, value)?);
                } else {
                    // Set once: init runs once, unless an earlier run
                    // panicked, as in Kotlin.
                    let v = self.expr(value, Want::Owned)?;
                    let fail = Expr::Closure(
                        vec!["_".into()],
                        Block::of(Expr::Macro("panic".into(), Vec::new())),
                    );
                    let set = Expr::path(self.static_path(target))
                        .method("set", vec![v])
                        .method("unwrap_or_else", vec![fail]);
                    out.push(Stmt::Expr(set));
                }
            }
            Node::If { cond, then, els } => {
                if let Some((local, narrowed_then)) = self.if_let(cond, then, els) {
                    let (narrow, other) = if narrowed_then {
                        (then, els)
                    } else {
                        (els.unwrap_or(then), Some(then))
                    };
                    let cond = self.let_some(local);
                    self.narrowed
                        .insert(local, self.is_copy(p.decls.get(local).ty));
                    let then = self.block(narrow);
                    self.narrowed.remove(&local);
                    let then = then?;
                    let els = other.map(|e| self.block(e)).transpose()?;
                    out.push(Stmt::If { cond, then, els });
                    return Ok(());
                }
                let cond = self.expr(cond, Want::Owned)?;
                let then = self.block(then)?;
                let els = els.map(|e| self.block(e)).transpose()?;
                out.push(Stmt::If { cond, then, els });
            }
            Node::Switch { scrutinee, cases } => {
                // `match n { 0 => {…} 1 | 2 => {…} _ => {…} }`, always with
                // a `_` arm, the default's or empty.
                let scrutinee = self.expr(scrutinee, Want::Owned)?;
                let mut arms = Vec::new();
                let mut default = None;
                for &case in p.nodes.list(cases) {
                    let Node::Case { labels, body } = p.nodes.get(case) else {
                        continue;
                    };
                    let body = self.block(body)?;
                    if labels.is_empty() {
                        default = Some(body);
                        continue;
                    }
                    let pats: Vec<String> = (p.nodes.list(labels).iter())
                        .map(|&label| match p.nodes.get(label) {
                            Node::Int32Lit { value } => value.to_string(),
                            Node::Int64Lit { value } => value.to_string(),
                            _ => "_".into(),
                        })
                        .collect();
                    arms.push((pats.join(" | "), body));
                }
                // One case is an `if`, as clippy's `single_match` wants,
                // and which may end a function as its value.
                if let [(pattern, then)] = &arms[..] {
                    if !pattern.contains('|') {
                        let lit = Expr::Lit(pattern.clone());
                        let cond = Expr::Bin(Bin::Eq, Box::new(scrutinee), Box::new(lit));
                        let (then, els) = (then.clone(), default);
                        out.push(Stmt::If { cond, then, els });
                        return Ok(());
                    }
                }
                arms.push(("_".into(), default.unwrap_or_default()));
                out.push(Stmt::Match { scrutinee, arms });
            }
            Node::While { label, cond, body } => {
                let forever = matches!(p.nodes.get(cond), Node::BoolLit { value: true });
                let cond = self.expr(cond, Want::Owned)?;
                let body = self.loop_body(label, false, body)?;
                // A forever loop whose body never ends and has no
                // `continue` of its own never loops, as clippy's
                // `never_loop` says, so it's its body alone, or a labeled
                // block its `break`s leave; what follows it runs only
                // after one.
                if forever && crate::tree::diverges(&body.stmts) && !continues(p, id, label) {
                    let mut body = body;
                    // A last `break` is just the end.
                    if body.stmts.last() == Some(&Stmt::Break(None)) {
                        body.stmts.pop();
                    }
                    let planned = self.labels.get(&label).cloned();
                    let name = planned.clone().unwrap_or_else(|| {
                        let taken: HashSet<&String> = self.labels.values().collect();
                        (1..)
                            .map(|n| match n {
                                1 => "'once".to_string(),
                                n => format!("'once{n}"),
                            })
                            .find(|n| !taken.contains(n))
                            .unwrap_or_default()
                    });
                    let labeled = crate::tree::label_breaks(&mut body.stmts, &name);
                    out.push(match labeled || planned.is_some() {
                        true => Stmt::Labeled { label: name, body },
                        false => Stmt::Block(body),
                    });
                    return Ok(());
                }
                let label = self.labels.get(&label).cloned();
                out.push(if forever {
                    Stmt::Loop { label, body }
                } else {
                    Stmt::While { label, cond, body }
                });
            }
            Node::DoWhile { label, body, cond } => {
                let body_label = self.body_labels.get(&label).cloned();
                let body = self.loop_body(label, body_label.is_some(), body)?;
                let mut stmts = match body_label {
                    Some(l) => vec![Stmt::Labeled { label: l, body }],
                    None => body.stmts,
                };
                let cond = self.expr(cond, Want::Owned)?;
                stmts.push(Stmt::If {
                    cond: ops::apply(Spelling::Unary(Unary::Not), vec![cond])
                        .unwrap_or_else(|| Expr::path("false")),
                    then: Block::new(vec![Stmt::Break(None)], None),
                    els: None,
                });
                out.push(Stmt::Loop {
                    label: self.labels.get(&label).cloned(),
                    body: Block::new(stmts, None),
                });
            }
            Node::Break { label } => {
                let l = Translator::jump_needs_label(&self.loops, label)
                    .then(|| self.labels.get(&label).cloned())
                    .flatten();
                out.push(Stmt::Break(l));
            }
            Node::Continue { label } => {
                if let Some(body) = self.body_labels.get(&label) {
                    out.push(Stmt::Break(Some(body.clone())));
                } else {
                    let l = Translator::jump_needs_label(&self.loops, label)
                        .then(|| self.labels.get(&label).cloned())
                        .flatten();
                    out.push(Stmt::Continue(l));
                }
            }
            Node::Return { value } => {
                let value = value.map(|v| self.expr(v, Want::Owned)).transpose()?;
                let r = self.ret(value);
                out.push(r);
            }
            Node::ExprStatement { expr } => {
                if let Node::OrElse { body, fallback } = p.nodes.get(expr) {
                    if p.nodes.ty(expr) == TypeId::VOID {
                        return self.or_else_stmt(body, fallback, out);
                    }
                }
                // `bubble();` is `return Err(…);`, which may end a function
                // as its value, or `break 'orelse;` in an `orelse`'s body.
                if matches!(p.nodes.get(expr), Node::Bubble { .. } | Node::Error { .. }) {
                    if let Some(label) = self.orelse.last() {
                        out.push(Stmt::Break(Some(label.clone())));
                        return Ok(());
                    }
                }
                match self.expr(expr, Want::Owned)? {
                    Expr::Return(e) => out.push(Stmt::Return(e.map(|e| *e))),
                    e => out.push(Stmt::Expr(e)),
                }
            }
            Node::SetField {
                field,
                object,
                value,
            } => out.push(self.set_field(field, object, value)?),
            Node::InitStatic { target, value } => out.push(self.init_static(target, value)?),
            other => return not_yet(format!("a {} statement", other.kind().name())),
        }
        Ok(())
    }

    /// Assigns a static `var`: under one write lock if the value reads
    /// only it, locals, and literals, through operators, initializing
    /// the library first if it's not set ([`initialized`](Self::initialized),
    /// with the update as the read, which gives `None` while it's not);
    /// else the value first, then the lock to store it.
    fn write_var(&mut self, target: DeclId, value: NodeId) -> R<Stmt> {
        let stat = Expr::path(self.static_path(target));
        let write = stat
            .method("write", Vec::new())
            .method("unwrap", Vec::new());
        if reads_only_itself(self.p, target, value) {
            let guard = self.name(target);
            self.guard = Some((target, guard.clone()));
            let v = self.expr(value, Want::Owned);
            self.guard = None;
            let stored = Expr::path("Some").call(vec![v?]);
            let update = Block::new(
                vec![
                    Stmt::Let {
                        name: guard.clone(),
                        mutable: true,
                        ty: None,
                        value: Some(write),
                    },
                    Stmt::Assign(Expr::unary(Unary::Deref, Expr::path(guard)), stored),
                ],
                Some(Expr::path("Some").call(vec![Expr::path("()")])),
            );
            return Ok(Stmt::Expr(self.initialized(update, false)));
        }
        let v = self.expr(value, Want::Owned)?;
        Ok(Stmt::Assign(
            Expr::unary(Unary::Deref, write),
            Expr::path("Some").call(vec![v]),
        ))
    }

    /// Arguments of a call of the program's own function.
    pub(crate) fn args(&mut self, callee: DeclId, args: &[NodeId]) -> R<Vec<Expr>> {
        let params: Vec<TypeId> = self
            .p
            .signature(callee)
            .map(|s| s.params.to_vec())
            .unwrap_or_default();
        // An interface's method takes `Arc<String>`s (`Params::Trait`).
        let owner = self.p.decls.get(callee).owner;
        let concrete =
            self.p.decls.contains(owner) && self.p.decls.get(owner).kind == DeclKind::Interface;
        let mut out = Vec::new();
        for (i, &a) in args.iter().enumerate() {
            if matches!(self.p.nodes.get(a), Node::Omitted {}) {
                out.push(self.omitted(params.get(i).copied())?);
                continue;
            }
            if concrete {
                out.push(self.expr(a, Want::Owned)?);
                continue;
            }
            if params.get(i).is_some_and(|&t| self.is_nullable_string(t)) {
                out.push(self.nullable_string_arg(a)?);
                continue;
            }
            let want = if params.get(i) == Some(&TypeId::STRING) {
                Want::IntoArc
            } else {
                Want::Owned
            };
            // A list for an `impl ToListed` parameter needs no upcast.
            if let (Some(&t), Node::Upcast { value }) = (params.get(i), self.p.nodes.get(a)) {
                if self.list_param(t).is_some() {
                    out.push(self.expr(value, want)?);
                    continue;
                }
            }
            out.push(self.expr(a, want)?);
        }
        Ok(out)
    }

    /// Whether a type is `String?`.
    pub(crate) fn is_nullable_string(&self, ty: TypeId) -> bool {
        self.p.types.is_nullable(ty) && self.p.types.non_null(ty) == TypeId::STRING
    }

    /// An argument for an `Option<impl ToArcString>` parameter: `None`
    /// needs its type there, and a literal may stay `&str`.
    pub(crate) fn nullable_string_arg(&mut self, a: NodeId) -> R<Expr> {
        Ok(match self.p.nodes.get(a) {
            Node::Null {} => {
                self.uses.insert("std::sync::Arc");
                Expr::path("None::<Arc<String>>")
            }
            Node::AsNullable { value } => {
                Expr::path("Some").call(vec![self.expr(value, Want::IntoArc)?])
            }
            _ => self.expr(a, Want::Owned)?,
        })
    }

    /// A method's receiver: borrowed, and for an inherent method (not
    /// `Ord`'s `min`, `max`, or `cmp`), a number literal with its type's
    /// suffix, since Rust can't call an inherent method of `{integer}`.
    pub(crate) fn receiver(&mut self, id: NodeId, inherent: bool) -> R<Expr> {
        let e = self.expr(id, Want::Borrowed)?;
        Ok(if inherent {
            Self::typed(e, self.p.nodes.ty(id))
        } else {
            e
        })
    }

    /// A number literal with its type's suffix (`7i32`), and an `if`'s
    /// value whose first branch gives one, as Rust can't tell an
    /// `{integer}`'s type from a method of it (`(if c { 0i32 } else { 6
    /// }).wrapping_add(1)`).
    fn typed(e: Expr, ty: TypeId) -> Expr {
        let suffix = match ty {
            TypeId::INT32 => "i32",
            TypeId::INT64 => "i64",
            TypeId::FLOAT64 => "f64",
            _ => return e,
        };
        match e {
            Expr::Lit(text)
                if numeric_literal(&Expr::Lit(text.clone())) && !text.contains(['i', 'f']) =>
            {
                Expr::Lit(format!("{text}{suffix}"))
            }
            Expr::If(cond, mut then, els) => {
                if let Some(tail) = then.tail.take() {
                    then.tail = Some(Box::new(Self::typed(*tail, ty)));
                }
                Expr::If(cond, then, els)
            }
            e => e,
        }
    }

    /// A call of a connected declaration, by the connection table.
    fn connected(&mut self, decl: DeclId, args: &[NodeId], want: Want) -> R<Expr> {
        let qname = self.qname(decl);
        let Some(connection) = connected::lookup(&qname) else {
            return not_yet(format!("a connection for {qname}"));
        };
        match connection {
            Connection::Method(name) => {
                let Some((&receiver, rest)) = args.split_first() else {
                    return not_yet(format!("a receiver for {qname}"));
                };
                let inherent = !matches!(name, "min" | "max");
                let receiver = self.receiver(receiver, inherent)?;
                let mut margs = Vec::new();
                for &a in rest {
                    if matches!(self.p.nodes.get(a), Node::Omitted {}) {
                        return not_yet(format!("an argument left out of {qname}"));
                    }
                    margs.push(self.expr(a, Want::Owned)?);
                }
                Ok(receiver.method(name, margs))
            }
            Connection::Translate(hook) => hook(self, args, want),
            Connection::Function(path) => {
                let Some((&receiver, rest)) = args.split_first() else {
                    return not_yet(format!("a receiver for {qname}"));
                };
                let first = if self.p.nodes.ty(receiver) == TypeId::STRING {
                    let bound_ref = self.bound_ref(receiver);
                    match self.expr(receiver, Want::Borrowed)? {
                        // A local or a field (`&self.0.content`).
                        e @ (Expr::Path(_) | Expr::Field(..)) if !bound_ref => {
                            Expr::unary(Unary::Ref, e)
                        }
                        e => e,
                    }
                } else {
                    self.expr(receiver, Want::Owned)?
                };
                let mut fargs = vec![first];
                self.connected_args(decl, rest, &mut fargs)?;
                Ok(Expr::path(path).call(fargs))
            }
            Connection::Cast(ty) => {
                let [receiver] = args else {
                    return not_yet(format!("{qname} with arguments"));
                };
                // A literal as one of the type, `255i64`, as clippy's
                // `unnecessary_cast` wants.
                if let (Node::Int32Lit { value: value @ 0.. }, "i64" | "f64") =
                    (self.p.nodes.get(*receiver), ty)
                {
                    return Ok(Expr::Lit(format!("{value}{ty}")));
                }
                Ok(self.expr(*receiver, Want::Owned)?.cast(ty))
            }
            Connection::Erased => not_yet(format!("{qname}'s result as a value")),
            Connection::Ufcs(path) => {
                let Some((&receiver, rest)) = args.split_first() else {
                    return not_yet(format!("a receiver for {qname}"));
                };
                // A list or map upcast to the handle, as an extension's
                // receiver is (`listed::map(&ns, …)`), borrows as its
                // trait object as it is, as a method's receiver does.
                let receiver = match self.p.nodes.get(receiver) {
                    Node::Upcast { value } => value,
                    _ => receiver,
                };
                let mut fargs = vec![self.handle_ref(receiver)?];
                self.connected_args(decl, rest, &mut fargs)?;
                Ok(Expr::path(path).call(fargs))
            }
            Connection::Support(name) => {
                // A method's receiver, or a static's first argument (an
                // interface's handle as its trait object), borrowed.
                let Some((&first, rest)) = args.split_first() else {
                    return not_yet(format!("a first argument for {qname}"));
                };
                let interface = temper_tmpl::analysis::nominal_decl(self.p, self.p.nodes.ty(first))
                    .is_some_and(|d| self.p.decls.get(d).kind == DeclKind::Interface);
                let first = match interface {
                    true => {
                        let e = self.expr(first, Want::Borrowed)?;
                        Expr::unary(Unary::Ref, Expr::unary(Unary::Deref, e))
                    }
                    // `self` is a borrow already.
                    false => match self.handle_ref(first)? {
                        Expr::Unary(Unary::Ref, e) if *e == Expr::path("self") => *e,
                        e => e,
                    },
                };
                let mut fargs = vec![first];
                self.connected_args(decl, rest, &mut fargs)?;
                Ok(Expr::path(name).call(fargs))
            }
        }
    }

    /// A connected call's arguments after its first, in order, as
    /// `decl`'s last parameters take them (a method's signature leaves
    /// out its receiver; a static's has its first argument's too): one
    /// left out as `None`, an optional one as `Some(…)`, or as it is
    /// where it's nullable, whose `None` takes the default, a function
    /// as `&dyn Fn`.
    fn connected_args(&mut self, decl: DeclId, rest: &[NodeId], out: &mut Vec<Expr>) -> R<()> {
        let (optional, params, skip) = match self.p.signature(decl) {
            Some(s) => (
                s.optional.to_vec(),
                s.params.to_vec(),
                s.params.len().saturating_sub(rest.len()),
            ),
            None => (Vec::new(), Vec::new(), 0),
        };
        for (i, &a) in rest.iter().enumerate() {
            let i = i + skip;
            let opt = optional.get(i).copied().unwrap_or(false);
            // A `Listed` left out is an `impl ToListed<T>`, which rustc
            // can't infer from `None` alone (`splice`'s `newValues`).
            let listed = params.get(i).is_some_and(|&t| {
                let t = self.p.types.non_null(t);
                temper_tmpl::analysis::nominal_decl(self.p, t)
                    .is_some_and(|d| self.qname(d) == "core.type Listed")
            });
            out.push(match self.p.nodes.get(a) {
                Node::Omitted {} if listed => Expr::path("None::<temper_core::Listed<_>>"),
                Node::Omitted {} => Expr::path("None"),
                _ if opt && self.p_nullable(a) => self.expr(a, Want::Owned)?,
                _ if opt => Expr::path("Some").call(vec![self.expr(a, Want::Owned)?]),
                // Connected members take functions as `&dyn Fn`.
                _ if self.takes_fn(decl, i) => self.fn_arg(a)?,
                _ => self.expr(a, Want::Owned)?,
            });
        }
        Ok(())
    }

    /// A borrow of a list's or map's receiver: `&x`, or `&*x` for a
    /// `Listed` or `Mapped` handle, whose trait object implements the
    /// trait.
    /// Whether a value is a local an `if let` bound by reference, so a
    /// reference already.
    pub(crate) fn bound_ref(&self, id: NodeId) -> bool {
        match self.p.nodes.get(id) {
            Node::NonNull { value } => (self.plain_local(value))
                .is_some_and(|local| self.narrowed.get(&local) == Some(&false)),
            _ => false,
        }
    }

    pub(crate) fn handle_ref(&mut self, id: NodeId) -> R<Expr> {
        let ty = self.p.nodes.ty(id);
        let bound_ref = self.bound_ref(id);
        let e = self.expr(id, Want::Borrowed)?;
        Ok(match self.type_qname(ty).as_str() {
            // `if let Some(m) = &m`'s `m`, a reference already, and for a
            // handle, its trait object, `&**m`.
            "core.type Listed" | "core.type Mapped" if bound_ref => Expr::unary(
                Unary::Ref,
                Expr::unary(Unary::Deref, Expr::unary(Unary::Deref, e)),
            ),
            _ if bound_ref => e,
            "core.type Listed" | "core.type Mapped" => {
                Expr::unary(Unary::Ref, Expr::unary(Unary::Deref, e))
            }
            // `x.as_ref().unwrap()`, a narrowed value borrowed already.
            _ if borrowed_unwrap(&e) => e,
            _ => Expr::unary(Unary::Ref, e),
        })
    }

    /// A string literal as its place wants it.
    fn string(&mut self, text: &str, want: Want) -> Expr {
        match want {
            Want::Owned if text.is_empty() => self.arc(Expr::path("String::new").call(Vec::new())),
            Want::Owned => self.arc(Expr::Str(text.into()).method("to_string", Vec::new())),
            Want::Borrowed | Want::Display | Want::IntoArc => Expr::Str(text.into()),
        }
    }

    pub(crate) fn expr(&mut self, id: NodeId, want: Want) -> R<Expr> {
        let made = self.expr_of(id, want);
        self.placed(id, made)
    }

    fn expr_of(&mut self, id: NodeId, want: Want) -> R<Expr> {
        let p = self.p;
        let ty = p.nodes.ty(id);
        let e = match p.nodes.get(id) {
            Node::BoolLit { value } => Expr::Lit(value.to_string()),
            Node::Int32Lit { value } => Expr::Lit(value.to_string()),
            Node::Int64Lit { value } => Expr::Lit(value.to_string()),
            Node::Float64Lit { value } => float(value),
            Node::StringLit { value } => {
                let text = p.strings.get(value).to_string();
                self.string(&text, want)
            }
            Node::VoidLit {} => Expr::path("()"),
            Node::TypeValue { of } => {
                let of = self.ty(of)?;
                Expr::path(format!("std::any::TypeId::of::<{of}>")).call(Vec::new())
            }
            Node::Local { local } if self.group_member(local) => {
                let here = self.group.clone().unwrap();
                self.member_closure(local, &here, true)?
            }
            Node::Local { local } => self.read(local, ty, want),
            Node::GetModuleLet { target } => {
                if self.erased.contains(&target) {
                    return not_yet("a console as a value");
                }
                match &self.guard {
                    Some((g, name)) if *g == target => {
                        let read = Expr::path(name.clone());
                        let read = if self.is_copy(ty) {
                            Expr::unary(Unary::Deref, read)
                        } else {
                            read.method("clone", Vec::new())
                        };
                        read.try_()
                    }
                    _ if self.statics.contains(&target) || self.elsewhere(target) => {
                        Expr::path(self.top_path(target)?).call(Vec::new())
                    }
                    _ => self.read(target, ty, want),
                }
            }
            Node::CallFunction {
                callee,
                type_args,
                may_bubble,
                args,
            } => {
                let args = p.nodes.list(args);
                let call =
                    if temper_tmpl::qname::by_connection(p, callee, crate::connected::connects_std)
                    {
                        self.connected(callee, args, want)?
                    } else {
                        let fish = self.turbofish(callee, type_args, args)?;
                        let args = self.args(callee, args)?;
                        let path = match self.static_fn_path(callee)? {
                            Some(path) => path,
                            None => self.top_path(callee)?,
                        };
                        Expr::path(format!("{path}{fish}")).call(args)
                    };
                if may_bubble { call.try_() } else { call }
            }
            Node::CallMethod {
                method,
                type_args,
                may_bubble,
                receiver,
                args,
            } => {
                // Core's by the connection table; other libraries' as the
                // library's own.
                if !temper_tmpl::qname::by_connection(p, method, crate::connected::connects_std) {
                    let args = p.nodes.list(args);
                    let fish = self.turbofish(method, type_args, args)?;
                    let call = self.call_method(method, &fish, receiver, args)?;
                    return Ok(if may_bubble { call.try_() } else { call });
                }
                let mut all = vec![receiver];
                all.extend_from_slice(p.nodes.list(args));
                let call = self.connected(method, &all, want)?;
                // A connection that returns (`Test.bail()`) bubbles itself.
                let returns = matches!(call, Expr::Return(_));
                if may_bubble && !returns {
                    call.try_()
                } else {
                    call
                }
            }
            // `b == true` as `b`, and `b == false` as `!b`, as clippy
            // wants (a `when` on a `Boolean`).
            Node::Op { op, args, .. }
                if op.info().is_some_and(|i| i.name == "Boolean.eq")
                    && p.nodes
                        .list(args)
                        .iter()
                        .any(|&a| matches!(p.nodes.get(a), Node::BoolLit { .. })) =>
            {
                let [a, b] = p.nodes.list(args) else {
                    return not_yet("a Boolean.eq of other than two");
                };
                let (lit, other) = match p.nodes.get(*b) {
                    Node::BoolLit { value } => (value, *a),
                    _ => match p.nodes.get(*a) {
                        Node::BoolLit { value } => (value, *b),
                        _ => unreachable!(),
                    },
                };
                let x = self.expr(other, Want::Owned)?;
                if lit { x } else { Expr::unary(Unary::Not, x) }
            }
            Node::Op {
                op,
                may_bubble,
                args,
            } => {
                let e = self.op(id, op, p.nodes.list(args), want)?;
                if may_bubble { e.try_() } else { e }
            }
            Node::And { left, right } => Expr::bin(
                Bin::And,
                self.expr(left, Want::Owned)?,
                self.expr(right, Want::Owned)?,
            ),
            Node::Or { left, right } => Expr::bin(
                Bin::Or,
                self.expr(left, Want::Owned)?,
                self.expr(right, Want::Owned)?,
            ),
            Node::IfValue { cond, then, els } => {
                // Literals may stay `&str` only if both branches are.
                let lits = matches!(p.nodes.get(then), Node::StringLit { .. })
                    && matches!(p.nodes.get(els), Node::StringLit { .. });
                let branch = match want {
                    Want::Display | Want::Borrowed if lits => want,
                    Want::IntoArc if lits => want,
                    _ => Want::Owned,
                };
                if let Some((local, narrowed_then)) = self.if_let(cond, then, Some(els)) {
                    let (narrow, other) = if narrowed_then {
                        (then, els)
                    } else {
                        (els, then)
                    };
                    let cond = self.let_some(local);
                    self.narrowed
                        .insert(local, self.is_copy(p.decls.get(local).ty));
                    let narrow = self.expr(narrow, branch);
                    self.narrowed.remove(&local);
                    let narrow = narrow?;
                    nullables::unwrap_or(Expr::If(
                        Box::new(cond),
                        Block::of(narrow),
                        Block::of(self.expr(other, branch)?),
                    ))
                } else {
                    Expr::If(
                        Box::new(self.expr(cond, Want::Owned)?),
                        Block::of(self.expr(then, branch)?),
                        Block::of(self.expr(els, branch)?),
                    )
                }
            }
            Node::BlockValue { stmts, value } => {
                let mut out = Vec::new();
                for &s in p.nodes.list(stmts) {
                    self.stmt(s, &mut out)?;
                }
                // A value after statements that never finish, as in `do {
                // panic(); 1 }`, is left out, as rustc warns of it
                // (`unreachable_code`); the block diverges, so it fits.
                // Its value moves out of the block, which a borrow of a
                // place can't, as a field of a local declared in it, so it's
                // owned, except a literal, which may stay `&str`, as an
                // `IfValue`'s branches.
                let tail_want = match p.nodes.get(value) {
                    Node::StringLit { .. } => want,
                    _ => Want::Owned,
                };
                let tail = match crate::tree::diverges(&out) {
                    true => None,
                    false => Some(self.expr(value, tail_want)?),
                };
                Expr::Block(Block::new(out, tail))
            }
            Node::Error { .. } | Node::Bubble { .. } if !self.orelse.is_empty() => Expr::path(
                format!("break {}", self.orelse.last().cloned().unwrap_or_default()),
            ),
            Node::Error { .. } => {
                if self.bubbles {
                    Expr::Return(Some(Box::new(fail())))
                } else {
                    Expr::Macro("panic".into(), Vec::new())
                }
            }
            Node::This {} => self.this(want)?,
            Node::GetField { field, object } => self.get_field(field, object, ty, want)?,
            Node::GetStatic { target } => self.get_static(target)?,
            Node::New {
                ctor,
                may_bubble,
                args,
                type_args,
            } => {
                let class = p.decls.get(ctor).owner;
                let call = if is_external(p, ctor) && library_of(p, ctor) == "core"
                    || temper_tmpl::qname::by_connection(p, ctor, crate::connected::connects_std)
                {
                    self.connected(ctor, p.nodes.list(args), want)?
                } else {
                    // `Cell::<String>::new(None)`, where Rust can't infer
                    // the class's type arguments, as [`Self::turbofish`].
                    let fish = self.turbofish(ctor, type_args, p.nodes.list(args))?;
                    let args = self.args(ctor, p.nodes.list(args))?;
                    Expr::path(format!("{}{fish}::new", self.top_path(class)?)).call(args)
                };
                if may_bubble { call.try_() } else { call }
            }
            Node::Upcast { value } => self.upcast(id, value)?,
            Node::Downcast { value }
                if (self.plain_local(value)).is_some_and(|l| self.narrowed.contains_key(&l)) =>
            {
                // Bound by `if let Some(i) = i`, or by reference.
                let local = self.plain_local(value).unwrap();
                let name = Expr::path(self.name(local));
                match want {
                    Want::Owned | Want::IntoArc if !self.narrowed[&local] => {
                        name.method("clone", Vec::new())
                    }
                    _ => name,
                }
            }
            Node::Downcast { value } if self.step_result(ty).is_some() => {
                // Known to be one: `r.unwrap()`, or `()`.
                match self.step_result(ty) {
                    Some(true) => self.expr(value, Want::Owned)?.method("unwrap", Vec::new()),
                    _ => Expr::tuple(Vec::new()),
                }
            }
            Node::Downcast { value } if self.string_index(ty).is_some() => {
                // Known to be one: `i.unwrap()`, or `()`.
                let v = self.expr(value, Want::Owned)?;
                match self.string_index(ty) {
                    Some(true) => v.method("unwrap", Vec::new()),
                    _ => Expr::tuple(Vec::new()),
                }
            }
            Node::Downcast { value } => self.cast(id, value)?.method("unwrap", Vec::new()),
            Node::As { value, .. }
                if p.types.non_null(p.nodes.ty(value)) == ty && p.nodes.ty(value) != ty =>
            {
                self.as_non_null(value)?
            }
            Node::As { may_bubble, value } => {
                let cast = self.cast(id, value)?;
                if may_bubble {
                    cast.method("ok_or_else", vec![Expr::path("temper_core::Error::new")])
                        .try_()
                } else {
                    cast.method("unwrap", Vec::new())
                }
            }
            Node::Is { ty, value } => self.is(ty, value)?,
            Node::Identical { left, right } => self.identical(left, right)?,
            Node::Null {} => Expr::path("None"),
            Node::IsNull { value } => self
                .expr(value, Want::Borrowed)?
                .method("is_none", Vec::new()),
            Node::NonNull { value } => self.non_null(id, value, want)?,
            Node::AsNullable { value } => {
                Expr::path("Some").call(vec![self.expr(value, Want::Owned)?])
            }
            Node::EqNullable { op, left, right } => self.eq_nullable(op, left, right)?,
            Node::Coalesce { left, right } => self.coalesce(left, right)?,
            Node::OrElse { body, fallback } => self.or_else(ty, body, fallback)?,
            Node::Bubble { .. } => {
                if !self.bubbles {
                    return not_yet("bubble() where nothing handles it");
                }
                Expr::Return(Some(Box::new(fail())))
            }
            Node::Panic {} => Expr::Macro("panic".into(), Vec::new()),
            // `Arc::new(vec![…])`, as Kotlin's; a long one in parts
            // ([`crate::tree::Limits::list_part`]).
            Node::ListLit { items } => {
                let mut xs = Vec::new();
                for &item in p.nodes.list(items) {
                    xs.push(self.expr(item, Want::Owned)?);
                }
                // Functions made here as `Arc<dyn Fn…>`, by the item
                // type, where Rust would infer each closure's own type,
                // as for a generic parameter's `List<U?>` (`impl ToList`
                // coerces nothing).
                if p.nodes.list(items).iter().any(|&x| self.fresh_fun(x)) {
                    let item = match p.types.args(p.nodes.ty(id)).first() {
                        Some(&t) => self.ty(t)?,
                        None => return not_yet("a list literal without an item type"),
                    };
                    self.uses.insert("std::sync::Arc");
                    let made = Expr::path(format!("Arc::<Vec<{item}>>::new"));
                    return Ok(made.call(vec![Expr::Macro("vec".into(), xs)]));
                }
                if xs.len() <= self.limits.list_part || !xs.iter().all(Expr::is_plain) {
                    return Ok(self.arc(Expr::Macro("vec".into(), xs)));
                }
                let parts = (temper_tmpl::chunks::parts(xs, self.limits.list_part).into_iter())
                    .map(|part| {
                        let part = Expr::Macro("vec".into(), part);
                        let made = Expr::Closure(Vec::new(), Block::new(Vec::new(), Some(part)));
                        Expr::path("temper_core::part").call(vec![made])
                    })
                    .collect();
                let all = Expr::Macro("vec".into(), parts)
                    .method("into_iter", Vec::new())
                    .method("flatten", Vec::new())
                    .method("collect::<Vec<_>>", Vec::new());
                self.arc(all)
            }
            Node::FunctionLiteral { decl, params, body } => self.literal(id, decl, params, body)?,
            Node::FunctionRef { target } => self.function_ref(target)?,
            Node::CallValue {
                may_bubble,
                callee,
                args,
            } => {
                let call = self.call_value(callee, args)?;
                if may_bubble { call.try_() } else { call }
            }
            Node::ToFun { value } | Node::FromFun { value } => self.expr(value, want)?,
            other => return not_yet(format!("a {} expression", other.kind().name())),
        };
        Ok(e)
    }

    /// A local's value, cloned if its place wants one of its own and it
    /// isn't `Copy`.
    fn read(&self, decl: DeclId, ty: TypeId, want: Want) -> Expr {
        if self.is_cell(decl) {
            return self.read_cell(decl);
        }
        let name = Expr::path(self.name(decl));
        if matches!(want, Want::Owned | Want::IntoArc) && !self.is_copy(ty) {
            name.method("clone", Vec::new())
        } else {
            name
        }
    }

    fn op(&mut self, id: NodeId, op: temper_tmpl::ops::Op, args: &[NodeId], want: Want) -> R<Expr> {
        let p = self.p;
        let Some(spelling) = ops::spelling(op) else {
            return not_yet("an operator without a spelling");
        };
        if spelling == Spelling::Unary(Unary::Not) {
            if let Some(e) = self.is_some(args)? {
                return Ok(e);
            }
        }
        match (spelling, args) {
            (Spelling::Cat, _) => {
                // Only literals (`"a\u{FF61}b"`, from a template's
                // escapes) make one literal, not a `format!` without
                // arguments, which clippy flags.
                if let Some(text) = self.literal_text(id) {
                    return Ok(self.string(&text, want));
                }
                let (format, rest) = self.format(id)?;
                let mut margs = vec![Expr::Str(format)];
                margs.extend(rest);
                let f = Expr::Macro("format".into(), margs);
                Ok(match want {
                    Want::Display | Want::Borrowed => f,
                    Want::Owned | Want::IntoArc => self.arc(f),
                })
            }
            (Spelling::StrBin(op), &[a, b]) => {
                // `==` and the rest compare `Arc<String>`s as they are;
                // with a literal, `as_str()` and `&str`.
                // A literal in pieces (`"\\u"`) is one too.
                // So is a template's `format!`, a `String`.
                let lit = |n: NodeId| self.literal_text(n).is_some();
                let narrowed = |n: NodeId| matches!(p.nodes.get(n), Node::NonNull { .. });
                let (lit_a, lit_b) = (lit(a), lit(b));
                let (ea, eb) = (self.expr(a, Want::Borrowed)?, self.expr(b, Want::Borrowed)?);
                let formatted = |e: &Expr| matches!(e, Expr::Macro(name, _) if name == "format");
                let either = lit_a
                    || lit_b
                    || narrowed(a)
                    || narrowed(b)
                    || formatted(&ea)
                    || formatted(&eb);
                let side = |e: Expr, lit: bool| {
                    if either && !lit {
                        e.method("as_str", Vec::new())
                    } else {
                        e
                    }
                };
                Ok(Expr::bin(op, side(ea, lit_a), side(eb, lit_b)))
            }
            (Spelling::StrCmp, &[a, b]) => {
                let a = self.expr(a, Want::Borrowed)?;
                let b = self.expr(b, Want::Borrowed)?;
                let str = |e: Expr| match e {
                    Expr::Str(_) => e,
                    e => e.method("as_str", Vec::new()),
                };
                Ok(str(a).method("cmp", vec![str(b)]).cast("i32"))
            }
            (Spelling::Method("wrapping_neg"), &[a]) => {
                // A literal negated is a negative literal, but for the
                // least value, which has none.
                Ok(match self.expr(a, Want::Owned)? {
                    Expr::Lit(text) if text.starts_with(|c: char| c.is_ascii_digit()) => {
                        Expr::Lit(format!("-{text}"))
                    }
                    e => Self::typed(e, p.nodes.ty(a)).method("wrapping_neg", Vec::new()),
                })
            }
            _ => {
                let mut xs = Vec::new();
                for (i, &a) in args.iter().enumerate() {
                    // The first operand of an operator spelled as a method
                    // is its receiver.
                    xs.push(match spelling {
                        Spelling::Method(_) | Spelling::Shift(_) if i == 0 => {
                            self.receiver(a, true)?
                        }
                        Spelling::Cmp if i == 0 => self.receiver(a, false)?,
                        _ => self.expr(a, Want::Owned)?,
                    });
                }
                match ops::apply(spelling, xs) {
                    Some(e) => Ok(e),
                    None => not_yet("an operator with the wrong operands"),
                }
            }
        }
    }

    /// A chain of `String.cat` of literals only, as one string.
    fn literal_text(&self, id: NodeId) -> Option<String> {
        let p = self.p;
        match p.nodes.get(id) {
            Node::Op { op, args, .. } if ops::spelling(op) == Some(Spelling::Cat) => {
                let mut text = String::new();
                for &a in p.nodes.list(args) {
                    text.push_str(&self.literal_text(a)?);
                }
                Some(text)
            }
            Node::StringLit { value } => Some(p.strings.get(value).to_string()),
            _ => None,
        }
    }

    /// A string as a format string and its arguments: a chain of
    /// `String.cat`'s literal parts in the format string, an
    /// `Int32.toString()` without a radix as the int itself, and a local
    /// named in the format string (`{name}`).
    pub(crate) fn format(&mut self, id: NodeId) -> R<(String, Vec<Expr>)> {
        let mut format = String::new();
        let mut args = Vec::new();
        self.format_parts(id, &mut format, &mut args)?;
        Ok((format, args))
    }

    fn format_parts(&mut self, id: NodeId, format: &mut String, args: &mut Vec<Expr>) -> R<()> {
        let p = self.p;
        match p.nodes.get(id) {
            Node::Op { op, args: kids, .. } if ops::spelling(op) == Some(Spelling::Cat) => {
                for &a in p.nodes.list(kids) {
                    self.format_parts(a, format, args)?;
                }
            }
            Node::StringLit { value } => {
                format.push_str(&p.strings.get(value).replace('{', "{{").replace('}', "}}"));
            }
            _ => {
                // A class's plain `toString()` is its `Display`.
                let shown = match p.nodes.get(id) {
                    Node::CallMethod {
                        method,
                        may_bubble: false,
                        receiver,
                        ..
                    } if self.display_hook(method) => receiver,
                    _ => id,
                };
                let e = self.expr(shown, Want::Display)?;
                match e {
                    Expr::Path(name) if is_plain_name(&name) => {
                        format.push_str(&format!("{{{name}}}"));
                    }
                    e => {
                        format.push_str("{}");
                        args.push(e);
                    }
                }
            }
        }
        Ok(())
    }
}

/// `Err(temper_core::Error::new())`.
/// The parts of a comma-separated list, split at commas outside `<…>`.
fn split_top(text: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let (mut depth, mut start) = (0, 0);
    for (i, c) in text.char_indices() {
        match c {
            '<' => depth += 1,
            '>' => depth -= 1,
            ',' if depth == 0 => {
                out.push(text[start..i].trim());
                start = i + 1;
            }
            _ => {}
        }
    }
    if !text[start..].trim().is_empty() {
        out.push(text[start..].trim());
    }
    out
}

fn fail() -> Expr {
    Expr::path("Err").call(vec![Expr::path("temper_core::Error::new").call(Vec::new())])
}

/// Whether a name may go in a format string as `{name}`: a plain
/// identifier, not a raw one or a path.
fn is_plain_name(name: &str) -> bool {
    let mut chars = name.chars();
    chars.next().is_some_and(|c| c == '_' || c.is_alphabetic())
        && chars.all(|c| c == '_' || c.is_alphanumeric())
        && name != "_"
}

/// Whether an initializer is a number literal, which leaves a local's
/// type open in Rust (`{integer}`), so its methods can't be called; such
/// a local is annotated.
pub(crate) fn numeric_literal(e: &Expr) -> bool {
    matches!(e, Expr::Lit(text) if text.trim_start_matches('-').starts_with(|c: char| c.is_ascii_digit()))
}

/// [`numeric_literal`], or an `if`'s value whose first branch with a
/// value (not one that diverges) gives one, whose type Rust leaves open
/// too (`let n = if c { 4 } else { 7 };`), so a local it initializes is
/// annotated.
pub(crate) fn numeric_value(e: &Expr) -> bool {
    match e {
        Expr::If(_, then, els) => (then.tail.as_deref())
            .or(els.tail.as_deref())
            .is_some_and(numeric_value),
        e => numeric_literal(e),
    }
}

/// Whether an initializer is `None`, or `Some` of a number literal,
/// which leave a local's type open in Rust; such a local is annotated.
fn open_option(e: &Expr) -> bool {
    match e {
        Expr::Path(p) => p == "None",
        Expr::Call(f, args) => {
            matches!(&**f, Expr::Path(p) if p == "Some") && args.iter().all(numeric_literal)
        }
        // `if c { None } else { panic!() }`, as a `when`'s value of only
        // `null` and `panic()` is, or `{ return; }`: each branch open, or
        // never done.
        Expr::If(_, then, els) => {
            let open = |b: &Block| {
                b.tail
                    .as_deref()
                    .is_none_or(|t| open_option(t) || panics(t))
            };
            open(then) && open(els)
        }
        Expr::Block(b) => b.tail.as_deref().is_some_and(open_option),
        _ => false,
    }
}

/// Whether an expression is `panic!(…)`.
fn panics(e: &Expr) -> bool {
    matches!(e, Expr::Macro(name, _) if name == "panic")
}

/// A `Float64` literal.
fn float(value: f64) -> Expr {
    if value.is_nan() {
        Expr::path("f64::NAN")
    } else if value.is_infinite() {
        Expr::path(if value > 0.0 {
            "f64::INFINITY"
        } else {
            "f64::NEG_INFINITY"
        })
    } else {
        Expr::Lit(format!("{value:?}"))
    }
}

/// Whether a `return` continues in a function's last statement, so it
/// may end the function as its value instead: a `return` with a value,
/// or an `if` … `else` whose branches each end so.
fn tail_of(stmts: &mut Vec<Stmt>) -> Option<Expr> {
    // A block that ends them needn't end before they do, as a narrowed
    // `if let`'s scope (`is ValueResult` then `r.value ?? d`).
    if let Some(Stmt::Block(b)) = stmts.last() {
        if b.tail.is_none()
            && matches!(
                b.stmts.last(),
                Some(Stmt::Return(Some(_)) | Stmt::If { .. })
            )
        {
            if let Some(Stmt::Block(b)) = stmts.pop() {
                stmts.extend(b.stmts);
            }
        }
    }
    match stmts.last() {
        Some(Stmt::Return(Some(_))) => match stmts.pop() {
            Some(Stmt::Return(value)) => value,
            _ => None,
        },
        Some(Stmt::If {
            els: Some(els),
            then,
            ..
        }) => {
            let (mut then, mut els) = (then.clone(), els.clone());
            let then_tail = tail_of(&mut then.stmts)?;
            let els_tail = tail_of(&mut els.stmts)?;
            let Some(Stmt::If { cond, .. }) = stmts.pop() else {
                return None;
            };
            then.tail = Some(Box::new(then_tail));
            els.tail = Some(Box::new(els_tail));
            Some(nullables::unwrap_or(Expr::If(Box::new(cond), then, els)))
        }
        _ => None,
    }
}

/// How many times each declaration may be assigned on one path, 1, or 2
/// for more, or for any assignment in a loop; those never assigned left
/// out.
type Assignments = HashMap<DeclId, u32>;

/// What's assigned on one path through `id` ([`Assignments`]), but for
/// assignments of a local's own value ([`Translator::self_assignment`]).
fn assignments(tr: &Translator, id: NodeId) -> Assignments {
    let p = tr.p;
    // One after the other, adding into the larger.
    fn then(a: Assignments, b: Assignments) -> Assignments {
        let (mut a, b) = if a.len() < b.len() { (b, a) } else { (a, b) };
        for (d, n) in b {
            let m = a.entry(d).or_default();
            *m = (*m + n).min(2);
        }
        a
    }
    // One or the other.
    fn either(a: Assignments, b: Assignments) -> Assignments {
        let (mut a, b) = if a.len() < b.len() { (b, a) } else { (a, b) };
        for (d, n) in b {
            let m = a.entry(d).or_default();
            *m = (*m).max(n);
        }
        a
    }
    let all = |kids: &[NodeId]| {
        (kids.iter()).fold(Assignments::new(), |a, &k| then(a, assignments(tr, k)))
    };
    match p.nodes.get(id) {
        Node::Assign { .. } | Node::SetModuleLet { .. } if tr.self_assignment(id) => {
            Assignments::new()
        }
        Node::Assign { local: d, value } | Node::SetModuleLet { target: d, value } => {
            then(assignments(tr, value), Assignments::from([(d, 1)]))
        }
        Node::If { cond, then: t, els } => {
            let els = els.map_or_else(Assignments::new, |e| assignments(tr, e));
            then(assignments(tr, cond), either(assignments(tr, t), els))
        }
        Node::Switch { scrutinee, cases } => {
            let cases = (p.nodes.list(cases).iter())
                .fold(Assignments::new(), |a, &c| either(a, assignments(tr, c)));
            then(assignments(tr, scrutinee), cases)
        }
        Node::IfValue { cond, then: t, els } => {
            let branches = either(assignments(tr, t), assignments(tr, els));
            then(assignments(tr, cond), branches)
        }
        Node::While { .. } | Node::DoWhile { .. } => {
            let mut counts = all(p.nodes.kids(id));
            counts.values_mut().for_each(|n| *n = 2);
            counts
        }
        _ => all(p.nodes.kids(id)),
    }
}

/// A function's value: in an `if`, as `let x = if …; x` gives, each
/// branch's last `return v;` as its value `v` ([`tail_of`]), as clippy's
/// `needless_return` wants, and then, as there, an `if let` that's
/// `unwrap_or` as that ([`nullables::unwrap_or`]).
fn tail_returns(e: Expr) -> Expr {
    let Expr::If(cond, mut then, mut els) = e else {
        return e;
    };
    for b in [&mut then, &mut els] {
        b.tail = match b.tail.take() {
            Some(tail) => Some(Box::new(tail_returns(*tail))),
            None => tail_of(&mut b.stmts).map(Box::new),
        };
    }
    nullables::unwrap_or(Expr::If(cond, then, els))
}

/// Whether a loop has a `continue` of its own.
fn continues(p: &Program, id: NodeId, label: DeclId) -> bool {
    let mut found = false;
    walk(p, id, &mut |n| {
        found |= matches!(p.nodes.get(n), Node::Continue { label: l } if l == label);
    });
    found
}

/// A library's crate: its package's name ([`rust_name`]) with `_` for
/// `-`, as cargo names it (std's `temper_std`).
pub fn library_crate(p: &Program, name: &str) -> String {
    crate::names::crate_name(&rust_name(name, p.metadata_of(name)))
}

/// A library's package name: its config's `RustConfig` name
/// ([`crate::CONFIG`]; std's is `temper-std`, as Kotlin's), or else its
/// own name.
pub fn rust_name(name: &str, metadata: &temper_tmpl::Metadata) -> String {
    crate::CONFIG
        .get(name, metadata, "name")
        .unwrap_or(name)
        .into()
}

/// `item` after `attrs`, but a macro's after `#[cfg(test)]` alone: its
/// expansion isn't linted as dead code.
/// A `@fun` alias's doc comment, naming its parameters, which Rust's
/// function types can't: "Parameters: `left`, `right`.", or none.
fn fun_alias_doc(p: &Program, apply: DeclId) -> Vec<String> {
    let names = temper_tmpl::analysis::param_names(p, apply);
    match names.is_empty() {
        true => Vec::new(),
        false => {
            let names: Vec<String> = names.iter().map(|n| format!("`{n}`")).collect();
            vec![format!("Parameters: {}.", names.join(", "))]
        }
    }
}

fn attributed(attrs: &[&'static str], item: Item) -> Item {
    let attrs: Vec<&'static str> = match item {
        Item::Macro(_) => attrs.iter().copied().filter(|&a| a == CFG_TEST).collect(),
        _ => attrs.to_vec(),
    };
    match attrs.is_empty() {
        true => item,
        false => Item::Attributed {
            attrs,
            item: Box::new(item),
        },
    }
}

/// `use`s of `paths`, `std::sync`'s together.
fn use_items(paths: &BTreeSet<&str>) -> Vec<Item> {
    let mut uses = Vec::new();
    let std_sync: Vec<&str> = (paths.iter())
        .filter_map(|u| u.strip_prefix("std::sync::"))
        .collect();
    match std_sync[..] {
        [] => {}
        [one] => uses.push(Item::Use(format!("std::sync::{one}"))),
        _ => uses.push(Item::Use(format!("std::sync::{{{}}}", std_sync.join(", ")))),
    }
    for u in paths {
        if !u.starts_with("std::sync::") {
            uses.push(Item::Use(u.to_string()));
        }
    }
    uses
}

/// A module's library parts: its items and init block.
fn library_roots(module: &Module) -> impl Iterator<Item = NodeId> + '_ {
    module.items.iter().chain([&module.init]).copied()
}

/// The module `let`s that nodes under `roots` read through their
/// getters: not a `var`'s own read in an update that reads only it,
/// which reads it under the write lock ([`Translator::write_var`]).
fn module_reads(p: &Program, roots: impl IntoIterator<Item = NodeId>) -> HashSet<DeclId> {
    let mut out = HashSet::new();
    let mut under_lock = HashSet::new();
    for root in roots {
        walk(p, root, &mut |id| match p.nodes.get(id) {
            Node::SetModuleLet { target, value } if reads_only_itself(p, target, value) => {
                walk(p, value, &mut |read| {
                    if matches!(p.nodes.get(read), Node::GetModuleLet { target: t } if t == target)
                    {
                        under_lock.insert(read);
                    }
                });
            }
            Node::GetModuleLet { target } if !under_lock.contains(&id) => {
                out.insert(target);
            }
            _ => {}
        });
    }
    out
}

/// A module's name in Rust, for a part of its path: `_` for `-`, and a
/// raw identifier for a keyword.
pub fn module_name(part: &str) -> String {
    let name = crate::names::crate_name(part);
    if RAW_KEYWORDS.contains(&name.as_str()) {
        format!("r#{name}")
    } else {
        name
    }
}

/// A test's function name: its name in snake case, ASCII letters, digits,
/// and `_` only, with `test_` before one that would be a keyword or not
/// an identifier, numbered past those already used.
fn test_name(text: &str, used: &mut BTreeSet<String>) -> String {
    let mut name = String::new();
    for c in snake_case(text).chars() {
        if c.is_ascii_alphanumeric() {
            name.push(c);
        } else if !name.is_empty() && !name.ends_with('_') {
            name.push('_');
        }
    }
    let mut name = name.trim_end_matches('_').to_string();
    let reserved = RAW_KEYWORDS.contains(&name.as_str())
        || crate::names::KEYWORDS.contains(&name.as_str())
        || crate::names::PRINTED.contains(&name.as_str());
    if name.is_empty() || name.starts_with(|c: char| c.is_ascii_digit()) || reserved {
        name.insert_str(0, "test_");
    }
    let mut unique = name.clone();
    let mut n = 2;
    while !used.insert(unique.clone()) {
        unique = format!("{name}_{n}");
        n += 1;
    }
    unique
}

/// Whether an expression is `x.as_ref().unwrap()`, a narrowed value
/// borrowed already.
pub(crate) fn borrowed_unwrap(e: &Expr) -> bool {
    matches!(e, Expr::Method(inner, unwrap, _)
        if unwrap == "unwrap" && matches!(&**inner, Expr::Method(_, r, _) if r == "as_ref"))
}

/// A type parameter's bounds, and through those that are type parameters
/// theirs, each once: what binds `V` in `<W extends Titled, V extends W>`
/// is a `W` and so a `Titled` too, which Rust needs said of `V`.
fn transitive_bounds(p: &Program, tp: DeclId) -> Vec<TypeId> {
    let mut out: Vec<TypeId> = Vec::new();
    let mut seen = vec![tp];
    let mut work: Vec<TypeId> = p.decls.supers(tp).iter().rev().copied().collect();
    while let Some(b) = work.pop() {
        if out.contains(&b) {
            continue;
        }
        out.push(b);
        if let TypeData::TypeParam { decl } = p.types.get(b) {
            if !seen.contains(&decl) {
                seen.push(decl);
                work.extend(p.decls.supers(decl).iter().rev().copied());
            }
        }
    }
    out
}
