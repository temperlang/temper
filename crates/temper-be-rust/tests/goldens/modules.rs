use std::convert::Infallible;
use std::sync::{Arc, OnceLock};
use temper_core::ToArcString;

pub(crate) fn init() -> temper_core::Result<()> {
    static INIT_ONCE: OnceLock<temper_core::Result<()>> = OnceLock::new();
    INIT_ONCE
        .get_or_init(|| {
            let calls2 = crate::helpers::calls();
            BASE2.set(1).unwrap_or_else(|_| panic!());
            println!("{}", crate::helpers::deep::greet("modules"));
            println!("sum {}", sum(3));
            println!(
                "share {} {}",
                crate::core::share(7, 2),
                crate::helpers::int_doubled(21)
            );
            println!(
                "{}, {}",
                Engine::new("own").0.name,
                crate::machine::describe()
            );
            crate::helpers::bump();
            crate::helpers::bump();
            println!("calls {calls2}");
            println!("calls now {}", crate::helpers::bump());
            println!("ruled {}", ruled(4));
            let half = crate::core::Ratio::new(1, 2);
            println!(
                "{} {} {}",
                half == crate::core::Ratio::new(2, 4),
                {
                    let left = crate::core::ratio_of(3, 6);
                    if let Some(left) = &left {
                        left.eq(half.clone())
                    } else {
                        false
                    }
                },
                !{
                    let left2 = half.clone();
                    let right = crate::core::ratio_of(1, 0);
                    if let Some(right) = &right {
                        left2.eq(right.clone())
                    } else {
                        false
                    }
                }
            );
            let tripled: Arc<dyn Fn(Arc<String>) -> Result<Arc<String>, Infallible> + Send + Sync> =
                Arc::new(move |x: Arc<String>| Ok(Arc::new(format!("{x}t"))));
            let paired = Both::new("a");
            let added = paired.apply(Arc::new(move |x: Arc<String>| Arc::new(format!("{x}5"))));
            println!(
                "paired {} {} {} {added}",
                via_steps(Steps::new(paired.clone())),
                via_on(On::new(paired.clone()), tripled.clone()),
                paired.apply({
                    let f = tripled.clone();
                    Arc::new(move |a0: Arc<String>| temper_core::into_ok(f(a0)))
                })
            );
            Ok(())
        })
        .clone()
}

struct EngineStruct {
    name: Arc<String>,
}

#[derive(Clone)]
pub(crate) struct Engine(Arc<EngineStruct>);

impl Engine {
    pub fn new(name: impl ToArcString) -> Engine {
        let name = name.to_arc_string();
        Engine(Arc::new(EngineStruct { name }))
    }
}

temper_core::impl_any_value_trait!(Engine, []);

static BASE2: OnceLock<i32> = OnceLock::new();

pub(crate) fn base2() -> i32 {
    *crate::support::initialized(|| BASE2.get())
}

pub fn sum(n: i32) -> i32 {
    crate::helpers::twice(n)
        .wrapping_add(crate::helpers::base())
        .wrapping_add(base2())
}

pub fn ruled(n: i32) -> i32 {
    let rule = Arc::new(move |x: i32| x.wrapping_add(3));
    crate::helpers::applied(rule.clone(), n)
}

pub trait AppliesTrait: temper_core::AsAnyValue + temper_core::AnyValueTrait + Send + Sync {
    fn clone_boxed(&self) -> Applies;

    fn apply(&self, f: Arc<dyn Fn(Arc<String>) -> Arc<String> + Send + Sync>) -> Arc<String>;
}

#[derive(Clone)]
pub struct Applies(Arc<dyn AppliesTrait>);

impl Applies {
    pub fn new(selfish: impl AppliesTrait + 'static) -> Applies {
        Applies(Arc::new(selfish))
    }
}

impl AppliesTrait for Applies {
    fn clone_boxed(&self) -> Applies {
        AppliesTrait::clone_boxed(&*self.0)
    }

    fn apply(&self, f: Arc<dyn Fn(Arc<String>) -> Arc<String> + Send + Sync>) -> Arc<String> {
        AppliesTrait::apply(&*self.0, f)
    }
}

temper_core::impl_any_value_trait_for_interface!(Applies);

impl std::ops::Deref for Applies {
    type Target = dyn AppliesTrait;

    fn deref(&self) -> &Self::Target {
        &*self.0
    }
}

pub trait OnTrait<T: Clone + Send + Sync + 'static>:
    temper_core::AsAnyValue + temper_core::AnyValueTrait + Send + Sync
{
    fn clone_boxed(&self) -> On<T>;

    fn apply(&self, f: T) -> Arc<String>;
}

#[derive(Clone)]
pub struct On<T: Clone + Send + Sync + 'static>(Arc<dyn OnTrait<T>>);

impl<T: Clone + Send + Sync + 'static> On<T> {
    pub fn new(selfish: impl OnTrait<T> + 'static) -> On<T> {
        On(Arc::new(selfish))
    }
}

impl<T: Clone + Send + Sync + 'static> OnTrait<T> for On<T> {
    fn clone_boxed(&self) -> On<T> {
        OnTrait::clone_boxed(&*self.0)
    }

    fn apply(&self, f: T) -> Arc<String> {
        OnTrait::apply(&*self.0, f)
    }
}

temper_core::impl_any_value_trait_for_interface!(On<T>);

impl<T: Clone + Send + Sync + 'static> std::ops::Deref for On<T> {
    type Target = dyn OnTrait<T>;

    fn deref(&self) -> &Self::Target {
        &*self.0
    }
}

pub trait AgainTrait:
    temper_core::AsAnyValue
    + temper_core::AnyValueTrait
    + Send
    + Sync
    + OnTrait<Arc<dyn Fn(Arc<String>) -> Result<Arc<String>, Infallible> + Send + Sync>>
{
    fn clone_boxed(&self) -> Again;

    fn apply(
        &self,
        f: Arc<dyn Fn(Arc<String>) -> Result<Arc<String>, Infallible> + Send + Sync>,
    ) -> Arc<String>;
}

#[derive(Clone)]
pub struct Again(Arc<dyn AgainTrait>);

impl Again {
    pub fn new(selfish: impl AgainTrait + 'static) -> Again {
        Again(Arc::new(selfish))
    }
}

impl AgainTrait for Again {
    fn clone_boxed(&self) -> Again {
        AgainTrait::clone_boxed(&*self.0)
    }

    fn apply(
        &self,
        f: Arc<dyn Fn(Arc<String>) -> Result<Arc<String>, Infallible> + Send + Sync>,
    ) -> Arc<String> {
        AgainTrait::apply(&*self.0, f)
    }
}

impl OnTrait<Arc<dyn Fn(Arc<String>) -> Result<Arc<String>, Infallible> + Send + Sync>> for Again {
    fn clone_boxed(
        &self,
    ) -> On<Arc<dyn Fn(Arc<String>) -> Result<Arc<String>, Infallible> + Send + Sync>> {
        OnTrait::clone_boxed(&*self.0)
    }

    fn apply(
        &self,
        f: Arc<dyn Fn(Arc<String>) -> Result<Arc<String>, Infallible> + Send + Sync>,
    ) -> Arc<String> {
        OnTrait::apply(&*self.0, f)
    }
}

temper_core::impl_any_value_trait_for_interface!(Again);

impl std::ops::Deref for Again {
    type Target = dyn AgainTrait;

    fn deref(&self) -> &Self::Target {
        &*self.0
    }
}

pub trait PlainlyTrait:
    temper_core::AsAnyValue
    + temper_core::AnyValueTrait
    + Send
    + Sync
    + OnTrait<Arc<dyn Fn(Arc<String>) -> Result<Arc<String>, Infallible> + Send + Sync>>
{
    fn clone_boxed(&self) -> Plainly;
}

#[derive(Clone)]
pub struct Plainly(Arc<dyn PlainlyTrait>);

impl Plainly {
    pub fn new(selfish: impl PlainlyTrait + 'static) -> Plainly {
        Plainly(Arc::new(selfish))
    }
}

impl PlainlyTrait for Plainly {
    fn clone_boxed(&self) -> Plainly {
        PlainlyTrait::clone_boxed(&*self.0)
    }
}

impl OnTrait<Arc<dyn Fn(Arc<String>) -> Result<Arc<String>, Infallible> + Send + Sync>>
    for Plainly
{
    fn clone_boxed(
        &self,
    ) -> On<Arc<dyn Fn(Arc<String>) -> Result<Arc<String>, Infallible> + Send + Sync>> {
        OnTrait::clone_boxed(&*self.0)
    }

    fn apply(
        &self,
        f: Arc<dyn Fn(Arc<String>) -> Result<Arc<String>, Infallible> + Send + Sync>,
    ) -> Arc<String> {
        OnTrait::apply(&*self.0, f)
    }
}

temper_core::impl_any_value_trait_for_interface!(Plainly);

impl std::ops::Deref for Plainly {
    type Target = dyn PlainlyTrait;

    fn deref(&self) -> &Self::Target {
        &*self.0
    }
}

pub trait StepsTrait: temper_core::AsAnyValue + temper_core::AnyValueTrait + Send + Sync {
    fn clone_boxed(&self) -> Steps;

    fn apply(&self, f: Arc<dyn Fn(Arc<String>) -> Arc<String> + Send + Sync>) -> Arc<String>;
}

#[derive(Clone)]
pub struct Steps(Arc<dyn StepsTrait>);

impl Steps {
    pub fn new(selfish: impl StepsTrait + 'static) -> Steps {
        Steps(Arc::new(selfish))
    }
}

impl StepsTrait for Steps {
    fn clone_boxed(&self) -> Steps {
        StepsTrait::clone_boxed(&*self.0)
    }

    fn apply(&self, f: Arc<dyn Fn(Arc<String>) -> Arc<String> + Send + Sync>) -> Arc<String> {
        StepsTrait::apply(&*self.0, f)
    }
}

temper_core::impl_any_value_trait_for_interface!(Steps);

impl std::ops::Deref for Steps {
    type Target = dyn StepsTrait;

    fn deref(&self) -> &Self::Target {
        &*self.0
    }
}

struct BothStruct {
    s: Arc<String>,
}

#[derive(Clone)]
pub struct Both(Arc<BothStruct>);

impl Both {
    pub fn new(s: impl ToArcString) -> Both {
        let s = s.to_arc_string();
        Both(Arc::new(BothStruct { s }))
    }

    pub fn apply(&self, f: Arc<dyn Fn(Arc<String>) -> Arc<String> + Send + Sync>) -> Arc<String> {
        let f: Arc<dyn Fn(Arc<String>) -> Result<Arc<String>, Infallible> + Send + Sync> = {
            let f = f.clone();
            Arc::new(move |a0: Arc<String>| Ok(f(a0)))
        };
        temper_core::into_ok(f(self.0.s.clone()))
    }

    pub fn s(&self) -> Arc<String> {
        self.0.s.clone()
    }
}

impl StepsTrait for Both {
    fn clone_boxed(&self) -> Steps {
        Steps::new(self.clone())
    }

    fn apply(&self, f: Arc<dyn Fn(Arc<String>) -> Arc<String> + Send + Sync>) -> Arc<String> {
        self.apply(f)
    }
}

impl OnTrait<Arc<dyn Fn(Arc<String>) -> Result<Arc<String>, Infallible> + Send + Sync>> for Both {
    fn clone_boxed(
        &self,
    ) -> On<Arc<dyn Fn(Arc<String>) -> Result<Arc<String>, Infallible> + Send + Sync>> {
        On::new(self.clone())
    }

    fn apply(
        &self,
        f: Arc<dyn Fn(Arc<String>) -> Result<Arc<String>, Infallible> + Send + Sync>,
    ) -> Arc<String> {
        self.apply(Arc::new(move |a0: Arc<String>| temper_core::into_ok(f(a0))))
    }
}

temper_core::impl_any_value_trait!(
    Both,
    [Steps, On<Arc<dyn Fn(Arc<String>) -> Result<Arc<String>, Infallible> + Send + Sync>>]
);

pub fn via_applies(a: Applies) -> Arc<String> {
    a.apply(Arc::new(move |x: Arc<String>| Arc::new(format!("{x}1"))))
}

pub fn via_steps(a: Steps) -> Arc<String> {
    a.apply(Arc::new(move |x: Arc<String>| Arc::new(format!("{x}2"))))
}

pub fn via_on<T: Clone + Send + Sync + 'static>(a: On<T>, f: T) -> Arc<String> {
    a.apply(f.clone())
}

pub fn via_again(a: Again) -> Arc<String> {
    AgainTrait::apply(
        &a,
        Arc::new(move |x: Arc<String>| Ok(Arc::new(format!("{x}3")))),
    )
}

pub fn via_plainly(a: Plainly) -> Arc<String> {
    a.apply(Arc::new(move |x: Arc<String>| {
        Ok(Arc::new(format!("{x}4")))
    }))
}
