//! Rust's output tree and its printer.
//!
//! The printer lays code out as rustfmt does with its default settings,
//! for the constructs the translator makes: lines of at most 100
//! columns, a call's arguments on one line only while they take at most
//! 60 (rustfmt's `fn_call_width`), a chain of method calls on one line
//! only while it takes at most 60 (`chain_width`), an `if` … `else` as a
//! value on one line only after `=` and within 50 (`single_line_if_else_max_width`),
//! a last argument that's a closure, or an only argument that's a call,
//! overflowing onto the lines after its call's, and otherwise one
//! argument per line. The tests check that rustfmt leaves the goldens as
//! they are. It adds parentheses only where Rust's precedence needs
//! them.
//!
//! No printing crate is shared among backends yet: Python's tree and
//! printer (in temper-be-py) share no layout rules with this one beyond
//! indentation, so a shared crate would hold little (notes/tmpl/overview.md,
//! "Boundaries").

const MAX: usize = 100;
const CALL_WIDTH: usize = 60;
const CHAIN_WIDTH: usize = 60;
const IF_WIDTH: usize = 50;
const STRUCT_LIT_WIDTH: usize = 18;
/// The widest a trait's header may be with its supertraits on its line,
/// as rustfmt lays one out (found by trying).
const TRAIT_WIDTH: usize = 92;

/// A binary operator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Bin {
    Or,
    And,
    Eq,
    Ne,
    Lt,
    Le,
    Gt,
    Ge,
    BitOr,
    BitXor,
    BitAnd,
    Shl,
    Shr,
    Add,
    Sub,
    Mul,
    Div,
    Rem,
}

impl Bin {
    fn text(self) -> &'static str {
        match self {
            Bin::Or => "||",
            Bin::And => "&&",
            Bin::Eq => "==",
            Bin::Ne => "!=",
            Bin::Lt => "<",
            Bin::Le => "<=",
            Bin::Gt => ">",
            Bin::Ge => ">=",
            Bin::BitOr => "|",
            Bin::BitXor => "^",
            Bin::BitAnd => "&",
            Bin::Shl => "<<",
            Bin::Shr => ">>",
            Bin::Add => "+",
            Bin::Sub => "-",
            Bin::Mul => "*",
            Bin::Div => "/",
            Bin::Rem => "%",
        }
    }

    fn prec(self) -> u8 {
        match self {
            Bin::Or => 3,
            Bin::And => 4,
            Bin::Eq | Bin::Ne | Bin::Lt | Bin::Le | Bin::Gt | Bin::Ge => COMPARE,
            Bin::BitOr => 6,
            Bin::BitXor => 7,
            Bin::BitAnd => 8,
            Bin::Shl | Bin::Shr => 9,
            Bin::Add | Bin::Sub => 10,
            Bin::Mul | Bin::Div | Bin::Rem => 11,
        }
    }
}

/// A prefix operator.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Unary {
    Not,
    Neg,
    Deref,
    Ref,
}

impl Unary {
    fn text(self) -> &'static str {
        match self {
            Unary::Not => "!",
            Unary::Neg => "-",
            Unary::Deref => "*",
            Unary::Ref => "&",
        }
    }
}

// Precedences, loosest first, as Rust's reference has them.
const JUMP: u8 = 0;
const COMPARE: u8 = 5;
const AS: u8 = 12;
const UNARY: u8 = 13;
const POSTFIX: u8 = 14;
const ATOM: u8 = 15;

#[derive(Clone, Debug, PartialEq)]
pub enum Expr {
    /// A name or a path, as is: `fib`, `temper_core::int_div`.
    Path(String),
    /// A literal other than a string's, as is: `0`, `-1`, `1.5`, `true`.
    Lit(String),
    /// A string literal, quoted when printed. A format string is one
    /// too, with its braces already in place.
    Str(String),
    Call(Box<Expr>, Vec<Expr>),
    Method(Box<Expr>, String, Vec<Expr>),
    /// A macro's name, without its `!`, and its arguments.
    Macro(String, Vec<Expr>),
    Bin(Bin, Box<Expr>, Box<Expr>),
    Unary(Unary, Box<Expr>),
    Cast(Box<Expr>, String),
    Try(Box<Expr>),
    If(Box<Expr>, Block, Block),
    /// A `match` as a value, as [`Stmt::Match`]'s arms, each with its
    /// value as its block's tail.
    Match(Box<Expr>, Vec<(String, Block)>),
    /// `let pattern = e`, as an `if`'s condition.
    Let(String, Box<Expr>),
    Block(Block),
    Closure(Vec<String>, Block),
    /// `move` before a closure, which takes what it captures.
    Move(Box<Expr>),
    Return(Option<Box<Expr>>),
    /// A field of a value: `self.0`, `self.0.w`.
    Field(Box<Expr>, String),
    /// A struct literal, each field with its value, or `None` for the
    /// shorthand of a local of the field's name: `RectStruct { w, h: 2 }`.
    Struct(String, Vec<(String, Option<Expr>)>),
}

/// What code splits under, as rustc takes time and memory superlinear
/// in a function's size (1.99 ran out of 3.5 GB over 20,000 statements,
/// and of memory over a 20,000-entry map's `vec![…]`); tests set them
/// low, to see the split shape on small programs.
#[derive(Clone, Copy, Debug)]
pub struct Limits {
    /// The most items a list literal makes in one closure; a longer one
    /// is parts of this many, each a closure of its own, flattened:
    /// `vec![temper_core::part(|| vec![…]), …].into_iter().flatten()
    /// .collect::<Vec<_>>()`.
    pub list_part: usize,
    /// The most statements in a row a function runs as they are
    /// ([`group_runs`]).
    pub run: usize,
    /// The statements in each group past [`run`](Self::run).
    pub group: usize,
}

/// rustc's: seconds, within its memory, over generated data.
pub const LIMITS: Limits = Limits {
    list_part: 256,
    run: 1024,
    group: 256,
};

/// `stmts` with runs of plain statements past [`Limits::run`] in groups
/// of [`Limits::group`], each a closure of its own,
/// `temper_core::part(|| { … });`, but statements a closure would
/// change: a `let`, whose scope would end with it, an assignment, and
/// what returns, fails, or jumps out.
pub fn group_runs(stmts: Vec<Stmt>, limits: &Limits) -> Vec<Stmt> {
    // Not an assignment, which may initialize a `let` declared without a
    // value, which a closure can't.
    let plain = |s: &Stmt| matches!(s, Stmt::Expr(e) if e.is_plain());
    let wrap = |group| {
        let made = Expr::Closure(Vec::new(), Block::new(group, None));
        Stmt::Expr(Expr::path("temper_core::part").call(vec![made]))
    };
    temper_tmpl::chunks::group_runs(stmts, limits.run, limits.group, plain, wrap)
}

impl Expr {
    /// Whether it's plain data, calls and operators on paths and
    /// literals, that a closure can make as well: nothing that returns or
    /// fails out of the function it's in, nor any block or closure.
    pub fn is_plain(&self) -> bool {
        match self {
            Expr::Path(_) | Expr::Lit(_) | Expr::Str(_) => true,
            Expr::Call(f, args) => f.is_plain() && args.iter().all(Expr::is_plain),
            Expr::Method(x, _, args) => x.is_plain() && args.iter().all(Expr::is_plain),
            Expr::Macro(_, args) => args.iter().all(Expr::is_plain),
            Expr::Bin(_, a, b) => a.is_plain() && b.is_plain(),
            Expr::Unary(_, x) | Expr::Cast(x, _) | Expr::Field(x, _) => x.is_plain(),
            Expr::Struct(_, fields) => fields
                .iter()
                .all(|(_, v)| v.as_ref().is_none_or(Expr::is_plain)),
            Expr::Try(_)
            | Expr::Return(_)
            | Expr::If(..)
            | Expr::Match(..)
            | Expr::Let(..)
            | Expr::Block(_)
            | Expr::Closure(..)
            | Expr::Move(_) => false,
        }
    }

    /// `(a, b)`: a call of nothing, which prints as a tuple.
    pub fn tuple(items: Vec<Expr>) -> Expr {
        Expr::Call(Box::new(Expr::Path(String::new())), items)
    }

    pub fn path(name: impl Into<String>) -> Expr {
        Expr::Path(name.into())
    }

    pub fn call(self, args: Vec<Expr>) -> Expr {
        Expr::Call(Box::new(self), args)
    }

    pub fn method(self, name: impl Into<String>, args: Vec<Expr>) -> Expr {
        Expr::Method(Box::new(self), name.into(), args)
    }

    pub fn bin(op: Bin, left: Expr, right: Expr) -> Expr {
        Expr::Bin(op, Box::new(left), Box::new(right))
    }

    pub fn unary(op: Unary, operand: Expr) -> Expr {
        Expr::Unary(op, Box::new(operand))
    }

    pub fn cast(self, ty: impl Into<String>) -> Expr {
        Expr::Cast(Box::new(self), ty.into())
    }

    pub fn try_(self) -> Expr {
        Expr::Try(Box::new(self))
    }

    pub fn field(self, name: impl Into<String>) -> Expr {
        Expr::Field(Box::new(self), name.into())
    }

    /// `Ok(self)`.
    pub fn ok(self) -> Expr {
        Expr::path("Ok").call(vec![self])
    }

    fn prec(&self) -> u8 {
        match self {
            Expr::Lit(text) if text.starts_with('-') => UNARY,
            Expr::Path(_) | Expr::Lit(_) | Expr::Str(_) | Expr::Macro(..) | Expr::Block(_) => ATOM,
            Expr::Call(..) | Expr::Method(..) | Expr::Try(_) | Expr::Field(..) => POSTFIX,
            Expr::Struct(..) => ATOM,
            Expr::Unary(..) => UNARY,
            Expr::Cast(..) => AS,
            Expr::Bin(op, ..) => op.prec(),
            // Never an operand or a receiver without parentheses.
            Expr::If(..)
            | Expr::Match(..)
            | Expr::Let(..)
            | Expr::Closure(..)
            | Expr::Move(_)
            | Expr::Return(_) => JUMP,
        }
    }
}

/// Statements, then maybe a value.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Block {
    pub stmts: Vec<Stmt>,
    pub tail: Option<Box<Expr>>,
}

impl Block {
    /// A block; a `()` after statements is left out, as clippy's
    /// `unused_unit` wants, since the block gives `()` without it.
    pub fn new(stmts: Vec<Stmt>, tail: Option<Expr>) -> Block {
        let unit = matches!(&tail, Some(Expr::Call(f, items))
            if items.is_empty() && matches!(&**f, Expr::Path(p) if p.is_empty()))
            || matches!(&tail, Some(Expr::Path(p)) if p == "()");
        let tail = if unit && !stmts.is_empty() {
            None
        } else {
            tail
        };
        Block {
            stmts,
            tail: tail.map(Box::new),
        }
    }

    /// Just a value: a block's own statements and value, for a block,
    /// as rustfmt leaves no block alone in another.
    pub fn of(value: Expr) -> Block {
        match value {
            Expr::Block(b) => b,
            value => Block::new(Vec::new(), Some(value)),
        }
    }

    fn is_empty(&self) -> bool {
        self.stmts.is_empty() && self.tail.is_none()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Stmt {
    /// `let [mut] name[: ty][ = value];`
    Let {
        name: String,
        mutable: bool,
        ty: Option<String>,
        value: Option<Expr>,
    },
    /// `place = value;`
    Assign(Expr, Expr),
    /// `e;`
    Expr(Expr),
    If {
        cond: Expr,
        then: Block,
        els: Option<Block>,
    },
    While {
        label: Option<String>,
        cond: Expr,
        body: Block,
    },
    /// `match scrutinee { pattern => { … } … }`, each arm's pattern
    /// written out, as `1 | 2` or `_`.
    Match {
        scrutinee: Expr,
        arms: Vec<(String, Block)>,
    },
    Loop {
        label: Option<String>,
        body: Block,
    },
    /// A labeled block, `'label: { … }`.
    Labeled {
        label: String,
        body: Block,
    },
    Break(Option<String>),
    Continue(Option<String>),
    Return(Option<Expr>),
    /// A `static` in a function's body.
    Static {
        name: String,
        ty: String,
        value: Expr,
    },
    Block(Block),
    /// A block only tests build, `#[cfg(test)] { … }`, as a module's
    /// test init at the end of its init.
    TestsOnly(Block),
    /// An item in a function's body, as a group of local functions'
    /// struct and its `impl`.
    Item(Box<Item>),
}

/// A module's item.
#[derive(Clone, Debug, PartialEq)]
pub enum Item {
    Use(String),
    Fn {
        /// `pub`, `pub(crate)`, or nothing.
        vis: &'static str,
        name: String,
        /// Each written out: `mut i: i32`.
        params: Vec<String>,
        result: Option<String>,
        body: Block,
    },
    Static {
        vis: &'static str,
        name: String,
        ty: String,
        value: Expr,
    },
    /// `pub mod name;`, a module in a file of its own.
    Mod(String),
    /// `mod _connected;`, host code's module, which isn't the
    /// library's API, with its lints allowed ([`crate::translate::host`]).
    HostMod,
    /// `mod support; use support::*;`, a std module's support code
    /// ([`crate::STD_SUPPORT`]), with its lints allowed, as Kotlin's:
    /// `pub use` where it's the module's API (`temporal::today()`), else
    /// `use` (Kotlin's `pub use` re-exports nothing of regex's, its
    /// functions `pub(crate)`).
    SupportMod(bool),
    /// `pub use path;`, a re-export, with its visibility.
    Reexport {
        vis: &'static str,
        path: String,
    },
    /// `#[cfg(test)] mod tests { use …; … }`: its `use`s, and each test
    /// function, returning `temper_core::Result<()>`.
    Tests {
        uses: Vec<String>,
        tests: Vec<(String, Block)>,
    },
    /// A struct with named fields, after its attributes (`#[derive(Clone)]`):
    /// each field's visibility, name, and type.
    Struct {
        attrs: Vec<String>,
        vis: &'static str,
        name: String,
        fields: Vec<(&'static str, String, String)>,
    },
    /// A tuple struct of one or more types: `pub struct Rect(Arc<RectStruct>);`.
    TupleStruct {
        attrs: Vec<String>,
        vis: &'static str,
        name: String,
        types: Vec<String>,
    },
    /// An enum of tuple variants of one type each, after its attributes:
    /// `pub enum SignError { BadSign(BadSign), … }`.
    Enum {
        attrs: Vec<String>,
        vis: &'static str,
        name: String,
        variants: Vec<(String, String)>,
    },
    /// `impl Head { … }`, its head as written: `Rect`, `ShapeTrait for Rect`.
    Impl {
        head: String,
        items: Vec<Member>,
    },
    /// A trait with its supertraits and members.
    Trait {
        vis: &'static str,
        name: String,
        bounds: Vec<String>,
        items: Vec<Member>,
    },
    /// A macro called as an item: `temper_core::impl_any_value_trait!(Rect, [Shape]);`.
    Macro(Expr),
    /// A module written inline, `pub mod builders { … }`.
    InlineMod {
        vis: &'static str,
        name: String,
        items: Vec<Item>,
    },
    /// `pub type Name<A> = Ty;`, a `@fun` interface's alias of its
    /// function type, with its type parameters' names, after its `///`
    /// doc comment's lines.
    TypeAlias {
        doc: Vec<String>,
        vis: &'static str,
        name: String,
        generics: String,
        ty: FnType,
    },
    /// An item after attributes, each on a line of its own, as
    /// `#[cfg(test)]` for what only tests reach.
    Attributed {
        attrs: Vec<&'static str>,
        item: Box<Item>,
    },
}

/// A member of an `impl` or a trait.
#[derive(Clone, Debug, PartialEq)]
pub enum Member {
    /// A function, with its parameters written out, `&self` among them;
    /// without a body, a trait's required method.
    Fn {
        vis: &'static str,
        name: String,
        params: Vec<String>,
        result: Option<String>,
        body: Option<Block>,
    },
    /// `type Name = Ty;`
    Type { name: String, ty: String },
}

/// What `mod _connected;` allows: host code is the library author's,
/// written for Kotlin's backend, whose crates allow every warning, so it
/// needn't be warning-free.
pub const HOST_ALLOW: &str = "#[allow(warnings)]";

/// A source file's items, printed with a blank line between items, but
/// none between `use`s, nor between `mod`s.
pub fn file(items: &[Item]) -> String {
    MEMO.with(|m| *m.borrow_mut() = Some(Memo::new()));
    let text = items_at(items, 0);
    MEMO.with(|m| *m.borrow_mut() = None);
    text
}

/// Layouts already made in the file being printed, by expression (its
/// address, while [`file`] borrows the items) and where it starts, and
/// one-line forms ([`flat`]) at column `usize::MAX`: a call that doesn't
/// fit tries its last argument overflowing before one argument a line,
/// so without them, deeply nested calls, as a regex's tree, take time
/// exponential in their depth. None outside [`file`], where expressions
/// come and go.
type Memo = std::collections::HashMap<(usize, usize, usize, usize), Option<String>>;

thread_local! {
    static MEMO: std::cell::RefCell<Option<Memo>> = const { std::cell::RefCell::new(None) };
}

/// `make`'s result for `e` at `a`, `b`, and `c`, made once per file.
fn memo(
    e: &Expr,
    (a, b, c): (usize, usize, usize),
    make: impl FnOnce() -> Option<String>,
) -> Option<String> {
    let key = (e as *const Expr as usize, a, b, c);
    let found = MEMO.with(|m| m.borrow().as_ref().map(|m| m.get(&key).cloned()));
    match found {
        // Outside `file`.
        None => make(),
        Some(Some(made)) => made,
        Some(None) => {
            let made = make();
            MEMO.with(|m| {
                if let Some(m) = m.borrow_mut().as_mut() {
                    m.insert(key, made.clone());
                }
            });
            made
        }
    }
}

/// Items at an indent, with a blank line between items, but none
/// between `use`s, nor between `mod`s.
fn items_at(items: &[Item], indent: usize) -> String {
    let mut out = String::new();
    let mut last = 0;
    for (i, item) in items.iter().enumerate() {
        // `use`s together, and `mod`s.
        let group = match item {
            Item::Use(_) => 1,
            Item::Mod(_) | Item::HostMod | Item::SupportMod(_) => 2,
            Item::Reexport { .. } => 3,
            _ => 0,
        };
        if i > 0 && !(group != 0 && group == last) {
            out.push('\n');
        }
        last = group;
        out.push_str(&item_at(item, indent));
    }
    out
}

fn attrs_text(attrs: &[impl AsRef<str>], pad: &str) -> String {
    attrs
        .iter()
        .map(|a| format!("{pad}{}\n", a.as_ref()))
        .collect::<Vec<_>>()
        .concat()
}

/// An `impl`'s or a trait's members, a blank line between functions.
fn members(items: &[Member], indent: usize) -> String {
    let mut out = String::new();
    let mut last_fn = false;
    for (i, m) in items.iter().enumerate() {
        let is_fn = matches!(m, Member::Fn { .. });
        if i > 0 && (is_fn || last_fn) {
            out.push('\n');
        }
        last_fn = is_fn;
        match m {
            Member::Fn {
                vis,
                name,
                params,
                result,
                body: Some(body),
            } => out.push_str(&function(
                vis,
                name,
                params,
                result.as_deref(),
                body,
                indent,
            )),
            Member::Fn {
                vis,
                name,
                params,
                result,
                body: None,
            } => {
                let sig = signature(vis, name, params, result.as_deref(), indent, 1);
                out.push_str(&format!("{sig};\n"));
            }
            Member::Type { name, ty } => {
                out.push_str(&format!("{}type {name} = {ty};\n", pad(indent)));
            }
        }
    }
    out
}

/// An `impl`'s head after `impl`: `<T: …> Box<T>` with no space first.
fn impl_head(head: &str) -> String {
    if head.starts_with('<') {
        head.to_string()
    } else {
        format!(" {head}")
    }
}

/// Where an impl's head has its trait's ` for ` (outside its generics),
/// if it does.
fn impl_for(head: &str) -> Option<usize> {
    let mut depth = 0i32;
    for (i, c) in head.char_indices() {
        match c {
            '<' => depth += 1,
            // Not a function type's `->`.
            '>' if !head[..i].ends_with('-') => depth -= 1,
            ' ' if depth == 0 && head[i..].starts_with(" for ") => return Some(i),
            _ => {}
        }
    }
    None
}

fn item_at(item: &Item, indent: usize) -> String {
    let pad = pad(indent);
    match item {
        Item::Use(path) => format!("{pad}use {path};\n"),
        Item::Mod(name) => format!("{pad}pub mod {name};\n"),
        Item::HostMod => format!("{pad}{HOST_ALLOW}\n{pad}mod _connected;\n"),
        Item::SupportMod(false) => {
            format!("{pad}{HOST_ALLOW}\n{pad}mod support;\n{pad}use support::*;\n")
        }
        // Without its feature, it has nothing to re-export.
        Item::SupportMod(true) => format!(
            "{pad}{HOST_ALLOW}\n{pad}mod support;\n{pad}#[allow(unused_imports)]\n{pad}pub use support::*;\n"
        ),
        Item::Reexport { vis, path } => format!("{pad}{vis} use {path};\n"),
        Item::Fn {
            vis,
            name,
            params,
            result,
            body,
        } => function(vis, name, params, result.as_deref(), body, indent),
        Item::Struct {
            attrs,
            vis,
            name,
            fields,
        } => {
            let mut out = attrs_text(attrs, &pad);
            let head = format!("{pad}{}struct {name}", vis_text(vis));
            if fields.is_empty() {
                out.push_str(&format!("{head} {{}}\n"));
                return out;
            }
            out.push_str(&format!("{head} {{\n"));
            for (fvis, fname, ty) in fields {
                out.push_str(&format!("{pad}    {}{fname}: {ty},\n", vis_text(fvis)));
            }
            out.push_str(&format!("{pad}}}\n"));
            out
        }
        Item::TupleStruct {
            attrs,
            vis,
            name,
            types,
        } => {
            let line = format!("{pad}{}struct {name}({});", vis_text(vis), types.join(", "));
            if width(&line) <= MAX {
                return format!("{}{line}\n", attrs_text(attrs, &pad));
            }
            // Too wide: a type per line, as rustfmt lays it out.
            let mut out = attrs_text(attrs, &pad);
            out.push_str(&format!("{pad}{}struct {name}(\n", vis_text(vis)));
            for ty in types {
                out.push_str(&format!("{pad}    {ty},\n"));
            }
            out.push_str(&format!("{pad});\n"));
            out
        }
        Item::Enum {
            attrs,
            vis,
            name,
            variants,
        } => {
            let mut out = attrs_text(attrs, &pad);
            // No variants, as an error root nothing implements: `{}`.
            if variants.is_empty() {
                out.push_str(&format!("{pad}{}enum {name} {{}}\n", vis_text(vis)));
                return out;
            }
            out.push_str(&format!("{pad}{}enum {name} {{\n", vis_text(vis)));
            for (variant, ty) in variants {
                out.push_str(&format!("{pad}    {variant}({ty}),\n"));
            }
            out.push_str(&format!("{pad}}}\n"));
            out
        }
        Item::Impl { head, items } => {
            let head = impl_head(head);
            let body = if items.is_empty() {
                "{}".to_string()
            } else {
                format!("{{\n{}{pad}}}", members(items, indent + 4))
            };
            let line = format!("{pad}impl{head} {{");
            match impl_for(&head) {
                // Too wide: `for Type` on the next line and the brace on
                // its own, as rustfmt lays it out.
                Some(at) if width(&line) > MAX => format!(
                    "{pad}impl{}\n{pad}    {}\n{pad}{body}\n",
                    &head[..at],
                    &head[at + 1..]
                ),
                _ => format!("{pad}impl{head} {body}\n"),
            }
        }
        Item::Trait {
            vis,
            name,
            bounds,
            items,
        } => {
            let head = format!("{pad}{}trait {name}", vis_text(vis));
            let joined = bounds.join(" + ");
            let open = if bounds.is_empty() {
                format!("{head} {{")
            } else if width(&head) + 2 + width(&joined) + 2 <= TRAIT_WIDTH {
                format!("{head}: {joined} {{")
            } else if indent + 4 + width(&joined) <= MAX {
                format!("{head}:\n{pad}    {joined}\n{pad}{{")
            } else {
                let mut open = format!("{head}:\n{pad}    {}", bounds[0]);
                for b in &bounds[1..] {
                    open.push_str(&format!("\n{pad}    + {b}"));
                }
                open.push_str(&format!("\n{pad}{{"));
                open
            };
            if items.is_empty() {
                format!("{open}}}\n")
            } else {
                format!("{open}\n{}{pad}}}\n", members(items, indent + 4))
            }
        }
        Item::Macro(e) => format!("{pad}{};\n", layout_t(e, indent, indent, 1)),
        Item::InlineMod { vis, name, items } => format!(
            "{pad}{}mod {name} {{\n{}{pad}}}\n",
            vis_text(vis),
            items_at(items, indent + 4)
        ),
        Item::Attributed { attrs, item } => attrs_text(attrs, &pad) + &item_at(item, indent),
        Item::Tests { uses, tests } => {
            let mut out = String::from("#[cfg(test)]\nmod tests {\n");
            for u in uses {
                out.push_str(&format!("    use {u};\n"));
            }
            for (i, (name, body)) in tests.iter().enumerate() {
                if i > 0 || !uses.is_empty() {
                    out.push('\n');
                }
                out.push_str("    #[test]\n");
                let result = Some("temper_core::Result<()>");
                out.push_str(&function("", name, &[], result, body, 4));
            }
            out.push_str("}\n");
            out
        }
        Item::TypeAlias {
            doc,
            vis,
            name,
            generics,
            ty,
        } => {
            let mut out = String::new();
            for line in doc {
                out.push_str(&format!("{pad}/// {line}\n"));
            }
            let head = format!("{pad}{}type {name}{generics} =", vis_text(vis));
            out.push_str(&fun_alias(&head, ty, indent));
            out
        }
        Item::Static {
            vis,
            name,
            ty,
            value,
        } => {
            let head = format!("{}static {name}: {ty} = ", vis_text(vis));
            static_at(&head, value, indent)
        }
    }
}

/// A function type, `Arc<dyn Fn(A, B) -> R + Send + Sync>`: its
/// parameters' types, and its result's unless it has none.
#[derive(Clone, Debug, PartialEq)]
pub struct FnType {
    pub params: Vec<String>,
    pub result: Option<String>,
}

impl FnType {
    /// `dyn Fn(A, B) -> R`, before its bounds.
    fn dyn_fn(&self) -> String {
        format!("dyn Fn({}){}", self.params.join(", "), self.arrow())
    }

    /// ` -> R`, or nothing.
    fn arrow(&self) -> String {
        self.result
            .as_ref()
            .map_or(String::new(), |r| format!(" -> {r}"))
    }

    /// The type on one line.
    pub fn text(&self) -> String {
        format!("Arc<{} + Send + Sync>", self.dyn_fn())
    }
}

/// An alias of a function type, given its head up to `=`, as rustfmt
/// lays it out: on one line; on the next; inside `Arc<` with the
/// `dyn Fn` and its bounds on a line; with each bound on a line of its
/// own too; and with each parameter on one too, where the first bound
/// follows a lone `)`. A parameter's type stays on one line (rustfmt
/// breaks one wider than its line, as a nested function type can be).
fn fun_alias(head: &str, ty: &FnType, indent: usize) -> String {
    let pad = pad(indent);
    let text = ty.text();
    // Each line with its `;`.
    if width(head) + 1 + width(&text) < MAX {
        return format!("{head} {text};\n");
    }
    if indent + 4 + width(&text) < MAX {
        return format!("{head}\n{pad}    {text};\n");
    }
    let dyn_fn = ty.dyn_fn();
    let inner = if indent + 4 + width(&dyn_fn) + width(" + Send + Sync,") <= MAX {
        format!("{pad}    {dyn_fn} + Send + Sync,\n")
    } else {
        let first = if indent + 4 + width(&dyn_fn) <= MAX {
            format!("{pad}    {dyn_fn}\n{pad}        + Send")
        } else {
            let params = (ty.params.iter()).fold(String::new(), |mut out, p| {
                out.push_str(&format!("{pad}            {p},\n"));
                out
            });
            match &ty.result {
                Some(r) => {
                    format!("{pad}    dyn Fn(\n{params}{pad}        ) -> {r}\n{pad}        + Send")
                }
                None => format!("{pad}    dyn Fn(\n{params}{pad}        ) + Send"),
            }
        };
        format!("{first}\n{pad}        + Sync,\n")
    };
    format!("{head} Arc<\n{inner}{pad}>;\n")
}

/// A `static`, given its head up to `= `: its value after it, or where
/// that's too wide and the value fits on the next line, there, as
/// rustfmt lays it out.
fn static_at(head: &str, value: &Expr, indent: usize) -> String {
    let pad = pad(indent);
    let col = indent + width(head);
    if let Some(text) = flat(value) {
        if col + width(&text) + 1 > MAX && indent + 4 + width(&text) < MAX {
            return format!("{pad}{}\n{pad}    {text};\n", head.trim_end());
        }
    }
    format!("{pad}{head}{};\n", layout_t(value, indent, col, 1))
}

/// A function at an indent.
fn function(
    vis: &str,
    name: &str,
    params: &[String],
    result: Option<&str>,
    body: &Block,
    indent: usize,
) -> String {
    let sig = signature(vis, name, params, result, indent, 2);
    let pad = pad(indent);
    // After parameters one per line, a result too wide for the brace
    // after it, by rustfmt's budget, less the indent, puts it on a line
    // of its own.
    let last = sig.rsplit('\n').next().unwrap_or(&sig);
    let open = match sig.contains('\n') && width(last) + 2 + indent > MAX {
        true => format!("\n{pad}{{"),
        false => " {".to_string(),
    };
    if body.is_empty() {
        format!("{sig}{open}}}\n")
    } else {
        format!("{sig}{open}\n{}{pad}}}\n", block(body, indent + 4))
    }
}

/// A function's signature, with `trail` columns after it: its
/// parameters on one line if they fit, else one per line.
fn signature(
    vis: &str,
    name: &str,
    params: &[String],
    result: Option<&str>,
    indent: usize,
    trail: usize,
) -> String {
    let pad = pad(indent);
    // Attributes before the visibility, each on a line of its own.
    let (attrs, vis) = vis.rsplit_once('\n').unwrap_or(("", vis));
    let attrs = attrs
        .lines()
        .map(|a| format!("{pad}{a}\n"))
        .collect::<Vec<_>>()
        .concat();
    let vis = vis_text(vis);
    let result = result.map(|r| format!(" -> {r}")).unwrap_or_default();
    // Type parameters too wide for the line, one per line, and then the
    // parameters too, as rustfmt lays them out.
    if let Some((base, generics)) = name.strip_suffix('>').and_then(|n| n.split_once('<')) {
        if width(&format!("{pad}{vis}fn {name}(")) > MAX {
            let mut sig = format!("{pad}{vis}fn {base}<\n");
            for g in split_top(generics) {
                sig.push_str(&format!("{pad}    {g},\n"));
            }
            sig.push_str(&format!("{pad}>(\n"));
            for p in params {
                sig.push_str(&format!("{pad}    {p},\n"));
            }
            sig.push_str(&format!("{pad}){result}"));
            return format!("{attrs}{sig}");
        }
    }
    let mut sig = format!("{pad}{vis}fn {name}({}){result}", params.join(", "));
    if width(&sig) + trail > MAX {
        sig = format!("{pad}{vis}fn {name}(\n");
        for p in params {
            sig.push_str(&format!("{pad}    {p},\n"));
        }
        sig.push_str(&format!("{pad}){result}"));
    }
    format!("{attrs}{sig}")
}

/// A list's parts, split at its commas outside `<…>` and `(…)`.
fn split_top(list: &str) -> Vec<&str> {
    let mut out = Vec::new();
    let (mut depth, mut start) = (0i32, 0);
    for (i, c) in list.char_indices() {
        match c {
            '<' | '(' => depth += 1,
            '>' | ')' => depth -= 1,
            ',' if depth == 0 => {
                out.push(list[start..i].trim());
                start = i + 1;
            }
            _ => {}
        }
    }
    out.push(list[start..].trim());
    out
}

fn vis_text(vis: &str) -> String {
    if vis.is_empty() {
        String::new()
    } else {
        format!("{vis} ")
    }
}

fn pad(indent: usize) -> String {
    " ".repeat(indent)
}

fn width(s: &str) -> usize {
    s.chars().count()
}

/// The column after `text`, written from `col`.
fn end_col(col: usize, text: &str) -> usize {
    match text.rfind('\n') {
        Some(i) => width(&text[i + 1..]),
        None => col + width(text),
    }
}

fn first_line(text: &str) -> &str {
    text.split('\n').next().unwrap_or("")
}

/// A Rust string literal.
pub fn quote(s: &str) -> String {
    let mut out = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            '\0' => out.push_str("\\0"),
            // Controls, characters that show as nothing, which clippy's
            // `invisible_characters` rejects, and those that change the
            // direction text shows in, which rustc's
            // `text_direction_codepoint_in_literal` does.
            c if c.is_control()
                || matches!(
                    c,
                    '\u{ad}'
                        | '\u{200b}'..='\u{200d}'
                        | '\u{2060}'
                        | '\u{feff}'
                        | '\u{202a}'..='\u{202e}'
                        | '\u{2066}'..='\u{2069}'
                ) =>
            {
                out.push_str(&format!("\\u{{{:x}}}", c as u32))
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

fn paren(text: String, needed: bool) -> String {
    if needed { format!("({text})") } else { text }
}

/// An operand, in parentheses if its precedence is looser than `min`.
fn operand(e: &Expr, min: u8) -> Option<String> {
    Some(paren(flat(e)?, e.prec() < min))
}

fn bin_parts(op: Bin, a: &Expr, b: &Expr) -> (bool, bool) {
    let p = op.prec();
    let compare = p == COMPARE;
    // `a as i32 < b` would start generic arguments.
    let cast_lt = matches!(a, Expr::Cast(..)) && matches!(op, Bin::Lt | Bin::Shl);
    let left = a.prec() < p || (compare && a.prec() == p) || cast_lt;
    let right = b.prec() <= p;
    (left, right)
}

/// Arguments on one line, if each is flat and together they're narrow
/// enough. An only argument that's a method call may be wider, as
/// rustfmt overflows it: `is_none(f().unwrap_or(None))` within the line.
fn flat_args(args: &[Expr]) -> Option<String> {
    let parts: Option<Vec<String>> = args.iter().map(flat_arg).collect();
    let text = parts?.join(", ");
    // A lone method call or closure may take the line, as rustfmt
    // overflows the last argument, a method call's `?` too.
    let overflows = match args {
        [Expr::Method(..) | Expr::Closure(..)] => true,
        [Expr::Try(x)] => matches!(**x, Expr::Method(..)),
        _ => false,
    };
    (overflows || width(&text) <= CALL_WIDTH).then_some(text)
}

/// An argument on one line: as [`flat`], or a short `if` … `else`, which
/// rustfmt keeps on one line as an argument as after `=`.
fn flat_arg(e: &Expr) -> Option<String> {
    flat_if(e).or_else(|| flat(e))
}

/// Whether rustfmt calls an argument simple, for a format macro's
/// arguments after its string: a literal, a name, or a field of one.
fn simple_arg(e: &Expr) -> bool {
    match e {
        Expr::Lit(_) | Expr::Str(_) => true,
        Expr::Path(p) => !p.contains("::"),
        Expr::Field(x, _) | Expr::Unary(_, x) | Expr::Cast(x, _) | Expr::Try(x) => simple_arg(x),
        _ => false,
    }
}

/// A link of a chain: a method call, a field, or `?`.
#[derive(Clone, Copy)]
enum Link<'a> {
    Call(&'a str, &'a [Expr]),
    Field(&'a str),
    Try,
}

impl Link<'_> {
    /// Whether rustfmt keeps it on the line of the link before: only `?`.
    /// A tuple's field (`.0`) is a link as any other, on a line of its
    /// own in a broken chain, and counted toward `chain_width`.
    fn joins(self) -> bool {
        matches!(self, Link::Try)
    }

    fn flat(self) -> Option<String> {
        Some(match self {
            Link::Call(name, args) => format!(".{name}({})", flat_args(args)?),
            Link::Field(name) => format!(".{name}"),
            Link::Try => "?".into(),
        })
    }
}

/// A chain's root and its links, innermost first.
fn links(e: &Expr) -> (&Expr, Vec<Link<'_>>) {
    let mut out = Vec::new();
    let mut base = e;
    loop {
        match base {
            Expr::Method(r, name, args) => {
                out.push(Link::Call(name, args));
                base = r;
            }
            Expr::Field(r, name) => {
                out.push(Link::Field(name));
                base = r;
            }
            Expr::Try(r) => {
                out.push(Link::Try);
                base = r;
            }
            _ => break,
        }
    }
    out.reverse();
    (base, out)
}

/// A chain's links as rustfmt groups them: those on the root's line (its
/// `?`s, and while the root's line is no wider than an indent, the next
/// link, as `s.0.text`), then each other link with its `?`s.
fn chain_groups<'a>(root_width: usize, links: &[Link<'a>]) -> (Vec<Link<'a>>, Vec<Vec<Link<'a>>>) {
    let mut head = Vec::new();
    let mut rest = links.iter().copied().peekable();
    // A `?` joins the root; a tuple's field only a short root's.
    while let Some(l) = rest.next_if(|l| matches!(l, Link::Try)) {
        head.push(l);
    }
    if head.is_empty() {
        let mut width = root_width;
        while width <= 4 {
            let Some(l) = rest.next() else { break };
            head.push(l);
            while let Some(l) = rest.next_if(|l| l.joins()) {
                head.push(l);
            }
            width = (head.iter().map(|l| l.flat().map(|t| t.len())))
                .try_fold(root_width, |w, t| Some(w + t?))
                .unwrap_or(usize::MAX);
        }
    }
    let mut groups: Vec<Vec<Link>> = Vec::new();
    for l in rest {
        match groups.last_mut() {
            Some(g) if l.joins() => g.push(l),
            _ => groups.push(vec![l]),
        }
    }
    (head, groups)
}

/// Whether a chain on one line is too wide: one of two or more links
/// after its root's line, wider than rustfmt's `chain_width`.
fn chain_too_wide(e: &Expr, text: &str) -> bool {
    // rustfmt counts a last link's `?`s twice, with the link and after it.
    let tries = match e {
        Expr::Try(_) => text.len() - text.trim_end_matches('?').len(),
        _ => 0,
    };
    if width(text) + tries <= CHAIN_WIDTH {
        return false;
    }
    let (root, links) = links(e);
    let root_width = flat(root).map_or(MAX, |r| width(&r));
    let (head, groups) = chain_groups(root_width, &links);
    // A call on the root's line counts as one of rustfmt's children.
    let head_call = head.iter().any(|l| matches!(l, Link::Call(..)));
    groups.len() + usize::from(head_call) >= 2
}

/// An expression on one line, if it may be: no part must take several
/// lines, and every call and chain is within its width.
fn flat(e: &Expr) -> Option<String> {
    memo(e, (usize::MAX, 0, 0), || flat_made(e))
}

/// [`flat`], made.
fn flat_made(e: &Expr) -> Option<String> {
    Some(match e {
        Expr::Path(s) | Expr::Lit(s) => s.clone(),
        Expr::Str(s) => quote(s),
        Expr::Let(pattern, x) => format!("let {pattern} = {}", flat(x)?),
        // A field's value called needs parentheses, or it's a method call.
        Expr::Call(f, args) if matches!(**f, Expr::Field(..)) => {
            format!("({})({})", flat(f)?, flat_args(args)?)
        }
        Expr::Call(f, args) => format!("{}({})", operand(f, POSTFIX)?, flat_args(args)?),
        Expr::Method(r, name, args) => {
            let text = format!("{}.{name}({})", operand(r, POSTFIX)?, flat_args(args)?);
            if chain_too_wide(e, &text) {
                return None;
            }
            text
        }
        Expr::Macro(name, args) if name == "vec" => format!("vec![{}]", flat_args(args)?),
        Expr::Macro(name, args) => format!("{name}!({})", flat_args(args)?),
        Expr::Bin(op, a, b) => {
            let (pa, pb) = bin_parts(*op, a, b);
            format!(
                "{} {} {}",
                paren(flat(a)?, pa),
                op.text(),
                paren(flat(b)?, pb)
            )
        }
        Expr::Unary(op, x) => format!("{}{}", op.text(), operand(x, UNARY)?),
        Expr::Cast(x, ty) => format!("{} as {ty}", operand(x, AS)?),
        Expr::Try(x) => {
            let text = format!("{}?", operand(x, POSTFIX)?);
            if chain_too_wide(e, &text) {
                return None;
            }
            text
        }
        Expr::Closure(params, body) if body.stmts.is_empty() => {
            let tail = body.tail.as_deref()?;
            if matches!(tail, Expr::Block(_) | Expr::If(..) | Expr::Match(..)) {
                return None;
            }
            format!("|{}| {}", params.join(", "), flat(tail)?)
        }
        Expr::Return(None) => "return".into(),
        Expr::Return(Some(v)) => format!("return {}", flat(v)?),
        Expr::Field(r, name) => {
            let text = format!("{}.{name}", operand(r, POSTFIX)?);
            if chain_too_wide(e, &text) {
                return None;
            }
            text
        }
        Expr::Struct(name, fields) if fields.is_empty() => format!("{name} {{}}"),
        Expr::Struct(name, fields) => {
            let parts: Option<Vec<String>> = fields
                .iter()
                .map(|(f, v)| match v {
                    None => Some(f.clone()),
                    Some(v) => Some(format!("{f}: {}", flat(v)?)),
                })
                .collect();
            let body = parts?.join(", ");
            if width(&body) > STRUCT_LIT_WIDTH {
                return None;
            }
            format!("{name} {{ {body} }}")
        }
        Expr::Move(c) => format!("move {}", flat(c)?),
        Expr::If(..) | Expr::Match(..) | Expr::Block(_) | Expr::Closure(..) => return None,
    })
}

/// `if c { a } else { b }` on one line, for after `=`: each branch just a
/// flat value, within rustfmt's width for it.
fn flat_if(e: &Expr) -> Option<String> {
    let Expr::If(c, t, f) = e else {
        return None;
    };
    let branch = |b: &Block| match (&b.stmts[..], b.tail.as_deref()) {
        ([], Some(v)) if !matches!(v, Expr::If(..) | Expr::Return(_)) => flat(v),
        _ => None,
    };
    let text = format!(
        "if {} {{ {} }} else {{ {} }}",
        flat(c)?,
        branch(t)?,
        branch(f)?
    );
    (width(&text) <= IF_WIDTH).then_some(text)
}

/// An expression starting at column `col`, with `indent` the indentation
/// of the line it starts on: on one line if it fits, else broken as
/// rustfmt breaks it.
fn layout(e: &Expr, indent: usize, col: usize) -> String {
    layout_t(e, indent, col, 0)
}

/// As [`layout`], with `trail` columns after it on its line (a `;`, a
/// `,`, or ` {`).
fn layout_t(e: &Expr, indent: usize, col: usize, trail: usize) -> String {
    if let Some(text) = flat(e) {
        if col + width(&text) + trail + try_penalty(e) <= MAX {
            return text;
        }
    }
    match e {
        Expr::Method(..) | Expr::Field(..) | Expr::Try(_) => chain(e, indent, col, trail),
        Expr::Unary(op, x) if x.prec() >= UNARY => {
            format!("{}{}", op.text(), layout_t(x, indent, col + 1, trail))
        }
        _ => broken(e, indent, col, trail),
    }
}

/// rustfmt keeps a chain that ends in `?` on one line only with two
/// columns to spare.
fn try_penalty(e: &Expr) -> usize {
    match e {
        Expr::Try(x) if matches!(**x, Expr::Method(..)) => 2,
        _ => 0,
    }
}

/// An expression laid out on several lines where it can be, with `trail`
/// columns after it on its last line, which count on its first too where
/// a closure overflows onto it, as rustfmt's shapes leave room for the
/// `)`s and `;` that close it.
fn broken(e: &Expr, indent: usize, col: usize, trail: usize) -> String {
    let make = || Some(broken_made(e, indent, col, trail));
    memo(e, (indent, col, trail), make).unwrap_or_default()
}

/// Whether a closure's parameters fit on its first line at a column,
/// `|a, b| {`, rather than each on a line of its own.
fn params_fit(params: &[String], col: usize) -> bool {
    col + width(&params.join(", ")) + width("|| {") <= MAX
}

/// [`broken`], made.
fn broken_made(e: &Expr, indent: usize, col: usize, trail: usize) -> String {
    match e {
        Expr::Call(f, args) => {
            // Parenthesized, as `(|| …)()`, counting the parentheses and
            // what opens the arguments, or is all of them.
            let wrap = f.prec() < POSTFIX || matches!(**f, Expr::Field(..));
            let after = usize::from(wrap) + if args.is_empty() { 2 } else { 1 };
            let head = layout_t(f, indent, col + usize::from(wrap), after);
            let head = paren(head, wrap);
            bracketed(&head, args, (indent, col, Some(trail)), true, ('(', ')'))
        }
        Expr::Macro(name, args) if name == "vec" => {
            bracketed("vec!", args, (indent, col, Some(trail)), true, ('[', ']'))
        }
        Expr::Macro(name, args) => bracketed(
            &format!("{name}!"),
            args,
            (indent, col, Some(trail)),
            false,
            ('(', ')'),
        ),
        Expr::Method(..) | Expr::Field(..) | Expr::Try(_) => chain(e, indent, col, 0),
        Expr::If(c, t, f) => if_else(c, t, f, indent, col),
        Expr::Match(s, arms) => match_arms(s, arms, indent),
        Expr::Let(pattern, x) => {
            let head = format!("let {pattern} = ");
            format!("{head}{}", layout(x, indent, col + width(&head)))
        }
        Expr::Block(b) => braced(b, indent),
        Expr::Closure(params, body) => {
            // Its parameters on one line, or where that's too wide, each
            // on a line of its own after the first's column, as rustfmt
            // lays them out.
            let head = match params_fit(params, col) {
                true => format!("|{}| ", params.join(", ")),
                false => format!("|{}| ", params.join(&format!(",\n{}", pad(col + 1)))),
            };
            // A body that's one unlabeled loop is the loop, as rustfmt
            // writes it.
            if let ([Stmt::Loop { label: None, body }], None) =
                (body.stmts.as_slice(), body.tail.as_deref())
            {
                return format!("{head}loop {}", braced(body, indent));
            }
            format!("{head}{}", braced(body, indent))
        }
        // Broken too where it would fit flat: only an overflowing
        // argument that mustn't be flat lays it out so.
        Expr::Move(c) => format!("move {}", broken(c, indent, col + 5, trail)),
        Expr::Return(Some(v)) => format!("return {}", layout(v, indent, col + 7)),
        Expr::Unary(op, x) => {
            let inner = paren(layout(x, indent, col + 1), x.prec() < UNARY);
            format!("{}{inner}", op.text())
        }
        Expr::Cast(x, ty) => format!("{} as {ty}", paren(layout(x, indent, col), x.prec() < AS)),
        // Both operands flat, each on a line of its own, the operator
        // leading the second, as rustfmt's `rewrite_pair` prefers to
        // breaking the right one's call: `a(0)\n    == b(1)`.
        Expr::Bin(op, a, b)
            if matches!((flat(a), flat(b)), (Some(l), Some(r))
                if col + width(&l) <= MAX
                    && indent + 4 + width(op.text()) + 1 + width(&r) + 4 <= MAX)
                && !matches!(&**a, Expr::Bin(..))
                && !matches!(&**b, Expr::Bin(..)) =>
        {
            operands(e, indent, col)
        }
        Expr::Bin(op, a, b) => {
            let (pa, pb) = bin_parts(*op, a, b);
            let left = paren(layout(a, indent, col), pa);
            let mid = format!("{left} {} ", op.text());
            let right = paren(layout(b, indent, end_col(col, &mid)), pb);
            format!("{mid}{right}")
        }
        Expr::Struct(name, fields) => {
            let mut out = format!("{name} {{\n");
            let at = indent + 4;
            for (f, v) in fields {
                match v {
                    None => out.push_str(&format!("{}{f},\n", pad(at))),
                    Some(v) => {
                        let head = format!("{f}: ");
                        let text = layout_t(v, at, at + width(&head), 1);
                        out.push_str(&format!("{}{head}{text},\n", pad(at)));
                    }
                }
            }
            out.push_str(&pad(indent));
            out.push('}');
            out
        }
        Expr::Path(_) | Expr::Lit(_) | Expr::Str(_) | Expr::Return(None) => {
            flat(e).unwrap_or_default()
        }
    }
}

/// `{`, a block's lines, and `}` at `indent`; `{}` if it's empty.
fn braced(b: &Block, indent: usize) -> String {
    if b.is_empty() {
        "{}".into()
    } else {
        format!("{{\n{}{}}}", block(b, indent + 4), pad(indent))
    }
}

/// A call whose arguments don't fit on its line: its last argument
/// overflowing, if it's a closure or the only argument and a call, else
/// one argument per line, with a trailing comma unless it's a macro's.
fn call(head: &str, args: &[Expr], indent: usize, col: usize, comma: bool) -> String {
    bracketed(head, args, (indent, col, None), comma, ('(', ')'))
}

/// A call's layout, or with `[` and `]`, `vec!`'s, with `trail` columns
/// after it, if known: a chain's link's call keeps a closure's header to
/// the end of its line, as rustfmt lays out a chain's last link.
fn bracketed(
    head: &str,
    args: &[Expr],
    (indent, col, trail): (usize, usize, Option<usize>),
    comma: bool,
    (open_ch, close_ch): (char, char),
) -> String {
    let open = format!("{head}{open_ch}");
    let after = end_col(col, &open);
    if let Some((last, init)) = args.split_last() {
        let overflows = matches!(
            last,
            Expr::Closure(..) | Expr::Move(_) | Expr::Struct(..) | Expr::Block(_)
        ) || (init.is_empty() && (nested_call(last) || matches!(last, Expr::Call(..))))
            // `Some(if b {`, as rustfmt overflows a lone `if`, and an `if
            // let` whose condition stays on the line.
            || (init.is_empty()
                && matches!(last, Expr::If(c, ..) if !matches!(**c, Expr::Let(..))
                    || flat(c).is_some_and(|c| after + width(&c) + 5 <= MAX)))
            || unary_block(last)
            || (init.is_empty() && lone_method(last));
        if overflows {
            let prefix = if init.is_empty() {
                Some(String::new())
            } else {
                flat_args(init).map(|p| format!("{p}, "))
            };
            if let Some(prefix) = prefix {
                let at = after + width(&prefix);
                let closure = matches!(last, Expr::Closure(..) | Expr::Move(_));
                // What closes the call, and what follows it.
                let end = 1 + trail.unwrap_or(0);
                // A closure whose body is one expression stays on the
                // call's line where it fits, as rustfmt overflows it: a
                // lone argument even past `fn_call_width`, `.f(|_|
                // a.b().c(|| d))`, else all the arguments within it.
                let flat_closure = flat(last).filter(|t| {
                    closure
                        && at + width(t) + end <= MAX
                        && (init.is_empty() || width(&prefix) + width(t) <= CALL_WIDTH)
                });
                // A lone call, as `Ok(f(…))`, gets at most rustfmt's
                // `fn_call_width` for its line, as if it started further
                // right and ended the line, else what the line has left.
                let nested = init.is_empty() && nested_call(last);
                let (start, last_end) = if nested {
                    ((at + end).max(MAX - CALL_WIDTH), 0)
                } else {
                    (at, end)
                };
                // Nor does one whose parameters break.
                let params_break = match last {
                    Expr::Closure(params, _) => !params_fit(params, at),
                    Expr::Move(c) => {
                        matches!(&**c, Expr::Closure(params, _) if !params_fit(params, at + 5))
                    }
                    _ => false,
                };
                let laid = flat_closure.unwrap_or_else(|| broken(last, indent, start, last_end));
                // A closure's header leaves room for what closes it, and a
                // column to spare, as rustfmt's for one parameter's comma,
                // or two for none; but not a chain's link's, unknown here.
                let room = match (closure_params(last), trail) {
                    (Some(0), Some(_)) => end + 2,
                    (Some(_), Some(_)) => end + 1,
                    _ => 0,
                };
                let fits = if laid.contains('\n') {
                    start + width(first_line(&laid)) + room <= MAX
                } else {
                    // A closure on one line, as rustfmt lets the last
                    // argument overflow where the line fits.
                    closure && at + width(&laid) + end <= MAX
                };
                // A lone method call overflows, as rustfmt's, where its
                // closure's block opens on the call's line, or one argument
                // a line would take it more lines: `Ok(f()` and
                // `.g(|e| …)?)` where `.g(…)` wouldn't fit on a line of its
                // own.
                let fits = fits
                    && !params_break
                    && (!lone_method(last) || first_line(&laid).ends_with('{') || {
                        let vertical = layout_t(last, indent + 4, indent + 4, 1);
                        vertical.lines().count() > laid.lines().count()
                    });
                if fits {
                    return format!("{open}{prefix}{laid}{close_ch}");
                }
                // A lone call too wide for `fn_call_width` stays on the
                // call's line where it fits there.
                if let Some(text) = flat(last).filter(|t| nested && at + width(t) + end <= MAX) {
                    return format!("{open}{text}{close_ch}");
                }
            }
        }
    }
    if args.is_empty() {
        return format!("{open}{close_ch}");
    }
    let mut out = format!("{open}\n");
    // A format macro's arguments after its string, if each is simple, as
    // many to a line as fit, as rustfmt's mixed layout of them.
    if let (false, [Expr::Str(_), rest @ ..]) = (comma, args) {
        let flats: Option<Vec<String>> = rest
            .iter()
            .map(|a| flat(a).filter(|_| simple_arg(a)))
            .collect();
        if let (false, Some(flats)) = (rest.is_empty(), flats) {
            let at = indent + 4;
            let first = layout_t(&args[0], at, at, 1);
            out.push_str(&format!("{}{first},\n", pad(at)));
            let mut line = String::new();
            for (i, f) in flats.iter().enumerate() {
                let sep = if i + 1 < flats.len() { "," } else { "" };
                let piece = format!("{f}{sep}");
                if !line.is_empty() && at + width(&line) + 1 + width(&piece) > MAX {
                    out.push_str(&format!("{}{line}\n", pad(at)));
                    line.clear();
                }
                if !line.is_empty() {
                    line.push(' ');
                }
                line.push_str(&piece);
            }
            out.push_str(&format!("{}{line}\n", pad(at)));
            out.push_str(&pad(indent));
            out.push(close_ch);
            return out;
        }
    }
    for (i, a) in args.iter().enumerate() {
        let sep = if comma || i + 1 < args.len() { "," } else { "" };
        let at = indent + 4;
        let text = match flat_if(a) {
            Some(text) if at + width(&text) + sep.len() <= MAX => text,
            _ => layout_t(a, at, at, sep.len()),
        };
        out.push_str(&format!("{}{text}{sep}\n", pad(at)));
    }
    out.push_str(&pad(indent));
    out.push(close_ch);
    out
}

/// How many parameters a closure (maybe `move`) has; `None` if it's no
/// closure.
fn closure_params(e: &Expr) -> Option<usize> {
    match e {
        Expr::Closure(params, _) => Some(params.len()),
        Expr::Move(c) => closure_params(c),
        _ => None,
    }
}

/// Whether an expression is what rustfmt calls a nested call: a call or
/// a macro, maybe under `?`, unary operators, and `as`, as `&*f(…)` or
/// `f(…)?`, which overflows as a lone argument within rustfmt's
/// `fn_call_width`; not a tuple, which overflows, but isn't one.
fn nested_call(e: &Expr) -> bool {
    match e {
        Expr::Call(f, _) => !matches!(&**f, Expr::Path(p) if p.is_empty()),
        Expr::Macro(..) => true,
        Expr::Try(x) | Expr::Unary(_, x) | Expr::Cast(x, _) => nested_call(x),
        _ => false,
    }
}

/// Whether an expression is a method call, maybe under `?`, on a flat
/// receiver and with a closure last, which rustfmt may overflow as a
/// lone argument: `Ok(f().or_else(|e| {`, or `Ok(f()` with
/// `.or_else(…))` on the next line.
fn lone_method(e: &Expr) -> bool {
    match e {
        Expr::Method(x, _, args) => {
            matches!(args.last(), Some(Expr::Closure(..) | Expr::Move(_))) && flat(x).is_some()
        }
        Expr::Try(x) => lone_method(x),
        _ => false,
    }
}

/// Whether an expression is a block under unary operators, as `&*{ … }`,
/// which rustfmt lets overflow as it does a block.
fn unary_block(e: &Expr) -> bool {
    match e {
        Expr::Unary(_, x) => matches!(**x, Expr::Block(_)) || unary_block(x),
        _ => false,
    }
}

/// A chain of method calls that doesn't fit on one line: with one call,
/// as a call of `receiver.method`; with more, each call on a line of its
/// own after the receiver.
fn chain(e: &Expr, indent: usize, col: usize, trail: usize) -> String {
    let (base, links) = links(e);
    // The `?`s that join the root count on its line, and what follows the
    // chain too if they're all it has.
    let tries = links.iter().take_while(|l| matches!(l, Link::Try)).count();
    let root_trail = tries + if tries == links.len() { trail } else { 0 };
    // An `if`'s value as the root, on one line where rustfmt keeps it:
    // `(if c { 1i32 } else { 2 })`.
    let root = match flat_if(base) {
        Some(text) if col + width(&text) + 2 <= MAX => paren(text, true),
        _ => paren(
            layout_t(base, indent, col, root_trail),
            base.prec() < POSTFIX,
        ),
    };
    // rustfmt's tab width less how far the chain starts past its indent,
    // as after `x = `, where only a root at the indent takes a link.
    let root_width = if root.contains('\n') {
        MAX
    } else {
        width(&root) + col.saturating_sub(indent)
    };
    let (head, groups) = chain_groups(root_width, &links);
    let mut out = root;
    // The root's line, its last call's arguments broken if they must be.
    let last_call = head.iter().rposition(|l| matches!(l, Link::Call(..)));
    for (i, l) in head.iter().enumerate() {
        match (l, groups.is_empty() && Some(i) == last_call) {
            (Link::Call(name, args), true) => {
                out = call(&format!("{out}.{name}"), args, indent, col, true);
            }
            (l, _) => match l.flat() {
                Some(text) => out.push_str(&text),
                // Arguments too wide for one line: broken.
                None => {
                    if let Link::Call(name, args) = l {
                        out = call(&format!("{out}.{name}"), args, indent, col, true);
                    }
                }
            },
        }
    }
    if groups.len() == 1 && !out.contains('\n') {
        // One more link: a call, its arguments broken if they must be.
        if let [Link::Call(name, args), rest @ ..] = &groups[0][..] {
            let one = flat_args(args).map(|a| format!("{out}.{name}({a})"));
            let overflows = matches!(
                args.last(),
                Some(Expr::Closure(..) | Expr::Move(_) | Expr::Struct(..) | Expr::Block(_))
            );
            // Else, as rustfmt, the call on a line of its own, if it fits.
            let next = flat_args(args).map(|a| format!(".{name}({a})"));
            let broken_call = call(&format!("{out}.{name}"), args, indent, col, true);
            let overflows = overflows && first_line(&broken_call).ends_with('{');
            // As rustfmt, a closure overflows its call only if that takes
            // 5 lines or more; else the call goes on the next line if it
            // fits there on one.
            let overflows = overflows && broken_call.lines().count() >= 5;
            // A call on the root's line makes two of rustfmt's children,
            // which share its `chain_width`.
            let head_call = head.iter().any(|l| matches!(l, Link::Call(..)));
            let mut text = match one {
                Some(text)
                    if end_col(col, &text) + 3 * rest.len() + trail <= MAX
                        && !(head_call && width(&text) > CHAIN_WIDTH) =>
                {
                    text
                }
                _ if !overflows
                    && next
                        .as_ref()
                        .is_some_and(|n| indent + 4 + width(n) + rest.len() + trail <= MAX) =>
                {
                    format!("{out}\n{}{}", pad(indent + 4), next.unwrap_or_default())
                }
                // A call whose line, broken, is still too wide goes on
                // the next line, its arguments broken there, as rustfmt
                // lays out a chain that doesn't fit.
                _ if col + width(first_line(&broken_call)) > MAX => {
                    let at = indent + 4;
                    let call = call(&format!(".{name}"), args, at, at, true);
                    format!("{out}\n{}{call}", pad(at))
                }
                _ => broken_call,
            };
            for l in rest {
                text.push_str(&l.flat().unwrap_or_default());
            }
            return text;
        }
    }
    // After a root of several lines, as `(|| { … })()`, the links line
    // up with it, as rustfmt lays them.
    let at = if out.contains('\n') {
        indent
    } else {
        indent + 4
    };
    for group in groups {
        let mut text = String::new();
        for l in group {
            match l {
                Link::Call(name, args) => {
                    let one = flat_args(args).map(|a| format!(".{name}({a})"));
                    match one {
                        Some(one) if at + width(&text) + width(&one) <= MAX => text.push_str(&one),
                        _ => text.push_str(&call(&format!(".{name}"), args, at, at, true)),
                    }
                }
                l => text.push_str(&l.flat().unwrap_or_default()),
            }
        }
        out.push_str(&format!("\n{}{text}", pad(at)));
    }
    out
}

/// `match scrutinee { pattern => { … } … }`, at `indent`; an arm that's
/// only a value that fits on its line is that, as rustfmt writes it,
/// `pattern => value,`.
fn match_arms(scrutinee: &Expr, arms: &[(String, Block)], indent: usize) -> String {
    let head = condition(scrutinee, indent, indent + 6);
    let mut body = String::from("{\n");
    for (pattern, arm) in arms {
        let start = format!("{}{pattern} => ", pad(indent + 4));
        let value = match (&arm.stmts[..], arm.tail.as_deref().and_then(flat)) {
            ([], Some(value)) if width(&start) + width(&value) < MAX => Some(value),
            _ => None,
        };
        match value {
            Some(value) => body.push_str(&format!("{start}{value},\n")),
            None => body.push_str(&format!("{start}{}\n", braced(arm, indent + 4))),
        }
    }
    body.push_str(&format!("{}}}", pad(indent)));
    format!("match {}{}", head.0, open_brace(&head, indent, body))
}

fn if_else(c: &Expr, t: &Block, f: &Block, indent: usize, col: usize) -> String {
    let cond = condition(c, indent, col + 3);
    let then = open_brace(&cond, indent, braced(t, indent));
    let mut out = format!("if {}{then}", cond.0);
    match (&f.stmts[..], f.tail.as_deref()) {
        ([], Some(Expr::If(c2, t2, f2))) => {
            let rest = if_else(c2, t2, f2, indent, indent + 7);
            out.push_str(&format!(" else {rest}"));
        }
        // `else if`, as clippy's `collapsible_else_if` wants, for an
        // `else` that's just an `if` statement.
        ([Stmt::If { cond, then, els }], None) => {
            let rest = match els
                .as_ref()
                .filter(|e| !e.stmts.is_empty() || e.tail.is_some())
            {
                Some(els) => if_else(cond, then, els, indent, indent + 7),
                None => {
                    let cond = condition(cond, indent, indent + 10);
                    let then = open_brace(&cond, indent, braced(then, indent));
                    format!("if {}{then}", cond.0)
                }
            };
            out.push_str(&format!(" else {rest}"));
        }
        _ => out.push_str(&format!(" else {}", braced(f, indent))),
    }
    out
}

/// An `if`'s or `while`'s condition, from `col`: on one line if it fits
/// with ` {` after it, else, for a binary operator, as rustfmt breaks it,
/// each operand of a run of one operator on a line of its own from the
/// second, after the operator, 4 columns in from the line that starts it.
/// With whether it was broken at its operators, which puts the `{` after
/// it on a line of its own.
fn condition(e: &Expr, indent: usize, col: usize) -> (String, bool) {
    if let Some(text) = flat(e) {
        if col + width(&text) + 2 <= MAX {
            return (text, false);
        }
    }
    match e {
        // `let Some(x) = x`, written out, its value on the next line.
        Expr::Path(text) if text.starts_with("let ") && text.contains(" = ") => {
            let (head, value) = text.split_once(" = ").unwrap_or_default();
            (format!("{head} =\n{}{value}", pad(indent + 4)), true)
        }
        // `let Ok(v) = e` (`if_ok`), its value on the next line, as rustfmt
        // breaks a `let` that doesn't fit, and the `{` on a line of its own;
        // where it doesn't fit there either, after the `=`, broken.
        Expr::Let(pattern, x) => match flat(x) {
            Some(value) if indent + 4 + width(&value) <= MAX => {
                (format!("let {pattern} =\n{}{value}", pad(indent + 4)), true)
            }
            // As rustfmt, the `{` then stays on the last line if that
            // only closes brackets: `if let Err(e) = (|| {\n…\n})() {`.
            _ => {
                let head = format!("let {pattern} = ");
                let value = layout(x, indent, col + width(&head));
                let closes = (value.lines().last().unwrap_or("").chars())
                    .all(|c| matches!(c, '(' | ')' | ']' | '}' | '?' | '>') || c.is_whitespace());
                (format!("{head}{value}"), !closes)
            }
        },
        // One operator, its left operand broken over lines and its right
        // fitting after it on the last, as rustfmt's `rewrite_pair` puts
        // it: `f(\n    x,\n) == 200`.
        Expr::Bin(op, a, b) if !matches!(&**a, Expr::Bin(o, ..) if o == op) => {
            let (pa, pb) = bin_parts(*op, a, b);
            let left = paren(layout(a, indent, col + usize::from(pa)), pa);
            let last = left.rsplit('\n').next().unwrap_or("");
            let right = flat(b).map(|r| paren(r, pb));
            match right {
                Some(r)
                    if left.contains('\n')
                        && width(last) + width(op.text()) + width(&r) + 4 <= MAX =>
                {
                    let text = format!("{left} {} {r}", op.text());
                    let open = !text
                        .rsplit('\n')
                        .next()
                        .unwrap_or("")
                        .trim()
                        .chars()
                        .all(|c| ")]}".contains(c));
                    (text, open)
                }
                _ => (operands(e, indent, col), true),
            }
        }
        Expr::Bin(..) => (operands(e, indent, col), true),
        _ => {
            // Broken, and ending on more than closing brackets, as a
            // method chain's `.is_err()`, it takes the `{` on a line of
            // its own, as rustfmt puts it.
            let text = layout_t(e, indent, col, 2);
            let last = text.rsplit('\n').next().unwrap_or("").trim();
            let open = text.contains('\n') && !last.chars().all(|c| ")]}".contains(c));
            (text, open)
        }
    }
}

/// A binary operator's operands, one to a line from the second.
fn operands(e: &Expr, indent: usize, col: usize) -> String {
    let Expr::Bin(op, ..) = e else {
        return layout(e, indent, col);
    };
    // `a && b && c`, its operands each with whether it needs parentheses.
    let mut parts: Vec<(&Expr, bool)> = Vec::new();
    let mut at = e;
    while let Expr::Bin(o, a, b) = at {
        if o != op {
            break;
        }
        let (pa, pb) = bin_parts(*o, a, b);
        parts.push((b, pb));
        match &**a {
            Expr::Bin(o2, ..) if o2 == op && !pa => at = a,
            _ => {
                parts.push((a, pa));
                break;
            }
        }
    }
    parts.reverse();
    let next = indent + 4;
    let mut out = String::new();
    for (i, &(x, parens)) in parts.iter().enumerate() {
        let (start, lead) = if i == 0 {
            (col, String::new())
        } else {
            let lead = format!("\n{}{} ", pad(next), op.text());
            (next + width(op.text()) + 1, lead)
        };
        let line_indent = if i == 0 { indent } else { next };
        let text = match flat(x) {
            Some(t) if start + width(&t) + usize::from(parens) * 2 <= MAX => t,
            _ if !parens && matches!(x, Expr::Bin(..)) => operands(x, line_indent, start),
            _ => layout(x, line_indent, start + usize::from(parens)),
        };
        out.push_str(&lead);
        out.push_str(&paren(text, parens));
    }
    out
}

/// ` {` and a block after a condition; after one broken at its operators
/// onto several lines, the `{` on a line of its own.
fn open_brace(cond: &(String, bool), indent: usize, block: String) -> String {
    if cond.1 && cond.0.contains('\n') {
        format!("\n{}{block}", pad(indent))
    } else {
        format!(" {block}")
    }
}

/// A block's lines at `indent`, each ending in a newline.
fn block(b: &Block, indent: usize) -> String {
    let mut out = String::new();
    for s in &b.stmts {
        out.push_str(&stmt(s, indent));
    }
    if let Some(tail) = &b.tail {
        // A `return` that ends a block takes `;`, as rustfmt gives it.
        let end = if matches!(**tail, Expr::Return(_)) {
            ";"
        } else {
            ""
        };
        out.push_str(&format!(
            "{}{}{end}\n",
            pad(indent),
            layout(tail, indent, indent)
        ));
    }
    out
}

/// What follows `=`: an `if` on one line only if short.
///
/// As rustfmt, a value too long for the line goes on the next, indented,
/// where it fits on one line there.
fn rhs(e: &Expr, indent: usize, col: usize) -> String {
    if let Some(text) = flat_if(e) {
        if col + width(&text) < MAX {
            return text;
        }
    }
    if let Some(text) = flat(e) {
        let next = indent + 4;
        let breakable = !matches!(
            e,
            Expr::Closure(..)
                | Expr::Move(_)
                | Expr::Block(_)
                | Expr::If(..)
                | Expr::Match(..)
                | Expr::Struct(..)
        );
        // rustfmt counts a value's last `?`s twice, as `chain_too_wide`.
        let tries = 2 * (text.len() - text.trim_end_matches('?').len());
        if breakable && col + width(&text) + 1 > MAX && next + width(&text) + tries < MAX {
            return format!("\n{}{text}", pad(next));
        }
    }
    let same = layout_t(e, indent, col, 1);
    // An `if` too, where its condition breaks on the same line.
    let breakable = !matches!(
        e,
        Expr::Closure(..) | Expr::Move(_) | Expr::Block(_) | Expr::Struct(..)
    );
    if breakable && same.contains('\n') {
        // As rustfmt's `prefer_next_line`: on the next line instead, if
        // there it doesn't open with a call left hanging, or it takes
        // fewer lines.
        let next = layout_t(e, indent + 4, indent + 4, 1);
        let ends = |t: &str, c: char| first_line(t).ends_with(c);
        let lines = |t: &str| t.matches('\n').count();
        let fits = indent + 4 + width(first_line(&next)) <= MAX;
        // As rustfmt's `choose_rhs`, too: on the next line where the
        // same line can't even hold the value's first line.
        let better = !next.contains('\n')
            || col + width(first_line(&same)) > MAX
            || lines(&same) > lines(&next) + 1
            || (ends(&same, '(') && !ends(&next, '('))
            || (ends(&same, '{') && !ends(&next, '{'))
            || (ends(&same, '[') && !ends(&next, '['));
        if fits && better {
            return format!("\n{}{next}", pad(indent + 4));
        }
    }
    same
}

/// A `let`'s head whose type doesn't fit its line (with ` =`), its
/// outermost type arguments each on a line of their own, ending at the
/// `>`; `None` if it fits, or has none.
fn broken_type(head: &str, indent: usize) -> Option<String> {
    if indent + width(head) + 2 <= MAX || !head.ends_with('>') {
        return None;
    }
    let colon = head.find(": ")?;
    let open = colon + head[colon..].find('<')?;
    let inner = &head[open + 1..head.len() - 1];
    let mut args = Vec::new();
    let (mut depth, mut start) = (0, 0);
    for (i, c) in inner.char_indices() {
        match c {
            '<' | '(' | '[' => depth += 1,
            '>' | ')' | ']' => depth -= 1,
            ',' if depth == 0 => {
                args.push(inner[start..i].trim());
                start = i + 1;
            }
            _ => {}
        }
    }
    args.push(inner[start..].trim());
    let p = pad(indent + 4);
    let mut out = format!("{}<\n", &head[..open]);
    for a in args {
        out.push_str(&format!("{p}{a},\n"));
    }
    out.push_str(&pad(indent));
    out.push('>');
    Some(out)
}

fn stmt(s: &Stmt, indent: usize) -> String {
    let p = pad(indent);
    let label = |l: &Option<String>| l.as_ref().map(|l| format!("{l}: ")).unwrap_or_default();
    let jump = |kw: &str, l: &Option<String>| match l {
        Some(l) => format!("{p}{kw} {l};\n"),
        None => format!("{p}{kw};\n"),
    };
    match s {
        Stmt::Let {
            name,
            mutable,
            ty,
            value,
        } => {
            let m = if *mutable { "mut " } else { "" };
            let ty = ty.as_ref().map(|t| format!(": {t}")).unwrap_or_default();
            let head = format!("let {m}{name}{ty}");
            // A type too long for its line breaks between its outermost
            // type arguments, as rustfmt does: `let x: A<\n    B<C>,\n> = …`.
            if let (Some(v), Some(broken)) = (value, broken_type(&head, indent)) {
                let col = indent + 4;
                return format!("{p}{broken} = {};\n", rhs(v, indent, col))
                    .replacen(" = \n", " =\n", 1);
            }
            match value {
                Some(v) => {
                    let col = indent + width(&head) + 3;
                    format!("{p}{head} = {};\n", rhs(v, indent, col)).replacen(" = \n", " =\n", 1)
                }
                None => format!("{p}{head};\n"),
            }
        }
        Stmt::Assign(place, value) => {
            let place = layout(place, indent, indent);
            let col = end_col(indent, &place) + 3;
            format!("{p}{place} = {};\n", rhs(value, indent, col)).replacen(" = \n", " =\n", 1)
        }
        Stmt::Expr(e) => format!("{p}{};\n", layout_t(e, indent, indent, 1)),
        Stmt::If { cond, then, els } => {
            // Borrowed, not cloned: [`memo`] knows expressions by address.
            let empty = Block::default();
            let els = els.as_ref().unwrap_or(&empty);
            if els.is_empty() {
                let cond = condition(cond, indent, indent + 3);
                let then = open_brace(&cond, indent, braced(then, indent));
                format!("{p}if {}{then}\n", cond.0)
            } else {
                format!("{p}{}\n", if_else(cond, then, els, indent, indent))
            }
        }
        Stmt::While {
            label: l,
            cond,
            body,
        } => {
            let head = format!("{}while ", label(l));
            let cond = condition(cond, indent, indent + width(&head));
            let body = open_brace(&cond, indent, braced(body, indent));
            format!("{p}{head}{}{body}\n", cond.0)
        }
        Stmt::Match { scrutinee, arms } => format!("{p}{}\n", match_arms(scrutinee, arms, indent)),
        Stmt::Loop { label: l, body } => {
            format!("{p}{}loop {}\n", label(l), braced(body, indent))
        }
        Stmt::Labeled { label: l, body } => format!("{p}{l}: {}\n", braced(body, indent)),
        Stmt::Break(l) => jump("break", l),
        Stmt::Continue(l) => jump("continue", l),
        Stmt::Return(None) => format!("{p}return;\n"),
        Stmt::Return(Some(v)) => format!("{p}return {};\n", layout_t(v, indent, indent + 7, 1)),
        Stmt::Static { name, ty, value } => {
            let head = format!("static {name}: {ty} = ");
            static_at(&head, value, indent)
        }
        Stmt::Block(b) => format!("{p}{}\n", braced(b, indent)),
        Stmt::TestsOnly(b) => format!("{p}#[cfg(test)]\n{p}{}\n", braced(b, indent)),
        Stmt::Item(item) => item_at(item, indent),
    }
}

/// `x = a;` as the value `a`, and `if c { …; x = a; } else { …; x = b;
/// }` as `if c { …; a } else { …; b }`, for `let x = …;`, as clippy's
/// `needless_late_init` wants: each branch ends by assigning `name`, or
/// in such an `if`, or diverges, as it stays. Taken from `stmts` where
/// they're just that one statement; else they stay as they are. Which
/// `name` that is the translator checks in its template
/// (`Translator::inits`).
pub fn if_value(stmts: &mut Vec<Stmt>, name: &str) -> Option<Expr> {
    let [stmt] = &stmts[..] else {
        return None;
    };
    if !assigns(stmt, name) {
        return None;
    }
    stmts.pop().map(value_of)
}

/// Whether `stmt` fits [`if_value`]. Only an `if` that doesn't end its
/// branch is checked for [`diverges`], so the work is linear.
fn assigns(stmt: &Stmt, name: &str) -> bool {
    match stmt {
        Stmt::Assign(Expr::Path(p), _) => p == name,
        Stmt::If {
            then,
            els: Some(els),
            ..
        } => [then, els].into_iter().all(|b| {
            b.tail.is_none()
                && match b.stmts.last() {
                    Some(last @ (Stmt::Assign(..) | Stmt::If { .. })) => assigns(last, name),
                    _ => diverges(&b.stmts),
                }
        }),
        _ => false,
    }
}

/// [`if_value`]'s value of a `stmt` that fits ([`assigns`]).
fn value_of(stmt: Stmt) -> Expr {
    let branch = |mut b: Block| {
        if let Some(Stmt::Assign(..) | Stmt::If { .. }) = b.stmts.last() {
            b.tail = b.stmts.pop().map(|last| Box::new(value_of(last)));
        }
        b
    };
    match stmt {
        Stmt::Assign(_, v) => v,
        Stmt::If {
            cond,
            then,
            els: Some(els),
        } => Expr::If(Box::new(cond), branch(then), branch(els)),
        _ => unreachable!("checked by `assigns`"),
    }
}

/// `if let Some(v) = e { v } else { return None; }` as `e?`, as clippy's
/// `question_mark` wants: both give `e`'s value or leave the function
/// with `None`. Anything else as it is.
pub fn question_mark(e: Expr) -> Expr {
    let Expr::If(cond, then, els) = &e else {
        return e;
    };
    // `let Some(y) = y`, as a pattern and a value, or as a path, as the
    // translator writes a local's narrowing.
    let (pattern, value) = match &**cond {
        Expr::Let(pattern, value) => (pattern.as_str(), (**value).clone()),
        Expr::Path(text) => {
            let Some((pattern, value)) =
                (text.strip_prefix("let ")).and_then(|t| t.split_once(" = "))
            else {
                return e;
            };
            if !value.chars().all(|c| c == '_' || c.is_alphanumeric()) {
                return e;
            }
            (pattern, Expr::path(value))
        }
        _ => return e,
    };
    let none = Expr::path("None");
    let bound = (pattern.strip_prefix("Some(")).and_then(|r| r.strip_suffix(')'));
    let gives_bound = bound.is_some_and(|b| *then == Block::of(Expr::path(b)));
    let returns_none = els.tail.is_none()
        && match els.stmts.as_slice() {
            [Stmt::Return(Some(v))] => *v == none,
            [Stmt::Expr(Expr::Return(Some(v)))] => **v == none,
            _ => false,
        };
    match gives_bound && returns_none {
        true => Expr::Try(Box::new(value)),
        false => e,
    }
}

/// Whether statements never finish normally: they end in a `return`,
/// a jump, or a `panic!()`, on every path.
pub fn diverges(stmts: &[Stmt]) -> bool {
    let block = |b: &Block| b.tail.is_none() && diverges(&b.stmts);
    match stmts.last() {
        Some(Stmt::Return(_) | Stmt::Break(_) | Stmt::Continue(_)) => true,
        Some(Stmt::Expr(Expr::Return(_))) => true,
        Some(Stmt::Expr(Expr::Macro(name, _))) => name == "panic",
        Some(Stmt::If {
            then,
            els: Some(els),
            ..
        }) => block(then) && block(els),
        Some(Stmt::Block(b)) => block(b),
        Some(Stmt::Match { arms, .. }) => arms.iter().all(|(_, b)| block(b)),
        _ => false,
    }
}

/// `if let Ok(v) = e { v } else { … }`: a `Result`'s value, or `els`,
/// which jumps or fails; `None` if `e` doesn't fit on a line, which the
/// `let` needs.
pub fn if_ok(e: &Expr, els: Block) -> Option<Expr> {
    flat(e)?;
    Some(Expr::If(
        Box::new(Expr::Let("Ok(v)".into(), Box::new(e.clone()))),
        Block::of(Expr::path("v")),
        els,
    ))
}

/// What an error in a handler's body run in place does: break out of
/// the labeled block `label` to the fallback, for a `catch` after
/// setting its local, or, where the fallback is `panic()`, panic at
/// once, the error its cause ([`retarget_tries`]).
#[derive(Clone, Copy)]
pub enum Fail<'a> {
    Break(&'a str),
    /// The label, the `catch`'s local, and a name for the error until
    /// it's set, which no declaration has.
    Catch(&'a str, &'a str, &'a str),
    Panic,
}

/// `panic!("panic\ncaused by: …")`, `orelse panic()`'s panic, `cause`
/// the error's message in a format string (`{e}`): Rust's panics have
/// no cause, so the message says it, as C++'s and Lua's do.
pub fn panic_caused_by(cause: &str) -> Expr {
    Expr::Macro(
        "panic".into(),
        vec![Expr::Str(format!("panic\ncaused by: {cause}"))],
    )
}

/// Each `?` in `stmts`, outside their closures, as an error `fail`
/// says: a break out of the labeled block where it fails, `if let Ok(v)
/// = e { v } else { break 'orelse; }`, for an `orelse`'s body run in
/// place (a `catch`'s keeps the error first), or a panic,
/// `e.unwrap_or_else(|e| panic!(…))`. False if an `e` doesn't fit on a
/// line, which the `let` needs.
pub fn retarget_tries(stmts: &mut [Stmt], fail: Fail) -> bool {
    stmts.iter_mut().all(|s| retarget_stmt(s, fail))
}

fn retarget_stmt(s: &mut Stmt, fail: Fail) -> bool {
    match s {
        Stmt::Let { value, .. } => value.as_mut().is_none_or(|v| retarget_expr(v, fail)),
        Stmt::Assign(a, b) => retarget_expr(a, fail) && retarget_expr(b, fail),
        Stmt::Expr(e) => retarget_expr(e, fail),
        Stmt::Return(e) => e.as_mut().is_none_or(|e| retarget_expr(e, fail)),
        Stmt::If { cond, then, els } => {
            retarget_expr(cond, fail)
                && retarget_block(then, fail)
                && els.as_mut().is_none_or(|b| retarget_block(b, fail))
        }
        Stmt::While { cond, body, .. } => retarget_expr(cond, fail) && retarget_block(body, fail),
        Stmt::Match { scrutinee, arms } => {
            retarget_expr(scrutinee, fail) && arms.iter_mut().all(|(_, b)| retarget_block(b, fail))
        }
        Stmt::Loop { body, .. }
        | Stmt::Labeled { body, .. }
        | Stmt::Block(body)
        | Stmt::TestsOnly(body) => retarget_block(body, fail),
        Stmt::Static { value, .. } => retarget_expr(value, fail),
        Stmt::Break(_) | Stmt::Continue(_) | Stmt::Item(_) => true,
    }
}

fn retarget_block(b: &mut Block, fail: Fail) -> bool {
    retarget_tries(&mut b.stmts, fail) && b.tail.as_mut().is_none_or(|t| retarget_expr(t, fail))
}

fn retarget_expr(e: &mut Expr, fail: Fail) -> bool {
    match e {
        Expr::Try(x) => {
            if !retarget_expr(x, fail) {
                return false;
            }
            let made = match fail {
                Fail::Break(label) => {
                    let els = Block::new(vec![Stmt::Break(Some(label.to_string()))], None);
                    let Some(made) = if_ok(x, els) else {
                        return false;
                    };
                    made
                }
                // `Into::into`, as `?` converts it, which clippy's
                // `useless_conversion` leaves be where it's the same type.
                Fail::Catch(label, local, bound) => {
                    let caught = Stmt::Assign(
                        Expr::path(local),
                        Expr::path("Into::into").call(vec![Expr::path(bound)]),
                    );
                    let leave = Stmt::Break(Some(label.to_string()));
                    Expr::Match(
                        x.clone(),
                        vec![
                            ("Ok(v)".into(), Block::of(Expr::path("v"))),
                            (
                                format!("Err({bound})"),
                                Block::new(vec![caught, leave], None),
                            ),
                        ],
                    )
                }
                Fail::Panic => {
                    let panic = Expr::Closure(vec!["e".into()], Block::of(panic_caused_by("{e}")));
                    (**x).clone().method("unwrap_or_else", vec![panic])
                }
            };
            *e = made;
            true
        }
        Expr::Call(f, args) => {
            retarget_expr(f, fail) && args.iter_mut().all(|a| retarget_expr(a, fail))
        }
        Expr::Method(r, _, args) => {
            retarget_expr(r, fail) && args.iter_mut().all(|a| retarget_expr(a, fail))
        }
        Expr::Macro(_, args) => args.iter_mut().all(|a| retarget_expr(a, fail)),
        Expr::Bin(_, a, b) => retarget_expr(a, fail) && retarget_expr(b, fail),
        Expr::Unary(_, x) | Expr::Cast(x, _) | Expr::Field(x, _) => retarget_expr(x, fail),
        Expr::If(c, t, f) => {
            retarget_expr(c, fail) && retarget_block(t, fail) && retarget_block(f, fail)
        }
        Expr::Match(x, arms) => {
            retarget_expr(x, fail) && arms.iter_mut().all(|(_, b)| retarget_block(b, fail))
        }
        Expr::Block(b) => retarget_block(b, fail),
        Expr::Let(_, x) => retarget_expr(x, fail),
        Expr::Return(x) => x.as_mut().is_none_or(|x| retarget_expr(x, fail)),
        Expr::Struct(_, fields) => {
            (fields.iter_mut()).all(|(_, v)| v.as_mut().is_none_or(|v| retarget_expr(v, fail)))
        }
        // A closure's `?`s are its own.
        Expr::Closure(..) | Expr::Move(_) => true,
        Expr::Path(_) | Expr::Lit(_) | Expr::Str(_) => true,
    }
}

/// Whether statements leave early, outside their closures: by a `?` or a
/// `return`. A closure called in place for them (`(|| { …; Ok(()) })()`)
/// can't fail without either.
pub fn leave_early(stmts: &[Stmt]) -> bool {
    stmts.iter().any(stmt_leaves)
}

fn stmt_leaves(s: &Stmt) -> bool {
    match s {
        Stmt::Let { value, .. } => value.as_ref().is_some_and(expr_leaves),
        Stmt::Assign(a, b) => expr_leaves(a) || expr_leaves(b),
        Stmt::Expr(e) | Stmt::Static { value: e, .. } => expr_leaves(e),
        Stmt::Return(_) => true,
        Stmt::If { cond, then, els } => {
            expr_leaves(cond) || block_leaves(then) || els.as_ref().is_some_and(block_leaves)
        }
        Stmt::While { cond, body, .. } => expr_leaves(cond) || block_leaves(body),
        Stmt::Match { scrutinee, arms } => {
            expr_leaves(scrutinee) || arms.iter().any(|(_, b)| block_leaves(b))
        }
        Stmt::Loop { body, .. }
        | Stmt::Labeled { body, .. }
        | Stmt::Block(body)
        | Stmt::TestsOnly(body) => block_leaves(body),
        Stmt::Break(_) | Stmt::Continue(_) | Stmt::Item(_) => false,
    }
}

fn block_leaves(b: &Block) -> bool {
    leave_early(&b.stmts) || b.tail.as_deref().is_some_and(expr_leaves)
}

fn expr_leaves(e: &Expr) -> bool {
    match e {
        Expr::Try(_) | Expr::Return(_) => true,
        Expr::Call(f, args) => expr_leaves(f) || args.iter().any(expr_leaves),
        Expr::Method(r, _, args) => expr_leaves(r) || args.iter().any(expr_leaves),
        Expr::Macro(_, args) => args.iter().any(expr_leaves),
        Expr::Bin(_, a, b) => expr_leaves(a) || expr_leaves(b),
        Expr::Unary(_, x) | Expr::Cast(x, _) | Expr::Field(x, _) => expr_leaves(x),
        Expr::If(c, t, f) => expr_leaves(c) || block_leaves(t) || block_leaves(f),
        Expr::Match(x, arms) => expr_leaves(x) || arms.iter().any(|(_, b)| block_leaves(b)),
        Expr::Block(b) => block_leaves(b),
        Expr::Let(_, x) => expr_leaves(x),
        Expr::Struct(_, fields) => {
            (fields.iter()).any(|(_, v)| v.as_ref().is_some_and(expr_leaves))
        }
        // A closure's `?`s and `return`s are its own.
        Expr::Closure(..) | Expr::Move(_) => false,
        _ => false,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn p(s: &str) -> Expr {
        Expr::path(s)
    }

    fn lit(s: &str) -> Expr {
        Expr::Lit(s.into())
    }

    fn move_closure(param: &str, body: Expr) -> Expr {
        let closure = Expr::Closure(vec![param.into()], Block::of(body));
        Expr::Move(Box::new(closure))
    }

    fn arc(e: Expr) -> Expr {
        p("Arc::new").call(vec![e])
    }

    /// A call whose callee is a chain, its lone argument a call of a
    /// closure: that call within `fn_call_width`, and the closure's
    /// header with room for what closes it, so after the `=`.
    #[test]
    fn called_chain_with_closure_call() {
        let callee = (p("stepper").call(vec![Expr::Str("z".into())])).method(
            "unwrap_or_else",
            vec![Expr::Closure(vec!["_".into()], Block::of(arc(p("once"))))],
        );
        let body = Expr::Block(Block::of(p("x").method("wrapping_add", vec![lit("1")])));
        let value = callee.call(vec![arc(move_closure("x: i32", body))]);
        let s = Stmt::Let {
            name: "called".into(),
            mutable: false,
            ty: None,
            value: Some(value),
        };
        assert_eq!(
            stmt(&s, 12),
            "            let called =
                stepper(\"z\").unwrap_or_else(|_| Arc::new(once))(Arc::new(move |x: i32| {
                    x.wrapping_add(1)
                }));
"
        );
    }

    /// `Ok` of a call of a closure that fits the line but not
    /// `fn_call_width`: the closure's body in a block.
    #[test]
    fn ok_of_closure_call() {
        let ty = "f: Arc<dyn Fn(i32) -> i32 + Send + Sync>";
        let tail = arc(move_closure(ty, p("f").call(vec![lit("10")]))).ok();
        assert_eq!(
            block(&Block::of(tail), 4),
            "    Ok(Arc::new(move |f: Arc<dyn Fn(i32) -> i32 + Send + Sync>| {
        f(10)
    }))
"
        );
    }

    /// A lone call with `?` too wide for `fn_call_width` overflows, with
    /// no comma after its `?`.
    #[test]
    fn lone_try_call() {
        let get = p("temper_core::MappedTrait::get").call(vec![
            Expr::unary(Unary::Ref, p("r#match").method("groups", vec![])),
            arc(Expr::Str("intro".into()).method("to_string", vec![])),
        ]);
        let s = Stmt::Expr(p("check_group").call(vec![get.try_()]));
        assert_eq!(
            stmt(&s, 12),
            "            check_group(temper_core::MappedTrait::get(
                &r#match.groups(),
                Arc::new(\"intro\".to_string()),
            )?);
"
        );
        // A method call's `?` stays on the line where it fits.
        let cause = p("temper_core::with_cause").call(vec![
            p("Second::new").call(vec![]),
            p("e").method("clone", vec![]),
        ]);
        let mapped = (p("first").call(vec![lit("2")])).method(
            "map_err",
            vec![Expr::Closure(vec!["e".into()], Block::of(cause))],
        );
        assert_eq!(
            block(&Block::of(mapped.try_().ok()), 4),
            "    Ok(first(2).map_err(|e| temper_core::with_cause(Second::new(), e.clone()))?)\n"
        );
    }

    /// A tuple's field after a call takes a line of its own in a chain
    /// that's broken, and counts toward `chain_width` as rustfmt's other
    /// links do (found by trying rustfmt 1.85.0).
    #[test]
    fn breaks_before_tuple_fields() {
        let closure = Expr::Move(Box::new(Expr::Closure(
            vec!["item: Arc<String>".into()],
            Block::of(
                Expr::path("identity").call(vec![Expr::path("item").method("clone", vec![])]),
            ),
        )));
        let mapped = Expr::path("r#box")
            .method("mapped", vec![Expr::path("Arc::new").call(vec![closure])])
            .field("0");
        assert_eq!(
            layout(&mapped.clone().field("value"), 0, 0),
            "r#box\n    .mapped(Arc::new(move |item: Arc<String>| identity(item.clone())))\n    .0\n    .value"
        );
        assert_eq!(
            layout(&mapped, 0, 0),
            "r#box\n    .mapped(Arc::new(move |item: Arc<String>| identity(item.clone())))\n    .0"
        );
        let args = vec![Expr::path("argument_one"), Expr::path("argument_two_long")];
        let fits = Expr::path("abcdef")
            .method("method_name_long", args.clone())
            .field("0");
        assert_eq!(
            layout(&fits, 8, 8),
            "abcdef.method_name_long(argument_one, argument_two_long).0"
        );
        let args = vec![
            Expr::path("argument_one"),
            Expr::path("argument_two_long_xyz"),
        ];
        let wide = Expr::path("abcdef")
            .method("method_name_long", args)
            .field("0");
        assert_eq!(
            layout(&wide, 8, 8),
            "abcdef\n            .method_name_long(argument_one, argument_two_long_xyz)\n            .0"
        );
    }

    /// A `@fun` interface's alias, in each of rustfmt's layouts of it:
    /// on one line; after the `=`; in `Arc<` with its function type on a
    /// line; with its bounds on lines of their own too; and with its
    /// parameters on lines of their own too. `tests/layout/fun-aliases.rs`
    /// is rustfmt 1.85.0's layout of them.
    #[test]
    fn lays_out_fun_aliases() {
        let nested = "Arc<dyn Fn(Arc<String>, i32) -> temper_core::Result<Option<Arc<String>>> + Send + Sync>";
        let alias = |vis, name: &str, generics: &str, params: Vec<&str>, result: Option<&str>| {
            Item::TypeAlias {
                doc: Vec::new(),
                vis,
                name: name.into(),
                generics: generics.into(),
                ty: FnType {
                    params: params.into_iter().map(String::from).collect(),
                    result: result.map(String::from),
                },
            }
        };
        let mut items = Vec::new();
        for n in 12..20 {
            items.push(alias(
                "pub",
                &format!("W{n}"),
                "",
                vec!["i32"; n],
                Some("i32"),
            ));
        }
        for n in 12..20 {
            items.push(alias("pub", &format!("V{n}"), "", vec!["i32"; n], None));
        }
        let lists = vec![
            "Arc<Vec<TIn>>",
            "Arc<Vec<TOut>>",
            "Arc<Vec<TIn>>",
            "Arc<Vec<TOut>>",
        ];
        let params = [lists, vec!["Option<Arc<String>>"]].concat();
        items.push(alias(
            "pub",
            "G",
            "<TIn, TOut>",
            params,
            Some("Arc<Vec<TOut>>"),
        ));
        let params = vec!["Arc<String>", "temper_core::List<Arc<String>>", nested];
        items.push(alias(
            "pub",
            "Handler",
            "",
            params,
            Some("temper_core::Result<()>"),
        ));
        let params = vec!["T", "Arc<temper_core::Map<Arc<String>, T>>", "i32"];
        let result = Some("temper_core::Result<Option<T>>");
        items.push(alias("pub", "Visit", "<T>", params, result));
        items.push(alias("pub(crate)", "Deep", "", vec![nested, nested], None));
        items.push(alias("", "Short", "", vec![], None));
        let text: String = items.iter().map(|item| item_at(item, 0)).collect();
        assert_eq!(text, include_str!("../tests/layout/fun-aliases.rs"));
    }

    /// What rustc or clippy reject in a literal, escaped.
    #[test]
    fn quotes_what_rust_rejects() {
        assert_eq!(quote("a\"b\\"), "\"a\\\"b\\\\\"");
        assert_eq!(quote("look\u{202e}out"), "\"look\\u{202e}out\"");
        assert_eq!(quote("\u{2066}x\u{2069}"), "\"\\u{2066}x\\u{2069}\"");
        assert_eq!(quote("a\u{200b}"), "\"a\\u{200b}\"");
        assert_eq!(quote("é"), "\"é\"");
    }
}
