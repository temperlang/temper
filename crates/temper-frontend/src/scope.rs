//! Scopes and symbols, and looking names up in them.
//!
//! Names are kept simple (notes/history/milestone-3.md, "Names"): a name's text is
//! an interned `NameId`; resolution is a side table from each use node to a
//! [`SymbolId`]; and symbols are one flat table of plain structs. Macros
//! that mean a particular builtin insert a name already resolved to its
//! symbol, so user declarations can't capture it. A temporary name from the
//! syntax step (never interned) gets a synthetic symbol when it's declared.
//!
//! A scope is complete once every declaration in it is known: for a
//! block, once each of its statements has had its macro expanded, as far as
//! needed to see whether it declares something. A lookup that reaches an
//! incomplete scope without finding its name waits for that scope to
//! complete, so a name never resolves outward past a declaration that's
//! still to come. The exception is a statement's own macro name, looked up
//! while its block is still being read: it sees the declarations before it
//! (see [`Lookup`]).

use crate::builtins::{Builtin, Constant, Function};
use crate::core::{ROLE_MASK, let_parts};
use std::collections::HashMap;
use temper_syntax::names::{NameId, Names};
use temper_syntax::tree::{NodeId, NodeKind, Span, Tree};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct ScopeId(pub u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct SymbolId(pub u32);

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScopeKind {
    Builtins,
    Module,
    /// A function's parameters.
    Fn,
    Block,
    /// A loop, for `break` and `continue` without a label.
    Loop,
    /// A labeled block, for `break` and `continue` with its label.
    Label(NameId),
    /// A `for … of` loop's body function's parameter; jumps reach through
    /// it (see [`crate::core::FN_LOOP_BODY`]).
    LoopBody,
    /// A class's or interface's members, after a synthetic `this`.
    Class,
    /// A generic class's or function's type parameters, around its own
    /// scope, so that they cover supertypes and parameters' types too.
    TypeParams,
}

#[derive(Clone, Debug)]
pub struct Scope {
    pub parent: Option<ScopeId>,
    pub kind: ScopeKind,
    /// The node that made it: a block, function, loop or class.
    pub node: NodeId,
    /// Its symbols in order of declaration, each at its slot, even one
    /// withdrawn from lookups ([`Scopes::withdraw`]); to list what names
    /// mean, read [`Scopes::listed`].
    pub names: Vec<(NameId, SymbolId)>,
    pub complete: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SymbolKind {
    Builtin(Builtin),
    TopLevel,
    Parameter,
    Local,
    /// A class's member: a field, method, getter, setter or constructor.
    /// A getter and setter share a name, so lookups find the last one.
    Member,
    /// Made by the compiler, like a call join's delegate parameter.
    Synthetic,
    /// A type parameter. The interpreter ignores types, so no frame holds
    /// it.
    TypeParam,
    /// A module namespace, `let rx = import("std/regex")`
    /// ([`Namespace`]): a name only for `rx.member`, which settling
    /// replaces with the export it names, so nothing after settling
    /// reads it.
    Namespace,
}

/// A module namespace, `let rx = import("std/regex")`, as
/// [`Scopes::namespace`] gives it for its symbol.
#[derive(Clone, Debug)]
pub struct Namespace {
    /// The path imported, as `std/regex`.
    pub path: String,
    /// The module's scope, whose exports `rx.member` names; for core,
    /// the builtins' ([`BUILTINS`]).
    pub scope: ScopeId,
    /// The declaration's name, `rx` in `let rx = …`, left out of the
    /// settled tree with its declaration.
    pub name: NodeId,
}

/// A declared name.
#[derive(Clone, Copy, Debug)]
pub struct Symbol {
    pub name: NameId,
    pub kind: SymbolKind,
    /// The scope it's declared in.
    pub owner: ScopeId,
    /// Its index among its scope's symbols, its place in a run-time frame.
    pub slot: u32,
    /// The declaration, a `Let`; for builtins, none.
    pub decl: Option<NodeId>,
    /// Declared `var`, so it may be assigned.
    pub mutable: bool,
    pub exported: bool,
    /// Where in its scope it isn't visible: a block's locals other than
    /// functions and classes, before their declaration ends; a module's
    /// `var`, in its own initializer, as a local `var` is there; nothing
    /// else, anywhere (empty).
    pub hidden: Span,
    /// A class header's `@noProperty` input, which its class's
    /// initializers read by name, ahead of a member of the same name, and
    /// its methods don't see ([`Scopes::lookup`]).
    pub input: bool,
    /// The symbol of the same name declared before it in its scope, if
    /// any ([`Scopes::named`]).
    shadows: Option<SymbolId>,
    /// Taken out of lookups ([`Scopes::withdraw`]).
    withdrawn: bool,
}

impl Symbol {
    /// Whether it's visible at source position `pos` in its scope.
    pub fn visible_at(&self, pos: u32) -> bool {
        !(self.hidden.start..self.hidden.end).contains(&pos)
    }
}

/// The result of a lookup.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lookup {
    Found(SymbolId),
    /// Not found so far; this scope is incomplete.
    Wait(ScopeId),
    Missing,
}

#[derive(Debug, Default)]
pub struct Scopes {
    pub scopes: Vec<Scope>,
    pub symbols: Vec<Symbol>,
    /// The latest symbol of each name in each scope, so a lookup needn't
    /// scan a module's names; the rest follow from its
    /// [`Symbol::shadows`].
    latest: HashMap<(ScopeId, NameId), SymbolId>,
    /// Where each alias of a name ends ([`Scopes::type_symbol`]), found
    /// once its names are resolved ([`Scopes::end_aliases`]): none for
    /// one that leads into a cycle.
    alias_ends: HashMap<SymbolId, Option<SymbolId>>,
    /// How many symbols [`Scopes::end_aliases`] has looked at: those
    /// before a round's are settled, so their aliases' ends don't change.
    aliases_ended: usize,
    /// The symbol each name node resolved to.
    resolved: HashMap<NodeId, SymbolId>,
    /// The scope each block, function and loop made.
    node_scopes: HashMap<NodeId, ScopeId>,
    builtins: HashMap<NameId, SymbolId>,
    hidden: HashMap<Builtin, SymbolId>,
    /// Each module namespace, by its symbol.
    namespaces: HashMap<SymbolId, Namespace>,
    /// Each `rx.member` settled into the export it names: the node it
    /// became, a name, and `rx`'s, which the settled tree leaves out, for
    /// editors.
    qualified: HashMap<NodeId, NodeId>,
}

pub const BUILTINS: ScopeId = ScopeId(0);

impl Scopes {
    /// Scopes with just the builtins, as named in `names`, and
    /// `testServerPort` if given.
    pub fn new(names: &mut Names, test_server_port: Option<i32>) -> Scopes {
        let mut scopes = Scopes::default();
        scopes.scopes.push(Scope {
            parent: None,
            kind: ScopeKind::Builtins,
            node: NodeId(u32::MAX),
            names: Vec::new(),
            complete: true,
        });
        let port = test_server_port.map(|p| Builtin::Value(Constant::TestServerPort(p)));
        let all = crate::builtins::BUILTINS.iter().map(|&(n, b)| (n, b));
        let all = all.chain(port.map(|b| (b.name(), b)));
        let types = crate::builtins::TYPES
            .iter()
            .enumerate()
            .map(|(i, &n)| (n, Builtin::Type(i as u8)));
        for (text, builtin) in all.chain(types) {
            let name = names.intern(text);
            let b = scopes.declare(BUILTINS, name, SymbolKind::Builtin(builtin), None, false);
            scopes.builtins.insert(name, b);
            scopes.hidden.insert(builtin, b);
        }
        // Builtins that macros refer to but source can't name.
        for function in [
            Function::Cat,
            Function::FnType,
            Function::Angle,
            Function::List,
            Function::LinkService,
        ] {
            let builtin = Builtin::Function(function);
            let name = names.intern(builtin.name());
            let id = SymbolId(scopes.symbols.len() as u32);
            let kind = SymbolKind::Builtin(builtin);
            let (owner, slot, decl, mutable, exported) = (BUILTINS, u32::MAX, None, false, false);
            scopes.symbols.push(Symbol {
                name,
                kind,
                owner,
                slot,
                decl,
                mutable,
                exported,
                hidden: Span::default(),
                input: false,
                shadows: None,
                withdrawn: false,
            });
            scopes.hidden.insert(builtin, id);
        }
        scopes
    }

    /// The symbol for a builtin that macros refer to by itself, like `cat`
    /// or `==`, whatever names are in scope.
    pub fn hidden(&self, builtin: Builtin) -> SymbolId {
        self.hidden[&builtin]
    }

    pub fn add(
        &mut self,
        parent: ScopeId,
        kind: ScopeKind,
        node: NodeId,
        complete: bool,
    ) -> ScopeId {
        let id = ScopeId(self.scopes.len() as u32);
        self.scopes.push(Scope {
            parent: Some(parent),
            kind,
            node,
            names: Vec::new(),
            complete,
        });
        if !matches!(kind, ScopeKind::Label(_) | ScopeKind::TypeParams) {
            self.node_scopes.insert(node, id);
        }
        id
    }

    pub fn get(&self, id: ScopeId) -> &Scope {
        &self.scopes[id.0 as usize]
    }

    pub fn complete(&mut self, id: ScopeId) {
        self.scopes[id.0 as usize].complete = true;
    }

    /// The scope a block, function or loop made, if it was visited.
    pub fn of_node(&self, node: NodeId) -> Option<ScopeId> {
        self.node_scopes.get(&node).copied()
    }

    pub fn declare(
        &mut self,
        scope: ScopeId,
        name: NameId,
        kind: SymbolKind,
        decl: Option<NodeId>,
        mutable: bool,
    ) -> SymbolId {
        let id = SymbolId(self.symbols.len() as u32);
        let s = &mut self.scopes[scope.0 as usize];
        let slot = s.names.len() as u32;
        s.names.push((name, id));
        let exported = false;
        let shadows = self.latest.insert((scope, name), id);
        self.symbols.push(Symbol {
            name,
            kind,
            owner: scope,
            slot,
            decl,
            mutable,
            exported,
            hidden: Span::default(),
            input: false,
            shadows,
            withdrawn: false,
        });
        id
    }

    /// A type parameter that no scope names, as `O` in core's `Listed.map<O>`,
    /// which typing reads from core's signatures, not from a declaration.
    pub fn unnamed_type_param(&mut self, name: NameId) -> SymbolId {
        let id = SymbolId(self.symbols.len() as u32);
        self.symbols.push(Symbol {
            name,
            kind: SymbolKind::TypeParam,
            owner: BUILTINS,
            slot: u32::MAX,
            decl: None,
            mutable: false,
            exported: false,
            hidden: Span::default(),
            input: false,
            shadows: None,
            withdrawn: false,
        });
        id
    }

    /// Marks a member as a `@noProperty` input ([`Symbol::input`]).
    pub fn mark_input(&mut self, id: SymbolId) {
        self.symbols[id.0 as usize].input = true;
    }

    /// Hides a symbol in part of its scope ([`Symbol::hidden`]).
    pub fn hide(&mut self, id: SymbolId, hidden: Span) {
        self.symbols[id.0 as usize].hidden = hidden;
    }

    /// Gives a symbol another name, as a pass that changes what a
    /// temporary holds does.
    pub fn rename(&mut self, id: SymbolId, name: NameId) {
        let symbol = &mut self.symbols[id.0 as usize];
        let old = std::mem::replace(&mut symbol.name, name);
        let owner = symbol.owner;
        for entry in &mut self.scopes[owner.0 as usize].names {
            if entry.1 == id {
                entry.0 = name;
            }
        }
        // Out of the old name's symbols and into the new name's, which
        // stay latest first, as declared.
        let mut old_all: Vec<SymbolId> = self.named(owner, old).collect();
        let Some(i) = old_all.iter().position(|&b| b == id) else {
            return;
        };
        old_all.remove(i);
        let mut new_all: Vec<SymbolId> = self.named(owner, name).collect();
        new_all.insert(new_all.partition_point(|&b| b > id), id);
        self.link(owner, old, &old_all);
        self.link(owner, name, &new_all);
    }

    /// Takes a symbol out of its scope's lookups ([`Scopes::named`]),
    /// keeping its slot: a wildcard import's, which an explicit
    /// declaration of its name beats. A withdrawn symbol leaves every
    /// chain for good.
    pub fn withdraw(&mut self, id: SymbolId) {
        let Symbol { owner, name, .. } = *self.symbol(id);
        let rest: Vec<SymbolId> = self.named(owner, name).filter(|&b| b != id).collect();
        self.link(owner, name, &rest);
        self.symbols[id.0 as usize].withdrawn = true;
    }

    /// Makes `list`, latest first, the symbols of a name in a scope.
    fn link(&mut self, scope: ScopeId, name: NameId, list: &[SymbolId]) {
        match list.first() {
            Some(&b) => self.latest.insert((scope, name), b),
            None => self.latest.remove(&(scope, name)),
        };
        for (i, &b) in list.iter().enumerate() {
            self.symbols[b.0 as usize].shadows = list.get(i + 1).copied();
        }
    }

    /// A scope's symbols, latest first, but those withdrawn from lookups:
    /// what to scan for what its names mean, as completion does.
    pub fn listed(&self, scope: ScopeId) -> impl Iterator<Item = (NameId, SymbolId)> + '_ {
        (self.get(scope).names.iter().rev().copied()).filter(|&(_, b)| !self.symbol(b).withdrawn)
    }

    /// The symbols of a name declared in a scope, latest first.
    pub fn named(&self, scope: ScopeId, name: NameId) -> impl Iterator<Item = SymbolId> + '_ {
        let latest = self.latest.get(&(scope, name)).copied();
        std::iter::successors(latest, |&b| self.symbol(b).shadows)
    }

    pub fn export(&mut self, id: SymbolId) {
        self.symbols[id.0 as usize].exported = true;
    }

    pub fn symbol(&self, id: SymbolId) -> &Symbol {
        &self.symbols[id.0 as usize]
    }

    /// Whether `from`, inside `class`'s scope, is in one of its methods,
    /// getters, setters, or constructor: under a function's scope right
    /// in the class's.
    fn in_method(&self, from: ScopeId, class: ScopeId) -> bool {
        let mut below = None;
        let mut at = from;
        while at != class {
            below = Some(at);
            match self.get(at).parent {
                Some(parent) => at = parent,
                None => return false,
            }
        }
        below.is_some_and(|b| self.get(b).kind == ScopeKind::Fn)
    }

    /// Looks a name used at source position `pos` up from a scope outward.
    /// With `so_far`, the starting scope counts as complete, for a
    /// statement's macro name.
    pub fn lookup(&self, from: ScopeId, name: NameId, so_far: bool, pos: u32) -> Lookup {
        let mut at = Some(from);
        while let Some(id) = at {
            let scope = self.get(id);
            // Later declarations shadow earlier ones in the same scope.
            let visible = |&b: &SymbolId| self.symbol(b).visible_at(pos);
            let mut named = self.named(id, name).filter(visible);
            let mut found = named.next();
            // A `@noProperty` input is what initializers read, ahead of a
            // getter of the same name, and methods don't see it.
            let input = |b: SymbolId| self.symbol(b).input;
            if scope.kind == ScopeKind::Class && found.is_some_and(|b| !input(b)) {
                let shadowed = named.find(|&b| input(b));
                if shadowed.is_some() && !self.in_method(from, id) {
                    found = shadowed;
                }
            } else if scope.kind == ScopeKind::Class && found.is_some() && self.in_method(from, id)
            {
                found = named.find(|&b| !input(b));
            }
            if let Some(b) = found {
                return Lookup::Found(b);
            }
            if !(scope.complete || so_far && id == from) {
                return Lookup::Wait(id);
            }
            at = scope.parent;
        }
        Lookup::Missing
    }

    /// Declares a module namespace in `scope`.
    pub fn declare_namespace(&mut self, scope: ScopeId, name: NameId, ns: Namespace) -> SymbolId {
        let id = self.declare(scope, name, SymbolKind::Namespace, None, false);
        self.resolve(ns.name, id);
        self.namespaces.insert(id, ns);
        id
    }

    /// The module namespace a symbol is, if it is one.
    pub fn namespace(&self, symbol: SymbolId) -> Option<&Namespace> {
        self.namespaces.get(&symbol)
    }

    /// The module namespaces, by their symbols, in no order.
    pub fn namespaces(&self) -> impl Iterator<Item = (SymbolId, &Namespace)> {
        self.namespaces.iter().map(|(&s, ns)| (s, ns))
    }

    /// Records that `node`, a name now, was `rx.member`, with `rx` the
    /// name node `qualifier`, resolved to its namespace.
    pub fn qualify(&mut self, node: NodeId, qualifier: NodeId) {
        self.qualified.insert(node, qualifier);
    }

    /// The name nodes of namespaces that qualified names, `rx` in each
    /// `rx.member`, in no order.
    pub fn qualifiers(&self) -> impl Iterator<Item = NodeId> + '_ {
        self.qualified.values().copied()
    }

    /// The namespace's name node a name was qualified by, `rx` in
    /// `rx.member`, if it was.
    pub fn qualifier(&self, node: NodeId) -> Option<NodeId> {
        self.qualified.get(&node).copied()
    }

    /// What the module whose scope is `scope` exports as `name`: its
    /// exported declaration of it; or, for core's ([`BUILTINS`]), its
    /// builtin of that name, but for macros and operators.
    pub fn exported(&self, scope: ScopeId, name: NameId, names: &Names) -> Option<SymbolId> {
        self.exports(scope, names)
            .find(|&(n, _)| n == name)
            .map(|(_, s)| s)
    }

    /// What the module whose scope is `scope` exports, as
    /// [`Scopes::exported`] reads them, latest first.
    pub fn exports<'a>(
        &'a self,
        scope: ScopeId,
        names: &'a Names,
    ) -> impl Iterator<Item = (NameId, SymbolId)> + 'a {
        let core = scope == BUILTINS;
        self.listed(scope).filter(move |&(n, b)| {
            let symbol = self.symbol(b);
            match symbol.kind {
                SymbolKind::Builtin(Builtin::Macro(_)) => false,
                SymbolKind::Builtin(_) if core => {
                    (names.get(n)).starts_with(|c: char| c.is_alphabetic() || c == '_')
                }
                _ => symbol.exported,
            }
        })
    }

    /// The builtin with a name, as for builtin names like `.`.
    pub fn builtin(&self, name: NameId) -> Option<SymbolId> {
        self.builtins.get(&name).copied()
    }

    pub fn resolve(&mut self, node: NodeId, symbol: SymbolId) {
        self.resolved.insert(node, symbol);
    }

    /// The symbol a name node resolved to.
    pub fn resolved(&self, node: NodeId) -> Option<SymbolId> {
        self.resolved.get(&node).copied()
    }

    /// The builtin a name node resolved to, if it did.
    pub fn resolved_builtin(&self, node: NodeId) -> Option<Builtin> {
        match self.symbol(self.resolved(node)?).kind {
            SymbolKind::Builtin(b) => Some(b),
            _ => None,
        }
    }

    /// The type expression an alias names, as `C<Int>` for `let Alias =
    /// C<Int>;`, if `symbol` is one: a `let`, top-level or local, not a
    /// `var` and without a declared type, whose initializer is a name, a
    /// type given arguments, a nullable type, or a function type. Imports
    /// make aliases too: `let { C } = import(…)` and a namespace's `ns.C`
    /// both name the exporting module's `C` (notes/typing.md, "Type
    /// aliases").
    pub fn alias_init(&self, tree: &Tree, symbol: SymbolId) -> Option<NodeId> {
        let s = self.symbol(symbol);
        let decl = s.decl.filter(|&d| {
            matches!(s.kind, SymbolKind::TopLevel | SymbolKind::Local)
                && !s.mutable
                && tree.kind(d) == NodeKind::Let
                && tree.data(d) & ROLE_MASK == 0
        })?;
        let (_, None, Some(init)) = let_parts(tree, decl) else {
            return None;
        };
        let is_type = tree.kind(init) == NodeKind::RightName
            || tree.kind(init) == NodeKind::Call
                && matches!(
                    (tree.children(init).first()).and_then(|&c| self.resolved_builtin(c)),
                    Some(Builtin::Function(
                        Function::Angle | Function::Nullable | Function::FnType
                    ))
                );
        is_type.then_some(init)
    }

    /// The symbol a type's name ends at, through aliases of names
    /// ([`Scopes::alias_init`]): a builtin type, a class or interface, a
    /// type parameter, or an alias of something other than a name, as
    /// `let M = Map<String, Int>`. Every rule about types reads names
    /// through this, so that `S`, `let A = S`, `ns.S`, and an imported `S`
    /// are checked alike. An alias that names itself, even through
    /// others, ends at itself.
    pub fn type_symbol(&self, tree: &Tree, symbol: SymbolId) -> SymbolId {
        let end = match self.alias_ends.get(&symbol) {
            Some(&end) => end,
            // Not one found already, as before names are all resolved.
            None => self.alias_end(tree, symbol, &mut HashMap::new()),
        };
        end.unwrap_or(symbol)
    }

    /// Finds where each alias of a name ends, once, as each use of a name
    /// would follow its chain again, and some chains are long: of the
    /// symbols added since it last looked, as a round settles only what
    /// it added ([`crate::settle::incremental`]).
    pub fn end_aliases(&mut self, tree: &Tree) {
        let mut ends = std::mem::take(&mut self.alias_ends);
        for b in self.aliases_ended..self.symbols.len() {
            self.alias_end(tree, SymbolId(b as u32), &mut ends);
        }
        self.aliases_ended = self.symbols.len();
        self.alias_ends = ends;
    }

    /// Whether where each alias ends is as [`Scopes::end_aliases`] found,
    /// for debug builds to check that settling didn't change it after.
    pub fn alias_ends_hold(&self, tree: &Tree) -> bool {
        let mut fresh = HashMap::new();
        (self.alias_ends.iter()).all(|(&b, &end)| self.alias_end(tree, b, &mut fresh) == end)
    }

    /// Where an alias of a name ends, as [`Scopes::type_symbol`] has it,
    /// or none in a cycle, noting in `ends` where each alias it passes
    /// ends and reading it there for those already noted.
    fn alias_end(
        &self,
        tree: &Tree,
        symbol: SymbolId,
        ends: &mut HashMap<SymbolId, Option<SymbolId>>,
    ) -> Option<SymbolId> {
        let mut passed = Vec::new();
        let mut at = symbol;
        let end = loop {
            if let Some(&end) = ends.get(&at) {
                break end;
            }
            let next = self
                .alias_init(tree, at)
                .filter(|&init| tree.kind(init) == NodeKind::RightName)
                .and_then(|init| self.resolved(init));
            let Some(next) = next else {
                break Some(at);
            };
            // Noted as in a cycle until the end is found, so one met
            // again is.
            ends.insert(at, None);
            passed.push(at);
            at = next;
        };
        for b in passed {
            ends.insert(b, end);
        }
        end
    }

    /// The builtin type a name names, directly or through aliases and
    /// namespaces ([`Scopes::type_symbol`]), as an index into
    /// [`crate::builtins::TYPES`].
    pub fn type_builtin(&self, tree: &Tree, node: NodeId) -> Option<u8> {
        let symbol = self.type_symbol(tree, self.resolved(node)?);
        match self.symbol(symbol).kind {
            SymbolKind::Builtin(Builtin::Type(i)) => Some(i),
            _ => None,
        }
    }

    /// The enclosing scopes from `from` outward, up to its function or class.
    pub fn within_function(&self, from: ScopeId) -> impl Iterator<Item = &Scope> {
        let mut at = Some(from);
        let mut stop = false;
        std::iter::from_fn(move || {
            if stop {
                return None;
            }
            let scope = self.get(at?);
            at = scope.parent;
            stop = matches!(
                scope.kind,
                ScopeKind::Fn | ScopeKind::Class | ScopeKind::Module
            );
            Some(scope)
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Renaming a symbol that shadows or is shadowed keeps each name's
    /// symbols latest first, so lookups find the latest declared.
    #[test]
    fn rename_keeps_shadowing() {
        let mut names = Names::new();
        let mut scopes = Scopes::new(&mut names, None);
        let (x, t) = (names.intern("x"), names.intern("t"));
        let scope = scopes.add(BUILTINS, ScopeKind::Module, NodeId(0), true);
        let b1 = scopes.declare(scope, x, SymbolKind::Local, None, false);
        let b2 = scopes.declare(scope, x, SymbolKind::Local, None, false);
        let named = |scopes: &Scopes, name| scopes.named(scope, name).collect::<Vec<_>>();
        assert_eq!(named(&scopes, x), [b2, b1]);
        scopes.rename(b1, t);
        assert_eq!((named(&scopes, x), named(&scopes, t)), (vec![b2], vec![b1]));
        scopes.rename(b1, x);
        assert_eq!(named(&scopes, x), [b2, b1]);
        assert!(named(&scopes, t).is_empty());
        scopes.rename(b2, t);
        assert_eq!(scopes.lookup(scope, x, false, 0), Lookup::Found(b1));
        assert_eq!(scopes.lookup(scope, t, false, 0), Lookup::Found(b2));
    }
}
