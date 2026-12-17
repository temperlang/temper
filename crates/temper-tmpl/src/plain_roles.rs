//! Host-facing roles in their plain form, where errors are results
//! (Rust, C++; [`Features::ERROR_RESULTS`](crate::config::Features)).
//!
//! There a value of a `@fun` interface with an error parameter returns a
//! result wherever it's kept, even where the parameter is given
//! `Never<…>`, so generic code over its error type takes it
//! ([`declared_errors::value_error`]). Host code calling an exported
//! function, method, or constructor shouldn't have to wrap what its own
//! function returns, though: a parameter of such a role that can't fail
//! (`f: Mapper<Float64, Float64>`) takes a plain function, a function
//! type of the role's signature, and the function wraps it once, on
//! entry, into a local of the role, which its body reads as before.
//!
//! What the lowering changes:
//!
//! - Each such parameter's type, and its function's signature. A method
//!   changes with every method it overrides or that overrides it, so a
//!   trait and its implementations agree; none does where one of them
//!   is core's or connected, or where one's parameter isn't such a role
//!   (an interface's type parameter, given the role below).
//! - Each body: `let f = ToFun(f')`, after parameters' defaults, `f'`
//!   the plain parameter, and the body's reads of `f` the local's.
//! - Each call: its argument as `FromFun(a)`, which targets write as the
//!   literal or function by name itself, else as a function that calls
//!   it and takes its result's value; but a plain parameter passed on
//!   as itself, so recursion wraps nothing more, and a body that only
//!   passes it on has no local.
//! - Each such function by name as a value: a literal that calls it,
//!   taking the role and passing it as `FromFun`.
//!
//! Not changed: optional and nullable parameters, roles whose error
//! parameter is generic, roles inside other types (a list's), what
//! functions return, and fields, so their getters too.

use std::collections::{HashMap, HashSet};

use crate::analysis::{ancestors, bindings, captures, defaults, walk};
use crate::declared_errors::value_error;
use crate::decls::{DeclKind, Facts};
use crate::ids::{DeclId, NodeId, TypeId};
use crate::qname::{is_external, library_of};
use crate::schema::Node;
use crate::types::TypeData;
use crate::{Lowering, Program};

/// [The lowering](self), as a step of a [`Lowering`].
pub fn lower_in(l: &mut Lowering) {
    let p = l.program();
    let plain = plain_params(p);
    if plain.is_empty() {
        return;
    }
    let work = Work::find(p, &plain);
    let b = l.builder();
    // Arguments' plain types, as each call's type arguments give them,
    // from the parameters' types before they change.
    let mut args: HashMap<NodeId, TypeId> = HashMap::new();
    for call in &work.calls {
        let p = b.program();
        let (from, to) = bindings(p, call.callee, call.receiver, &call.type_args);
        let params = p.signature(call.callee).map(|s| s.params.to_vec());
        for &i in &plain[&call.callee] {
            let (Some(&param), Some(&arg)) =
                (params.as_ref().and_then(|ps| ps.get(i)), call.args.get(i))
            else {
                continue;
            };
            let role = b.program_mut().types.substitute(param, &from, &to);
            if let Some(fun) = b.fun_signature(role) {
                args.insert(arg, fun);
            }
        }
    }
    // Signatures, in a fixed order, as types are interned.
    let mut decls: Vec<DeclId> = plain.keys().copied().collect();
    decls.sort();
    for decl in decls {
        let indexes = &plain[&decl];
        let p = b.program();
        let Some(sig) = p.signature(decl) else {
            continue;
        };
        let (mut params, optional, returns) =
            (sig.params.to_vec(), sig.optional.to_vec(), sig.returns);
        for &i in indexes {
            if let Some(fun) = b.fun_signature(params[i]) {
                params[i] = fun;
            }
        }
        let ty = b
            .program_mut()
            .types
            .function_with(&params, &optional, returns);
        b.set_decl_type(decl, ty);
    }
    // Bodies: each plain parameter wrapped in a local of its role, where
    // the body reads it other than as a plain argument, which reads the
    // parameter itself, so recursion wraps nothing more.
    for body in &work.bodies {
        let mut lets = Vec::new();
        for &param in &body.params {
            let role = b.program().decls.get(param).ty;
            let Some(fun) = b.fun_signature(role) else {
                continue;
            };
            b.set_decl_type(param, fun);
            let Some(block) = body.body else {
                continue;
            };
            let mut reads = Vec::new();
            walk(b.program(), block, &mut |id| {
                if matches!(b.program().nodes.get(id), Node::Local { local } if local == param) {
                    reads.push(id);
                }
            });
            let mut local = None;
            for id in reads {
                let read = match args.get(&id) == Some(&fun) {
                    true => {
                        args.remove(&id);
                        b.local(param)
                    }
                    false => {
                        let local = *local.get_or_insert_with(|| {
                            let name = b.program().name(param).to_string();
                            b.declare_made(DeclKind::Local, &[&name], body.decl, role)
                        });
                        b.local(local)
                    }
                };
                b.replace_with(id, read);
            }
            if let Some(local) = local {
                let read = b.local(param);
                let value = b.to_fun(role, read);
                lets.push(b.let_stmt(local, Some(value)));
            }
        }
        let Some(block) = body.body.filter(|_| !lets.is_empty()) else {
            continue;
        };
        let Node::Block { stmts } = b.program().nodes.get(block) else {
            continue;
        };
        let mut stmts: Vec<NodeId> = b.program().nodes.list(stmts).to_vec();
        let at = defaults(b.program(), block).len();
        stmts.splice(at..at, lets);
        let made = b.block(&stmts);
        b.replace_with(block, made);
    }
    // Other arguments, converted.
    let mut args: Vec<(NodeId, TypeId)> = args.into_iter().collect();
    args.sort();
    for (arg, fun) in args {
        let moved = b.moved(arg);
        let made = b.from_fun(fun, moved);
        b.replace_with(arg, made);
    }
    // Functions by name as values.
    for &(id, target, owner) in &work.refs {
        let made = calling_literal(b, id, target, owner, &plain[&target]);
        if let Some(made) = made {
            b.replace_with(id, made);
        }
    }
    // Every literal's captures, which the locals change.
    let p = b.program();
    let mut literals = Vec::new();
    for m in &p.modules {
        for root in m.roots() {
            walk(p, root, &mut |id| {
                if let Node::FunctionLiteral { decl, .. } = p.nodes.get(id) {
                    literals.push((id, decl));
                }
            });
        }
    }
    for (id, decl) in literals {
        let found = captures(b.program(), id);
        b.set_captures(decl, &found);
    }
}

/// A literal standing for a function by name, `id`, whose parameters at
/// `indexes` are plain: `fn (a0: R, …) { target(FromFun(a0), …) }`, typed
/// as `id` is, and owned by `owner`.
fn calling_literal(
    b: &mut crate::builder::Builder,
    id: NodeId,
    target: DeclId,
    owner: DeclId,
    indexes: &[usize],
) -> Option<NodeId> {
    let ty = b.program().nodes.ty(id);
    let sig = b.fun_signature(ty)?;
    let (params, pass) = {
        let s = b.program().types.signature(sig)?;
        (s.params.to_vec(), s.pass)
    };
    let p = b.program();
    let name = p.name(target).to_string();
    let names: Vec<String> = (p.decls.param_names(target).iter())
        .map(|&s| p.strings.get(s).to_string())
        .collect();
    let lambda = b.declare_made(DeclKind::Lambda, &[&name], owner, sig);
    let mut param_nodes = Vec::new();
    let mut args = Vec::new();
    for (i, &t) in params.iter().enumerate() {
        let hint = names.get(i).map_or("a", String::as_str);
        let d = b.declare_made(DeclKind::Param, &[hint], lambda, t);
        param_nodes.push(b.param(d));
        let read = b.local(d);
        let arg = match indexes.contains(&i) {
            true => {
                let fun = b.fun_signature(t)?;
                b.from_fun(fun, read)
            }
            false => read,
        };
        args.push(arg);
    }
    let call = b.call(target, &args);
    let stmt = match pass == TypeId::VOID {
        true => b.expr_statement(call),
        false => b.return_stmt(Some(call)),
    };
    let body = b.block(&[stmt]);
    b.set_captures(lambda, &[]);
    Some(b.function_literal(ty, lambda, &param_nodes, body))
}

/// What [`lower_in`] changes, found before it changes anything.
struct Work {
    /// Functions and methods with plain parameters, and their bodies.
    bodies: Vec<Body>,
    calls: Vec<Call>,
    /// Functions by name as values: each node, its target, and the
    /// declaration its literal will belong to.
    refs: Vec<(NodeId, DeclId, DeclId)>,
}

struct Body {
    decl: DeclId,
    /// The parameters that become plain.
    params: Vec<DeclId>,
    body: Option<NodeId>,
}

struct Call {
    callee: DeclId,
    receiver: Option<TypeId>,
    type_args: Vec<TypeId>,
    args: Vec<NodeId>,
}

impl Work {
    fn find(p: &Program, plain: &HashMap<DeclId, Vec<usize>>) -> Work {
        let mut work = Work {
            bodies: Vec::new(),
            calls: Vec::new(),
            refs: Vec::new(),
        };
        for m in &p.modules {
            for root in m.roots() {
                work.visit(p, plain, root, m.decl);
            }
        }
        work
    }

    fn visit(
        &mut self,
        p: &Program,
        plain: &HashMap<DeclId, Vec<usize>>,
        id: NodeId,
        owner: DeclId,
    ) {
        let mut owner = owner;
        match p.nodes.get(id) {
            Node::Function { decl, params, .. }
            | Node::Method { decl, params, .. }
            | Node::BodilessFunction { decl, params }
            | Node::AbstractMethod { decl, params } => {
                owner = decl;
                if let Some(indexes) = plain.get(&decl) {
                    let params = p.nodes.list(params);
                    let params = (indexes.iter())
                        .filter_map(|&i| match params.get(i).map(|&n| p.nodes.get(n)) {
                            Some(Node::Param { decl }) => Some(decl),
                            _ => None,
                        })
                        .collect();
                    let body = match p.nodes.get(id) {
                        Node::Function { body, .. } | Node::Method { body, .. } => Some(body),
                        _ => None,
                    };
                    self.bodies.push(Body { decl, params, body });
                }
            }
            Node::FunctionLiteral { decl, .. } | Node::Test { decl, .. } => owner = decl,
            Node::FunctionRef { target } if plain.contains_key(&target) => {
                self.refs.push((id, target, owner));
            }
            node => {
                if let Some(call) = called(p, &node).filter(|c| plain.contains_key(&c.callee)) {
                    self.calls.push(call);
                }
            }
        }
        for &kid in p.nodes.kids(id) {
            self.visit(p, plain, kid, owner);
        }
    }
}

/// A call's callee, its receiver's type, its type arguments, and its
/// arguments.
fn called(p: &Program, node: &Node) -> Option<Call> {
    let (callee, receiver, type_args, args) = match *node {
        Node::CallFunction {
            callee,
            type_args,
            args,
            ..
        } => (callee, None, type_args, args),
        Node::CallMethod {
            method,
            type_args,
            receiver,
            args,
            ..
        } => (method, Some(p.nodes.ty(receiver)), type_args, args),
        Node::New {
            ctor,
            type_args,
            args,
            ..
        } => (ctor, None, type_args, args),
        _ => return None,
    };
    Some(Call {
        callee,
        receiver,
        type_args: p.types.args_of(type_args).to_vec(),
        args: p.nodes.list(args).to_vec(),
    })
}

/// The functions, methods, setters, and constructors whose parameters
/// at the given indexes become plain ([the lowering](self)).
pub fn plain_params(p: &Program) -> HashMap<DeclId, Vec<usize>> {
    let callable = |d: DeclId| {
        matches!(
            p.decls.get(d).kind,
            DeclKind::Function | DeclKind::Method | DeclKind::Setter | DeclKind::Constructor
        )
    };
    let decls: Vec<DeclId> = (p.decls.ids())
        .filter(|&d| p.decls.contains(d) && callable(d) && p.signature(d).is_some())
        .collect();
    // Methods by their owners, then each overriding family's members.
    let mut members: HashMap<DeclId, Vec<DeclId>> = HashMap::new();
    for &d in &decls {
        if is_instance_member(p, d) {
            members.entry(p.decls.get(d).owner).or_default().push(d);
        }
    }
    let mut family: HashMap<DeclId, DeclId> = HashMap::new(); // member: family's first
    let root = |family: &HashMap<DeclId, DeclId>, mut d: DeclId| {
        while let Some(&up) = family.get(&d).filter(|&&up| up != d) {
            d = up;
        }
        d
    };
    let mut owners: Vec<DeclId> = members.keys().copied().collect();
    owners.sort();
    for owner in owners {
        for &m in &members[&owner] {
            for above in ancestors(p, owner) {
                let same = |&&a: &&DeclId| {
                    p.name(a) == p.name(m) && p.decls.get(a).kind == p.decls.get(m).kind
                };
                for &a in members.get(&above).into_iter().flatten().filter(same) {
                    let (x, y) = (root(&family, m), root(&family, a));
                    if x != y {
                        family.insert(x.max(y), x.min(y));
                    }
                }
            }
        }
    }
    let mut families: HashMap<DeclId, Vec<DeclId>> = HashMap::new();
    for &d in &decls {
        families.entry(root(&family, d)).or_default().push(d);
    }
    let mut plain = HashMap::new();
    for group in families.values() {
        if !group.iter().any(|&d| is_host_facing(p, d)) || group.iter().any(|&d| is_fixed(p, d)) {
            continue;
        }
        // The indexes every member's parameter there is a plain role at.
        let each: Vec<HashSet<usize>> = group.iter().map(|&d| plain_indexes(p, d)).collect();
        let mut common: Vec<usize> = each[0]
            .iter()
            .copied()
            .filter(|i| each.iter().all(|s| s.contains(i)))
            .collect();
        if common.is_empty() {
            continue;
        }
        common.sort();
        for &d in group {
            plain.insert(d, common.clone());
        }
    }
    plain
}

/// Whether a method or setter runs on an instance, so others may
/// override it.
fn is_instance_member(p: &Program, d: DeclId) -> bool {
    let owner = p.decls.get(d).owner;
    matches!(p.decls.get(d).kind, DeclKind::Method | DeclKind::Setter)
        && p.decls.contains(owner)
        && matches!(
            p.decls.get(owner).kind,
            DeclKind::Class | DeclKind::Interface
        )
}

/// Whether host code calls a declaration: exported, or a public member
/// of an exported class or interface; another library's are its
/// exports.
fn is_host_facing(p: &Program, d: DeclId) -> bool {
    let decl = p.decls.get(d);
    let owner = decl.owner;
    let exported = |d: DeclId| p.decls.get(d).facts.contains(Facts::EXPORTED) || is_external(p, d);
    match p.decls.contains(owner).then(|| p.decls.get(owner).kind) {
        Some(DeclKind::Class | DeclKind::Interface) => {
            exported(owner)
                && !decl.facts.contains(Facts::PRIVATE)
                && !decl.facts.contains(Facts::PROTECTED)
        }
        Some(DeclKind::Module) => exported(d),
        _ => false,
    }
}

/// Whether a declaration's signature stays as it is: core's, whose
/// runtimes write it, or connected, as host code does.
fn is_fixed(p: &Program, d: DeclId) -> bool {
    let connected =
        |d: DeclId| p.decls.contains(d) && p.decls.get(d).facts.contains(Facts::CONNECTED);
    library_of(p, d) == "core" || connected(d) || connected(p.decls.get(d).owner)
}

/// The indexes of a declaration's parameters that are required, of a
/// `@fun` interface whose error parameter is given `Never<…>`.
fn plain_indexes(p: &Program, d: DeclId) -> HashSet<usize> {
    let Some(sig) = p.signature(d) else {
        return HashSet::new();
    };
    (sig.params.iter().zip(sig.optional).enumerate())
        .filter(|&(_, (&t, &optional))| !optional && is_plain_role(p, t))
        .map(|(i, _)| i)
        .collect()
}

/// Whether `ty` is a `@fun` interface (not nullable) whose error
/// parameter is given `Never<…>`.
fn is_plain_role(p: &Program, ty: TypeId) -> bool {
    p.types.contains(ty)
        && matches!(p.types.get(ty), TypeData::Nominal { .. })
        && value_error(p, ty).is_some_and(|f| p.types.is_never(f))
}
