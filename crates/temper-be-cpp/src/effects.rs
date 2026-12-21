//! What evaluating an expression may do that C++'s order of evaluation
//! would show, as `temper_tmpl::analysis::Effects` finds it for functions,
//! extended to classes: methods, getters, setters, and constructors have
//! effects as functions do, a virtual call has those of every member that
//! may answer it (each of its name and kind), writing a field writes, and
//! reading a `var` field reads what calls may write.

use std::collections::{HashMap, HashSet};
use temper_tmpl::analysis::{Effect, PURE_CORE, Subtrees, module_writes, walk};
use temper_tmpl::naming::NameMap;
use temper_tmpl::qname::{by_connection, is_external};
use temper_tmpl::schema::Family;
use temper_tmpl::{DeclId, DeclKind, Facts, Module, Node, NodeId, Program, QNames};

/// Core's connected declarations that, in C++, neither write nor read
/// anything a call could change, beyond [`PURE_CORE`]: strings and string
/// indices are values, and `Float64`'s functions are math, as Kotlin's
/// marks them (`.pure()` and `.reads()` of values), and a new `Pair`,
/// which a map literal's entries are, so they needn't each be a local
/// first. Sorted.
const PURE_HERE: &[&str] = &[
    "core.empty()",
    "core.type Float64.abs()",
    "core.type Float64.acos()",
    "core.type Float64.asin()",
    "core.type Float64.atan()",
    "core.type Float64.atan2()",
    "core.type Float64.ceil()",
    "core.type Float64.cos()",
    "core.type Float64.cosh()",
    "core.type Float64.e",
    "core.type Float64.exp()",
    "core.type Float64.expm1()",
    "core.type Float64.floor()",
    "core.type Float64.log()",
    "core.type Float64.log10()",
    "core.type Float64.log1p()",
    "core.type Float64.max()",
    "core.type Float64.min()",
    "core.type Float64.near()",
    "core.type Float64.pi",
    "core.type Float64.round()",
    "core.type Float64.sign()",
    "core.type Float64.sin()",
    "core.type Float64.sinh()",
    "core.type Float64.sqrt()",
    "core.type Float64.tan()",
    "core.type Float64.tanh()",
    "core.type Pair.constructor()",
    "core.type String.begin",
    "core.type String.countBetween()",
    "core.type String.get end()",
    "core.type String.get()",
    "core.type String.hasAtLeast()",
    "core.type String.hasIndex()",
    "core.type String.next()",
    "core.type String.prev()",
    "core.type String.slice()",
    "core.type String.step()",
    "core.type String.toString()",
    "core.type StringIndex.none",
    "core.type StringIndexOption.compareTo()",
    "core.type StringIndexOption.eq()",
];

/// Core's and std's connected declarations that, in C++, read what calls
/// could change but write nothing: lists', maps', queues', and bit
/// vectors' reads, so two of them need no order kept between them, but
/// one and a write do. Sorted.
const READS_HERE: &[&str] = &[
    "core.type List.get length()",
    "core.type List.get()",
    "core.type ListBuilder.get length()",
    "core.type ListBuilder.get()",
    "core.type Listed.get isEmpty()",
    "core.type Listed.get length()",
    "core.type Listed.get()",
    "core.type Listed.getOr()",
    "core.type Mapped.get length()",
    "core.type Mapped.get()",
    "core.type Mapped.getOr()",
    "core.type Mapped.has()",
    "std/collections.type BitVector.get()",
    "std/collections.type Queue.get isEmpty()",
];

/// Every function-like item of a module, in order: its functions, and
/// its classes' and interfaces' methods (getters, setters, and
/// constructors too) and static functions, with bodies.
pub fn callables(p: &Program, module: &Module) -> Vec<(DeclId, NodeId)> {
    let mut out = Vec::new();
    for item in module.all_items() {
        match p.nodes.get(item) {
            Node::Function { decl, .. } => out.push((decl, item)),
            Node::Class { members, .. } | Node::Interface { members, .. } => {
                for &m in p.nodes.list(members) {
                    match p.nodes.get(m) {
                        Node::Method { decl, .. } | Node::Function { decl, .. } => {
                            out.push((decl, m));
                        }
                        _ => {}
                    }
                }
            }
            _ => {}
        }
    }
    out
}

/// The effects of a program's functions and members.
#[derive(Clone, Debug, Default)]
pub struct Effects {
    /// Module `var`s that a function or member writes.
    pub mutable: HashSet<DeclId>,
    functions: HashMap<DeclId, Effect>,
    pure: HashSet<DeclId>,
    /// Connected declarations that only read ([`READS_HERE`]).
    readers: HashSet<DeclId>,
    /// Members with bodies, by name and kind, for virtual calls.
    by_name: HashMap<(String, DeclKind), Vec<DeclId>>,
    /// Locals that function literals capture and that are assigned,
    /// which a call of a function value may write.
    pub(crate) cells: HashSet<DeclId>,
    /// The cells that a function literal assigns, which a call may change
    /// while it runs: not those that only their own function assigns.
    pub(crate) reassigned: HashSet<DeclId>,
}

impl Effects {
    /// The effects of every module's functions and members.
    pub fn of(p: &Program, names: &NameMap) -> Effects {
        let qnames = QNames::derive(p);
        let listed = |list: &[&str]| -> HashSet<DeclId> {
            (p.decls.ids())
                .filter(|&d| p.decls.contains(d) && is_external(p, d))
                .filter(|&d| {
                    qnames.get(d).is_some_and(|q| {
                        let q = q.to_string();
                        list.binary_search(&q.as_str()).is_ok()
                    })
                })
                .collect()
        };
        let mut pure = listed(PURE_CORE);
        pure.extend(listed(PURE_HERE));
        let mut effects = Effects {
            pure,
            readers: listed(READS_HERE),
            cells: temper_tmpl::analysis::assigned_captures(p),
            ..Effects::default()
        };
        for root in p.modules.iter().flat_map(|m| m.roots()) {
            walk(p, root, &mut |n| {
                if let Node::FunctionLiteral { decl, body, .. } = p.nodes.get(n) {
                    let captured = p.decls.captures(decl);
                    walk(p, body, &mut |m| match p.nodes.get(m) {
                        Node::Assign { local, .. } if captured.contains(&local) => {
                            effects.reassigned.insert(local);
                        }
                        _ => {}
                    });
                }
            });
        }
        let mut functions = Vec::new();
        for module in &p.modules {
            // A function literal in the init block may run later.
            for block in [module.init].into_iter().chain(module.test_init) {
                walk(p, block, &mut |n| {
                    if let Node::FunctionLiteral { .. } = p.nodes.get(n) {
                        effects.mutable.extend(module_writes(p, n));
                    }
                });
            }
            for (decl, item) in callables(p, module) {
                effects.mutable.extend(module_writes(p, item));
                let key = (names.get(decl).to_string(), p.decls.get(decl).kind);
                effects.by_name.entry(key).or_default().push(decl);
                functions.push((decl, item));
            }
        }
        // Each one's own effect, then through calls, until nothing
        // changes.
        loop {
            let mut changed = false;
            for &(decl, item) in &functions {
                let ctor = p.decls.get(decl).kind == DeclKind::Constructor;
                let effect = effects.node_in(p, item, names, ctor);
                if effects.functions.get(&decl) != Some(&effect) {
                    effects.functions.insert(decl, effect);
                    changed = true;
                }
            }
            if !changed {
                return effects;
            }
        }
    }

    /// What calling a declaration of the program's may do: a virtual
    /// call, what any member of its name and kind may.
    fn called(&self, p: &Program, d: DeclId, names: &NameMap) -> Effect {
        if is_external(p, d) {
            let reads = self.readers.contains(&d);
            return Effect {
                writes: !reads && !self.pure.contains(&d),
                reads,
                ..Effect::default()
            };
        }
        let mut effect = self.functions.get(&d).copied().unwrap_or_default();
        if p.is_virtual(d) {
            let key = (names.get(d).to_string(), p.decls.get(d).kind);
            for other in self.by_name.get(&key).into_iter().flatten() {
                effect = effect.and(self.functions.get(other).copied().unwrap_or_default());
            }
        }
        effect
    }

    /// What evaluating `id` may do.
    pub fn node_with(&self, p: &Program, id: NodeId, names: &NameMap) -> Effect {
        self.node_in(p, id, names, false)
    }

    /// What evaluating `id` may do; in a constructor (`ctor`), where
    /// setting and reading the new object's fields shows nowhere else.
    fn node_in(&self, p: &Program, id: NodeId, names: &NameMap, ctor: bool) -> Effect {
        let mut effect = Effect::default();
        // A function literal's body runs where it's called, not here.
        let mut stack = vec![id];
        while let Some(n) = stack.pop() {
            if !matches!(p.nodes.get(n), Node::FunctionLiteral { .. }) {
                stack.extend(p.nodes.kids(n).iter().rev());
            }
            effect = effect.and(self.own(p, n, names, ctor));
        }
        effect
    }

    /// What `n` itself may do, apart from its kids ([`Self::node_in`]).
    fn own(&self, p: &Program, n: NodeId, names: &NameMap, ctor: bool) -> Effect {
        let this = |object: NodeId| ctor && matches!(p.nodes.get(object), Node::This {});
        let bubbles = |b: bool| Effect {
            bubbles: b,
            ..Effect::default()
        };
        match p.nodes.get(n) {
            // A function value may do anything, its captures' writes
            // among them.
            Node::CallValue { may_bubble, .. } => Effect {
                reads: true,
                writes: true,
                ..Effect::default()
            }
            .and(bubbles(may_bubble)),
            Node::Local { local } if self.cells.contains(&local) => Effect {
                reads: true,
                ..Effect::default()
            },
            Node::Assign { local, .. } if self.cells.contains(&local) => Effect {
                writes: true,
                ..Effect::default()
            },
            Node::SetField { object, .. } if this(object) => Effect::default(),
            Node::SetModuleLet { .. } | Node::SetField { .. } | Node::InitStatic { .. } => Effect {
                writes: true,
                ..Effect::default()
            },
            Node::GetModuleLet { target } => Effect {
                reads: self.mutable.contains(&target),
                ..Effect::default()
            },
            Node::GetField { field, object } => Effect {
                reads: p.decls.get(field).facts.contains(Facts::VAR) && !this(object),
                ..Effect::default()
            },
            Node::CallFunction {
                callee: d,
                may_bubble,
                ..
            }
            | Node::CallMethod {
                method: d,
                may_bubble,
                ..
            }
            | Node::New {
                ctor: d,
                may_bubble,
                ..
            } => self.called(p, d, names).and(bubbles(may_bubble)),
            Node::Op { may_bubble, .. } | Node::As { may_bubble, .. } => bubbles(may_bubble),
            Node::Error { .. } | Node::Bubble { .. } => bubbles(true),
            // Stopping the program shows before or after anything
            // else that shows.
            Node::Panic {} => Effect {
                writes: true,
                ..Effect::default()
            },
            _ => Effect::default(),
        }
    }
}

/// The expressions that hold some of their own operands in temporaries,
/// for C++'s order of evaluation, or may: two operands whose order shows,
/// a nullable equality's operand that isn't a local, or storage a call
/// could assign ([`assignable`]) passed to a call that isn't
/// [`connected`], as its receiver too, or called as a function value. A
/// superset, for `temper_tmpl::spill::spill_with`, which makes a choice's
/// part or a loop's condition holding one statements, where temporaries
/// can go. Choices run their parts in order, so aren't among them.
pub fn needing_temporaries(p: &Program, effects: &Effects, names: &NameMap) -> HashSet<NodeId> {
    // Each operand's effect, kept: asked of every node's operands, a
    // walk of each would be quadratic in a deep tree's depth.
    let each = Subtrees::new(
        p,
        |n| {
            let closed = matches!(p.nodes.get(n), Node::FunctionLiteral { .. });
            (effects.own(p, n, names, false), !closed)
        },
        Effect::and,
    );
    let mut found = HashSet::new();
    for module in &p.modules {
        for root in module.roots() {
            walk(p, root, &mut |n| {
                if needs_temporaries(p, effects, &each, n) {
                    found.insert(n);
                }
            });
        }
    }
    found
}

/// Whether `n` may hold some of its own operands in temporaries
/// ([`needing_temporaries`]).
fn needs_temporaries(p: &Program, effects: &Effects, each: &Subtrees<Effect>, n: NodeId) -> bool {
    let operands: Vec<NodeId> = (p.nodes.kids(n).iter().copied())
        .filter(|&k| p.nodes.kind(k).family() == Family::Expr)
        .collect();
    // Storage a call could assign, which the translator copies first
    // (its `unstable`), wherever it reads a module `var` in place.
    let assignable = |k: &NodeId| {
        assignable(
            p,
            *k,
            |local| effects.reassigned.contains(&local),
            |target| effects.mutable.contains(&target),
        )
    };
    let named = match p.nodes.get(n) {
        Node::And { .. }
        | Node::Or { .. }
        | Node::IfValue { .. }
        | Node::Coalesce { .. }
        | Node::OrElse { .. }
        | Node::BlockValue { .. }
        | Node::FunctionLiteral { .. } => return false,
        Node::EqNullable { left, right, .. } => {
            return [left, right]
                .iter()
                .any(|&k| !matches!(p.nodes.get(k), Node::Local { .. }));
        }
        // The receiver too, which a call could free.
        Node::CallFunction { callee: d, .. }
        | Node::New { ctor: d, .. }
        | Node::CallMethod { method: d, .. }
            if !connected(p, d) =>
        {
            operands.iter().any(assignable)
        }
        // The function value, which its call could free.
        Node::CallValue { callee, .. } => assignable(&callee),
        _ => false,
    };
    if named {
        return true;
    }
    let found: Vec<Effect> = operands.iter().map(|&k| each.of(k)).collect();
    (0..found.len()).any(|i| found[i + 1..].iter().any(|&j| found[i].conflicts(j)))
}

/// Whether C++ reaches a declaration through the runtime, by its
/// connection, rather than as the program's code: core's, and std's that
/// [`crate::connected`] connects. The translator copies no operand of a
/// call of one, which calls nothing of the program's back but the
/// callbacks it's given; it may of others: the program's, std's
/// unconnected ones in Temper (`Regex::replace`), and other libraries'.
pub(crate) fn connected(p: &Program, d: DeclId) -> bool {
    by_connection(p, d, crate::connected::connects_std)
}

/// Whether evaluating `id` reads storage that a call could assign as it
/// runs, which C++ refers to in place where it's passed by `const &`
/// or is a receiver or a function value, rather than copying it: a
/// `var` field, a cell that a function literal assigns (`cell`), or a
/// module `var` that code writes and that's read in place (`module`);
/// or a field of an object that one of those holds. A conversion that's
/// no call in C++ (an upcast) is the value it converts.
pub(crate) fn assignable(
    p: &Program,
    id: NodeId,
    cell: impl Fn(DeclId) -> bool,
    module: impl Fn(DeclId) -> bool,
) -> bool {
    let mut at = id;
    loop {
        match p.nodes.get(at) {
            Node::GetField { field, .. } if p.decls.get(field).facts.contains(Facts::VAR) => {
                return true;
            }
            Node::GetField { object: next, .. } | Node::Upcast { value: next } => at = next,
            Node::Local { local } => return cell(local),
            Node::GetModuleLet { target } => return module(target),
            _ => return false,
        }
    }
}
