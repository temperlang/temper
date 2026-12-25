use std::sync::{Arc, OnceLock};
use temper_core::ToArcString;

pub(crate) fn init() -> temper_core::Result<()> {
    static INIT_ONCE: OnceLock<temper_core::Result<()>> = OnceLock::new();
    INIT_ONCE
        .get_or_init(|| {
            report(Some("hi"));
            report(None::<Arc<String>>);
            println!("{}", calc_rows(3, 6)?);
            println!("{}", count_below("abc").unwrap_or(-1));
            println!(
                "{} {}",
                first_over(1).unwrap_or(-1),
                is_none((|| Ok::<_, temper_core::Error>(Some(first_over(1)?)))().unwrap_or(None))
            );
            println!("{}", via_or_else(2));
            println!("{}", via_or_else(12));
            println!(
                "{} {} {}",
                pick(true),
                {
                    let subject = named(true);
                    subject.clone().unwrap_or_else(|| Arc::new("-".to_string()))
                },
                {
                    let subject2 = named(false);
                    subject2
                        .clone()
                        .unwrap_or_else(|| Arc::new("null".to_string()))
                }
            );
            println!(
                "{} {} {}",
                half(4).unwrap_or(-1),
                half(3).unwrap_or(-1),
                half(-2).unwrap_or(-1)
            );
            println!("{} {}", chosen(true), shout(Some("hey")));
            let m: temper_core::Map<Arc<String>, i32> =
                temper_core::Map::new(Arc::new(vec![(Arc::new("a".to_string()), 1)]));
            if drop_all().is_err() {
                println!("dropAll bubbled");
            }
            if drop_get(m.clone(), "a").is_err() {
                println!("get a bubbled");
            }
            if drop_get(m.clone(), "b").is_err() {
                println!("get b bubbled");
            }
            if drop_div(6, 3).is_err() {
                println!("divide by 3 bubbled");
            }
            if drop_div(6, 0).is_err() {
                println!("divide by 0 bubbled");
            }
            drop_in_blocks();
            branch(0, 2);
            branch(2, 0);
            Ok(())
        })
        .clone()
}

pub(crate) fn more(x: Option<i32>) -> temper_core::Result<i32> {
    Err(temper_core::Error::new())
}

pub(crate) fn something(x: Option<impl ToArcString>) -> temper_core::Result<Arc<String>> {
    let x = x.map(|x| x.to_arc_string());
    if let Some(x) = &x {
        Ok(x.clone())
    } else {
        Err(temper_core::Error::new())
    }
}

pub(crate) fn report(x: Option<impl ToArcString>) {
    let x = x.map(|x| x.to_arc_string());
    let message = something(x.clone()).unwrap_or_else(|_| Arc::new("null".to_string()));
    let suffix = (|| {
        Ok::<_, temper_core::Error>(Arc::new(
            more(Some(
                (|| {
                    x.clone().ok_or_else(temper_core::Error::new)?;
                    Ok::<_, temper_core::Error>(1)
                })()
                .unwrap_or(0),
            ))?
            .to_string(),
        ))
    })()
    .unwrap_or_else(|_| Arc::new(String::new()));
    println!("{message}{suffix}");
}

pub(crate) fn calc_rows(cols: i32, total: i32) -> temper_core::Result<i32> {
    println!("calcRows({cols}, {total})");
    if temper_core::int_rem(total, cols)? != 0 {
        return Err(temper_core::Error::new());
    }
    temper_core::int_div(total, cols)
}

pub(crate) fn count_below(s: impl ToArcString) -> temper_core::Result<i32> {
    let s = s.to_arc_string();
    let mut i: i32 = 0;
    while i < temper_core::string::to_int(&s, None)? {
        i = i.wrapping_add(1);
    }
    Ok(i)
}

pub(crate) fn first_over(n: i32) -> temper_core::Result<i32> {
    let mut i: i32 = 0;
    while i < 9 {
        i = i.wrapping_add(1);
        if i > n {
            break;
        }
    }
    Ok(i)
}

pub(crate) fn sum_skipping(n: i32) -> temper_core::Result<i32> {
    let mut sum: i32 = 0;
    {
        let mut i: i32 = 0;
        while i < 5 {
            if i == n {
                {
                    i = i.wrapping_add(1);
                    continue;
                }
            }
            sum = sum.wrapping_add(i);
            i = i.wrapping_add(1);
        }
    }
    Ok(sum)
}

pub(crate) fn ten_times(n: i32) -> temper_core::Result<i32> {
    {
        let mut i: i32 = 0;
        while i < 9 {
            if i == n {
                return Ok(i.wrapping_mul(10));
            }
            i = i.wrapping_add(1);
        }
    }
    Err(temper_core::Error::new())
}

pub(crate) fn is_none(r: Option<i32>) -> bool {
    r.is_none()
}

pub(crate) fn via_or_else(n: i32) -> Arc<String> {
    Arc::new(format!(
        "{} {} {}",
        first_over(n).unwrap_or(-1),
        sum_skipping(n).unwrap_or(-1),
        ten_times(n).unwrap_or(-1)
    ))
}

pub(crate) fn unreachable_int() -> i32 {
    panic!();
}

pub(crate) fn fail_as<T: Clone + Send + Sync + 'static>(fallback: T) -> temper_core::Result<T> {
    Err(temper_core::Error::new())
}

pub(crate) fn bail() -> temper_core::Result<()> {
    Err(temper_core::Error::new())
}

pub(crate) fn no_name() -> Option<Arc<String>> {
    None
}

pub(crate) fn stop() {
    panic!();
}

pub(crate) fn half(n: i32) -> temper_core::Result<i32> {
    if n.wrapping_rem(2) != 0 {
        bail()?;
        panic!();
    }
    if n < 0 {
        fail_as(n)
    } else {
        Ok(n.wrapping_div(2))
    }
}

pub(crate) fn pick(b: bool) -> i32 {
    if b {
        1
    } else {
        unreachable_int()
    }
}

pub(crate) fn named(b: bool) -> Option<Arc<String>> {
    if b {
        Some(Arc::new("named".to_string()))
    } else {
        no_name()
    }
}

pub(crate) fn chosen(b: bool) -> i32 {
    let x: i32;
    if b {
        x = 3;
        println!("chosen");
    } else {
        unreachable_int();
        panic!();
    }
    x
}

pub(crate) fn shout(s: Option<impl ToArcString>) -> Arc<String> {
    let s = s.map(|x| x.to_arc_string());
    if s.is_none() {
        stop();
        panic!();
    }
    let t = s.clone().unwrap();
    Arc::new(format!("{t}!"))
}

pub(crate) fn noisy(n: i32) -> temper_core::Result<i32> {
    println!("noisy {n}");
    if n < 0 {
        return Err(temper_core::Error::new());
    }
    Ok(n)
}

pub(crate) fn drop_all() -> temper_core::Result<()> {
    let _ = noisy(1);
    let _ = noisy(-1);
    noisy(2)?;
    noisy(3)?;
    if noisy(-4).is_err() {
        noisy(5)?;
    }
    noisy(-2)?;
    println!("not reached");
    Ok(())
}

pub(crate) fn drop_get(
    m: temper_core::Map<Arc<String>, i32>,
    k: impl ToArcString,
) -> temper_core::Result<()> {
    let k = k.to_arc_string();
    temper_core::MappedTrait::get(&m, k.clone())?;
    println!("got {k}");
    Ok(())
}

pub(crate) fn drop_div(x: i32, y: i32) -> temper_core::Result<()> {
    let _ = temper_core::int_div(x, y)?;
    let _ = temper_core::int_rem(x, y)?;
    println!("divided by {y}");
    Ok(())
}

pub(crate) fn drop_in_blocks() {
    if (|| {
        noisy(6)?;
        println!("a");
        noisy(-6)?;
        println!("b");
        Ok::<_, temper_core::Error>(())
    })()
    .is_err()
    {
        println!("block bubbled");
    }
    if (|| {
        noisy(7)?;
        println!("doubled");
        Ok::<_, temper_core::Error>(())
    })()
    .is_err()
    {
        println!("not doubled");
    }
}

pub(crate) fn branch(a: i32, b: i32) {
    let c = if a == 0 {
        if b == 0 {
            Arc::new("00".to_string())
        } else if b == 1 {
            Arc::new("01".to_string())
        } else if b == 2 {
            Arc::new("02".to_string())
        } else {
            Arc::new("0x".to_string())
        }
    } else if a == 1 {
        Arc::new("1x".to_string())
    } else if a == 2 {
        Arc::new("2x".to_string())
    } else if a == 3 {
        Arc::new("3x".to_string())
    } else {
        Arc::new("xx".to_string())
    };
    println!("branch({a}, {b}) -> {c}");
}
