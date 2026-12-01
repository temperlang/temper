//! Constant folding, as Kotlin Temper folds: an integer or float
//! constant's value, which makes a division by a constant one that skips
//! its zero check (`to_tmpl`'s `divSafe` and `modSafe`).

use crate::builtins::{Builtin, Constant, Function};
use crate::core;
use crate::library::Library;
use crate::scope::{Scopes, SymbolKind};
use crate::settle::Settle;
use temper_syntax::ast::Value;
use temper_syntax::tree::{NodeId, NodeKind};

/// An integer constant's value, as Kotlin folds it: a literal, `+`,
/// `-`, `*`, `/`, and `%` of constants, wrapping as `Int` does, and a
/// name whose `let` is set once to a constant, as a module's `let x =
/// 3;`. What makes a division one that can't fail, to typing and to
/// `to_tmpl`.
pub(crate) fn fold_int(
    lib: &Library,
    scopes: &Scopes,
    typing: &super::Typing,
    node: NodeId,
) -> Option<i64> {
    fold(lib, scopes, typing, node, 0).map(|(n, _)| n)
}

/// [`fold_int`]'s value, and whether it's an `Int64`'s.
fn fold(
    lib: &Library,
    scopes: &Scopes,
    typing: &super::Typing,
    node: NodeId,
    depth: u32,
) -> Option<(i64, bool)> {
    let tree = &lib.tree;
    if depth > 16 {
        return None;
    }
    let again = |n: NodeId| fold(lib, scopes, typing, n, depth + 1);
    match tree.kind(node) {
        NodeKind::Value => match lib.value(node)? {
            Value::Int32(n) => Some((i64::from(*n), false)),
            Value::Int64(n) => Some((*n, true)),
            _ => None,
        },
        NodeKind::RightName => {
            let symbol = scopes.symbol(scopes.resolved(node)?);
            let decl = symbol.decl?;
            let fixed = !symbol.mutable || !typing.assigned.contains(&decl);
            let local = matches!(symbol.kind, SymbolKind::Local | SymbolKind::TopLevel);
            if !(fixed && local && tree.kind(decl) == NodeKind::Let) {
                return None;
            }
            again(core::let_parts(tree, decl).2?)
        }
        NodeKind::Call => {
            let (&callee, args) = tree.children(node).split_first()?;
            let Some(Builtin::Function(f)) = scopes.resolved_builtin(callee) else {
                return None;
            };
            let values = (args.iter().map(|&a| again(a))).collect::<Option<Vec<_>>>()?;
            let (n, wide) = match (f, &values[..]) {
                (Function::Sub, &[(a, wide)]) => (a.wrapping_neg(), wide),
                (_, &[(a, x), (b, y)]) => {
                    let n = match f {
                        Function::Add => a.wrapping_add(b),
                        Function::Sub => a.wrapping_sub(b),
                        Function::Mul => a.wrapping_mul(b),
                        Function::Div | Function::Mod if b == 0 => return None,
                        Function::Div => a.wrapping_div(b),
                        Function::Mod => a.wrapping_rem(b),
                        _ => return None,
                    };
                    (n, x || y)
                }
                _ => return None,
            };
            // `Int` wraps at 32 bits.
            Some(if wide {
                (n, true)
            } else {
                (i64::from(n as i32), false)
            })
        }
        _ => None,
    }
}

/// A `Float64` constant's value, as Kotlin folds it: a literal, `-`, and
/// `+`, `-`, `*`, `/`, and `%` of constants, and a name whose `let` is
/// set once to a constant. What makes a float division, as `1.0 / 2.4`,
/// one that can't fail, so `to_tmpl` writes its value.
pub(crate) fn fold_float(
    lib: &Library,
    scopes: &Scopes,
    typing: &super::Typing,
    node: NodeId,
) -> Option<f64> {
    fold_float_at(lib, scopes, typing, node, 0)
}

fn fold_float_at(
    lib: &Library,
    scopes: &Scopes,
    typing: &super::Typing,
    node: NodeId,
    depth: u32,
) -> Option<f64> {
    let tree = &lib.tree;
    if depth > 16 {
        return None;
    }
    let again = |n: NodeId| fold_float_at(lib, scopes, typing, n, depth + 1);
    match tree.kind(node) {
        NodeKind::Value => match lib.value(node)? {
            Value::Float64(n) => Some(*n),
            _ => None,
        },
        NodeKind::RightName => {
            let symbol = scopes.symbol(scopes.resolved(node)?);
            let decl = symbol.decl?;
            let fixed = !symbol.mutable || !typing.assigned.contains(&decl);
            let local = matches!(symbol.kind, SymbolKind::Local | SymbolKind::TopLevel);
            if !(fixed && local && tree.kind(decl) == NodeKind::Let) {
                return None;
            }
            again(core::let_parts(tree, decl).2?)
        }
        NodeKind::Call => {
            let (&callee, args) = tree.children(node).split_first()?;
            let Some(Builtin::Function(f)) = scopes.resolved_builtin(callee) else {
                return None;
            };
            let values = (args.iter().map(|&a| again(a))).collect::<Option<Vec<_>>>()?;
            match (f, &values[..]) {
                (Function::Sub, &[a]) => Some(-a),
                (_, &[a, b]) => match f {
                    Function::Add => Some(a + b),
                    Function::Sub => Some(a - b),
                    Function::Mul => Some(a * b),
                    Function::Div => Some(a / b),
                    Function::Mod => Some(a % b),
                    _ => None,
                },
                _ => None,
            }
        }
        _ => None,
    }
}

impl Settle {
    /// `true` or `false`, written as such.
    pub(crate) fn constant_bool(&self, node: NodeId) -> Option<bool> {
        match self.lib.tree.kind(node) {
            NodeKind::Value => match self.lib.value(node)? {
                Value::Bool(b) => Some(*b),
                _ => None,
            },
            NodeKind::RightName => match self.scopes.resolved_builtin(node)? {
                Builtin::Value(Constant::True) => Some(true),
                Builtin::Value(Constant::False) => Some(false),
                _ => None,
            },
            _ => None,
        }
    }
}
