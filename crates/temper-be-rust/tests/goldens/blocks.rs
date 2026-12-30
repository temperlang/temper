use std::sync::{Arc, OnceLock};

pub(crate) fn init() -> temper_core::Result<()> {
    static INIT_ONCE: OnceLock<temper_core::Result<()>> = OnceLock::new();
    INIT_ONCE
        .get_or_init(|| {
            println!("shadowed {}", shadowed());
            println!("redeclared {}", redeclared());
            println!("scoped {}", scoped(3));
            println!("held {}", held());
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

pub(crate) fn counts() -> temper_core::List<i32> {
    Arc::new(vec![1, 2, 3])
}

pub(crate) fn held() -> i32 {
    let mut t: i32 = 0;
    {
        let list: temper_core::List<i32> = counts();
        let length = temper_core::ListedTrait::len(&list);
        let mut i: i32 = 0;
        while i < length {
            let c = temper_core::ListedTrait::get(&list, i);
            i = i.wrapping_add(1);
            t = t.wrapping_add(c);
        }
    }
    {
        let b: temper_core::ListBuilder<i32> = temper_core::listed::new_builder();
        while temper_core::ListedTrait::len(&b) < 3 {
            t = t.wrapping_add(1);
            temper_core::listed::add(&b, t, None);
        }
    }
    {
        let list: temper_core::List<i32> = counts();
        let length = temper_core::ListedTrait::len(&list);
        let mut i: i32 = 0;
        'outer: while i < length {
            let c = temper_core::ListedTrait::get(&list, i);
            i = i.wrapping_add(1);
            {
                let list2: temper_core::List<i32> = counts();
                let length2 = temper_core::ListedTrait::len(&list2);
                let mut i2: i32 = 0;
                while i2 < length2 {
                    let d = temper_core::ListedTrait::get(&list2, i2);
                    i2 = i2.wrapping_add(1);
                    if d > c {
                        continue 'outer;
                    }
                    if c == 3 {
                        break 'outer;
                    }
                    t = t.wrapping_add(d);
                }
            }
        }
    }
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
