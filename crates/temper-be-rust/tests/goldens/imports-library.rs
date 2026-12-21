use std::sync::{Arc, OnceLock, RwLock};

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
            let going = true;
            *SPOKEN.write().unwrap() = Some(Arc::new(format!("spoken {ruled_by}")));
            let kept_there = if going {
                modules::helpers::kept_text(
                    spoken(),
                    Arc::new(move || {
                        *SPOKEN.write().unwrap() = Some(Arc::new("z".to_string()));
                    }),
                )
            } else {
                Arc::new("none".to_string())
            };
            println!("keptText {kept_there} {}", spoken());
            let added = modules::helpers::rule_of(2);
            let rules: temper_core::List<modules::helpers::Rule> =
                Arc::new(vec![added.clone(), modules::helpers::rule_of(3)]);
            println!(
                "ruleOf {} {}",
                added(1),
                modules::helpers::applied(temper_core::ListedTrait::get(&rules, 1), 1)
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

static SPOKEN: RwLock<Option<Arc<String>>> = RwLock::new(None);

pub(crate) fn spoken() -> Arc<String> {
    crate::support::initialized(|| SPOKEN.read().unwrap().clone())
}
