use std::sync::{Arc, OnceLock};
use temper_core::ToArcString;

pub(crate) fn init() {
    static INIT_ONCE: OnceLock<()> = OnceLock::new();
    INIT_ONCE.get_or_init(|| {});
}

pub fn greet(who: impl ToArcString) -> Arc<String> {
    let who = who.to_arc_string();
    Arc::new(format!("hello from {who}"))
}

pub fn share(n: i32, d: i32) -> i32 {
    if d == 0 {
        0
    } else {
        n.wrapping_div(d)
    }
}
