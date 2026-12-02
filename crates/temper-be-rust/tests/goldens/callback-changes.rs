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
            F.set(temper_core::ListedTrait::to_list_builder(&Arc::new(vec![
                3,
                1,
                2,
            ])))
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
            T.set(temper_core::ListedTrait::to_list_builder(&Arc::new(vec![
                3,
                1,
                2,
            ])))
            .unwrap_or_else(|_| panic!());
            temper_core::listed::sort(
                &t(),
                &(|a: i32, z: i32| {
                    temper_core::listed::set(&t(), 0, 99);
                    a.wrapping_sub(z)
                }),
            );
            U.set(temper_core::ListedTrait::to_list_builder(&Arc::new(vec![
                3,
                1,
                2,
            ])))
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
            S.set(temper_core::ListedTrait::to_list_builder(&Arc::new(vec![
                3,
                1,
                2,
            ])))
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
