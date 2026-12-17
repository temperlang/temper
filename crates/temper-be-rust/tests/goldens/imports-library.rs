use std::convert::Infallible;
use std::sync::{Arc, OnceLock};
use temper_core::ToArcString;

pub(crate) fn init() -> temper_core::Result<()> {
    static INIT_ONCE: OnceLock<temper_core::Result<()>> = OnceLock::new();
    INIT_ONCE
        .get_or_init(|| {
            println!("both {}", both(2));
            let third = modules::core::Ratio::new(1, 3);
            println!(
                "ratio {} {} {}",
                third.eq(modules::core::Ratio::new(3, 9)),
                {
                    let left = modules::core::ratio_of(2, 6);
                    if let Some(left) = &left {
                        left.eq(third.clone())
                    } else {
                        false
                    }
                },
                {
                    let left2 = modules::core::ratio_of(1, 0);
                    if let Some(left2) = &left2 {
                        left2.eq(third.clone())
                    } else {
                        false
                    }
                }
            );
            let ruled_by = via_rule(Arc::new(move |x: i32| x.wrapping_mul(5)));
            println!("viaRule {ruled_by}");
            let added = modules::helpers::rule_of(2);
            let rules: temper_core::List<modules::helpers::Rule> =
                Arc::new(vec![added.clone(), modules::helpers::rule_of(3)]);
            println!(
                "ruleOf {} {}",
                added(1),
                modules::helpers::applied(temper_core::ListedTrait::get(&rules, 1), 1)
            );
            let doubled: Arc<dyn Fn(Arc<String>) -> Result<Arc<String>, Infallible> + Send + Sync> =
                Arc::new(move |x: Arc<String>| Ok(Arc::new(format!("{x}d"))));
            let joined = Joined::new("b");
            let fived = joined.apply(Arc::new(move |x: Arc<String>| Arc::new(format!("{x}5"))));
            println!(
                "joined {} {} {} {fived}",
                modules::via_applies(modules::Applies::new(joined.clone())),
                modules::via_on(modules::On::new(joined.clone()), doubled.clone()),
                joined.apply({
                    let f = doubled.clone();
                    Arc::new(move |a0: Arc<String>| temper_core::into_ok(f(a0)))
                })
            );
            let chained = Chained::new("c");
            println!(
                "chained {} {} {} {}",
                modules::via_again(modules::Again::new(chained.clone())),
                modules::via_applies(modules::Applies::new(chained.clone())),
                modules::via_on(modules::On::new(chained.clone()), doubled.clone()),
                chained.apply({
                    let f = doubled.clone();
                    Arc::new(move |a0: Arc<String>| temper_core::into_ok(f(a0)))
                })
            );
            let plain = Plain::new("p");
            println!(
                "plainly {} {} {}",
                modules::via_plainly(modules::Plainly::new(plain.clone())),
                modules::via_on(modules::On::new(plain.clone()), doubled.clone()),
                plain.apply(doubled.clone())
            );
            let only_steps = OnlySteps::new("o");
            println!(
                "steps {} {}",
                modules::via_steps(modules::Steps::new(only_steps.clone())),
                only_steps.apply({
                    let f = doubled.clone();
                    Arc::new(move |a0: Arc<String>| temper_core::into_ok(f(a0)))
                })
            );
            let checked = renamed::Checked::new(renamed::lambda(renamed::native()));
            println!(
                "renamed {} {} {}",
                checked.delete(),
                checked.local(),
                checked.end()
            );
            let b = renamed::Builtins::new(4);
            println!(
                "builtins {} {} {} {} {} {} {}",
                b.hash(),
                b.get(1),
                b.set(3),
                b.map(5),
                b.format(),
                b.int(),
                b.later()
            );
            println!("{}", b.print());
            Ok(())
        })
        .clone()
}

pub fn both(n: i32) -> i32 {
    modules::sum(n)
        .wrapping_add(modules::helpers::twice(n))
        .wrapping_add(modules::helpers::base())
}

pub fn via_rule(rule: modules::helpers::Rule) -> i32 {
    modules::helpers::applied(rule.clone(), 1)
}

struct JoinedStruct {
    s: Arc<String>,
}

#[derive(Clone)]
pub struct Joined(Arc<JoinedStruct>);

impl Joined {
    pub fn new(s: impl ToArcString) -> Joined {
        let s = s.to_arc_string();
        Joined(Arc::new(JoinedStruct { s }))
    }

    pub fn apply(&self, f: Arc<dyn Fn(Arc<String>) -> Arc<String> + Send + Sync>) -> Arc<String> {
        let f: Arc<dyn Fn(Arc<String>) -> Result<Arc<String>, Infallible> + Send + Sync> = {
            let f = f.clone();
            Arc::new(move |a0: Arc<String>| Ok(f(a0)))
        };
        Arc::new(format!("{}j", temper_core::into_ok(f(self.0.s.clone()))))
    }

    pub fn s(&self) -> Arc<String> {
        self.0.s.clone()
    }
}

impl modules::AppliesTrait for Joined {
    fn clone_boxed(&self) -> modules::Applies {
        modules::Applies::new(self.clone())
    }

    fn apply(&self, f: Arc<dyn Fn(Arc<String>) -> Arc<String> + Send + Sync>) -> Arc<String> {
        self.apply(f)
    }
}

impl modules::OnTrait<Arc<dyn Fn(Arc<String>) -> Result<Arc<String>, Infallible> + Send + Sync>>
    for Joined
{
    fn clone_boxed(
        &self,
    ) -> modules::On<Arc<dyn Fn(Arc<String>) -> Result<Arc<String>, Infallible> + Send + Sync>>
    {
        modules::On::new(self.clone())
    }

    fn apply(
        &self,
        f: Arc<dyn Fn(Arc<String>) -> Result<Arc<String>, Infallible> + Send + Sync>,
    ) -> Arc<String> {
        self.apply(Arc::new(move |a0: Arc<String>| temper_core::into_ok(f(a0))))
    }
}

temper_core::impl_any_value_trait!(
    Joined,
    [modules::Applies, modules::On<Arc<dyn Fn(Arc<String>) -> Result<Arc<String>, Infallible> + Send + Sync>>]
);

struct ChainedStruct {
    s: Arc<String>,
}

#[derive(Clone)]
pub struct Chained(Arc<ChainedStruct>);

impl Chained {
    pub fn new(s: impl ToArcString) -> Chained {
        let s = s.to_arc_string();
        Chained(Arc::new(ChainedStruct { s }))
    }

    pub fn apply(&self, f: Arc<dyn Fn(Arc<String>) -> Arc<String> + Send + Sync>) -> Arc<String> {
        let f: Arc<dyn Fn(Arc<String>) -> Result<Arc<String>, Infallible> + Send + Sync> = {
            let f = f.clone();
            Arc::new(move |a0: Arc<String>| Ok(f(a0)))
        };
        Arc::new(format!("{}c", temper_core::into_ok(f(self.0.s.clone()))))
    }

    pub fn s(&self) -> Arc<String> {
        self.0.s.clone()
    }
}

impl modules::AgainTrait for Chained {
    fn clone_boxed(&self) -> modules::Again {
        modules::Again::new(self.clone())
    }

    fn apply(
        &self,
        f: Arc<dyn Fn(Arc<String>) -> Result<Arc<String>, Infallible> + Send + Sync>,
    ) -> Arc<String> {
        self.apply(Arc::new(move |a0: Arc<String>| temper_core::into_ok(f(a0))))
    }
}

impl modules::AppliesTrait for Chained {
    fn clone_boxed(&self) -> modules::Applies {
        modules::Applies::new(self.clone())
    }

    fn apply(&self, f: Arc<dyn Fn(Arc<String>) -> Arc<String> + Send + Sync>) -> Arc<String> {
        self.apply(f)
    }
}

impl modules::OnTrait<Arc<dyn Fn(Arc<String>) -> Result<Arc<String>, Infallible> + Send + Sync>>
    for Chained
{
    fn clone_boxed(
        &self,
    ) -> modules::On<Arc<dyn Fn(Arc<String>) -> Result<Arc<String>, Infallible> + Send + Sync>>
    {
        modules::On::new(self.clone())
    }

    fn apply(
        &self,
        f: Arc<dyn Fn(Arc<String>) -> Result<Arc<String>, Infallible> + Send + Sync>,
    ) -> Arc<String> {
        self.apply(Arc::new(move |a0: Arc<String>| temper_core::into_ok(f(a0))))
    }
}

temper_core::impl_any_value_trait!(
    Chained,
    [modules::Again, modules::Applies, modules::On<Arc<dyn Fn(Arc<String>) -> Result<Arc<String>, Infallible> + Send + Sync>>]
);

struct PlainStruct {
    s: Arc<String>,
}

#[derive(Clone)]
pub struct Plain(Arc<PlainStruct>);

impl Plain {
    pub fn new(s: impl ToArcString) -> Plain {
        let s = s.to_arc_string();
        Plain(Arc::new(PlainStruct { s }))
    }

    pub fn apply(
        &self,
        f: Arc<dyn Fn(Arc<String>) -> Result<Arc<String>, Infallible> + Send + Sync>,
    ) -> Arc<String> {
        Arc::new(format!("{}p", temper_core::into_ok(f(self.0.s.clone()))))
    }

    pub fn s(&self) -> Arc<String> {
        self.0.s.clone()
    }
}

impl modules::PlainlyTrait for Plain {
    fn clone_boxed(&self) -> modules::Plainly {
        modules::Plainly::new(self.clone())
    }
}

impl modules::OnTrait<Arc<dyn Fn(Arc<String>) -> Result<Arc<String>, Infallible> + Send + Sync>>
    for Plain
{
    fn clone_boxed(
        &self,
    ) -> modules::On<Arc<dyn Fn(Arc<String>) -> Result<Arc<String>, Infallible> + Send + Sync>>
    {
        modules::On::new(self.clone())
    }

    fn apply(
        &self,
        f: Arc<dyn Fn(Arc<String>) -> Result<Arc<String>, Infallible> + Send + Sync>,
    ) -> Arc<String> {
        self.apply(f)
    }
}

temper_core::impl_any_value_trait!(
    Plain,
    [modules::Plainly, modules::On<Arc<dyn Fn(Arc<String>) -> Result<Arc<String>, Infallible> + Send + Sync>>]
);

struct OnlyStepsStruct {
    s: Arc<String>,
}

#[derive(Clone)]
pub struct OnlySteps(Arc<OnlyStepsStruct>);

impl OnlySteps {
    pub fn new(s: impl ToArcString) -> OnlySteps {
        let s = s.to_arc_string();
        OnlySteps(Arc::new(OnlyStepsStruct { s }))
    }

    pub fn apply(&self, f: Arc<dyn Fn(Arc<String>) -> Arc<String> + Send + Sync>) -> Arc<String> {
        let f: Arc<dyn Fn(Arc<String>) -> Result<Arc<String>, Infallible> + Send + Sync> = {
            let f = f.clone();
            Arc::new(move |a0: Arc<String>| Ok(f(a0)))
        };
        Arc::new(format!("{}o", temper_core::into_ok(f(self.0.s.clone()))))
    }

    pub fn s(&self) -> Arc<String> {
        self.0.s.clone()
    }
}

impl modules::StepsTrait for OnlySteps {
    fn clone_boxed(&self) -> modules::Steps {
        modules::Steps::new(self.clone())
    }

    fn apply(&self, f: Arc<dyn Fn(Arc<String>) -> Arc<String> + Send + Sync>) -> Arc<String> {
        self.apply(f)
    }
}

temper_core::impl_any_value_trait!(OnlySteps, [modules::Steps]);
