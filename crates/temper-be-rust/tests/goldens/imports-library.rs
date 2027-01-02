use std::sync::{Arc, OnceLock, RwLock};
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
            println!(
                "filled {} {}",
                modules::helpers::filled(modules::helpers::Tank::new(Barrel::new("b", 8, 0))),
                modules::helpers::filled(modules::helpers::Tank::new(Drum::new()))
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
            let far = {
                let spread = modules::state::Spot::new(3, 4);
                modules::state::Spot::new(9, spread.y())
            };
            println!("spot far {} {}", far.x(), far.y());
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

struct BarrelStruct {
    name: Arc<String>,
    size: i32,
    level: RwLock<i32>,
}

#[derive(Clone)]
pub(crate) struct Barrel(Arc<BarrelStruct>);

impl Barrel {
    pub fn new(name: impl ToArcString, size: i32, level: i32) -> Barrel {
        let name = name.to_arc_string();
        Barrel(Arc::new(BarrelStruct {
            name,
            size,
            level: RwLock::new(level),
        }))
    }

    pub fn drain(&self) -> i32 {
        {
            let mut level = self.0.level.write().unwrap();
            *level = (*level).wrapping_sub(1);
        }
        self.level()
    }

    pub fn name(&self) -> Arc<String> {
        self.0.name.clone()
    }

    pub fn size(&self) -> i32 {
        self.0.size
    }

    pub fn level(&self) -> i32 {
        *self.0.level.read().unwrap()
    }

    pub fn set_level(&self, value: i32) {
        *self.0.level.write().unwrap() = value;
    }
}

impl modules::helpers::TankTrait for Barrel {
    fn clone_boxed(&self) -> modules::helpers::Tank {
        modules::helpers::Tank::new(self.clone())
    }

    fn size(&self) -> i32 {
        self.size()
    }

    fn level(&self) -> i32 {
        self.level()
    }

    fn set_level(&self, value: i32) {
        self.set_level(value)
    }

    fn drain(&self) -> i32 {
        self.drain()
    }
}

impl modules::helpers::VesselTrait for Barrel {
    fn clone_boxed(&self) -> modules::helpers::Vessel {
        modules::helpers::Vessel::new(self.clone())
    }

    fn name(&self) -> Arc<String> {
        self.name()
    }
}

temper_core::impl_any_value_trait!(Barrel, [modules::helpers::Tank, modules::helpers::Vessel]);

struct DrumStruct {
    held: RwLock<i32>,
}

#[derive(Clone)]
pub(crate) struct Drum(Arc<DrumStruct>);

impl Drum {
    pub fn new() -> Drum {
        Drum(Arc::new(DrumStruct {
            held: RwLock::new(0),
        }))
    }

    pub fn name(&self) -> Arc<String> {
        Arc::new("d".to_string())
    }

    pub fn size(&self) -> i32 {
        5
    }

    pub fn level(&self) -> i32 {
        self.held()
    }

    pub fn set_level(&self, new_level: i32) {
        *self.0.held.write().unwrap() = new_level;
    }

    pub fn drain(&self) -> i32 {
        0
    }

    fn held(&self) -> i32 {
        *self.0.held.read().unwrap()
    }
}

impl modules::helpers::TankTrait for Drum {
    fn clone_boxed(&self) -> modules::helpers::Tank {
        modules::helpers::Tank::new(self.clone())
    }

    fn size(&self) -> i32 {
        self.size()
    }

    fn level(&self) -> i32 {
        self.level()
    }

    fn set_level(&self, value: i32) {
        self.set_level(value)
    }

    fn drain(&self) -> i32 {
        self.drain()
    }
}

impl modules::helpers::VesselTrait for Drum {
    fn clone_boxed(&self) -> modules::helpers::Vessel {
        modules::helpers::Vessel::new(self.clone())
    }

    fn name(&self) -> Arc<String> {
        self.name()
    }
}

temper_core::impl_any_value_trait!(Drum, [modules::helpers::Tank, modules::helpers::Vessel]);
