//! Checks of the formatter's results apart from its own, and pieces for
//! fuzzing it, shared by the formatter's and the language server's tests.

use temper_syntax::lex::{SourceKind, TokenKind, lex};
use temper_syntax::literate::find_blocks;

/// Checks that formatting `input` as `output` changed only space, by
/// checks of the test's own, apart from the formatter's: the text without
/// spaces, tabs, line breaks and `*` (a doc comment's gutter may gain
/// some) is the same; the tokens are, lexed again, with comments' lines
/// compared without their trailing space and the indentation they share,
/// so that lines inside a comment keep their indentation relative to each
/// other, and doc comments' as their text after the gutter
/// ([`comment_lines`]); and lines in `// fmt: off` regions are as written.
pub fn only_space_changed(input: &str, output: &str, kind: SourceKind) -> Result<(), String> {
    let squeeze = |s: &str| s.replace([' ', '\t', '\r', '\n', '*'], "");
    if squeeze(input) != squeeze(output) {
        return Err("more than space changed".to_string());
    }
    let tokens = |s: &str| -> Vec<String> {
        (lex(s, kind).into_iter())
            .filter(|t| t.kind != TokenKind::Space && t.synthetic.is_none())
            .map(|t| match t.kind {
                TokenKind::Comment => comment_lines(&t.text(s)),
                _ => t.text(s).into_owned(),
            })
            .collect()
    };
    let (before, after) = (tokens(input), tokens(output));
    if before != after {
        let i = before
            .iter()
            .zip(&after)
            .take_while(|(a, b)| a == b)
            .count();
        return Err(format!(
            "token {i} differs: {:?} became {:?}",
            before.get(i),
            after.get(i)
        ));
    }
    for region in off_regions(input, kind) {
        if !output.contains(region) {
            return Err(format!("a fmt: off region changed: {region:?}"));
        }
    }
    Ok(())
}

/// A comment's lines without trailing space or the indentation (spaces
/// and tabs) they all share exactly. A doc comment's over several lines
/// (`/** ... */`) as its text: each line after a star in its gutter (and
/// one space), or, if it has none, after the indentation such lines share
/// (at most two columns past the gutter); a `*` is a bullet, not in the
/// gutter, if a line without one is indented less.
fn comment_lines(comment: &str) -> String {
    let trim = |l: &str| l.trim_end_matches(['\r', ' ', '\t']).to_string();
    let indent = |l: &str| l.len() - l.trim_start_matches([' ', '\t']).len();
    let common = |a: &str, b: &str| {
        a.bytes()
            .zip(b.bytes())
            .take_while(|(x, y)| x == y && matches!(x, b' ' | b'\t'))
            .count()
    };
    let mut lines: Vec<String> = comment.split('\n').map(trim).collect();
    let first = lines.remove(0);
    if comment.starts_with("/**") && comment.ends_with("*/") && !lines.is_empty() {
        let last = lines.pop().unwrap();
        lines.push(trim(last.strip_suffix("*/").unwrap()));
        let star = |l: &str| l[indent(l)..].starts_with('*');
        let words: Vec<&String> = lines.iter().filter(|l| !l.is_empty()).collect();
        let plain = (words.iter()).filter(|l| !star(l)).map(|l| indent(l)).min();
        let gutter = |l: &str| star(l) && plain.is_none_or(|p| indent(l) <= p);
        let stars = (words.iter())
            .filter(|l| gutter(l))
            .map(|l| indent(l))
            .min();
        let rest: Vec<&String> = words.iter().copied().filter(|l| !gutter(l)).collect();
        let shared = (rest.iter().skip(1)).fold(rest.first().map_or(0, |l| indent(l)), |n, l| {
            n.min(common(rest[0], l))
        });
        let base = shared.min(stars.map_or(usize::MAX, |s| s + 2));
        let text = lines.iter().map(|l| match () {
            _ if l.is_empty() => String::new(),
            _ if gutter(l) => {
                let after = &l[indent(l) + 1..];
                after.strip_prefix(' ').unwrap_or(after).to_string()
            }
            _ => l[base..].to_string(),
        });
        return [first]
            .into_iter()
            .chain(text)
            .collect::<Vec<_>>()
            .join("\n");
    }
    let words: Vec<&String> = lines.iter().filter(|l| !l.is_empty()).collect();
    let shared = (words.iter().skip(1)).fold(words.first().map_or(0, |l| indent(l)), |n, l| {
        n.min(common(words[0], l))
    });
    let rest = lines.iter().map(|l| {
        if l.is_empty() {
            l.clone()
        } else {
            l[shared..].to_string()
        }
    });
    [first]
        .into_iter()
        .chain(rest)
        .collect::<Vec<_>>()
        .join("\n")
}

/// The text of each `// fmt: off` region's whole lines, found apart from
/// the formatter: from the line after a `// fmt: off` on a line of its
/// own, up to the line of a `// fmt: on` on a line of its own or of the
/// close bracket ending the brackets around it, or else to the end of the
/// last line with code in it, if any, in its file or (markdown) its
/// block, as Markdown's blocks are found.
pub fn off_regions(source: &str, kind: SourceKind) -> Vec<&str> {
    let line_start = |at: usize| source[..at].rfind('\n').map_or(0, |i| i + 1);
    let line_end = |at: usize| source[at..].find('\n').map_or(source.len(), |i| at + i);
    let own_line = |at: usize| {
        source[line_start(at)..at]
            .trim_matches([' ', '\t'])
            .is_empty()
    };
    let tokens: Vec<_> = (lex(source, kind).into_iter())
        .filter(|t| t.kind != TokenKind::Space && t.synthetic.is_none())
        .collect();
    // Where Markdown's blocks start and end, which end regions.
    let mut bounds: Vec<usize> = Vec::new();
    if kind == SourceKind::Markdown {
        for b in find_blocks(source) {
            bounds.extend([b.begin.start, b.end.start]);
        }
        bounds.sort();
    }
    let mut regions = Vec::new();
    let mut depth = 0usize;
    // Its depth, first line, and where its block ends.
    let mut off: Option<(usize, usize, usize)> = None;
    let mut last = None; // Where the last token in the region ends.
    for t in &tokens {
        let text = t.text(source);
        let at = t.start as usize;
        let marker = (t.kind == TokenKind::Comment && own_line(at)).then(|| text.trim_end());
        let closer = t.kind == TokenKind::Punctuation && matches!(&*text, ")" | "]" | "}");
        if let Some((_, from, _)) = off.filter(|&(_, _, end)| at >= end) {
            if let Some(last) = last {
                regions.push(&source[from..line_end(last).max(from)]);
            }
            off = None;
        }
        if let Some((d, from, _)) = off {
            if marker == Some("// fmt: on") || (closer && depth == d) {
                regions.push(&source[from..line_start(at).max(from)]);
                off = None;
            } else {
                last = Some(t.end as usize);
            }
        }
        if t.kind == TokenKind::Punctuation && text.ends_with(['(', '[', '{']) {
            depth += 1;
        } else if closer {
            depth = depth.saturating_sub(1);
        }
        if off.is_none() && marker == Some("// fmt: off") {
            let from = (line_end(at) + 1).min(source.len());
            let end = bounds.iter().find(|&&b| b > at).map_or(usize::MAX, |&b| b);
            (off, last) = (Some((depth, from, end)), None);
        }
    }
    if let (Some((_, from, _)), Some(last)) = (off, last) {
        regions.push(&source[from..line_end(last).max(from)]);
    }
    regions
}

/// Pieces that matter to the formatter, added to [`PIECES`](super::PIECES)
/// when fuzzing it.
pub const FMT_PIECES: &[&str] = &[
    "\n  ",
    "  ",
    "{\n",
    "\n}",
    "(",
    ")",
    ",",
    " = ",
    "// c\n",
    "/* c\n */",
    // Doc comments with and without gutters, tabs in comments.
    "/**\n   a\n     * b\n\n*/",
    "/**\n * c\n   d */",
    "\n\t",
    "/*\n\t e\n */",
    // Lists' line breaks and trailing commas.
    "(\n",
    "[\n",
    ",\n",
    ",)",
    ",\n]",
    // Items over several lines, in any position.
    ", fn {\n",
    "\n})",
    "(\n  x\n)",
    "fn {\n  x();\n}, ",
    ", fn {\n  x();\n}",
    "[\n  a,\n], ",
    "g(\n  a\n), ",
    "}, ",
    "\n},",
    " +\n  ",
    "\"\"\"\n  \"s\n",
    // Breaks at operators and before words, lines starting with a
    // separator, blank lines, and comments that look like code.
    " &&\n",
    "\n  .",
    "\n    extends ",
    // Control statements' conditions, continued and broken after
    // `(`, with brackets opened on their continuation lines.
    "if (a ||\n  b) {\n}",
    "} else if (a &&\n",
    "while (a &&\n  (\n    b\n  )) {\n}",
    "for (a;\n b;\n c) {\n}",
    "when (x ||\n y) {\n}",
    " && (\n",
    "if (\n",
    // Blocks: statements on one line, lambda headers, hugs.
    "; a(); ",
    "{ x => ",
    " => ",
    "{ a();\n",
    " } }",
    "\n;",
    "\n, ",
    "\n\n\n",
    "{\n\n",
    "\n\n}",
    " // x {\n",
    " // =\n",
    // Interpolations, padded, over several lines, and nested.
    "\"a ${ b } c\"",
    "\"${\n  x\n}\"",
    "\"${ f({ a: 1 }) }\"",
    "\"${ \"${ x }\" }\"",
    "${ ",
    " }",
    // `// fmt: off` regions, and doc comments' framing.
    "\n// fmt: off\n",
    "\n  // fmt: on\n",
    "\n/**\n   * d\n *  e\n f\n  */\n",
    // Whitespace other than spaces, tabs leading comment lines,
    // and doc comments with and without a star gutter.
    "\u{3000}",
    "\u{a0}",
    "\u{2003}",
    "/*\n\t x\n */",
    "\n/**\n\t * a\n\t */\n",
    "\n/**\n  a\n    * b\n */\n",
    "\t\"",
    "\r",
    // Markdown's list items, block quotes, indented and `~~~` fences.
    "\n- ",
    "\n1. ",
    "\n> ",
    "\n  ```temper\n",
    "~~~",
    "\n~~~temper\n",
    // Tagged strings, `:` margin lines, and quasi-quotes.
    "q\"\"\"",
    "\n  :if (a) {\n",
    "\n  :}\n",
    "\\(",
    "\\{",
    // Old block signatures, labels, decorators, headers, and `<` after a
    // space.
    ";;",
    ";;;",
    "x: ",
    "@D ",
    " throws E",
    " <",
    "fn (",
];
