use std::sync::OnceLock;

pub(crate) fn init() {
    static INIT_ONCE: OnceLock<()> = OnceLock::new();
    INIT_ONCE.get_or_init(|| {
        println!("triple(14) = {}", triple(14));
    });
}

pub(crate) fn triple(n: i32) -> i32 {
    n.wrapping_mul(3)
}
