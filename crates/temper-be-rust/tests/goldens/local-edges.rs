use std::sync::{Arc, OnceLock};

pub(crate) fn init() -> temper_core::Result<()> {
    static INIT_ONCE: OnceLock<temper_core::Result<()>> = OnceLock::new();
    INIT_ONCE
        .get_or_init(|| {
            println!(
                "{} {} {}",
                digit_value(55),
                digit_value(99),
                digit_value(32)
            );
            println!("{} {}", bumped(true), bumped(false));
            println!(
                "{} {} {}",
                nested(true, true),
                nested(true, false),
                nested(false, true)
            );
            Ok(())
        })
        .clone()
}

pub(crate) fn digit_value(cp: i32) -> i32 {
    let digit: i32 = if cp >= 97 {
        cp.wrapping_sub(97).wrapping_add(10)
    } else if cp >= 48 {
        cp.wrapping_sub(48)
    } else {
        return -1;
    };
    digit.wrapping_mul(2)
}

pub(crate) fn bumped(b: bool) -> i32 {
    let mut n: i32 = if b {
        1
    } else {
        println!("zero");
        0
    };
    n = n.wrapping_add(1);
    n
}

pub(crate) fn nested(a: bool, b: bool) -> Arc<String> {
    let s: Arc<String> = if a {
        if b {
            Arc::new("ab".to_string())
        } else {
            Arc::new("a".to_string())
        }
    } else {
        Arc::new("-".to_string())
    };
    Arc::new(format!("[{s}]"))
}
