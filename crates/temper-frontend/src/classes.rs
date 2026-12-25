//! `class` and `interface`: the macro that lowers a declaration into a
//! `Class` node ([`crate::core`]), and the settle step that gives it a scope.
//!
//! A class's body is read by its shape, not expanded as code: `x: T = v`
//! and `@var` declare fields, `name(params): T { body }` a method, `get` and
//! `set` a property's accessors and `constructor(...)` a constructor, each
//! maybe decorated with a visibility or `static`. Header parameters, as in
//! `class C(public x: String)`, are fields set by the implied constructor.
//!
//! The class's scope holds its members, after a synthetic `this`, then
//! the members it inherits; it's complete once made, or with supertypes,
//! once theirs are ([`Settle::inherit`]), so members may use each other in
//! any order. A bare member name inside the class means that member of
//! `this`. Checks against the supertypes, and of members' visibility,
//! follow Kotlin Temper's; private members are usable in their class, on
//! any instance, which the interpreter checks.
//!
//! An object literal, `{ a: 1, b }`, is a constructor call with named
//! arguments, `new void(\a 1, \b b)`, lowered by
//! [`Settle::object_literal`], once its class is known. One with a spread,
//! `{ ...old, a: 1 }`, is `new void(\... old, \a 1)`, which typing lowers.

use crate::builtins::{Builtin, Function, Macro};
use crate::core::{
    CLASS_AUTO_EQ, CLASS_CONNECTED, CLASS_CONNECTED_LIST, CLASS_DATA, CLASS_FUN, CLASS_INTERFACE,
    CLASS_SEALED, FN_NO_BODY, FN_OUT_TYPE, LET_INIT, LET_VAR, MEMBER_CONNECTED, MEMBER_NO_PROPERTY,
    MEMBER_OPERATOR_CMP, MEMBER_OPERATOR_EQ, MEMBER_PRIVATE, MEMBER_PROTECTED, MEMBER_PUBLIC,
    MEMBER_STATIC, ROLE_CONSTRUCTOR, ROLE_GETTER, ROLE_MASK, ROLE_METHOD, ROLE_PARAM, ROLE_SETTER,
    TYPE_PARAMS_SHIFT, class_parts, fn_parts, let_parts, member_fn, type_params,
};
use crate::library::{DataRule, FunRule, Level, Message};
use crate::scope::{ScopeId, ScopeKind, SymbolId, SymbolKind};
use crate::settle::{Fact, Settle};
use temper_syntax::ast::{Builtin as SyntaxBuiltin, Value};
use temper_syntax::names::NameId;
use temper_syntax::tree::{NodeId, NodeKind, Span};

/// What placing an object literal's values did ([`Settle::place_literal`]).
pub(crate) enum Placed {
    /// The call is `new C(…)` now, in place.
    InPlace,
    /// It's an error node.
    Error,
    /// It's a block, `do { let t1 = b; let t2 = a; new C(t2, t1) }`, as its
    /// values run in an order other than the parameters': each
    /// temporary's `let`, with its use.
    Block(Vec<(NodeId, NodeId)>),
}

impl Settle {
    /// `class C(params) extends S { members }` is `class \word ^C params...
    /// \super S fn { members }`; `interface` is the same without params.
    pub(crate) fn expand_class(&mut self, call: NodeId, args: &[NodeId], m: Macro) -> bool {
        let [word, name, rest @ ..] = args else {
            return false;
        };
        if self.symbol_text(*word) != Some("word")
            || self.lib.tree.kind(*name) != NodeKind::LeftName
        {
            return false;
        }
        let interface = m == Macro::Interface;
        // `interface F(params): R;` has no body; it means `interface F {
        // apply(params): R }`, which `@fun` makes a function type.
        let (block, header) = match rest.split_last() {
            Some((&body, header)) if self.block_of(body).is_some() => (self.block_of(body), header),
            _ if interface => (None, rest),
            _ => return false,
        };
        let (mut type_params, mut supers, mut params) = (Vec::new(), Vec::new(), Vec::new());
        let mut out_type = None;
        let mut i = 0;
        while i < header.len() {
            match self.symbol_text(header[i]) {
                Some("outType") if block.is_none() && i + 1 < header.len() => {
                    out_type = Some(header[i + 1]);
                    i += 2;
                }
                Some("super") if i + 1 < header.len() => {
                    self.flatten_supers(header[i + 1], &mut supers);
                    i += 2;
                }
                Some("typeArg") if i + 1 < header.len() => {
                    let Some(param) = self.lower_type_param(header[i + 1]) else {
                        return false;
                    };
                    type_params.push(param);
                    i += 2;
                }
                Some(_) => return false,
                None => {
                    params.push(header[i]);
                    i += 1;
                }
            }
        }
        let mut children = vec![*name];
        children.extend(&type_params);
        children.extend(&supers);
        match block {
            Some(block) => {
                if interface && !params.is_empty() {
                    let span = self.lib.tree.span(params[0]);
                    self.lib.report(
                        Level::Error,
                        Message::ConstructorArgumentInInterfaceType,
                        span,
                    );
                    params.clear();
                }
                let first_member = children.len();
                // A `@data` class's properties are public by default, as
                // interface members are.
                let data = self.data_classes.contains_key(&call);
                let visibility = MEMBER_PUBLIC | MEMBER_PROTECTED | MEMBER_PRIVATE;
                for param in params {
                    let Some(m) = self.lower_member(param, 0, true) else {
                        continue;
                    };
                    let unmarked = self.lib.tree.data(m) & visibility == 0;
                    let m = if data && unmarked {
                        self.add_flags(m, MEMBER_PUBLIC)
                    } else {
                        m
                    };
                    children.push(m);
                }
                let statements = self.lib.tree.children(block).to_vec();
                for statement in statements {
                    let lowered = self.lower_member(statement, 0, false);
                    // A member's docs, by the `Let` it becomes.
                    if let Some(m) = lowered.filter(|&m| m != statement)
                        && let Some(rems) = self.lib.doc_comments.remove(&statement)
                    {
                        self.lib.doc_comments.insert(m, rems);
                    }
                    if let Some(m) = lowered.filter(|&m| self.is_static_accessor(m)) {
                        // Nothing reads `C.p` with a static `get p`, in
                        // Kotlin or backends, so it's rejected and
                        // dropped, as Kotlin's `TypeDisambiguateMacro`
                        // does, decorations and all.
                        let kind = match self.lib.tree.data(m) & ROLE_MASK {
                            ROLE_GETTER => "get",
                            _ => "set",
                        };
                        let name = self.member_text(m).to_string();
                        let span = self.lib.tree.span(statement);
                        let message = Message::StaticAccessor(kind.into(), name);
                        self.lib.report(Level::Error, message, span);
                        continue;
                    }
                    children.extend(lowered);
                }
                self.check_members(*name, &children[first_member..], interface);
            }
            None => {
                let Some(out_type) = out_type else {
                    return false;
                };
                let span = self.lib.tree.span(call);
                let apply = self.lib.names.intern("apply");
                let apply = self.lib.add_name(NodeKind::LeftName, apply, span, call);
                let sig = crate::macros::Signature {
                    type_params: Vec::new(),
                    params,
                    out_type: Some(out_type),
                    supers: Vec::new(),
                    body: None,
                };
                let Some(f) = self.make_bodiless_fn(&sig, span, call) else {
                    self.error(call, Message::MalformedFunction);
                    return true;
                };
                let (parts, data) = Self::let_layout(apply, None, Some(f), ROLE_METHOD);
                let apply = self.lib.add(NodeKind::Let, span, data, &parts, call);
                // `@mayIgnoreResult` on the short form marks its `apply`.
                if let Some(at) = self.lib.may_ignore_results.remove(&call) {
                    self.lib.may_ignore_results.insert(apply, at);
                }
                children.push(apply);
            }
        }
        let imu = self.imu.remove(&call);
        let data = self.data_classes.remove(&call).is_some() && {
            let members = children[1 + type_params.len() + supers.len()..].to_vec();
            self.check_data(call, *name, &members, interface, imu)
        };
        let auto_eq = self.auto_eq.remove(&call);
        if let (Some(decorator), Some(_), true) = (auto_eq, block, type_params.is_empty()) {
            let members = children[1 + supers.len()..].to_vec();
            if let Some(eq) = self.own_auto_eq(decorator, *name, &members, interface) {
                children.push(eq);
            }
        }
        let is_fun = self.fun_interfaces.remove(&call);
        if is_fun && !interface {
            // A function type is a `@fun interface`, not a class.
            let class = (self.lib.name(*name)).map_or("", |n| self.lib.names.get(n));
            let message = Message::FunInterfaceRule(class.to_string(), FunRule::NotInterface);
            self.lib
                .report(Level::Error, message, self.lib.tree.span(*name));
        }
        let is_fun = is_fun && interface;
        let sealed = self.sealed.remove(&call) && interface;
        let json = self.json_decorated.remove(&call);
        let in_std = self.lib.in_std(self.lib.tree.span(call).start);
        // Not yet for std's `@connected` `Date`: backends that connect it
        // to a type of their own would need its other members as module
        // functions, as Kotlin's (notes/kotlin-differences.md).
        let std_connected = in_std && self.connected.contains(&call);
        if json && is_fun {
            let class = (self.lib.name(*name)).map_or("", |n| self.lib.names.get(n));
            let class = class.to_string();
            let message = Message::FunInterfaceRule(class, FunRule::Json);
            self.lib
                .report(Level::Error, message, self.lib.tree.span(*name));
        } else if json && block.is_some() && !std_connected {
            let members = children[1 + type_params.len() + supers.len()..].to_vec();
            let added = self.json_members(call, *name, &type_params, &members, interface, sealed);
            children.extend(added);
        }
        self.json.extras.remove(&call);
        self.json.at.remove(&call);
        // `@connected` on a class, or on std's interface (`NetResponse`),
        // which a backend connects to a type of its own; on its members,
        // it's `MEMBER_CONNECTED`.
        let connected = self.connected.remove(&call) && (!interface || in_std);
        let listed = self.connected_lists.remove(&call).filter(|_| connected);
        let lists = listed.is_some();
        if connected {
            let c = crate::library::Connected {
                backends: listed,
                params: Vec::new(),
            };
            self.lib.connected.insert(call, c);
        }
        let data = supers.len() as u32
            | ((type_params.len() as u32) << TYPE_PARAMS_SHIFT)
            | if interface { CLASS_INTERFACE } else { 0 }
            | if auto_eq.is_some() { CLASS_AUTO_EQ } else { 0 }
            | if is_fun { CLASS_FUN } else { 0 }
            | if connected { CLASS_CONNECTED } else { 0 }
            | if lists { CLASS_CONNECTED_LIST } else { 0 }
            | if sealed { CLASS_SEALED } else { 0 }
            | if data { CLASS_DATA } else { 0 };
        self.rewrite(call, NodeKind::Class, data, &children);
        true
    }

    /// The `eq` that a class's or interface's own `@auto("==")` makes, as
    /// Kotlin's `AddAutoMembers` does, if it doesn't define `==` itself: a
    /// class's compares each public field with its own `==`; an
    /// interface's is abstract, for the classes below it to define
    /// ([`Settle::inherited_auto_eq`]). Not yet for generic ones, whose
    /// `other` needs type arguments.
    fn own_auto_eq(
        &mut self,
        decorator: NodeId,
        name: NodeId,
        members: &[NodeId],
        interface: bool,
    ) -> Option<NodeId> {
        let class = self.lib.name(name)?;
        if !self.may_add_eq(members) {
            return None;
        }
        let fields = if interface {
            None
        } else {
            Some(self.eq_fields(members))
        };
        Some(self.make_auto_eq(decorator, class, None, fields))
    }

    /// Whether a class may get an `eq`: it has no method marked
    /// `@operator("==")` of its own, nor another member named `eq` (Kotlin
    /// would pick another name; tempest doesn't yet).
    fn may_add_eq(&self, members: &[NodeId]) -> bool {
        let tree = &self.lib.tree;
        !members.iter().any(|&m| {
            tree.kind(m) == NodeKind::Let
                && (tree.data(m) & MEMBER_OPERATOR_EQ != 0
                    || self
                        .lib
                        .name(tree.children(m)[0])
                        .map(|n| self.lib.names.get(n))
                        == Some("eq"))
        })
    }

    /// The fields an `@auto("==")` `eq` compares: the public instance
    /// fields a class declares, in order, as Kotlin compares its public
    /// concrete properties.
    fn eq_fields(&self, members: &[NodeId]) -> Vec<NameId> {
        let tree = &self.lib.tree;
        members
            .iter()
            .filter(|&&m| tree.kind(m) == NodeKind::Let)
            .filter(|&&m| {
                let data = tree.data(m);
                matches!(data & ROLE_MASK, 0 | ROLE_PARAM)
                    && data & MEMBER_STATIC == 0
                    && data & MEMBER_PUBLIC != 0
            })
            .filter_map(|&m| self.lib.name(tree.children(m)[0]))
            .collect()
    }

    /// Makes `public @operator("==") eq(other: T): Boolean`, a member
    /// `Let`, with its body in the form macros expand, spanned at `like`:
    /// `T` is the class `class` itself, or for a class below an
    /// `@auto("==")` interface, that interface (`other_type`), checked
    /// with `other is C` first; abstract when `fields` is `None`, and
    /// otherwise `this.a == other.a && this.b == other.b …`.
    pub(crate) fn make_auto_eq(
        &mut self,
        like: NodeId,
        class: NameId,
        other_type: Option<NameId>,
        fields: Option<Vec<NameId>>,
    ) -> NodeId {
        let span = self.lib.tree.span(like);
        let names = |s: &mut Self, text: &str| s.lib.names.intern(text);
        let eq_name = names(self, "eq");
        let other = names(self, "other");
        let boolean = names(self, "Boolean");
        let right = |s: &mut Self, n: NameId| s.lib.add_name(NodeKind::RightName, n, span, like);
        let builtin = |s: &mut Self, text: &str| {
            let n = s.lib.names.intern(text);
            s.lib.add_name(NodeKind::BuiltinName, n, span, like)
        };
        let left = self.lib.add_name(NodeKind::LeftName, other, span, like);
        let other_ty = right(self, other_type.unwrap_or(class));
        let param = self.make_let(left, Some(other_ty), None, 0, span, like);
        let out = right(self, boolean);
        let mut parts = vec![param, out];
        let mut data = 1 | FN_OUT_TYPE;
        match fields {
            None => data |= FN_NO_BODY,
            Some(fields) => {
                let read = |s: &mut Self, object: NodeId, field: NameId| {
                    let dot = builtin(s, ".");
                    let key = s.lib.add_value(Value::Symbol(field), span, like);
                    s.lib
                        .add(NodeKind::Call, span, 0, &[dot, object, key], like)
                };
                let mut value = None;
                for &field in fields.iter().rev() {
                    let this = self
                        .lib
                        .add_value(Value::Builtin(SyntaxBuiltin::This), span, like);
                    let this = self.lib.add(NodeKind::Call, span, 0, &[this], like);
                    let mine = read(self, this, field);
                    let theirs = right(self, other);
                    let theirs = read(self, theirs, field);
                    let eq = builtin(self, "==");
                    let same = self
                        .lib
                        .add(NodeKind::Call, span, 0, &[eq, mine, theirs], like);
                    value = Some(match value {
                        None => same,
                        Some(rest) => {
                            let no = self.lib.add_value(Value::Bool(false), span, like);
                            self.lib.add(NodeKind::If, span, 0, &[same, rest, no], like)
                        }
                    });
                }
                let check = other_type.is_some().then(|| {
                    let is = builtin(self, "is");
                    let (theirs, ty) = (right(self, other), right(self, class));
                    self.lib
                        .add(NodeKind::Call, span, 0, &[is, theirs, ty], like)
                });
                // Without fields, just the check, as `other is C`, not `if
                // (other is C) { true } else { false }`.
                let value = match (check, value) {
                    (Some(check), None) => check,
                    (Some(check), Some(value)) => {
                        let no = self.lib.add_value(Value::Bool(false), span, like);
                        self.lib
                            .add(NodeKind::If, span, 0, &[check, value, no], like)
                    }
                    (None, value) => {
                        value.unwrap_or_else(|| self.lib.add_value(Value::Bool(true), span, like))
                    }
                };
                parts.push(self.lib.add(NodeKind::Block, span, 0, &[value], like));
            }
        }
        let f = self.lib.add(NodeKind::Fn, span, data, &parts, like);
        let name = self.lib.add_name(NodeKind::LeftName, eq_name, span, like);
        let flags = ROLE_METHOD | MEMBER_PUBLIC | MEMBER_OPERATOR_EQ;
        let (children, data) = Self::let_layout(name, None, Some(f), flags);
        self.lib.add(NodeKind::Let, span, data, &children, like)
    }

    /// The `eq` a class below an `@auto("==")` interface gets, as Kotlin's
    /// `addAutoEqForSuperSealedIfWanted` adds it, if it's a class without
    /// its own `@auto("==")` or `==`: `eq(other: I)`, where `I` is the
    /// topmost such interface, checking `other is C` before comparing
    /// fields; none, with Kotlin's error, if there's more than one such
    /// interface. Kotlin also requires the hierarchy to be sealed, which
    /// tempest doesn't check yet.
    pub(crate) fn inherited_auto_eq(&mut self, class: NodeId) -> Option<NodeId> {
        let tree = &self.lib.tree;
        let data = tree.data(class);
        if data & (CLASS_INTERFACE | CLASS_AUTO_EQ) != 0 {
            return None;
        }
        let (name, _, members) = class_parts(tree, class);
        let members = members.to_vec();
        if !self.may_add_eq(&members) || !type_params(tree, class).is_empty() {
            return None;
        }
        let mut progenitors = Vec::new();
        self.auto_eq_progenitors(class, &mut Vec::new(), &mut progenitors);
        if progenitors.len() > 1 {
            let names: Vec<String> = (progenitors.iter())
                .map(|&p| self.member_text(p).to_string())
                .collect();
            let message = Message::MultipleAutoOptions(names.join(", "));
            let span = self.lib.tree.span(name);
            self.lib.report(Level::Error, message, span);
            return None;
        }
        let progenitor = *progenitors.first()?;
        if !type_params(&self.lib.tree, progenitor).is_empty() {
            return None;
        }
        let class_name = self.lib.name(name)?;
        let progenitor_name = self.lib.name(self.lib.tree.children(progenitor)[0])?;
        let fields = self.eq_fields(&members);
        Some(self.make_auto_eq(name, class_name, Some(progenitor_name), Some(fields)))
    }

    /// The topmost `@auto("==")` interfaces above `class`, depth-first
    /// through its supertypes, as Kotlin's `dig` finds them.
    fn auto_eq_progenitors(&self, class: NodeId, seen: &mut Vec<NodeId>, out: &mut Vec<NodeId>) {
        for sup in self.super_decls(class) {
            if seen.contains(&sup) {
                continue;
            }
            seen.push(sup);
            let before = out.len();
            self.auto_eq_progenitors(sup, seen, out);
            if out.len() == before && self.lib.tree.data(sup) & CLASS_AUTO_EQ != 0 {
                out.push(sup);
            }
        }
    }

    /// A member as a `Let` with its role and `flags`, or none for what
    /// isn't one, like comments, or what's malformed, which becomes an
    /// error node.
    /// The name in `@overload("name")`, which a method answers to as
    /// well as its own ([`Settle::overloads`]).
    fn overload_name(&mut self, decorator: NodeId) -> Option<NameId> {
        let tree = &self.lib.tree;
        let (NodeKind::Call, &[_, arg]) = (tree.kind(decorator), tree.children(decorator)) else {
            return None;
        };
        let Some(Value::String(text)) = self.lib.value(arg) else {
            return None;
        };
        let text = text.to_string();
        Some(self.lib.names.intern(&text))
    }

    pub(crate) fn lower_member(
        &mut self,
        node: NodeId,
        flags: u32,
        header: bool,
    ) -> Option<NodeId> {
        let children = self.lib.tree.children(node).to_vec();
        match self.lib.tree.kind(node) {
            NodeKind::Value if self.lib.value(node) == Some(&Value::Void) => return None,
            NodeKind::Decl | NodeKind::Block => {
                let lowered = if header { self.lower_param(node) } else { None };
                let lowered = match lowered {
                    Some(lowered) => lowered,
                    None if self.lib.tree.kind(node) == NodeKind::Decl => {
                        self.lower_decl(node);
                        node
                    }
                    None => node,
                };
                if self.lib.tree.kind(lowered) == NodeKind::Let {
                    let role = if header { ROLE_PARAM } else { 0 };
                    return Some(self.add_flags(lowered, flags | role));
                }
            }
            NodeKind::Call => {
                let (&callee, args) = children.split_first()?;
                match self.lib.value(callee) {
                    Some(Value::Builtin(SyntaxBuiltin::EmbeddedComment)) => return None,
                    Some(Value::Builtin(SyntaxBuiltin::DocComment)) => {
                        let lowered = self.lower_member(*args.first()?, flags, header)?;
                        self.lib.add_wrapped_docs(node, lowered);
                        return Some(lowered);
                    }
                    // `static x = 1` and `private x: T = v` arrive as assignments.
                    Some(Value::Builtin(SyntaxBuiltin::DesugarOperation)) if !header => {
                        if let [op, target, value] = *args {
                            let is_assign = self
                                .lib
                                .name(op)
                                .is_some_and(|n| self.lib.names.get(n) == "=");
                            if let Some((name, ty)) = self.typed_name(target).filter(|_| is_assign)
                            {
                                let left = self.lib.add_name(
                                    NodeKind::LeftName,
                                    name,
                                    self.lib.tree.span(target),
                                    target,
                                );
                                let span = self.lib.tree.span(node);
                                let (children, data) =
                                    Self::let_layout(left, ty, Some(value), flags);
                                return Some(self.lib.add(
                                    NodeKind::Let,
                                    span,
                                    data,
                                    &children,
                                    node,
                                ));
                            }
                        }
                    }
                    _ => {}
                }
                let callee_text = match self.lib.tree.kind(callee) {
                    NodeKind::RightName => self
                        .lib
                        .name(callee)
                        .map(|n| self.lib.names.get(n).to_string()),
                    _ => None,
                };
                match (callee_text.as_deref(), args) {
                    (Some("@"), [decorator, target]) => {
                        // `@connected` and `@connected("key")`.
                        let name = match self.lib.tree.kind(*decorator) {
                            NodeKind::Call => self.lib.tree.children(*decorator).first().copied(),
                            _ => Some(*decorator),
                        };
                        let text = name
                            .and_then(|n| self.lib.name(n))
                            .map(|n| self.lib.names.get(n).to_string());
                        let more = match text.as_deref() {
                            Some("public") => MEMBER_PUBLIC,
                            Some("protected") => MEMBER_PROTECTED,
                            Some("private") => MEMBER_PRIVATE,
                            // A constructor input that isn't a property; as
                            // a private one here, that only initializers
                            // read ([`MEMBER_NO_PROPERTY`]).
                            Some("noProperty") if header => MEMBER_PRIVATE | MEMBER_NO_PROPERTY,
                            Some("var") => LET_VAR,
                            Some("static") => MEMBER_STATIC,
                            Some("connected") => MEMBER_CONNECTED,
                            Some("operator") => self.operator_flag(*decorator),
                            _ => 0,
                        };
                        let overload = (text.as_deref() == Some("overload"))
                            .then(|| self.overload_name(*decorator))
                            .flatten();
                        let json_name = self.json_name_of(*decorator);
                        let lowered = self.lower_member(*target, flags | more, header);
                        self.note_may_ignore_result(node, *decorator, lowered);
                        if let (Some(m), Some(name)) = (lowered, overload) {
                            self.overloads.entry(m).or_default().push(name);
                        }
                        match (lowered, json_name) {
                            (Some(m), Some(Ok(key))) => {
                                self.json.names.insert(m, key);
                            }
                            (_, Some(Err(()))) => {
                                let why = "@jsonName takes a string".to_string();
                                let span = self.lib.tree.span(*decorator);
                                self.lib
                                    .report(Level::Error, Message::JsonInterop(why), span);
                            }
                            _ => {}
                        }
                        return lowered;
                    }
                    (Some(accessor @ ("get" | "set")), [word, name, rest @ ..])
                        if !header && self.symbol_text(*word) == Some("word") =>
                    {
                        let role = if accessor == "get" {
                            ROLE_GETTER
                        } else {
                            ROLE_SETTER
                        };
                        return self.lower_method(node, *name, rest, flags | role);
                    }
                    // `y: Int` without a value.
                    (Some(":"), [name, ty]) if self.lib.tree.kind(*name) == NodeKind::RightName => {
                        let text = self.lib.name(*name).unwrap();
                        let left = self.lib.add_name(
                            NodeKind::LeftName,
                            text,
                            self.lib.tree.span(*name),
                            *name,
                        );
                        let span = self.lib.tree.span(node);
                        let role = if header { ROLE_PARAM } else { 0 };
                        let (children, data) =
                            Self::let_layout(left, Some(*ty), None, flags | role);
                        return Some(self.lib.add(NodeKind::Let, span, data, &children, node));
                    }
                    (Some("let"), [word, name, rest @ ..])
                        if !header && self.symbol_text(*word) == Some("word") =>
                    {
                        return self.lower_method(node, *name, rest, flags | ROLE_METHOD);
                    }
                    (Some(text), _) if !header => {
                        let role = if text == "constructor" {
                            ROLE_CONSTRUCTOR
                        } else {
                            ROLE_METHOD
                        };
                        let name = self.lib.name(callee).unwrap();
                        let span = self.lib.tree.span(callee);
                        let left = self.lib.add_name(NodeKind::LeftName, name, span, callee);
                        return self.lower_method(node, left, args, flags | role);
                    }
                    _ => {}
                }
            }
            _ => {}
        }
        if self.lib.tree.kind(node) != NodeKind::Error {
            self.error(
                node,
                Message::Unsupported("this kind of class member".into()),
            );
        }
        None
    }

    /// `x` or `x: T`, as the target of a field's initializer.
    fn typed_name(&self, target: NodeId) -> Option<(temper_syntax::names::NameId, Option<NodeId>)> {
        let tree = &self.lib.tree;
        match (tree.kind(target), tree.children(target)) {
            (NodeKind::RightName, _) => Some((self.lib.name(target)?, None)),
            (NodeKind::Call, &[colon, name, ty])
                if self
                    .lib
                    .name(colon)
                    .is_some_and(|n| self.lib.names.get(n) == ":")
                    && tree.kind(name) == NodeKind::RightName =>
            {
                Some((self.lib.name(name)?, Some(ty)))
            }
            _ => None,
        }
    }

    /// A method, accessor or constructor: a `Let` of its `Fn`, which has
    /// no body if it's abstract ([`FN_NO_BODY`]).
    fn lower_method(
        &mut self,
        node: NodeId,
        name: NodeId,
        parts: &[NodeId],
        flags: u32,
    ) -> Option<NodeId> {
        if self.lib.tree.kind(name) != NodeKind::LeftName {
            self.error(node, Message::MalformedFunction);
            return None;
        }
        let sig = self.signature(node, parts)?;
        let span = self.lib.tree.span(node);
        let f = match sig.body {
            Some(body) => {
                let Some(block) = self.block_of(body) else {
                    self.error(node, Message::MalformedFunction);
                    return None;
                };
                self.make_fn(&sig, block, span, node)
            }
            None => self.make_bodiless_fn(&sig, span, node),
        };
        let Some(f) = f else {
            self.error(node, Message::MalformedFunction);
            return None;
        };
        let (children, data) = Self::let_layout(name, None, Some(f), flags);
        Some(self.lib.add(NodeKind::Let, span, data, &children, node))
    }

    /// `extends A & B` lists `A` and `B`.
    fn flatten_supers(&mut self, node: NodeId, supers: &mut Vec<NodeId>) {
        let children = self.lib.tree.children(node).to_vec();
        if let [callee, op, a, b] = *children {
            let is_desugar =
                self.lib.value(callee) == Some(&Value::Builtin(SyntaxBuiltin::DesugarOperation));
            if is_desugar
                && self
                    .lib
                    .name(op)
                    .is_some_and(|n| self.lib.names.get(n) == "&")
            {
                self.flatten_supers(a, supers);
                self.flatten_supers(b, supers);
                return;
            }
        }
        supers.push(node);
    }

    /// What `@operator("==")` or `@operator("<=>")` marks a method as;
    /// other operators aren't defined in Temper yet.
    fn operator_flag(&self, decorator: NodeId) -> u32 {
        let tree = &self.lib.tree;
        let operator = match (tree.kind(decorator), tree.children(decorator)) {
            (NodeKind::Call, &[_, arg]) => self.lib.value(arg),
            _ => None,
        };
        match operator {
            Some(Value::String(s)) if &**s == "==" => MEMBER_OPERATOR_EQ,
            Some(Value::String(s)) if &**s == "<=>" => MEMBER_OPERATOR_CMP,
            _ => 0,
        }
    }

    /// Reports each type parameter of an interface's own methods but its
    /// static ones, at an empty position at its start, as Kotlin Temper's
    /// `checkAgainstVirtualGenericMethod` does: such a method may be
    /// overridden, and overrides can't be generic. Kotlin allows them in
    /// core, which tempest reads only for signatures.
    fn check_virtual_generics(&mut self, members: &[NodeId]) {
        let tree = &self.lib.tree;
        let params: Vec<NodeId> = (members.iter())
            .filter(|&&m| tree.data(m) & (MEMBER_STATIC | ROLE_MASK) == ROLE_METHOD)
            .filter_map(|&m| let_parts(tree, m).2)
            .flat_map(|f| type_params(tree, f).iter().copied())
            .collect();
        for param in params {
            let text = self.member_text(param).to_string();
            let start = self.lib.tree.span(let_parts(&self.lib.tree, param).0).start;
            let message = Message::TypeParameterInInterfaceMethod(text);
            (self.lib).report(Level::Error, message, Span { start, end: start });
        }
    }

    /// A class has at most one constructor, by a team decision (Kotlin
    /// accepts several), and an explicit one can't take on header
    /// parameters, as Kotlin's `TypeSyntaxMacro` checks. Each constructor
    /// after the first is an error, and the first is the one used.
    fn check_constructors(&mut self, members: &[NodeId]) {
        let tree = &self.lib.tree;
        let role = |m: NodeId| tree.data(m) & ROLE_MASK;
        let is_static = |m: NodeId| tree.data(m) & MEMBER_STATIC != 0;
        let constructors: Vec<NodeId> = (members.iter().copied())
            .filter(|&m| role(m) == ROLE_CONSTRUCTOR && !is_static(m))
            .collect();
        if constructors.is_empty() {
            return;
        }
        let mut problems = Vec::new();
        for &m in members {
            if role(m) != ROLE_PARAM {
                continue;
            }
            // From its name: a `var`'s span starts after the `var`.
            let span = Span {
                start: tree.span(tree.children(m)[0]).start,
                end: tree.span(m).end,
            };
            let name = self.member_text(m).to_string();
            problems.push((Message::InputWithConstructor(name), span));
        }
        for &m in &constructors[1..] {
            let span = tree.span(tree.children(m)[0]);
            problems.push((Message::SeveralConstructors, span));
        }
        problems.sort_by_key(|(_, span)| span.start);
        for (message, span) in problems {
            self.lib.report(Level::Error, message, span);
        }
    }

    /// A static member and an instance member (a property, method,
    /// getter, or setter) of one class or interface can't share a name
    /// (t922), which Kotlin Temper doesn't check, and Java's output
    /// renames the static to allow. Reported at the later one, naming
    /// both. Inherited instance members count too
    /// ([`Settle::check_inherited_static_names`]).
    fn check_static_instance_names(&mut self, name: NodeId, members: &[NodeId]) {
        let tree = &self.lib.tree;
        let mut problems = Vec::new();
        for (i, &later) in members
            .iter()
            .enumerate()
            .filter(|&(_, &m)| is_named(tree, m))
        {
            let text = self.member_text(later);
            let earlier = (members[..i].iter().copied()).find(|&m| {
                is_named(tree, m)
                    && is_static(tree, m) != is_static(tree, later)
                    && self.member_text(m) == text
            });
            if let Some(earlier) = earlier {
                let (st, inst) = match is_static(tree, earlier) {
                    true => (earlier, later),
                    false => (later, earlier),
                };
                problems.push((st, inst, later));
            }
        }
        let class = (self.lib.name(name))
            .map_or("", |n| self.lib.names.get(n))
            .to_string();
        for (st, inst, at) in problems {
            self.report_static_instance(&class, st, &class, inst, at);
        }
    }

    /// A class's or interface's static member can't share a name with an
    /// instance member it inherits, as Java's static can't hide one
    /// (t922). An interface's static member isn't inherited, so a class's
    /// instance member may share its name, as Java allows; nor is a
    /// private member.
    fn check_inherited_static_names(&mut self, class: NodeId, ancestors: &[NodeId]) {
        let tree = &self.lib.tree;
        let mut problems = Vec::new();
        for &st in class_parts(tree, class).2 {
            if !is_named(tree, st) || !is_static(tree, st) {
                continue;
            }
            let text = self.member_text(st);
            let inherited = ancestors.iter().find_map(|&a| {
                let found = class_parts(tree, a).2.iter().copied().find(|&m| {
                    is_named(tree, m)
                        && !is_static(tree, m)
                        && tree.data(m) & MEMBER_PRIVATE == 0
                        && self.member_text(m) == text
                });
                found.map(|m| (a, m))
            });
            if let Some((ancestor, inst)) = inherited {
                problems.push((ancestor, inst, st));
            }
        }
        let class_text = self.member_text(class).to_string();
        for (ancestor, inst, st) in problems {
            let from = self.member_text(ancestor).to_string();
            self.report_static_instance(&class_text, st, &from, inst, st);
        }
    }

    /// Reports a static member `st` of `class` sharing its name with an
    /// instance member `inst` of `from`, at member `at`'s name.
    fn report_static_instance(
        &mut self,
        class: &str,
        st: NodeId,
        from: &str,
        inst: NodeId,
        at: NodeId,
    ) {
        let tree = &self.lib.tree;
        let kind = |m: NodeId| match tree.data(m) & ROLE_MASK {
            ROLE_METHOD => "method",
            ROLE_GETTER => "getter",
            ROLE_SETTER => "setter",
            _ => "property",
        };
        let text = self.member_text(at).to_string();
        // Its name, without a field's type.
        let start = tree.span(tree.children(at)[0]).start;
        let span = Span {
            start,
            end: start + text.len() as u32,
        };
        let message =
            Message::StaticAndInstanceMember(class.into(), kind(st), from.into(), kind(inst), text);
        self.lib.report(Level::Error, message, span);
    }

    /// Whether a member is a `static get` or `static set`.
    fn is_static_accessor(&self, member: NodeId) -> bool {
        let data = self.lib.tree.data(member);
        data & MEMBER_STATIC != 0 && matches!(data & ROLE_MASK, ROLE_GETTER | ROLE_SETTER)
    }

    fn add_flags(&mut self, let_node: NodeId, flags: u32) -> NodeId {
        if flags != 0 {
            let data = self.lib.tree.data(let_node) | flags;
            let parts = self.lib.tree.children(let_node).to_vec();
            self.rewrite(let_node, NodeKind::Let, data, &parts);
        }
        let_node
    }

    /// Reports what's wrong with a class's or interface's own members:
    /// an interface's backed properties and generic methods, a class's
    /// constructors after its first or beside its header parameters, and its members without a visibility, listed as Kotlin's
    /// `checkForMissingVisibility` does, fields first, then methods, then
    /// static members.
    fn check_members(&mut self, name: NodeId, members: &[NodeId], interface: bool) {
        if !interface {
            self.check_constructors(members);
        }
        self.check_static_instance_names(name, members);
        let tree = &self.lib.tree;
        let role = |m: NodeId| tree.data(m) & ROLE_MASK;
        let is_static = |m: NodeId| tree.data(m) & MEMBER_STATIC != 0;
        let is_field = |m: NodeId| matches!(role(m), 0 | ROLE_PARAM);
        if interface {
            let backed: Vec<NodeId> = members
                .iter()
                .copied()
                .filter(|&m| is_field(m) && !is_static(m) && let_parts(tree, m).2.is_some())
                .collect();
            for m in backed {
                let text = self.member_text(m).to_string();
                let span = self.lib.tree.span(m);
                self.lib
                    .report(Level::Error, Message::InterfaceBackedProperty(text), span);
            }
            self.check_virtual_generics(members);
            return;
        }
        let visibility = MEMBER_PUBLIC | MEMBER_PROTECTED | MEMBER_PRIVATE;
        let missing =
            |m: &&NodeId| tree.data(**m) & visibility == 0 && role(**m) != ROLE_CONSTRUCTOR;
        let missing: Vec<NodeId> = members.iter().filter(missing).copied().collect();
        let fields = missing.iter().filter(|&&m| is_field(m) && !is_static(m));
        let methods = missing.iter().filter(|&&m| !is_field(m) && !is_static(m));
        let statics = missing.iter().filter(|&&m| is_static(m));
        let ordered: Vec<NodeId> = fields.chain(methods).chain(statics).copied().collect();
        let Some(&first) = ordered.first() else {
            return;
        };
        let listed: Vec<String> = ordered
            .iter()
            .map(|&m| {
                let kind = match (is_static(m), role(m)) {
                    (true, _) => "static",
                    (_, ROLE_GETTER) => "get",
                    (_, ROLE_SETTER) => "set",
                    _ => "",
                };
                let args = if is_field(m) { "" } else { "(...)" };
                format!("{kind}.{}{args}", self.member_text(m))
            })
            .collect();
        let class = self.lib.names.get(self.lib.name(name).unwrap()).to_string();
        let span = self.lib.tree.span(first);
        let message = Message::MissingMemberVisibility(class, format!("[{}]", listed.join(", ")));
        self.lib.report(Level::Error, message, span);
    }

    /// Whether a class marked `@data` keeps to its rules, reporting each
    /// one broken (docs/internals/detail/03-typing.md, "`@data` classes"):
    /// it's a class, not `@connected`; each constructor parameter is a
    /// property, public, and no `var` if the class is `@imu`; and it
    /// declares no other instance property (a field, getter, or setter)
    /// and no constructor. Methods and statics are fine. Its defaults need
    /// types, so typing checks them ([`Settle::check_data_defaults`]).
    fn check_data(
        &mut self,
        call: NodeId,
        name: NodeId,
        members: &[NodeId],
        interface: bool,
        imu: bool,
    ) -> bool {
        let class = self.lib.names.get(self.lib.name(name).unwrap()).to_string();
        let mut broken = Vec::new();
        if interface {
            broken.push((DataRule::Interface, name));
        } else if self.connected.contains(&call) {
            broken.push((DataRule::Connected, name));
        }
        for &m in members.iter().filter(|_| !interface) {
            let tree = &self.lib.tree;
            let data = tree.data(m);
            let member = self.member_text(m).to_string();
            let rule = match data & ROLE_MASK {
                ROLE_METHOD => continue,
                ROLE_PARAM if data & MEMBER_NO_PROPERTY != 0 => DataRule::NotProperty(member),
                ROLE_PARAM if data & (MEMBER_PRIVATE | MEMBER_PROTECTED) != 0 => {
                    DataRule::NotPublic(member)
                }
                ROLE_PARAM if imu && data & LET_VAR != 0 => DataRule::ImuVar(member),
                ROLE_PARAM => continue,
                // The class's, not its objects', so no copy touches them.
                _ if data & MEMBER_STATIC != 0 => continue,
                ROLE_GETTER => DataRule::Member(format!("getter {member}")),
                ROLE_SETTER => DataRule::Member(format!("setter {member}")),
                ROLE_CONSTRUCTOR => DataRule::Member("a constructor".into()),
                _ => DataRule::Member(format!("property {member}")),
            };
            broken.push((rule, tree.children(m)[0]));
        }
        let ok = broken.is_empty();
        for (rule, at) in broken {
            let span = self.lib.tree.span(at);
            let message = Message::DataRule(class.clone(), rule);
            self.lib.report(Level::Error, message, span);
        }
        ok
    }

    /// Reports each `@data` left on what isn't a class or interface, as a
    /// `let` or a function, once expansion settles.
    pub(crate) fn report_data_not_classes(&mut self) {
        // `@imu` on what isn't a class matters no more either.
        self.imu.clear();
        let mut spans: Vec<_> = (self.data_classes.drain())
            .map(|(_, decorator)| self.lib.tree.span(decorator))
            .collect();
        spans.sort_by_key(|span| span.start);
        for span in spans {
            self.lib.report(Level::Error, Message::DataNotClass, span);
        }
    }

    /// A member's or class's name.
    pub(crate) fn member_text(&self, decl: NodeId) -> &str {
        let name = self.lib.tree.children(decl)[0];
        self.lib.names.get(self.lib.name(name).unwrap())
    }

    /// Makes a class's scope, with `this` and its members, and queues their
    /// parts. Supertypes resolve outside it, but inside its type
    /// parameters'. With supertypes, the scope is complete once it has
    /// what they give it ([`Settle::inherit`]).
    pub(crate) fn enter_class(&mut self, node: NodeId, scope: ScopeId) {
        self.declare(node, scope);
        let scope = self.enter_type_params(node, scope);
        let (_, supers, members) = class_parts(&self.lib.tree, node);
        let (supers, members) = (supers.to_vec(), members.to_vec());
        let inherits = !supers.is_empty();
        for s in supers {
            self.visit(s, scope);
        }
        let class_scope = self.scopes.add(scope, ScopeKind::Class, node, !inherits);
        let this = self.lib.names.temporary("this");
        self.scopes
            .declare(class_scope, this, SymbolKind::Synthetic, None, false);
        for member in members {
            self.declare(member, class_scope);
            let parts = self.lib.tree.children(member)[1..].to_vec();
            for part in parts {
                self.visit(part, class_scope);
            }
        }
        if inherits {
            self.queue_inherit(node, class_scope);
        } else {
            self.publish(Fact::ClassScope(node));
        }
    }

    /// Completes a class's scope with the members it inherits, once its
    /// supertypes' scopes are complete: as Kotlin Temper allows, a bare
    /// name in a class may mean an inherited member of `this`. Its own
    /// members come first, then its supertypes' breadth-first, as the
    /// interpreter finds them; private and static members and
    /// constructors aren't inherited. Then checks the class against its
    /// supertypes.
    pub(crate) fn inherit(
        &mut self,
        class: NodeId,
        scope: ScopeId,
        forced: bool,
    ) -> Result<(), Fact> {
        let outer = self.scopes.get(scope).parent.unwrap();
        let supers = class_parts(&self.lib.tree, class).1.to_vec();
        for sup in supers {
            // `extends ns.I`, or `ns.I<T>`, names the namespace's `I`,
            // checked as `I` is, before its visit would get to it.
            self.namespace_member(self.super_head(sup), outer, forced)?;
            let Some(name) = self.super_name(sup) else {
                continue;
            };
            self.resolve_name(name, outer, forced)?;
            let decl = self.scopes.resolved(name).and_then(|b| self.type_decl(b));
            if let Some(decl) = decl.filter(|_| !forced)
                && !self.is_published(Fact::ClassScope(decl))
            {
                return Err(Fact::ClassScope(decl));
            }
        }
        if let Some(eq) = self.inherited_auto_eq(class) {
            let mut children = self.lib.tree.children(class).to_vec();
            children.push(eq);
            let data = self.lib.tree.data(class);
            self.rewrite(class, NodeKind::Class, data, &children);
            self.declare(eq, scope);
            let parts = self.lib.tree.children(eq)[1..].to_vec();
            for part in parts {
                self.visit(part, scope);
            }
        }
        let ancestors = self.ancestors(class);
        // Each name and the class giving it, own members first.
        let mut given: Vec<(NameId, NodeId)> = (self.scopes.get(scope).names.iter())
            .map(|&(n, _)| (n, class))
            .collect();
        for &ancestor in &ancestors {
            self.read(ancestor);
            let members = class_parts(&self.lib.tree, ancestor).2.to_vec();
            for m in members {
                let data = self.lib.tree.data(m);
                if data & (MEMBER_PRIVATE | MEMBER_STATIC) != 0
                    || data & ROLE_MASK == ROLE_CONSTRUCTOR
                {
                    continue;
                }
                let name = self.lib.name(self.lib.tree.children(m)[0]).unwrap();
                match given.iter().find(|&&(n, _)| n == name) {
                    Some(&(_, from)) if from != ancestor => continue,
                    Some(_) => {}
                    None => given.push((name, ancestor)),
                }
                let mutable = data & LET_VAR != 0;
                self.scopes
                    .declare(scope, name, SymbolKind::Member, Some(m), mutable);
            }
        }
        self.scopes.complete(scope);
        self.publish(Fact::ScopeComplete(scope));
        self.publish(Fact::ClassScope(class));
        self.check_supertypes(class, &ancestors);
        self.check_inherited_static_names(class, &ancestors);
        Ok(())
    }

    /// The name a supertype's expression names: `I` in `I` or `I<T>`.
    fn super_name(&self, sup: NodeId) -> Option<NodeId> {
        let name = self.super_head(sup);
        (self.lib.tree.kind(name) == NodeKind::RightName).then_some(name)
    }

    /// What names a supertype's type: `I` in `I<T>`, else the whole
    /// expression, as `I` or `ns.I`.
    fn super_head(&self, sup: NodeId) -> NodeId {
        let tree = &self.lib.tree;
        match *tree.children(sup) {
            [callee, generic, ..] if tree.kind(sup) == NodeKind::Call => {
                // Before or after its visit expands it.
                let is_angle = self.lib.value(callee)
                    == Some(&Value::Builtin(SyntaxBuiltin::Angle))
                    || self.scopes.resolved_builtin(callee)
                        == Some(Builtin::Function(Function::Angle));
                if is_angle { generic } else { sup }
            }
            _ => sup,
        }
    }

    /// A class's supertypes that are classes or interfaces in this
    /// library, as resolved so far.
    pub(crate) fn super_decls(&self, class: NodeId) -> Vec<NodeId> {
        class_parts(&self.lib.tree, class)
            .1
            .iter()
            .filter_map(|&sup| self.super_name(sup))
            .filter_map(|name| self.scopes.resolved(name))
            .filter_map(|b| self.type_decl(b))
            .collect()
    }

    /// A class's supertypes, theirs and so on, breadth-first, each once,
    /// and never the class itself.
    pub(crate) fn ancestors(&self, class: NodeId) -> Vec<NodeId> {
        let mut found = vec![class];
        let mut next = 0;
        while next < found.len() {
            for sup in self.super_decls(found[next]) {
                if !found.contains(&sup) {
                    found.push(sup);
                }
            }
            next += 1;
        }
        found.remove(0);
        found
    }

    /// Checks a class against its supertypes, as Kotlin's
    /// `TypeDeclChecker` and `TypeDefinitionMacro` do: it extends only
    /// interfaces, implements what they leave abstract unless it's an
    /// interface itself, doesn't narrow what it overrides, and, below a
    /// sealed interface, adds no type parameters.
    fn check_supertypes(&mut self, class: NodeId, ancestors: &[NodeId]) {
        let mut problems = Vec::new();
        let tree = &self.lib.tree;
        let is_interface = |c: NodeId| tree.data(c) & CLASS_INTERFACE != 0;
        let (name, supers, members) = class_parts(tree, class);
        // The module a declaration is in.
        let module = |node: NodeId| {
            let file = self.lib.locate(tree.span(node).start).0;
            (self.lib.modules.iter()).position(|m| m.files.contains(&file))
        };
        // Builtin types, which core declares, are checked once typed
        // (`Settle::check_builtin_supertypes`), so aliases are too.
        for &sup in supers {
            let decl = self.super_name(sup).and_then(|n| self.scopes.resolved(n));
            if let Some(decl) = decl.and_then(|b| self.type_decl(b)) {
                if !is_interface(decl) {
                    let text = self.member_text(decl).to_string();
                    problems.push((Message::CannotExtendConcrete(text), tree.span(sup)));
                } else if tree.data(decl) & CLASS_FUN != 0 && tree.data(class) & CLASS_FUN == 0 {
                    // Hosts' function types have no subtypes; a `@fun`
                    // interface's own supertypes are checked with its
                    // rules (`Settle::check_fun_interface`).
                    let kind = if is_interface(class) {
                        "Interface"
                    } else {
                        "Class"
                    };
                    let (sub, fun) = (self.member_text(class), self.member_text(decl));
                    let message = Message::FunSupertype(kind, sub.to_string(), fun.to_string());
                    problems.push((message, tree.span(sup)));
                }
                // A sealed interface is extended only in its own module,
                // as Kotlin's `checkSealedExtension` checks.
                if tree.data(decl) & CLASS_SEALED != 0 && module(decl) != module(class) {
                    let sealed = self.member_text(decl).to_string();
                    let sub = self.member_text(class).to_string();
                    problems.push((Message::CannotExtendSealed(sealed, sub), tree.span(sup)));
                }
                // A sealed interface's direct subtypes can't add type
                // parameters, as Kotlin's `checkSubTypeParams` checks:
                // each must be one of the type arguments it gives it.
                if tree.data(decl) & CLASS_SEALED != 0 {
                    let args: Vec<NameId> = match tree.kind(sup) {
                        NodeKind::Call => (tree.children(sup).iter().skip(2))
                            .filter(|&&a| tree.kind(a) == NodeKind::RightName)
                            .filter_map(|&a| self.lib.name(a))
                            .collect(),
                        _ => Vec::new(),
                    };
                    for &param in type_params(tree, class) {
                        let name = let_parts(tree, param).0;
                        if !self.lib.name(name).is_some_and(|n| args.contains(&n)) {
                            let text = self.member_text(class).to_string();
                            let message = Message::SealedSubtypeTypeParam(text);
                            problems.push((message, tree.span(name)));
                        }
                    }
                }
            }
        }
        // Kotlin reports a class at its name through its supertypes.
        let end = supers.last().map_or(tree.span(name), |&s| tree.span(s)).end;
        let header = Span {
            start: tree.span(name).start,
            end,
        };
        let class_text = self.member_text(class);
        // Methods, getters and setters, by name and role.
        let role = |m: NodeId| tree.data(m) & ROLE_MASK;
        let is_method = |m: NodeId| {
            matches!(role(m), ROLE_METHOD | ROLE_GETTER | ROLE_SETTER)
                && tree.data(m) & MEMBER_STATIC == 0
        };
        let key = |m: NodeId| (self.lib.name(tree.children(m)[0]), role(m));
        let is_abstract =
            |m: NodeId| member_fn(tree, m).is_none() && tree.data(m) & MEMBER_CONNECTED == 0;
        let own: Vec<NodeId> = members.iter().copied().filter(|&m| is_method(m)).collect();
        // As in Kotlin, an abstract method is missing if nothing in the
        // hierarchy implements it.
        let inherited = ancestors
            .iter()
            .flat_map(|&c| class_parts(tree, c).2.iter().copied())
            .filter(|&m| tree.data(m) & MEMBER_PRIVATE == 0);
        let mut seen = Vec::new();
        for m in members.iter().copied().chain(inherited) {
            let data = tree.data(m);
            if is_method(m) && !is_abstract(m) {
                seen.push(key(m));
            } else if matches!(role(m), 0 | ROLE_PARAM)
                && data & (MEMBER_STATIC | MEMBER_NO_PROPERTY) == 0
            {
                // A field is a getter, and if it's a `var`, a setter.
                let name = self.lib.name(tree.children(m)[0]);
                seen.push((name, ROLE_GETTER));
                if data & LET_VAR != 0 {
                    seen.push((name, ROLE_SETTER));
                }
            }
        }
        // A property, as a getter, or a getter overriding one: Kotlin's
        // `TypeChecker` reports one narrower than what it overrides in
        // other words than methods' ([`Message::OverrideLowersVisibility`]).
        let is_field = |m: NodeId| {
            matches!(role(m), 0 | ROLE_PARAM)
                && tree.data(m) & (MEMBER_STATIC | MEMBER_NO_PROPERTY) == 0
        };
        let readable = |m: NodeId| is_field(m) || (is_method(m) && role(m) == ROLE_GETTER);
        let name_of = |m: NodeId| self.lib.name(tree.children(m)[0]);
        for &ancestor in ancestors {
            let from = self.member_text(ancestor);
            for &m in class_parts(tree, ancestor).2 {
                if !readable(m) || tree.data(m) & MEMBER_PRIVATE != 0 {
                    continue;
                }
                let narrower = members.iter().copied().find(|&o| {
                    readable(o)
                        && (is_field(o) || is_field(m))
                        && name_of(o) == name_of(m)
                        && visibility_rank(tree.data(o)) < visibility_rank(tree.data(m))
                });
                if let Some(o) = narrower {
                    let message = Message::OverrideLowersVisibility(from.to_string());
                    problems.push((message, tree.span(o)));
                }
            }
        }
        for &ancestor in ancestors {
            let from = self.member_text(ancestor);
            for &m in class_parts(tree, ancestor).2 {
                // A supertype's private members aren't inherited.
                if !is_method(m) || tree.data(m) & MEMBER_PRIVATE != 0 {
                    continue;
                }
                for &o in own.iter().filter(|&&o| key(o) == key(m)) {
                    if visibility_rank(tree.data(o)) < visibility_rank(tree.data(m)) {
                        let visibility = match visibility_rank(tree.data(o)) {
                            0 => "private",
                            _ => "protected",
                        };
                        let message = Message::IncompatibleVisibility(
                            class_text.to_string(),
                            self.method_description(o),
                            visibility.into(),
                            from.to_string(),
                        );
                        problems.push((message, tree.span(o)));
                    }
                }
                if !is_abstract(m) || is_interface(class) || seen.contains(&key(m)) {
                    continue;
                }
                seen.push(key(m));
                let message = Message::MissingMethodDefinition(
                    class_text.to_string(),
                    self.method_description(m),
                    from.to_string(),
                    format!("public {}", self.declaration_text(m)),
                );
                problems.push((message, header));
            }
        }
        for (message, span) in problems {
            self.lib.report(Level::Error, message, span);
        }
    }

    /// `f`, `get f` or `set f`, as Kotlin describes a method.
    pub(crate) fn method_description(&self, m: NodeId) -> String {
        let name = self.member_text(m);
        match self.lib.tree.data(m) & ROLE_MASK {
            ROLE_GETTER => format!("get {name}"),
            ROLE_SETTER => format!("set {name}"),
            _ => name.to_string(),
        }
    }

    /// An abstract method's declaration as written, from its name on,
    /// with `get` or `set` before it, for a class to copy. Kotlin writes it
    /// from its signature, with types as it resolved them (`Int32` for
    /// `Int`).
    fn declaration_text(&self, m: NodeId) -> String {
        let tree = &self.lib.tree;
        // The `eq` that `@auto("==")` makes has no text of its own.
        if self.lib.source_text(tree.span(tree.children(m)[0])) != self.member_text(m) {
            let f = let_parts(tree, m).2;
            let param = f.and_then(|f| fn_parts(tree, f).0.first().copied());
            let ty = param.and_then(|p| let_parts(tree, p).1);
            let ty = ty
                .and_then(|t| self.lib.name(t))
                .map_or("", |n| self.lib.names.get(n));
            return format!("{}(other: {ty}): Boolean", self.member_text(m));
        }
        let start = tree.span(tree.children(m)[0]).start;
        let out_type = let_parts(tree, m).2.and_then(|f| fn_parts(tree, f).1);
        let end = out_type.map_or(tree.span(m).end, |t| tree.span(t).end);
        let text = self.lib.source_text(Span { start, end });
        let text = text.trim_end().trim_end_matches(';').trim_end();
        match tree.data(m) & ROLE_MASK {
            ROLE_GETTER => format!("get {text}"),
            ROLE_SETTER => format!("set {text}"),
            _ => text.to_string(),
        }
    }

    /// Whether a bare member name may be assigned from `scope`: a `var`
    /// field, a property with a setter, or a field without an initializer
    /// in its class's constructor.
    pub(crate) fn member_assignable(&self, member: SymbolId, scope: ScopeId) -> bool {
        let symbol = *self.scopes.symbol(member);
        let tree = &self.lib.tree;
        let same_name = self
            .scopes
            .get(symbol.owner)
            .names
            .iter()
            .filter(|(n, _)| *n == symbol.name);
        let decls: Vec<NodeId> = same_name
            .filter_map(|&(_, b)| self.scopes.symbol(b).decl)
            .collect();
        if decls
            .iter()
            .any(|&d| tree.data(d) & ROLE_MASK == ROLE_SETTER)
        {
            return true;
        }
        let Some(decl) = symbol.decl else {
            return false;
        };
        let data = tree.data(decl);
        if data & LET_VAR != 0 {
            return true;
        }
        // An inherited field is abstract.
        let own = self.scopes.resolved(tree.children(decl)[0]) == Some(member);
        if data & ROLE_MASK != 0 || data & LET_INIT != 0 || !own {
            return false;
        }
        // The nearest function must be the constructor's, directly in the class.
        let Some(&(_, f)) = self.enclosing(scope).last() else {
            return false;
        };
        let in_class = self
            .scopes
            .of_node(f)
            .and_then(|s| self.scopes.get(s).parent)
            == Some(symbol.owner);
        let class = self.scopes.get(symbol.owner).node;
        in_class
            && crate::core::class_parts(tree, class).2.iter().any(|&m| {
                tree.data(m) & ROLE_MASK == ROLE_CONSTRUCTOR
                    && crate::core::let_parts(tree, m).2 == Some(f)
            })
    }

    /// The nearest class's scope around `scope`.
    fn class_scope(&self, scope: ScopeId) -> Option<ScopeId> {
        let mut at = Some(scope);
        while let Some(id) = at {
            let s = self.scopes.get(id);
            if s.kind == ScopeKind::Class {
                return Some(id);
            }
            at = s.parent;
        }
        None
    }

    /// `this` is the enclosing class's synthetic `this`.
    pub(crate) fn expand_this(&mut self, call: NodeId, scope: ScopeId) {
        match self.class_scope(scope) {
            Some(class_scope) => {
                let symbol = self.scopes.get(class_scope).names[0].1;
                let span = self.lib.tree.span(call);
                let name = self.builtin_name(symbol, span, call);
                self.become_node(call, name);
            }
            None => self.error(call, Message::ThisOutsideClassBody),
        }
    }

    /// The member `this.name` means, for `this.name = value`: the
    /// enclosing class's own or inherited one, if it has one.
    pub(crate) fn this_member(
        &self,
        target: NodeId,
        scope: ScopeId,
        forced: bool,
    ) -> Result<Option<SymbolId>, Fact> {
        let tree = &self.lib.tree;
        let (&[dot, object, key], Some(class_scope)) =
            (tree.children(target), self.class_scope(scope))
        else {
            return Ok(None);
        };
        let is_dot = self
            .lib
            .name(dot)
            .is_some_and(|n| self.lib.names.get(n) == ".");
        let this = self.scopes.get(class_scope).names[0].1;
        let is_this = match tree.kind(object) {
            NodeKind::Call => tree
                .children(object)
                .first()
                .is_some_and(|&c| self.lib.value(c) == Some(&Value::Builtin(SyntaxBuiltin::This))),
            _ => self.scopes.resolved(object) == Some(this),
        };
        let Some(name) = self.lib.symbol(key).filter(|_| is_dot && is_this) else {
            return Ok(None);
        };
        let class = self.scopes.get(class_scope);
        if !class.complete && !forced {
            return Err(Fact::ScopeComplete(class_scope));
        }
        Ok(class
            .names
            .iter()
            .rev()
            .find(|&&(n, _)| n == name)
            .map(|&(_, b)| b))
    }

    /// Reports assigning a member that isn't assignable there, as Kotlin's
    /// typer does.
    pub(crate) fn report_member_assignment(&mut self, member: SymbolId, target: NodeId) {
        let symbol = *self.scopes.symbol(member);
        // The class declaring it, maybe a supertype.
        let declared = symbol
            .decl
            .and_then(|d| self.scopes.resolved(self.lib.tree.children(d)[0]))
            .map_or(symbol.owner, |b| self.scopes.symbol(b).owner);
        let class = self.member_text(self.scopes.get(declared).node).to_string();
        let name = self.lib.names.get(symbol.name).to_string();
        let span = self.lib.tree.span(target);
        self.lib
            .report(Level::Error, Message::IncompatibleUsage(name, class), span);
    }

    /// `{ a: 1, b }` arrives as `new void(\a 1, \b desugarPun())`, and `{
    /// class: C, a: 1 }` as `new C(\a 1)`; this lowers it towards a
    /// constructor call with its arguments placed, so no `\a` markers are
    /// left (see notes/language.md, "Object literals, not named
    /// arguments"). A pun `b` becomes the name `b`. With `class: C`, it's placed now
    /// ([`Settle::place_literal`]); otherwise its class waits for the type
    /// its place wants, once typing knows that
    /// ([`Settle::decide_object_literal`]), while its values settle as
    /// any others do. A spread's class waits for typing too, which lowers
    /// it ([`Settle::place_spread`]). Returns whether the call became
    /// something else, a block or an error.
    pub(crate) fn object_literal(
        &mut self,
        call: NodeId,
        scope: ScopeId,
        forced: bool,
    ) -> Result<bool, Fact> {
        let mut children = self.lib.tree.children(call).to_vec();
        let Some(&target) = children.get(1) else {
            return Ok(false);
        };
        let is_void = self.lib.value(target) == Some(&Value::Void);
        if !is_void && !children[2..].iter().any(|&c| self.lib.symbol(c).is_some()) {
            return Ok(false);
        }
        let Some(props) = self.literal_props(call) else {
            self.error(call, Message::MalformedSpecial("new".into()));
            return Ok(true);
        };
        if props.iter().skip(1).any(|&(name, _)| self.is_spread(name)) {
            self.error(call, Message::SpreadNotFirst);
            return Ok(true);
        }
        // A spread's class comes from its value's type, so it waits for
        // typing too ([`Settle::decide_spread`]).
        let spread = props.first().is_some_and(|&(name, _)| self.is_spread(name));
        let mut puns = false;
        for i in (3..children.len()).step_by(2) {
            let value = children[i];
            let is_pun = self.lib.tree.children(value).first().is_some_and(|&c| {
                self.lib.value(c) == Some(&Value::Builtin(SyntaxBuiltin::DesugarPun))
            });
            if is_pun {
                let key = children[i - 1];
                let name = self.lib.symbol(key).unwrap();
                let span = self.lib.tree.span(value);
                children[i] = self.lib.add_name(NodeKind::RightName, name, span, key);
                puns = true;
            }
        }
        if puns {
            self.set_children(call, &children);
        }
        if is_void || spread {
            self.object_literals.insert(call, scope);
            return Ok(false);
        }
        if self.lib.tree.kind(target) == NodeKind::RightName {
            self.resolve_name(target, scope, forced)?;
        }
        let Some(class) = self.scopes.resolved(target).and_then(|b| self.class_of(b)) else {
            match self.lib.tree.kind(target) {
                // Failing as the class's name did, which says why.
                NodeKind::Error => {
                    let index = self.lib.tree.data(target);
                    self.rewrite(call, NodeKind::Error, index, &[]);
                }
                _ => self.error(call, Message::NoSignatureMatches),
            }
            return Ok(true);
        };
        Ok(!matches!(
            self.place_literal(call, target, class),
            Placed::InPlace
        ))
    }

    /// Whether an object literal's property name is a spread's, `\...`.
    /// By text: the parser's interned id for it (`sym.surprise_me`) stays
    /// in the parser, and comparing three bytes costs no more than
    /// looking the name up.
    pub(crate) fn is_spread(&self, name: NameId) -> bool {
        self.lib.names.get(name) == "..."
    }

    /// An object literal's names and values, as `new C(\a 1, \b 2)` gives
    /// them, or `None` if they aren't in pairs, each a name and a value.
    pub(crate) fn literal_props(&self, call: NodeId) -> Option<Vec<(NameId, NodeId)>> {
        let pairs = self.lib.tree.children(call).get(2..)?;
        (pairs.chunks(2))
            .map(|pair| match *pair {
                [key, value] => Some((self.lib.symbol(key)?, value)),
                _ => None,
            })
            .collect()
    }

    /// Makes an object literal, `new C(\a 1, \b 2)`, whose class `class`
    /// `class_name` names, a constructor call with its arguments placed,
    /// with null for skipped parameters, so their defaults, and "No value
    /// passed for x" for a skipped one without a default. Values run in the
    /// order written: if that's not the parameters' order, through
    /// temporaries, `do { let t1 = b; let t2 = a; new C(t2, t1) }`, which
    /// literals needn't use.
    pub(crate) fn place_literal(
        &mut self,
        call: NodeId,
        class_name: NodeId,
        class: NodeId,
    ) -> Placed {
        let props = self.literal_props(call).unwrap_or_default();
        let callee = self.lib.tree.children(call)[0];
        self.read(class);
        // Each parameter's value, by its place in `props`.
        let params = crate::core::constructor_params(&self.lib.tree, class);
        let param_name = |s: &Self, p: NodeId| s.lib.name(s.lib.tree.children(p)[0]);
        let mut placed: Vec<Option<usize>> = vec![None; params.len()];
        for (i, &(name, _)) in props.iter().enumerate() {
            let at = params
                .iter()
                .position(|&p| param_name(self, p) == Some(name));
            match at {
                Some(at) if placed[at].is_none() => placed[at] = Some(i),
                // Said at the property, with what was likely meant.
                None => {
                    let names: Vec<&str> = (params.iter())
                        .filter_map(|&p| param_name(self, p))
                        .map(|n| self.lib.names.get(n))
                        .collect();
                    let typed = self.lib.names.get(name);
                    let has = match suggest(typed, names.iter().copied()) {
                        Some(meant) => format!("did you mean `{meant}`?"),
                        None => {
                            let names = names.iter().map(|n| format!("`{n}`")).collect();
                            format!("it has {}", listed(names))
                        }
                    };
                    let message = Message::NoLiteralProperty(
                        self.member_text(class).into(),
                        typed.into(),
                        has,
                    );
                    let key = self.lib.tree.children(call)[2 + 2 * i];
                    let index = (self.lib).report(Level::Error, message, self.lib.tree.span(key));
                    self.rewrite(call, NodeKind::Error, index, &[]);
                    return Placed::Error;
                }
                Some(_) => {
                    self.error(call, Message::NoSignatureMatches);
                    return Placed::Error;
                }
            }
        }
        // The first parameter without a default that's skipped.
        let missing = (placed.iter().zip(&params)).find(|&(slot, &p)| {
            slot.is_none() && crate::core::let_parts(&self.lib.tree, p).2.is_none()
        });
        if let Some((_, &p)) = missing {
            let text = self.lib.names.get(param_name(self, p).unwrap()).to_string();
            self.error(call, Message::NoValuePassed(text));
            return Placed::Error;
        }
        let in_order = placed.iter().flatten().is_sorted();
        let span = self.lib.tree.span(call);
        let mut temporaries = Vec::new();
        let mut values = Vec::with_capacity(props.len());
        for &(_, value) in &props {
            // Literals can't be affected by what runs between.
            if in_order
                || matches!(
                    self.lib.tree.kind(value),
                    NodeKind::Value | NodeKind::Fn | NodeKind::Fun
                )
            {
                values.push(value);
                continue;
            }
            let t = self.lib.names.temporary("arg");
            let value_span = self.lib.tree.span(value);
            let left = (self.lib).add_name(NodeKind::LeftName, t, value_span, value);
            let decl = self.make_let(left, None, Some(value), 0, value_span, value);
            let used = (self.lib).add_name(NodeKind::RightName, t, value_span, value);
            temporaries.push((decl, used));
            values.push(used);
        }
        let last = placed
            .iter()
            .rposition(Option::is_some)
            .map_or(0, |i| i + 1);
        let mut args = vec![callee, class_name];
        for slot in &placed[..last] {
            args.push(match *slot {
                Some(i) => values[i],
                None => self.lib.add_value(Value::Null, span, call),
            });
        }
        if temporaries.is_empty() {
            self.set_children(call, &args);
            return Placed::InPlace;
        }
        let mut statements: Vec<NodeId> = temporaries.iter().map(|&(decl, _)| decl).collect();
        statements.push(self.lib.add(NodeKind::Call, span, 0, &args, call));
        self.rewrite(call, NodeKind::Block, 0, &statements);
        Placed::Block(temporaries)
    }

    /// `new I()` can't make an instance of an interface: its name becomes
    /// an error. For a `@fun` interface's, `new Check(p)`, the error
    /// suggests the call of its name that converts a function value to it,
    /// `Check(p)` ([`Settle::fun_conversion_call`]), which it still does.
    pub(crate) fn check_new(
        &mut self,
        call: NodeId,
        scope: ScopeId,
        forced: bool,
    ) -> Result<(), Fact> {
        let Some(&target) = self.lib.tree.children(call).get(1) else {
            return Ok(());
        };
        // `new ns.C()` names a namespace's class: by now `ns.C` is the
        // export's name. Any other `a.C`, `a` a value, class, or local,
        // is an error, `new C<T>()` or not.
        let tree = &self.lib.tree;
        let class = match *tree.children(target) {
            [angle, class, ..]
                if self.lib.value(angle) == Some(&Value::Builtin(SyntaxBuiltin::Angle)) =>
            {
                class
            }
            _ => target,
        };
        // `new ns.C<T>()`'s class, before its visit would get to it.
        self.namespace_member(class, scope, forced)?;
        let tree = &self.lib.tree;
        if let [dot, object, _] = *tree.children(class) {
            let is_dot = tree.kind(dot) == NodeKind::BuiltinName
                && (self.lib.name(dot)).is_some_and(|n| self.lib.names.get(n) == ".");
            if is_dot {
                let span = tree.span(object);
                let text = self.lib.source_text(span).to_string();
                self.error(class, Message::NewQualifierNotNamespace(text));
                return Ok(());
            }
        }
        self.resolve_name(class, scope, forced)?;
        // Core's `@fun` interfaces, as `Mapper`, are builtin types.
        if let Some(name) = self.builtin_fun_interface(class) {
            let message = self.fun_new_message(call, name.to_string());
            self.error(target, message);
            return Ok(());
        }
        let decl = self.scopes.resolved(class).and_then(|b| self.type_decl(b));
        let Some(decl) = decl.filter(|&d| self.lib.tree.data(d) & CLASS_INTERFACE != 0) else {
            return Ok(());
        };
        let name = self.member_text(decl).to_string();
        let message = match self.lib.tree.data(decl) & CLASS_FUN != 0 {
            true => self.fun_new_message(call, name),
            false => Message::CannotInstantiateAbstractType(name),
        };
        self.error(target, message);
        Ok(())
    }

    /// The error for `new Check(p)`, a `@fun` interface `name`'s, which
    /// suggests its conversion, `Check(p)`.
    fn fun_new_message(&self, call: NodeId, name: String) -> Message {
        let tree = &self.lib.tree;
        let text = |n: NodeId| self.lib.source_text(tree.span(n));
        let args: Vec<&str> = tree.children(call)[2..].iter().map(|&a| text(a)).collect();
        let conversion = format!("{}({})", text(tree.children(call)[1]), args.join(", "));
        Message::FunNew(name, conversion)
    }

    /// The name of core's `@fun` interface that `name`, a resolved name,
    /// names, as `Mapper`, if it names one
    /// ([`crate::typing::is_core_fun_interface`]).
    pub(crate) fn builtin_fun_interface(&self, name: NodeId) -> Option<&'static str> {
        let i = self.scopes.type_builtin(&self.lib.tree, name)?;
        let name = crate::builtins::TYPES[i as usize];
        crate::typing::is_core_fun_interface(i).then_some(name)
    }

    /// `Check(p)`, a call of a `@fun` interface's name, maybe given type
    /// arguments, as `Mapper<Int, Boolean>(f)`, a namespace's, or core's,
    /// as `Predicate(p)`, converts `p` to it: the call becomes `new
    /// Check(p)`, which typing, the
    /// interpreter, and tmpl take as that conversion, as Go converts with
    /// `T(x)` and Kotlin a lambda with `Check { … }`. `new` written out is
    /// an error ([`Settle::check_new`]). Whether it was one.
    pub(crate) fn fun_conversion_call(
        &mut self,
        call: NodeId,
        scope: ScopeId,
        forced: bool,
    ) -> Result<bool, Fact> {
        let callee = self.lib.tree.children(call)[0];
        self.namespace_member(callee, scope, forced)?;
        let tree = &self.lib.tree;
        let head = match *tree.children(callee) {
            _ if tree.kind(callee) == NodeKind::RightName => callee,
            [angle, head, ..]
                if tree.kind(callee) == NodeKind::Call
                    && self.lib.value(angle) == Some(&Value::Builtin(SyntaxBuiltin::Angle)) =>
            {
                self.namespace_member(head, scope, forced)?;
                head
            }
            _ => return Ok(false),
        };
        if self.lib.tree.kind(head) != NodeKind::RightName || self.is_temporary(head) {
            return Ok(false);
        }
        self.resolve_name(head, scope, forced)?;
        let decl = self.scopes.resolved(head).and_then(|b| self.type_decl(b));
        let fun = CLASS_INTERFACE | CLASS_FUN;
        let declared = decl.is_some_and(|d| self.lib.tree.data(d) & fun == fun);
        if !declared && self.builtin_fun_interface(head).is_none() {
            return Ok(false);
        }
        let start = self.lib.tree.span(call).start;
        let new = self.scopes.hidden(Builtin::Function(Function::New));
        let new = self.builtin_name(new, Span { start, end: start }, call);
        // `Mapper<A, B>(f)` is parsed as a call with type arguments, which
        // `new` takes on its type, `new Mapper<A, B>(f)`.
        let (mut types, mut args) = (Vec::new(), Vec::new());
        let mut rest = self.lib.tree.children(call)[1..].iter().copied();
        while let Some(arg) = rest.next() {
            match self.lib.symbol(arg) {
                Some(key) if self.lib.names.get(key) == "typeArg" => types.extend(rest.next()),
                _ => args.push(arg),
            }
        }
        let target = match types.is_empty() {
            true => callee,
            false => {
                let span = Span {
                    start: self.lib.tree.span(callee).start,
                    end: self.lib.tree.span(*types.last().unwrap()).end,
                };
                let angle = Value::Builtin(SyntaxBuiltin::Angle);
                let angle = self.lib.add_value(angle, Span { start, end: start }, call);
                let children: Vec<NodeId> = [angle, callee].into_iter().chain(types).collect();
                self.lib.add(NodeKind::Call, span, 0, &children, call)
            }
        };
        let children: Vec<NodeId> = [new, target].into_iter().chain(args).collect();
        let data = self.lib.tree.data(call);
        self.rewrite(call, NodeKind::Call, data, &children);
        Ok(true)
    }

    /// The classes visible from `scope` whose constructors take every
    /// name, each with the nearest symbol for it, as Kotlin's
    /// `ConvertObjectLiteralNew` finds them; it waits for incomplete
    /// scopes on the way out, so that none is missed.
    pub(crate) fn matching_classes(
        &mut self,
        names: &[NameId],
        scope: ScopeId,
        forced: bool,
    ) -> Result<Vec<(SymbolId, NodeId)>, Fact> {
        let mut found: Vec<(SymbolId, NodeId)> = Vec::new();
        // Names seen nearer, which shadow farther ones, as a REPL input's
        // class shadows an earlier input's of the same name.
        let mut seen = std::collections::HashSet::new();
        let mut at = Some(scope);
        while let Some(id) = at.filter(|&id| id != crate::scope::BUILTINS) {
            let s = self.scopes.get(id);
            if !s.complete && !forced {
                return Err(Fact::ScopeComplete(id));
            }
            for &(name, symbol) in s.names.iter().rev() {
                if !seen.insert(name) {
                    continue;
                }
                let Some(class) = self.class_of(symbol) else {
                    continue;
                };
                if self.takes_names(class, names) && !found.iter().any(|&(_, c)| c == class) {
                    found.push((symbol, class));
                }
            }
            at = s.parent;
        }
        Ok(found)
    }

    /// Whether a class's constructor takes every name: its constructor's
    /// parameters, or its header's; body fields don't count.
    pub(crate) fn takes_names(&self, class: NodeId, names: &[NameId]) -> bool {
        let params = crate::core::constructor_params(&self.lib.tree, class);
        names.iter().all(|&n| {
            (params.iter()).any(|&p| self.lib.name(self.lib.tree.children(p)[0]) == Some(n))
        })
    }

    /// The error for an object literal whose names fit `found`'s classes,
    /// if not exactly one: "No signature matches" for none, and "Multiple
    /// types have matching constructors: A, B" for several, as Kotlin
    /// reports them.
    pub(crate) fn matching_error(&self, found: &[(SymbolId, NodeId)]) -> Message {
        if found.is_empty() {
            return Message::NoSignatureMatches;
        }
        let mut texts: Vec<&str> = found
            .iter()
            .map(|&(b, _)| self.lib.names.get(self.scopes.symbol(b).name))
            .collect();
        texts.sort();
        Message::MultipleConstructorsMatch(texts.join(", "))
    }

    /// The concrete class a symbol names.
    pub(crate) fn class_of(&self, symbol: SymbolId) -> Option<NodeId> {
        self.type_decl(symbol)
            .filter(|&c| self.lib.tree.data(c) & CLASS_INTERFACE == 0)
    }

    /// The class or interface a symbol names: one declared there, or one
    /// an alias, an import, or a namespace names ([`Scopes::type_symbol`]).
    pub(crate) fn type_decl(&self, symbol: SymbolId) -> Option<NodeId> {
        let tree = &self.lib.tree;
        let decl = self
            .scopes
            .symbol(self.scopes.type_symbol(tree, symbol))
            .decl?;
        (tree.kind(decl) == NodeKind::Class).then_some(decl)
    }

    /// The type expression an alias names ([`Scopes::alias_init`]). An
    /// alias is the type it names wherever a type is wanted, so `new`,
    /// `extends`, `is` and `as`, annotations, and bounds check it as that
    /// type ([`Settle::type_decl`], `typing`'s `eval_type`;
    /// notes/typing.md, "Type aliases").
    pub(crate) fn alias_init(&self, symbol: SymbolId) -> Option<NodeId> {
        self.scopes.alias_init(&self.lib.tree, symbol)
    }
}

/// Whether a member has a name of its own: not a constructor.
fn is_named(tree: &temper_syntax::tree::Tree, member: NodeId) -> bool {
    tree.data(member) & ROLE_MASK != ROLE_CONSTRUCTOR
}

/// Whether a member is static.
fn is_static(tree: &temper_syntax::tree::Tree, member: NodeId) -> bool {
    tree.data(member) & MEMBER_STATIC != 0
}

/// How widely a member is visible: private, protected, then public, the
/// default.
pub(crate) fn visibility_rank(data: u32) -> u8 {
    if data & MEMBER_PRIVATE != 0 {
        0
    } else if data & MEMBER_PROTECTED != 0 {
        1
    } else {
        2
    }
}

/// `a`, `a and b`, or `a, b, and c`.
fn listed(items: Vec<String>) -> String {
    match items.as_slice() {
        [] => "none".into(),
        [one] => one.clone(),
        [a, b] => format!("{a} and {b}"),
        [rest @ .., last] => format!("{}, and {last}", rest.join(", ")),
    }
}

/// The name among `names` that `typed` most likely meant: the same but
/// for case, or else the nearest within two edits, if one is.
fn suggest<'a>(typed: &str, names: impl Iterator<Item = &'a str> + Clone) -> Option<&'a str> {
    let lower = typed.to_lowercase();
    if let Some(same) = names.clone().find(|n| n.to_lowercase() == lower) {
        return Some(same);
    }
    (names.map(|n| (distance(&lower, &n.to_lowercase()), n)))
        .filter(|(d, _)| *d <= 2)
        .min_by_key(|(d, _)| *d)
        .map(|(_, n)| n)
}

/// Edits from one text to another: insertions, deletions, substitutions,
/// and swaps of neighbors, each one.
fn distance(a: &str, b: &str) -> usize {
    let (a, b): (Vec<char>, Vec<char>) = (a.chars().collect(), b.chars().collect());
    let mut rows = vec![(0..=b.len()).collect::<Vec<_>>(); a.len() + 1];
    for (i, row) in rows.iter_mut().enumerate() {
        row[0] = i;
    }
    for i in 1..=a.len() {
        for j in 1..=b.len() {
            let cost = usize::from(a[i - 1] != b[j - 1]);
            let mut d = (rows[i - 1][j] + 1)
                .min(rows[i][j - 1] + 1)
                .min(rows[i - 1][j - 1] + cost);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                d = d.min(rows[i - 2][j - 2] + 1);
            }
            rows[i][j] = d;
        }
    }
    rows[a.len()][b.len()]
}
