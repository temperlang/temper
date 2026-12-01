use std::sync::OnceLock;

pub(crate) fn init() {
    static INIT_ONCE: OnceLock<()> = OnceLock::new();
    INIT_ONCE.get_or_init(|| {});
}

pub fn sum_twice(n: i32) -> i32 {
    crate::r#mod::sum(n).wrapping_mul(2)
}
