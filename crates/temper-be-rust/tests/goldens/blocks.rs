use std::sync::{Arc, OnceLock};

pub(crate) fn init() -> temper_core::Result<()> {
    static INIT_ONCE: OnceLock<temper_core::Result<()>> = OnceLock::new();
    INIT_ONCE
        .get_or_init(|| {
            println!("shadowed {}", shadowed());
            println!("redeclared {}", redeclared());
            println!("scoped {}", scoped(3));
            println!("chain {} {} {}", chain(0), chain(1), chain(2));
            println!("again {} {}", again(2), again(-3));
            println!("partial {} {}", partial(2), partial(0));
            println!("unset {} {}", unset(3), unset(0));
            Ok(())
        })
        .clone()
}

pub(crate) fn helper() -> i32 {
    1
}

pub(crate) fn shadowed() -> i32 {
    let mut t: i32 = 0;
    {
        let helper2: i32 = 5;
        t = t.wrapping_add(helper2);
    }
    t.wrapping_add(helper())
}

pub(crate) fn redeclared() -> Arc<String> {
    let mut s = Arc::new(String::new());
    {
        let x: i32 = 1;
        s = Arc::new(format!("{s}{}", x.wrapping_add(1)));
    }
    {
        let x = Arc::new("a".to_string());
        s = Arc::new(format!("{s}{x}b"));
    }
    s.clone()
}

pub(crate) fn scoped(n: i32) -> i32 {
    let mut t: i32 = 0;
    {
        let doubled = n.wrapping_mul(2);
        t = t.wrapping_add(doubled);
    }
    let mut i: i32 = 0;
    while i < n {
        t = t.wrapping_add(i);
        i = i.wrapping_add(1);
    }
    t = t.wrapping_add(1);
    t
}

pub(crate) fn chain(n: i32) -> i32 {
    let d: i32 = if n == 0 {
        10
    } else if n == 1 {
        11
    } else {
        12
    };
    d.wrapping_add(n)
}

pub(crate) fn again(n: i32) -> i32 {
    let mut d = if n > 0 { n } else { n.wrapping_neg() };
    d = d.wrapping_add(1);
    d
}

pub(crate) fn partial(n: i32) -> i32 {
    let mut total: i32 = 0;
    let d: i32;
    if n > 0 {
        d = n;
        total = total.wrapping_add(d);
    } else {
        println!("none");
    }
    total
}

pub(crate) fn unset(n: i32) -> i32 {
    let _d: i32;
    if n > 0 {
        _d = n.wrapping_mul(2);
    } else {
        println!("unset");
    }
    n
}
