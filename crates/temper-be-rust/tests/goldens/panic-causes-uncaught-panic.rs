use std::sync::OnceLock;

pub(crate) fn init() {
    static INIT_ONCE: OnceLock<()> = OnceLock::new();
    INIT_ONCE.get_or_init(|| {
        println!("before");
        boom(1);
        println!("after");
    });
}

pub(crate) fn boom(n: i32) -> i32 {
    if n > 0 {
        panic!();
    }
    n
}
