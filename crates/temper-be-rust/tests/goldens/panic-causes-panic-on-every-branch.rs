use std::sync::OnceLock;

pub(crate) fn init() {
    static INIT_ONCE: OnceLock<()> = OnceLock::new();
    INIT_ONCE.get_or_init(|| {
        println!("before");
        let k = {
            let subject = positive(1);
            subject.unwrap_or(0)
        };
        if k > 0 {
            panic!();
        } else {
            {
                let subject2 = positive(-1);
                if subject2.is_none() {
                    panic!();
                }
            }
            panic!();
        }
    });
}

pub(crate) fn positive(n: i32) -> Option<i32> {
    if n <= 0 {
        return None;
    }
    Some(n)
}
