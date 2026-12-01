use std::sync::{Arc, OnceLock, RwLock};

pub(crate) fn init() -> temper_core::Result<()> {
    static INIT_ONCE: OnceLock<temper_core::Result<()>> = OnceLock::new();
    INIT_ONCE
        .get_or_init(|| {
            let b: temper_core::ListBuilder<i32> =
                temper_core::ListedTrait::to_list_builder(&Arc::new(vec![1, 2]));
            temper_core::listed::add_all(&b, temper_core::Listed::new(b.clone()), None);
            let c: temper_core::ListBuilder<i32> =
                temper_core::ListedTrait::to_list_builder(&Arc::new(vec![1, 2]));
            temper_core::listed::add_all(&c, temper_core::Listed::new(c.clone()), Some(1));
            let d: temper_core::ListBuilder<i32> =
                temper_core::ListedTrait::to_list_builder(&Arc::new(vec![1, 2, 3]));
            let removed: temper_core::List<i32> = temper_core::listed::splice(
                &d,
                Some(1),
                Some(1),
                Some(temper_core::Listed::new(d.clone())),
            );
            println!(
                "self {} {} {} {}",
                show(b.clone()),
                show(c.clone()),
                show(d.clone()),
                show(removed.clone())
            );
            let e: temper_core::ListBuilder<i32> =
                temper_core::ListedTrait::to_list_builder(&Arc::new(vec![1, 2]));
            let kept: temper_core::List<i32> = temper_core::listed::filter(&e, &(|n: i32| n > 0));
            temper_core::listed::add(&e, 3, None);
            println!("filter {} {}", show(kept.clone()), show(e.clone()));
            F.set(temper_core::ListedTrait::to_list_builder(
                &Arc::new(vec![3, 1, 2]),
            ))
            .unwrap_or_else(|_| panic!());
            *PEEKS.write().unwrap() = Some(0);
            temper_core::listed::sort(
                &f(),
                &(|a: i32, z: i32| {
                    *PEEKS.write().unwrap() =
                        Some(peeks().wrapping_add(temper_core::ListedTrait::len(&f())));
                    a.wrapping_sub(z)
                }),
            );
            println!("peeking {}", show(f()));
            G.set(temper_core::ListedTrait::to_list_builder(
                &Arc::new(vec![1, 2]),
            ))
            .unwrap_or_else(|_| panic!());
            let grown = temper_core::listed::reduce_from(
                &g(),
                0,
                &(|sum: i32, n: i32| {
                    if temper_core::ListedTrait::len(&g()) < 4 {
                        temper_core::listed::add(&g(), 9, None);
                    }
                    sum.wrapping_mul(10).wrapping_add(n)
                }),
            );
            println!("reduceFrom growing {grown}");
            W.set(words()).unwrap_or_else(|_| panic!());
            let shrunk: temper_core::List<Arc<String>> = temper_core::listed::map(
                &w(),
                &(|s: Arc<String>| {
                    if temper_core::ListedTrait::len(&w()) > 1 {
                        temper_core::listed::remove_last(&w());
                    }
                    s.clone()
                }),
            );
            println!(
                "map shrinking {}",
                temper_core::listed::join(
                    &shrunk,
                    Arc::new(",".to_string()),
                    &(|s: Arc<String>| s.clone()),
                )
            );
            V.set(words()).unwrap_or_else(|_| panic!());
            let all = temper_core::listed::reduce(
                &v(),
                &(|acc: Arc<String>, s: Arc<String>| {
                    if temper_core::ListedTrait::len(&v()) > 1 {
                        temper_core::listed::remove_last(&v());
                    }
                    Arc::new(format!("{acc}{s}"))
                }),
            );
            println!("reduce shrinking {all}");
            H.set(temper_core::ListedTrait::to_list_builder(
                &Arc::new(vec![1, 2]),
            ))
            .unwrap_or_else(|_| panic!());
            let filtered: temper_core::List<i32> = temper_core::listed::filter(
                &h(),
                &(|_n: i32| {
                    if temper_core::ListedTrait::len(&h()) < 4 {
                        temper_core::listed::add(&h(), 9, None);
                    }
                    true
                }),
            );
            println!("filter growing {}", show(filtered.clone()));
            J.set(temper_core::ListedTrait::to_list_builder(
                &Arc::new(vec![1, 2]),
            ))
            .unwrap_or_else(|_| panic!());
            let joined = temper_core::listed::join(
                &j(),
                Arc::new(",".to_string()),
                &(|n: i32| {
                    if temper_core::ListedTrait::len(&j()) < 4 {
                        temper_core::listed::add(&j(), 9, None);
                    }
                    Arc::new(n.to_string())
                }),
            );
            println!("join growing {joined}");
            K.set(temper_core::ListedTrait::to_list_builder(
                &Arc::new(vec![1, 2, 3]),
            ))
            .unwrap_or_else(|_| panic!());
            let seen: temper_core::List<i32> = temper_core::listed::map(
                &k(),
                &(|n: i32| {
                    if n == 1 {
                        temper_core::listed::set(&k(), 1, 7);
                    }
                    n
                }),
            );
            println!("map setting {}", show(seen.clone()));
            R.set(temper_core::ListedTrait::to_list_builder(
                &Arc::new(vec![1, 2, 3, 4]),
            ))
            .unwrap_or_else(|_| panic!());
            let from_index = temper_core::listed::reduce_from_index(
                &r(),
                0,
                1,
                &(|sum: i32, n: i32| {
                    temper_core::listed::remove_last(&r());
                    sum.wrapping_mul(10).wrapping_add(n)
                }),
            );
            println!("reduceFromIndex shrinking {from_index}");
            T.set(temper_core::ListedTrait::to_list_builder(
                &Arc::new(vec![3, 1, 2]),
            ))
            .unwrap_or_else(|_| panic!());
            temper_core::listed::sort(
                &t(),
                &(|a: i32, z: i32| {
                    temper_core::listed::set(&t(), 0, 99);
                    a.wrapping_sub(z)
                }),
            );
            U.set(temper_core::ListedTrait::to_list_builder(
                &Arc::new(vec![3, 1, 2]),
            ))
            .unwrap_or_else(|_| panic!());
            temper_core::listed::sort(
                &u(),
                &(|a: i32, z: i32| {
                    let last = temper_core::listed::remove_last(&u());
                    temper_core::listed::add(&u(), last.wrapping_add(10), None);
                    a.wrapping_sub(z)
                }),
            );
            println!("same length {} {}", show(t()), show(u()));
            S.set(temper_core::ListedTrait::to_list_builder(
                &Arc::new(vec![3, 1, 2]),
            ))
            .unwrap_or_else(|_| panic!());
            temper_core::listed::sort(
                &s(),
                &(|a: i32, z: i32| {
                    if temper_core::ListedTrait::len(&s()) < 40 {
                        temper_core::listed::add(&s(), 0, None);
                    }
                    a.wrapping_sub(z)
                }),
            );
            println!("sorted {}", temper_core::ListedTrait::len(&s()));
            Ok(())
        })
        .clone()
}

pub(crate) fn show(ls: impl temper_core::ToListed<i32>) -> Arc<String> {
    let ls = ls.to_listed();
    temper_core::listed::join(
        &*ls,
        Arc::new(",".to_string()),
        &(|n: i32| Arc::new(n.to_string())),
    )
}

static F: OnceLock<temper_core::ListBuilder<i32>> = OnceLock::new();

pub(crate) fn f() -> temper_core::ListBuilder<i32> {
    crate::support::initialized(|| F.get()).clone()
}

static PEEKS: RwLock<Option<i32>> = RwLock::new(None);

pub(crate) fn peeks() -> i32 {
    crate::support::initialized(|| *PEEKS.read().unwrap())
}

pub(crate) fn words() -> temper_core::ListBuilder<Arc<String>> {
    let w: temper_core::ListBuilder<Arc<String>> = temper_core::listed::new_builder();
    {
        let mut i: i32 = 0;
        while i < 3 {
            temper_core::listed::add(&w, Arc::new(format!("w{i}")), None);
            i = i.wrapping_add(1);
        }
    }
    w.clone()
}

static G: OnceLock<temper_core::ListBuilder<i32>> = OnceLock::new();

pub(crate) fn g() -> temper_core::ListBuilder<i32> {
    crate::support::initialized(|| G.get()).clone()
}

static W: OnceLock<temper_core::ListBuilder<Arc<String>>> = OnceLock::new();

pub(crate) fn w() -> temper_core::ListBuilder<Arc<String>> {
    crate::support::initialized(|| W.get()).clone()
}

static V: OnceLock<temper_core::ListBuilder<Arc<String>>> = OnceLock::new();

pub(crate) fn v() -> temper_core::ListBuilder<Arc<String>> {
    crate::support::initialized(|| V.get()).clone()
}

static H: OnceLock<temper_core::ListBuilder<i32>> = OnceLock::new();

pub(crate) fn h() -> temper_core::ListBuilder<i32> {
    crate::support::initialized(|| H.get()).clone()
}

static J: OnceLock<temper_core::ListBuilder<i32>> = OnceLock::new();

pub(crate) fn j() -> temper_core::ListBuilder<i32> {
    crate::support::initialized(|| J.get()).clone()
}

static K: OnceLock<temper_core::ListBuilder<i32>> = OnceLock::new();

pub(crate) fn k() -> temper_core::ListBuilder<i32> {
    crate::support::initialized(|| K.get()).clone()
}

static R: OnceLock<temper_core::ListBuilder<i32>> = OnceLock::new();

pub(crate) fn r() -> temper_core::ListBuilder<i32> {
    crate::support::initialized(|| R.get()).clone()
}

static T: OnceLock<temper_core::ListBuilder<i32>> = OnceLock::new();

pub(crate) fn t() -> temper_core::ListBuilder<i32> {
    crate::support::initialized(|| T.get()).clone()
}

static U: OnceLock<temper_core::ListBuilder<i32>> = OnceLock::new();

pub(crate) fn u() -> temper_core::ListBuilder<i32> {
    crate::support::initialized(|| U.get()).clone()
}

static S: OnceLock<temper_core::ListBuilder<i32>> = OnceLock::new();

pub(crate) fn s() -> temper_core::ListBuilder<i32> {
    crate::support::initialized(|| S.get()).clone()
}
