use std::sync::OnceLock;

pub(crate) fn init() {
    static INIT_ONCE: OnceLock<()> = OnceLock::new();
    INIT_ONCE.get_or_init(|| {
        let mut i: i32 = 0;
        while i < 2 {
            let x = i;
            println!("{x}");
            i = i.wrapping_add(1);
        }
    });
}
