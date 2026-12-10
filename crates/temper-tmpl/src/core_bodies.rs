use crate::decls::{DeclKind, Facts};
use crate::ids::{DeclId, NodeId, StrId, TypeId};
use crate::qname::{QNames, is_external, library_of};
use crate::schema::{Kind, Node, Payload, Slot};
use crate::types::{TypeArgs, TypeData};
use crate::{Builder, Program};
use std::collections::{HashMap, HashSet};

/// Core's members with Temper bodies, translated: a program of a module
/// of functions, each a member's body with its receiver as its first
/// parameter, by the member's qname.
#[derive(Clone, Debug)]
pub struct CoreBodies {
    /// The program the functions are in.
    pub program: Program,
    bodies: Vec<(String, DeclId)>,
}

impl CoreBodies {
    /// The bodies of `program`, given as pairs of a member and its
    /// function. Panics on what [`apply`] can't copy: a generic member's,
    /// or a generic class's, whose calls would need type arguments, and a
    /// function that uses a module `let`, which isn't copied with it.
    pub fn new(program: Program, bodies: &[(DeclId, DeclId)]) -> CoreBodies {
        for &(member, _) in bodies {
            let owner = program.decls.get(member).owner;
            assert!(
                program.decls.type_params(member).is_empty()
                    && program.decls.type_params(owner).is_empty(),
                "core body of {} is generic",
                program.name(member)
            );
        }
        for &item in program.modules.iter().flat_map(|m| &m.items) {
            crate::analysis::walk(&program, item, &mut |id| {
                if let Node::GetModuleLet { target } | Node::SetModuleLet { target, .. } =
                    program.nodes.get(id)
                {
                    panic!("core bodies use module let {}", program.name(target));
                }
            });
        }
        let qnames = QNames::derive(&program);
        let mut found: Vec<(String, DeclId)> = (bodies.iter())
            .filter_map(|&(member, f)| Some((qnames.get(member)?.to_string(), f)))
            .collect();
        found.sort();
        CoreBodies {
            program,
            bodies: found,
        }
    }

    /// The function that is the body of the member of this qname.
    pub fn body(&self, qname: &str) -> Option<DeclId> {
        let at = (self.bodies).binary_search_by(|(q, _)| q.as_str().cmp(qname));
        at.ok().map(|i| self.bodies[i].1)
    }

    /// The qnames of the members with bodies, sorted.
    pub fn members(&self) -> impl Iterator<Item = &str> {
        self.bodies.iter().map(|(q, _)| q.as_str())
    }
}

/// The program with each call of a core member that has a body, and that
/// the backend doesn't connect (`connects`) or connects to host code that
/// asks for it, made a call of a copy of that body, in each module that
/// calls it, after the bodies it calls in turn. `None` where nothing
/// changes.
pub fn apply(p: &Program, connects: fn(&str) -> bool) -> Option<Program> {
    let make = p.core_bodies?;
    let uses_body = |q: &str| !connects(q) || p.host.core_bodies.iter().any(|c| c == q);
    let p_names = QNames::derive(p);
    let in_core = |p: &Program, d: DeclId| is_external(p, d) && library_of(p, d) == "core";
    let core_qnames: HashMap<DeclId, String> = (p.decls.ids())
        .filter(|&d| in_core(p, d))
        .filter_map(|d| Some((d, p_names.get(d)?.to_string())))
        .collect();
    let core_qname = |id: NodeId| called(p, id).and_then(|d| core_qnames.get(&d));
    // Core's bodies are made only for a program that may need one.
    let mut calls_body = false;
    for root in p.modules.iter().flat_map(|m| m.roots()) {
        crate::analysis::walk(p, root, &mut |id| {
            calls_body |= core_qname(id).is_some_and(|q| uses_body(q));
        });
    }
    if !calls_body {
        return None;
    }
    let core = make();
    let cp = &core.program;
    let wanted = |q: &str| -> Option<DeclId> {
        let f = core.body(q)?;
        uses_body(q).then_some(f)
    };
    let core_names = QNames::derive(cp);
    let items: HashMap<DeclId, NodeId> = (cp.modules.iter())
        .flat_map(|m| m.items.iter().copied())
        .filter_map(|item| match cp.nodes.get(item) {
            Node::Function { decl, .. } => Some((decl, item)),
            _ => None,
        })
        .collect();
    let core_body = |d: DeclId| -> Option<DeclId> {
        if items.contains_key(&d) {
            return Some(d);
        }
        (cp.decls.contains(d) && in_core(cp, d))
            .then(|| core_names.get(d))
            .flatten()
            .and_then(|q| wanted(&q.to_string()))
    };
    let mut needs: Vec<Vec<DeclId>> = Vec::new();
    for module in &p.modules {
        let mut seeds = Vec::new();
        for root in module.roots() {
            crate::analysis::walk(p, root, &mut |id| {
                seeds.extend(core_qname(id).and_then(|q| wanted(q)));
            });
        }
        let mut order = Vec::new();
        let mut seen = HashSet::new();
        for f in seeds {
            visit(cp, &items, &core_body, f, &mut seen, &mut order);
        }
        needs.push(order);
    }
    if needs.iter().all(Vec::is_empty) {
        return None;
    }
    let mut copier = Copier {
        cp,
        core_names: &core_names,
        b: Builder::from_program(p.clone()),
        externals: HashMap::new(),
        external_params: HashMap::new(),
        locals: HashMap::new(),
        helpers: HashMap::new(),
        wanted: HashMap::new(),
    };
    for d in p.decls.ids() {
        if let Some(q) = core_qnames.get(&d) {
            copier.externals.insert(q.clone(), d);
        }
    }
    for (i, order) in needs.into_iter().enumerate() {
        if order.is_empty() {
            continue;
        }
        let module = p.modules[i].decl;
        copier.locals.clear();
        copier.helpers.clear();
        copier.wanted.clear();
        for &f in &order {
            copier.helper(f, module);
        }
        for (q, f) in &core.bodies {
            if let Some(&h) = copier.helpers.get(f) {
                copier.wanted.insert(q.clone(), h);
            }
        }
        let made: Vec<NodeId> = order.iter().map(|f| copier.node(items[f])).collect();
        let mut calls = Vec::new();
        for root in p.modules[i].roots() {
            crate::analysis::walk(p, root, &mut |id| {
                if let Some(&h) = core_qname(id).and_then(|q| copier.wanted.get(q)) {
                    calls.push((id, h));
                }
            });
        }
        for (call, h) in calls {
            let made = copier.retargeted(call, h, None);
            copier.b.replace_with(call, made);
        }
        let m = &mut copier.b.program_mut().modules[i];
        m.items.splice(0..0, made);
    }
    let mut b = copier.b;
    b.renumber();
    Some(b.finish())
}

fn called(p: &Program, id: NodeId) -> Option<DeclId> {
    match p.nodes.get(id) {
        Node::CallMethod { method, .. } => Some(method),
        Node::CallFunction { callee, .. } => Some(callee),
        Node::FunctionRef { target } => Some(target),
        _ => None,
    }
}

fn visit(
    cp: &Program,
    items: &HashMap<DeclId, NodeId>,
    body: &dyn Fn(DeclId) -> Option<DeclId>,
    f: DeclId,
    seen: &mut HashSet<DeclId>,
    order: &mut Vec<DeclId>,
) {
    if !seen.insert(f) {
        return;
    }
    let mut uses = Vec::new();
    crate::analysis::walk(cp, items[&f], &mut |id| {
        uses.extend(called(cp, id).and_then(body));
    });
    for g in uses {
        visit(cp, items, body, g, seen, order);
    }
    order.push(f);
}

struct Copier<'a> {
    cp: &'a Program,
    core_names: &'a QNames,
    b: Builder,
    externals: HashMap<String, DeclId>,
    /// External declarations' type parameters, as `externals` are kept
    /// for every module.
    external_params: HashMap<DeclId, DeclId>,
    /// The module's copies of the bodies' own declarations.
    locals: HashMap<DeclId, DeclId>,
    helpers: HashMap<DeclId, DeclId>,
    wanted: HashMap<String, DeclId>,
}

impl Copier<'_> {
    fn helper(&mut self, f: DeclId, module: DeclId) {
        let d = *self.cp.decls.get(f);
        let ty = self.ty(d.ty);
        let id = self.define(f, module, ty);
        self.b.add_facts(id, Facts::COMPILER_MADE);
        self.helpers.insert(f, id);
    }

    fn define(&mut self, c: DeclId, owner: DeclId, ty: TypeId) -> DeclId {
        let cp = self.cp;
        let d = *cp.decls.get(c);
        let names: Vec<&str> = std::iter::once(d.name)
            .chain(cp.decls.alts(c).iter().copied())
            .map(|s| cp.strings.get(s))
            .collect();
        let id = DeclId(self.b.program().decls.len() as u32);
        self.b.define(id, d.kind, &names, owner, ty);
        self.b.add_facts(id, d.facts);
        id
    }

    fn node(&mut self, n: NodeId) -> NodeId {
        let cp = self.cp;
        let q = called(cp, n)
            .and_then(|d| self.core_names.get(d))
            .map(|q| q.to_string());
        if let Some(&h) = q.and_then(|q| self.wanted.get(&q)) {
            let kids: Vec<NodeId> = (cp.nodes.kids(n).iter()).map(|&k| self.node(k)).collect();
            return self.retargeted(n, h, Some(kids));
        }
        let kind = cp.nodes.kind(n);
        let (mut a, mut b) = cp.nodes.slots(n);
        for field in kind.fields() {
            match field.slot {
                Slot::A(payload) => a = self.payload(payload, a),
                Slot::B(payload) => b = self.payload(payload, b),
                _ => {}
            }
        }
        let kids: Vec<NodeId> = (cp.nodes.kids(n).iter()).map(|&k| self.node(k)).collect();
        let ty = self.ty(cp.nodes.ty(n));
        self.b.raw(kind, ty, (a, b), cp.nodes.flags(n), &kids)
    }

    fn retargeted(&mut self, call: NodeId, h: DeclId, kids: Option<Vec<NodeId>>) -> NodeId {
        let (kind, ty, flags, kids) = match kids {
            Some(kids) => {
                let n = &self.cp.nodes;
                let (kind, ty, flags) = (n.kind(call), n.ty(call), n.flags(call));
                (kind, self.ty(ty), flags, kids)
            }
            None => {
                let n = &self.b.program().nodes;
                (
                    n.kind(call),
                    n.ty(call),
                    n.flags(call),
                    n.kids(call).to_vec(),
                )
            }
        };
        match kind {
            Kind::FunctionRef => self.b.function_ref(ty, h),
            _ => self.b.raw(Kind::CallFunction, ty, (h.0, 0), flags, &kids),
        }
    }

    fn payload(&mut self, payload: Payload, slot: u32) -> u32 {
        match payload {
            Payload::Decl => self.decl(DeclId(slot)).0,
            Payload::Type => self.ty(TypeId(slot)).0,
            Payload::Str if StrId(slot).is_none() => slot,
            Payload::Str => {
                let text = self.cp.strings.get(StrId(slot));
                self.b.program_mut().strings.intern(text).0
            }
            Payload::Args => {
                let args = self.cp.types.args_of(TypeArgs(slot)).to_vec();
                let args: Vec<TypeId> = args.into_iter().map(|t| self.ty(t)).collect();
                self.b.program_mut().types.type_args(&args).0
            }
            Payload::Op | Payload::Bool | Payload::Int32 | Payload::Int64 | Payload::Float64 => {
                slot
            }
        }
    }

    fn decl(&mut self, c: DeclId) -> DeclId {
        if c.is_none() {
            return c;
        }
        if let Some(&d) = self.helpers.get(&c).or_else(|| self.locals.get(&c)) {
            return d;
        }
        let cp = self.cp;
        if is_external(cp, c) {
            return self.external(c);
        }
        let owner = self.decl(cp.decls.get(c).owner);
        let ty = self.ty(cp.decls.get(c).ty);
        let id = self.define(c, owner, ty);
        self.locals.insert(c, id);
        let captures: Vec<DeclId> = cp.decls.captures(c).to_vec();
        if !captures.is_empty() {
            let captures: Vec<DeclId> = captures.into_iter().map(|d| self.decl(d)).collect();
            self.b.set_captures(id, &captures);
        }
        id
    }

    fn external(&mut self, c: DeclId) -> DeclId {
        let cp = self.cp;
        let d = *cp.decls.get(c);
        if d.kind == DeclKind::Library {
            return self.library(c);
        }
        if d.kind == DeclKind::TypeParam {
            self.external(d.owner);
            return self.external_params[&c];
        }
        let q = self.core_names.get(c).map(|q| q.to_string());
        if let Some(&e) = q.as_ref().and_then(|q| self.externals.get(q)) {
            let p = self.b.program();
            let pairs: Vec<(DeclId, DeclId)> = (cp.decls.type_params(c).iter().copied())
                .zip(p.decls.type_params(e).iter().copied())
                .collect();
            self.external_params.extend(pairs);
            return e;
        }
        let owner = self.external(d.owner);
        let name = cp.strings.get(d.name);
        let e = match d.kind {
            DeclKind::Class | DeclKind::Interface => self.b.declare_type(d.kind, name, owner),
            kind => self.b.declare(kind, name, owner, TypeId::NONE),
        };
        if let Some(q) = q {
            self.externals.insert(q, e);
        }
        self.type_params(c, e);
        match d.kind {
            DeclKind::Class | DeclKind::Interface => {
                let supers: Vec<TypeId> = (cp.decls.supers(c).to_vec().into_iter())
                    .map(|t| self.ty(t))
                    .collect();
                self.b.set_supers(e, &supers);
            }
            _ => {
                let ty = self.ty(d.ty);
                self.b.set_decl_type(e, ty);
                let names: Vec<&str> = (cp.decls.param_names(c).iter())
                    .map(|&s| cp.strings.get(s))
                    .collect();
                self.b.set_param_names(e, &names);
            }
        }
        self.b.add_facts(e, d.facts);
        let backends: Vec<&str> = (cp.decls.backends(c).iter())
            .map(|&s| cp.strings.get(s))
            .collect();
        if !backends.is_empty() {
            self.b.set_connected(e, &backends);
        }
        e
    }

    fn type_params(&mut self, c: DeclId, e: DeclId) {
        let cp = self.cp;
        let params = cp.decls.type_params(c).to_vec();
        if params.is_empty() {
            return;
        }
        let mut made = Vec::new();
        for &tp in &params {
            let td = self
                .b
                .declare_type_param(cp.strings.get(cp.decls.get(tp).name), e, &[]);
            self.external_params.insert(tp, td);
            made.push(td);
        }
        self.b.set_type_params(e, &made);
        for (&tp, &td) in params.iter().zip(&made) {
            let bounds: Vec<TypeId> = (cp.decls.supers(tp).to_vec().into_iter())
                .map(|t| self.ty(t))
                .collect();
            self.b.set_bounds(td, &bounds);
        }
    }

    fn library(&mut self, c: DeclId) -> DeclId {
        let p = self.b.program();
        let found = (p.uses.iter())
            .map(|u| u.decl)
            .find(|&u| library_of(p, u) == "core");
        if let Some(u) = found {
            return u;
        }
        let cp = self.cp;
        let version = (cp.uses.iter())
            .find(|u| u.decl == c)
            .map_or("", |u| u.version.as_str());
        self.b.uses(cp.strings.get(cp.decls.get(c).name), version)
    }

    fn ty(&mut self, t: TypeId) -> TypeId {
        let cp = self.cp;
        if t.is_none() || !cp.types.contains(t) {
            return t;
        }
        match cp.types.get(t) {
            TypeData::Scalar(_) => t,
            TypeData::Nominal { decl, args } => {
                let d = self.decl(decl);
                let args: Vec<TypeId> = (cp.types.list(args).to_vec().into_iter())
                    .map(|a| self.ty(a))
                    .collect();
                self.b.applied(d, &args)
            }
            TypeData::TypeParam { decl } => {
                let d = self.decl(decl);
                self.b.program().decls.get(d).ty
            }
            TypeData::Nullable(inner) => {
                let inner = self.ty(inner);
                self.b.nullable(inner)
            }
            TypeData::Never(inner) => {
                let inner = self.ty(inner);
                self.b.never(inner)
            }
            TypeData::Function { .. } => {
                let sig = cp.types.signature(t).expect("a signature");
                let (params, optional) = (sig.params.to_vec(), sig.optional.to_vec());
                let (result, bubbles) = (sig.result, sig.bubbles);
                let params: Vec<TypeId> = params.into_iter().map(|p| self.ty(p)).collect();
                let result = self.ty(result);
                self.b
                    .function_type_with(&params, &optional, result, bubbles)
            }
        }
    }
}
