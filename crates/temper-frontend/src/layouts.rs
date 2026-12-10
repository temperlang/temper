//! Binary layouts (RFC 664): `@layout` on a `@data` class, with a byte
//! order and a field layout on each property, generates a codec for it.
//!
//! The `@` macro records a class's decorations ([`Settle::layout_decoration`])
//! and the `class` macro its properties' ([`LayoutState::fields`]); when
//! the `class` macro lowers a class marked `@layout`
//! ([`Settle::layout_class`]), it checks the rules L1 to L4 and L8 that
//! need only syntax, reporting every problem at once, and if there are
//! none, writes L5's members as Temper text with placeholders
//! ([`crate::fragment`]): `byteSize`, a constructor that checks each
//! value (L6), `encodeTo`, `decode`, `decodeExact`, `encode`, and a
//! private helper per way decoding can fail. Builtins in it are resolved
//! already, so the user's names can't capture them. Offsets are literals
//! plus nested layouts' `byteSize`s, so nothing in the code changes
//! once it's written.
//!
//! Once expansion has settled and names are resolved
//! ([`Settle::settle_layouts`]), each layout is sized, to report one
//! containing itself or one too large for an `Int` to count, and its
//! properties' types are checked to be core's. A nested type that's no
//! layout, or one that failed, makes the generated code's uses of it
//! error nodes, as does a type that isn't core's, so typing adds nothing
//! to the one error.

use crate::builtins::{Builtin, TYPES};
use crate::core::{
    LET_INIT, LET_VAR, MEMBER_STATIC, ROLE_CONSTRUCTOR, ROLE_MASK, ROLE_PARAM, let_parts,
};
use crate::fragment::{Gen, Sub};
use crate::library::{LayoutProblem, Level, Message};
use crate::settle::Settle;
use crate::widths::{Holder, Order, WIDTHS, Width};
use std::collections::HashMap;
use std::fmt::Write;
use temper_syntax::ast::{Builtin as SyntaxBuiltin, Value};
use temper_syntax::names::NameId;
use temper_syntax::tree::{NodeId, NodeKind, Span};

/// The field layouts a type takes, `@u8, @i8, or @i32`.
fn takes(holder: Holder) -> String {
    let names: Vec<String> = (WIDTHS.iter())
        .filter(|w| w.holder() == holder)
        .map(|w| format!("@{}", w.name()))
        .collect();
    match names.as_slice() {
        [one] => one.clone(),
        [a, b] => format!("{a} or {b}"),
        [rest @ .., last] => format!("{}, or {last}", rest.join(", ")),
        [] => String::new(),
    }
}

/// What a Temper literal of a type ends with.
fn literal_suffix(holder: Holder) -> &'static str {
    match holder {
        Holder::Int64 => "i64",
        Holder::Int | Holder::Float64 => "",
    }
}

/// A decorator layouts read, by its text.
#[derive(Clone, Copy, Debug)]
enum Decor {
    Width(Width),
    Order(Order),
    Count,
    Pad,
    CheckedPad,
}

fn decor_named(text: &str) -> Option<Decor> {
    match text {
        "be" => Some(Decor::Order(Order::Be)),
        "le" => Some(Decor::Order(Order::Le)),
        "count" => Some(Decor::Count),
        "pad" => Some(Decor::Pad),
        "checkedPad" => Some(Decor::CheckedPad),
        _ => WIDTHS
            .iter()
            .find(|w| w.name() == text)
            .map(|&w| Decor::Width(w)),
    }
}

/// Whether a decorator's text is one a layout's property may have.
pub(crate) fn is_field_layout(text: &str) -> bool {
    decor_named(text).is_some()
}

/// Padding: zero bytes, ignored when decoding unless `checked`.
#[derive(Clone, Copy, Debug, Default)]
struct Pad {
    bytes: u32,
    checked: bool,
}

/// One value's encoding: a number of a width in a byte order, a Boolean's
/// byte, or a nested layout's, by its type.
#[derive(Clone, Copy, Debug)]
enum Scalar {
    Number(Width, Order),
    Boolean,
    Nested(NodeId),
}

/// A property's encoding.
#[derive(Clone, Copy, Debug)]
enum Kind {
    One(Scalar),
    /// `@count(n)` `Bytes`: n.
    Bytes(u32),
    /// A `@count(n)` list: its elements' encoding, their type, and n.
    List {
        scalar: Scalar,
        element: NodeId,
        count: u32,
    },
}

impl Kind {
    /// What it takes: constant bytes, and a count of a nested layout's.
    fn extent(self) -> Extent {
        let (bytes, nested) = match self {
            Kind::One(Scalar::Number(w, _)) => (u64::from(w.bytes()), None),
            Kind::One(Scalar::Boolean) => (1, None),
            Kind::One(Scalar::Nested(ty)) => (0, Some((ty, 1))),
            Kind::Bytes(n) => (u64::from(n), None),
            Kind::List {
                scalar: Scalar::Number(w, _),
                count,
                ..
            } => (u64::from(w.bytes()) * u64::from(count), None),
            Kind::List {
                scalar: Scalar::Boolean,
                count,
                ..
            } => (u64::from(count), None),
            Kind::List {
                scalar: Scalar::Nested(ty),
                count,
                ..
            } => (0, Some((ty, u64::from(count)))),
        };
        Extent { bytes, nested }
    }

    /// The nested layout's type it encodes, if any.
    fn nested(self) -> Option<NodeId> {
        self.extent().nested.map(|(ty, _)| ty)
    }
}

/// A field's size: `bytes`, plus a count of a nested layout's, by its type.
struct Extent {
    bytes: u64,
    nested: Option<(NodeId, u64)>,
}

#[derive(Clone, Copy, Debug)]
struct Field {
    name: NameId,
    ty: NodeId,
    default: Option<NodeId>,
    /// Before it.
    pad: Pad,
    kind: Kind,
}

#[derive(Debug)]
struct Layout {
    class: NodeId,
    name: NameId,
    fields: Vec<Field>,
    trailing: Pad,
    /// Each copy of the class's own nodes in its generated code, with what
    /// it copies: the uses a type's error makes error nodes.
    copies: Vec<(NodeId, NodeId)>,
    /// The first error reported for it, which kept its members from being
    /// generated; none once they are.
    error: Option<u32>,
    size: Size,
}

/// A class's `@pad(n)` or `@checkedPad(n)`, trailing padding.
#[derive(Clone, Copy, Debug)]
struct TrailingPad {
    decorator: NodeId,
    checked: bool,
}

/// A class's or interface's layout decorations, as the `@` macro finds
/// them, until the `class` macro reads them.
#[derive(Debug, Default)]
pub(crate) struct Marks {
    layout: bool,
    orders: Vec<Order>,
    data: bool,
    trailing: Vec<TrailingPad>,
    /// Field layouts and `@count`, which go on properties.
    misplaced: Vec<NodeId>,
    /// Where its first decoration starts, where generated code is spanned.
    at: Option<u32>,
}

/// What layouts keep between steps.
#[derive(Debug, Default)]
pub(crate) struct LayoutState {
    /// Each class's decorations, by its declaration.
    pub marks: HashMap<NodeId, Marks>,
    /// Each class header parameter's field layout decorators, by its
    /// member `Let`, until its class is lowered.
    pub fields: HashMap<NodeId, Vec<NodeId>>,
    /// Every class marked `@layout`, generated or not.
    layouts: Vec<Layout>,
}

/// A property's type, as far as its field layout goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Shape {
    Numeric(Holder),
    Boolean,
    Bytes,
    /// `List<T>`, with `T`.
    List(NodeId),
    Nullable,
    /// A builtin type without a fixed size, or anything else written.
    Unsized,
    /// A name, which may be a nested layout's.
    Named,
}

/// A layout's size, as [`Settle::settle_layouts`] works it out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Size {
    Unknown,
    /// Being sized: met again, it contains itself.
    Visiting,
    Known(u64),
    Failed,
}

/// A position in a layout's encoding: constant bytes, and counts of nested
/// layouts' `byteSize`s, by their types, one per type's text.
#[derive(Clone, Debug, Default)]
struct Offset {
    bytes: u64,
    nested: Vec<(NodeId, u64)>,
}

/// A way decoding fails as data, each through its own private helper.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Failure {
    Truncated,
    ExtraBytes,
    BadBoolean,
    BadPadding,
}

impl Failure {
    fn helper(self) -> &'static str {
        match self {
            Failure::Truncated => "truncated",
            Failure::ExtraBytes => "extraBytes",
            Failure::BadBoolean => "badBoolean",
            Failure::BadPadding => "badPadding",
        }
    }
}

const FAILURES: [Failure; 4] = [
    Failure::Truncated,
    Failure::ExtraBytes,
    Failure::BadBoolean,
    Failure::BadPadding,
];

const GENERATED: [&str; 5] = ["byteSize", "encodeTo", "decode", "decodeExact", "encode"];

fn generated_signature(member: &str, class: &str) -> String {
    match member {
        "byteSize" => "static byteSize: Int".into(),
        "encodeTo" => format!("static encodeTo(value: {class}, out: BytesBuilder): Void"),
        "decode" => format!("static decode(bytes: Bytes, offset: Int): {class} throws Bubble"),
        "decodeExact" => format!("static decodeExact(bytes: Bytes): {class} throws Bubble"),
        "encode" => "encode(): Bytes".into(),
        helper => format!("private static {helper}(): Void throws Bubble"),
    }
}

fn zeros(bytes: u32) -> String {
    match bytes {
        0 => String::new(),
        1 => "out.appendU8(0);\n".into(),
        n => format!("for (var i = 0; i < {n}; ++i) {{ out.appendU8(0); }}\n"),
    }
}

/// `if (v < lo || v > hi) { panic("value ${v} out of range for u8"); }`,
/// where the width's range is less than its holder's.
fn range_check(g: &mut Gen, width: Width, value: &str) -> String {
    let Some((lo, hi)) = width.range() else {
        return String::new();
    };
    let suffix = literal_suffix(width.holder());
    let message = width.out_of_range(&format!("${{{value}}}"));
    let panic = g.builtin("panic");
    format!("if ({value} < {lo}{suffix} || {value} > {hi}{suffix}) {{ {panic}(\"{message}\"); }}\n")
}

/// `let r = v.roundToFloat32();` and a panic if a finite `v` rounded to an
/// infinity, which no f32 field holds as `v`'s value.
fn f32_round(g: &mut Gen, value: &str, rounded: &str) -> String {
    let max = format!("{:?}", f64::from(f32::MAX));
    let message = Width::F32.out_of_range(&format!("${{{value}}}"));
    let panic = g.builtin("panic");
    format!(
        "let {rounded} = {value}.roundToFloat32();\n\
         if ({rounded} > {max} && {value} < {rounded}) {{ {panic}(\"{message}\"); }}\n\
         if ({rounded} < -{max} && {value} > {rounded}) {{ {panic}(\"{message}\"); }}\n"
    )
}

/// Why a field has no byte order of its own (L3), if it hasn't.
fn unordered(kind: Kind) -> Option<String> {
    match kind {
        Kind::One(scalar) | Kind::List { scalar, .. } => match scalar {
            Scalar::Number(w, _) if w.bytes() == 1 => Some(format!(
                "@{} is one byte, which has no byte order",
                w.name()
            )),
            Scalar::Number(..) => None,
            Scalar::Boolean => Some("a Boolean is one byte, which has no byte order".into()),
            Scalar::Nested(_) => Some("a nested layout keeps its own byte order".into()),
        },
        Kind::Bytes(_) => Some("Bytes have no byte order".into()),
    }
}

impl Settle {
    fn member_name(&self, node: NodeId) -> Option<NameId> {
        let tree = &self.lib.tree;
        match *tree.children(node) {
            [dot, _, key] if tree.kind(node) == NodeKind::Call => {
                let is_dot = self
                    .lib
                    .name(dot)
                    .is_some_and(|n| self.lib.names.get(n) == ".");
                match (is_dot, self.lib.value(key)) {
                    (true, Some(&Value::Symbol(name))) => Some(name),
                    _ => None,
                }
            }
            _ => None,
        }
    }

    /// A decorator's name, as `u8` in `@u8` and `@binary.u8`, and whether
    /// it's written bare, without arguments.
    fn named_decorator(&self, decorator: NodeId) -> Option<(NameId, bool)> {
        if let Some(name) = self.member_name(decorator) {
            return Some((name, true));
        }
        let tree = &self.lib.tree;
        let callee = match tree.kind(decorator) {
            NodeKind::Call => *tree.children(decorator).first()?,
            _ => decorator,
        };
        let bare = callee == decorator;
        let name = self.member_name(callee).or_else(|| self.lib.name(callee))?;
        Some((name, bare))
    }

    pub(crate) fn decorator_text(&self, decorator: NodeId) -> String {
        (self.named_decorator(decorator))
            .map_or(String::new(), |(n, _)| self.lib.names.get(n).to_string())
    }

    /// Whether a decorated statement declares a class or an interface.
    fn declares_type(&self, target: NodeId) -> bool {
        let (_, decorated) = self.decorators(target);
        let tree = &self.lib.tree;
        let callee = match tree.kind(decorated) {
            NodeKind::Call => tree.children(decorated).first().copied(),
            _ => None,
        };
        (callee.and_then(|c| self.lib.name(c)))
            .is_some_and(|n| matches!(self.lib.names.get(n), "class" | "interface"))
    }

    /// Records a layout decoration of `call`, `@decorator target`, if
    /// `target` declares a class or interface.
    pub(crate) fn layout_decoration(&mut self, call: NodeId, decorator: NodeId, target: NodeId) {
        let Some((text, bare)) = self.named_decorator(decorator) else {
            return;
        };
        if !self.declares_type(target) {
            return;
        }
        let text = self.lib.names.get(text);
        let known = match (text, bare) {
            ("layout" | "be" | "le" | "data", true) | ("pad" | "checkedPad", _) => true,
            ("layout" | "be" | "le" | "data", false) => false,
            (t, _) => is_field_layout(t),
        };
        if !known {
            return;
        }
        let at = self.lib.tree.span(call).start;
        let marks = self.layouts.marks.entry(call).or_default();
        marks.at.get_or_insert(at);
        match text {
            "layout" => marks.layout = true,
            "be" => marks.orders.push(Order::Be),
            "le" => marks.orders.push(Order::Le),
            "data" => marks.data = true,
            "pad" | "checkedPad" => marks.trailing.push(TrailingPad {
                decorator,
                checked: text == "checkedPad",
            }),
            _ => marks.misplaced.push(decorator),
        }
    }

    fn layout_constant(&self, decorator: NodeId) -> Option<u32> {
        let tree = &self.lib.tree;
        match *tree.children(decorator) {
            [_, arg] if tree.kind(decorator) == NodeKind::Call => match self.lib.value(arg) {
                Some(&Value::Int32(n)) => u32::try_from(n).ok(),
                _ => None,
            },
            _ => None,
        }
    }

    fn shape(&self, ty: NodeId) -> Shape {
        let tree = &self.lib.tree;
        match tree.kind(ty) {
            NodeKind::RightName => {
                let text = self.lib.name(ty).map_or("", |n| self.lib.names.get(n));
                match text {
                    "Int" | "Int32" => Shape::Numeric(Holder::Int),
                    "Int64" => Shape::Numeric(Holder::Int64),
                    "Float64" => Shape::Numeric(Holder::Float64),
                    "Boolean" => Shape::Boolean,
                    "Bytes" => Shape::Bytes,
                    t if TYPES.contains(&t) => Shape::Unsized,
                    _ => Shape::Named,
                }
            }
            NodeKind::Call => match *tree.children(ty) {
                [callee, _]
                    if self.lib.name(callee).map(|n| self.lib.names.get(n)) == Some("?") =>
                {
                    Shape::Nullable
                }
                [callee, base, element]
                    if self.lib.value(callee) == Some(&Value::Builtin(SyntaxBuiltin::Angle))
                        && self.lib.name(base).map(|n| self.lib.names.get(n)) == Some("List") =>
                {
                    Shape::List(element)
                }
                _ => Shape::Unsized,
            },
            _ => Shape::Unsized,
        }
    }

    fn type_text(&self, ty: NodeId) -> String {
        self.lib.source_text(self.lib.tree.span(ty)).to_string()
    }

    fn scalar(
        &self,
        shape: Shape,
        widths: &[(Width, String)],
        order: Order,
        property: &str,
        ty: NodeId,
        element: NodeId,
    ) -> Result<Scalar, LayoutProblem> {
        let p = property.to_string();
        let t = self.type_text(ty);
        let mismatch = |written: &String, fits: String| {
            LayoutProblem::WidthMismatch(written.clone(), p.clone(), t.clone(), fits)
        };
        match (shape, widths) {
            (Shape::Numeric(n), []) => Err(LayoutProblem::NeedsFieldLayout(p, t, takes(n))),
            (Shape::Numeric(n), [(w, _)]) if w.holder() == n => Ok(Scalar::Number(*w, order)),
            (Shape::Numeric(_) | Shape::Named, [(w, written)]) => Err(mismatch(
                written,
                format!("@{} needs {}", w.name(), w.holder().name()),
            )),
            (Shape::Numeric(_) | Shape::Named, [_, _, ..]) => {
                Err(LayoutProblem::SeveralFieldLayouts(p))
            }
            (Shape::Boolean, []) => Ok(Scalar::Boolean),
            (Shape::Boolean, [(_, written), ..]) => {
                Err(mismatch(written, "Boolean needs no field layout".into()))
            }
            (Shape::Named, []) => Ok(Scalar::Nested(element)),
            (Shape::Nullable, _) => Err(LayoutProblem::Nullable(p)),
            (Shape::Bytes | Shape::List(_) | Shape::Unsized, _) => {
                Err(LayoutProblem::NoFixedSize(p, t))
            }
        }
    }

    fn layout_field(
        &self,
        member: NodeId,
        decorators: &[NodeId],
        order: Order,
    ) -> Result<Field, (LayoutProblem, Span)> {
        let tree = &self.lib.tree;
        let (name_node, ty, default) = let_parts(tree, member);
        let name = self.lib.name(name_node).unwrap();
        let p = self.lib.names.get(name).to_string();
        let at = tree.span(name_node);
        if tree.data(member) & LET_VAR != 0 {
            return Err((LayoutProblem::Var(p), at));
        }
        let Some(ty) = ty else {
            return Err((LayoutProblem::Untyped(p), at));
        };
        let mut widths = Vec::new();
        let mut orders = Vec::new();
        let mut counts = Vec::new();
        let mut pads = Vec::new();
        for &d in decorators {
            let written = self.decorator_text(d);
            let span = tree.span(d);
            let constant = |s: &Self| {
                (s.layout_constant(d)).ok_or((LayoutProblem::NeedsConstant(written.clone()), span))
            };
            match decor_named(&written) {
                Some(Decor::Width(w)) => widths.push((w, written.clone())),
                Some(Decor::Order(o)) => orders.push((o, written.clone())),
                Some(Decor::Count) => counts.push((constant(self)?, written.clone())),
                Some(Decor::Pad) => pads.push(Pad {
                    bytes: constant(self)?,
                    checked: false,
                }),
                Some(Decor::CheckedPad) => pads.push(Pad {
                    bytes: constant(self)?,
                    checked: true,
                }),
                None => {}
            }
        }
        let t = self.type_text(ty);
        let shape = self.shape(ty);
        let misplaced = |written: &String, fits: &str| {
            Err((
                LayoutProblem::WidthMismatch(written.clone(), p.clone(), t.clone(), fits.into()),
                at,
            ))
        };
        if orders.len() > 1 {
            return Err((LayoutProblem::FieldOrders(p), at));
        }
        if counts.len() > 1 {
            return Err((LayoutProblem::SeveralCounts(p), at));
        }
        if pads.len() > 1 {
            return Err((LayoutProblem::SeveralPads(p), at));
        }
        let pad = pads.first().copied().unwrap_or_default();
        let field_order = orders.first().map(|(o, _)| *o);
        let kind = match (shape, counts.pop()) {
            (Shape::Bytes, Some((n, _))) if widths.is_empty() => Kind::Bytes(n),
            (Shape::Bytes, None) if widths.is_empty() => {
                let problem = LayoutProblem::NeedsFieldLayout(p, t, "@count(n)".into());
                return Err((problem, at));
            }
            (Shape::Bytes, _) => return misplaced(&widths[0].1, "Bytes takes @count(n)"),
            (Shape::List(element), Some((count, _))) => {
                let element_shape = self.shape(element);
                let order = field_order.unwrap_or(order);
                let scalar = (self.scalar(element_shape, &widths, order, &p, ty, element))
                    .map_err(|problem| (problem, at))?;
                Kind::List {
                    scalar,
                    element,
                    count,
                }
            }
            (Shape::List(_), None) => {
                let takes = "@count(n) and its elements' field layout".into();
                return Err((LayoutProblem::NeedsFieldLayout(p, t, takes), at));
            }
            (_, Some((_, written))) => {
                let fits = match shape {
                    Shape::Numeric(n) => format!("{} takes {}", n.name(), takes(n)),
                    _ => format!("@{written} is for Bytes or List"),
                };
                return misplaced(&written, &fits);
            }
            _ => {
                let scalar =
                    (self.scalar(shape, &widths, field_order.unwrap_or(order), &p, ty, ty))
                        .map_err(|problem| (problem, at))?;
                Kind::One(scalar)
            }
        };
        if let (Some((_, written)), Some(why)) = (orders.first(), unordered(kind)) {
            return misplaced(written, &why);
        }
        Ok(Field {
            name,
            ty,
            default,
            pad,
            kind,
        })
    }

    /// Checks a class the `class` macro is lowering, `call`, if it's
    /// marked `@layout`, reporting what's wrong, and if nothing is, returns
    /// the members its layout generates, lowered; its header's parameters,
    /// among `members`, become plain fields, which the generated
    /// constructor sets.
    pub(crate) fn layout_class(
        &mut self,
        call: NodeId,
        name: NodeId,
        interface: bool,
        type_params: &[NodeId],
        members: &[NodeId],
    ) -> Vec<NodeId> {
        let marks = self.layouts.marks.remove(&call).unwrap_or_default();
        let field_decorators: Vec<(NodeId, Vec<NodeId>)> = (members.iter())
            .filter_map(|&m| self.layouts.fields.remove(&m).map(|d| (m, d)))
            .collect();
        if !marks.layout {
            return Vec::new();
        }
        let class = self.lib.name(name).unwrap();
        let class_text = self.lib.names.get(class).to_string();
        let mut problems: Vec<(LayoutProblem, Span)> = Vec::new();
        let tree = &self.lib.tree;
        let class_span = tree.span(name);
        let order = match marks.orders.as_slice() {
            [order] => *order,
            [] => {
                problems.push((LayoutProblem::NoOrder, class_span));
                Order::Be
            }
            [order, ..] => {
                problems.push((LayoutProblem::TwoOrders, class_span));
                *order
            }
        };
        if interface {
            problems.push((LayoutProblem::Interface, class_span));
        } else if !marks.data {
            problems.push((LayoutProblem::NeedsData, class_span));
        }
        if !type_params.is_empty() {
            problems.push((LayoutProblem::TypeParameters, class_span));
        }
        for &d in &marks.misplaced {
            let problem = LayoutProblem::FieldLayoutOnClass(self.decorator_text(d));
            problems.push((problem, tree.span(d)));
        }
        if marks.trailing.len() > 1 {
            problems.push((LayoutProblem::TrailingPads, class_span));
        }
        let role = |m: NodeId| tree.data(m) & ROLE_MASK;
        let is_static = |m: NodeId| tree.data(m) & MEMBER_STATIC != 0;
        let mut params = Vec::new();
        for &m in members.iter().filter(|&&m| tree.kind(m) == NodeKind::Let) {
            let member_name = self.member_text(m).to_string();
            let at = tree.span(tree.children(m)[0]);
            let helper = FAILURES.iter().any(|f| f.helper() == member_name);
            if GENERATED.contains(&member_name.as_str()) || helper {
                let signature = generated_signature(&member_name, &class_text);
                problems.push((
                    LayoutProblem::GeneratedName(member_name.clone(), signature),
                    at,
                ));
            }
            match (role(m), is_static(m)) {
                (ROLE_PARAM, false) => params.push(m),
                (ROLE_CONSTRUCTOR, false) => problems.push((LayoutProblem::Constructor, at)),
                (0, false) => problems.push((LayoutProblem::OtherProperty(member_name), at)),
                _ => {}
            }
        }
        let mut fields = Vec::new();
        for &m in &params {
            let decorators = (field_decorators.iter())
                .find(|(p, _)| *p == m)
                .map_or(&[][..], |(_, d)| d);
            match self.layout_field(m, decorators, order) {
                Ok(field) => fields.push(field),
                Err(problem) => problems.push(problem),
            }
        }
        let mut trailing = Pad::default();
        for pad in &marks.trailing {
            match self.layout_constant(pad.decorator) {
                Some(bytes) => {
                    trailing = Pad {
                        bytes,
                        checked: pad.checked,
                    }
                }
                None => {
                    let problem = LayoutProblem::NeedsConstant(self.decorator_text(pad.decorator));
                    problems.push((problem, self.lib.tree.span(pad.decorator)));
                }
            }
        }
        let mut layout = Layout {
            class: call,
            name: class,
            fields,
            trailing,
            copies: Vec::new(),
            error: None,
            size: Size::Unknown,
        };
        let end = self.layout_end(&layout);
        if problems.is_empty() && end.bytes > i32::MAX as u64 {
            problems.push((LayoutProblem::TooLarge(Some(end.bytes)), class_span));
        }
        problems.sort_by_key(|(_, span)| span.start);
        for (problem, span) in problems {
            let message = Message::Layout(class_text.clone(), problem);
            let index = self.lib.report(Level::Error, message, span);
            layout.error.get_or_insert(index);
        }
        if layout.error.is_some() {
            self.layouts.layouts.push(layout);
            return Vec::new();
        }
        let pos = marks.at.unwrap_or(class_span.start);
        let at = Span {
            start: pos,
            end: pos,
        };
        let mut g = Gen::default();
        let body = self.layout_source(&mut g, &layout, &end);
        let source = format!("class __layoutClass {{\n{body}}}\n");
        let adopted = match self.adopt(g, &source, at, call) {
            Ok(adopted) => adopted,
            Err(why) => {
                let problem = LayoutProblem::Unparsed(format!("{why}: {source}"));
                let message = Message::Layout(class_text, problem);
                layout.error = Some(self.lib.report(Level::Error, message, at));
                self.layouts.layouts.push(layout);
                return Vec::new();
            }
        };
        let class_stmt = self.lib.tree.children(adopted.root)[0];
        let fun = *self.lib.tree.children(class_stmt).last().unwrap();
        let block = self.block_of(fun).unwrap();
        for &m in &params {
            let tree = &self.lib.tree;
            let data = tree.data(m) & !(ROLE_MASK | LET_INIT);
            let (n, ty, _) = let_parts(tree, m);
            let kids: Vec<NodeId> = [n].into_iter().chain(ty).collect();
            self.rewrite(m, NodeKind::Let, data, &kids);
        }
        layout.copies = adopted.copies;
        self.layouts.layouts.push(layout);
        let generated = self.lib.tree.children(block).to_vec();
        generated
            .into_iter()
            .filter_map(|m| self.lower_member(m, 0, false))
            .collect()
    }

    /// Where a layout's encoding ends: its size.
    fn layout_end(&self, layout: &Layout) -> Offset {
        let mut end = Offset::default();
        for f in &layout.fields {
            end.bytes += u64::from(f.pad.bytes);
            self.advance(&mut end, f);
        }
        end.bytes += u64::from(layout.trailing.bytes);
        end
    }

    fn advance(&self, offset: &mut Offset, field: &Field) {
        let extent = field.kind.extent();
        offset.bytes += extent.bytes;
        if let Some((ty, count)) = extent.nested {
            let text = self.type_text(ty);
            match (offset.nested.iter_mut()).find(|(t, _)| self.type_text(*t) == text) {
                Some((_, n)) => *n += count,
                None => offset.nested.push((ty, count)),
            }
        }
    }

    fn offset_text(&self, g: &mut Gen, offset: &Offset) -> String {
        let mut terms = Vec::new();
        if offset.bytes != 0 || offset.nested.is_empty() {
            terms.push(offset.bytes.to_string());
        }
        for &(ty, count) in &offset.nested {
            let size = format!("{}.byteSize", g.ph(Sub::Copy(ty)));
            let mut left = count;
            loop {
                let n = left.min(i32::MAX as u64);
                terms.push(match n {
                    1 => size.clone(),
                    n => format!("{size} * {n}"),
                });
                left -= n;
                if left == 0 {
                    break;
                }
            }
        }
        terms.join(" + ")
    }

    fn at_text(&self, g: &mut Gen, at: &Offset) -> String {
        match (at.bytes, at.nested.is_empty()) {
            (0, true) => "offset".into(),
            _ => format!("offset + {}", self.offset_text(g, at)),
        }
    }

    /// The members of a layout ending at `end`, as Temper text.
    fn layout_source(&mut self, g: &mut Gen, layout: &Layout, end: &Offset) -> String {
        let fields = &layout.fields;
        let mut taken: Vec<String> = ["bytes", "offset", "value", "out", "i"]
            .map(String::from)
            .to_vec();
        taken.push(self.lib.names.get(layout.name).to_string());
        for f in fields {
            taken.push(self.lib.names.get(f.name).to_string());
            if let Some(ty) = f.kind.nested() {
                taken.push(self.type_text(ty));
            }
        }
        let me = g.ph(Sub::Name(layout.name));
        let size = self.offset_text(g, end);
        let size_read = match end.nested.is_empty() {
            true => size.clone(),
            false => format!("{me}.byteSize"),
        };
        let [int, bytes, builder, void, bubble_type, bubble] =
            ["Int", "Bytes", "BytesBuilder", "Void", "Bubble", "bubble"].map(|n| g.builtin(n));
        let mut s = format!("public static byteSize: {int} = {size};\n");
        s.push_str(&self.layout_constructor(g, layout, &mut taken.clone()));
        s.push_str(&self.layout_encode_to(g, layout, &me, &mut taken.clone()));
        s.push_str(&self.layout_decode(g, layout, &me, &size_read, &mut taken.clone()));
        writeln!(
            s,
            "public static decodeExact(bytes: {bytes}): {me} throws {bubble_type} {{\n\
             if (bytes.length > {size_read}) {{ {me}.{}(); }}\n\
             {me}.decode(bytes, 0)\n}}",
            Failure::ExtraBytes.helper()
        )
        .unwrap();
        writeln!(
            s,
            "public encode(): {bytes} {{\n\
             let out = new {builder}();\n\
             {me}.encodeTo(this, out);\n\
             out.toBytes()\n}}"
        )
        .unwrap();
        for failure in FAILURES.into_iter().filter(|&f| fails(layout, f)) {
            writeln!(
                s,
                "private static {}(): {void} throws {bubble_type} {{ {bubble}(); }}",
                failure.helper()
            )
            .unwrap();
        }
        s
    }

    fn fresh_name(&mut self, g: &mut Gen, taken: &mut Vec<String>, base: &str) -> String {
        let text = Self::fresh(taken, base);
        let name = self.lib.names.intern(&text);
        g.ph(Sub::Name(name))
    }

    /// `if (p.length != n) { panic("C.p needs length n, not ${p.length}"); }`.
    fn length_check(&self, g: &mut Gen, layout: &Layout, field: &Field, p: &str, n: u32) -> String {
        let class = self.lib.names.get(layout.name);
        let property = self.lib.names.get(field.name);
        let panic = g.builtin("panic");
        format!(
            "if ({p}.length != {n}) {{ \
             {panic}(\"{class}.{property} needs length {n}, not ${{{p}.length}}\"); }}\n"
        )
    }

    fn layout_constructor(
        &mut self,
        g: &mut Gen,
        layout: &Layout,
        taken: &mut Vec<String>,
    ) -> String {
        let mut params = Vec::new();
        let mut body = String::new();
        for f in &layout.fields {
            let p = g.ph(Sub::Name(f.name));
            let t = g.ph(Sub::Copy(f.ty));
            match f.default {
                Some(d) => params.push(format!("{p}: {t} = {}", g.ph(Sub::Copy(d)))),
                None => params.push(format!("{p}: {t}")),
            }
            let value = match f.kind {
                Kind::One(Scalar::Number(Width::F32, _)) => {
                    let r = self.fresh_name(g, taken, "rounded");
                    body.push_str(&f32_round(g, &p, &r));
                    r
                }
                Kind::One(Scalar::Number(w, _)) => {
                    body.push_str(&range_check(g, w, &p));
                    p.clone()
                }
                Kind::One(Scalar::Boolean | Scalar::Nested(_)) => p.clone(),
                Kind::Bytes(n) => {
                    body.push_str(&self.length_check(g, layout, f, &p, n));
                    p.clone()
                }
                Kind::List { scalar, count, .. } => {
                    body.push_str(&self.length_check(g, layout, f, &p, count));
                    let e = self.fresh_name(g, taken, "e");
                    match scalar {
                        Scalar::Number(Width::F32, _) => {
                            let r = self.fresh_name(g, taken, "rounded");
                            let check = f32_round(g, &e, &r);
                            writeln!(body, "for (let {e} of {p}) {{ {check}}}").unwrap();
                            let float = g.builtin("Float64");
                            format!("{p}.map {{ ({e}): {float} => {e}.roundToFloat32() }}")
                        }
                        Scalar::Number(w, _) if w.range().is_some() => {
                            let check = range_check(g, w, &e);
                            writeln!(body, "for (let {e} of {p}) {{ {check} }}").unwrap();
                            p.clone()
                        }
                        _ => p.clone(),
                    }
                }
            };
            let field = g.ph(Sub::Name(f.name));
            writeln!(body, "this.{field} = {value};").unwrap();
        }
        format!("public constructor({}) {{\n{body}}}\n", params.join(", "))
    }

    fn layout_append(&self, g: &mut Gen, scalar: Scalar, value: &str) -> String {
        match scalar {
            Scalar::Number(w, o) => {
                format!("out.append{}{}({value});\n", w.stem(), w.order_suffix(o))
            }
            Scalar::Boolean => format!("out.appendU8(if ({value}) {{ 1 }} else {{ 0 }});\n"),
            Scalar::Nested(ty) => format!("{}.encodeTo({value}, out);\n", g.ph(Sub::Copy(ty))),
        }
    }

    fn layout_encode_to(
        &mut self,
        g: &mut Gen,
        layout: &Layout,
        me: &str,
        taken: &mut Vec<String>,
    ) -> String {
        let [builder, void] = ["BytesBuilder", "Void"].map(|n| g.builtin(n));
        let mut s = format!("public static encodeTo(value: {me}, out: {builder}): {void} {{\n");
        for f in &layout.fields {
            s.push_str(&zeros(f.pad.bytes));
            let value = format!("value.{}", g.ph(Sub::Name(f.name)));
            match f.kind {
                Kind::One(scalar) => s.push_str(&self.layout_append(g, scalar, &value)),
                Kind::Bytes(_) => writeln!(s, "out.append({value});").unwrap(),
                Kind::List { scalar, .. } => {
                    let e = self.fresh_name(g, taken, "e");
                    let append = self.layout_append(g, scalar, &e);
                    writeln!(s, "for (let {e} of {value}) {{ {append}}}").unwrap();
                }
            }
        }
        s.push_str(&zeros(layout.trailing.bytes));
        s.push_str("}\n");
        s
    }

    fn layout_read(
        &mut self,
        g: &mut Gen,
        scalar: Scalar,
        at: &str,
        local: &str,
        me: &str,
        taken: &mut Vec<String>,
    ) -> String {
        match scalar {
            Scalar::Number(w, o) => {
                format!(
                    "let {local} = bytes.get{}{}({at});\n",
                    w.stem(),
                    w.order_suffix(o)
                )
            }
            Scalar::Boolean => {
                let b = self.fresh_name(g, taken, "byte");
                let bad = Failure::BadBoolean.helper();
                format!(
                    "let {b} = bytes.getU8({at});\nif ({b} > 1) {{ {me}.{bad}(); }}\nlet {local} = {b} == 1;\n"
                )
            }
            Scalar::Nested(ty) => {
                format!(
                    "let {local} = {}.decode(bytes, {at});\n",
                    g.ph(Sub::Copy(ty))
                )
            }
        }
    }

    fn checked_zeros(
        &mut self,
        g: &mut Gen,
        pad: Pad,
        start: &Offset,
        me: &str,
        taken: &mut Vec<String>,
    ) -> String {
        if !pad.checked || pad.bytes == 0 {
            return String::new();
        }
        let at = self.at_text(g, start);
        let bad = Failure::BadPadding.helper();
        if pad.bytes == 1 {
            return format!("if (bytes.getU8({at}) != 0) {{ {me}.{bad}(); }}\n");
        }
        let i = self.fresh_name(g, taken, "i");
        let n = pad.bytes;
        format!(
            "for (var {i} = 0; {i} < {n}; ++{i}) {{ \
             if (bytes.getU8({at} + {i}) != 0) {{ {me}.{bad}(); }} }}\n"
        )
    }

    fn layout_decode(
        &mut self,
        g: &mut Gen,
        layout: &Layout,
        me: &str,
        size: &str,
        taken: &mut Vec<String>,
    ) -> String {
        let truncated = Failure::Truncated.helper();
        let [bytes, int, bubble_type, panic] =
            ["Bytes", "Int", "Bubble", "panic"].map(|n| g.builtin(n));
        let mut s = format!(
            "public static decode(bytes: {bytes}, offset: {int}): {me} throws {bubble_type} {{\n\
             if (offset < 0) {{ \
             {panic}(\"index ${{offset}} out of bounds for length ${{bytes.length}}\"); }}\n\
             if (bytes.length - offset < {size}) {{ {me}.{truncated}(); }}\n"
        );
        let mut locals = Vec::new();
        let mut position = Offset::default();
        for f in &layout.fields {
            s.push_str(&self.checked_zeros(g, f.pad, &position, me, taken));
            position.bytes += u64::from(f.pad.bytes);
            let base = self.lib.names.get(f.name).to_string();
            let local = self.fresh_name(g, taken, &base);
            let at = self.at_text(g, &position);
            match f.kind {
                Kind::One(scalar) => {
                    s.push_str(&self.layout_read(g, scalar, &at, &local, me, taken));
                }
                Kind::Bytes(n) => {
                    writeln!(s, "let {local} = bytes.slice({at}, {at} + {n});").unwrap();
                }
                Kind::List {
                    scalar,
                    element,
                    count,
                } => {
                    let width = match scalar {
                        Scalar::Number(w, _) => w.bytes().to_string(),
                        Scalar::Boolean => "1".into(),
                        Scalar::Nested(ty) => format!("{}.byteSize", g.ph(Sub::Copy(ty))),
                    };
                    let builder = self.fresh_name(g, taken, &format!("{base}Builder"));
                    let index = self.fresh_name(g, taken, "i");
                    let item = self.fresh_name(g, taken, "item");
                    let t = g.ph(Sub::Copy(element));
                    let list_builder = g.builtin("ListBuilder");
                    let item_at = format!("{at} + {index} * {width}");
                    let read = self.layout_read(g, scalar, &item_at, &item, me, taken);
                    writeln!(
                        s,
                        "let {builder} = new {list_builder}<{t}>();\n\
                         for (var {index} = 0; {index} < {count}; ++{index}) {{\n\
                         {read}{builder}.add({item});\n}}\n\
                         let {local} = {builder}.toList();"
                    )
                    .unwrap();
                }
            }
            self.advance(&mut position, f);
            locals.push(local);
        }
        s.push_str(&self.checked_zeros(g, layout.trailing, &position, me, taken));
        writeln!(s, "new {me}({})\n}}", locals.join(", ")).unwrap();
        s
    }

    /// Sizes each layout not sized yet, once names are resolved,
    /// reporting one containing itself or too large, and checks its
    /// properties' types are core's.
    pub(crate) fn settle_layouts(&mut self) {
        let mut sizes: Vec<Size> = self.layouts.layouts.iter().map(|l| l.size).collect();
        let before = sizes.clone();
        for i in 0..sizes.len() {
            self.layout_size(i, &mut sizes, &mut Vec::new());
        }
        for (layout, &size) in self.layouts.layouts.iter_mut().zip(&sizes) {
            layout.size = size;
        }
        for (i, _) in (before.iter().enumerate()).filter(|(_, old)| **old == Size::Unknown) {
            self.check_core_types(i);
        }
    }

    /// Reports a problem of layout `i`, returning the diagnostic's index.
    fn report_layout(&mut self, i: usize, problem: LayoutProblem, span: Span) -> u32 {
        let class = self.lib.names.get(self.layouts.layouts[i].name).to_string();
        self.lib
            .report(Level::Error, Message::Layout(class, problem), span)
    }

    /// Makes each copy in layout `i`'s generated code of a node that
    /// `copied` picks an error node, for the diagnostic `index`.
    fn unuse(&mut self, i: usize, index: u32, copied: impl Fn(&Self, NodeId) -> bool) {
        let uses: Vec<NodeId> = (self.layouts.layouts[i].copies.iter())
            .filter(|&&(_, of)| copied(self, of))
            .map(|&(node, _)| node)
            .collect();
        for node in uses {
            self.lib.tree.replace(node, NodeKind::Error, index, &[]);
        }
    }

    fn check_core_types(&mut self, i: usize) {
        if self.layouts.layouts[i].error.is_some() {
            return;
        }
        let fields = self.layouts.layouts[i].fields.clone();
        for field in fields {
            let (named, element) = match field.kind {
                Kind::One(Scalar::Number(..) | Scalar::Boolean) | Kind::Bytes(_) => {
                    (vec![field.ty], None)
                }
                Kind::List {
                    scalar: Scalar::Number(..) | Scalar::Boolean,
                    element,
                    ..
                } => (
                    vec![self.lib.tree.children(field.ty)[1], element],
                    Some(element),
                ),
                Kind::List {
                    scalar: Scalar::Nested(_),
                    element,
                    ..
                } => (vec![self.lib.tree.children(field.ty)[1]], Some(element)),
                Kind::One(Scalar::Nested(_)) => (Vec::new(), None),
            };
            for ty in named {
                let text = self.type_text(ty);
                let is_core = match self.scopes.resolved_builtin(ty) {
                    Some(Builtin::Type(t)) => TYPES[t as usize] == text,
                    _ => false,
                };
                if !is_core {
                    let property = self.lib.names.get(field.name).to_string();
                    let problem = LayoutProblem::NotCoreType(property, text);
                    let index = self.report_layout(i, problem, self.lib.tree.span(ty));
                    self.unuse(i, index, |_, of| of == field.ty || Some(of) == element);
                    self.lib.tree.replace(field.ty, NodeKind::Error, index, &[]);
                }
            }
        }
    }

    fn nested_layout(&self, ty: NodeId) -> Option<usize> {
        let symbol = self.scopes.resolved(ty)?;
        let class = self.type_decl(symbol)?;
        (self.layouts.layouts.iter()).position(|l| l.class == class)
    }

    /// Sizes layout `i`, and those it nests, through `path`, the fields
    /// being sized, by layout and field index.
    fn layout_size(&mut self, i: usize, sizes: &mut [Size], path: &mut Vec<(usize, usize)>) {
        if sizes[i] != Size::Unknown {
            return;
        }
        if self.layouts.layouts[i].error.is_some() {
            sizes[i] = Size::Failed;
            return;
        }
        sizes[i] = Size::Visiting;
        let fields = self.layouts.layouts[i].fields.clone();
        let mut total = Some(u64::from(self.layouts.layouts[i].trailing.bytes));
        let mut failed = false;
        for (f, field) in fields.iter().enumerate() {
            let extent = field.kind.extent();
            let nested = match extent.nested {
                None => Some(0),
                Some((ty, count)) => {
                    path.push((i, f));
                    let size = self.nested_size(i, field, ty, sizes, path);
                    path.pop();
                    match size {
                        Size::Known(n) => n.checked_mul(count),
                        Size::Visiting => {
                            failed = true;
                            break;
                        }
                        Size::Unknown | Size::Failed => {
                            failed = true;
                            Some(0)
                        }
                    }
                }
            };
            total = (total.and_then(|t| t.checked_add(u64::from(field.pad.bytes))))
                .and_then(|t| t.checked_add(extent.bytes))
                .zip(nested)
                .and_then(|(t, n)| t.checked_add(n));
        }
        sizes[i] = match (failed, total) {
            (true, _) => Size::Failed,
            (false, Some(n)) if n <= i32::MAX as u64 => Size::Known(n),
            (false, total) => {
                let span = self
                    .lib
                    .tree
                    .span(self.lib.tree.children(self.layouts.layouts[i].class)[0]);
                self.report_layout(i, LayoutProblem::TooLarge(total), span);
                Size::Failed
            }
        };
    }

    /// The size of the layout a field of layout `i` nests, of type `ty`,
    /// [`Size::Visiting`] if it contains layout `i`, reported.
    fn nested_size(
        &mut self,
        i: usize,
        field: &Field,
        ty: NodeId,
        sizes: &mut [Size],
        path: &mut Vec<(usize, usize)>,
    ) -> Size {
        if self.lib.tree.kind(ty) == NodeKind::Error {
            return Size::Failed;
        }
        let text = self.type_text(ty);
        let Some(j) = self.nested_layout(ty) else {
            let property = self.lib.names.get(field.name).to_string();
            let problem = LayoutProblem::NotLayout(property, text.clone());
            let index = self.report_layout(i, problem, self.lib.tree.span(ty));
            self.unuse(i, index, |s, of| s.type_text(of) == text);
            return Size::Failed;
        };
        if sizes[j] == Size::Visiting {
            let from = path.iter().position(|&(l, _)| l == j).unwrap();
            let steps: Vec<String> = (path[from..].iter())
                .map(|&(l, f)| {
                    let layout = &self.layouts.layouts[l];
                    let field = &layout.fields[f];
                    format!(
                        "{}.{} is {}",
                        self.lib.names.get(layout.name),
                        self.lib.names.get(field.name),
                        self.type_text(field.kind.nested().unwrap())
                    )
                })
                .collect();
            let problem = LayoutProblem::ContainsItself(steps.join(", "));
            self.report_layout(j, problem, self.lib.tree.span(ty));
            return Size::Visiting;
        }
        self.layout_size(j, sizes, path);
        if let Some(index) = self.layouts.layouts[j].error {
            self.unuse(i, index, |s, of| s.type_text(of) == text);
        }
        sizes[j]
    }
}

fn fails(layout: &Layout, failure: Failure) -> bool {
    let has = |scalar: fn(&Scalar) -> bool| {
        (layout.fields.iter()).any(|f| match &f.kind {
            Kind::One(s) | Kind::List { scalar: s, .. } => scalar(s),
            Kind::Bytes(_) => false,
        })
    };
    match failure {
        Failure::Truncated | Failure::ExtraBytes => true,
        Failure::BadBoolean => has(|s| matches!(s, Scalar::Boolean)),
        Failure::BadPadding => {
            layout.trailing.checked && layout.trailing.bytes > 0
                || (layout.fields.iter()).any(|f| f.pad.checked && f.pad.bytes > 0)
        }
    }
}
