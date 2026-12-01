use std::sync::{Arc, OnceLock};
use temper_core::ToArcString;

pub(crate) fn init() {
    static INIT_ONCE: OnceLock<()> = OnceLock::new();
    INIT_ONCE.get_or_init(|| {});
}

pub fn greet(who: impl ToArcString) -> Arc<String> {
    let who = who.to_arc_string();
    Arc::new(format!("hello, {who} from deep"))
}
