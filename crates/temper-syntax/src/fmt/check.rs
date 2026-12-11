//! The safety check: the formatted text must parse to the same tokens,
//! comments, tree and prose.

use super::comments::{common_prefix, indentation, is_doc};
use super::{FmtError, code_ranges, first_error, without_extra_semicolons};
use crate::lex::{SourceKind, Synthetic, TokenKind};
use crate::parse::{Parsed, parse};
use crate::tree::NodeId;
use crate::unpack::block_comment_content;

/// A comment's text as formatting must keep it: its lines without
/// trailing space, and without the indentation (spaces and tabs) they
/// all share exactly, so they may move together but not apart; but a doc
/// comment over several lines as the compiler reads it
/// ([`block_comment_content`]), as fmt frames it anew.
fn comment_shape(comment: &str) -> String {
    if is_doc(comment) {
        return block_comment_content(comment);
    }
    let mut lines = comment
        .split('\n')
        .map(|l| l.trim_end_matches(['\r', ' ', '\t']));
    let first = lines.next().unwrap_or("");
    let lines: Vec<&str> = lines.collect();
    let shared = (lines.iter().filter(|l| !l.is_empty()))
        .map(|l| indentation(l))
        .reduce(common_prefix)
        .map_or(0, str::len);
    let rest = lines
        .iter()
        .map(|l| if l.is_empty() { l } else { &l[shared..] });
    [first]
        .into_iter()
        .chain(rest)
        .collect::<Vec<_>>()
        .join("\n")
}

/// Checks that `text`, the formatted `original`, has the same tokens,
/// comments (as [`comment_shape`] has them), parse tree and markdown
/// prose, with the `;`s that end no statement removed from each, as the
/// language server does after clipping formatting to a range's lines.
pub fn check_same(original: &Parsed, text: &str, kind: SourceKind) -> Result<(), FmtError> {
    let again = parse(text, kind);
    let (stripped, again_stripped) = (
        without_extra_semicolons(original, kind)?,
        without_extra_semicolons(&again, kind)?,
    );
    same_parse(
        stripped.as_ref().unwrap_or(original),
        again_stripped.as_ref().unwrap_or(&again),
        kind,
    )
}

/// Checks that `again`, the formatted `original` parsed again, has the
/// same tokens, comments, parse tree and markdown prose, as formatting
/// does before it answers.
pub(super) fn same_parse(
    original: &Parsed,
    again: &Parsed,
    kind: SourceKind,
) -> Result<(), FmtError> {
    let unsafe_ = |why: &str| Err(FmtError::Unsafe(why.to_string()));
    if first_error(again).is_some() {
        return unsafe_("the result doesn't parse");
    }
    let tokens = |p: &Parsed| -> Vec<(TokenKind, Option<Synthetic>, String)> {
        p.lexed()
            .iter()
            .filter(|t| t.kind != TokenKind::Space)
            .map(|t| {
                let text = t.text(p.source());
                let text = if t.kind == TokenKind::Comment {
                    comment_shape(&text)
                } else {
                    text.into_owned()
                };
                (t.kind, t.synthetic, text)
            })
            .collect()
    };
    let (before, after) = (tokens(original), tokens(again));
    if before != after {
        let i = before
            .iter()
            .zip(&after)
            .take_while(|(x, y)| x == y)
            .count();
        let show = |t: Option<&(TokenKind, Option<Synthetic>, String)>| {
            t.map_or("the end".to_string(), |t| format!("{:?} {:?}", t.0, t.2))
        };
        return Err(FmtError::Unsafe(format!(
            "token {i}, {}, would become {}",
            show(before.get(i)),
            show(after.get(i))
        )));
    }
    if !same_tree(original, original.root(), again, again.root()) {
        return unsafe_("the parse tree differs");
    }
    if kind == SourceKind::Markdown {
        let prose = |source: &str| -> Vec<String> {
            let mut pieces = Vec::new();
            let mut at = 0;
            for r in code_ranges(source, kind) {
                pieces.push(source[at..r.start as usize].to_string());
                at = r.end as usize;
            }
            pieces.push(source[at..].to_string());
            pieces
        };
        if prose(original.source()) != prose(again.source()) {
            return unsafe_("markdown outside Temper code differs");
        }
    }
    Ok(())
}

/// Whether two trees have the same nodes and tokens, ignoring where they
/// are.
fn same_tree(a: &Parsed, x: NodeId, b: &Parsed, y: NodeId) -> bool {
    let (ta, tb) = (a.tree(), b.tree());
    let mut stack = vec![(x, y)];
    while let Some((x, y)) = stack.pop() {
        if ta.kind(x) != tb.kind(y) {
            return false;
        }
        match (a.token(x), b.token(y)) {
            (Some(p), Some(q)) => {
                if p.kind != q.kind
                    || p.synthetic != q.synthetic
                    || a.token_text(p) != b.token_text(q)
                {
                    return false;
                }
            }
            (None, None) => {
                let (cx, cy) = (ta.children(x), tb.children(y));
                if cx.len() != cy.len() {
                    return false;
                }
                stack.extend(cx.iter().copied().zip(cy.iter().copied()));
            }
            _ => return false,
        }
    }
    true
}
