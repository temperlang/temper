//! Spacing between tokens on a line.

use super::facts::{Role, closes, opens};
use super::formatter::Formatter;
use crate::lex::{SourceKind, Token, TokenKind};
use crate::operator::{Operator, Spacing};

/// Words that get a space before their call's `(`, as a style choice:
/// `if (x)` and `fn (x)`, but `f(x)`. Temper has no keywords: the lexer
/// and parser read these as names, and the frontend's builtins make them
/// control flow, which this crate can't see, so the list is here. A
/// function of the user's with one of these names is spaced the same,
/// but not a method: after a `.`, a word is a member name (`x.if(y)`).
/// (Prefix words the grammar reads as operators, as `return`, are spaced
/// as the operator table says: `return (x)`.)
const SPACED_BEFORE_PAREN: &[&str] = &["if", "while", "for", "when", "catch", "fn"];

/// Whether `a`, `space` and `b` lex as just the tokens `a` and `b`. Space
/// changes only in code, where each token's lexing depends only on its
/// own text, the token before it, and whether `<` follows space (which
/// [`Formatter::space`] keeps), so the pair alone almost always tells, after
/// a value and after an operator both, as `/` divides after a value and
/// starts a regex after an operator (`x /  .y` mustn't become `x /.y`),
/// or only after a value if `a` is `after_value`, as an infix operator
/// is (`a/b` as `a / b`), or a string's closing quote, lexed after its
/// opening one (`"a"is` as `"a" is`). An opening quote is lexed with
/// content and its closer after it, as a word may join them (`nym`
/// before a backtick quotes a name). The check after formatting catches
/// the rest.
fn lexes_alone(a: &str, space: &str, b: &str, after_value: bool, closes_string: bool) -> bool {
    let quoted = format!("{a}x");
    let contexts: &[&str] = match (closes_string, after_value) {
        (true, _) => &[&quoted],
        (_, true) => &["x "],
        _ => &["", "x "],
    };
    // After an opening quote, content and its closer.
    let after = match b {
        "\"" | "'" | "`" => format!("x{b}"),
        _ => String::new(),
    };
    contexts.iter().all(|before| {
        let text = format!("{before}{a}{space}{b}{after}");
        let mut tokens = crate::lex::lex(&text, SourceKind::Standalone)
            .into_iter()
            .filter(|t| {
                t.kind != TokenKind::Space
                    && t.synthetic.is_none()
                    && t.start as usize >= before.len()
            });
        let (Some(x), Some(y)) = (tokens.next(), tokens.next()) else {
            return false;
        };
        if after.is_empty() && tokens.next().is_some() {
            return false;
        }
        // Alone, brackets don't match, so inserted closers don't count.
        x.text(&text) == a && y.text(&text) == b
    })
}

impl Formatter<'_> {
    /// The space between two tokens on a line, or `None` to keep it.
    pub(super) fn space(&self, a: Token, b: Token, gap: &str) -> Option<&'static str> {
        use Role::*;
        use Spacing::*;
        use TokenKind::*;
        if gap.contains(['\n', '\r']) {
            return None;
        }
        // At least one space before a line comment, more kept for
        // alignment.
        if gap.is_empty()
            && b.kind == Comment
            && self.text(b).starts_with("//")
            && !matches!(a.kind, LeftDelimiter | QuotedString | Margin)
            && lexes_alone(self.text(a), " ", self.text(b), false, false)
        {
            return Some(" ");
        }
        if matches!(a.kind, Comment | LeftDelimiter | QuotedString | Margin)
            || matches!(b.kind, Comment | QuotedString | Margin | RightDelimiter)
        {
            return None;
        }
        let (ta, tb) = (self.text(a), self.text(b));
        // Where space stays as written, whether there is any may matter,
        // but never how much, so a run of spaces and tabs becomes one.
        let keep = (gap != " " && !gap.is_empty() && gap.bytes().all(|c| c == b' ' || c == b'\t'))
            .then_some(" ");
        // Whether space comes before `<` decides whether it may be an
        // angle bracket (`List<T>` against `a < b`), so it stays.
        if tb == "<" {
            return keep;
        }
        // Each token's role and spacing.
        let (ra, rb) = (self.role(a), self.role(b));
        let spacing = |t: Token, r: Option<(Role, Operator)>| {
            r.map(|(role, op)| (role, op.spacing(self.text(t))))
        };
        let (sa, sb) = (spacing(a, ra), spacing(b, rb));
        let is = |s: Option<(Role, Spacing)>, role: Role, spacing| s == Some((role, spacing));
        let empty = opens(ta) && closes(tb);
        // Whether `a` is a member's name, after a `.` or `?.`.
        let member = (self.index.checked_sub(2))
            .is_some_and(|i| matches!(self.text(self.tokens[i]), "." | "?."));
        // The first rule that applies decides; `None` keeps the space.
        let rules = [
            // `;;;`, `;;` and a marker's `:`: as written, before `{` too.
            (
                [ra, rb].iter().any(|r| {
                    matches!(
                        r,
                        Some((
                            _,
                            Operator::SemiSemiSemi
                                | Operator::SemiSemi
                                | Operator::SelectivePostColon
                        ))
                    )
                }),
                None,
            ),
            // A tagged string hugs its tag, a word that's no operator:
            // `raw"a"` (but `return "a"`), calling it either way.
            (
                a.kind == Word && ra.is_none() && b.kind == LeftDelimiter,
                Some(""),
            ),
            // `(a)`, `a[i]`, `List<T>`, `${a}`: none inside.
            (is(sa, Open, Tight) || is(sb, Close, Tight), Some("")),
            // `,`, `;` and colons: none before, one after.
            (is(sb, Separator, After) || is(sb, Infix, After), Some("")),
            (is(sa, Separator, After) || is(sa, Infix, After), Some(" ")),
            (is(sa, Infix, Tight) || is(sb, Infix, Tight), Some("")),
            (is(sa, Infix, Spaced) || is(sb, Infix, Spaced), Some(" ")),
            // A prefix word, before punctuation too: `return (x)`, `is (T)`.
            (is(sa, Prefix, Spaced), Some(" ")),
            // Between decorators: `@a @b`, `@D(1) @E`.
            (matches!(rb, Some((Prefix, Operator::At))), Some(" ")),
            // A call's `(` and an index's `[` hug what they call or index,
            // as they call and index with space too: `f(a)(b)`, `x[0][1]`,
            // `List<T>()`, `f { x }(y)`; but `if (` and `fn (`.
            (
                matches!(rb, Some((Open, Operator::Paren | Operator::Square))),
                Some(
                    if tb == "(" && a.kind == Word && SPACED_BEFORE_PAREN.contains(&ta) && !member {
                        " "
                    } else {
                        ""
                    },
                ),
            ),
            // `{ a }`, `f {`, but `{}` as written.
            (
                !empty && (is(sa, Open, Spaced) || is(sb, Open, Spaced) || is(sb, Close, Spaced)),
                Some(" "),
            ),
            // A word after a bracket or postfix operator: `} else`, `) let`.
            (
                b.kind == Word && matches!(sa, Some((Close, Spaced | Tight) | (Postfix, Tight))),
                Some(" "),
            ),
            // `-a`, `x!`.
            (is(sa, Prefix, Tight) || is(sb, Postfix, Tight), Some("")),
        ];
        let Some(want) = rules
            .into_iter()
            .find(|rule| rule.0)
            .and_then(|rule| rule.1)
        else {
            return keep;
        };
        // Never respace tokens so they'd lex differently, as `- -x`.
        let after_value = matches!(ra, Some((Infix, _)));
        let closes_string = a.kind == RightDelimiter;
        if want != gap && !lexes_alone(ta, want, tb, after_value, closes_string) {
            return keep;
        }
        Some(want)
    }
}
