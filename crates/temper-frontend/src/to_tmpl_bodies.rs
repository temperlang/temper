use super::{Member, Translator, Tx};
use crate::core::{self, MEMBER_CONNECTED, MEMBER_STATIC, ROLE_GETTER, ROLE_MASK, ROLE_METHOD};
use crate::library::Library;
use crate::project::source_kind;
use crate::settle::settle;
use std::collections::HashSet;
use std::sync::{Arc, OnceLock};
use temper_syntax::tree::{NodeId as FNode, NodeKind};
use temper_tmpl::core_bodies::CoreBodies;
use temper_tmpl::{DeclId, DeclKind, Node, NodeId, TypeId};

/// Core's members' Temper bodies as tmpl, translated once and shared.
pub fn core_bodies() -> Arc<CoreBodies> {
    static BODIES: OnceLock<Arc<CoreBodies>> = OnceLock::new();
    BODIES.get_or_init(|| Arc::new(translate())).clone()
}

fn translate() -> CoreBodies {
    let mut library = Library::new();
    for (path, text) in crate::corelib::SOURCES {
        library.add_file(&format!("core/{path}"), text, source_kind(path));
    }
    let settled = settle(library);
    let mut t = Translator::new(&settled, "temper-core-bodies", false);
    let module = t.b.module("temper-core-bodies");
    t.module = module;
    t.owner = module;
    let tops: Vec<FNode> = (settled.modules.iter())
        .flat_map(|m| m.top_levels.iter().copied())
        .collect();
    let mut failed = HashSet::new();
    let private: Vec<FNode> = (tops.iter().copied())
        .filter(|&top| t.is_private_function(top))
        .collect();
    for &top in &private {
        if t.attempt(|t| t.declare_top_level(top)).is_err() {
            failed.insert(top);
        }
    }
    let mut failed_decls = HashSet::new();
    for &top in &private {
        let Some(&decl) = t.decls.get(&top).filter(|_| !failed.contains(&top)) else {
            continue;
        };
        match t.attempt(|t| t.function(top, decl)) {
            Ok(item) => t.b.add_item(module, item),
            Err(_) => {
                failed_decls.insert(decl);
            }
        }
    }
    let mut bodies = Vec::new();
    for &top in &tops {
        if t.kind(top) != NodeKind::Class {
            continue;
        }
        let (name, _, members) = core::class_parts(&settled.library.tree, top);
        let class = t.name_of(name).to_string();
        for &m in members {
            if core::member_fn(&settled.library.tree, m).is_none() {
                continue;
            }
            let Ok((member, f, item)) = t.attempt(|t| t.member_body(module, &class, m)) else {
                continue;
            };
            let p = t.b.program();
            let mut calls_failed = false;
            temper_tmpl::analysis::walk(p, item, &mut |id| {
                if let Node::CallFunction { callee, .. } = p.nodes.get(id) {
                    calls_failed |= failed_decls.contains(&callee);
                }
            });
            if !calls_failed {
                t.b.add_item(module, item);
                bodies.push((member, f));
            }
        }
    }
    let init = t.b.block(&[]);
    t.b.set_init(module, init);
    CoreBodies::new(t.b.finish(), &bodies)
}

impl Translator<'_> {
    fn attempt<T>(&mut self, f: impl FnOnce(&mut Self) -> Tx<T>) -> Tx<T> {
        let (owner, result, catching) = (self.owner, self.result, self.catching.len());
        let done = f(self);
        self.owner = owner;
        self.result = result;
        self.catching.truncate(catching);
        self.this_param = None;
        done
    }

    fn is_private_function(&self, top: FNode) -> bool {
        self.kind(top) == NodeKind::Let
            && self.data(top) & MEMBER_CONNECTED == 0
            && !self.is_exported(top)
            && core::member_fn(&self.s.library.tree, top).is_some()
    }

    fn member_body(
        &mut self,
        module: DeclId,
        class: &str,
        m: FNode,
    ) -> Tx<(DeclId, DeclId, NodeId)> {
        let tree = &self.s.library.tree;
        let f = core::member_fn(tree, m).unwrap();
        let data = self.data(m);
        if !matches!(data & ROLE_MASK, ROLE_METHOD | ROLE_GETTER) {
            return self.not_yet(m, "a core member's body of another kind");
        }
        if !core::type_params(tree, f).is_empty() {
            return self.not_yet(m, "a generic core member's body");
        }
        let name = self.name_of(self.children(m)[0]).to_string();
        let (Some(owner), Some(member)) = (
            self.core_decl(class),
            self.core_decl(&format!("{class}.{name}")),
        ) else {
            return self.not_yet(m, "a core member core's fixture lacks");
        };
        if !self.b.program().decls.type_params(owner).is_empty() {
            return self.not_yet(m, "a generic core class's member's body");
        }
        let class_ty = self.b.program().decls.get(owner).ty;
        let sig = self.signature(f)?;
        let mut hint = class[..1].to_ascii_lowercase() + &class[1..];
        hint.push_str(&name[..1].to_ascii_uppercase());
        hint.push_str(&name[1..]);
        let d = (self.b).declare_made(DeclKind::Function, &[&hint], module, sig);
        let receiver = (data & MEMBER_STATIC == 0).then(|| {
            let name = class[..1].to_ascii_lowercase() + &class[1..];
            self.b.declare(DeclKind::Param, &name, d, class_ty)
        });
        self.this_param = receiver;
        let result = self
            .b
            .program()
            .signature(d)
            .map_or(TypeId::NONE, |s| s.result);
        let (mut params, body) = self.function_parts_with(f, d, result)?;
        if let Some(receiver) = receiver {
            let program = self.b.program();
            let s = program.signature(d).unwrap();
            let types: Vec<TypeId> = [class_ty]
                .into_iter()
                .chain(s.params.iter().copied())
                .collect();
            let optional: Vec<bool> = [false]
                .into_iter()
                .chain(s.optional.iter().copied())
                .collect();
            let (result, bubbles) = (s.result, s.bubbles);
            let sig = self
                .b
                .function_type_with(&types, &optional, result, bubbles);
            self.b.set_decl_type(d, sig);
            params.insert(0, self.b.param(receiver));
        }
        Ok((member, d, self.b.function(d, &params, body)))
    }

    pub(super) fn core_member(&mut self, m: FNode) -> Option<Member> {
        let class = self.owner_class(m)?;
        if !self
            .s
            .library
            .in_core(self.s.library.tree.span(class).start)
        {
            return None;
        }
        let class = self.name_of(self.children(class)[0]).to_string();
        let name = self.name_of(self.children(m)[0]).to_string();
        let d = self.core_decl(&format!("{class}.{name}"))?;
        Some(match self.b.program().decls.get(d).kind {
            DeclKind::Field | DeclKind::StaticField => Member::Field(d),
            DeclKind::Function => Member::Static(d),
            _ => Member::Method(d),
        })
    }
}
