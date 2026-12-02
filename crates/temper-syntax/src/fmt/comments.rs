//! Comments: multi-line block comments moving as units, doc comments'
//! gutters, and `// fmt: off` markers.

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

/// A doc comment's line after its first, as [`doc_lines`] reads it.
pub(super) struct DocLine<'a> {
    /// Whether it starts with its own gutter star, and `text` is what
    /// follows the star.
    pub(super) starred: bool,
    /// Its text after its gutter star, or else after the comment's common
    /// indentation; without trailing space but on its last line (before
    /// `*/`); empty if blank.
    pub(super) text: &'a str,
    /// Its `\r`, if any.
    pub(super) cr: &'a str,
}

/// A doc comment over several lines' (`/** ... */`) lines after its first,
/// as fmt frames them: a line starting with `*` (after its indentation)
/// has it in the gutter, unless a line without one is indented less (so
/// the stars are bullets); others are read after the indentation they
/// share exactly, but no further than two columns past the gutter's
/// leftmost star, where its text starts. Linear in the comment.
pub(super) fn doc_lines(comment: &str) -> Option<Vec<DocLine<'_>>> {
    let body = comment.strip_prefix("/**")?.strip_suffix("*/")?;
    let mut lines: Vec<&str> = body.split('\n').skip(1).collect();
    if lines.is_empty() {
        return None;
    }
    // The last line's text runs up to the `*/`, not trimmed.
    let last = lines.len() - 1;
    for line in &mut lines[..last] {
        *line = line.trim_end_matches(['\r', ' ', '\t']);
    }
    let star = |l: &str| l[indentation(l).len()..].starts_with('*');
    let plain_min = (lines.iter())
        .filter(|l| !blank(l) && !star(l))
        .map(|l| indentation(l).len())
        .min()
        .unwrap_or(usize::MAX);
    let starred = |l: &str| !blank(l) && star(l) && indentation(l).len() <= plain_min;
    let gutter = (lines.iter())
        .filter(|l| starred(l))
        .map(|l| indentation(l).len())
        .min();
    let mut shared: Option<&str> = None;
    for &line in lines.iter().filter(|l| !blank(l) && !starred(l)) {
        let indent = indentation(line);
        shared = Some(shared.map_or(indent, |s| common_prefix(s, indent)));
    }
    let base = shared
        .map_or(0, str::len)
        .min(gutter.map_or(usize::MAX, |g| g + 2));
    let crs = body
        .split('\n')
        .skip(1)
        .map(|l| if l.ends_with('\r') { "\r" } else { "" });
    Some(
        (lines.iter().zip(crs))
            .map(|(&line, cr)| match () {
                _ if blank(line) => DocLine {
                    starred: false,
                    text: "",
                    cr,
                },
                _ if starred(line) => DocLine {
                    starred: true,
                    text: &line[indentation(line).len() + 1..],
                    cr,
                },
                _ => DocLine {
                    starred: false,
                    text: &line[base..],
                    cr,
                },
            })
            .collect(),
    )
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
/// starting like a fence, which could close its block. A doc comment
/// moves freely, as its gutter is fmt's ([`doc_lines`]).
pub(super) fn comment_move(
    comment: &str,
    from: &str,
    shift: i32,
    margin: i32,
    markdown: bool,
) -> Option<usize> {
    if shift == 0 || doc_lines(comment).is_some() {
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
    moves.then_some(shared.len())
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
