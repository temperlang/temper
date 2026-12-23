//! Text forms of parse trees and the grammar step's trees: a readable one
//! for tests, and a line-based one, exact about positions, that tests
//! compare runs with and the `parse-tree` and `ast-tree` tools print.

use crate::ast::{Ast, Level, Value};
use crate::lex::escape_into;
use crate::module::Json;
use crate::names::NameId;
use crate::parse::Parsed;
use crate::tree::{NodeId, NodeKind};
use std::fmt::Write;

/// The node to print for a tree: the root's only child if it's an operator,
/// as Kotlin Temper's parser returns, else the root.
fn top(parsed: &Parsed) -> NodeId {
    match parsed.tree().children(parsed.root()) {
        [only] if parsed.tree().op(*only).is_some() => *only,
        _ => parsed.root(),
    }
}

/// Appends the tree as lines, one per node in pre-order, then errors and
/// comments, fields separated by tabs:
///
/// ```text
/// N  depth  operator
/// T  depth  token type  start  end  flags  text
/// E  template  values...  start  end
/// C  comment type  start  end
/// ```
///
/// Offsets are UTF-8 byte offsets with exclusive ends. Flags are `s` for a
/// synthetic token or `-`. Text is escaped as in `lex::write_token_lines`.
/// Node spans aren't printed: they're checked through error positions.
pub fn write_tree_lines(parsed: &Parsed, out: &mut String) {
    let mut stack = vec![(top(parsed), 0)];
    while let Some((id, depth)) = stack.pop() {
        match parsed.tree().kind(id) {
            NodeKind::Op(op) => {
                let _ = writeln!(out, "N\t{depth}\t{op:?}");
                for &child in parsed.tree().children(id).iter().rev() {
                    stack.push((child, depth + 1));
                }
            }
            NodeKind::Token => {
                let token = parsed.token(id).unwrap();
                let flags = if token.synthetic { "s" } else { "-" };
                let _ = write!(
                    out,
                    "T\t{depth}\t{:?}\t{}\t{}\t{flags}\t",
                    token.kind, token.start, token.end
                );
                escape_into(parsed.token_text(token), out);
                out.push('\n');
            }
            _ => {}
        }
    }
    for e in parsed.errors() {
        let _ = writeln!(
            out,
            "E\t{:?}\t{:?}\t{}\t{}\t{}\t{}",
            e.kind, e.op, e.bound, e.operands, e.span.start, e.span.end
        );
    }
    for e in parsed.bracket_errors() {
        let _ = writeln!(out, "B\t{:?}\t{}\t{}", e.kind, e.span.start, e.span.end);
    }
    for c in parsed.comments() {
        let _ = writeln!(out, "C\t{:?}\t{}\t{}", c.kind, c.start, c.end);
    }
}

/// Appends the tree as nested lists: `(Op child ...)` for operators,
/// `[a b]` for several value tokens, tokens bare or quoted if they contain
/// space, brackets or quotes. Lists that don't fit in `width` columns are
/// broken over lines. Then errors and comments, one per line, each at
/// its [quoted span](quote_span).
pub fn write_tree(parsed: &Parsed, width: usize, out: &mut String) {
    write_node(parsed, top(parsed), 0, width, out);
    out.push('\n');
    let quote = |start: u32, end: u32| quote_span(parsed.source(), start as usize, end as usize);
    for e in parsed.errors() {
        let _ = writeln!(
            out,
            "error {}: {}",
            quote(e.span.start, e.span.end),
            e.message()
        );
    }
    for e in parsed.bracket_errors() {
        let _ = writeln!(
            out,
            "bracket {}: {:?}",
            quote(e.span.start, e.span.end),
            e.kind
        );
    }
    for c in parsed.comments() {
        let _ = writeln!(out, "comment {:?} {}", c.kind, quote(c.start, c.end));
    }
}

/// Longer quoted text keeps only its ends.
const QUOTE_MAX: usize = 40;
const QUOTE_HEAD: usize = 24;
const QUOTE_TAIL: usize = 12;

/// A span of `source` as tests show it, so expectations don't shift when
/// unrelated code above changes: its text in backticks, escaped to one
/// line as tokens are, with `` \` `` for a backtick; more than 40
/// characters keep their first 24 and last 12 around `…`. If the text
/// occurs more than once in the source, `#n` says which, from 1,
/// counting overlapping occurrences, but only those that cut words as
/// the span does: whole words where it starts and ends at word edges, so
/// adding `max` above doesn't renumber `` `x` ``. An empty span is `before` the text that follows
/// it, to the end of the first line with more than a line break, or
/// `at end`.
pub fn quote_span(source: &str, start: usize, end: usize) -> String {
    let (prefix, start, end) = match start < end {
        true => ("", start, end),
        false if start == source.len() => return "at end".to_string(),
        false => {
            let rest = &source[start..];
            let text = rest.len() - rest.trim_start_matches(['\n', '\r']).len();
            let line = rest[text..].find('\n').map_or(rest.len(), |i| text + i);
            ("before ", start, start + line)
        }
    };
    let text = &source[start..end];
    let mut out = format!("{prefix}`");
    let chars = text.chars().count();
    if chars <= QUOTE_MAX {
        escape_quoted(text, &mut out);
    } else {
        let head = text.char_indices().nth(QUOTE_HEAD).unwrap().0;
        let tail = text.char_indices().nth(chars - QUOTE_TAIL).unwrap().0;
        escape_quoted(&text[..head], &mut out);
        out.push('…');
        escape_quoted(&text[tail..], &mut out);
    }
    out.push('`');
    let (mut count, mut nth) = (0, 0);
    let cut = |at: usize| joins(source, at) * 2 + joins(source, at + text.len());
    let mut from = 0;
    while let Some(i) = source[from..].find(text) {
        let at = from + i;
        if cut(at) == cut(start) {
            count += 1;
            if at == start {
                nth = count;
            }
        }
        from = at + text.chars().next().unwrap().len_utf8();
    }
    if count > 1 {
        let _ = write!(out, "#{nth}");
    }
    out
}

/// Whether `source` has word characters on both sides of `at`, so a
/// span there cuts a word: 1 if so, else 0.
fn joins(source: &str, at: usize) -> u8 {
    let word = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '_');
    (word(source[..at].chars().next_back()) && word(source[at..].chars().next())) as u8
}

fn escape_quoted(text: &str, out: &mut String) {
    let mut escaped = String::new();
    escape_into(text, &mut escaped);
    out.push_str(&escaped.replace('`', "\\`"));
}

fn write_node(parsed: &Parsed, id: NodeId, indent: usize, width: usize, out: &mut String) {
    let flat = flat(parsed, id);
    let children = parsed.tree().children(id);
    if indent + flat.len() <= width || children.is_empty() {
        out.push_str(&flat);
        return;
    }
    let (open, close) = brackets(parsed, id);
    out.push_str(&open);
    for &child in children {
        out.push('\n');
        out.push_str(&" ".repeat(indent + 2));
        write_node(parsed, child, indent + 2, width, out);
    }
    out.push_str(close);
}

fn brackets(parsed: &Parsed, id: NodeId) -> (String, &'static str) {
    match parsed.tree().op(id) {
        Some(crate::operator::Operator::Leaf) => ("[".to_string(), "]"),
        Some(op) => (format!("({op:?}"), ")"),
        None => (String::new(), ""),
    }
}

fn flat(parsed: &Parsed, id: NodeId) -> String {
    let mut out = String::new();
    write_flat(parsed, id, &mut out);
    out
}

fn write_flat(parsed: &Parsed, id: NodeId, out: &mut String) {
    let children = parsed.tree().children(id);
    match parsed.tree().op(id) {
        None => write_token(parsed.token_text(parsed.token(id).unwrap()), out),
        Some(crate::operator::Operator::Leaf) if children.len() == 1 => {
            write_flat(parsed, children[0], out)
        }
        Some(_) => {
            let (open, close) = brackets(parsed, id);
            out.push_str(&open);
            for (i, &child) in children.iter().enumerate() {
                if i > 0 || !open.ends_with('[') {
                    out.push(' ');
                }
                write_flat(parsed, child, out);
            }
            out.push_str(close);
        }
    }
}

fn write_token(text: &str, out: &mut String) {
    let bare = !text.is_empty()
        && !text
            .chars()
            .any(|c| c.is_whitespace() || c.is_control() || "()[]\"\\".contains(c));
    if bare {
        out.push_str(text);
    } else {
        write_quoted(text, out);
    }
}

/// Appends the grammar step's tree as lines, one per node in pre-order,
/// then its diagnostics, fields separated by tabs:
///
/// ```text
/// N  depth  Block|Call|Decl|Esc|Fun  start  end
/// L  depth  LeftName|RightName|BuiltinName  start  end  name
/// V  depth  start  end  type  content...
/// X  depth  start  end
/// M                                   (metadata follows)
/// E  level  template  values...  start  end
/// J  json                             (after the module step)
/// ```
///
/// `X` is an error tree, whose contents aren't printed. Values print as
/// their type and content: `Float64` as the hex of its bits, functions by
/// name, lists as a count and escaped strings. Offsets are UTF-8 byte
/// offsets, ends at least starts. Temporary names print as their hint,
/// `#`, and their index in order of first appearance, as `f#0`.
pub fn write_ast_lines(ast: &Ast, out: &mut String) {
    let mut temporaries = Vec::new();
    write_ast_node_lines(ast, ast.root(), &mut temporaries, out);
    if let Some(metadata) = ast.metadata() {
        out.push_str("M\n");
        write_ast_node_lines(ast, metadata, &mut temporaries, out);
    }
    if let Some(json) = ast.json() {
        out.push_str("J\t");
        write_json(json, out);
        out.push('\n');
    }
    for d in ast.diagnostics() {
        let level = match d.level {
            Level::Warn => "warn",
            Level::Error => "error",
        };
        let _ = write!(out, "E\t{level}\t{}", d.message.template());
        if let Some(argument) = d.message.argument() {
            out.push('\t');
            escape_into(argument, out);
        }
        let _ = writeln!(out, "\t{}\t{}", d.span.start, d.span.end);
    }
}

fn write_ast_node_lines(ast: &Ast, root: NodeId, temporaries: &mut Vec<NameId>, out: &mut String) {
    let tree = ast.tree();
    let mut stack = vec![(root, 0)];
    while let Some((id, depth)) = stack.pop() {
        let span = tree.span(id);
        let (start, end) = (span.start, span.end);
        let kind = tree.kind(id);
        match kind {
            NodeKind::LeftName | NodeKind::RightName | NodeKind::BuiltinName => {
                let _ = write!(out, "L\t{depth}\t{kind:?}\t{start}\t{end}\t");
                escape_into(&name_text(ast, ast.name(id).unwrap(), temporaries), out);
                out.push('\n');
            }
            NodeKind::Value => {
                let _ = write!(out, "V\t{depth}\t{start}\t{end}\t");
                write_value_line(ast, ast.value(id).unwrap(), out);
                out.push('\n');
            }
            NodeKind::Error => {
                let _ = writeln!(out, "X\t{depth}\t{start}\t{end}");
            }
            _ => {
                let _ = writeln!(out, "N\t{depth}\t{kind:?}\t{start}\t{end}");
                for &child in tree.children(id).iter().rev() {
                    stack.push((child, depth + 1));
                }
            }
        }
    }
}

fn write_value_line(ast: &Ast, value: &Value, out: &mut String) {
    let _ = match value {
        Value::Int32(n) => write!(out, "Int32\t{n}"),
        Value::Int64(n) => write!(out, "Int64\t{n}"),
        Value::Float64(f) => write!(out, "Float64\t{:x}", f.to_bits()),
        Value::String(s) => {
            out.push_str("String\t");
            escape_into(s, out);
            Ok(())
        }
        Value::Symbol(name) => {
            out.push_str("Symbol\t");
            escape_into(ast.names().get(*name), out);
            Ok(())
        }
        Value::Bool(b) => write!(out, "Boolean\t{b}"),
        Value::Null => write!(out, "Null"),
        Value::Void => write!(out, "Void"),
        Value::Builtin(b) => write!(out, "Function\t{}", kotlin_name(b.name())),
        Value::Strings(texts) => {
            let _ = write!(out, "List\t{}", texts.len());
            for text in texts {
                out.push('\t');
                escape_into(text, out);
            }
            Ok(())
        }
    };
}

/// A name's text, or for a temporary name, its text and `#` and its index
/// in order of first appearance, as `f#0`.
fn name_text(ast: &Ast, name: NameId, temporaries: &mut Vec<NameId>) -> String {
    let text = ast.names().get(name);
    if !ast.names().is_temporary(name) {
        return text.to_string();
    }
    let index = temporaries
        .iter()
        .position(|&t| t == name)
        .unwrap_or_else(|| {
            temporaries.push(name);
            temporaries.len() - 1
        });
    format!("{text}#{index}")
}

/// Appends JSON on one line, numbers as `1` or a double's bits in hex as
/// `d:3ff8000000000000`, strings quoted with `\\` and `\"` escaped.
pub fn write_json(json: &Json, out: &mut String) {
    match json {
        Json::Null => out.push_str("null"),
        Json::Bool(b) => {
            let _ = write!(out, "{b}");
        }
        Json::Long(n) => {
            let _ = write!(out, "{n}");
        }
        Json::Double(f) => {
            let _ = write!(out, "d:{:x}", f.to_bits());
        }
        Json::String(s) => write_quoted(s, out),
        Json::Array(items) => {
            out.push('[');
            for (i, item) in items.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_json(item, out);
            }
            out.push(']');
        }
        Json::Object(properties) => {
            out.push('{');
            for (i, (key, value)) in properties.iter().enumerate() {
                if i > 0 {
                    out.push(',');
                }
                write_quoted(key, out);
                out.push(':');
                write_json(value, out);
            }
            out.push('}');
        }
    }
}

/// A name as Kotlin shows it, quoted as ``nym`...` `` unless it's a word.
fn kotlin_name(name: &str) -> String {
    let word = name
        .chars()
        .next()
        .is_some_and(|c| c.is_alphabetic() || c == '_')
        && name.chars().all(|c| c.is_alphanumeric() || c == '_');
    if word {
        name.to_string()
    } else {
        format!("nym`{name}`")
    }
}

/// Appends the grammar step's tree as nested lists, broken over lines
/// where they don't fit in `width` columns, then its diagnostics. Calls,
/// blocks and the like are `(Call ...)`; a used name is bare, a declared
/// one `^x` and a builtin one `%x`; values are numbers (`1i64` for Int64,
/// floats with a `.` or exponent), quoted strings, symbols `\x`, `#true`,
/// `#null`, `#void`, builtins like `#list`, and doc comment lists `["a"]`;
/// errors are `(Error)`. Diagnostics follow, at their [quoted
/// spans](quote_span) in `source`, the text the tree was built from.
pub fn write_ast(ast: &Ast, source: &str, width: usize, out: &mut String) {
    write_ast_trees(ast, width, out);
    for d in ast.diagnostics() {
        let level = format!("{:?}", d.level).to_lowercase();
        let at = quote_span(source, d.span.start as usize, d.span.end as usize);
        let _ = writeln!(out, "{level} {at}: {}", d.message.text());
    }
}

/// Appends what [`write_ast`] does but the diagnostics: the trees of the
/// code and metadata, and the metadata's JSON.
pub fn write_ast_trees(ast: &Ast, width: usize, out: &mut String) {
    let mut temporaries = Vec::new();
    write_ast_node(ast, ast.root(), 0, width, &mut temporaries, out);
    out.push('\n');
    if let Some(metadata) = ast.metadata() {
        out.push_str("metadata ");
        write_ast_node(ast, metadata, 9, width, &mut temporaries, out);
        out.push('\n');
    }
    if let Some(json) = ast.json() {
        out.push_str("json ");
        write_json(json, out);
        out.push('\n');
    }
}

fn write_ast_node(
    ast: &Ast,
    id: NodeId,
    indent: usize,
    width: usize,
    temporaries: &mut Vec<NameId>,
    out: &mut String,
) {
    let mut flat = String::new();
    write_ast_flat(ast, id, temporaries, &mut flat);
    let children = ast.tree().children(id);
    if indent + flat.len() <= width || children.is_empty() {
        out.push_str(&flat);
        return;
    }
    let _ = write!(out, "({:?}", ast.tree().kind(id));
    for &child in children {
        out.push('\n');
        out.push_str(&" ".repeat(indent + 2));
        write_ast_node(ast, child, indent + 2, width, temporaries, out);
    }
    out.push(')');
}

fn write_ast_flat(ast: &Ast, id: NodeId, temporaries: &mut Vec<NameId>, out: &mut String) {
    let tree = ast.tree();
    match tree.kind(id) {
        kind @ (NodeKind::RightName | NodeKind::LeftName | NodeKind::BuiltinName) => {
            match kind {
                NodeKind::LeftName => out.push('^'),
                NodeKind::BuiltinName => out.push('%'),
                _ => {}
            }
            write_token(&name_text(ast, ast.name(id).unwrap(), temporaries), out);
        }
        NodeKind::Value => write_value(ast, ast.value(id).unwrap(), out),
        NodeKind::Error => out.push_str("(Error)"),
        kind => {
            let _ = write!(out, "({kind:?}");
            for &child in tree.children(id) {
                out.push(' ');
                write_ast_flat(ast, child, temporaries, out);
            }
            out.push(')');
        }
    }
}

fn write_value(ast: &Ast, value: &Value, out: &mut String) {
    let _ = match value {
        Value::Int32(n) => write!(out, "{n}"),
        Value::Int64(n) => write!(out, "{n}i64"),
        Value::Float64(f) => write!(out, "{f:?}"),
        Value::String(s) => {
            write_quoted(s, out);
            Ok(())
        }
        Value::Symbol(name) => {
            out.push('\\');
            write_token(ast.names().get(*name), out);
            Ok(())
        }
        Value::Bool(b) => write!(out, "#{b}"),
        Value::Null => write!(out, "#null"),
        Value::Void => write!(out, "#void"),
        Value::Builtin(b) => write!(out, "#{}", b.name()),
        Value::Strings(texts) => {
            out.push('[');
            for (i, text) in texts.iter().enumerate() {
                if i > 0 {
                    out.push(' ');
                }
                write_quoted(text, out);
            }
            out.push(']');
            Ok(())
        }
    };
}

fn write_quoted(text: &str, out: &mut String) {
    out.push('"');
    let mut escaped = String::new();
    escape_into(text, &mut escaped);
    out.push_str(&escaped.replace('"', "\\\""));
    out.push('"');
}

#[cfg(test)]
mod tests {
    use super::quote_span;

    /// The span of the `nth` (from 0) `needle` in `source`.
    fn quote(source: &str, needle: &str, nth: usize) -> String {
        let start = (source.match_indices(needle).nth(nth)).unwrap().0;
        quote_span(source, start, start + needle.len())
    }

    #[test]
    fn spans_quote_their_text() {
        assert_eq!(quote("let x = sign(1);", "sign(1)", 0), "`sign(1)`");
    }

    #[test]
    fn repeated_text_is_numbered() {
        let source = "f(1); g(f(1)); f(1)";
        assert_eq!(quote(source, "f(1)", 0), "`f(1)`#1");
        assert_eq!(quote(source, "f(1)", 2), "`f(1)`#3");
        // Overlapping occurrences count too.
        assert_eq!(quote_span("a,a,a", 2, 5), "`a,a`#2");
    }

    #[test]
    fn only_occurrences_cut_as_the_span_is_counted() {
        // Not the `x` in `max` nor in `xs`: the span is a whole word.
        let source = "let xs = max(x); x";
        assert_eq!(quote(source, "x", 2), "`x`#1");
        assert_eq!(quote(source, "x", 3), "`x`#2");
        // A span that starts a word counts only others that start one.
        assert_eq!(quote(source, "x", 0), "`x`");
    }

    #[test]
    fn escapes_keep_one_line() {
        assert_eq!(quote("a`b`\n\tc\\", "`b`\n\tc\\", 0), r"`\`b\`\n\tc\\`");
    }

    #[test]
    fn long_text_keeps_both_ends() {
        let source = "let s = \"abcdefghijklmnopqrstuvwxyz0123456789ABCDEFGHIJ\";";
        assert_eq!(
            quote(
                source,
                "\"abcdefghijklmnopqrstuvwxyz0123456789ABCDEFGHIJ\"",
                0
            ),
            "`\"abcdefghijklmnopqrstuvw…9ABCDEFGHIJ\"`"
        );
    }

    #[test]
    fn empty_spans_quote_what_follows() {
        let source = "let f() { 1 }\nlet g() { 1 }";
        let at = source.rfind("{ 1").unwrap();
        assert_eq!(quote_span(source, at, at), "before `{ 1 }`#2");
        // At a line's end, the next line with text.
        assert_eq!(quote_span(source, 13, 13), "before `\\nlet g() { 1 }`");
        assert_eq!(quote_span(source, source.len(), source.len()), "at end");
    }

    #[test]
    fn multi_byte_text_keeps_whole_characters() {
        // Chinese in both scripts, the first and last ideographs of CJK
        // blocks, many past U+FFFF (4 bytes in UTF-8), and U+F900 beside
        // U+8C48, its canonical equivalent, escaped here so no editor
        // normalizes it: a span is cut, and counted, by whole characters,
        // and text is compared as written.
        let source = "let source = \"测试文本：繁體字與简体字，边界与增补平面「一龻㐀䶵𠀀𪛖𪜀𫜴𫝀𫠝𫠠𬺡𬺰\u{2EBF0}𰀀𱍊𱍐𲎯」\u{F900}\u{8C48}！\";";
        let text = &source[source.find('"').unwrap()..source.rfind('"').unwrap() + 1];
        assert_eq!(
            quote(source, text, 0),
            "`\"测试文本：繁體字與简体字，边界与增补平面「一龻…𬺡𬺰\u{2EBF0}𰀀𱍊𱍐𲎯」\u{F900}\u{8C48}！\"`"
        );
        assert_eq!(quote(source, "𠀀𪛖", 0), "`𠀀𪛖`");
        assert_eq!(quote("字，字，字", "字", 1), "`字`#2");
        // Not normalized: neither one counts the other.
        assert_eq!(quote(source, "\u{F900}", 0), "`\u{F900}`");
        assert_eq!(quote(source, "\u{8C48}", 0), "`\u{8C48}`");
        let at = source.find('「').unwrap();
        assert_eq!(
            quote_span(source, at, at),
            "before `「一龻㐀䶵𠀀𪛖𪜀𫜴𫝀𫠝𫠠𬺡𬺰\u{2EBF0}𰀀𱍊𱍐𲎯」\u{F900}\u{8C48}！\";`"
        );
    }
}
