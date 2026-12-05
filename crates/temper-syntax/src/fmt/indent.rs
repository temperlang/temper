//! Indentation: where lines start, the statements they continue, and
//! multi-quoted strings' lines.

use super::UNIT;
use super::comments::{comment_move, starts_comment};
use super::facts::{Role, closes, opens};
use super::formatter::Formatter;
use crate::lex::{Token, TokenKind};
use crate::operator::Operator;

/// A line's indentation as written and as formatted, relative to its
/// code block's margin, and where its first token starts, which tells
/// lines apart.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(super) struct Indent {
    pub(super) actual: i32,
    pub(super) formatted: i32,
    pub(super) first: u32,
}

/// An open bracket: its start, the line its contents indent from, and the
/// line it's on.
#[derive(Clone, Copy, Debug)]
pub(super) struct Open {
    pub(super) start: u32,
    pub(super) base: Indent,
    pub(super) line: Indent,
    /// Whether it's `(`.
    pub(super) paren: bool,
    /// Whether it isn't a curly bracket (`{`, `${`, `\{`), as `(`, `[`,
    /// and a type's `<` are: it holds items, which a `,` ends, not
    /// statements, so a `;` ends one only where its contents start on a
    /// line of their own (a `for (` header written over lines).
    pub(super) round: bool,
    /// Whether its contents start on a line of their own.
    pub(super) contents_own_line: bool,
    /// Whether its contents indent a step past `base`: not past
    /// `max_level` levels.
    pub(super) indents: bool,
}

impl Open {
    /// The indentation of its contents' lines.
    pub(super) fn contents(&self) -> i32 {
        self.base.formatted + UNIT * i32::from(self.indents)
    }
}

impl Formatter<'_> {
    /// Starts a line whose first token is `first`, indented `written`
    /// past its margin (`None` for a line the formatter adds), and
    /// returns its indentation as formatted, or `None` if it stays as
    /// written ([`Self::stays_as_written`]; `below` is that method's).
    pub(super) fn line_start(
        &mut self,
        first: Token,
        written: Option<i32>,
        below: Option<i32>,
    ) -> Option<i32> {
        let actual = written.unwrap_or(0);
        self.line_depth = self.stack.len();
        let mut starts_statement = false;
        self.line_header = None;
        let formatted = if first.kind == TokenKind::QuotedString || self.string_line(first) {
            // Its string's column, one step further for each bracket its
            // `:` lines left open (a `:` line starting with a close
            // bracket closes one, if any is open).
            self.close_strings(self.stack.len() + 1);
            let closes = self.text(first) == ":"
                && self.index + 1 < self.tokens.len()
                && self.closes_bracket(self.index + 1);
            self.strings.last().map_or(actual, |s| {
                let open = self.stack.len().min(self.max_level).saturating_sub(s.1);
                s.0 + UNIT * open.saturating_sub(usize::from(closes)) as i32
            })
        } else if self.closes_bracket(self.index) {
            // Its line continues the bracket's, as `} else {` does.
            self.line_depth = self.line_depth.saturating_sub(1);
            self.stack.last().map_or(0, |o| o.base.formatted)
        } else if let Some((statement, code)) = self.continued_statement(first) {
            // Twice from a header's first line (`extends`, `throws`), to
            // tell it from the body, but not in the header's own brackets
            // (its parameters); twice in parentheses whose contents start
            // on the `(` line, from that line (`if (a ||\n    b) {`), to
            // tell it from what follows; else once from the statement's.
            self.line_header = self.headers.get(&code.start).and_then(|&h| {
                let (line, depth) = self.header_lines[&h]?;
                (depth == self.stack.len()).then_some((line, h))
            });
            let in_parens = self
                .stack
                .last()
                .is_some_and(|o| o.paren && o.line == statement);
            if matches!(self.text(code), ";" | ",")
                && self.role(code).is_some_and(|r| r.0 == Role::Separator)
            {
                // A separator on a line of its own, as after a multi-quoted
                // string, lines up with what it ends, as a close bracket
                // does.
                statement.formatted
            } else if let Some((header, _)) = self.line_header {
                header.formatted + 2 * UNIT
            } else if in_parens {
                statement.formatted + 2 * UNIT
            } else {
                statement.formatted + UNIT
            }
        } else {
            starts_statement = true;
            self.stack.last().map_or(0, Open::contents)
        };
        // Never left of the margin, even under a line kept there.
        let formatted = formatted.max(0);
        let stays = written.is_some() && self.stays_as_written(first, actual, formatted, below);
        let formatted = if stays { actual } else { formatted };
        self.line = Indent {
            actual: written.unwrap_or(formatted),
            formatted,
            first: first.start,
        };
        if starts_statement {
            *self.statements.last_mut().unwrap() = Some(self.line);
        }
        self.line_first = first.start;
        (!stays).then_some(formatted)
    }

    /// Whether a token starts a line of a multi-quoted string's: a margin,
    /// or a comment on a line of its own between its lines (whose space
    /// is otherwise the string's), which lines up with its margins. One
    /// after its last line goes with what follows, as comments do.
    pub(super) fn string_line(&self, token: Token) -> bool {
        let i = self.index;
        match token.kind {
            TokenKind::Margin => true,
            TokenKind::Comment => {
                !self.code_gaps[i]
                    && starts_comment(self.text(token))
                    && i > 0
                    && self.line_starts[i] >= self.tokens[i - 1].end
                    && (self.tokens.get(self.next_code[i]))
                        .is_some_and(|t| t.kind == TokenKind::Margin)
            }
            _ => false,
        }
    }

    /// Forgets the multi-quoted strings opened at `depth` or deeper, which
    /// have ended.
    pub(super) fn close_strings(&mut self, depth: usize) {
        while self.strings.last().is_some_and(|s| s.1 >= depth) {
            self.strings.pop();
        }
    }

    /// Whether a token can't move to or from a line's start: `<`, as space
    /// before it decides whether it may be a bracket, or one starting
    /// like a fence in markdown, which could close its block.
    pub(super) fn stays_put(&self, token: Token) -> bool {
        let rest = &self.source[token.start as usize..];
        self.text(token) == "<"
            || (!self.standalone && (rest.starts_with("```") || rest.starts_with("~~~")))
    }

    /// Whether a line starting with `first`, indented `actual` past its
    /// margin as written and `formatted` by the rules, stays as
    /// written: in a `// fmt: off` region; left of its margin (markdown,
    /// where fenced code may be less indented than its fence); indented
    /// with tabs in markdown (which counts them to the next multiple of
    /// four); starting like a fence in markdown, which moving could make
    /// close its block; starting with `<`, as space before it decides
    /// whether it may be a bracket; an indented code block's first line,
    /// after a list item, if formatting would take it to `below`, where it
    /// would continue the item; or a multi-line block comment whose lines
    /// can't all move ([`comment_move`]).
    fn stays_as_written(
        &self,
        first: Token,
        actual: i32,
        formatted: i32,
        below: Option<i32>,
    ) -> bool {
        let indent = &self.source[self.line_starts[self.index] as usize..first.start as usize];
        let text = self.text(first);
        let margin = self.range_of(first.start).map_or(0, |r| r.margin);
        self.kept[self.index]
            || actual < 0
            || (!self.standalone && indent.contains('\t'))
            || self.stays_put(first)
            || below.is_some_and(|b| formatted >= b)
            || (first.kind == TokenKind::Comment
                && text.contains('\n')
                && comment_move(text, indent, formatted - actual, margin, !self.standalone)
                    .is_none())
    }

    /// The statement a line starting with `first` continues, if the code
    /// before it didn't end one, or it starts with an infix operator like
    /// `.` or `&&`; and the line's first code token (after comments). A `;`
    /// ends one in parentheses too if their contents start on a line of
    /// their own (`for (\n  a;\n  b;`), not in `for (a;\n  b;`.
    fn continued_statement(&self, first: Token) -> Option<(Indent, Token)> {
        let previous = self.previous?;
        // A comment line goes with the code after it: it continues the
        // statement if that does, but not before a close bracket or the
        // end.
        let first = if first.kind == TokenKind::Comment {
            let next = Some(self.next_code[self.index]).filter(|&i| i < self.tokens.len());
            match next {
                Some(i) if !self.closes_bracket(i) => self.tokens[i],
                _ => return None,
            }
        } else {
            first
        };
        let statement = (*self.statements.last().unwrap()).map(|s| (s, first));
        if self.is_operator(first) && self.role(first).is_some_and(|r| r.0 == Role::Infix) {
            return statement;
        }
        if self.juxtaposed.contains(&first.start) {
            return None;
        }
        // The first line in brackets starts a statement.
        if self.stack.last().is_some_and(|o| o.start == previous.start) {
            return None;
        }
        let text = self.text(previous);
        // A label's `:` too: the statement it labels is next.
        let label = self
            .role(previous)
            .is_some_and(|r| r.1 == Operator::LowColon);
        // A comma between supertypes (`extends A,\n B`) continues the
        // header, and one between a `when` arm's alternatives the arm.
        let supertypes = self
            .role(previous)
            .is_some_and(|r| r.1 == Operator::ExtendsComma)
            || self.arm_commas.alternatives.contains(&previous.start);
        let ends = match self.stack.last() {
            Some(o) if o.round => text == "," || (text == ";" && o.contents_own_line),
            _ => label || matches!(text, ";" | "{" | "}" | "=>") || (text == "," && !supertypes),
        };
        if ends {
            return None;
        }
        statement
    }

    /// Whether a code token is an operator or punctuation other than a
    /// bracket, like `=`, `&&`, `.`, `->` or `,`, or a word operator in
    /// an expression, like `orelse`, `is` or `as`: a line starting with
    /// an infix one continues the statement. Comments never count.
    fn is_operator(&self, token: Token) -> bool {
        use Operator::*;
        let text = self.text(token);
        if token.kind == TokenKind::Word {
            return self.role(token).is_some_and(|r| {
                r.0 == Role::Infix && matches!(r.1, OrElse | In | Instanceof | Is | As)
            });
        }
        token.kind == TokenKind::Punctuation
            && !opens(text)
            && !closes(text)
            && !self
                .role(token)
                .is_some_and(|r| r.1 == Operator::Angle && matches!(r.0, Role::Open | Role::Close))
    }
}
