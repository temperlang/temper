//! Denesting blocks: a block standing as a statement in another block
//! (or in a block's value) replaced by its statements where that changes
//! no name's meaning, so output keeps braces only where they scope
//! something (notes/tmpl/profiles.md, "Denesting blocks"). Lowerings make
//! blocks freely, as `for` loops, `assert`s, and macros do, since each
//! swaps one node for one.
//!
//! Each backend runs [`denest`] last, after naming, with its [`Rules`],
//! so no name changes: naming has decided where names may repeat, and
//! the blocks that let them stay. A block's statements join its parent's
//! when:
//!
//! 1. it's the only statement of its parent block, whose scope then
//!    holds nothing else;
//! 2. it declares nothing;
//! 3. its parent is a block, and every local it declares has an output
//!    name that no other local or parameter of its function has, nested
//!    functions included; or
//! 4. the backend may declare a name again in one scope
//!    ([`Rules::redeclares`]).
//!
//! A block's value's statements share the scope around the value, as
//! naming sees them, and backends that write them before its statement
//! put their locals beside others there (C# numbers those that share a
//! name with any other), so a block with locals joins them by rule 4
//! only.
//!
//! What a block declares is the `let`s naming scopes to it: its own, and
//! those of the blocks' values in its statements, which share its scope.
//! (A function literal's parameters are its own; they count among the
//! names, so a local that joins its parent's never meets one.) A `Void`
//! block's value whose value is `void`, standing as a statement, becomes
//! a block, denested as any is.
//!
//! Loop bodies, branches, and case bodies are fields, never denested
//! away, so locals stay fresh each time round. Labels, lock scopes, and
//! `goto` targets aren't tmpl's: backends write those themselves. The
//! pass is linear in the program's size: each statement is placed once.

use std::collections::{HashMap, HashSet};

use crate::ids::NodeId;
use crate::naming::NameMap;
use crate::schema::{Kind, Node};
use crate::{Builder, Program};

/// What a backend's scopes allow, for [`denest`].
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Rules {
    /// Whether a name may be declared again in one scope, as Rust's and
    /// Python's may, whose function-scoped naming keeps two locals of one
    /// name from being alive at once: then every block's statements join
    /// its parent's.
    pub redeclares: bool,
    /// Whether a block that declares locals keeps them, but where it's its
    /// parent's only statement: as Lua's `do … end`, which frees their
    /// slots toward its 200 locals alive at once.
    pub keep_lets: bool,
}

/// The program with blocks denested by `rules`, given the output names
/// naming gave it; `None` where nothing changes.
pub fn denest(p: &Program, names: &NameMap, rules: Rules) -> Option<Program> {
    let mut pass = Pass {
        p,
        names,
        rules,
        counts: HashMap::new(),
        flat: HashSet::new(),
        voided: HashSet::new(),
        changed: Vec::new(),
    };
    for m in &p.modules {
        let mut scopes: Vec<Vec<NodeId>> = Vec::new();
        for item in m.all_items().chain(m.tests.iter().copied()) {
            match p.nodes.get(item) {
                Node::Class { members, .. } | Node::Interface { members, .. } => {
                    scopes.extend(p.nodes.list(members).iter().map(|&m| vec![m]))
                }
                _ => scopes.push(vec![item]),
            }
        }
        // The test init continues the init's scope.
        scopes.push([m.init].into_iter().chain(m.test_init).collect());
        for roots in scopes {
            pass.scope(&roots);
        }
    }
    if pass.changed.is_empty() {
        return None;
    }
    let mut b = Builder::from_program(p.clone());
    let changed = std::mem::take(&mut pass.changed);
    // A block that joins its parent's goes with it.
    for id in changed.into_iter().filter(|id| !pass.flat.contains(id)) {
        let mut stmts = Vec::new();
        pass.expand(pass.stmts(id), &mut stmts);
        let made = match p.nodes.get(id) {
            Node::BlockValue { value, .. } => b.block_value(p.nodes.ty(id), &stmts, value),
            _ => b.block(&stmts),
        };
        b.replace_with(id, made);
    }
    b.renumber();
    Some(b.finish())
}

struct Pass<'p> {
    p: &'p Program,
    names: &'p NameMap,
    rules: Rules,
    /// How many of the scope's declarations have each output name.
    counts: HashMap<&'p str, u32>,
    /// The blocks whose statements join their parent's.
    flat: HashSet<NodeId>,
    /// The `void` blocks' values standing as statements, which become
    /// blocks: their `ExprStatement`s.
    voided: HashSet<NodeId>,
    /// The blocks and blocks' values, and those statements, that remain
    /// with other statements than they had.
    changed: Vec<NodeId>,
}

/// What a block's statements come to, once its own blocks are denested.
#[derive(Clone, Copy)]
struct Summary {
    /// How many statements it holds.
    count: usize,
    /// Its one statement, where it holds one.
    only: Option<NodeId>,
    /// Whether it declares anything.
    declares: bool,
    /// Whether every name it declares is its function's alone.
    unique: bool,
}

impl<'p> Pass<'p> {
    /// Denests the blocks of one function, method, test, or init, whose
    /// names are counted together.
    fn scope(&mut self, roots: &[NodeId]) {
        let p = self.p;
        self.counts.clear();
        for &root in roots {
            crate::analysis::walk(p, root, &mut |id| {
                if let Node::Let { local: d, .. } | Node::Param { decl: d } = p.nodes.get(id) {
                    *self.counts.entry(self.names.get(d)).or_default() += 1;
                }
            });
        }
        for &root in roots {
            let mut outer = Summary::EMPTY;
            self.node(root, &mut outer);
        }
    }

    /// Visits a node that isn't a statement of a block being summed: its
    /// declarations count toward `here`, its enclosing block's; a block
    /// is a scope of its own.
    fn node(&mut self, id: NodeId, here: &mut Summary) {
        let p = self.p;
        match p.nodes.get(id) {
            Node::Block { stmts } => {
                self.block(id, p.nodes.list(stmts), true);
            }
            Node::BlockValue { stmts, value } => {
                let inner = self.block(id, p.nodes.list(stmts), false);
                here.declares |= inner.declares;
                here.unique &= inner.unique;
                self.node(value, here);
            }
            _ => {
                if let Node::Let { local, .. } = p.nodes.get(id) {
                    here.declares = true;
                    here.unique &= self.counts.get(self.names.get(local)) == Some(&1);
                }
                for &kid in p.nodes.kids(id) {
                    self.node(kid, here);
                }
            }
        }
    }

    /// Denests a block's statements (`scope`: a block, or else a block's
    /// value), and sums up what they come to.
    fn block(&mut self, id: NodeId, stmts: &[NodeId], scope: bool) -> Summary {
        let mut sum = Summary::EMPTY;
        let mut changed = false;
        let mut lone = None;
        for &s in stmts {
            let inner = match self.nested(s) {
                Some(inner) => inner,
                None => {
                    self.node(s, &mut sum);
                    sum.add_one(s);
                    continue;
                }
            };
            let own = self.block(s, inner, true);
            let joins = match self.rules {
                Rules {
                    keep_lets: true, ..
                } => !own.declares,
                Rules {
                    redeclares: true, ..
                } => true,
                // A block's value's `let`s go beside those around it,
                // where a backend may tell them apart by more than
                // naming did (C#'s hoisted ones).
                _ if !scope => !own.declares,
                _ => own.unique,
            };
            if joins {
                self.flat.insert(s);
                changed = true;
                sum.join(own);
            } else {
                sum.add_one(s);
                lone = Some((s, own));
            }
        }
        // A lone block among the statements: its parent's scope holds
        // nothing else.
        if let (true, Some(only), Some((s, own))) = (scope, sum.only, lone) {
            if only == s && sum.count == 1 {
                self.flat.insert(s);
                changed = true;
                sum = Summary::EMPTY;
                sum.join(own);
            }
        }
        if changed || self.voided.contains(&id) {
            self.changed.push(id);
        }
        sum
    }

    /// A block's statements, if a statement is a block: a `Block`, or a
    /// `void` block's value standing alone, which becomes one.
    fn nested(&mut self, s: NodeId) -> Option<&'p [NodeId]> {
        let p = self.p;
        match p.nodes.get(s) {
            Node::Block { stmts } => Some(p.nodes.list(stmts)),
            Node::ExprStatement { expr } => match p.nodes.get(expr) {
                Node::BlockValue { stmts, value } if p.nodes.kind(value) == Kind::VoidLit => {
                    self.voided.insert(s);
                    Some(p.nodes.list(stmts))
                }
                _ => None,
            },
            _ => None,
        }
    }

    /// A block's, a block's value's, or a voided statement's statements.
    fn stmts(&self, id: NodeId) -> &'p [NodeId] {
        let p = self.p;
        match p.nodes.get(id) {
            Node::Block { stmts } | Node::BlockValue { stmts, .. } => p.nodes.list(stmts),
            Node::ExprStatement { expr } => self.stmts(expr),
            _ => &[],
        }
    }

    /// Puts statements in `out`, those of the blocks that join their
    /// parent's in their place.
    fn expand(&self, stmts: &[NodeId], out: &mut Vec<NodeId>) {
        for &s in stmts {
            match self.flat.contains(&s) {
                true => self.expand(self.stmts(s), out),
                false => out.push(s),
            }
        }
    }
}

impl Summary {
    const EMPTY: Summary = Summary {
        count: 0,
        only: None,
        declares: false,
        unique: true,
    };

    fn add_one(&mut self, s: NodeId) {
        self.count += 1;
        self.only = (self.count == 1).then_some(s);
    }

    /// Adds a block's statements, whose summary is `inner`.
    fn join(&mut self, inner: Summary) {
        self.only = match (self.count, inner.count) {
            (0, _) => inner.only,
            (_, 0) => self.only,
            _ => None,
        };
        self.count += inner.count;
        self.declares |= inner.declares;
        self.unique &= inner.unique;
    }
}
