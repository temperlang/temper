//! The formatter's state and its main pass, which writes each token
//! after the space it wants.

use super::comments::{blank, comment_move, doc_lines, fmt_marker, push_trimmed, starts_comment};
use super::facts::{Role, closes, first_tokens, headers, juxtaposed, opens, roles};
use super::indent::{Indent, Open};
use super::lists::{Layout, List, Place};
use super::{CodeRange, FmtError, UNIT, columns};
use crate::lex::{SourceKind, Token, TokenKind};
use crate::operator::Operator;
use crate::parse::Parsed;
use std::collections::{HashMap, HashSet};

/// The tokens to lay out (not space or synthetic tokens), and for each,
/// whether the space before it is code's, which the formatter may change,
/// or a string's (including a `\u{...}` escape's), which it keeps, and
/// whether it's in a string (as in a `${...}` hole).
pub(super) fn code_gaps(source: &str, lexed: &[Token]) -> (Vec<Token>, Vec<bool>, Vec<bool>) {
    #[derive(PartialEq)]
    enum Frame {
        Code,
        String,
        Escape,
    }
    let mut frames = vec![Frame::Code];
    // How many of them are strings, so asking takes no scan of deep ones.
    let mut strings = 0;
    let (mut tokens, mut gaps, mut in_string) = (Vec::new(), Vec::new(), Vec::new());
    for &t in lexed.iter().filter(|t| t.kind != TokenKind::Space) {
        if t.synthetic.is_none() {
            tokens.push(t);
            gaps.push(frames.last() == Some(&Frame::Code));
            in_string.push(strings > 0);
        }
        let text = t.text(source);
        match t.kind {
            TokenKind::LeftDelimiter => {
                frames.push(Frame::String);
                strings += 1;
            }
            TokenKind::RightDelimiter => {
                while let Some(frame) = frames.pop() {
                    if frame == Frame::String {
                        strings -= 1;
                        break;
                    }
                    if frames.is_empty() {
                        break;
                    }
                }
                if frames.is_empty() {
                    frames.push(Frame::Code);
                }
            }
            // In a string, only holes and escapes open; code in a
            // multi-quoted string's `:` lines counts as the string's.
            TokenKind::Punctuation if text == "\\u{" => frames.push(Frame::Escape),
            TokenKind::Punctuation if text == "${" => frames.push(Frame::Code),
            _ if frames.last() == Some(&Frame::String) => {}
            TokenKind::Punctuation if opens(&text) => frames.push(Frame::Code),
            TokenKind::Punctuation if closes(&text) && frames.len() > 1 => {
                frames.pop();
            }
            _ => {}
        }
    }
    (tokens, gaps, in_string)
}

pub(super) struct Formatter<'a> {
    pub(super) source: &'a str,
    /// The source's tokens but space and synthetic ones, and for each,
    /// whether the space before it is in code rather than in a string.
    pub(super) tokens: Vec<Token>,
    pub(super) code_gaps: Vec<bool>,
    /// Whether a string's closer was inserted at the end.
    pub(super) open_at_end: bool,
    pub(super) roles: HashMap<u32, (Role, Operator)>,
    /// Where statements without a `;` before them start.
    pub(super) juxtaposed: HashSet<u32>,
    /// Where headers' tokens start, with their header's first token.
    pub(super) headers: HashMap<u32, u32>,
    /// Where each header's body's `{` starts, by the header's first token.
    pub(super) bodies: HashMap<u32, u32>,
    /// Headers' first lines and bracket depths, by their first tokens,
    /// once written.
    pub(super) header_lines: HashMap<u32, Option<(Indent, usize)>>,
    pub(super) ranges: &'a [CodeRange],
    pub(super) standalone: bool,
    pub(super) out: String,
    pub(super) stack: Vec<Open>,
    /// The deepest bracket level that indents, `MAX_LEVEL` but in tests.
    pub(super) max_level: usize,
    /// The line that started the statement at each bracket depth, if any.
    pub(super) statements: Vec<Option<Indent>>,
    /// The last code token so far.
    pub(super) previous: Option<Token>,
    pub(super) line: Indent,
    /// Where the current line's first token starts.
    pub(super) line_first: u32,
    /// The bracket depth at the current line's start.
    pub(super) line_depth: usize,
    /// For each multi-quoted string that may be open, innermost last, the
    /// column its content lines align to (under its quotes if they start
    /// their line, else one step past it) and the bracket depth it opens
    /// at, where its lines are, or deeper in a template: one at
    /// that depth or deeper has ended by the time another string opens
    /// there, or a line of one less deep starts (outside the `${ }` holding
    /// it).
    pub(super) strings: Vec<(i32, usize)>,
    /// The source's line break, for lines the formatter adds.
    pub(super) newline: &'static str,
    /// The current token's index in `tokens`.
    pub(super) index: usize,
    /// The first line of the header the current line continues, as an
    /// `extends` line does a class's, and where the header's first token
    /// starts.
    pub(super) line_header: Option<(Indent, u32)>,
    // Lists and their layouts, planned by `plan`.
    pub(super) lists: Vec<List>,
    pub(super) layouts: Vec<Layout>,
    /// For the gap before each token, the list that may break there.
    pub(super) places: Vec<Option<(usize, Place)>>,
    /// For the gap before each token, whether a statement starting there
    /// must start its line, planned by `plan`.
    pub(super) splits: Vec<bool>,
    /// For each token, whether it's in a `// fmt: off` region, where it and
    /// the space before it stay as written, and whether it ends one.
    pub(super) kept: Vec<bool>,
    pub(super) region_ends: Vec<bool>,
    /// For each token, where its line starts, found in one pass, as
    /// scanning back for each token would take quadratic time on a long
    /// line.
    pub(super) line_starts: Vec<u32>,
    /// For each token, the index of the first token from it on that isn't
    /// a comment (or the end).
    pub(super) next_code: Vec<usize>,
}

/// The line break a gap's line breaks are written with.
fn newline_of(gap: &str) -> &'static str {
    if gap.contains("\r\n") { "\r\n" } else { "\n" }
}

impl<'a> Formatter<'a> {
    pub(super) fn new(
        parsed: &'a Parsed,
        ranges: &'a [CodeRange],
        kind: SourceKind,
        max_level: usize,
    ) -> Self {
        let (tokens, code_gaps, in_string) = code_gaps(parsed.source(), parsed.lexed());
        let source = parsed.source();
        let mut line_starts = Vec::with_capacity(tokens.len());
        let (mut at, mut line) = (0, 0);
        for t in &tokens {
            let start = t.start as usize;
            if let Some(i) = source[at..start].rfind('\n') {
                line = at + i + 1;
            }
            at = start;
            line_starts.push(line as u32);
        }
        let mut next_code = vec![tokens.len(); tokens.len() + 1];
        for i in (0..tokens.len()).rev() {
            next_code[i] = if tokens[i].kind == TokenKind::Comment {
                next_code[i + 1]
            } else {
                i
            };
        }
        let mut formatter = Formatter {
            source: parsed.source(),
            tokens,
            code_gaps,
            open_at_end: parsed.lexed().iter().any(|t| {
                t.kind == TokenKind::RightDelimiter
                    && t.synthetic.is_some()
                    && t.start as usize == parsed.source().len()
            }),
            roles: roles(parsed),
            juxtaposed: HashSet::new(),
            headers: HashMap::new(),
            bodies: HashMap::new(),
            header_lines: HashMap::new(),
            ranges,
            standalone: kind == SourceKind::Standalone,
            out: String::with_capacity(parsed.source().len() + 64),
            stack: Vec::new(),
            max_level,
            statements: vec![None],
            previous: None,
            line: Indent::default(),
            line_first: u32::MAX,
            line_depth: 0,
            strings: Vec::new(),
            newline: if parsed.source().contains("\r\n") {
                "\r\n"
            } else {
                "\n"
            },
            index: 0,
            line_header: None,
            lists: Vec::new(),
            layouts: Vec::new(),
            places: Vec::new(),
            splits: Vec::new(),
            kept: Vec::new(),
            region_ends: Vec::new(),
            line_starts,
            next_code,
        };
        (formatter.kept, formatter.region_ends) = formatter.off_regions();
        let firsts = first_tokens(parsed);
        formatter.juxtaposed = juxtaposed(parsed, &firsts);
        (formatter.headers, formatter.bodies) = headers(parsed, &firsts, &formatter.tokens);
        formatter.header_lines = formatter.headers.values().map(|&h| (h, None)).collect();
        formatter.plan(parsed, &in_string);
        formatter
    }

    /// Which tokens are in `// fmt: off` regions: from the line after a
    /// `// fmt: off` on a line of its own to a `// fmt: on` on a line of its
    /// own or the end of the brackets around it, whichever is first, or
    /// else to the end of its code block (in markdown) or of the file; and which tokens end one
    /// in its code block (`// fmt: on` or a close bracket), maybe one
    /// with no tokens, whose lines up to theirs stay as written too.
    fn off_regions(&self) -> (Vec<bool>, Vec<bool>) {
        let mut kept = vec![false; self.tokens.len()];
        let mut ends = vec![false; self.tokens.len()];
        // The bracket depth and code block of the `// fmt: off`.
        let mut off: Option<(usize, u32)> = None;
        let mut depth = 0;
        for (i, &t) in self.tokens.iter().enumerate() {
            let text = self.text(t);
            let range = self.range_of(t.start).map(|r| r.start);
            let line_start = self.line_starts[i] as usize;
            let own_line = (self.source[line_start..t.start as usize].bytes())
                .all(|b| b == b' ' || b == b'\t');
            let marker = (t.kind == TokenKind::Comment && own_line && range.is_some())
                .then(|| fmt_marker(text))
                .flatten();
            let closer = t.kind == TokenKind::Punctuation && closes(text);
            if let Some((d, block)) = off {
                if range != Some(block) || marker == Some(false) || (closer && depth == d) {
                    off = None;
                    ends[i] = range == Some(block);
                } else {
                    kept[i] = true;
                }
            }
            if t.kind == TokenKind::Punctuation && opens(text) {
                depth += 1;
            } else if closer {
                depth = depth.saturating_sub(1);
            }
            if off.is_none() && marker == Some(true) {
                off = range.map(|block| (depth, block));
            }
        }
        (kept, ends)
    }

    pub(super) fn run(mut self) -> Result<String, FmtError> {
        let source = self.source;
        if self.tokens.is_empty() {
            // Only space: a `.temper` file is empty, as one with code has
            // no blank lines at its start or end.
            let space = source.trim_matches([' ', '\t', '\r', '\n']).is_empty();
            return Ok(if self.standalone && space {
                String::new()
            } else {
                source.to_string()
            });
        }
        // A copy, as other methods read `self.tokens` too.
        let tokens = self.tokens.clone();
        let mut end = 0;
        for (i, &token) in tokens.iter().enumerate() {
            self.index = i;
            let previous = i.checked_sub(1).map(|p| tokens[p]);
            let wanted = self.wanted_break();
            if self.kept[i] {
                self.kept_gap(end, token);
            } else if self.region_ends[i] {
                // Lines in a region stay as written up to the line ending it.
                let line_start = self.line_starts[i].max(end);
                self.out
                    .push_str(&source[end as usize..line_start as usize]);
                self.gap(previous, line_start, token, wanted);
            } else if self.code_gaps[i] || self.string_line(token) {
                self.gap(previous, end, token, wanted);
            } else if previous.is_some_and(|p| p.kind == TokenKind::Margin && self.text(p) == ":")
                && !source[end as usize..token.start as usize].contains('\n')
            {
                // A `:` margin's line is code: none after the margin. (The
                // margin is one character, and code after it lexes alone.)
            } else {
                self.out
                    .push_str(&source[end as usize..token.start as usize]);
            }
            self.token(token);
            end = token.end;
        }
        let rest = &source[end as usize..];
        // A line break after a string left open at the end would be its.
        let in_string = self.open_at_end
            || tokens.last().is_some_and(|t| {
                use TokenKind::*;
                matches!(
                    t.kind,
                    QuotedString | Margin | LeftDelimiter | RightDelimiter
                )
            });
        if self.standalone && !in_string {
            // A `// fmt: off` region's last line as written, trailing space
            // too; then one line break at the end, the file's own.
            if self.kept[tokens.len() - 1] {
                self.out
                    .push_str(&rest[..rest.find(['\r', '\n']).unwrap_or(rest.len())]);
            }
            self.out.push_str(self.newline);
        } else if !in_string
            && self.is_code(tokens[tokens.len() - 1])
            && !self.kept[tokens.len() - 1]
        {
            // A code block left open at the end of a literate file.
            self.code_end(rest);
        } else {
            self.out.push_str(rest);
        }
        Ok(self.out)
    }

    /// Writes the space before a token in a `// fmt: off` region as written,
    /// starting its line as written if it starts one.
    fn kept_gap(&mut self, start: u32, next: Token) {
        let source = self.source;
        self.out
            .push_str(&source[start as usize..next.start as usize]);
        let line_start = self.line_starts[self.index] as usize;
        let indent = &source[line_start..next.start as usize];
        if line_start as u32 >= start && indent.bytes().all(|b| b == b' ' || b == b'\t') {
            let margin = self.range_of(next.start).map_or(0, |r| r.margin);
            let actual = columns(indent) as i32 - margin;
            self.line_start(next, Some(actual), None);
        }
    }

    /// Writes the space after a code block's last token, up to its closing
    /// fence or the file's end: no trailing space, and at most one blank
    /// line.
    fn code_end(&mut self, gap: &str) {
        let Some(last) = gap.rfind('\n') else {
            self.out.push_str(gap);
            return;
        };
        let breaks = gap[..last].matches('\n').count() + 1;
        for _ in 0..breaks.min(2) {
            self.out.push_str(newline_of(gap));
        }
        self.out.push_str(&gap[last + 1..]);
    }

    pub(super) fn range_of(&self, offset: u32) -> Option<CodeRange> {
        let i = self.ranges.partition_point(|r| r.end <= offset);
        self.ranges
            .get(i)
            .filter(|r| r.start <= offset && offset < r.end)
            .copied()
    }

    fn is_code(&self, token: Token) -> bool {
        self.range_of(token.start).is_some()
    }

    /// Writes the space between `previous` (ending at `start`) and `next`:
    /// a line break if `wanted` is true, none if false, else as written.
    fn gap(&mut self, previous: Option<Token>, start: u32, next: Token, wanted: Option<bool>) {
        let source = self.source;
        let gap = &source[start as usize..next.start as usize];
        let Some(range) = self.range_of(next.start) else {
            // Code ending, before prose (a closing fence).
            let kept = self.index > 0 && self.kept[self.index - 1];
            if previous.is_some_and(|p| self.is_code(p)) && !kept {
                self.code_end(gap);
            } else {
                self.out.push_str(gap);
            }
            return;
        };
        match wanted {
            // A list's line joined.
            Some(false) if gap.contains('\n') => {
                let space = previous.and_then(|p| self.space(p, next, " "));
                self.out.push_str(space.unwrap_or(" "));
                return;
            }
            // A list's line broken where it wasn't.
            Some(true) if !gap.contains('\n') => {
                self.out.push_str(self.newline);
                let formatted = self.line_start(next, None, None).unwrap_or(0);
                for _ in 0..range.margin + formatted {
                    self.out.push(' ');
                }
                return;
            }
            _ => {}
        }
        let both_code =
            previous.is_none_or(|p| self.range_of(p.start).is_some()) && start >= range.start;
        let line_start = self.line_starts[self.index];
        // Only space before it on its line, and not a string's content;
        // prose before it may end with a list item's prefix of spaces.
        let indent = &source[line_start as usize..next.start as usize];
        let starts_line =
            (line_start >= start || !both_code) && indent.bytes().all(|b| b == b' ' || b == b'\t');
        // What of the indentation was written with the token before.
        let written = start.saturating_sub(line_start) as i32;
        if !starts_line {
            if both_code && next.kind != TokenKind::Margin {
                let space = previous.and_then(|p| self.space(p, next, gap));
                self.out.push_str(space.unwrap_or(gap));
            } else {
                self.out.push_str(gap);
            }
            return;
        }
        // A new line: the line breaks before it, then its indentation.
        let actual = (next.start - line_start) as i32 - range.margin;
        let breaks_end = line_start.max(start) as usize;
        if both_code && previous.is_some() {
            let breaks = gap[..breaks_end - start as usize].matches('\n').count();
            // Blank lines are the author's; a run counts as one.
            let blank = breaks.saturating_sub(1).min(1);
            let newline = newline_of(gap);
            // No break here when the previous token, a string's content,
            // ends with the line's.
            for _ in 0..(blank + 1) * usize::from(breaks > 0) {
                self.out.push_str(newline);
            }
        } else if both_code && self.standalone {
            // The file's start: no blank lines.
        } else if start < range.start && range.start as usize <= breaks_end {
            // A code block's start, after prose: at most one blank line.
            self.out
                .push_str(&source[start as usize..range.start as usize]);
            let blank = &source[range.start as usize..breaks_end];
            if blank.contains('\n') {
                self.out.push_str(newline_of(blank));
            }
        } else {
            self.out.push_str(&source[start as usize..breaks_end]);
        }
        // An indented code block's first line, right after a list item,
        // stays left of where it would continue the item.
        let below = (line_start == range.start)
            .then_some(range.below)
            .flatten()
            .map(|c| c - range.margin);
        match self.line_start(next, Some(actual), below) {
            Some(formatted) => {
                for _ in 0..range.margin + formatted - written {
                    self.out.push(' ');
                }
            }
            None => self.out.push_str(&indent[written as usize..]),
        }
    }

    /// Writes a token, moving a multi-line block comment's later lines with
    /// its first, and tracks brackets and statements.
    fn token(&mut self, token: Token) {
        let text = self.text(token);
        let kept = self.kept[self.index];
        if token.kind == TokenKind::Comment && text.contains('\n') && self.is_code(token) {
            if kept {
                self.out.push_str(text);
                return;
            }
            // Its lines without trailing space, unless prose.
            let trim = starts_comment(text);
            let put = |out: &mut String, line: &str| match trim {
                true => push_trimmed(out, line),
                false => out.push_str(line),
            };
            let doc = doc_lines(text).filter(|_| trim);
            let mut lines = text.split('\n');
            if let Some(doc) = doc {
                // Its gutter one column past its `/`, as written before it,
                // tabs before it on its line kept for their width.
                let before = &self.out[self.out.rfind('\n').map_or(0, |i| i + 1)..];
                let pad: String = (before.chars())
                    .map(|c| if c == '\t' { '\t' } else { ' ' })
                    .chain([' '])
                    .collect();
                put(&mut self.out, lines.next().unwrap());
                let last = doc.len() - 1;
                for (i, line) in doc.into_iter().enumerate() {
                    self.out.push('\n');
                    self.out.push_str(&pad);
                    match line.text {
                        "" if !line.starred && i == last => {}
                        "" => self.out.push('*'),
                        text => {
                            self.out.push_str(if line.starred { "*" } else { "* " });
                            self.out.push_str(text);
                        }
                    }
                    self.out.push_str(if i == last { "*/" } else { line.cr });
                }
                return;
            }
            // Its own move, from its column as written to its column now,
            // which all its lines make by swapping the indentation they
            // share with what's before it ([`comment_move`]), as space but
            // for tabs.
            let before = &self.out[self.out.rfind('\n').map_or(0, |i| i + 1)..];
            let from: String = self.source
                [self.line_starts[self.index] as usize..token.start as usize]
                .chars()
                .map(|c| if c == '\t' { '\t' } else { ' ' })
                .collect();
            let shift = before.chars().count() as i32 - from.chars().count() as i32;
            put(&mut self.out, lines.next().unwrap());
            let margin = self.range_of(token.start).map_or(0, |r| r.margin);
            let shared = comment_move(text, &from, shift, margin, !self.standalone);
            for line in lines {
                self.out.push('\n');
                match shared {
                    Some(shared) if shift != 0 && !blank(line) => {
                        let width = (shared as i32 + shift) as usize;
                        self.out.extend(std::iter::repeat_n(' ', width));
                        put(&mut self.out, &line[shared..]);
                    }
                    _ => put(&mut self.out, line),
                }
            }
            return;
        }
        if token.kind == TokenKind::Comment && self.is_code(token) && starts_comment(text) && !kept
        {
            push_trimmed(&mut self.out, text);
            return;
        }
        self.out.push_str(text);
        if !self.is_code(token) || token.kind == TokenKind::Comment {
            return;
        }
        if let Some(header) = self.header_lines.get_mut(&token.start) {
            *header = Some((self.line, self.stack.len()));
        }
        match token.kind {
            _ if self.opens_bracket(self.index) => {
                // From its own line if that started at this depth, but a
                // body's `{` on a header's continuation line from the
                // header's first line; else from the line that started its
                // statement here.
                let base = if self.line_depth != self.stack.len() {
                    self.statements.last().unwrap().unwrap_or(self.line)
                } else {
                    match self.line_header {
                        Some((header, h)) if self.bodies[&h] == token.start => header,
                        _ => self.line,
                    }
                };
                // A line break before its first code token, as written.
                let next = self.tokens.get(self.next_code[self.index + 1]);
                let contents = next.map_or(self.source.len(), |t| t.start as usize);
                let contents_own_line = self.source[token.end as usize..contents].contains('\n');
                let mut open = Open {
                    start: token.start,
                    base,
                    line: self.line,
                    paren: text.ends_with('('),
                    round: !text.ends_with('{'),
                    contents_own_line,
                    indents: true,
                };
                let mut statement = self.line;
                if self.stack.len() >= self.max_level {
                    // Past the cap, indented as the bracket around it,
                    // its contents no further, and continuing from the
                    // statement around it, so lines don't step right
                    // level by level.
                    let around = self.stack.last().unwrap();
                    open.base.formatted = around.contents();
                    open.indents = false;
                    statement = self.statements.last().unwrap().unwrap_or(self.line);
                }
                self.stack.push(open);
                self.statements.push(Some(statement));
            }
            _ if self.closes_bracket(self.index) => {
                if self.stack.pop().is_some() {
                    self.statements.pop();
                }
            }
            TokenKind::LeftDelimiter if text.starts_with("\"\"\"") => {
                // Under the quotes if they start their line (after a tag
                // like `q`); else one step past the line.
                let before = &self.out[self.out.rfind('\n').map_or(0, |i| i + 1)..];
                let tag = before[..before.len() - text.len()].trim_start_matches([' ', '\t']);
                let own_line = tag.chars().all(|c| c.is_alphanumeric() || c == '_');
                let column = self.line.formatted + if own_line { 0 } else { UNIT };
                self.close_strings(self.stack.len());
                self.strings.push((column, self.stack.len()));
            }
            _ => {}
        }
        if !matches!(token.kind, TokenKind::Margin | TokenKind::QuotedString) {
            self.previous = Some(token);
        }
    }

    /// Whether the token at `index` opens a bracket for indentation: `(`,
    /// `[`, `{` (`${` and `\u{` too), or the `<` of type arguments or
    /// parameters (other `<`s may be less-than).
    fn opens_bracket(&self, index: usize) -> bool {
        let token = self.tokens[index];
        (token.kind == TokenKind::Punctuation && opens(self.text(token)))
            || self.angle(index, Role::Open)
    }

    /// Whether the token at `index` closes a bracket for indentation, as
    /// [`Self::opens_bracket`] opens one.
    pub(super) fn closes_bracket(&self, index: usize) -> bool {
        let token = self.tokens[index];
        (token.kind == TokenKind::Punctuation && closes(self.text(token)))
            || self.angle(index, Role::Close)
    }

    /// Whether the token at `index` is the `<` (`Role::Open`) or `>`
    /// (`Role::Close`) of type arguments or parameters.
    fn angle(&self, index: usize, role: Role) -> bool {
        self.tokens.get(index).is_some_and(|&t| {
            self.role(t) == Some((role, Operator::Angle)) && matches!(self.text(t), "<" | ">")
        })
    }

    pub(super) fn text(&self, token: Token) -> &'a str {
        &self.source[token.range()]
    }

    pub(super) fn role(&self, token: Token) -> Option<(Role, Operator)> {
        self.roles.get(&token.start).copied()
    }
}
