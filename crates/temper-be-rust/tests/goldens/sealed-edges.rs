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
            println!(
                "tops {} {}",
                top_kind(Top::new(Both::new())),
                top_kind(Top::new(Side::new()))
            );
            println!(
                "hidden {} {}",
                temper_core::is::<Inner>(hidden()),
                temper_core::is::<Holder>(Opened::new())
            );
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
            println!("colors{names} {}", green().name());
            println!(
                "picked {} {}",
                First::new().as_enum_(),
                Second::new().as_enum_()
            );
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

#[derive(Clone)]
pub enum PairEnum<A: Clone + Send + Sync + 'static, B: Clone + Send + Sync + 'static> {
    Swap(Swap<B, A>),
    Keep(Keep<A, B>),
}

pub trait PairTrait<A: Clone + Send + Sync + 'static, B: Clone + Send + Sync + 'static>:
    temper_core::AsAnyValue + temper_core::AnyValueTrait + Send + Sync
{
    fn as_enum(&self) -> PairEnum<A, B>;

    fn clone_boxed(&self) -> Pair<A, B>;
}

#[derive(Clone)]
pub struct Pair<A: Clone + Send + Sync + 'static, B: Clone + Send + Sync + 'static>(
    Arc<dyn PairTrait<A, B>>,
);

impl<A: Clone + Send + Sync + 'static, B: Clone + Send + Sync + 'static> Pair<A, B> {
    pub fn new(selfish: impl PairTrait<A, B> + 'static) -> Pair<A, B> {
        Pair(Arc::new(selfish))
    }
}

impl<A: Clone + Send + Sync + 'static, B: Clone + Send + Sync + 'static> PairTrait<A, B>
    for Pair<A, B>
{
    fn as_enum(&self) -> PairEnum<A, B> {
        PairTrait::as_enum(&*self.0)
    }

    fn clone_boxed(&self) -> Pair<A, B> {
        PairTrait::clone_boxed(&*self.0)
    }
}

temper_core::impl_any_value_trait_for_interface!(Pair<A, B>);

impl<A: Clone + Send + Sync + 'static, B: Clone + Send + Sync + 'static> std::ops::Deref
    for Pair<A, B>
{
    type Target = dyn PairTrait<A, B>;

    fn deref(&self) -> &Self::Target {
        &*self.0
    }
}

struct SwapStruct<X: Clone + Send + Sync + 'static, Y: Clone + Send + Sync + 'static> {
    x: X,
    y: Y,
}

#[derive(Clone)]
pub struct Swap<X: Clone + Send + Sync + 'static, Y: Clone + Send + Sync + 'static>(
    Arc<SwapStruct<X, Y>>,
);

impl<X: Clone + Send + Sync + 'static, Y: Clone + Send + Sync + 'static> Swap<X, Y> {
    pub fn new(x: X, y: Y) -> Swap<X, Y> {
        Swap(Arc::new(SwapStruct { x, y }))
    }

    pub fn x(&self) -> X {
        self.0.x.clone()
    }

    pub fn y(&self) -> Y {
        self.0.y.clone()
    }
}

impl<X: Clone + Send + Sync + 'static, Y: Clone + Send + Sync + 'static> PairTrait<Y, X>
    for Swap<X, Y>
{
    fn as_enum(&self) -> PairEnum<Y, X> {
        PairEnum::Swap(self.clone())
    }

    fn clone_boxed(&self) -> Pair<Y, X> {
        Pair::new(self.clone())
    }
}

temper_core::impl_any_value_trait!(Swap<X, Y>, [Pair<Y, X>]);

struct KeepStruct<A: Clone + Send + Sync + 'static, B: Clone + Send + Sync + 'static> {
    a: A,
    b: B,
}

#[derive(Clone)]
pub struct Keep<A: Clone + Send + Sync + 'static, B: Clone + Send + Sync + 'static>(
    Arc<KeepStruct<A, B>>,
);

impl<A: Clone + Send + Sync + 'static, B: Clone + Send + Sync + 'static> Keep<A, B> {
    pub fn new(a: A, b: B) -> Keep<A, B> {
        Keep(Arc::new(KeepStruct { a, b }))
    }

    pub fn a(&self) -> A {
        self.0.a.clone()
    }

    pub fn b(&self) -> B {
        self.0.b.clone()
    }
}

impl<A: Clone + Send + Sync + 'static, B: Clone + Send + Sync + 'static> PairTrait<A, B>
    for Keep<A, B>
{
    fn as_enum(&self) -> PairEnum<A, B> {
        PairEnum::Keep(self.clone())
    }

    fn clone_boxed(&self) -> Pair<A, B> {
        Pair::new(self.clone())
    }
}

temper_core::impl_any_value_trait!(Keep<A, B>, [Pair<A, B>]);

pub fn swapped() -> Pair<Arc<String>, i32> {
    Pair::new(Swap::new(1, Arc::new("a".to_string())))
}

pub fn kept() -> Pair<Arc<String>, i32> {
    Pair::new(Keep::new(Arc::new("b".to_string()), 2))
}

#[derive(Clone)]
pub enum HoldsEnum<T: Clone + Send + Sync + 'static> {
    Ints(Ints),
    Held(Held<T>),
}

pub trait HoldsTrait<T: Clone + Send + Sync + 'static>:
    temper_core::AsAnyValue + temper_core::AnyValueTrait + Send + Sync
{
    fn as_enum(&self) -> HoldsEnum<T>;

    fn clone_boxed(&self) -> Holds<T>;
}

#[derive(Clone)]
pub struct Holds<T: Clone + Send + Sync + 'static>(Arc<dyn HoldsTrait<T>>);

impl<T: Clone + Send + Sync + 'static> Holds<T> {
    pub fn new(selfish: impl HoldsTrait<T> + 'static) -> Holds<T> {
        Holds(Arc::new(selfish))
    }
}

impl<T: Clone + Send + Sync + 'static> HoldsTrait<T> for Holds<T> {
    fn as_enum(&self) -> HoldsEnum<T> {
        HoldsTrait::as_enum(&*self.0)
    }

    fn clone_boxed(&self) -> Holds<T> {
        HoldsTrait::clone_boxed(&*self.0)
    }
}

temper_core::impl_any_value_trait_for_interface!(Holds<T>);

impl<T: Clone + Send + Sync + 'static> std::ops::Deref for Holds<T> {
    type Target = dyn HoldsTrait<T>;

    fn deref(&self) -> &Self::Target {
        &*self.0
    }
}

struct IntsStruct {
    ints: temper_core::List<i32>,
}

#[derive(Clone)]
pub struct Ints(Arc<IntsStruct>);

impl Ints {
    pub fn new(ints: impl temper_core::ToList<i32>) -> Ints {
        let ints = ints.to_list();
        Ints(Arc::new(IntsStruct { ints }))
    }

    pub fn ints(&self) -> temper_core::List<i32> {
        self.0.ints.clone()
    }
}

impl HoldsTrait<temper_core::List<i32>> for Ints {
    fn as_enum(&self) -> HoldsEnum<temper_core::List<i32>> {
        HoldsEnum::Ints(self.clone())
    }

    fn clone_boxed(&self) -> Holds<temper_core::List<i32>> {
        Holds::new(self.clone())
    }
}

temper_core::impl_any_value_trait!(Ints, [Holds<temper_core::List<i32>>]);

struct HeldStruct<T: Clone + Send + Sync + 'static> {
    held: T,
}

#[derive(Clone)]
pub struct Held<T: Clone + Send + Sync + 'static>(Arc<HeldStruct<T>>);

impl<T: Clone + Send + Sync + 'static> Held<T> {
    pub fn new(held: T) -> Held<T> {
        Held(Arc::new(HeldStruct { held }))
    }

    pub fn held(&self) -> T {
        self.0.held.clone()
    }
}

impl<T: Clone + Send + Sync + 'static> HoldsTrait<T> for Held<T> {
    fn as_enum(&self) -> HoldsEnum<T> {
        HoldsEnum::Held(self.clone())
    }

    fn clone_boxed(&self) -> Holds<T> {
        Holds::new(self.clone())
    }
}

temper_core::impl_any_value_trait!(Held<T>, [Holds<T>]);

pub fn ints() -> Holds<temper_core::List<i32>> {
    Holds::new(Ints::new(Arc::new(vec![1, 2])))
}

pub fn held() -> Holds<Arc<String>> {
    Holds::new(Held::new(Arc::new("c".to_string())))
}

pub trait NamedTrait: temper_core::AsAnyValue + temper_core::AnyValueTrait + Send + Sync {
    fn clone_boxed(&self) -> Named;

    fn name(&self) -> Arc<String>;
}

#[derive(Clone)]
pub struct Named(Arc<dyn NamedTrait>);

impl Named {
    pub fn new(selfish: impl NamedTrait + 'static) -> Named {
        Named(Arc::new(selfish))
    }
}

impl NamedTrait for Named {
    fn clone_boxed(&self) -> Named {
        NamedTrait::clone_boxed(&*self.0)
    }

    fn name(&self) -> Arc<String> {
        NamedTrait::name(&*self.0)
    }
}

temper_core::impl_any_value_trait_for_interface!(Named);

impl std::ops::Deref for Named {
    type Target = dyn NamedTrait;

    fn deref(&self) -> &Self::Target {
        &*self.0
    }
}

struct NickStruct {
    name: Arc<String>,
}

#[derive(Clone)]
pub struct Nick(Arc<NickStruct>);

impl Nick {
    pub fn new(name: impl ToArcString) -> Nick {
        let name = name.to_arc_string();
        Nick(Arc::new(NickStruct { name }))
    }

    pub fn name(&self) -> Arc<String> {
        self.0.name.clone()
    }
}

impl NamedTrait for Nick {
    fn clone_boxed(&self) -> Named {
        Named::new(self.clone())
    }

    fn name(&self) -> Arc<String> {
        self.name()
    }
}

temper_core::impl_any_value_trait!(Nick, [Named]);

pub trait UnusedTrait<T: Clone + Send + Sync + 'static>:
    temper_core::AsAnyValue + temper_core::AnyValueTrait + Send + Sync
{
    fn clone_boxed(&self) -> Unused<T>;
}

#[derive(Clone)]
pub struct Unused<T: Clone + Send + Sync + 'static>(Arc<dyn UnusedTrait<T>>);

impl<T: Clone + Send + Sync + 'static> Unused<T> {
    pub fn new(selfish: impl UnusedTrait<T> + 'static) -> Unused<T> {
        Unused(Arc::new(selfish))
    }
}

impl<T: Clone + Send + Sync + 'static> UnusedTrait<T> for Unused<T> {
    fn clone_boxed(&self) -> Unused<T> {
        UnusedTrait::clone_boxed(&*self.0)
    }
}

temper_core::impl_any_value_trait_for_interface!(Unused<T>);

impl<T: Clone + Send + Sync + 'static> std::ops::Deref for Unused<T> {
    type Target = dyn UnusedTrait<T>;

    fn deref(&self) -> &Self::Target {
        &*self.0
    }
}

struct UsedIntStruct {
    x: i32,
}

#[derive(Clone)]
pub struct UsedInt(Arc<UsedIntStruct>);

impl UsedInt {
    pub fn new(x: i32) -> UsedInt {
        UsedInt(Arc::new(UsedIntStruct { x }))
    }

    pub fn x(&self) -> i32 {
        self.0.x
    }
}

impl UnusedTrait<i32> for UsedInt {
    fn clone_boxed(&self) -> Unused<i32> {
        Unused::new(self.clone())
    }
}

temper_core::impl_any_value_trait!(UsedInt, [Unused<i32>]);

struct UsedStrStruct {
    x: i32,
}

#[derive(Clone)]
pub struct UsedStr(Arc<UsedStrStruct>);

impl UsedStr {
    pub fn new(x: i32) -> UsedStr {
        UsedStr(Arc::new(UsedStrStruct { x }))
    }

    pub fn x(&self) -> i32 {
        self.0.x
    }
}

impl UnusedTrait<Arc<String>> for UsedStr {
    fn clone_boxed(&self) -> Unused<Arc<String>> {
        Unused::new(self.clone())
    }
}

temper_core::impl_any_value_trait!(UsedStr, [Unused<Arc<String>>]);

pub fn used_int() -> Unused<i32> {
    Unused::new(UsedInt::new(1))
}

pub fn used_str() -> Unused<Arc<String>> {
    Unused::new(UsedStr::new(2))
}

pub trait LooseTrait<T: Clone + Send + Sync + 'static>:
    temper_core::AsAnyValue + temper_core::AnyValueTrait + Send + Sync
{
    fn clone_boxed(&self) -> Loose<T>;
}

#[derive(Clone)]
pub struct Loose<T: Clone + Send + Sync + 'static>(Arc<dyn LooseTrait<T>>);

impl<T: Clone + Send + Sync + 'static> Loose<T> {
    pub fn new(selfish: impl LooseTrait<T> + 'static) -> Loose<T> {
        Loose(Arc::new(selfish))
    }
}

impl<T: Clone + Send + Sync + 'static> LooseTrait<T> for Loose<T> {
    fn clone_boxed(&self) -> Loose<T> {
        LooseTrait::clone_boxed(&*self.0)
    }
}

temper_core::impl_any_value_trait_for_interface!(Loose<T>);

impl<T: Clone + Send + Sync + 'static> std::ops::Deref for Loose<T> {
    type Target = dyn LooseTrait<T>;

    fn deref(&self) -> &Self::Target {
        &*self.0
    }
}

struct PlainStruct<T: Clone + Send + Sync + 'static> {
    t: T,
}

#[derive(Clone)]
pub struct Plain<T: Clone + Send + Sync + 'static>(Arc<PlainStruct<T>>);

impl<T: Clone + Send + Sync + 'static> Plain<T> {
    pub fn new(t: T) -> Plain<T> {
        Plain(Arc::new(PlainStruct { t }))
    }

    pub fn t(&self) -> T {
        self.0.t.clone()
    }
}

impl<T: Clone + Send + Sync + 'static> LooseTrait<T> for Plain<T> {
    fn clone_boxed(&self) -> Loose<T> {
        Loose::new(self.clone())
    }
}

temper_core::impl_any_value_trait!(Plain<T>, [Loose<T>]);

struct TightStruct<T: NamedTrait + Clone + Send + Sync + 'static> {
    t: T,
}

#[derive(Clone)]
pub struct Tight<T: NamedTrait + Clone + Send + Sync + 'static>(Arc<TightStruct<T>>);

impl<T: NamedTrait + Clone + Send + Sync + 'static> Tight<T> {
    pub fn new(t: T) -> Tight<T> {
        Tight(Arc::new(TightStruct { t }))
    }

    pub fn t(&self) -> T {
        self.0.t.clone()
    }
}

impl<T: NamedTrait + Clone + Send + Sync + 'static> LooseTrait<T> for Tight<T> {
    fn clone_boxed(&self) -> Loose<T> {
        Loose::new(self.clone())
    }
}

temper_core::impl_any_value_trait!(Tight<T>, [Loose<T>] where T: NamedTrait);

pub fn plain<T: Clone + Send + Sync + 'static>(t: T) -> Loose<T> {
    Loose::new(Plain::new(t.clone()))
}

pub fn tight<T: NamedTrait + Clone + Send + Sync + 'static>(t: T) -> Loose<T> {
    Loose::new(Tight::new(t.clone()))
}

#[derive(Clone)]
pub enum BoundedEnum<T: NamedTrait + Clone + Send + Sync + 'static> {
    Same(Same<T>),
}

pub trait BoundedTrait<T: NamedTrait + Clone + Send + Sync + 'static>:
    temper_core::AsAnyValue + temper_core::AnyValueTrait + Send + Sync
{
    fn as_enum(&self) -> BoundedEnum<T>;

    fn clone_boxed(&self) -> Bounded<T>;
}

#[derive(Clone)]
pub struct Bounded<T: NamedTrait + Clone + Send + Sync + 'static>(Arc<dyn BoundedTrait<T>>);

impl<T: NamedTrait + Clone + Send + Sync + 'static> Bounded<T> {
    pub fn new(selfish: impl BoundedTrait<T> + 'static) -> Bounded<T> {
        Bounded(Arc::new(selfish))
    }
}

impl<T: NamedTrait + Clone + Send + Sync + 'static> BoundedTrait<T> for Bounded<T> {
    fn as_enum(&self) -> BoundedEnum<T> {
        BoundedTrait::as_enum(&*self.0)
    }

    fn clone_boxed(&self) -> Bounded<T> {
        BoundedTrait::clone_boxed(&*self.0)
    }
}

temper_core::impl_any_value_trait_for_interface!(Bounded<T> where T: NamedTrait);

impl<T: NamedTrait + Clone + Send + Sync + 'static> std::ops::Deref for Bounded<T> {
    type Target = dyn BoundedTrait<T>;

    fn deref(&self) -> &Self::Target {
        &*self.0
    }
}

struct SameStruct<T: NamedTrait + Clone + Send + Sync + 'static> {
    t: T,
}

#[derive(Clone)]
pub struct Same<T: NamedTrait + Clone + Send + Sync + 'static>(Arc<SameStruct<T>>);

impl<T: NamedTrait + Clone + Send + Sync + 'static> Same<T> {
    pub fn new(t: T) -> Same<T> {
        Same(Arc::new(SameStruct { t }))
    }

    pub fn t(&self) -> T {
        self.0.t.clone()
    }
}

impl<T: NamedTrait + Clone + Send + Sync + 'static> BoundedTrait<T> for Same<T> {
    fn as_enum(&self) -> BoundedEnum<T> {
        BoundedEnum::Same(self.clone())
    }

    fn clone_boxed(&self) -> Bounded<T> {
        Bounded::new(self.clone())
    }
}

temper_core::impl_any_value_trait!(Same<T>, [Bounded<T>] where T: NamedTrait);

pub fn same<T: NamedTrait + Clone + Send + Sync + 'static>(t: T) -> Bounded<T> {
    Bounded::new(Same::new(t.clone()))
}

pub trait RankedTrait<T: Clone + Send + Sync + 'static>:
    temper_core::AsAnyValue + temper_core::AnyValueTrait + Send + Sync
{
    fn clone_boxed(&self) -> Ranked<T>;

    fn rank(&self, other: T) -> i32;
}

#[derive(Clone)]
pub struct Ranked<T: Clone + Send + Sync + 'static>(Arc<dyn RankedTrait<T>>);

impl<T: Clone + Send + Sync + 'static> Ranked<T> {
    pub fn new(selfish: impl RankedTrait<T> + 'static) -> Ranked<T> {
        Ranked(Arc::new(selfish))
    }
}

impl<T: Clone + Send + Sync + 'static> RankedTrait<T> for Ranked<T> {
    fn clone_boxed(&self) -> Ranked<T> {
        RankedTrait::clone_boxed(&*self.0)
    }

    fn rank(&self, other: T) -> i32 {
        RankedTrait::rank(&*self.0, other)
    }
}

temper_core::impl_any_value_trait_for_interface!(Ranked<T>);

impl<T: Clone + Send + Sync + 'static> std::ops::Deref for Ranked<T> {
    type Target = dyn RankedTrait<T>;

    fn deref(&self) -> &Self::Target {
        &*self.0
    }
}

struct RankStruct {
    n: i32,
}

#[derive(Clone)]
pub struct Rank(Arc<RankStruct>);

impl Rank {
    pub fn new(n: i32) -> Rank {
        Rank(Arc::new(RankStruct { n }))
    }

    pub fn rank(&self, other: Rank) -> i32 {
        self.0.n.wrapping_sub(other.0.n)
    }

    pub fn n(&self) -> i32 {
        self.0.n
    }
}

impl RankedTrait<Rank> for Rank {
    fn clone_boxed(&self) -> Ranked<Rank> {
        Ranked::new(self.clone())
    }

    fn rank(&self, other: Rank) -> i32 {
        self.rank(other)
    }
}

temper_core::impl_any_value_trait!(Rank, [Ranked<Rank>]);

#[derive(Clone)]
pub enum RanksEnum<T: RankedTrait<T> + Clone + Send + Sync + 'static> {
    RankOf(RankOf<T>),
}

pub trait RanksTrait<T: RankedTrait<T> + Clone + Send + Sync + 'static>:
    temper_core::AsAnyValue + temper_core::AnyValueTrait + Send + Sync
{
    fn as_enum(&self) -> RanksEnum<T>;

    fn clone_boxed(&self) -> Ranks<T>;
}

#[derive(Clone)]
pub struct Ranks<T: RankedTrait<T> + Clone + Send + Sync + 'static>(Arc<dyn RanksTrait<T>>);

impl<T: RankedTrait<T> + Clone + Send + Sync + 'static> Ranks<T> {
    pub fn new(selfish: impl RanksTrait<T> + 'static) -> Ranks<T> {
        Ranks(Arc::new(selfish))
    }
}

impl<T: RankedTrait<T> + Clone + Send + Sync + 'static> RanksTrait<T> for Ranks<T> {
    fn as_enum(&self) -> RanksEnum<T> {
        RanksTrait::as_enum(&*self.0)
    }

    fn clone_boxed(&self) -> Ranks<T> {
        RanksTrait::clone_boxed(&*self.0)
    }
}

temper_core::impl_any_value_trait_for_interface!(Ranks<T> where T: RankedTrait<T>);

impl<T: RankedTrait<T> + Clone + Send + Sync + 'static> std::ops::Deref for Ranks<T> {
    type Target = dyn RanksTrait<T>;

    fn deref(&self) -> &Self::Target {
        &*self.0
    }
}

struct RankOfStruct<T: RankedTrait<T> + Clone + Send + Sync + 'static> {
    t: T,
}

#[derive(Clone)]
pub struct RankOf<T: RankedTrait<T> + Clone + Send + Sync + 'static>(Arc<RankOfStruct<T>>);

impl<T: RankedTrait<T> + Clone + Send + Sync + 'static> RankOf<T> {
    pub fn new(t: T) -> RankOf<T> {
        RankOf(Arc::new(RankOfStruct { t }))
    }

    pub fn t(&self) -> T {
        self.0.t.clone()
    }
}

impl<T: RankedTrait<T> + Clone + Send + Sync + 'static> RanksTrait<T> for RankOf<T> {
    fn as_enum(&self) -> RanksEnum<T> {
        RanksEnum::RankOf(self.clone())
    }

    fn clone_boxed(&self) -> Ranks<T> {
        Ranks::new(self.clone())
    }
}

temper_core::impl_any_value_trait!(RankOf<T>, [Ranks<T>] where T: RankedTrait<T>);

pub fn ranks<T: RankedTrait<T> + Clone + Send + Sync + 'static>(t: T) -> Ranks<T> {
    Ranks::new(RankOf::new(t.clone()))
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
pub enum OuterEnum {
    Inner(Inner),
    Beside(Beside),
}

pub trait OuterTrait: temper_core::AsAnyValue + temper_core::AnyValueTrait + Send + Sync {
    fn as_enum(&self) -> OuterEnum;

    fn clone_boxed(&self) -> Outer;
}

#[derive(Clone)]
pub struct Outer(Arc<dyn OuterTrait>);

impl Outer {
    pub fn new(selfish: impl OuterTrait + 'static) -> Outer {
        Outer(Arc::new(selfish))
    }
}

impl OuterTrait for Outer {
    fn as_enum(&self) -> OuterEnum {
        OuterTrait::as_enum(&*self.0)
    }

    fn clone_boxed(&self) -> Outer {
        OuterTrait::clone_boxed(&*self.0)
    }
}

temper_core::impl_any_value_trait_for_interface!(Outer);

impl std::ops::Deref for Outer {
    type Target = dyn OuterTrait;

    fn deref(&self) -> &Self::Target {
        &*self.0
    }
}

pub trait InnerTrait:
    temper_core::AsAnyValue + temper_core::AnyValueTrait + Send + Sync + OuterTrait
{
    fn clone_boxed(&self) -> Inner;
}

#[derive(Clone)]
pub struct Inner(Arc<dyn InnerTrait>);

impl Inner {
    pub fn new(selfish: impl InnerTrait + 'static) -> Inner {
        Inner(Arc::new(selfish))
    }
}

impl InnerTrait for Inner {
    fn clone_boxed(&self) -> Inner {
        InnerTrait::clone_boxed(&*self.0)
    }
}

impl OuterTrait for Inner {
    fn as_enum(&self) -> OuterEnum {
        OuterTrait::as_enum(&*self.0)
    }

    fn clone_boxed(&self) -> Outer {
        OuterTrait::clone_boxed(&*self.0)
    }
}

temper_core::impl_any_value_trait_for_interface!(Inner);

impl std::ops::Deref for Inner {
    type Target = dyn InnerTrait;

    fn deref(&self) -> &Self::Target {
        &*self.0
    }
}

struct ShownStruct {}

#[derive(Clone)]
pub struct Shown(Arc<ShownStruct>);

impl Shown {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Shown {
        Shown(Arc::new(ShownStruct {}))
    }
}

impl InnerTrait for Shown {
    fn clone_boxed(&self) -> Inner {
        Inner::new(self.clone())
    }
}

impl OuterTrait for Shown {
    fn as_enum(&self) -> OuterEnum {
        OuterEnum::Inner(Inner::new(self.clone()))
    }

    fn clone_boxed(&self) -> Outer {
        Outer::new(self.clone())
    }
}

temper_core::impl_any_value_trait!(Shown, [Inner, Outer]);

struct HiddenStruct {}

#[derive(Clone)]
pub(crate) struct Hidden(Arc<HiddenStruct>);

impl Hidden {
    pub fn new() -> Hidden {
        Hidden(Arc::new(HiddenStruct {}))
    }
}

impl InnerTrait for Hidden {
    fn clone_boxed(&self) -> Inner {
        Inner::new(self.clone())
    }
}

impl OuterTrait for Hidden {
    fn as_enum(&self) -> OuterEnum {
        OuterEnum::Inner(Inner::new(self.clone()))
    }

    fn clone_boxed(&self) -> Outer {
        Outer::new(self.clone())
    }
}

temper_core::impl_any_value_trait!(Hidden, [Inner, Outer]);

struct BesideStruct {}

#[derive(Clone)]
pub struct Beside(Arc<BesideStruct>);

impl Beside {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Beside {
        Beside(Arc::new(BesideStruct {}))
    }
}

impl OuterTrait for Beside {
    fn as_enum(&self) -> OuterEnum {
        OuterEnum::Beside(self.clone())
    }

    fn clone_boxed(&self) -> Outer {
        Outer::new(self.clone())
    }
}

temper_core::impl_any_value_trait!(Beside, [Outer]);

pub fn hidden() -> Outer {
    Outer::new(Hidden::new())
}

#[derive(Clone)]
pub enum TopEnum {
    Left(Left),
    Right(Right),
    Side(Side),
}

pub trait TopTrait: temper_core::AsAnyValue + temper_core::AnyValueTrait + Send + Sync {
    fn as_enum(&self) -> TopEnum;

    fn clone_boxed(&self) -> Top;
}

#[derive(Clone)]
pub struct Top(Arc<dyn TopTrait>);

impl Top {
    pub fn new(selfish: impl TopTrait + 'static) -> Top {
        Top(Arc::new(selfish))
    }
}

impl TopTrait for Top {
    fn as_enum(&self) -> TopEnum {
        TopTrait::as_enum(&*self.0)
    }

    fn clone_boxed(&self) -> Top {
        TopTrait::clone_boxed(&*self.0)
    }
}

temper_core::impl_any_value_trait_for_interface!(Top);

impl std::ops::Deref for Top {
    type Target = dyn TopTrait;

    fn deref(&self) -> &Self::Target {
        &*self.0
    }
}

#[derive(Clone)]
pub enum LeftEnum {
    Both(Both),
}

pub trait LeftTrait:
    temper_core::AsAnyValue + temper_core::AnyValueTrait + Send + Sync + TopTrait
{
    fn as_enum(&self) -> LeftEnum;

    fn clone_boxed(&self) -> Left;
}

#[derive(Clone)]
pub struct Left(Arc<dyn LeftTrait>);

impl Left {
    pub fn new(selfish: impl LeftTrait + 'static) -> Left {
        Left(Arc::new(selfish))
    }
}

impl LeftTrait for Left {
    fn as_enum(&self) -> LeftEnum {
        LeftTrait::as_enum(&*self.0)
    }

    fn clone_boxed(&self) -> Left {
        LeftTrait::clone_boxed(&*self.0)
    }
}

impl TopTrait for Left {
    fn as_enum(&self) -> TopEnum {
        TopTrait::as_enum(&*self.0)
    }

    fn clone_boxed(&self) -> Top {
        TopTrait::clone_boxed(&*self.0)
    }
}

temper_core::impl_any_value_trait_for_interface!(Left);

impl std::ops::Deref for Left {
    type Target = dyn LeftTrait;

    fn deref(&self) -> &Self::Target {
        &*self.0
    }
}

#[derive(Clone)]
pub enum RightEnum {
    Both(Both),
    Side(Side),
}

pub trait RightTrait:
    temper_core::AsAnyValue + temper_core::AnyValueTrait + Send + Sync + TopTrait
{
    fn as_enum(&self) -> RightEnum;

    fn clone_boxed(&self) -> Right;
}

#[derive(Clone)]
pub struct Right(Arc<dyn RightTrait>);

impl Right {
    pub fn new(selfish: impl RightTrait + 'static) -> Right {
        Right(Arc::new(selfish))
    }
}

impl RightTrait for Right {
    fn as_enum(&self) -> RightEnum {
        RightTrait::as_enum(&*self.0)
    }

    fn clone_boxed(&self) -> Right {
        RightTrait::clone_boxed(&*self.0)
    }
}

impl TopTrait for Right {
    fn as_enum(&self) -> TopEnum {
        TopTrait::as_enum(&*self.0)
    }

    fn clone_boxed(&self) -> Top {
        TopTrait::clone_boxed(&*self.0)
    }
}

temper_core::impl_any_value_trait_for_interface!(Right);

impl std::ops::Deref for Right {
    type Target = dyn RightTrait;

    fn deref(&self) -> &Self::Target {
        &*self.0
    }
}

struct BothStruct {}

#[derive(Clone)]
pub struct Both(Arc<BothStruct>);

impl Both {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Both {
        Both(Arc::new(BothStruct {}))
    }
}

impl LeftTrait for Both {
    fn as_enum(&self) -> LeftEnum {
        LeftEnum::Both(self.clone())
    }

    fn clone_boxed(&self) -> Left {
        Left::new(self.clone())
    }
}

impl RightTrait for Both {
    fn as_enum(&self) -> RightEnum {
        RightEnum::Both(self.clone())
    }

    fn clone_boxed(&self) -> Right {
        Right::new(self.clone())
    }
}

impl TopTrait for Both {
    fn as_enum(&self) -> TopEnum {
        TopEnum::Left(Left::new(self.clone()))
    }

    fn clone_boxed(&self) -> Top {
        Top::new(self.clone())
    }
}

temper_core::impl_any_value_trait!(Both, [Left, Right, Top]);

struct SideStruct {}

#[derive(Clone)]
pub struct Side(Arc<SideStruct>);

impl Side {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Side {
        Side(Arc::new(SideStruct {}))
    }
}

impl TopTrait for Side {
    fn as_enum(&self) -> TopEnum {
        TopEnum::Side(self.clone())
    }

    fn clone_boxed(&self) -> Top {
        Top::new(self.clone())
    }
}

impl RightTrait for Side {
    fn as_enum(&self) -> RightEnum {
        RightEnum::Side(self.clone())
    }

    fn clone_boxed(&self) -> Right {
        Right::new(self.clone())
    }
}

temper_core::impl_any_value_trait!(Side, [Top, Right]);

pub fn top_kind(t: Top) -> Arc<String> {
    let kind = if temper_core::is::<Side>(t.clone()) {
        Arc::new("side".to_string())
    } else if temper_core::is::<Left>(t.clone()) {
        Arc::new("left".to_string())
    } else if temper_core::is::<Right>(t.clone()) {
        Arc::new("right".to_string())
    } else {
        panic!()
    };
    kind.clone()
}

#[derive(Clone)]
pub enum HolderEnum {
    Open(Open),
    Closed(Closed),
}

pub trait HolderTrait: temper_core::AsAnyValue + temper_core::AnyValueTrait + Send + Sync {
    fn as_enum(&self) -> HolderEnum;

    fn clone_boxed(&self) -> Holder;
}

#[derive(Clone)]
pub struct Holder(Arc<dyn HolderTrait>);

impl Holder {
    pub fn new(selfish: impl HolderTrait + 'static) -> Holder {
        Holder(Arc::new(selfish))
    }
}

impl HolderTrait for Holder {
    fn as_enum(&self) -> HolderEnum {
        HolderTrait::as_enum(&*self.0)
    }

    fn clone_boxed(&self) -> Holder {
        HolderTrait::clone_boxed(&*self.0)
    }
}

temper_core::impl_any_value_trait_for_interface!(Holder);

impl std::ops::Deref for Holder {
    type Target = dyn HolderTrait;

    fn deref(&self) -> &Self::Target {
        &*self.0
    }
}

pub trait OpenTrait:
    temper_core::AsAnyValue + temper_core::AnyValueTrait + Send + Sync + HolderTrait
{
    fn clone_boxed(&self) -> Open;
}

#[derive(Clone)]
pub struct Open(Arc<dyn OpenTrait>);

impl Open {
    pub fn new(selfish: impl OpenTrait + 'static) -> Open {
        Open(Arc::new(selfish))
    }
}

impl OpenTrait for Open {
    fn clone_boxed(&self) -> Open {
        OpenTrait::clone_boxed(&*self.0)
    }
}

impl HolderTrait for Open {
    fn as_enum(&self) -> HolderEnum {
        HolderTrait::as_enum(&*self.0)
    }

    fn clone_boxed(&self) -> Holder {
        HolderTrait::clone_boxed(&*self.0)
    }
}

temper_core::impl_any_value_trait_for_interface!(Open);

impl std::ops::Deref for Open {
    type Target = dyn OpenTrait;

    fn deref(&self) -> &Self::Target {
        &*self.0
    }
}

struct OpenedStruct {}

#[derive(Clone)]
pub struct Opened(Arc<OpenedStruct>);

impl Opened {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Opened {
        Opened(Arc::new(OpenedStruct {}))
    }
}

impl OpenTrait for Opened {
    fn clone_boxed(&self) -> Open {
        Open::new(self.clone())
    }
}

impl HolderTrait for Opened {
    fn as_enum(&self) -> HolderEnum {
        HolderEnum::Open(Open::new(self.clone()))
    }

    fn clone_boxed(&self) -> Holder {
        Holder::new(self.clone())
    }
}

temper_core::impl_any_value_trait!(Opened, [Open, Holder]);

struct ClosedStruct {}

#[derive(Clone)]
pub struct Closed(Arc<ClosedStruct>);

impl Closed {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Closed {
        Closed(Arc::new(ClosedStruct {}))
    }
}

impl HolderTrait for Closed {
    fn as_enum(&self) -> HolderEnum {
        HolderEnum::Closed(self.clone())
    }

    fn clone_boxed(&self) -> Holder {
        Holder::new(self.clone())
    }
}

temper_core::impl_any_value_trait!(Closed, [Holder]);

#[derive(Clone)]
pub enum VacantEnum {}

pub trait VacantTrait: temper_core::AsAnyValue + temper_core::AnyValueTrait + Send + Sync {
    fn as_enum(&self) -> VacantEnum;

    fn clone_boxed(&self) -> Vacant;
}

#[derive(Clone)]
pub struct Vacant(Arc<dyn VacantTrait>);

impl Vacant {
    pub fn new(selfish: impl VacantTrait + 'static) -> Vacant {
        Vacant(Arc::new(selfish))
    }
}

impl VacantTrait for Vacant {
    fn as_enum(&self) -> VacantEnum {
        VacantTrait::as_enum(&*self.0)
    }

    fn clone_boxed(&self) -> Vacant {
        VacantTrait::clone_boxed(&*self.0)
    }
}

temper_core::impl_any_value_trait_for_interface!(Vacant);

impl std::ops::Deref for Vacant {
    type Target = dyn VacantTrait;

    fn deref(&self) -> &Self::Target {
        &*self.0
    }
}

pub trait VacantOfTrait<T: Clone + Send + Sync + 'static>:
    temper_core::AsAnyValue + temper_core::AnyValueTrait + Send + Sync
{
    fn clone_boxed(&self) -> VacantOf<T>;
}

#[derive(Clone)]
pub struct VacantOf<T: Clone + Send + Sync + 'static>(Arc<dyn VacantOfTrait<T>>);

impl<T: Clone + Send + Sync + 'static> VacantOf<T> {
    pub fn new(selfish: impl VacantOfTrait<T> + 'static) -> VacantOf<T> {
        VacantOf(Arc::new(selfish))
    }
}

impl<T: Clone + Send + Sync + 'static> VacantOfTrait<T> for VacantOf<T> {
    fn clone_boxed(&self) -> VacantOf<T> {
        VacantOfTrait::clone_boxed(&*self.0)
    }
}

temper_core::impl_any_value_trait_for_interface!(VacantOf<T>);

impl<T: Clone + Send + Sync + 'static> std::ops::Deref for VacantOf<T> {
    type Target = dyn VacantOfTrait<T>;

    fn deref(&self) -> &Self::Target {
        &*self.0
    }
}

struct UsesStruct {
    e: Option<Vacant>,
    g: Option<VacantOf<i32>>,
}

#[derive(Clone)]
pub struct Uses(Arc<UsesStruct>);

impl Uses {
    pub fn new(e: Option<Vacant>, g: Option<VacantOf<i32>>) -> Uses {
        Uses(Arc::new(UsesStruct { e, g }))
    }

    pub fn e(&self) -> Option<Vacant> {
        self.0.e.clone()
    }

    pub fn g(&self) -> Option<VacantOf<i32>> {
        self.0.g.clone()
    }
}

temper_core::impl_any_value_trait!(Uses, []);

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

#[derive(Clone)]
pub enum ColorEnum__ {
    Green(Green),
}

#[allow(non_camel_case_types)]
pub trait Color_Trait: temper_core::AsAnyValue + temper_core::AnyValueTrait + Send + Sync {
    fn as_enum(&self) -> ColorEnum__;

    fn clone_boxed(&self) -> Color_;

    fn name(&self) -> Arc<String>;
}

#[derive(Clone)]
pub struct Color_(Arc<dyn Color_Trait>);

impl Color_ {
    pub fn new(selfish: impl Color_Trait + 'static) -> Color_ {
        Color_(Arc::new(selfish))
    }
}

impl Color_Trait for Color_ {
    fn as_enum(&self) -> ColorEnum__ {
        Color_Trait::as_enum(&*self.0)
    }

    fn clone_boxed(&self) -> Color_ {
        Color_Trait::clone_boxed(&*self.0)
    }

    fn name(&self) -> Arc<String> {
        Color_Trait::name(&*self.0)
    }
}

temper_core::impl_any_value_trait_for_interface!(Color_);

impl std::ops::Deref for Color_ {
    type Target = dyn Color_Trait;

    fn deref(&self) -> &Self::Target {
        &*self.0
    }
}

struct GreenStruct {}

#[derive(Clone)]
pub struct Green(Arc<GreenStruct>);

impl Green {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Green {
        Green(Arc::new(GreenStruct {}))
    }

    pub fn name(&self) -> Arc<String> {
        Arc::new("green".to_string())
    }
}

impl Color_Trait for Green {
    fn as_enum(&self) -> ColorEnum__ {
        ColorEnum__::Green(self.clone())
    }

    fn clone_boxed(&self) -> Color_ {
        Color_::new(self.clone())
    }

    fn name(&self) -> Arc<String> {
        self.name()
    }
}

temper_core::impl_any_value_trait!(Green, [Color_]);

pub fn green() -> Color_ {
    Color_::new(Green::new())
}

#[derive(Clone)]
pub enum SelfEnum {
    Me(Me),
}

#[allow(non_camel_case_types)]
pub trait Self_Trait: temper_core::AsAnyValue + temper_core::AnyValueTrait + Send + Sync {
    fn as_enum(&self) -> SelfEnum;

    fn clone_boxed(&self) -> Self_;
}

#[derive(Clone)]
pub struct Self_(Arc<dyn Self_Trait>);

impl Self_ {
    pub fn new(selfish: impl Self_Trait + 'static) -> Self_ {
        Self_(Arc::new(selfish))
    }
}

impl Self_Trait for Self_ {
    fn as_enum(&self) -> SelfEnum {
        Self_Trait::as_enum(&*self.0)
    }

    fn clone_boxed(&self) -> Self_ {
        Self_Trait::clone_boxed(&*self.0)
    }
}

temper_core::impl_any_value_trait_for_interface!(Self_);

impl std::ops::Deref for Self_ {
    type Target = dyn Self_Trait;

    fn deref(&self) -> &Self::Target {
        &*self.0
    }
}

struct MeStruct {}

#[derive(Clone)]
pub struct Me(Arc<MeStruct>);

impl Me {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Me {
        Me(Arc::new(MeStruct {}))
    }
}

impl Self_Trait for Me {
    fn as_enum(&self) -> SelfEnum {
        SelfEnum::Me(self.clone())
    }

    fn clone_boxed(&self) -> Self_ {
        Self_::new(self.clone())
    }
}

temper_core::impl_any_value_trait!(Me, [Self_]);

pub fn me() -> Self_ {
    Self_::new(Me::new())
}

#[derive(Clone)]
pub enum PickedEnum {
    First(First),
    Second(Second),
}

pub trait PickedTrait: temper_core::AsAnyValue + temper_core::AnyValueTrait + Send + Sync {
    fn as_enum(&self) -> PickedEnum;

    fn clone_boxed(&self) -> Picked;

    fn as_enum_(&self) -> i32;
}

#[derive(Clone)]
pub struct Picked(Arc<dyn PickedTrait>);

impl Picked {
    pub fn new(selfish: impl PickedTrait + 'static) -> Picked {
        Picked(Arc::new(selfish))
    }
}

impl PickedTrait for Picked {
    fn as_enum(&self) -> PickedEnum {
        PickedTrait::as_enum(&*self.0)
    }

    fn clone_boxed(&self) -> Picked {
        PickedTrait::clone_boxed(&*self.0)
    }

    fn as_enum_(&self) -> i32 {
        PickedTrait::as_enum_(&*self.0)
    }
}

temper_core::impl_any_value_trait_for_interface!(Picked);

impl std::ops::Deref for Picked {
    type Target = dyn PickedTrait;

    fn deref(&self) -> &Self::Target {
        &*self.0
    }
}

struct FirstStruct {}

#[derive(Clone)]
pub struct First(Arc<FirstStruct>);

impl First {
    #[allow(clippy::new_without_default)]
    pub fn new() -> First {
        First(Arc::new(FirstStruct {}))
    }

    pub fn as_enum_(&self) -> i32 {
        1
    }
}

impl PickedTrait for First {
    fn as_enum(&self) -> PickedEnum {
        PickedEnum::First(self.clone())
    }

    fn clone_boxed(&self) -> Picked {
        Picked::new(self.clone())
    }

    fn as_enum_(&self) -> i32 {
        self.as_enum_()
    }
}

temper_core::impl_any_value_trait!(First, [Picked]);

struct SecondStruct {}

#[derive(Clone)]
pub struct Second(Arc<SecondStruct>);

impl Second {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Second {
        Second(Arc::new(SecondStruct {}))
    }

    pub fn as_enum_(&self) -> i32 {
        2
    }
}

impl PickedTrait for Second {
    fn as_enum(&self) -> PickedEnum {
        PickedEnum::Second(self.clone())
    }

    fn clone_boxed(&self) -> Picked {
        Picked::new(self.clone())
    }

    fn as_enum_(&self) -> i32 {
        self.as_enum_()
    }
}

temper_core::impl_any_value_trait!(Second, [Picked]);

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

    #[derive(Clone)]
    pub struct SwapBuilder<X: Clone + Send + Sync + 'static, Y: Clone + Send + Sync + 'static> {
        pub x: X,
        pub y: Y,
    }

    impl<X: Clone + Send + Sync + 'static, Y: Clone + Send + Sync + 'static> SwapBuilder<X, Y> {
        pub fn build(self) -> Swap<X, Y> {
            Swap::new(self.x, self.y)
        }
    }

    #[derive(Clone)]
    pub struct KeepBuilder<A: Clone + Send + Sync + 'static, B: Clone + Send + Sync + 'static> {
        pub a: A,
        pub b: B,
    }

    impl<A: Clone + Send + Sync + 'static, B: Clone + Send + Sync + 'static> KeepBuilder<A, B> {
        pub fn build(self) -> Keep<A, B> {
            Keep::new(self.a, self.b)
        }
    }

    #[derive(Clone)]
    pub struct UsesBuilder {
        pub e: Option<Vacant>,
        pub g: Option<VacantOf<i32>>,
    }

    impl UsesBuilder {
        pub fn build(self) -> Uses {
            Uses::new(self.e, self.g)
        }
    }
}
