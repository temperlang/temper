//! `temper fmt`: lays out Temper source in one canonical way.
//!
//! The formatter keeps every token as written, but for the `;`s that
//! end no statement, which it removes (#698's `no-empty-statements`), and
//! every line break outside bracketed lists and blocks, and rewrites only
//! the space between tokens: indentation, spacing on a line, trailing
//! space and blank lines. The rules, with examples, are in
//! `docs/tools/fmt.md`; the design and its history, in `notes/fmt.md`.
//!
//! How it works:
//!
//! - `without_extra_semicolons` removes the `;`s that the grammar step
//!   reports as extra, checking that its tree stays the same.
//! - `code_ranges` finds the code to format: the whole of a `.temper`
//!   file, or a `.temper.md` file's Temper code blocks, with their margins.
//! - `Formatter::new` finds per-token facts in a few passes over the
//!   tokens and the parse tree beforehand: operators' roles, headers,
//!   statements, `// fmt: off` regions, line starts, and, in `plan`, how
//!   each list and block is laid out, so the main pass needn't look back
//!   or around.
//! - `Formatter::run` writes each token after the space it wants (`gap`),
//!   tracking open brackets, statements and multi-quoted strings for
//!   indentation. Multi-line block comments move as units
//!   (`comment_move`); doc comments get their gutter (`doc_frame`).
//! - [`check_same`] parses the result again, and it must have the same
//!   tokens, comments (`comment_shape`), parse tree and markdown prose,
//!   extra `;`s removed on both sides; if not, the formatter refuses
//!   rather than change meaning.
//!
//! Files: `facts` (per-token facts from the parse tree), `formatter`
//! (state and the main pass), `lists` (lists' and blocks' layouts),
//! `indent` (line starts and multi-quoted strings' lines), `spacing`,
//! `comments`, `check` (the safety check), and `tests`.
//!
//! **Refusals** leave the source as written: code that doesn't parse, a
//! lone `\r`, or a byte-order mark starting a `.temper` file.
//!
//! **Speed:** linear in its output. Indentation stops growing past
//! `MAX_LEVEL` bracket levels, so each line gains at most a constant;
//! but lines fmt adds (a tall list's items, a block's statements) get
//! indentation too, so deeply nested hostile input can grow by up to
//! that constant per token (tested by `formatting_time_grows_linearly`
//! and `indentation_stops_at_the_cap`).

use crate::ast::{self, Message};
use crate::lex::{SourceKind, Synthetic, Token, TokenKind};
use crate::literate::{self, Kind};
use crate::parse::{Parsed, parse};
use crate::print::write_ast_trees;
use std::fmt;

use formatter::Formatter;

pub use check::check_same;

mod check;
mod comments;
mod facts;
mod formatter;
mod indent;
mod lists;
mod spacing;
#[cfg(test)]
mod tests;

/// Spaces per indentation level.
const UNIT: i32 = 2;

/// The deepest bracket level that indents: far past real code. Brackets
/// deeper indent their contents no further, which caps each line's
/// indentation, so output grows at most linearly with the input.
const MAX_LEVEL: usize = 256;

/// Why a source was left as written.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FmtError {
    /// The source has lexing or parsing errors; the text says the first,
    /// with its line.
    Unparseable(String),
    /// Formatting would have changed the code's tokens, tree, comments or
    /// prose: a bug in the formatter.
    Unsafe(String),
    /// The source has what the formatter doesn't take: a lone `\r`, a
    /// line break to some editors but not to Temper; or a byte-order mark
    /// starting a `.temper` file.
    Unsupported(String),
}

impl fmt::Display for FmtError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FmtError::Unparseable(why) => write!(f, "doesn't parse ({why}); left as written"),
            FmtError::Unsafe(why) => write!(
                f,
                "formatting would change the code ({why}); left as written (a bug in temper fmt)"
            ),
            FmtError::Unsupported(why) => write!(f, "{why}; left as written"),
        }
    }
}

/// Formats `source`, returning the formatted text, or why it's left alone.
pub fn format(source: &str, kind: SourceKind) -> Result<String, FmtError> {
    format_parsed(&parse(source, kind), kind)
}

/// Formats a source already parsed, as the language server keeps an open
/// document's parse; `kind` is the one it was parsed as.
pub fn format_parsed(parsed: &Parsed, kind: SourceKind) -> Result<String, FmtError> {
    format_capped(parsed, kind, MAX_LEVEL)
}

/// Formats as [`format_parsed`], indenting at most `max_level` bracket
/// levels, so tests can reach the cap with little nesting.
fn format_capped(parsed: &Parsed, kind: SourceKind, max_level: usize) -> Result<String, FmtError> {
    if let Some(at) = lone_carriage_return(parsed.source()) {
        let line = parsed.source()[..at].matches('\n').count() + 1;
        return Err(FmtError::Unsupported(format!(
            "line {line}: a carriage return without a line feed after it \
             (temper fmt takes line breaks as \\n or \\r\\n)"
        )));
    }
    if kind == SourceKind::Standalone && parsed.source().starts_with('\u{feff}') {
        return Err(FmtError::Unsupported(
            "the file starts with a byte-order mark, which Temper doesn't take \
             (save it as UTF-8 without one)"
                .to_string(),
        ));
    }
    if let Some(why) = first_error(parsed) {
        return Err(FmtError::Unparseable(why));
    }
    let stripped = without_extra_semicolons(parsed, kind)?;
    let parsed = stripped.as_ref().unwrap_or(parsed);
    let ranges = code_ranges(parsed.source(), kind);
    let text = Formatter::new(parsed, &ranges, kind, max_level).run()?;
    check::same_parse(parsed, &parse(&text, kind), kind)?;
    Ok(text)
}

/// `parsed` without the `;`s that end no statement, which the grammar
/// step reports as extra (#698's `no-empty-statements`), parsed again; or
/// `None` if it has none. The grammar step's tree must stay the same.
fn without_extra_semicolons(parsed: &Parsed, kind: SourceKind) -> Result<Option<Parsed>, FmtError> {
    let before = ast::build(parsed);
    let mut extra: Vec<usize> = (before.diagnostics().iter())
        .filter(|d| d.message == Message::ExtraSemicolon)
        .map(|d| d.span.start as usize)
        .collect();
    if extra.is_empty() {
        return Ok(None);
    }
    extra.sort_unstable();
    let unsafe_ = |why: &str| FmtError::Unsafe(why.to_string());
    let source = parsed.source();
    let mut text = String::with_capacity(source.len());
    let mut at = 0;
    for i in extra {
        if source.get(i..i + 1) != Some(";") {
            return Err(unsafe_("an extra `;` isn't one"));
        }
        text.push_str(&source[at..i]);
        at = i + 1;
    }
    text.push_str(&source[at..]);
    let again = parse(&text, kind);
    let trees = |ast: &ast::Ast| {
        let mut out = String::new();
        write_ast_trees(ast, 80, &mut out);
        out
    };
    if trees(&before) != trees(&ast::build(&again)) {
        return Err(unsafe_("removing extra `;`s changes the tree"));
    }
    Ok(Some(again))
}

/// Where the first `\r` not followed by `\n` is, if any. Editors and
/// language clients may count it as a line break, which Temper doesn't,
/// so formatting refuses rather than disagree about lines.
fn lone_carriage_return(source: &str) -> Option<usize> {
    let bytes = source.as_bytes();
    (bytes.iter().enumerate())
        .find(|&(i, &b)| b == b'\r' && bytes.get(i + 1) != Some(&b'\n'))
        .map(|(i, _)| i)
}

/// The first lexing or parsing error, as `line N: what`.
fn first_error(parsed: &Parsed) -> Option<String> {
    let source = parsed.source();
    let line = |offset: u32| source[..offset as usize].matches('\n').count() + 1;
    let mut errors: Vec<(u32, String)> = Vec::new();
    if let Some(t) = parsed.lexed().iter().find(|t| t.error.is_some()) {
        let what = words(&format!("{:?}", t.error.unwrap()));
        errors.push((t.start, what));
    }
    let unclosed = |t: &&Token| {
        let text = &source[t.range()];
        t.kind == TokenKind::Comment
            && t.synthetic.is_none()
            && text.starts_with("/*")
            && (text.len() < 4 || !text.ends_with("*/"))
    };
    if let Some(t) = parsed.lexed().iter().find(unclosed) {
        errors.push((t.start, "a block comment is never closed".to_string()));
    }
    let inserted = |t: &&Token| {
        matches!(
            t.synthetic,
            Some(
                Synthetic::DoubleQuote
                    | Synthetic::SingleQuote
                    | Synthetic::Backtick
                    | Synthetic::Slash
                    | Synthetic::RightCurly
            )
        )
    };
    if let Some(t) = parsed.lexed().iter().find(inserted) {
        let what = if t.synthetic == Some(Synthetic::RightCurly) {
            "a `${` is never closed"
        } else {
            "a string is never closed"
        };
        errors.push((t.start, what.to_string()));
    }
    if let Some(e) = parsed.bracket_errors().first() {
        use crate::balance::BracketErrorKind::*;
        let what = match &e.kind {
            Unclosed { open, line, .. } => format!("`{open}` from line {line} is never closed"),
            Unmatched => "a close bracket matches no open bracket".to_string(),
            UnclosedAngle { .. } => {
                let open = &parsed.source()[e.span.start as usize..e.span.end as usize];
                format!("`{open}` is never closed")
            }
        };
        errors.push((e.span.start, what));
    }
    if let Some(e) = parsed.errors().first() {
        errors.push((e.span.start, e.message()));
    }
    errors.sort();
    errors
        .into_iter()
        .next()
        .map(|(at, what)| format!("line {}: {what}", line(at)))
}

/// `UnmatchedBracket` as `unmatched bracket`.
fn words(camel: &str) -> String {
    let mut out = String::new();
    for c in camel.chars() {
        if c.is_uppercase() && !out.is_empty() {
            out.push(' ');
        }
        out.extend(c.to_lowercase());
    }
    out
}

/// A run of source that's Temper code, with the margin its lines are
/// indented from.
#[derive(Clone, Copy, Debug)]
struct CodeRange {
    start: u32,
    end: u32,
    margin: i32,
    /// The column its first line must stay left of, as it would continue
    /// the list item before it from there (markdown).
    below: Option<i32>,
}

/// Where the code is: all of a `.temper` file, or a `.temper.md` file's
/// Temper code blocks.
fn code_ranges(source: &str, kind: SourceKind) -> Vec<CodeRange> {
    if kind == SourceKind::Standalone {
        return vec![CodeRange {
            start: 0,
            end: source.len() as u32,
            margin: 0,
            below: None,
        }];
    }
    let mut ranges = Vec::new();
    for block in literate::find_blocks(source) {
        if !block.is_temper_code() || !matches!(block.kind, Kind::Code(_)) {
            continue;
        }
        // A fenced block's begin is its fence line; an indented block's,
        // the prefix of its containers (list items), maybe empty.
        let fenced = source[block.begin.clone()]
            .trim_start()
            .starts_with(['`', '~']);
        let (start, margin) = if fenced {
            // Fenced: the code starts on the line after the fence, and is
            // indented as the fence is.
            let fence = &source[block.begin.clone()];
            let indent = &fence[..fence.len() - fence.trim_start_matches([' ', '\t']).len()];
            let margin = columns(indent);
            let next = source[block.begin.end..]
                .find('\n')
                .map_or(source.len(), |i| block.begin.end + i + 1);
            (next, margin)
        } else {
            // Indented: four columns past its containers' (list items').
            (block.begin.start, columns(&source[block.begin.clone()]) + 4)
        };
        ranges.push(CodeRange {
            start: start as u32,
            end: block.end.start as u32,
            margin: margin as i32,
            below: block.item_column.map(|c| c as i32),
        });
    }
    ranges
}

/// How many columns text takes, with markdown's tabs to the next multiple
/// of four.
fn columns(text: &str) -> usize {
    text.chars()
        .fold(0, |n, c| if c == '\t' { n / 4 * 4 + 4 } else { n + 1 })
}
