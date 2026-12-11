//! Settled trees as text, for tests: nested lists as in
//! `temper_syntax::print::write_ast`, with core constructs, and names
//! with what they resolved to. Builtins are bare; an unresolved name ends
//! in `?`. A local goes bare too unless another symbol in the same text
//! has its name: then the second and later, in the order the text
//! defines them, end in `~2`, `~3`, …, declared `^x~2`; a builtin of
//! that name, being bare, comes first. Temporaries count apart, `t#1`,
//! `t#2`, … by name. So an edit renumbers only the names it shares. Jumps
//! show their target's [quoted span](quote_span),
//! `` (Break @`while (b) { f() }`) ``. Then diagnostics, one per line.

use crate::core::{self, LET_VAR};
use crate::scope::{SymbolId, SymbolKind};
use crate::settle::Settled;
use std::collections::HashMap;
use std::fmt::Write;
use temper_syntax::ast::Value;
use temper_syntax::lex::escape_into;
use temper_syntax::names::NameId;
use temper_syntax::print::quote_span;
use temper_syntax::tree::{NodeId, NodeKind};

/// Appends each file's settled tree, then all diagnostics, as
/// [`write_quoted_diagnostics`] writes them.
pub fn write_settled(s: &Settled, width: usize, out: &mut String) {
    let roots: Vec<NodeId> = s.library.files.iter().map(|f| f.root).collect();
    let printer = Printer::new(s, &roots);
    for file in &s.library.files {
        printer.node(file.root, 0, width, out);
        out.push('\n');
    }
    write_quoted_diagnostics(s, out);
}

/// Appends one node's settled tree, as [`write_settled`] writes each
/// file's, without diagnostics.
pub fn write_node(s: &Settled, node: NodeId, width: usize, out: &mut String) {
    let printer = Printer::new(s, &[node]);
    printer.node(node, 0, width, out);
    out.push('\n');
}

/// Appends diagnostics as `level start..end: message`, with positions in
/// their files.
pub fn write_diagnostics(s: &Settled, out: &mut String) {
    for d in &s.library.diagnostics {
        let level = format!("{:?}", d.level).to_lowercase();
        let (_, start) = s.library.locate(d.span.start);
        let end = start + (d.span.end - d.span.start);
        let _ = writeln!(out, "{level} {start}..{end}: {}", d.message.text());
    }
}

/// Appends diagnostics as `level span: message`, for tests, whose
/// expectations shouldn't shift with unrelated edits: each span
/// [quoted](temper_syntax::print::quote_span) in its file, after the
/// file's path where that isn't the first file.
pub fn write_quoted_diagnostics(s: &Settled, out: &mut String) {
    for d in &s.library.diagnostics {
        let level = format!("{:?}", d.level).to_lowercase();
        let (id, start) = s.library.locate(d.span.start);
        let end = start + (d.span.end - d.span.start);
        let file = &s.library.files[id.0 as usize];
        let at = quote_span(file.parsed.source(), start as usize, end as usize);
        let path = match id.0 {
            0 => String::new(),
            _ => format!("{} ", file.path),
        };
        let _ = writeln!(out, "{level} {path}{at}: {}", d.message.text());
    }
}

struct Printer<'a> {
    s: &'a Settled,
    /// Each local's place among the symbols printed with its name, from 1.
    ordinals: HashMap<(SymbolId, NameId), u32>,
}

impl<'a> Printer<'a> {
    /// A printer for the trees under `roots`, numbering the locals they
    /// name: those they define, in the order they're written, then any
    /// others in the order they're used.
    fn new(s: &'a Settled, roots: &[NodeId]) -> Printer<'a> {
        let lib = &s.library;
        let mut names = Vec::new();
        let mut stack: Vec<NodeId> = roots.iter().rev().copied().collect();
        while let Some(id) = stack.pop() {
            if let (Some(name), Some(b)) = (lib.name(id), s.scopes.resolved(id)) {
                names.push((id, name, b));
            }
            stack.extend(lib.tree.children(id).iter().rev());
        }
        let mut counts: HashMap<(bool, &str), u32> = HashMap::new();
        let mut ordinals = HashMap::new();
        let builtin = |b| matches!(s.scopes.symbol(b).kind, SymbolKind::Builtin(_));
        for &(_, name, b) in &names {
            if builtin(b) {
                counts.insert((false, lib.names.get(name)), 1);
            }
        }
        let defined = names
            .iter()
            .filter(|n| lib.tree.kind(n.0) == NodeKind::LeftName);
        for &(_, name, b) in defined.chain(&names) {
            if !builtin(b) && !ordinals.contains_key(&(b, name)) {
                let key = (lib.names.is_temporary(name), lib.names.get(name));
                let count = counts.entry(key).or_insert(0);
                *count += 1;
                ordinals.insert((b, name), *count);
            }
        }
        Printer { s, ordinals }
    }

    fn node(&self, id: NodeId, indent: usize, width: usize, out: &mut String) {
        let mut flat = String::new();
        self.flat(id, &mut flat);
        let children = self.s.library.tree.children(id);
        if indent + flat.len() <= width || children.is_empty() || self.is_leafy(id) {
            out.push_str(&flat);
            return;
        }
        out.push('(');
        out.push_str(&self.head(id));
        for &child in children {
            out.push('\n');
            out.push_str(&" ".repeat(indent + 2));
            self.node(child, indent + 2, width, out);
        }
        out.push(')');
    }

    fn is_leafy(&self, id: NodeId) -> bool {
        matches!(
            self.s.library.tree.kind(id),
            NodeKind::Value
                | NodeKind::RightName
                | NodeKind::LeftName
                | NodeKind::BuiltinName
                | NodeKind::Error
        )
    }

    /// A node's label inside its parentheses.
    fn head(&self, id: NodeId) -> String {
        let tree = &self.s.library.tree;
        match tree.kind(id) {
            NodeKind::Let => {
                let data = tree.data(id);
                let mut head = match data & core::ROLE_MASK {
                    core::ROLE_PARAM => "Param",
                    core::ROLE_METHOD => "Method",
                    core::ROLE_GETTER => "Get",
                    core::ROLE_SETTER => "Set",
                    core::ROLE_CONSTRUCTOR => "Constructor",
                    core::ROLE_TYPE_PARAM => "TypeParam",
                    _ => "Let",
                }
                .to_string();
                if data & LET_VAR != 0 {
                    head = if head == "Let" {
                        "Var".into()
                    } else {
                        format!("{head} var")
                    };
                }
                if data & core::MEMBER_PRIVATE != 0 {
                    head.push_str(" private");
                }
                if data & core::MEMBER_STATIC != 0 {
                    head.push_str(" static");
                }
                if data & core::MEMBER_CONNECTED != 0 {
                    head.push_str(" connected");
                }
                head
            }
            NodeKind::Class if tree.data(id) & core::CLASS_INTERFACE != 0 => "Interface".into(),
            // A bodiless member's signature.
            NodeKind::Fn if tree.data(id) & core::FN_NO_BODY != 0 => "Signature".into(),
            NodeKind::Break
            | NodeKind::Continue
            | NodeKind::Return
            | NodeKind::Yield
            | NodeKind::Await => {
                let target = tree.span(NodeId(tree.data(id)));
                let (file, start) = self.s.library.locate(target.start);
                let source = self.s.library.files[file.0 as usize].parsed.source();
                let end = start + (target.end - target.start);
                let at = quote_span(source, start as usize, end as usize);
                format!("{:?} @{at}", tree.kind(id))
            }
            kind => format!("{kind:?}"),
        }
    }

    fn flat(&self, id: NodeId, out: &mut String) {
        let lib = &self.s.library;
        let tree = &lib.tree;
        match tree.kind(id) {
            NodeKind::RightName | NodeKind::LeftName | NodeKind::BuiltinName => {
                if tree.kind(id) == NodeKind::LeftName {
                    out.push('^');
                }
                let name = lib.name(id).unwrap();
                let temporary = lib.names.is_temporary(name);
                out.push_str(lib.names.get(name));
                match self.s.scopes.resolved(id) {
                    Some(b) if matches!(self.s.scopes.symbol(b).kind, SymbolKind::Builtin(_)) => {}
                    Some(b) => match self.ordinals[&(b, name)] {
                        n if temporary => _ = write!(out, "#{n}"),
                        1 => {}
                        n => _ = write!(out, "~{n}"),
                    },
                    None => out.push_str(if temporary { "#?" } else { "?" }),
                }
            }
            NodeKind::Value => write_value(lib.value(id).unwrap(), lib, out),
            NodeKind::Error => out.push_str("(Error)"),
            _ => {
                out.push('(');
                out.push_str(&self.head(id));
                for &child in tree.children(id) {
                    out.push(' ');
                    self.flat(child, out);
                }
                out.push(')');
            }
        }
    }
}

fn write_value(value: &Value, lib: &crate::library::Library, out: &mut String) {
    let _ = match value {
        Value::Int32(n) => write!(out, "{n}"),
        Value::Int64(n) => write!(out, "{n}i64"),
        Value::Float64(f) => write!(out, "{f:?}"),
        Value::String(text) => {
            let mut escaped = String::new();
            escape_into(text, &mut escaped);
            write!(out, "\"{}\"", escaped.replace('"', "\\\""))
        }
        Value::Symbol(name) => write!(out, "\\{}", lib.names.get(*name)),
        Value::Bool(b) => write!(out, "#{b}"),
        Value::Null => write!(out, "#null"),
        Value::Void => write!(out, "#void"),
        Value::Builtin(b) => write!(out, "#{}", b.name()),
        Value::Strings(_) => write!(out, "#strings"),
    };
}
