use std::sync::{Arc, OnceLock};

pub(crate) fn init() -> temper_core::Result<()> {
    static INIT_ONCE: OnceLock<temper_core::Result<()>> = OnceLock::new();
    INIT_ONCE
        .get_or_init(|| {
            println!("before");
            println!("after {}", first(Arc::new(vec![1, -2])));
            Ok(())
        })
        .clone()
}

#[derive(Clone, Debug)]
pub(crate) enum Problem {
    NotPositive(NotPositive),
}

temper_core::impl_failure_enum!(Problem, NotPositive(NotPositive));

struct NotPositiveStruct {
    n: i32,
    cause: temper_core::Cause,
}

#[derive(Clone)]
pub(crate) struct NotPositive(Arc<NotPositiveStruct>);

impl NotPositive {
    pub fn new(n: i32) -> NotPositive {
        NotPositive(Arc::new(NotPositiveStruct {
            n,
            cause: temper_core::Cause::new(),
        }))
    }

    pub fn message(&self) -> Arc<String> {
        Arc::new(format!("not positive (n: {})", self.0.n))
    }
}

temper_core::impl_failure!(NotPositive, message, cause);

temper_core::impl_any_value_trait!(NotPositive, [Problem]);

pub(crate) fn noisy(n: i32) -> i32 {
    println!("made {n}");
    n
}

pub(crate) fn first(ns: impl temper_core::ToList<i32>) -> i32 {
    let ns = ns.to_list();
    let mut found: i32 = 0;
    {
        let mut i: i32 = 0;
        'outer: while i < temper_core::ListedTrait::len(&ns) {
            let n = temper_core::ListedTrait::get(&ns, i);
            if n <= 0 {
                let failure = NotPositive::new(noisy(n));
                panic!("panic\ncaused by: {failure}");
            }
            if found > 0 {
                break 'outer;
            }
            found = n;
            i = i.wrapping_add(1);
        }
    }
    found
}
