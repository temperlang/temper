pub mod deep;

use std::sync::{Arc, OnceLock, RwLock};

pub(crate) fn init() -> temper_core::Result<()> {
    static INIT_ONCE: OnceLock<temper_core::Result<()>> = OnceLock::new();
    INIT_ONCE
        .get_or_init(|| {
            BASE.set(10).unwrap_or_else(|_| panic!());
            *CALLS.write().unwrap() = Some(0);
            println!("{}", crate::helpers::deep::greet("helpers"));
            Ok(())
        })
        .clone()
}

pub fn twice(x: i32) -> i32 {
    x.wrapping_mul(2)
}

pub fn int_doubled(x: i32) -> i32 {
    twice(x)
}

static BASE: OnceLock<i32> = OnceLock::new();

pub fn base() -> i32 {
    *crate::support::initialized(|| BASE.get())
}

/// Parameters: `x`.
pub type Rule = Arc<dyn Fn(i32) -> i32 + Send + Sync>;

pub fn applied(rule: Rule, x: i32) -> i32 {
    rule(x)
}

pub fn rule_of(k: i32) -> Rule {
    Arc::new(move |x: i32| x.wrapping_add(k))
}

pub trait VesselTrait: temper_core::AsAnyValue + temper_core::AnyValueTrait + Send + Sync {
    fn clone_boxed(&self) -> Vessel;

    fn name(&self) -> Arc<String>;
}

#[derive(Clone)]
pub struct Vessel(Arc<dyn VesselTrait>);

impl Vessel {
    pub fn new(selfish: impl VesselTrait + 'static) -> Vessel {
        Vessel(Arc::new(selfish))
    }
}

impl VesselTrait for Vessel {
    fn clone_boxed(&self) -> Vessel {
        VesselTrait::clone_boxed(&*self.0)
    }

    fn name(&self) -> Arc<String> {
        VesselTrait::name(&*self.0)
    }
}

temper_core::impl_any_value_trait_for_interface!(Vessel);

impl std::ops::Deref for Vessel {
    type Target = dyn VesselTrait;

    fn deref(&self) -> &Self::Target {
        &*self.0
    }
}

pub trait TankTrait:
    temper_core::AsAnyValue + temper_core::AnyValueTrait + Send + Sync + VesselTrait
{
    fn clone_boxed(&self) -> Tank;

    fn size(&self) -> i32;

    fn level(&self) -> i32;

    fn set_level(&self, value: i32);

    fn drain(&self) -> i32;
}

#[derive(Clone)]
pub struct Tank(Arc<dyn TankTrait>);

impl Tank {
    pub fn new(selfish: impl TankTrait + 'static) -> Tank {
        Tank(Arc::new(selfish))
    }
}

impl TankTrait for Tank {
    fn clone_boxed(&self) -> Tank {
        TankTrait::clone_boxed(&*self.0)
    }

    fn size(&self) -> i32 {
        TankTrait::size(&*self.0)
    }

    fn level(&self) -> i32 {
        TankTrait::level(&*self.0)
    }

    fn set_level(&self, value: i32) {
        TankTrait::set_level(&*self.0, value)
    }

    fn drain(&self) -> i32 {
        TankTrait::drain(&*self.0)
    }
}

impl VesselTrait for Tank {
    fn clone_boxed(&self) -> Vessel {
        VesselTrait::clone_boxed(&*self.0)
    }

    fn name(&self) -> Arc<String> {
        VesselTrait::name(&*self.0)
    }
}

temper_core::impl_any_value_trait_for_interface!(Tank);

impl std::ops::Deref for Tank {
    type Target = dyn TankTrait;

    fn deref(&self) -> &Self::Target {
        &*self.0
    }
}

pub fn filled(tank: Tank) -> i32 {
    tank.set_level(tank.size());
    tank.drain().wrapping_add(tank.level())
}

static CALLS: RwLock<Option<i32>> = RwLock::new(None);

pub fn calls() -> i32 {
    crate::support::initialized(|| *CALLS.read().unwrap())
}

pub fn bump() -> i32 {
    crate::support::initialized(|| {
        let mut calls = CALLS.write().unwrap();
        *calls = Some((*calls)?.wrapping_add(1));
        Some(())
    });
    calls()
}
