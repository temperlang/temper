use std::sync::{Arc, OnceLock, RwLock};

pub(crate) fn init() -> temper_core::Result<()> {
    static INIT_ONCE: OnceLock<temper_core::Result<()>> = OnceLock::new();
    INIT_ONCE
        .get_or_init(|| {
            println!("{}", crate::mine::summary());
            let s = Arc::new("core's string".to_string());
            println!("{s}");
            let xs: temper_core::List<i32> = Arc::new(vec![1, 2]);
            println!("{}", temper_core::ListedTrait::len(&xs));
            println!("{}", bump(5));
            println!("{}", drops());
            Ok(())
        })
        .clone()
}

pub(crate) fn bump(console: i32) -> i32 {
    console.wrapping_add(1)
}

pub(crate) fn drops() -> i32 {
    let n: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
    let counted = {
        let n = n.clone();
        Arc::new(move || {
            *n.write().unwrap() = temper_core::read_locked(&n).wrapping_add(1);
            temper_core::read_locked(&n)
        })
    };
    counted();
    let _ = counted().wrapping_add(1);
    let _ = counted() == 3;
    let _ = Arc::new(vec![counted(), 4]);
    temper_core::read_locked(&n)
}
