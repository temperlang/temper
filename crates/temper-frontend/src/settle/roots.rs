//! Roots: the subtrees the first pass will type one at a time (RFC 675's
//! single settle loop, stage 1), and when each has finished expanding.
//!
//! A root is a top-level statement (for a class, its head: supertypes,
//! type parameters, and members' written types), a function's head (its
//! type parameters, parameters, result type, and supertypes), a
//! function's body, or a top-level or member declaration's initializer
//! other than a function. Roots nest: each node belongs to the root its
//! visit was queued in, the innermost around it. (Not a file's root
//! node, which is in none.)
//!
//! Each expansion work item (reading a block, visiting an expression,
//! inheriting) counts in the root of the item that queued it, or in a
//! root it starts for what it queues, as a function's visit does for its
//! head and body. When a root's items are all done, it has expanded:
//! nothing in it is rewritten by expansion after that
//! ([`Settle::check_expansion_final`]), and the engine publishes
//! [`Fact::Expanded`]. Typing's items (phase `TYPES`) count in none.
//! Expansion goes callee first, outside in, so an inner root may expand
//! before the root around it; every root expands before the typing
//! round, unless the step budget runs out.

use super::{Fact, Settle};
use crate::engine::ItemId;
use crate::scope::{ScopeId, ScopeKind};
use temper_syntax::tree::{NodeId, NodeKind, Span};

/// A root's id, in order of creation, across a session's rounds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct RootId(pub u32);

/// A root begun and not yet ended ([`Settle::begin_root`]).
#[must_use]
pub(super) struct OpenRoot {
    root: RootId,
    outer: Option<RootId>,
}

/// What a root is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RootKind {
    /// A module's top-level statement, or a class's head.
    Statement,
    /// A function's type parameters, parameters, result type, and
    /// supertypes.
    Head,
    /// A function's body.
    Body,
    /// A top-level or member declaration's initializer, if it isn't a
    /// function.
    Initializer,
}

#[derive(Clone, Copy, Debug)]
pub(crate) struct Root {
    pub kind: RootKind,
    pub node: NodeId,
    pub span: Span,
    pub parent: Option<RootId>,
    /// Its items not done yet, and one more while the step that starts
    /// it queues them.
    pending: u32,
    /// The step it expanded at.
    pub expanded: Option<u64>,
}

/// Every root so far, and which root each work item counts in.
#[derive(Debug, Default)]
pub(crate) struct Roots {
    roots: Vec<Root>,
    /// Each work item's root, by [`ItemId`], if it counts in one.
    items: Vec<Option<RootId>>,
    /// The root of the step running, which its new items count in.
    current: Option<RootId>,
    /// The first root of the round being settled.
    round_start: usize,
    /// The step the round's expansion ended at, once it has.
    pub round_one_end: u64,
    /// While the agreement check is on, each visited node's root, by
    /// node: the root of the item that visited it.
    owners: Vec<Option<RootId>>,
    track_owners: bool,
}

impl Roots {
    pub fn get(&self, root: RootId) -> &Root {
        &self.roots[root.0 as usize]
    }

    pub fn len(&self) -> usize {
        self.roots.len()
    }

    /// The roots the current round made.
    pub fn this_round(&self) -> impl Iterator<Item = (RootId, &Root)> {
        (self.roots.iter().enumerate())
            .skip(self.round_start)
            .map(|(i, r)| (RootId(i as u32), r))
    }

    /// Starts a round of settling: later checks look at its roots only.
    pub fn begin_round(&mut self) {
        self.round_start = self.roots.len();
    }

    /// Notes that the round's expansion has settled at `step`: each of
    /// its roots has expanded, once.
    pub fn end_round_one(&mut self, step: u64) {
        self.round_one_end = step;
        debug_assert!(
            self.this_round().all(|(_, r)| r.expanded.is_some()),
            "roots not expanded: {:?}",
            (self.this_round().filter(|(_, r)| r.expanded.is_none())).collect::<Vec<_>>()
        );
    }

    /// Counts a new item in the current root, if it's an expansion item.
    pub fn item_added(&mut self, id: ItemId, expansion: bool) {
        debug_assert_eq!(id.0 as usize, self.items.len());
        let root = self.current.filter(|_| expansion);
        if let Some(r) = root {
            self.roots[r.0 as usize].pending += 1;
        }
        self.items.push(root);
    }

    /// The root an item's step runs in, for what it queues.
    pub fn enter_step(&mut self, id: ItemId) {
        self.current = self.items[id.0 as usize];
    }

    pub fn leave_step(&mut self) {
        self.current = None;
    }

    /// Marks an item done, returning its root if that has now expanded.
    pub fn item_done(&mut self, id: ItemId, step: u64) -> Option<RootId> {
        let root = self.items[id.0 as usize]?;
        self.release(root, step).then_some(root)
    }

    /// A new root inside the current one, held open until
    /// [`Roots::release`]d.
    fn start(&mut self, kind: RootKind, node: NodeId, span: Span) -> RootId {
        let id = RootId(self.roots.len() as u32);
        self.roots.push(Root {
            kind,
            node,
            span,
            parent: self.current,
            pending: 1,
            expanded: None,
        });
        id
    }

    /// Counts one of a root's items done, true if it has now expanded.
    fn release(&mut self, root: RootId, step: u64) -> bool {
        let r = &mut self.roots[root.0 as usize];
        r.pending -= 1;
        if r.pending > 0 {
            return false;
        }
        debug_assert!(r.expanded.is_none(), "{root:?} expanded twice");
        r.expanded = Some(step);
        true
    }

    /// Forgets the items, all done, as a session's finished round does
    /// ([`Settle::forget_done`]); item ids start again at 0.
    pub fn forget_items(&mut self) {
        self.items = Vec::new();
    }

    /// Drops the items of a round that stopped partway, as the engine
    /// does ([`crate::engine::Engine::abandon`]), keeping their ids; its
    /// roots not expanded never will.
    pub fn abandon(&mut self) {
        self.items.fill(None);
        self.current = None;
    }

    /// Records each visited node's root from now on, for the agreement
    /// check ([`Settle::check_expansion_final`]).
    pub fn track_owners(&mut self) {
        self.track_owners = true;
    }

    /// Notes that the current step queued a node's visit.
    pub fn visited(&mut self, node: NodeId) {
        if !self.track_owners {
            return;
        }
        let i = node.0 as usize;
        if self.owners.len() <= i {
            self.owners.resize(i + 1, None);
        }
        self.owners[i] = self.current;
    }

    /// The outermost root around a root, as its statement.
    pub fn outermost(&self, mut root: RootId) -> RootId {
        while let Some(parent) = self.get(root).parent {
            root = parent;
        }
        root
    }

    /// The root a node was visited in, if tracked.
    pub fn owner(&self, node: NodeId) -> Option<RootId> {
        *self.owners.get(node.0 as usize)?
    }
}

impl Settle {
    /// Starts a root inside the current one: what's queued until
    /// [`Settle::end_root`] counts in it.
    fn begin_root(&mut self, kind: RootKind, node: NodeId, span: Span) -> OpenRoot {
        let root = self.roots.start(kind, node, span);
        let outer = self.roots.current.replace(root);
        OpenRoot { root, outer }
    }

    /// Ends what [`Settle::begin_root`] began: the root expands once
    /// what it queued is done.
    pub(super) fn end_root(&mut self, open: OpenRoot) {
        self.roots.current = open.outer;
        if self.roots.release(open.root, self.engine.steps()) {
            self.engine.publish(Fact::Expanded(open.root));
        }
    }

    /// Queues in a new root what `f` queues.
    fn in_root(&mut self, kind: RootKind, node: NodeId, span: Span, f: impl FnOnce(&mut Settle)) {
        let open = self.begin_root(kind, node, span);
        f(self);
        self.end_root(open);
    }

    /// Notes that an item is done, publishing its root's expansion if it
    /// was the root's last.
    pub(super) fn root_item_done(&mut self, id: ItemId) {
        if let Some(root) = self.roots.item_done(id, self.engine.steps()) {
            self.engine.publish(Fact::Expanded(root));
        }
    }

    /// Queues a statement's visit, a root of its own at a module's top
    /// level.
    pub(super) fn visit_statement(&mut self, statement: NodeId, scope: ScopeId) {
        if self.scopes.get(scope).kind != ScopeKind::Module {
            return self.visit(statement, scope);
        }
        let span = self.lib.tree.span(statement);
        self.in_root(RootKind::Statement, statement, span, |s| {
            s.visit(statement, scope);
        });
    }

    /// Queues the visits of a declaration's parts after its name: at a
    /// module's top level or in a class, an initializer that isn't a
    /// function is a root of its own.
    pub(crate) fn visit_decl_parts(&mut self, decl: NodeId, scope: ScopeId) {
        let tree = &self.lib.tree;
        let parts = tree.children(decl)[1..].to_vec();
        let own_root = tree.kind(decl) == NodeKind::Let
            && matches!(
                self.scopes.get(scope).kind,
                ScopeKind::Module | ScopeKind::Class
            );
        let init = own_root
            .then(|| crate::core::let_parts(tree, decl).2)
            .flatten()
            .filter(|&i| !matches!(tree.kind(i), NodeKind::Fn | NodeKind::Fun));
        for part in parts {
            if Some(part) == init {
                let span = self.lib.tree.span(part);
                self.in_root(RootKind::Initializer, part, span, |s| s.visit(part, scope));
            } else {
                self.visit(part, scope);
            }
        }
    }

    /// Begins a function's head, a root spanning its parts.
    pub(super) fn begin_head(&mut self, node: NodeId) -> OpenRoot {
        let tree = &self.lib.tree;
        let (params, out_type, _) = crate::core::fn_parts(tree, node);
        let parts = (crate::core::type_params(tree, node).iter())
            .chain(&params)
            .chain(&out_type)
            .chain(crate::core::fn_supers(tree, node));
        let spans = parts.map(|&p| tree.span(p));
        let span = spans.reduce(Span::cover).unwrap_or(tree.span(node));
        self.begin_root(RootKind::Head, node, span)
    }

    /// Queues a function's body's visit, a root of its own.
    pub(super) fn visit_body(&mut self, body: NodeId, scope: ScopeId) {
        let span = self.lib.tree.span(body);
        self.in_root(RootKind::Body, body, span, |s| s.visit(body, scope));
    }

    /// Checks, once expansion has settled, that no expansion step
    /// rewrote a node of a root after the root had expanded, as the first
    /// pass will type a root then: each such rewrite is a disagreement
    /// ([`crate::typing::agreement`]). A node's root is the one its visit
    /// was queued in; a node never visited, as a file's root node, is in
    /// none.
    ///
    /// Not by position: a lowered node's span may cover what isn't its
    /// own (a `for … of` loop's function spans the list it loops over,
    /// and a test's function's parameter the whole test).
    pub(super) fn check_expansion_final(&mut self) {
        if !self.agreement.on() {
            return;
        }
        for &(node, step) in &self.rewrites {
            let Some(root) = self.roots.owner(node) else {
                continue;
            };
            let r = *self.roots.get(root);
            if let Some(expanded) = r.expanded.filter(|&e| e < step) {
                let kind = self.lib.tree.kind(node);
                let top = self.roots.get(self.roots.outermost(root)).span;
                let text = format!(
                    "{kind:?} {node:?} rewritten at step {step}, after its root \
                     ({:?} {:?} at {:?}, in {top:?}) expanded at step {expanded}",
                    r.kind, r.node, r.span
                );
                self.agreement.note(self.lib.tree.span(node), text);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::{Library, ModuleId};
    use temper_syntax::lex::SourceKind;

    /// A settled source, with its text.
    struct Case {
        s: Settle,
        source: String,
        /// The step its expansion round ended at.
        end: u64,
    }

    fn settled(source: &str) -> Case {
        let mut library = Library::new();
        library.add_file("test.temper", source, SourceKind::Standalone);
        let mut s = Settle::new(library);
        for m in 0..s.lib.modules.len() {
            s.queue_module(ModuleId(m as u32));
        }
        s.settle_round();
        let end = s.roots.round_one_end;
        Case {
            s,
            source: source.to_string(),
            end,
        }
    }

    impl Case {
        /// The text a root spans.
        fn text(&self, root: &Root) -> &str {
            let base = self.s.lib.files[0].base;
            let start = (root.span.start - base) as usize;
            let end = ((root.span.end - base) as usize).min(self.source.len());
            &self.source[start.min(end)..end]
        }

        /// The roots of a kind whose text starts with `prefix`.
        fn find(&self, kind: RootKind, prefix: &str) -> Vec<&Root> {
            (self.s.roots.roots.iter())
                .filter(|r| r.kind == kind && self.text(r).starts_with(prefix))
                .collect()
        }

        fn one(&self, kind: RootKind, prefix: &str) -> &Root {
            match self.find(kind, prefix)[..] {
                [r] => r,
                ref found => panic!(
                    "{} {kind:?} roots at {prefix:?} among {:?}",
                    found.len(),
                    (self.s.roots.roots.iter())
                        .map(|r| (r.kind, self.text(r)))
                        .collect::<Vec<_>>()
                ),
            }
        }

        /// Whether `inner` is inside the root at `outer`'s node.
        fn under(&self, inner: &Root, outer: &Root) -> bool {
            let mut up = inner.parent;
            while let Some(r) = up {
                if self.s.roots.get(r).node == outer.node {
                    return true;
                }
                up = self.s.roots.get(r).parent;
            }
            false
        }

        /// Every root expanded once, before the typing round, and nothing
        /// was rewritten in one after.
        fn all_expanded(&self) {
            let s = &self.s;
            assert!(s.roots.len() > 0);
            for (id, root) in s.roots.roots.iter().enumerate() {
                let expanded = root
                    .expanded
                    .unwrap_or_else(|| panic!("root {id} never expanded"));
                assert!(
                    expanded <= self.end,
                    "root {id} expanded at {expanded}, after {}",
                    self.end
                );
                assert_eq!(root.pending, 0);
                assert!(s.engine.is_published(Fact::Expanded(RootId(id as u32))));
            }
            assert!(s.agreement.is_empty(), "{:?}", s.agreement);
        }
    }

    #[test]
    fn statements_spliced_in_are_roots() {
        let c = settled(
            "class C(public a: Int, public b: String) {}\n\
             let { a, b } = new C(1, \"two\");\n\
             var i: Int = 0, j: Int = 1;\n\
             console.log(\"${a} ${b} ${i} ${j}\");\n",
        );
        c.all_expanded();
        // The class, the destructured temporary, `a`, `b`, `i`, `j`, the
        // call, and the empty statement after its `;`.
        let statements = c.find(RootKind::Statement, "");
        assert_eq!(statements.len(), 8, "{statements:?}");
    }

    #[test]
    fn function_head_before_body() {
        let c = settled("let f(x: Int): Int { x + 1 }\nconsole.log(f(1).toString());\n");
        c.all_expanded();
        let head = c.one(RootKind::Head, "x: Int): Int");
        let body = c.one(RootKind::Body, "{ x + 1 }");
        assert!(head.expanded < body.expanded, "{head:?} {body:?}");
        assert_eq!(head.parent, body.parent);
        let statement = c.one(RootKind::Statement, "let f");
        assert_eq!(c.s.roots.get(head.parent.unwrap()).node, statement.node);
        // A function initializer is no root of its own; another is.
        assert!(c.find(RootKind::Initializer, "").is_empty());
        let c = settled("let x = 1 + 2;\nclass C { public y: Int = x; }\n");
        c.all_expanded();
        c.one(RootKind::Initializer, "1 + 2");
        c.one(RootKind::Initializer, "x");
    }

    /// A block's body is a root inside its statement's, and may expand
    /// before the rest of it: here the method's `a()` waits on its
    /// class's scope, which waits on a supertype declared further down,
    /// but the block's body reads only its own parameter.
    #[test]
    fn trailing_block_body_before_its_statement() {
        let c = settled(
            "let twice(x: Int, f: Mapper<Int, Int>): Int { f(f(x)) }\n\
             console.log(twice(2) { (y: Int): Int => y * 3 }.toString());\n\
             class B extends A {\n  \
               public go(): Int { let t = twice; t(a()) { z => z } }\n\
             }\n\
             interface A { public a(): Int { 1 } }\n",
        );
        c.all_expanded();
        let statement = c.one(RootKind::Statement, "console.log");
        let body = c.one(RootKind::Body, "y * 3");
        c.one(RootKind::Head, "y: Int): Int");
        assert!(c.under(body, statement));
        c.one(RootKind::Head, "z");
        let block = c.one(RootKind::Body, "z");
        let method = c.one(RootKind::Body, "{ let t");
        assert!(block.expanded < method.expanded, "{block:?} {method:?}");
        assert!(c.under(block, method), "{block:?} not under {method:?}");
    }

    /// Nothing under a macro call has a root until it has expanded: the
    /// `test` block's body is a root of the function it becomes, made
    /// after the test's statement.
    #[test]
    fn block_under_macro_after_expansion() {
        let c = settled("let f(): Int { 1 }\ntest(\"f\") { assert(f() == 1); }\n");
        c.all_expanded();
        // It stands for two statements, the test's `let` among them.
        let tests = c.find(RootKind::Statement, "test(");
        assert_eq!(tests.len(), 2);
        let body = c.one(RootKind::Body, "{ assert");
        let test = (tests.iter()).find(|t| c.under(body, t));
        let test = test.unwrap_or_else(|| panic!("{body:?} not under {tests:?}"));
        let id = |r: &Root| (c.s.roots.roots.iter()).position(|o| std::ptr::eq(o, r));
        assert!(id(test) < id(body));
    }

    /// A lookup forced past a cycle still lets every root expand.
    #[test]
    fn forced_lookups_expand() {
        let c = settled(
            "interface X extends Y {}\ninterface Y extends X { public y(): Int { 1 } }\n\
             class Z extends X { public go(): Int { y() } }\n",
        );
        assert!(c.s.engine.forced() > 0);
        c.all_expanded();
    }

    /// A node's root is the one its visit was queued in: a function's
    /// `Fn` its statement's, its body block its body's.
    #[test]
    fn owners_are_the_visiting_roots() {
        let c = settled("let f(x: Int): Int { x + 1 }\nlet y = 2;\n");
        let id = |r: &Root| {
            let i = (c.s.roots.roots.iter()).position(|o| std::ptr::eq(o, r));
            RootId(i.unwrap() as u32)
        };
        let statement = c.one(RootKind::Statement, "let f");
        let head = c.one(RootKind::Head, "x: Int");
        let body = c.one(RootKind::Body, "{ x + 1 }");
        let init = c.one(RootKind::Initializer, "2");
        assert_eq!(c.s.roots.owner(statement.node), Some(id(statement)));
        assert_eq!(c.s.roots.owner(head.node), Some(id(statement)));
        assert_eq!(c.s.roots.owner(body.node), Some(id(body)));
        assert_eq!(c.s.roots.owner(init.node), Some(id(init)));
        let file = c.s.lib.files[0].root;
        assert_eq!(c.s.roots.owner(file), None);
    }

    /// A rewrite of a node in a root that has expanded is a
    /// disagreement, as the first pass would have typed it already.
    #[test]
    fn rewrite_after_expansion_disagrees() {
        let mut c = settled("let x = 1 + 2;\n");
        assert!(c.s.agreement.is_empty());
        let init = c.one(RootKind::Initializer, "1 + 2").node;
        let later = c.s.engine.steps() + 1;
        c.s.rewrites.push((init, later));
        c.s.check_expansion_final();
        assert!(!c.s.agreement.is_empty());
    }

    /// A REPL session's later inputs make roots of their own.
    #[test]
    fn later_inputs_have_roots() {
        let mut session = super::super::Incremental::new(Library::new());
        let mut roots = Vec::new();
        let inputs = [
            "let a = 1;",
            "let b(): Int { a + 1 }",
            "console.log(b().toString());",
        ];
        for (i, input) in inputs.iter().enumerate() {
            let lib = session.library_mut();
            let file = lib.add_file(
                &format!("-repl-/interactive#{i}"),
                input,
                SourceKind::Standalone,
            );
            session.settle_input(file);
            let s = &session.s;
            assert!(s.agreement.is_empty(), "{:?}", s.agreement);
            assert!(s.roots.this_round().all(|(_, r)| r.expanded.is_some()));
            roots.push(s.roots.this_round().count());
        }
        // `a` and its initializer; `b`, its head and body; the call; and
        // an empty statement after each `;`.
        assert_eq!(roots, [3, 3, 2]);
    }
}
