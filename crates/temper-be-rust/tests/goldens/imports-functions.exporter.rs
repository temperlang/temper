use std::sync::OnceLock;

pub(crate) fn init() {
    static INIT_ONCE: OnceLock<()> = OnceLock::new();
    INIT_ONCE.get_or_init(|| {});
}

pub fn norm_squared(x: f64, y: f64) -> f64 {
    x * x + y * y
}
