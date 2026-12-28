//! What bundlers may drop: module-level values that do nothing but give
//! their value, whose calls and `new`s are marked `/* @__PURE__ */`
//! ([`Expr::Pure`]), so an app that doesn't use one keeps neither it nor
//! what only it uses. A class's `extends type(…)` is marked too
//! ([`Translator::class`]): `type` only makes the mixin.
//!
//! A value is pure ([`Translator::builds_purely`]) if it's built only
//! from what [`temper_tmpl::reach`] counts as simple (literals, names,
//! function values, list literals, conversions, operators that can't
//! bubble, and core's pure functions), field reads, null and type
//! checks, `??`, the runtime's
//! constructors of maps, pairs, builders, and queues, and `new`s of the
//! program's own classes whose constructors only store pure values in
//! `this`'s fields and locals, none of which may bubble. Anything else,
//! a call of a function of the program's included, keeps its statement
//! as it is, so what it does as the module loads still happens.

use super::*;

/// Connected constructors whose host forms only build a value: a
/// list, map, or string builder, a map, a pair, or a queue. Sorted.
const PURE_CONSTRUCTORS: &[&str] = &[
    "core.type ListBuilder.constructor()",
    "core.type Map.constructor()",
    "core.type MapBuilder.constructor()",
    "core.type Pair.constructor()",
    "core.type StringBuilder.constructor()",
    "std/collections.type Queue.constructor()",
];

impl Translator<'_> {
    /// Whether evaluating `value` does nothing but give its value, so a
    /// bundler may drop it if its value is unused.
    pub(super) fn builds_purely(&mut self, value: NodeId) -> bool {
        let p = self.p;
        let kids = |t: &mut Self| p.nodes.kids(value).iter().all(|&k| t.builds_purely(k));
        match p.nodes.get(value) {
            Node::BoolLit { .. }
            | Node::Int32Lit { .. }
            | Node::Int64Lit { .. }
            | Node::Float64Lit { .. }
            | Node::StringLit { .. }
            | Node::VoidLit {}
            | Node::TypeValue { .. }
            | Node::Null {}
            | Node::Omitted {}
            | Node::This {}
            | Node::Local { .. }
            | Node::GetModuleLet { .. }
            | Node::GetStatic { .. }
            | Node::FunctionRef { .. }
            | Node::FunctionLiteral { .. } => true,
            Node::Upcast { .. }
            | Node::ToFun { .. }
            | Node::FromFun { .. }
            | Node::AsNullable { .. }
            | Node::GetField { .. }
            | Node::IsNull { .. }
            | Node::NonNull { .. }
            | Node::Identical { .. }
            | Node::EqNullable { .. }
            | Node::Is { .. }
            | Node::ListLit { .. }
            | Node::And { .. }
            | Node::Or { .. }
            | Node::IfValue { .. }
            | Node::Coalesce { .. } => kids(self),
            Node::Op {
                op,
                may_bubble: false,
                ..
            } if op.info().is_some_and(|info| info.pure) => kids(self),
            Node::CallFunction {
                callee: d,
                may_bubble: false,
                ..
            }
            | Node::CallMethod {
                method: d,
                may_bubble: false,
                ..
            } if is_external(p, d) && self.pure_core.contains(p, d) => kids(self),
            Node::New {
                ctor,
                may_bubble: false,
                ..
            } => self.constructs_purely(ctor) && kids(self),
            _ => false,
        }
    }

    /// Whether a constructor only stores pure values: a connected one of
    /// [`PURE_CONSTRUCTORS`], or one of the program's whose body only
    /// sets `this`'s fields and locals to pure values. Found once each;
    /// one being found, as a class that makes its own kind, is impure.
    fn constructs_purely(&mut self, ctor: DeclId) -> bool {
        if let Some(&pure) = self.pure_ctors.get(&ctor) {
            return pure;
        }
        let p = self.p;
        if is_external(p, ctor) {
            let pure = PURE_CONSTRUCTORS
                .binary_search(&self.qname(ctor).as_str())
                .is_ok();
            self.pure_ctors.insert(ctor, pure);
            return pure;
        }
        self.pure_ctors.insert(ctor, false);
        let class = p.decls.get(ctor).owner;
        let body = (self.class_nodes.get(&class).copied())
            .filter(|_| !uses_host(p, class, NAMES))
            .and_then(|node| match p.nodes.get(node) {
                Node::Class { members, .. } => p.nodes.list(members).iter().find_map(|&m| match p
                    .nodes
                    .get(m)
                {
                    Node::Method { decl, body, .. } if decl == ctor => Some(body),
                    _ => None,
                }),
                _ => None,
            });
        let pure = body.is_some_and(|body| self.stores_purely(body));
        self.pure_ctors.insert(ctor, pure);
        pure
    }

    /// Whether a constructor's statement only stores pure values in
    /// `this`'s fields and in locals.
    fn stores_purely(&mut self, stmt: NodeId) -> bool {
        let p = self.p;
        match p.nodes.get(stmt) {
            Node::Block { stmts } => p.nodes.list(stmts).iter().all(|&s| self.stores_purely(s)),
            Node::Let { init, .. } => init.is_none_or(|v| self.builds_purely(v)),
            Node::Assign { value, .. } => self.builds_purely(value),
            Node::SetField { object, value, .. } => {
                matches!(p.nodes.get(object), Node::This {}) && self.builds_purely(value)
            }
            Node::Return { value: None } => true,
            _ => false,
        }
    }

    /// A pure value's JS ([`Translator::builds_purely`]), each call and
    /// `new` in it marked, and the static fields of this module's
    /// classes it reads read from their storage, as a getter's call
    /// would be kept.
    pub(super) fn pure_expr(&mut self, value: NodeId) -> R<Expr> {
        let outer = std::mem::replace(&mut self.direct_statics, true);
        let e = self.expr(value);
        self.direct_statics = outer;
        Ok(marked(e?))
    }
}

/// `e` with each call and `new` in it marked pure, but not in function
/// bodies, which don't run here.
fn marked(e: Expr) -> Expr {
    let all = |es: Vec<Expr>| es.into_iter().map(marked).collect();
    let one = |e: Box<Expr>| Box::new(marked(*e));
    match e {
        Expr::Call(f, args) => Expr::Call(one(f), all(args)).pure(),
        Expr::New(class, args) => Expr::New(class, all(args)).pure(),
        Expr::Member(obj, name) => Expr::Member(one(obj), name),
        Expr::Index(obj, index) => Expr::Index(one(obj), one(index)),
        Expr::Bin(op, left, right) => Expr::Bin(op, one(left), one(right)),
        Expr::Unary(op, operand) => Expr::Unary(op, one(operand)),
        Expr::Cond { cond, then, els } => Expr::Cond {
            cond: one(cond),
            then: one(then),
            els: one(els),
        },
        Expr::Template(parts) => Expr::Template(
            (parts.into_iter())
                .map(|part| match part {
                    TPart::Expr(e) => TPart::Expr(marked(e)),
                    lit => lit,
                })
                .collect(),
        ),
        Expr::Cast(ty, e) => Expr::Cast(ty, one(e)),
        Expr::Array(items) => Expr::Array(all(items)),
        e => e,
    }
}
