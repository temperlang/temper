use std::sync::{Arc, OnceLock};
use temper_core::ToArcString;

pub(crate) fn init() -> temper_core::Result<()> {
    static INIT_ONCE: OnceLock<temper_core::Result<()>> = OnceLock::new();
    INIT_ONCE
        .get_or_init(|| {
            let sum = Add::new(
                Expr::new(Num::new(1)),
                Expr::new(Add::new(Expr::new(Str::new("two")), Expr::new(Num::new(3)))),
            );
            println!("{}", show(Expr::new(sum.clone())));
            println!(
                "{} {}",
                lit_kind(Lit::new(Num::new(4))),
                lit_kind(Lit::new(Str::new("x")))
            );
            println!(
                "{} {}",
                kind_of(Expr::new(Num::new(5))),
                kind_of(Expr::new(sum.clone()))
            );
            let tree: Fork<i32> = Fork::new(
                Tree::new(Leaf::new(1)),
                Tree::new(Fork::new(Tree::new(Pin::new(2)), Tree::new(Leaf::new(3)))),
            );
            println!("leaves {}", leaves(Tree::new(tree.clone())));
            let mut text = Arc::new(String::new());
            {
                let list: temper_core::List<Token> = tokens();
                let length = temper_core::ListedTrait::len(&list);
                let mut i: i32 = 0;
                while i < length {
                    let t = temper_core::ListedTrait::get(&list, i);
                    i = i.wrapping_add(1);
                    text = Arc::new(format!("{text}{}", t.text()));
                }
            }
            println!("tokens '{text}'");
            let mut names = Arc::new(String::new());
            {
                let list2: temper_core::List<Color> = colors().0.colors.clone();
                let length2 = temper_core::ListedTrait::len(&list2);
                let mut i2: i32 = 0;
                while i2 < length2 {
                    let c = temper_core::ListedTrait::get(&list2, i2);
                    i2 = i2.wrapping_add(1);
                    names = Arc::new(format!("{names} {}", c.name()));
                }
            }
            println!("colors{names}");
            Ok(())
        })
        .clone()
}

#[derive(Clone)]
pub enum ExprEnum {
    Lit(Lit),
    Add(Add),
}

pub trait ExprTrait: temper_core::AsAnyValue + temper_core::AnyValueTrait + Send + Sync {
    fn as_enum(&self) -> ExprEnum;

    fn clone_boxed(&self) -> Expr;
}

#[derive(Clone)]
pub struct Expr(Arc<dyn ExprTrait>);

impl Expr {
    pub fn new(selfish: impl ExprTrait + 'static) -> Expr {
        Expr(Arc::new(selfish))
    }
}

impl ExprTrait for Expr {
    fn as_enum(&self) -> ExprEnum {
        ExprTrait::as_enum(&*self.0)
    }

    fn clone_boxed(&self) -> Expr {
        ExprTrait::clone_boxed(&*self.0)
    }
}

temper_core::impl_any_value_trait_for_interface!(Expr);

impl std::ops::Deref for Expr {
    type Target = dyn ExprTrait;

    fn deref(&self) -> &Self::Target {
        &*self.0
    }
}

#[derive(Clone)]
pub enum LitEnum {
    Num(Num),
    Str(Str),
}

pub trait LitTrait:
    temper_core::AsAnyValue + temper_core::AnyValueTrait + Send + Sync + ExprTrait
{
    fn as_enum(&self) -> LitEnum;

    fn clone_boxed(&self) -> Lit;

    fn text(&self) -> Arc<String>;
}

#[derive(Clone)]
pub struct Lit(Arc<dyn LitTrait>);

impl Lit {
    pub fn new(selfish: impl LitTrait + 'static) -> Lit {
        Lit(Arc::new(selfish))
    }
}

impl LitTrait for Lit {
    fn as_enum(&self) -> LitEnum {
        LitTrait::as_enum(&*self.0)
    }

    fn clone_boxed(&self) -> Lit {
        LitTrait::clone_boxed(&*self.0)
    }

    fn text(&self) -> Arc<String> {
        LitTrait::text(&*self.0)
    }
}

impl ExprTrait for Lit {
    fn as_enum(&self) -> ExprEnum {
        ExprTrait::as_enum(&*self.0)
    }

    fn clone_boxed(&self) -> Expr {
        ExprTrait::clone_boxed(&*self.0)
    }
}

temper_core::impl_any_value_trait_for_interface!(Lit);

impl std::ops::Deref for Lit {
    type Target = dyn LitTrait;

    fn deref(&self) -> &Self::Target {
        &*self.0
    }
}

struct NumStruct {
    value: i32,
}

#[derive(Clone)]
pub struct Num(Arc<NumStruct>);

impl Num {
    pub fn new(value: i32) -> Num {
        Num(Arc::new(NumStruct { value }))
    }

    pub fn text(&self) -> Arc<String> {
        Arc::new(self.0.value.to_string())
    }

    pub fn value(&self) -> i32 {
        self.0.value
    }
}

impl LitTrait for Num {
    fn as_enum(&self) -> LitEnum {
        LitEnum::Num(self.clone())
    }

    fn clone_boxed(&self) -> Lit {
        Lit::new(self.clone())
    }

    fn text(&self) -> Arc<String> {
        self.text()
    }
}

impl ExprTrait for Num {
    fn as_enum(&self) -> ExprEnum {
        ExprEnum::Lit(Lit::new(self.clone()))
    }

    fn clone_boxed(&self) -> Expr {
        Expr::new(self.clone())
    }
}

temper_core::impl_any_value_trait!(Num, [Lit, Expr]);

struct StrStruct {
    value: Arc<String>,
}

#[derive(Clone)]
pub struct Str(Arc<StrStruct>);

impl Str {
    pub fn new(value: impl ToArcString) -> Str {
        let value = value.to_arc_string();
        Str(Arc::new(StrStruct { value }))
    }

    pub fn text(&self) -> Arc<String> {
        Arc::new(format!("'{}'", self.0.value))
    }

    pub fn value(&self) -> Arc<String> {
        self.0.value.clone()
    }
}

impl LitTrait for Str {
    fn as_enum(&self) -> LitEnum {
        LitEnum::Str(self.clone())
    }

    fn clone_boxed(&self) -> Lit {
        Lit::new(self.clone())
    }

    fn text(&self) -> Arc<String> {
        self.text()
    }
}

impl ExprTrait for Str {
    fn as_enum(&self) -> ExprEnum {
        ExprEnum::Lit(Lit::new(self.clone()))
    }

    fn clone_boxed(&self) -> Expr {
        Expr::new(self.clone())
    }
}

temper_core::impl_any_value_trait!(Str, [Lit, Expr]);

struct AddStruct {
    left: Expr,
    right: Expr,
}

#[derive(Clone)]
pub struct Add(Arc<AddStruct>);

impl Add {
    pub fn new(left: Expr, right: Expr) -> Add {
        Add(Arc::new(AddStruct { left, right }))
    }

    pub fn left(&self) -> Expr {
        self.0.left.clone()
    }

    pub fn right(&self) -> Expr {
        self.0.right.clone()
    }
}

impl ExprTrait for Add {
    fn as_enum(&self) -> ExprEnum {
        ExprEnum::Add(self.clone())
    }

    fn clone_boxed(&self) -> Expr {
        Expr::new(self.clone())
    }
}

temper_core::impl_any_value_trait!(Add, [Expr]);

pub fn show(e: Expr) -> Arc<String> {
    let shown = if temper_core::is::<Lit>(e.clone()) {
        temper_core::cast::<Lit>(e.clone()).unwrap().text()
    } else if temper_core::is::<Add>(e.clone()) {
        Arc::new(format!(
            "({} + {})",
            show(temper_core::cast::<Add>(e.clone()).unwrap().0.left.clone()),
            show(temper_core::cast::<Add>(e.clone()).unwrap().0.right.clone())
        ))
    } else {
        panic!()
    };
    shown.clone()
}

pub fn lit_kind(lit: Lit) -> Arc<String> {
    let kind = if temper_core::is::<Num>(lit.clone()) {
        Arc::new("num".to_string())
    } else if temper_core::is::<Str>(lit.clone()) {
        Arc::new("str".to_string())
    } else {
        panic!()
    };
    kind.clone()
}

#[derive(Clone)]
pub enum TreeEnum<T: Clone + Send + Sync + 'static> {
    Leaf(Leaf<T>),
    Fork(Fork<T>),
    Pin(Pin),
}

pub trait TreeTrait<T: Clone + Send + Sync + 'static>:
    temper_core::AsAnyValue + temper_core::AnyValueTrait + Send + Sync
{
    fn as_enum(&self) -> TreeEnum<T>;

    fn clone_boxed(&self) -> Tree<T>;
}

#[derive(Clone)]
pub struct Tree<T: Clone + Send + Sync + 'static>(Arc<dyn TreeTrait<T>>);

impl<T: Clone + Send + Sync + 'static> Tree<T> {
    pub fn new(selfish: impl TreeTrait<T> + 'static) -> Tree<T> {
        Tree(Arc::new(selfish))
    }
}

impl<T: Clone + Send + Sync + 'static> TreeTrait<T> for Tree<T> {
    fn as_enum(&self) -> TreeEnum<T> {
        TreeTrait::as_enum(&*self.0)
    }

    fn clone_boxed(&self) -> Tree<T> {
        TreeTrait::clone_boxed(&*self.0)
    }
}

temper_core::impl_any_value_trait_for_interface!(Tree<T>);

impl<T: Clone + Send + Sync + 'static> std::ops::Deref for Tree<T> {
    type Target = dyn TreeTrait<T>;

    fn deref(&self) -> &Self::Target {
        &*self.0
    }
}

struct LeafStruct<T: Clone + Send + Sync + 'static> {
    value: T,
}

#[derive(Clone)]
pub struct Leaf<T: Clone + Send + Sync + 'static>(Arc<LeafStruct<T>>);

impl<T: Clone + Send + Sync + 'static> Leaf<T> {
    pub fn new(value: T) -> Leaf<T> {
        Leaf(Arc::new(LeafStruct { value }))
    }

    pub fn value(&self) -> T {
        self.0.value.clone()
    }
}

impl<T: Clone + Send + Sync + 'static> TreeTrait<T> for Leaf<T> {
    fn as_enum(&self) -> TreeEnum<T> {
        TreeEnum::Leaf(self.clone())
    }

    fn clone_boxed(&self) -> Tree<T> {
        Tree::new(self.clone())
    }
}

temper_core::impl_any_value_trait!(Leaf<T>, [Tree<T>]);

struct ForkStruct<T: Clone + Send + Sync + 'static> {
    left: Tree<T>,
    right: Tree<T>,
}

#[derive(Clone)]
pub struct Fork<T: Clone + Send + Sync + 'static>(Arc<ForkStruct<T>>);

impl<T: Clone + Send + Sync + 'static> Fork<T> {
    pub fn new(left: Tree<T>, right: Tree<T>) -> Fork<T> {
        Fork(Arc::new(ForkStruct { left, right }))
    }

    pub fn left(&self) -> Tree<T> {
        self.0.left.clone()
    }

    pub fn right(&self) -> Tree<T> {
        self.0.right.clone()
    }
}

impl<T: Clone + Send + Sync + 'static> TreeTrait<T> for Fork<T> {
    fn as_enum(&self) -> TreeEnum<T> {
        TreeEnum::Fork(self.clone())
    }

    fn clone_boxed(&self) -> Tree<T> {
        Tree::new(self.clone())
    }
}

temper_core::impl_any_value_trait!(Fork<T>, [Tree<T>]);

struct PinStruct {
    at: i32,
}

#[derive(Clone)]
pub struct Pin(Arc<PinStruct>);

impl Pin {
    pub fn new(at: i32) -> Pin {
        Pin(Arc::new(PinStruct { at }))
    }

    pub fn at(&self) -> i32 {
        self.0.at
    }
}

impl TreeTrait<i32> for Pin {
    fn as_enum(&self) -> TreeEnum<i32> {
        TreeEnum::Pin(self.clone())
    }

    fn clone_boxed(&self) -> Tree<i32> {
        Tree::new(self.clone())
    }
}

temper_core::impl_any_value_trait!(Pin, [Tree<i32>]);

pub fn leaves<T: Clone + Send + Sync + 'static>(tree: Tree<T>) -> i32 {
    if temper_core::is::<Leaf<T>>(tree.clone()) {
        1
    } else if temper_core::is::<Fork<T>>(tree.clone()) {
        leaves(
            temper_core::cast::<Fork<T>>(tree.clone())
                .unwrap()
                .0
                .left
                .clone(),
        )
        .wrapping_add(leaves(
            temper_core::cast::<Fork<T>>(tree.clone())
                .unwrap()
                .0
                .right
                .clone(),
        ))
    } else {
        0
    }
}

pub trait TokenTrait: temper_core::AsAnyValue + temper_core::AnyValueTrait + Send + Sync {
    fn clone_boxed(&self) -> Token;

    fn text(&self) -> Arc<String>;
}

#[derive(Clone)]
pub struct Token(Arc<dyn TokenTrait>);

impl Token {
    pub fn new(selfish: impl TokenTrait + 'static) -> Token {
        Token(Arc::new(selfish))
    }
}

impl TokenTrait for Token {
    fn clone_boxed(&self) -> Token {
        TokenTrait::clone_boxed(&*self.0)
    }

    fn text(&self) -> Arc<String> {
        TokenTrait::text(&*self.0)
    }
}

temper_core::impl_any_value_trait_for_interface!(Token);

impl std::ops::Deref for Token {
    type Target = dyn TokenTrait;

    fn deref(&self) -> &Self::Target {
        &*self.0
    }
}

struct WordStruct {
    text: Arc<String>,
}

#[derive(Clone)]
pub struct Word(Arc<WordStruct>);

impl Word {
    pub fn new(text: impl ToArcString) -> Word {
        let text = text.to_arc_string();
        Word(Arc::new(WordStruct { text }))
    }

    pub fn text(&self) -> Arc<String> {
        self.0.text.clone()
    }
}

impl TokenTrait for Word {
    fn clone_boxed(&self) -> Token {
        Token::new(self.clone())
    }

    fn text(&self) -> Arc<String> {
        self.text()
    }
}

temper_core::impl_any_value_trait!(Word, [Token]);

struct SpaceStruct {}

#[derive(Clone)]
pub(crate) struct Space(Arc<SpaceStruct>);

impl Space {
    pub fn new() -> Space {
        Space(Arc::new(SpaceStruct {}))
    }

    pub fn text(&self) -> Arc<String> {
        Arc::new(" ".to_string())
    }
}

impl TokenTrait for Space {
    fn clone_boxed(&self) -> Token {
        Token::new(self.clone())
    }

    fn text(&self) -> Arc<String> {
        self.text()
    }
}

temper_core::impl_any_value_trait!(Space, [Token]);

pub fn tokens() -> temper_core::List<Token> {
    Arc::new(vec![
        Token::new(Word::new("a")),
        Token::new(Space::new()),
        Token::new(Word::new("b")),
    ])
}

#[derive(Clone)]
pub enum ColorEnum_ {
    Red(Red),
    Blue(Blue),
}

pub trait ColorTrait: temper_core::AsAnyValue + temper_core::AnyValueTrait + Send + Sync {
    fn as_enum(&self) -> ColorEnum_;

    fn clone_boxed(&self) -> Color;

    fn name(&self) -> Arc<String>;
}

#[derive(Clone)]
pub struct Color(Arc<dyn ColorTrait>);

impl Color {
    pub fn new(selfish: impl ColorTrait + 'static) -> Color {
        Color(Arc::new(selfish))
    }
}

impl ColorTrait for Color {
    fn as_enum(&self) -> ColorEnum_ {
        ColorTrait::as_enum(&*self.0)
    }

    fn clone_boxed(&self) -> Color {
        ColorTrait::clone_boxed(&*self.0)
    }

    fn name(&self) -> Arc<String> {
        ColorTrait::name(&*self.0)
    }
}

temper_core::impl_any_value_trait_for_interface!(Color);

impl std::ops::Deref for Color {
    type Target = dyn ColorTrait;

    fn deref(&self) -> &Self::Target {
        &*self.0
    }
}

struct RedStruct {}

#[derive(Clone)]
pub struct Red(Arc<RedStruct>);

impl Red {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Red {
        Red(Arc::new(RedStruct {}))
    }

    pub fn name(&self) -> Arc<String> {
        Arc::new("red".to_string())
    }
}

impl ColorTrait for Red {
    fn as_enum(&self) -> ColorEnum_ {
        ColorEnum_::Red(self.clone())
    }

    fn clone_boxed(&self) -> Color {
        Color::new(self.clone())
    }

    fn name(&self) -> Arc<String> {
        self.name()
    }
}

temper_core::impl_any_value_trait!(Red, [Color]);

struct BlueStruct {}

#[derive(Clone)]
pub struct Blue(Arc<BlueStruct>);

impl Blue {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Blue {
        Blue(Arc::new(BlueStruct {}))
    }

    pub fn name(&self) -> Arc<String> {
        Arc::new("blue".to_string())
    }
}

impl ColorTrait for Blue {
    fn as_enum(&self) -> ColorEnum_ {
        ColorEnum_::Blue(self.clone())
    }

    fn clone_boxed(&self) -> Color {
        Color::new(self.clone())
    }

    fn name(&self) -> Arc<String> {
        self.name()
    }
}

temper_core::impl_any_value_trait!(Blue, [Color]);

struct ColorEnumStruct {
    colors: temper_core::List<Color>,
}

#[derive(Clone)]
pub struct ColorEnum(Arc<ColorEnumStruct>);

impl ColorEnum {
    pub fn new(colors: impl temper_core::ToList<Color>) -> ColorEnum {
        let colors = colors.to_list();
        ColorEnum(Arc::new(ColorEnumStruct { colors }))
    }

    pub fn colors(&self) -> temper_core::List<Color> {
        self.0.colors.clone()
    }
}

temper_core::impl_any_value_trait!(ColorEnum, []);

pub fn colors() -> ColorEnum {
    ColorEnum::new(Arc::new(vec![
        Color::new(Red::new()),
        Color::new(Blue::new()),
    ]))
}

pub(crate) fn kind_of(e: Expr) -> Arc<String> {
    if temper_core::is::<Lit>(e.clone()) {
        Arc::new("lit".to_string())
    } else {
        Arc::new("other".to_string())
    }
}

pub mod builders {
    use super::*;

    #[derive(Clone)]
    pub struct AddBuilder {
        pub left: Expr,
        pub right: Expr,
    }

    impl AddBuilder {
        pub fn build(self) -> Add {
            Add::new(self.left, self.right)
        }
    }

    #[derive(Clone)]
    pub struct ForkBuilder<T: Clone + Send + Sync + 'static> {
        pub left: Tree<T>,
        pub right: Tree<T>,
    }

    impl<T: Clone + Send + Sync + 'static> ForkBuilder<T> {
        pub fn build(self) -> Fork<T> {
            Fork::new(self.left, self.right)
        }
    }
}
