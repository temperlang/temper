//! Comments: multi-line block comments moving as units, doc comments'
//! gutters, and `// fmt: off` markers.

use crate::unpack::{block_comment_content, block_comment_lines};

/// Whether a comment token is a comment in code, `//` or `/*`, not
/// markdown prose (in an indented code block's lines, as a list item's
/// marker).
pub(super) fn starts_comment(text: &str) -> bool {
    text.starts_with("//") || text.starts_with("/*")
}

/// Writes a comment's line without the space and tabs at its end, but
/// with its `\r`.
pub(super) fn push_trimmed(out: &mut String, line: &str) {
    let (body, cr) = line.strip_suffix('\r').map_or((line, ""), |b| (b, "\r"));
    out.push_str(body.trim_end_matches([' ', '\t']));
    out.push_str(cr);
}

/// Whether a comment is a doc comment over several lines, `/** ... */`,
/// whose content the compiler reads ([`block_comment_content`]) and fmt
/// keeps.
pub(super) fn is_doc(comment: &str) -> bool {
    comment.starts_with("/**") && comment.ends_with("*/") && comment.contains('\n')
}

/// A doc comment's lines after its first, framed with a star gutter, to
/// follow the same indentation on each: ` * ` and the line's text as the
/// compiler reads it ([`block_comment_lines`]: a `*` is a gutter only if
/// every line has it in the same place), a bare `*` on a blank line, and
/// `*/` (after the last line's text, if any; a last line of only stars,
/// a box's bottom edge, as written). Each keeps its `\r`. None
/// if the comment isn't a doc comment over several lines or the frame
/// would change what the compiler reads, as it may for one with text on
/// its last line and no lines between. Linear in the comment.
pub(super) fn doc_frame(comment: &str) -> Option<Vec<String>> {
    if !is_doc(comment) {
        return None;
    }
    let text = block_comment_lines(comment);
    let mut written = comment.split('\n');
    let first = written.next()?;
    let last = text.len() - 1;
    let framed: Vec<String> = (text.iter().enumerate().skip(1).zip(written))
        .map(|((i, text), line)| {
            let cr = if line.ends_with('\r') { "\r" } else { "" };
            match (text.as_str(), i == last) {
                ("", false) => format!("*{cr}"),
                ("", true) => match line.trim().trim_start_matches('*') {
                    "/" => line.trim().to_string(),
                    _ => "*/".to_string(),
                },
                (text, false) => format!("* {text}{cr}"),
                (text, true) => format!("* {text} */"),
            }
        })
        .collect();
    let mut whole = first.trim_end_matches(['\r', ' ', '\t']).to_string();
    for line in &framed {
        whole.push_str("\n ");
        whole.push_str(line);
    }
    (block_comment_content(&whole) == block_comment_content(comment)).then_some(framed)
}

/// The longest prefix two strings share, as whole characters.
pub(super) fn common_prefix<'a>(a: &'a str, b: &str) -> &'a str {
    let n = (a.char_indices().zip(b.chars()))
        .find(|((_, x), y)| x != y)
        .map_or(a.len().min(b.len()), |((i, _), _)| i);
    &a[..n]
}

/// How a multi-line block comment after `from` on its line, as written
/// (its indentation, or code before it as spaces but for tabs), moves
/// `shift` columns with its first line: each of its later lines swaps
/// the indentation they all share exactly with `from` (the length
/// returned) for that many spaces plus `shift`, keeping the rest of the
/// line, tabs too. None if it can't: moving left, `from` past the shared
/// part isn't all spaces or is narrower than the move (a line would lose
/// more than its share, or lines start with different space); in
/// markdown, a line indented with tabs, one left of `margin`, or one
/// starting like a fence, which could close its block; a doc comment
/// whose move would change what the compiler reads. A doc comment fmt can
/// frame moves freely, as its gutter is fmt's ([`doc_frame`]).
pub(super) fn comment_move(
    comment: &str,
    from: &str,
    shift: i32,
    margin: i32,
    markdown: bool,
) -> Option<usize> {
    if shift == 0 || doc_frame(comment).is_some() {
        return Some(0);
    }
    let mut shared = from;
    for line in comment.split('\n').skip(1) {
        let indent = indentation(line);
        let rest = &line[indent.len()..];
        if blank(line) {
            continue;
        }
        if markdown
            && (indent.contains('\t')
                || (indent.len() as i32) + shift < margin
                || rest.starts_with("```")
                || rest.starts_with("~~~"))
        {
            return None;
        }
        shared = common_prefix(shared, indent);
    }
    let moves = from[shared.len()..].bytes().all(|b| b == b' ') && shared.len() as i32 + shift >= 0;
    let shared = shared.len();
    if moves && is_doc(comment) {
        let moved = moved_lines(comment, shared, shift, true);
        return (block_comment_content(&moved) == block_comment_content(comment)).then_some(shared);
    }
    moves.then_some(shared)
}

/// A comment's text with its later lines moved as [`comment_move`] says,
/// `shared` swapped for that many spaces plus `shift`, without trailing
/// space if `trim`.
pub(super) fn moved_lines(comment: &str, shared: usize, shift: i32, trim: bool) -> String {
    let put = |out: &mut String, line: &str| match trim {
        true => push_trimmed(out, line),
        false => out.push_str(line),
    };
    let mut out = String::new();
    let mut lines = comment.split('\n');
    put(&mut out, lines.next().unwrap_or(""));
    for line in lines {
        out.push('\n');
        if !blank(line) {
            let width = (shared as i32 + shift) as usize;
            out.extend(std::iter::repeat_n(' ', width));
            put(&mut out, &line[shared..]);
        } else {
            put(&mut out, line);
        }
    }
    out
}

/// Whether a line is only spaces and tabs (and its `\r`): other space is
/// text.
pub(super) fn blank(line: &str) -> bool {
    line.trim_start_matches([' ', '\t', '\r']).is_empty()
}

/// A line's indentation: the spaces and tabs it starts with, the only
/// space the formatter moves lines by (not other Unicode space).
pub(super) fn indentation(line: &str) -> &str {
    &line[..line.len() - line.trim_start_matches([' ', '\t']).len()]
}

/// Whether a comment on a line of its own turns formatting off or on:
/// exactly `// fmt: off` or `// fmt: on`, but for space at its end.
pub(super) fn fmt_marker(comment: &str) -> Option<bool> {
    match comment.trim_end() {
        "// fmt: off" => Some(true),
        "// fmt: on" => Some(false),
        _ => None,
    }
}
