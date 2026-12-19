//! Null checks a target can't write, folded: a shared lowering, which a
//! backend calls for the types it writes as values that can't be null.
//!
//! The frontend folds a null check, `?.`, or `??` only on a type formal's
//! value (RFC 684's `bounded-values`), keeping checks of other values of
//! non-nullable types, as hosts may pass null where Temper says they
//! can't. It writes such a check as `isNull(asNullable(x))`. A target
//! whose `x` is a value type, as C++'s, C#'s, and Java's `int`, can't
//! compare it with null (or, in C#, only with an error that it's never
//! null), so there the check is its one outcome, `false`, after `x` where
//! reading `x` may do more than read.

use crate::ids::{NodeId, TypeId};
use crate::schema::Node;
use crate::{Builder, Program};

/// Core's scalar types, which C++, C#, and Java write as value types.
pub const SCALARS: [TypeId; 4] = [
    TypeId::BOOLEAN,
    TypeId::INT32,
    TypeId::INT64,
    TypeId::FLOAT64,
];

/// The program with each `isNull(asNullable(x))` whose `x`'s type
/// `value_type` picks as `false`, or `None` where it has none.
pub fn fold_where(p: &Program, value_type: &dyn Fn(TypeId) -> bool) -> Option<Program> {
    let found: Vec<(NodeId, NodeId)> = (0..p.nodes.len())
        .map(|i| NodeId(i as u32))
        .filter_map(|id| match p.nodes.get(id) {
            Node::IsNull { value } => match p.nodes.get(value) {
                Node::AsNullable { value: x } if value_type(p.nodes.ty(x)) => Some((id, x)),
                _ => None,
            },
            _ => None,
        })
        .collect();
    if found.is_empty() {
        return None;
    }
    let mut b = Builder::from_program(p.clone());
    for (check, x) in found {
        let span = p.nodes.span(check);
        let outcome = b.bool_lit(false);
        b.set_span(outcome, span, true);
        let read = matches!(
            p.nodes.get(x),
            Node::Local { .. } | Node::GetModuleLet { .. } | Node::Int32Lit { .. }
        );
        let made = match read {
            true => outcome,
            false => {
                let dropped = b.expr_statement(x);
                b.set_span(dropped, span, true);
                b.block_value(TypeId::BOOLEAN, &[dropped], outcome)
            }
        };
        b.replace_with(check, made);
    }
    Some(b.finish())
}
