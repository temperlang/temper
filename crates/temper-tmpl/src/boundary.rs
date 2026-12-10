use crate::analysis::{fun_signature, walk_own, walk_owned};
use crate::decls::{DeclKind, Facts};
use crate::ids::{DeclId, NodeId, Span, StrId, TypeId};
use crate::qname::{QNames, is_external, library_of};
use crate::schema::{Family, Kind, Node};
use crate::types::TypeData;
use crate::{Builder, Kids, Program};
use std::collections::{HashMap, HashSet};

/// A core type whose values a backend's host may change in place, and
/// the connected functions that copy one crossing between host code and
/// Temper's, by their keys.
#[derive(Clone, Copy, Debug)]
pub struct HostMutable {
    /// The type's qname, as `core.type Bytes`.
    pub ty: &'static str,
    /// The copy of a value coming in from the host.
    pub copy_in: &'static str,
    /// The copy of a value going out to it, where the host may change
    /// values Temper keeps.
    pub copy_out: Option<&'static str>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Direction {
    In,
    Out,
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum Shape {
    Held(usize),
    Nullable(Box<Shape>),
    List(Box<Shape>),
}

impl Shape {
    fn entry(&self) -> usize {
        match self {
            Shape::Held(i) => *i,
            Shape::Nullable(inner) | Shape::List(inner) => inner.entry(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Abs {
    Var(DeclId),
    Ret(DeclId),
    Heap,
    Escape,
}

struct Types {
    held: Vec<Option<DeclId>>,
    list: Option<DeclId>,
    listed: Option<DeclId>,
}

impl Types {
    fn find(p: &Program, table: &[HostMutable]) -> Types {
        let qnames = QNames::derive(p);
        let named = |key: &str| {
            (p.decls.ids()).find(|&d| {
                p.decls.contains(d)
                    && matches!(p.decls.get(d).kind, DeclKind::Class | DeclKind::Interface)
                    && qnames.get(d).is_some_and(|q| q.to_string() == key)
            })
        };
        Types {
            held: table.iter().map(|h| named(h.ty)).collect(),
            list: named("core.type List"),
            listed: named("core.type Listed"),
        }
    }

    fn shape(&self, p: &Program, ty: TypeId) -> Option<Shape> {
        if !p.types.contains(ty) {
            return None;
        }
        match p.types.get(ty) {
            TypeData::Nominal { decl, args } => {
                if let Some(i) = self.held.iter().position(|&h| h == Some(decl)) {
                    return Some(Shape::Held(i));
                }
                let is_list = [self.list, self.listed].contains(&Some(decl));
                match p.types.list(args) {
                    [element] if is_list => Some(Shape::List(Box::new(self.shape(p, *element)?))),
                    _ => None,
                }
            }
            TypeData::Nullable(inner) => Some(Shape::Nullable(Box::new(self.shape(p, inner)?))),
            _ => None,
        }
    }
}

fn param_decls(p: &Program, params: Kids) -> Vec<DeclId> {
    (p.nodes.list(params).iter())
        .filter_map(|&n| match p.nodes.get(n) {
            Node::Param { decl } => Some(decl),
            _ => None,
        })
        .collect()
}

struct Flows<'p> {
    p: &'p Program,
    types: &'p Types,
    edges: HashMap<Abs, Vec<Abs>>,
    /// Values put into a container by a core member, each with the
    /// container: kept wherever the container may be kept state.
    stores: Vec<(Abs, Abs)>,
    params: HashMap<DeclId, Vec<DeclId>>,
}

impl<'p> Flows<'p> {
    fn of(p: &'p Program, types: &'p Types) -> Flows<'p> {
        let mut flows = Flows {
            p,
            types,
            edges: HashMap::new(),
            stores: Vec::new(),
            params: HashMap::new(),
        };
        for module in &p.modules {
            for root in module.roots() {
                flows.collect_params(root);
            }
        }
        for module in &p.modules {
            for root in module.roots() {
                flows.root(root, module.decl);
            }
        }
        // Edges into `Escape` leave what the heap reaches as it was.
        let heap = flows.reach([Abs::Heap]);
        for (from, into) in std::mem::take(&mut flows.stores) {
            if heap.contains(&into) {
                flows.edge(&[from], Abs::Escape);
            }
        }
        flows
    }

    fn collect_params(&mut self, id: NodeId) {
        match self.p.nodes.get(id) {
            Node::Function { decl, params, .. }
            | Node::Method { decl, params, .. }
            | Node::Test { decl, params, .. }
            | Node::FunctionLiteral { decl, params, .. }
            | Node::BodilessFunction { decl, params }
            | Node::AbstractMethod { decl, params } => {
                self.params.insert(decl, param_decls(self.p, params));
            }
            _ => {}
        }
        for &kid in self.p.nodes.kids(id) {
            self.collect_params(kid);
        }
    }

    fn edge(&mut self, from: &[Abs], to: Abs) {
        for &f in from {
            self.edges.entry(f).or_default().push(to);
        }
    }

    /// `from` put into each of `into`, which then holds it.
    fn store(&mut self, from: &[Abs], into: &[Abs]) {
        for &i in into {
            self.edge(from, i);
            self.stores.extend(from.iter().map(|&f| (f, i)));
        }
    }

    /// `from` given to each parameter of `f`.
    fn feed(&mut self, f: DeclId, from: &[Abs]) {
        for param in self.params[&f].clone() {
            self.edge(from, Abs::Var(param));
        }
    }

    fn root(&mut self, id: NodeId, module: DeclId) {
        match self.p.nodes.get(id) {
            Node::Function { decl, body, .. }
            | Node::Method { decl, body, .. }
            | Node::Test { decl, body, .. } => self.stmt(body, decl),
            Node::Class { members, .. } | Node::Interface { members, .. } => {
                for &member in self.p.nodes.list(members) {
                    self.root(member, module);
                }
            }
            _ => self.any(id, module),
        }
    }

    fn any(&mut self, id: NodeId, owner: DeclId) {
        match self.p.nodes.kind(id).family() {
            Family::Expr => drop(self.value(id, owner)),
            _ => self.stmt(id, owner),
        }
    }

    fn stmt(&mut self, id: NodeId, owner: DeclId) {
        match self.p.nodes.get(id) {
            Node::Let {
                local,
                init: Some(value),
            }
            | Node::Assign { local, value } => {
                let from = self.value(value, owner);
                self.edge(&from, Abs::Var(local));
            }
            Node::SetModuleLet { value, .. }
            | Node::InitLet { value, .. }
            | Node::InitStatic { value, .. }
            | Node::Yield { value: Some(value) } => {
                let from = self.value(value, owner);
                self.edge(&from, Abs::Escape);
            }
            Node::SetField { object, value, .. } => {
                self.value(object, owner);
                let from = self.value(value, owner);
                self.edge(&from, Abs::Escape);
            }
            Node::Return { value: Some(value) } => {
                let from = self.value(value, owner);
                self.edge(&from, Abs::Ret(owner));
            }
            _ => {
                for &kid in self.p.nodes.kids(id) {
                    self.any(kid, owner);
                }
            }
        }
    }

    fn values(&mut self, ids: &[NodeId], owner: DeclId) -> Vec<Abs> {
        let mut out = Vec::new();
        for &id in ids {
            out.extend(self.value(id, owner));
        }
        out
    }

    fn value(&mut self, id: NodeId, owner: DeclId) -> Vec<Abs> {
        let p = self.p;
        match p.nodes.get(id) {
            Node::Local { local } => vec![Abs::Var(local)],
            // A literal is a module's constant on some backends.
            Node::GetModuleLet { .. } | Node::GetStatic { .. } | Node::BytesLit { .. } => {
                vec![Abs::Heap]
            }
            Node::GetField { object, .. } => {
                self.value(object, owner);
                vec![Abs::Heap]
            }
            Node::CallFunction { callee, args, .. }
            | Node::New {
                ctor: callee, args, ..
            } => self.call(callee, None, p.nodes.list(args), owner),
            Node::CallMethod {
                method,
                receiver,
                args,
                ..
            } => self.call(method, Some(receiver), p.nodes.list(args), owner),
            Node::CallValue { callee, args, .. } => {
                self.value(callee, owner);
                let from = self.values(p.nodes.list(args), owner);
                self.edge(&from, Abs::Escape);
                vec![Abs::Heap]
            }
            Node::Await { promise, .. } => {
                self.value(promise, owner);
                vec![Abs::Heap]
            }
            Node::FunctionLiteral { decl, body, .. } => {
                let captured: Vec<Abs> = (p.decls.captures(decl).iter())
                    .map(|&c| Abs::Var(c))
                    .collect();
                self.edge(&captured, Abs::Escape);
                self.stmt(body, decl);
                Vec::new()
            }
            Node::Upcast { value }
            | Node::Downcast { value }
            | Node::As { value, .. }
            | Node::NonNull { value }
            | Node::AsNullable { value }
            | Node::ToFun { value }
            | Node::FromFun { value }
            | Node::Error {
                value: Some(value), ..
            } => self.value(value, owner),
            Node::IfValue { cond, then, els } => {
                self.value(cond, owner);
                self.values(&[then, els], owner)
            }
            Node::Coalesce { left, right } => self.values(&[left, right], owner),
            Node::OrElse { body, fallback } => self.values(&[body, fallback], owner),
            Node::BlockValue { stmts, value } => {
                for &s in p.nodes.list(stmts) {
                    self.stmt(s, owner);
                }
                self.value(value, owner)
            }
            Node::ListLit { items } => self.values(p.nodes.list(items), owner),
            _ => {
                for &kid in p.nodes.kids(id) {
                    self.any(kid, owner);
                }
                Vec::new()
            }
        }
    }

    /// Whether a call of `callee` runs a body the analysis has: the
    /// program's own function, method, or constructor, neither virtual nor
    /// connected.
    fn follows(&self, callee: DeclId) -> bool {
        let p = self.p;
        !is_external(p, callee)
            && !p.is_virtual(callee)
            && !p.decls.get(callee).facts.contains(Facts::CONNECTED)
            && self.params.contains_key(&callee)
    }

    /// The function that a function value given as an argument runs,
    /// where the analysis has its body: a literal's, or a followed
    /// function's that's referred to.
    fn callable(&self, id: NodeId) -> Option<DeclId> {
        match self.p.nodes.get(id) {
            Node::FunctionLiteral { decl, .. } => Some(decl),
            Node::FunctionRef { target } => self.follows(target).then_some(target),
            Node::ToFun { value } | Node::FromFun { value } => self.callable(value),
            _ => None,
        }
    }

    fn call(
        &mut self,
        callee: DeclId,
        receiver: Option<NodeId>,
        args: &[NodeId],
        owner: DeclId,
    ) -> Vec<Abs> {
        let p = self.p;
        let held = match receiver {
            Some(r) => self.value(r, owner),
            None => Vec::new(),
        };
        let given: Vec<Vec<Abs>> = args.iter().map(|&a| self.value(a, owner)).collect();
        if self.follows(callee) {
            self.edges_into_params(callee, &given);
            return match p.decls.get(callee).kind {
                DeclKind::Constructor => Vec::new(),
                _ => vec![Abs::Ret(callee)],
            };
        }
        let core = is_external(p, callee) && library_of(p, callee) == "core";
        match p.signature(callee).filter(|_| core) {
            Some(sig) => self.core_call(sig.params, sig.result, held, given, args),
            None => self.unfollowed(held, given, args),
        }
    }

    fn edges_into_params(&mut self, callee: DeclId, given: &[Vec<Abs>]) {
        let params = self.params[&callee].clone();
        for (from, &param) in given.iter().zip(&params) {
            self.edge(from, Abs::Var(param));
        }
    }

    /// A call of a core member: a `Bytes` argument keeps nothing, others
    /// are put into its receiver and may be in its result, and a function
    /// value given may run on any of them, what it returns put in too. One
    /// whose body the analysis doesn't have may keep them all.
    fn core_call(
        &mut self,
        params: &[TypeId],
        result: TypeId,
        held: Vec<Abs>,
        given: Vec<Vec<Abs>>,
        args: &[NodeId],
    ) -> Vec<Abs> {
        let p = self.p;
        let mut contained = held.clone();
        let mut runs = Vec::new();
        let mut unknown = false;
        for ((from, &ty), &arg) in given.iter().zip(params).zip(args) {
            if fun_signature(p, p.nodes.ty(arg)).is_some() {
                match self.callable(arg) {
                    Some(f) => runs.push(f),
                    None => unknown = true,
                }
            } else if !matches!(
                self.types.shape(p, ty),
                Some(Shape::Held(_) | Shape::Nullable(_))
            ) {
                self.store(from, &held);
                contained.extend(from);
            }
        }
        for &f in &runs {
            self.store(&[Abs::Ret(f)], &held);
            contained.push(Abs::Ret(f));
        }
        for &f in &runs {
            self.feed(f, &contained);
        }
        if unknown {
            self.edge(&contained, Abs::Escape);
            contained.push(Abs::Heap);
        }
        match p.types.get(result) {
            TypeData::Scalar(_) => Vec::new(),
            _ => contained,
        }
    }

    /// A call the analysis can't follow: of another library's, or
    /// virtual, or connected. What it's given escapes, a function value
    /// given may run on any of it or on what the callee keeps, its result
    /// escaping too, and the call's result may be kept state.
    fn unfollowed(&mut self, held: Vec<Abs>, given: Vec<Vec<Abs>>, args: &[NodeId]) -> Vec<Abs> {
        let mut all = held;
        all.extend(given.into_iter().flatten());
        self.edge(&all, Abs::Escape);
        all.push(Abs::Heap);
        for &arg in args {
            if let Some(f) = self.callable(arg) {
                self.feed(f, &all);
                self.edge(&[Abs::Ret(f)], Abs::Escape);
            }
        }
        vec![Abs::Heap]
    }

    fn reach(&self, from: impl IntoIterator<Item = Abs>) -> HashSet<Abs> {
        let mut seen: HashSet<Abs> = HashSet::new();
        let mut todo: Vec<Abs> = from.into_iter().collect();
        while let Some(a) = todo.pop() {
            if seen.insert(a) {
                todo.extend(self.edges.get(&a).into_iter().flatten().copied());
            }
        }
        seen
    }

    fn reaching(&self, to: Abs) -> HashSet<Abs> {
        let mut back: HashMap<Abs, Vec<Abs>> = HashMap::new();
        for (&from, tos) in &self.edges {
            for &t in tos {
                back.entry(t).or_default().push(from);
            }
        }
        let mut seen: HashSet<Abs> = HashSet::new();
        let mut todo = vec![to];
        while let Some(a) = todo.pop() {
            if seen.insert(a) {
                todo.extend(back.get(&a).into_iter().flatten().copied());
            }
        }
        seen
    }
}

struct Plan {
    node: NodeId,
    module: usize,
    /// The class or interface of a member.
    class: Option<NodeId>,
    copy_in: Vec<(usize, Shape)>,
    copy_out: Option<Shape>,
}

struct Field {
    class: NodeId,
    decl: DeclId,
    shape: Shape,
    get: bool,
    set: bool,
}

/// A call host code may implement, with what owns its locals, and the
/// arguments it copies out.
struct HostCall {
    node: NodeId,
    owner: DeclId,
    args: Vec<(usize, Shape)>,
}

/// Where the program uses what the lowering changes, found in one walk
/// before it changes anything. Its nodes keep their ids through the
/// lowering, which rewrites them in place.
#[derive(Default)]
struct Sites {
    /// The modules that call or refer to each function, by index.
    callers: HashMap<DeclId, Vec<usize>>,
    /// The roots that each method is called in.
    method_roots: HashMap<DeclId, Vec<NodeId>>,
    /// Each field's reads and writes, with the roots they're in.
    field_uses: HashMap<DeclId, Vec<(NodeId, NodeId)>>,
    host_calls: Vec<HostCall>,
}

struct Analysis<'a> {
    p: &'a Program,
    table: &'a [HostMutable],
    types: &'a Types,
    escaping: HashSet<Abs>,
    kept: HashSet<Abs>,
}

impl Analysis<'_> {
    fn copies_out(&self, shape: &Shape) -> bool {
        self.table[shape.entry()].copy_out.is_some()
    }

    fn plan(
        &self,
        node: NodeId,
        module: usize,
        class: Option<NodeId>,
        decl: DeclId,
        params: Kids,
    ) -> Option<Plan> {
        let p = self.p;
        let copy_in: Vec<(usize, Shape)> = (param_decls(p, params).into_iter().enumerate())
            .filter(|&(_, param)| self.escaping.contains(&Abs::Var(param)))
            .filter_map(|(i, param)| Some((i, self.types.shape(p, p.decls.get(param).ty)?)))
            .collect();
        let result = p.signature(decl)?.result;
        let copy_out = (self.types.shape(p, result))
            .filter(|s| self.copies_out(s) && self.kept.contains(&Abs::Ret(decl)));
        (!copy_in.is_empty() || copy_out.is_some()).then_some(Plan {
            node,
            module,
            class,
            copy_in,
            copy_out,
        })
    }

    fn plans(&self) -> Vec<Plan> {
        let p = self.p;
        let mut plans = Vec::new();
        for (m, module) in p.modules.iter().enumerate() {
            for &item in &module.items {
                match p.nodes.get(item) {
                    Node::Function { decl, params, .. } if is_host_facing(p, decl, false) => {
                        plans.extend(self.plan(item, m, None, decl, params));
                    }
                    Node::Class { decl, members } | Node::Interface { decl, members }
                        if p.decls.get(decl).facts.contains(Facts::EXPORTED) =>
                    {
                        for &member in p.nodes.list(members) {
                            if let Node::Method { decl, params, .. }
                            | Node::Function { decl, params, .. } = p.nodes.get(member)
                                && is_host_facing(p, decl, true)
                            {
                                plans.extend(self.plan(member, m, Some(item), decl, params));
                            }
                        }
                    }
                    _ => {}
                }
            }
        }
        plans
    }

    fn public_fields(&self) -> Vec<Field> {
        let p = self.p;
        let mut found = Vec::new();
        for module in &p.modules {
            for &item in &module.items {
                if let Node::Class {
                    decl: class,
                    members,
                } = p.nodes.get(item)
                {
                    let exported = p.decls.get(class).facts.contains(Facts::EXPORTED);
                    for &member in p.nodes.list(members).iter().filter(|_| exported) {
                        if let Node::Field { decl } = p.nodes.get(member) {
                            let facts = p.decls.get(decl).facts;
                            let public = !facts.contains(Facts::PRIVATE)
                                && !facts.contains(Facts::PROTECTED);
                            let shape = self.types.shape(p, p.decls.get(decl).ty);
                            let get = shape.as_ref().is_some_and(|s| self.copies_out(s));
                            let set = facts.contains(Facts::VAR) && shape.is_some();
                            if let Some(shape) = shape.filter(|_| public && (get || set)) {
                                found.push(Field {
                                    class: item,
                                    decl,
                                    shape,
                                    get,
                                    set,
                                });
                            }
                        }
                    }
                }
            }
        }
        found
    }

    /// The arguments a call of `method` copies out, if host code may
    /// implement it: a virtual method of the program's own exported
    /// interface.
    fn copied_out_args(&self, method: DeclId) -> Vec<(usize, Shape)> {
        let p = self.p;
        let owner = p.decls.get(method).owner;
        let host_implemented = p.is_virtual(method)
            && !is_external(p, method)
            && p.decls.get(owner).facts.contains(Facts::EXPORTED);
        (p.signature(method))
            .filter(|_| host_implemented)
            .map(|sig| sig.params)
            .unwrap_or_default()
            .iter()
            .enumerate()
            .filter_map(|(i, &ty)| Some((i, self.types.shape(p, ty)?)))
            .filter(|(_, s)| self.copies_out(s))
            .collect()
    }

    fn sites(&self) -> Sites {
        let p = self.p;
        let mut sites = Sites::default();
        for (m, module) in p.modules.iter().enumerate() {
            for root in module.roots() {
                walk_owned(
                    p,
                    root,
                    module.decl,
                    &mut |id, owner| match p.nodes.get(id) {
                        Node::CallFunction { callee: d, .. } | Node::FunctionRef { target: d } => {
                            sites.callers.entry(d).or_default().push(m);
                        }
                        Node::CallMethod { method, .. } => {
                            sites.method_roots.entry(method).or_default().push(root);
                            let args = self.copied_out_args(method);
                            if !args.is_empty() {
                                sites.host_calls.push(HostCall {
                                    node: id,
                                    owner,
                                    args,
                                });
                            }
                        }
                        Node::GetField { field, .. } | Node::SetField { field, .. } => {
                            sites.field_uses.entry(field).or_default().push((id, root));
                        }
                        _ => {}
                    },
                );
            }
        }
        sites
    }
}

/// The program with values of `table`'s types copied where they cross
/// to or from host code and Temper keeps them: arguments of exported
/// functions and public methods that escape, results kept elsewhere,
/// arguments of calls host code may implement, and public fields, through
/// accessors. `None` where nothing changes.
pub fn lower(p: &Program, table: &[HostMutable]) -> Option<Program> {
    let types = Types::find(p, table);
    if types.held.iter().all(Option::is_none) {
        return None;
    }
    let flows = Flows::of(p, &types);
    let escaping = flows.reaching(Abs::Escape);
    let escaping_vars = (escaping.iter()).filter(|a| matches!(a, Abs::Var(_)));
    let kept = flows.reach([Abs::Heap].into_iter().chain(escaping_vars.copied()));
    let analysis = Analysis {
        p,
        table,
        types: &types,
        escaping,
        kept,
    };
    let plans = analysis.plans();
    let sites = analysis.sites();
    let fields = analysis.public_fields();
    if plans.is_empty() && sites.host_calls.is_empty() && fields.is_empty() {
        return None;
    }
    let mut b = Builder::from_program(p.clone());
    let mut copies = Copies {
        table,
        held: types.held.clone(),
        list: types.list,
        listed: types.listed,
        declared: HashMap::new(),
        map: None,
    };
    for call in &sites.host_calls {
        copy_call_args(&mut b, &mut copies, call);
    }
    let mut wrappers: Vec<(&Plan, NodeId)> = Vec::new();
    for plan in plans.iter().rev() {
        match copies_in_body(b.program(), decl_of(b.program(), plan.node)) {
            true => copy_in_body(&mut b, &mut copies, plan),
            false => {
                let wrapper = wrap(&mut b, &mut copies, plan, &sites);
                wrappers.push((plan, wrapper));
            }
        }
    }
    for (plan, wrapper) in wrappers {
        place_wrapper(&mut b, plan, wrapper);
    }
    for field in &fields {
        accessors(&mut b, &mut copies, field, &sites);
    }
    b.renumber();
    Some(b.finish())
}

/// Whether a function or member copies in its own body rather than in a
/// wrapper: a constructor or a generic function, which a wrapper can't
/// stand for yet, or an interface's member, whose implementations
/// override it by name, which a wrapper would take.
fn copies_in_body(p: &Program, decl: DeclId) -> bool {
    !p.decls.type_params(decl).is_empty()
        || p.decls.get(decl).kind == DeclKind::Constructor
        || p.is_virtual(decl)
}

fn accessors(b: &mut Builder, copies: &mut Copies, field: &Field, sites: &Sites) {
    let p = b.program();
    let f = *p.decls.get(field.decl);
    let name = p.name(field.decl).to_string();
    let class_ty = p.decls.get(f.owner).ty;
    let span = p.nodes.span(field.class);
    let stored = b.program_mut().strings.intern(&format!("{name}Stored"));
    b.program_mut().decls.get_mut(field.decl).name = stored;
    b.add_facts(field.decl, Facts(Facts::PRIVATE.0 | Facts::COMPILER_MADE.0));
    let getter_ty = b.function_type(&[], f.ty, false);
    let getter = b.declare(DeclKind::Getter, &name, f.owner, getter_ty);
    b.set_decl_spans(getter, f.span, f.name_span);
    let this = b.this(class_ty);
    let read = b.get_field(field.decl, this);
    b.set_span(this, span, true);
    b.set_span(read, span, true);
    let mut stmts = Vec::new();
    let value = match field.get {
        true => {
            let (set, read) = rereadable(b, read, &field.shape, getter, span);
            stmts.extend(set);
            copied(b, copies, &field.shape, Direction::Out, read, getter, span)
        }
        false => read,
    };
    stmts.push(b.return_stmt(Some(value)));
    let body = b.block(&stmts);
    let mut made = vec![stmts[stmts.len() - 1], body];
    let mut added = vec![b.method(getter, &[], body)];
    let mut setter = None;
    if field.set {
        let setter_ty = b.function_type(&[f.ty], TypeId::VOID, false);
        let decl = b.declare(DeclKind::Setter, &name, f.owner, setter_ty);
        b.set_decl_spans(decl, f.span, f.name_span);
        let param = b.declare(DeclKind::Param, "value", decl, f.ty);
        b.set_decl_spans(param, f.span, f.name_span);
        let param_node = b.param(param);
        let read = b.local(param);
        b.set_span(read, span, true);
        let value = copied(b, copies, &field.shape, Direction::In, read, decl, span);
        let this = b.this(class_ty);
        let set = b.set_field(field.decl, this, value);
        let body = b.block(&[set]);
        made.extend([param_node, this, set, body]);
        added.push(b.method(decl, &[param_node], body));
        setter = Some(decl);
    }
    for &node in made.iter().chain(&added) {
        b.set_span(node, span, true);
    }
    let (class, mut members) = match b.program().nodes.get(field.class) {
        Node::Class { decl, members } => (decl, b.program().nodes.list(members).to_vec()),
        _ => unreachable!("a field's class"),
    };
    let at = (members.iter())
        .position(
            |&m| matches!(b.program().nodes.get(m), Node::Field { decl } if decl == field.decl),
        )
        .expect("the field among its class's members");
    members.splice(at + 1..at + 1, added);
    let made = b.class(class, &members);
    b.replace_with(field.class, made);
    accessed_elsewhere(b, field, getter, setter, sites);
}

fn accessed_elsewhere(
    b: &mut Builder,
    field: &Field,
    getter: DeclId,
    setter: Option<DeclId>,
    sites: &Sites,
) {
    let uses = sites.field_uses.get(&field.decl).into_iter().flatten();
    for &(id, _) in uses.filter(|&&(_, root)| root != field.class) {
        let made = match b.program().nodes.get(id) {
            Node::GetField { object, .. } => b.call_method(getter, object, &[]),
            Node::SetField { object, value, .. } => {
                let setter = setter.expect("a field set elsewhere is a var");
                let call = b.call_method(setter, object, &[value]);
                let span = b.program().nodes.span(id);
                b.set_span(call, span, true);
                b.expr_statement(call)
            }
            _ => unreachable!("a field's access"),
        };
        b.replace_with(id, made);
    }
}

fn is_host_facing(p: &Program, decl: DeclId, member: bool) -> bool {
    let facts = p.decls.get(decl).facts;
    let reachable = match member {
        true => !facts.contains(Facts::PRIVATE) && !facts.contains(Facts::PROTECTED),
        false => facts.contains(Facts::EXPORTED),
    };
    reachable && !facts.contains(Facts::CONNECTED)
}

fn decl_of(p: &Program, node: NodeId) -> DeclId {
    match p.nodes.get(node) {
        Node::Function { decl, .. } | Node::Method { decl, .. } => decl,
        _ => unreachable!("a function or method"),
    }
}

struct Copies<'t> {
    table: &'t [HostMutable],
    held: Vec<Option<DeclId>>,
    list: Option<DeclId>,
    listed: Option<DeclId>,
    declared: HashMap<&'static str, DeclId>,
    map: Option<DeclId>,
}

impl Copies<'_> {
    fn connection(&mut self, b: &mut Builder, entry: usize, direction: Direction) -> DeclId {
        let h = self.table[entry];
        let key = match direction {
            Direction::In => h.copy_in,
            Direction::Out => h
                .copy_out
                .expect("copied out only where the host changes values"),
        };
        if let Some(&d) = self.declared.get(key) {
            return d;
        }
        let class = self.held[entry].expect("a type the program has");
        let library = b.program().decls.get(class).owner;
        let name = (key.rsplit('.').next())
            .and_then(|n| n.strip_suffix("()"))
            .expect("a connected function's key, as `core.f()`");
        let ty = b.program().decls.get(class).ty;
        let sig = b.function_type(&[ty], ty, false);
        let decl = b.declare(DeclKind::Function, name, library, sig);
        b.set_connected(decl, &[]);
        b.set_param_names(decl, &["value"]);
        self.declared.insert(key, decl);
        decl
    }

    fn listed_map(&mut self, b: &mut Builder) -> DeclId {
        if let Some(d) = self.map {
            return d;
        }
        let list = self.list.expect("core's List, as a list's type names it");
        let listed = self.listed.expect("core's Listed, which List extends");
        let p = b.program();
        let library = p.decls.get(list).owner;
        let found = (p.decls.ids()).find(|&d| {
            p.decls.contains(d)
                && p.decls.get(d).owner == library
                && p.decls.get(d).kind == DeclKind::Function
                && p.name(d) == "listedMap"
        });
        let decl = match found {
            Some(d) => d,
            None => {
                let decl = b.declare(DeclKind::Function, "listedMap", library, TypeId::NONE);
                let t = b.declare_type_param("T", decl, &[]);
                let o = b.declare_type_param("O", decl, &[]);
                b.set_type_params(decl, &[t, o]);
                let (t, o) = (b.program().decls.get(t).ty, b.program().decls.get(o).ty);
                let from = b.applied(listed, &[t]);
                let transform = b.function_type(&[t], o, false);
                let to = b.applied(list, &[o]);
                let sig = b.function_type(&[from, transform], to, false);
                b.set_decl_type(decl, sig);
                b.set_connected(decl, &[]);
                b.set_param_names(decl, &["listed", "transform"]);
                decl
            }
        };
        self.map = Some(decl);
        decl
    }
}

/// `value` copied as `shape` says; a nullable one must be a local
/// ([`rereadable`]), as it's read twice.
fn copied(
    b: &mut Builder,
    copies: &mut Copies,
    shape: &Shape,
    direction: Direction,
    value: NodeId,
    owner: DeclId,
    span: Span,
) -> NodeId {
    let made = match shape {
        Shape::Held(entry) => {
            let copy = copies.connection(b, *entry, direction);
            vec![b.call(copy, &[value])]
        }
        Shape::Nullable(inner) => {
            let ty = b.program().nodes.ty(value);
            let local = DeclId(b.program().nodes.slots(value).0);
            let check = b.is_null(value);
            let null = b.null(ty);
            let again = b.local(local);
            let present = b.non_null(again);
            let copy = copied(b, copies, inner, direction, present, owner, span);
            let back = b.as_nullable(copy);
            let choice = b.if_value(ty, check, null, back);
            vec![again, present, back, null, check, choice]
        }
        Shape::List(inner) => {
            let ty = b.program().nodes.ty(value);
            let element = match b.program().types.get(ty) {
                TypeData::Nominal { args, .. } => b.program().types.list(args)[0],
                _ => unreachable!("a list's type"),
            };
            let map = copies.listed_map(b);
            let listed = copies.listed.expect("core's Listed, which List extends");
            let listed = b.applied(listed, &[element]);
            let mut made = Vec::new();
            let from = match ty == listed {
                true => value,
                false => {
                    let up = b.upcast(listed, value);
                    made.push(up);
                    up
                }
            };
            let lambda_ty = b.function_type(&[element], element, false);
            let lambda = b.declare_made(DeclKind::Lambda, &["copy"], owner, lambda_ty);
            b.set_decl_spans(lambda, span, span);
            b.set_captures(lambda, &[]);
            let param = b.declare_made(DeclKind::Param, &["element"], lambda, element);
            b.set_decl_spans(param, span, span);
            let param_node = b.param(param);
            let each = b.local(param);
            let copy = copied(b, copies, inner, direction, each, lambda, span);
            let ret = b.return_stmt(Some(copy));
            let body = b.block(&[ret]);
            let literal = b.function_literal(lambda_ty, lambda, &[param_node], body);
            let call = b.call_generic(map, &[element, element], &[from, literal]);
            made.extend([each, ret, body, param_node, literal, call]);
            if b.program().nodes.ty(call) != ty {
                made.push(b.upcast(ty, call));
            }
            made
        }
    };
    for &node in &made {
        b.set_span(node, span, true);
    }
    *made.last().unwrap()
}

/// `value` as something [`copied`] may read twice: a nullable one that
/// isn't a local put in one first, by the statement returned.
fn rereadable(
    b: &mut Builder,
    value: NodeId,
    shape: &Shape,
    owner: DeclId,
    span: Span,
) -> (Option<NodeId>, NodeId) {
    let simple = b.program().nodes.kind(value) == Kind::Local;
    match shape {
        Shape::Nullable(_) if !simple => {
            let ty = b.program().nodes.ty(value);
            let local = b.declare_made(DeclKind::Local, &["value"], owner, ty);
            b.set_decl_spans(local, span, span);
            let set = b.let_stmt(local, Some(value));
            let read = b.local(local);
            b.set_span(set, span, true);
            b.set_span(read, span, true);
            (Some(set), read)
        }
        _ => (None, value),
    }
}

/// Copies out a host-implemented call's arguments, each where it is, so
/// they run in their order.
fn copy_call_args(b: &mut Builder, copies: &mut Copies, call: &HostCall) {
    let span = b.program().nodes.span(call.node);
    let mut kids = b.program().nodes.kids(call.node).to_vec();
    for (i, shape) in &call.args {
        let arg = kids[i + 1];
        let ty = b.program().nodes.ty(arg);
        let (set, read) = rereadable(b, arg, shape, call.owner, span);
        let copy = copied(b, copies, shape, Direction::Out, read, call.owner, span);
        kids[i + 1] = match set {
            Some(set) => {
                let value = b.block_value(ty, &[set], copy);
                b.set_span(value, span, true);
                value
            }
            None => copy,
        };
    }
    let n = &b.program().nodes;
    let (kind, ty, slots, flags) = (
        n.kind(call.node),
        n.ty(call.node),
        n.slots(call.node),
        n.flags(call.node),
    );
    let made = b.raw(kind, ty, slots, flags, &kids);
    b.replace_with(call.node, made);
}

fn wrap(b: &mut Builder, copies: &mut Copies, plan: &Plan, sites: &Sites) -> NodeId {
    let item = plan.node;
    let (decl, params, method) = match b.program().nodes.get(item) {
        Node::Function { decl, params, .. } => (decl, params, false),
        Node::Method { decl, params, .. } => (decl, params, true),
        _ => unreachable!("wrapping a function or method"),
    };
    let p = b.program();
    let d = *p.decls.get(decl);
    let name = p.name(decl).to_string();
    let params = param_decls(p, params);
    let span = p.nodes.span(item);
    let calls_in = |m: &usize| *m != plan.module;
    let imported = !method
        && sites
            .callers
            .get(&decl)
            .is_some_and(|ms| ms.iter().any(calls_in));
    let outside = |r: &NodeId| Some(*r) != plan.class;
    let own = method
        && !sites
            .method_roots
            .get(&decl)
            .is_some_and(|rs| rs.iter().any(outside));
    let wrapper = b.declare(d.kind, &name, d.owner, d.ty);
    let api = Facts(Facts::EXPORTED.0 | Facts::KEEP.0 | Facts::KEEP_TEST.0);
    b.add_facts(wrapper, Facts(d.facts.0 & api.0));
    b.set_decl_spans(wrapper, d.span, d.name_span);
    if !d.doc.is_none() {
        let doc = b.program().strings.get(d.doc).to_string();
        b.set_doc(wrapper, &doc);
    }
    // The wrapper is what host code knew by this qname.
    b.program_mut().decls.get_mut(wrapper).qname = d.qname;
    b.program_mut().decls.get_mut(decl).qname = StrId::NONE;
    b.remove_facts(decl, api);
    if imported {
        b.add_facts(decl, Facts::EXPORTED);
    }
    if own {
        b.add_facts(decl, Facts::PRIVATE);
    }
    b.add_facts(decl, Facts::COMPILER_MADE);
    let inner_name = b.program_mut().strings.intern(&format!("{name}Inner"));
    b.program_mut().decls.get_mut(decl).name = inner_name;
    let mut param_nodes = Vec::new();
    let mut args = Vec::new();
    for (i, &old) in params.iter().enumerate() {
        let o = *b.program().decls.get(old);
        let pname = b.program().name(old).to_string();
        let new = b.declare(DeclKind::Param, &pname, wrapper, o.ty);
        b.add_facts(new, Facts(o.facts.0 & Facts::OPTIONAL.0));
        b.set_decl_spans(new, o.span, o.name_span);
        let param = b.param(new);
        b.set_span(param, span, true);
        param_nodes.push(param);
        let read = b.local(new);
        b.set_span(read, span, true);
        let arg = match plan.copy_in.iter().find(|(at, _)| *at == i) {
            Some((_, shape)) => copied(b, copies, shape, Direction::In, read, wrapper, span),
            None => read,
        };
        args.push(arg);
    }
    let call = match method {
        true => {
            let class_ty = b.program().decls.get(d.owner).ty;
            let this = b.this(class_ty);
            b.set_span(this, span, true);
            b.call_method(decl, this, &args)
        }
        false => b.call(decl, &args),
    };
    b.set_span(call, span, true);
    let result = b.program().signature(decl).unwrap().result;
    let mut stmts = Vec::new();
    match (result, &plan.copy_out) {
        (TypeId::VOID, _) => stmts.push(b.expr_statement(call)),
        (_, None) => stmts.push(b.return_stmt(Some(call))),
        (_, Some(shape)) => {
            let (set, read) = rereadable(b, call, shape, wrapper, span);
            stmts.extend(set);
            let out = copied(b, copies, shape, Direction::Out, read, wrapper, span);
            stmts.push(b.return_stmt(Some(out)));
        }
    }
    for &s in &stmts {
        b.set_span(s, span, true);
    }
    let body = b.block(&stmts);
    b.set_span(body, span, true);
    let node = match method {
        true => b.method(wrapper, &param_nodes, body),
        false => b.function(wrapper, &param_nodes, body),
    };
    b.set_span(node, span, false);
    node
}

fn place_wrapper(b: &mut Builder, plan: &Plan, wrapper: NodeId) {
    let Some(class) = plan.class else {
        let items = &mut b.program_mut().modules[plan.module].items;
        let at = items.iter().position(|&i| i == plan.node).unwrap();
        items.insert(at + 1, wrapper);
        return;
    };
    let p = b.program();
    let (decl, mut members) = match p.nodes.get(class) {
        Node::Class { decl, members } | Node::Interface { decl, members } => {
            (decl, p.nodes.list(members).to_vec())
        }
        _ => unreachable!("a member's class"),
    };
    let at = members.iter().position(|&i| i == plan.node).unwrap();
    members.insert(at + 1, wrapper);
    let made = b.class(decl, &members);
    b.replace_with(class, made);
}

fn copy_in_body(b: &mut Builder, copies: &mut Copies, plan: &Plan) {
    let member = plan.node;
    let (decl, params, body) = match b.program().nodes.get(member) {
        Node::Method { decl, params, body } | Node::Function { decl, params, body } => {
            (decl, params, body)
        }
        _ => unreachable!("a member with a body"),
    };
    let span = b.program().nodes.span(member);
    let params = param_decls(b.program(), params);
    let mut stmts = Vec::new();
    for (i, shape) in &plan.copy_in {
        let param = params[*i];
        b.add_facts(param, Facts::VAR);
        let read = b.local(param);
        b.set_span(read, span, true);
        let value = copied(b, copies, shape, Direction::In, read, decl, span);
        let set = b.assign(param, value);
        b.set_span(set, span, true);
        stmts.push(set);
    }
    if let Some(shape) = &plan.copy_out {
        let mut returns = Vec::new();
        walk_own(b.program(), body, &mut |id| {
            if let Node::Return { value: Some(value) } = b.program().nodes.get(id) {
                returns.push((id, value));
            }
        });
        for (ret, value) in returns {
            let span = b.program().nodes.span(ret);
            let (set, read) = rereadable(b, value, shape, decl, span);
            let out = copied(b, copies, shape, Direction::Out, read, decl, span);
            let made = b.return_stmt(Some(out));
            b.set_span(made, span, true);
            let replacement = match set {
                Some(set) => {
                    let block = b.block(&[set, made]);
                    b.set_span(block, span, true);
                    block
                }
                None => made,
            };
            b.replace_with(ret, replacement);
        }
    }
    let Node::Block { stmts: old } = b.program().nodes.get(body) else {
        unreachable!("a body is a block");
    };
    stmts.extend_from_slice(b.program().nodes.list(old));
    let made = b.block(&stmts);
    b.replace_with(body, made);
}
