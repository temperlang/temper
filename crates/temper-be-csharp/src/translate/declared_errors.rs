//! Declared errors (RFC 164; notes/tmpl/nodes.md, "Declared errors")
//! as C# exceptions.
//!
//! - **Types:** each library's error types are classes under its roots,
//!   `public abstract class WherewithException : Exception` (core's
//!   `Error`); a sealed error
//!   interface is an abstract class under the one error type above it,
//!   and an error class a `sealed` one. C# can't seal a hierarchy across
//!   files, so each abstract one's constructor is `private protected`:
//!   only the library's own error types extend them. The `…Error` →
//!   `…Exception` rule names them (`NamingRules::error_suffix`), and
//!   none takes an interface's `I`.
//! - **Messages:** an error's `message` getter is `Message`, overriding
//!   `Exception`'s; core's `message` reads it. A member named as another
//!   of `Exception`'s (`Source`, `Data`, …) is "not yet".
//! - **Causes:** `InnerException`, which C# sets only through
//!   `Exception`'s constructor, so passed as hand-written C# passes it:
//!   each error class's public constructor calls an internal one that
//!   takes the cause too, `: this(key, null)`, and `throw new X(…)` in a
//!   handler calls that one, `throw new X(…, e)`, so only the error
//!   thrown takes it, never one made among its arguments. An error made
//!   before and thrown in a handler, or another library's, whose internal
//!   constructor is out of reach, keeps the `InnerException` it was made
//!   with; `Core.WithCause(x, e)` keeps the handled one beside it, for
//!   Temper's `cause` (`Core.Cause`) alone, as an error thrown
//!   again keeps its first.
//! - **Handlers:** an `orelse` or `catch` catches exactly what its body
//!   may fail with, the error class nearest above its errors, `catch
//!   (NotFound e)`, or for several libraries' errors, `catch (Exception
//!   e) when (e is AError || e is BError)`, a filter, which leaves the
//!   rest unhandled, never caught and thrown again: panics and hosts'
//!   exceptions pass. A handler of core's `Error` itself (an error
//!   parameter solved to it, errors of several libraries) catches any
//!   error but a panic or a test's failure, `when (Core.IsError(e))`.
//! - **Docs:** a function or method that fails with an error type says
//!   so in an XML doc comment, `/// <exception cref="NotFound">…`.

use super::{R, Translator, not_yet};
use crate::tree::{Access, Bin, Expr, Member};
use std::collections::HashSet;
use temper_tmpl::analysis::nominal_decl;
use temper_tmpl::qname::is_external;
use temper_tmpl::{DeclId, DeclKind, Facts, Node, NodeId, Program};

/// `Exception`'s members that an error type's own mustn't hide, as
/// they'd change what C#'s exceptions do or their types clash: all but
/// `Message`, which an error's `message` overrides, and `ToString()`.
const EXCEPTION_MEMBERS: &[&str] = &[
    "Data",
    "GetBaseException",
    "GetObjectData",
    "GetType",
    "HResult",
    "HelpLink",
    "InnerException",
    "Source",
    "StackTrace",
    "TargetSite",
];

/// Whether a declaration is a declared error type of the program's own
/// (`temper_tmpl::declared_errors`): a class, or an interface (the library's
/// base, or a sealed one) as an abstract class, since C#'s exceptions are
/// classes.
pub(super) fn error_class(p: &Program, decl: DeclId) -> bool {
    matches!(
        p.decls.get(decl).kind,
        DeclKind::Class | DeclKind::Interface
    ) && !is_external(p, decl)
        && temper_tmpl::declared_errors::is_error_decl(
            p,
            temper_tmpl::declared_errors::root(p),
            decl,
        )
}

/// Whether a node reads a compiler-made local holding an error or null,
/// a `catch`'s `~caught`, which C# doesn't narrow, as its check is of
/// another (`~held`), so takes `!`; and others alike
/// (`declared_errors::is_guarded_elsewhere`).
pub(super) fn is_kept_error(p: &Program, id: NodeId) -> bool {
    let Node::Local { local } = p.nodes.get(id) else {
        return false;
    };
    let d = p.decls.get(local);
    d.facts.contains(Facts::COMPILER_MADE)
        && nominal_decl(p, p.types.non_null(d.ty)).is_some_and(|c| error_class(p, c))
        || temper_tmpl::declared_errors::is_guarded_elsewhere(p, id)
}

impl Translator<'_> {
    /// An error type's bases: the one error type above it, or for one
    /// of the library's roots, `Exception`, core's `Error`; then any
    /// others.
    pub(super) fn error_bases(&mut self, decl: DeclId) -> R<Vec<String>> {
        let p = self.p;
        let root = temper_tmpl::declared_errors::root(p);
        let mut parent = None;
        let mut others = Vec::new();
        for &s in p.decls.supers(decl) {
            let up = nominal_decl(p, s);
            if up.is_some() && up == root {
                if parent.is_some() {
                    return not_yet("an error type with two error types above it");
                }
                let Expr::Name(exception) = self.class("Exception") else {
                    unreachable!()
                };
                parent = Some(vec![exception]);
            } else if up.is_some_and(|u| error_class(p, u)) {
                if parent.is_some() {
                    return not_yet("an error type with two error types above it");
                }
                parent = Some(vec![self.ty(s)?]);
            } else {
                others.push(self.ty(s)?);
            }
        }
        let Some(mut bases) = parent else {
            return not_yet("an error type without one above it");
        };
        bases.extend(others);
        Ok(bases)
    }

    /// An error type's members as C# has them: its constructors, the
    /// cause passed down to `Exception`'s ([`Self::error_constructors`]);
    /// `Message` overriding `Exception`'s; and none named as `Exception`'s
    /// others.
    pub(super) fn error_members(
        &mut self,
        item: NodeId,
        decl: DeclId,
        abstract_class: bool,
        members: &mut Vec<Member>,
    ) -> R<()> {
        for m in members.iter_mut() {
            let member = match m {
                Member::Method { name, .. } => name,
                Member::Property {
                    name,
                    modifiers,
                    get,
                    set,
                    ..
                } => {
                    if name == "Message" {
                        if set.is_some() || get.as_ref().is_none_or(|g| g.body.is_none()) {
                            return not_yet("an error's message that isn't a getter");
                        }
                        *modifiers = "override ";
                    }
                    name
                }
                _ => continue,
            };
            if EXCEPTION_MEMBERS.contains(&member.as_str()) {
                return not_yet(format!("an error type's member named {member}"));
            }
        }
        if abstract_class
            && (members.iter())
                .any(|m| matches!(m, Member::Method { .. } | Member::Property { .. }))
        {
            return not_yet("an error interface with members");
        }
        self.error_constructors(item, decl, abstract_class, members);
        Ok(())
    }

    /// An error type's constructors. C# sets `InnerException` only
    /// through `Exception`'s constructor, so as hand-written C# passes it:
    /// an error class's constructor, `public NotFound(string key)`,
    /// becomes an internal one that takes the cause too and has its body,
    /// `internal NotFound(string key, Exception? cause) : base(cause)`,
    /// which the public one calls with none, `: this(key, null)`, and a
    /// `throw` in a handler with the handled error ([`Self::thrown`]);
    /// an abstract one's, `private protected`, passes it on, and the
    /// library's base's to `Exception`'s, `base(null, cause)`, as
    /// `Message` is each class's own. The cause's parameter is `cause`,
    /// numbered where the class has a name of that already.
    fn error_constructors(
        &mut self,
        item: NodeId,
        decl: DeclId,
        abstract_class: bool,
        members: &mut Vec<Member>,
    ) {
        let p = self.p;
        let name = self.simple_type_name(decl);
        let Expr::Name(exception) = self.class("Exception") else {
            unreachable!()
        };
        let cause_ty = format!("{exception}?");
        if abstract_class {
            let base = p.decls.supers(decl).iter().any(|&s| {
                let up = nominal_decl(p, s);
                up.is_some() && up == temper_tmpl::declared_errors::root(p)
            });
            let init = match base {
                true => Expr::name("base").call(vec![Expr::name("null"), Expr::name("cause")]),
                false => Expr::name("base").call(vec![Expr::name("cause")]),
            };
            members.insert(
                0,
                Member::Constructor {
                    access: Access::PrivateProtected,
                    name,
                    params: vec![(cause_ty, "cause".into())],
                    init: Some(init),
                    body: Vec::new(),
                },
            );
            return;
        }
        let at = (members.iter())
            .position(|m| matches!(m, Member::Constructor { .. }))
            .unwrap_or_else(|| {
                members.insert(
                    0,
                    Member::Constructor {
                        access: Access::Public,
                        name: name.clone(),
                        params: Vec::new(),
                        init: None,
                        body: Vec::new(),
                    },
                );
                0
            });
        let Member::Constructor { params, body, .. } = &mut members[at] else {
            unreachable!()
        };
        let body = std::mem::take(body);
        // Its parameters as the internal one has them: all given.
        let mut given: Vec<(String, String)> = (params.iter())
            .map(|(t, n)| (t.clone(), n.trim_end_matches(" = null").to_string()))
            .collect();
        let cause = self.free_name(item, "cause", &given);
        let mut args: Vec<Expr> = given.iter().map(|(_, n)| Expr::name(n.clone())).collect();
        args.push(Expr::name("null"));
        if let Member::Constructor { init, .. } = &mut members[at] {
            *init = Some(Expr::name("this").call(args));
        }
        given.push((cause_ty, cause.clone()));
        members.insert(
            at + 1,
            Member::Constructor {
                access: Access::Internal,
                name,
                params: given,
                init: Some(Expr::name("base").call(vec![Expr::name(cause)])),
                body,
            },
        );
    }

    /// `base`, numbered (`cause2`) where it'd clash with a name declared
    /// in `item`, a type, or one of `params`.
    fn free_name(&self, item: NodeId, base: &str, params: &[(String, String)]) -> String {
        let p = self.p;
        let mut taken: HashSet<String> = (params.iter())
            .map(|(_, n)| n.trim_start_matches('@').to_string())
            .collect();
        temper_tmpl::analysis::walk(p, item, &mut |id| {
            let declared = match p.nodes.get(id) {
                Node::Param { decl } => decl,
                Node::Let { local, .. }
                | Node::Catch { local, .. }
                | Node::Local { local }
                | Node::Assign { local, .. } => local,
                _ => return,
            };
            taken.insert(self.name(declared).trim_start_matches('@').to_string());
        });
        (1..)
            .map(|n| match n {
                1 => base.to_string(),
                n => format!("{base}{n}"),
            })
            .find(|n| !taken.contains(n))
            .unwrap_or_default()
    }

    /// What a function or method says it throws, for its XML doc comment:
    /// the declared error type its signature fails with, as
    /// `<exception cref="NotFound">`; nothing for one that fails with a
    /// type parameter.
    pub(super) fn throws_doc(&mut self, decl: DeclId) -> R<Vec<String>> {
        match temper_tmpl::declared_errors::declared(self.p, decl) {
            Some(fail) => {
                let ty = self.ty(fail)?;
                Ok(vec![format!(
                    "<exception cref=\"{ty}\">Where it fails with {ty}.</exception>"
                )])
            }
            _ => Ok(Vec::new()),
        }
    }

    /// What a handler around `body` catches
    /// ([`temper_tmpl::declared_errors::handled`]): its `catch` clause's
    /// class, the error class nearest above all its errors; or
    /// `Exception`, filtered by the types it catches, each library root's
    /// for errors of several libraries, or by none, for an erased error
    /// parameter's, which catches any error (`Core.IsError`). Panics,
    /// and test frameworks' failures, pass.
    pub(super) fn handled(&mut self, body: NodeId) -> R<(Expr, Option<Vec<String>>)> {
        use temper_tmpl::declared_errors::Handled;
        match temper_tmpl::declared_errors::handled(self.p, body) {
            Handled::Type(ty) => Ok((Expr::name(self.ty(ty)?), None)),
            Handled::Roots(roots) => {
                let roots = roots.iter().map(|&r| self.ty(r));
                let roots = roots.collect::<R<Vec<_>>>()?;
                Ok((self.class("Exception"), Some(roots)))
            }
            Handled::Any => Ok((self.class("Exception"), Some(Vec::new()))),
            // Backends drop handlers whose bodies can't fail first.
            Handled::Nothing => not_yet("a handler whose body can't fail"),
        }
    }

    /// What a generator's step wraps in a `BrokenGenerator`, the errors
    /// its body declares ([`Self::handled`]), as `Core.AdaptGenerator`'s
    /// predicate, `e => e is NotFound`; `None` for a body that can't
    /// fail. C#'s iterators can't `yield return` in a `try` with a
    /// `catch`, so the body can't wrap them itself, as other exception
    /// targets' do (`temper_tmpl::declared_errors::wrap_generator_errors`).
    pub(super) fn wrapped_errors(&mut self, body: NodeId) -> R<Option<Expr>> {
        use temper_tmpl::declared_errors::Handled;
        let e = self.temporary("e");
        let is = |t: String| Expr::Is(Box::new(Expr::name(e.clone())), t);
        let test = match temper_tmpl::declared_errors::handled(self.p, body) {
            Handled::Nothing => return Ok(None),
            Handled::Type(ty) => is(self.ty(ty)?),
            Handled::Roots(roots) => {
                let roots = roots.iter().map(|&r| self.ty(r));
                let roots = roots.collect::<R<Vec<_>>>()?;
                let tests = roots.into_iter().map(is);
                tests
                    .reduce(|a, b| Expr::bin(Bin::Or, a, b))
                    .expect("a root")
            }
            Handled::Any => (self.class("Core")).method("IsError", vec![Expr::name(e.clone())]),
        };
        Ok(Some(Expr::Lambda(vec![e], Box::new(test))))
    }

    /// `throw value`'s value, with its cause, the error a handler
    /// handles, where it's thrown there: an error of this library's made
    /// there, `new X(…)`, by the internal constructor that takes the cause
    /// too (`new X(…, e)`, every argument given); any other,
    /// `Core.WithCause(x, e)`, which keeps a cause it has. Another
    /// library's error class's internal constructor is out of reach, so
    /// one made there takes the cause as one made before does.
    pub(super) fn thrown(&mut self, value: NodeId, cause: Option<NodeId>) -> R<Expr> {
        let p = self.p;
        let Some(cause) = cause else {
            return self.expr(value);
        };
        match p.nodes.get(value) {
            Node::New { ctor, args, .. } if error_class(p, p.decls.get(ctor).owner) => {
                let ty = self.ty(p.nodes.ty(value))?;
                let mut args = self.args(p.nodes.list(args))?;
                let all = p.signature(ctor).map_or(0, |s| s.params.len());
                args.resize(all.max(args.len()), Expr::name("null"));
                args.push(self.expr(cause)?);
                Ok(Expr::name(format!("new {ty}")).call(args))
            }
            _ => {
                let thrown = self.expr(value)?;
                let cause = self.expr(cause)?;
                Ok((self.class("Core")).method("WithCause", vec![thrown, cause]))
            }
        }
    }
}
