//! Code the compiler generates as Temper text, as `@json`'s members
//! ([`crate::json`]) and layouts' ([`crate::layouts`]): written with
//! placeholders, `__gen3`, for what mustn't be resolved as text in the
//! user's scope, parsed ([`crate::library::Library::add_fragment`]),
//! and each placeholder replaced by its [`Sub`].

use crate::builtins::Builtin;
use crate::json::SealedBody;
use crate::library::Library;
use crate::settle::Settle;
use temper_syntax::ast::Value;
use temper_syntax::names::NameId;
use temper_syntax::tree::{NodeId, NodeKind, Span};

/// What stands in for a placeholder in generated code.
pub(crate) enum Sub {
    /// A copy of a node of the user's code, as a field's type
    /// ([`Adopted::copies`]).
    Copy(NodeId),
    /// A name, resolved where it's used; as a symbol, `\name`.
    Name(NameId),
    /// A builtin, resolved already, so no name in scope captures it.
    Builtin(Builtin),
    /// An export of a std module: its path and name, resolved there
    /// ([`Settle::resolve_std_ref`]).
    Std(&'static str, &'static str),
    Value(Value),
    /// A sealed `@json` interface's decoder, written later
    /// ([`Settle::json_sealed_body`]).
    Sealed(SealedBody),
}

/// Generated source's placeholders.
#[derive(Default)]
pub(crate) struct Gen {
    subs: Vec<Sub>,
}

impl Gen {
    /// A placeholder for `sub`.
    pub(crate) fn ph(&mut self, sub: Sub) -> String {
        self.subs.push(sub);
        format!("__gen{}", self.subs.len() - 1)
    }

    /// A placeholder for the builtin of a name, as `panic` or `Bytes`.
    pub(crate) fn builtin(&mut self, name: &str) -> String {
        self.ph(Sub::Builtin(Builtin::named(name).unwrap()))
    }
}

/// Generated code, adopted into the library.
pub(crate) struct Adopted {
    /// Its root block.
    pub root: NodeId,
    /// Each [`Sub::Copy`]'s copy, with the node it copies.
    pub copies: Vec<(NodeId, NodeId)>,
    /// Each [`Sub::Std`]'s name node, with its module's path.
    pub std_refs: Vec<(NodeId, &'static str)>,
    /// Each [`Sub::Sealed`]'s name node, standing for the decoder.
    pub sealed: Vec<(NodeId, SealedBody)>,
}

impl Settle {
    /// Parses generated code, replacing its placeholders; `Err` has the
    /// parse's messages, a bug in what generated it. Its nodes are spanned
    /// at `span`, which is empty, as all of them are at one position,
    /// where each local declared there is visible.
    pub(crate) fn adopt(
        &mut self,
        g: Gen,
        source: &str,
        span: Span,
        like: NodeId,
    ) -> Result<Adopted, String> {
        let subs = g.subs;
        let scopes = &self.scopes;
        let mut copies = Vec::new();
        let mut builtins = Vec::new();
        let mut std_refs = Vec::new();
        let mut sealed = Vec::new();
        let mut subst = |lib: &mut Library, kind: NodeKind, text: &str| -> Option<NodeId> {
            let i: usize = text.strip_prefix("__gen")?.parse().ok()?;
            Some(match &subs[i] {
                &Sub::Copy(node) => {
                    let copy = lib.copy(node);
                    copies.push((copy, node));
                    copy
                }
                &Sub::Name(name) if kind == NodeKind::Value => {
                    lib.add_value(Value::Symbol(name), span, like)
                }
                &Sub::Name(name) => lib.add_name(kind, name, span, like),
                &Sub::Builtin(builtin) => {
                    let symbol = scopes.hidden(builtin);
                    let name = scopes.symbol(symbol).name;
                    let node = lib.add_name(NodeKind::RightName, name, span, like);
                    builtins.push((node, symbol));
                    node
                }
                &Sub::Std(path, export) => {
                    let name = lib.names.intern(export);
                    let node = lib.add_name(NodeKind::RightName, name, span, like);
                    std_refs.push((node, path));
                    node
                }
                Sub::Value(value) => lib.add_value(value.clone(), span, like),
                &Sub::Sealed(body) => {
                    let name = lib.names.intern("jsonSealed");
                    let node = lib.add_name(NodeKind::RightName, name, span, like);
                    sealed.push((node, body));
                    node
                }
            })
        };
        let root = self.lib.add_fragment(source, span, like, &mut subst)?;
        for (node, symbol) in builtins {
            self.scopes.resolve(node, symbol);
        }
        Ok(Adopted {
            root,
            copies,
            std_refs,
            sealed,
        })
    }
}
