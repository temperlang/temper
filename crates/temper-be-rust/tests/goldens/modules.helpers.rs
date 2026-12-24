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

/// Parameters: `a`, `k`, `b`.
pub type Combine = Arc<dyn Fn(Arc<String>, i32, Arc<String>) -> Arc<String> + Send + Sync>;

pub fn combined(combine: Combine, k: i32) -> Arc<String> {
    let pad = {
        let combine = combine.clone();
        Arc::new(move |a: Arc<String>, n: i32, b: Arc<String>| {
            combine(a.clone(), n.wrapping_mul(10), b.clone())
        })
    };
    pad(Arc::new("<".to_string()), k, Arc::new(">".to_string()))
}
