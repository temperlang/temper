use std::sync::OnceLock;

pub(crate) fn init() {
    static INIT_ONCE: OnceLock<()> = OnceLock::new();
    INIT_ONCE.get_or_init(|| {
        let mut a: i32 = 1;
        a = a;
        let c = times_magic(a);
        println!("number = {c}");
    });
}

pub fn times_magic(n: i32) -> i32 {
    n.wrapping_mul(crate::exporter::magic_number())
}
