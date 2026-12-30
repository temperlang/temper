//! Denesting blocks: a block standing as a statement in another block,
//! or in a block's value, replaced by its statements where no name
//! changes meaning (docs/internals/detail/05-tmpl.md, "Denesting
//! blocks").
//! Lowerings make blocks freely, as `for` loops, `assert`s, and macros
//! do, since each swaps one node for one.
//!
//! Each backend that writes blocks runs [`denest`] last, after naming,
//! by its [`Rules`] and whether its scopes free their locals' values,
//! and no name changes. A block's statements join its
//! parent's when:
//!
//! 1. it's its parent block's only statement;
//! 2. it declares nothing;
//! 3. no other local, parameter, or function literal of its function
//!    (nested ones included) has the output name of any it declares
//!    ([`Rules::UniqueNames`]); or
//! 4. the backend may declare a name again in one scope
//!    ([`Rules::Redeclares`]).
//!
//! Lua's [`Rules::KeepLets`] takes rules 1 and 2 only, and so does,
//! under every backend's rules, a block the source wrote as `do { … }`
//! ([`Flags::EXPLICIT_SCOPE`]): an explicit scope's locals end with it,
//! which Rust and C++ free there, as the source says. Of blocks
//! lowerings make, only a `for` loop's is marked, where it declares
//! other than `Int`s or string indices, and as a freeing scope
//! ([`Flags::FREEING_SCOPE`]): an explicit scope by backends whose scopes
//! free values (C++ and Rust, by deterministic destruction), and any
//! block elsewhere, as a JIT or a collector finds where values die
//! (Java, C#, JS). A scope that joins its parent by rule 1 leaves the
//! parent its mark, so its locals still end where it did. Rule 3 relies on two facts: naming keeps a local
//! off any module-level or imported name its function refers to
//! anywhere (`referred`), and the names backends make (`temporary`,
//! `fresh`) avoid every name in the function, not only those in scope.
//!
//! A block's value's statements share the scope around it, so a block
//! among them joins by rules 2 to 4, not 1. What a block declares is its
//! `let`s and function literals (named local functions in JS, C#, and
//! C++), with those of the blocks' values in its statements. A `void`
//! block's value standing as a statement is a block.
//!
//! Loop bodies, branches, and case bodies are fields, never denested
//! away, so locals stay fresh each time round. Labels, lock scopes, and
//! `goto` targets are the backends' own. The pass is linear in the
//! program's size: each statement is placed once.

use std::collections::{HashMap, HashSet};

use crate::ids::{DeclId, NodeId};
use crate::naming::NameMap;
use crate::nodes::Flags;
use crate::schema::{Kind, Node};
use crate::{Builder, Program, TypeId};

/// What a backend's scopes allow, for [`denest`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rules {
    /// A block joins its parent where every name it declares is its
    /// function's alone, as a block's locals may not be declared twice in
    /// one scope (C++, C#, Java, JS).
    UniqueNames,
    /// Every block joins, as a name may be declared again in one scope
    /// (Rust), and function-scoped naming keeps two locals of one name
    /// from being alive at once.
    Redeclares,
    /// A block that declares anything stays, as Lua's `do … end` frees
    /// its locals' slots toward 200 alive at once.
    KeepLets,
}

/// The program with blocks denested by `rules`, given the output names
/// naming gave it, keeping freeing scopes where the backend's scopes
/// `frees` their locals' values; built in place, and as it was where nothing changes.
pub fn denest(p: Program, names: &NameMap, rules: Rules, frees: bool) -> Program {
    let changes = changes(&p, names, rules, frees);
    if changes.is_empty() {
        return p;
    }
    let mut b = Builder::from_program(p);
    for (id, stmts, value, marks) in changes {
        let made = match value {
            Some((ty, value)) => b.block_value(ty, &stmts, value),
            None => b.block(&stmts),
        };
        b.replace_with(id, made);
        if marks.contains(Flags::EXPLICIT_SCOPE) {
            b.explicit_scope(id);
        }
        if marks.contains(Flags::FREEING_SCOPE) {
            b.freeing_scope(id);
        }
    }
    b.renumber();
    b.finish()
}

/// Each block or block's value that changes, with its statements after,
/// its type and value, if a block's value, and the scope marks it takes
/// from a lone scope that joins it.
type Change = (NodeId, Vec<NodeId>, Option<(TypeId, NodeId)>, Flags);

fn changes(p: &Program, names: &NameMap, rules: Rules, frees: bool) -> Vec<Change> {
    let scopes = match frees {
        true => Flags(Flags::EXPLICIT_SCOPE.0 | Flags::FREEING_SCOPE.0),
        false => Flags::EXPLICIT_SCOPE,
    };
    let mut pass = Pass {
        p,
        names,
        rules,
        scopes,
        counts: HashMap::new(),
        flat: HashSet::new(),
        voided: HashSet::new(),
        marks: HashMap::new(),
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
    // A block that joins its parent's goes with it.
    (pass.changed.iter())
        .filter(|id| !pass.flat.contains(id))
        .map(|&id| {
            let mut stmts = Vec::new();
            pass.expand(pass.stmts(id), &mut stmts);
            let value = match p.nodes.get(id) {
                Node::BlockValue { value, .. } => Some((p.nodes.ty(id), value)),
                _ => None,
            };
            let marks = pass.marks.get(&id).copied().unwrap_or(Flags(0));
            (id, stmts, value, marks)
        })
        .collect()
}

struct Pass<'p> {
    p: &'p Program,
    names: &'p NameMap,
    rules: Rules,
    /// The marks that make a block an explicit scope here: a freeing
    /// scope's too, by a backend whose scopes free values.
    scopes: Flags,
    /// How many of the scope's declarations have each output name.
    counts: HashMap<&'p str, u32>,
    /// The blocks whose statements join their parent's.
    flat: HashSet<NodeId>,
    /// The `void` blocks' values standing as statements, which become
    /// blocks: their `ExprStatement`s.
    voided: HashSet<NodeId>,
    /// The blocks a lone explicit or freeing scope joins, with its marks,
    /// so they're that scope now.
    marks: HashMap<NodeId, Flags>,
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
                if let Some(d) = declared(p.nodes.get(id)) {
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
            node => {
                // A parameter is its function's, not the block's.
                if let Node::Let { local: d, .. } | Node::FunctionLiteral { decl: d, .. } = node {
                    here.declares = true;
                    here.unique &= self.counts.get(self.names.get(d)) == Some(&1);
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
            let explicit = self.marks_of(s).0 & self.scopes.0 != 0;
            let joins = match self.rules {
                _ if explicit => !own.declares,
                Rules::UniqueNames => own.unique,
                Rules::Redeclares => true,
                Rules::KeepLets => !own.declares,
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
        if let (true, Some(only), Some((s, own))) = (scope, sum.only, lone)
            && only == s
            && sum.count == 1
        {
            self.flat.insert(s);
            changed = true;
            sum = Summary::EMPTY;
            sum.join(own);
            let marks = self.marks_of(s);
            if marks.0 != 0 {
                self.marks.insert(id, marks);
            }
        }
        if changed || self.voided.contains(&id) {
            self.changed.push(id);
        }
        sum
    }

    /// A block's scope marks, its own and any a lone scope gave it.
    fn marks_of(&self, s: NodeId) -> Flags {
        let own = self.p.nodes.flags(s).0 & (Flags::EXPLICIT_SCOPE.0 | Flags::FREEING_SCOPE.0);
        Flags(own | self.marks.get(&s).map_or(0, |m| m.0))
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

/// The name a node declares: a local's, a parameter's, or a function
/// literal's own, which JS, C#, and C++ write as a named local function.
fn declared(node: Node) -> Option<DeclId> {
    match node {
        Node::Let { local: d, .. }
        | Node::Param { decl: d }
        | Node::FunctionLiteral { decl: d, .. } => Some(d),
        _ => None,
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
