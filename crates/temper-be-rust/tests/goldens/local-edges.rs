use std::sync::{Arc, OnceLock, RwLock};
use temper_core::ToArcString;

pub(crate) fn init() -> temper_core::Result<()> {
    static INIT_ONCE: OnceLock<temper_core::Result<()>> = OnceLock::new();
    INIT_ONCE
        .get_or_init(|| {
            *M.write().unwrap() = Some(1);
            crate::support::initialized(|| {
                let mut m = M.write().unwrap();
                *m = Some((*m)?);
                Some(())
            });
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
            println!("{} {}", sign(5), sign(-5));
            println!("{}{}", or_none(None::<Arc<String>>), or_none(Some("v")));
            println!("{} {}", or_zero(None), or_zero(Some(4)));
            println!("{} {} {} {}", pick(0), pick(1), pick(3), pick(9));
            shadowed(true);
            shadowed(false);
            partial(true);
            partial(false);
            println!("{} {} {}", reads(true), reads(false), then_assign(false));
            println!("{} {}", looped(true), looped(false));
            selfs();
            println!("{}", get_m());
            Ok(())
        })
        .clone()
}

pub(crate) fn digit_value(cp: i32) -> i32 {
    let digit = if cp >= 97 {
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
    let s = if a {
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

pub(crate) fn sign(n: i32) -> i32 {
    if n > 0 {
        1
    } else {
        println!("non-positive");
        -1
    }
}

pub(crate) fn or_none(n: Option<impl ToArcString>) -> Arc<String> {
    let n = n.map(|x| x.to_arc_string());
    let s = if let Some(n) = &n {
        n.clone()
    } else {
        Arc::new("none".to_string())
    };
    s.clone()
}

pub(crate) fn or_zero(n: Option<i32>) -> i32 {
    n.unwrap_or(0)
}

pub(crate) fn pick(n: i32) -> Arc<String> {
    let s = if n == 0 {
        Arc::new("zero".to_string())
    } else if n == 1 {
        println!("one!");
        Arc::new("one".to_string())
    } else {
        println!("many");
        if n > 5 {
            Arc::new("big".to_string())
        } else {
            Arc::new("small".to_string())
        }
    };
    s.clone()
}

pub(crate) fn shadowed(b: bool) {
    let _s: i32;
    if b {
        _s = 1;
    } else {
        let mut _s: i32 = 5;
        _s = 7;
    }
}

pub(crate) fn partial(b: bool) {
    let _s: Arc<String>;
    if b {
        _s = Arc::new("x".to_string());
    } else {
        println!("no");
    }
}

pub(crate) fn tick(s: impl ToArcString) -> i32 {
    let s = s.to_arc_string();
    println!("{s}");
    0
}

pub(crate) fn reads(b: bool) -> i32 {
    let mut s: i32;
    if b {
        s = 1;
    } else {
        s = 2;
        s = s.wrapping_add(10);
    }
    s
}

pub(crate) fn then_assign(b: bool) -> i32 {
    let s: i32;
    if b {
        s = 1;
    } else {
        s = tick("x");
        println!("after");
    }
    s
}

pub(crate) fn looped(b: bool) -> i32 {
    let mut x: i32 = if b { 1 } else { 2 };
    while x < 5 {
        x = x.wrapping_add(1);
    }
    x
}

pub(crate) fn selfs() {
    let mut a: i32 = 1;
    let b = a.wrapping_add(1);
    a = b;
    let l: temper_core::ListBuilder<i32> = temper_core::listed::new_builder();
    temper_core::listed::add(&l, 10, None);
    temper_core::listed::set(
        &l,
        tick("i1"),
        temper_core::ListedTrait::get(&l, tick("i2")),
    );
    println!("{a} {b} {}", temper_core::ListedTrait::get(&l, 0));
}

static M: RwLock<Option<i32>> = RwLock::new(None);

pub(crate) fn m() -> i32 {
    crate::support::initialized(|| *M.read().unwrap())
}

pub(crate) fn get_m() -> i32 {
    m()
}
