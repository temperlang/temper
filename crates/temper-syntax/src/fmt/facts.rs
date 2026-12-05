//! Per-token facts from the parse tree: operators' roles, headers,
//! juxtaposed tokens and each node's first token.

use crate::lex::Token;
use crate::operator::Operator;
use crate::parse::Parsed;
use crate::tree::{NodeId, NodeKind};
use std::collections::{HashMap, HashSet};

/// An operator token's place in its node.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Role {
    /// Between two operands, like `+` in `a + b`.
    Infix,
    Prefix,
    Postfix,
    Open,
    Close,
    /// `,` or `;`.
    Separator,
}

/// The parse tree's nodes, not its tokens, each once, every node before
/// its children.
pub(super) fn nodes(parsed: &Parsed) -> impl Iterator<Item = NodeId> + '_ {
    let tree = parsed.tree();
    let mut stack = vec![parsed.root()];
    std::iter::from_fn(move || {
        let id = stack.pop()?;
        let children = tree.children(id).iter().copied();
        stack.extend(children.filter(|&c| tree.kind(c) != NodeKind::Token));
        Some(id)
    })
}

/// Whether a token's text opens a bracket: `(`, `[` or `{`, or a string's
/// `${` or an escape's `\u{`.
pub(super) fn opens(text: &str) -> bool {
    text.ends_with(['(', '[', '{'])
}

/// Whether a token's text closes a bracket.
pub(super) fn closes(text: &str) -> bool {
    matches!(text, ")" | "]" | "}")
}

/// Each operator token's role and operator, by its start in the source.
pub(super) fn roles(parsed: &Parsed) -> HashMap<u32, (Role, Operator)> {
    let tree = parsed.tree();
    let mut roles = HashMap::new();
    for id in nodes(parsed) {
        let NodeKind::Op(op) = tree.kind(id) else {
            continue;
        };
        if op == Operator::Leaf {
            continue;
        }
        let children = tree.children(id);
        let is_node = |c: &NodeId| tree.kind(*c) != NodeKind::Token;
        // Whether a token has operands before and after it.
        let first = children.iter().position(is_node).unwrap_or(usize::MAX);
        let last = children.iter().rposition(is_node).unwrap_or(0);
        for (i, &child) in children.iter().enumerate() {
            if is_node(&child) {
                continue;
            }
            let Some(token) = parsed.token(child) else {
                continue;
            };
            if token.synthetic {
                continue;
            }
            let text = parsed.token_text(token);
            let (before, after) = (first < i, i < last);
            let role = if opens(text) || (text == "<" && op == Operator::Angle) {
                Role::Open
            } else if closes(text) || (text == ">" && op == Operator::Angle) {
                Role::Close
            } else if text == ","
                || matches!(
                    op,
                    Operator::Comma | Operator::Semi | Operator::SemiSemiSemi
                )
            {
                // A comma always separates, as after `extends`.
                Role::Separator
            } else if before && after {
                Role::Infix
            } else if after {
                Role::Prefix
            } else {
                Role::Postfix
            };
            roles.insert(token.start, (role, op));
        }
    }
    roles
}

/// Where the code tokens of headers start, each with where its header's
/// first token starts, and where each header's body's `{` starts, by the
/// header's first token. Headers run from a class's, interface's,
/// function's or function literal's first token to the `{` opening its
/// body (`class C extends D {`, `fn (): Int throws Bubble {`), where a
/// continuation line indents twice to tell it from the body. The first
/// token is left out (a line starting with it continues what's before),
/// and a token in nested headers gets the innermost, each token assigned
/// once, so nesting costs no more per token.
pub(super) fn headers(
    parsed: &Parsed,
    firsts: &[Option<u32>],
    tokens: &[Token],
) -> (HashMap<u32, u32>, HashMap<u32, u32>) {
    use Operator::*;
    let tree = parsed.tree();
    // Each header's tokens, as a range of indices, with its first token's
    // start. Headers nest or are apart, as they're nodes of the tree.
    let mut spans: Vec<(usize, usize, u32)> = Vec::new();
    let mut braces = HashMap::new();
    for id in nodes(parsed) {
        let children = tree.children(id);
        let (NodeKind::Op(Curly), Some(&head)) = (tree.kind(id), children.first()) else {
            continue;
        };
        let brace =
            (children.iter().skip(1)).find_map(|&c| parsed.token(c).filter(|t| !t.synthetic));
        let (Some(brace), Some(start)) = (brace, firsts[head.0 as usize]) else {
            continue;
        };
        let from = tokens.partition_point(|t| t.start < start);
        let text = |i: usize| tokens.get(i).map(|t| &parsed.source()[t.range()]);
        let declares = match tree.kind(head) {
            NodeKind::Op(ExtendsComma | ExtendsNoComma | Throws) => true,
            // A signature's return type: `f(...): T`.
            NodeKind::Op(HighColon) => tree
                .children(head)
                .first()
                .is_some_and(|&c| tree.kind(c) == NodeKind::Op(Paren)),
            _ => matches!(
                text(from),
                Some("class" | "interface" | "let" | "var" | "fn")
            ),
        };
        if declares {
            let to = tokens.partition_point(|t| t.start <= brace.start);
            if from + 1 < to {
                spans.push((from + 1, to, start));
            }
            braces.insert(start, brace.start);
        }
    }
    // One sweep over the tokens, with the headers open at each, outer
    // ones first, so each token gets the innermost.
    spans.sort_by_key(|&(from, to, _)| (from, std::cmp::Reverse(to)));
    let mut starts = HashMap::new();
    let mut open: Vec<(usize, u32)> = Vec::new();
    let mut next = spans.iter().peekable();
    let end = spans.iter().map(|s| s.1).max().unwrap_or(0);
    for (i, token) in tokens.iter().enumerate().take(end) {
        while open.last().is_some_and(|&(to, _)| to <= i) {
            open.pop();
        }
        while let Some(&(_, to, start)) = next.next_if(|s| s.0 == i) {
            open.push((to, start));
        }
        if let Some(&(_, start)) = open.last() {
            starts.insert(token.start, start);
        }
    }
    (starts, braces)
}

/// Where nodes start that follow another node directly, or with only
/// tokens the parser inserted between them, as statements without a `;`
/// written between them do (`f()` and `g()` on lines of their own, or
/// `f(a)` and a `{ x }` on the next line, which the line break makes a
/// statement of its own, not a block argument).
pub(super) fn juxtaposed(parsed: &Parsed, firsts: &[Option<u32>]) -> HashSet<u32> {
    let tree = parsed.tree();
    let mut starts = HashSet::new();
    for id in nodes(parsed) {
        let mut after_node = false;
        for &c in tree.children(id) {
            match parsed.token(c) {
                Some(t) if t.synthetic => {}
                Some(_) => after_node = false,
                None => {
                    if after_node {
                        starts.extend(firsts[c.0 as usize]);
                    }
                    after_node = true;
                }
            }
        }
    }
    starts
}

/// The `,`s in `when` bodies, by where they start: a `{ }` block whose
/// statement is a comma list holding a `->` (RFC 698). Each `,` after an
/// arm ends it; the rest join alternatives to the next arm (`1, 2 ->
/// b`), so a line after one continues the arm.
#[derive(Debug, Default)]
pub(super) struct ArmCommas {
    pub(super) ends: HashSet<u32>,
    pub(super) alternatives: HashSet<u32>,
}

pub(super) fn arm_commas(parsed: &Parsed) -> ArmCommas {
    use Operator::*;
    let tree = parsed.tree();
    let mut commas = ArmCommas::default();
    for id in nodes(parsed) {
        let Some(list) = arm_list(parsed, id) else {
            continue;
        };
        let mut arm = false;
        for &c in tree.children(list) {
            match parsed.token(c) {
                Some(t) if !t.synthetic && parsed.token_text(t) == "," => {
                    let set = match arm {
                        true => &mut commas.ends,
                        false => &mut commas.alternatives,
                    };
                    set.insert(t.start);
                }
                Some(_) => {}
                None => arm = tree.kind(c) == NodeKind::Op(ThinArrow),
            }
        }
    }
    commas
}

/// The comma list of `when` arms that a `{ }` block holds, if it's one.
pub(super) fn arm_list(parsed: &Parsed, id: NodeId) -> Option<NodeId> {
    use Operator::*;
    let tree = parsed.tree();
    if tree.kind(id) != NodeKind::Op(Curly) {
        return None;
    }
    let children = tree.children(id);
    let brace = |c: &NodeId| {
        parsed
            .token(*c)
            .is_some_and(|t| parsed.token_text(t) == "{")
    };
    let open = children.iter().position(brace)?;
    let (&list, rest) = children[open + 1..].split_first()?;
    let arms = tree.kind(list) == NodeKind::Op(Comma)
        && (tree.children(list).iter()).any(|&c| tree.kind(c) == NodeKind::Op(ThinArrow));
    (arms && rest.len() == 1).then_some(list)
}

/// Where each node's first token as written starts, by node index, found
/// for all nodes at once, children before parents, so a long chain of
/// calls each holding the ones before it costs no more per call.
pub(super) fn first_tokens(parsed: &Parsed) -> Vec<Option<u32>> {
    let tree = parsed.tree();
    let mut firsts: Vec<Option<u32>> = (0..tree.len() as u32)
        .map(|i| {
            parsed
                .token(NodeId(i))
                .filter(|t| !t.synthetic)
                .map(|t| t.start)
        })
        .collect();
    let order: Vec<NodeId> = nodes(parsed).collect();
    for &id in order.iter().rev() {
        firsts[id.0 as usize] = tree.children(id).iter().find_map(|c| firsts[c.0 as usize]);
    }
    firsts
}
