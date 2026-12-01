use std::sync::OnceLock;

#[cfg(test)]
use std::sync::Arc;

pub(crate) fn init() {
    static INIT_ONCE: OnceLock<()> = OnceLock::new();
    INIT_ONCE.get_or_init(|| {});
}

#[cfg(test)]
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

#[cfg(test)]
pub(crate) fn letters() -> temper_core::MapBuilder<Arc<String>, i32> {
    let m: temper_core::MapBuilder<Arc<String>, i32> = temper_core::MapBuilder::new();
    temper_core::MapBuilder::set(&m, Arc::new(format!("a{}", 1i32)), 1);
    temper_core::MapBuilder::set(&m, Arc::new(format!("b{}", 2i32)), 2);
    temper_core::MapBuilder::set(&m, Arc::new(format!("c{}", 3i32)), 3);
    m.clone()
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::RwLock;

    #[test]
    fn reduce_from_growing() {
        crate::init(None);
        temper_std::init(None);
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        let g: temper_core::ListBuilder<i32> =
            temper_core::ListedTrait::to_list_builder(&Arc::new(vec![1, 2]));
        let v = temper_core::listed::reduce_from(
            &g,
            0,
            &(|sum: i32, n: i32| {
                if temper_core::ListedTrait::len(&g) < 4 {
                    temper_core::listed::add(&g, 9, None);
                }
                sum.wrapping_mul(10).wrapping_add(n)
            }),
        );
        test.assert(v == 12, Arc::new(move || Arc::new(format!("saw {v}"))));
        work.finish();
        test.soft_fail_to_hard();
    }

    #[test]
    fn map_shrinking() {
        crate::init(None);
        temper_std::init(None);
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        let w: temper_core::ListBuilder<Arc<String>> = super::words();
        let v = temper_core::ListedTrait::len(&temper_core::listed::map(
            &w,
            &(|s: Arc<String>| {
                if temper_core::ListedTrait::len(&w) > 1 {
                    temper_core::listed::remove_last(&w);
                }
                s.clone()
            }),
        ));
        test.assert(v == 3, Arc::new(move || Arc::new(format!("saw {v}"))));
        work.finish();
        test.soft_fail_to_hard();
    }

    #[test]
    fn reduce_shrinking() {
        crate::init(None);
        temper_std::init(None);
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        let w: temper_core::ListBuilder<Arc<String>> = super::words();
        let all = temper_core::listed::reduce(
            &w,
            &(|all: Arc<String>, _s: Arc<String>| {
                if temper_core::ListedTrait::len(&w) > 1 {
                    temper_core::listed::remove_last(&w);
                }
                all.clone()
            }),
        );
        let v: i32 = if all.is_empty() { 0 } else { 1 };
        test.assert(v == 1, Arc::new(move || Arc::new(format!("saw {v}"))));
        work.finish();
        test.soft_fail_to_hard();
    }

    #[test]
    fn filter_growing() {
        crate::init(None);
        temper_std::init(None);
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        let g: temper_core::ListBuilder<i32> =
            temper_core::ListedTrait::to_list_builder(&Arc::new(vec![1, 2]));
        let v = temper_core::ListedTrait::len(&temper_core::listed::filter(
            &g,
            &(|_n: i32| {
                if temper_core::ListedTrait::len(&g) < 4 {
                    temper_core::listed::add(&g, 9, None);
                }
                true
            }),
        ));
        test.assert(v == 2, Arc::new(move || Arc::new(format!("saw {v}"))));
        work.finish();
        test.soft_fail_to_hard();
    }

    #[test]
    fn join_growing() {
        crate::init(None);
        temper_std::init(None);
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        let g: temper_core::ListBuilder<i32> =
            temper_core::ListedTrait::to_list_builder(&Arc::new(vec![1, 2]));
        let joined = temper_core::listed::join(
            &g,
            Arc::new(",".to_string()),
            &(|n: i32| {
                if temper_core::ListedTrait::len(&g) < 4 {
                    temper_core::listed::add(&g, 9, None);
                }
                Arc::new(n.to_string())
            }),
        );
        let v: i32 = if joined.is_empty() { 0 } else { 1 };
        test.assert(v == 1, Arc::new(move || Arc::new(format!("saw {v}"))));
        work.finish();
        test.soft_fail_to_hard();
    }

    #[test]
    fn for_each_removing() {
        crate::init(None);
        temper_std::init(None);
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        let m: temper_core::MapBuilder<Arc<String>, i32> = super::letters();
        let v: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
        temper_core::MappedTrait::for_each(
            &m,
            &(|_k: Arc<String>, n: i32| {
                if temper_core::MappedTrait::has(&m, Arc::new("c3".to_string())) {
                    temper_core::MapBuilder::remove(&m, Arc::new("c3".to_string()));
                }
                *v.write().unwrap() = temper_core::read_locked(&v).wrapping_add(n);
            }),
        );
        test.assert(temper_core::read_locked(&v) == 6, {
            let v = v.clone();
            Arc::new(move || Arc::new(format!("saw {}", temper_core::read_locked(&v))))
        });
        work.finish();
        test.soft_fail_to_hard();
    }

    #[test]
    fn for_each_adding() {
        crate::init(None);
        temper_std::init(None);
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        let m: temper_core::MapBuilder<Arc<String>, i32> = super::letters();
        let v: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
        temper_core::MappedTrait::for_each(
            &m,
            &(|_k: Arc<String>, _n: i32| {
                *v.write().unwrap() = temper_core::read_locked(&v).wrapping_add(1);
                if temper_core::MappedTrait::len(&m) < 30 {
                    temper_core::MapBuilder::set(
                        &m,
                        Arc::new(format!("k{}", temper_core::MappedTrait::len(&m))),
                        1,
                    );
                }
            }),
        );
        test.assert(temper_core::read_locked(&v) == 3, {
            let v = v.clone();
            Arc::new(move || Arc::new(format!("saw {}", temper_core::read_locked(&v))))
        });
        work.finish();
        test.soft_fail_to_hard();
    }

    #[test]
    fn to_list_with_removing() {
        crate::init(None);
        temper_std::init(None);
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        let m: temper_core::MapBuilder<Arc<String>, i32> = super::letters();
        let v = temper_core::ListedTrait::len(&temper_core::mapped_to_list_with(
            &m,
            &(|_k: Arc<String>, n: i32| {
                if temper_core::MappedTrait::has(&m, Arc::new("c3".to_string())) {
                    temper_core::MapBuilder::remove(&m, Arc::new("c3".to_string()));
                }
                n
            }),
        ));
        test.assert(v == 3, Arc::new(move || Arc::new(format!("saw {v}"))));
        work.finish();
        test.soft_fail_to_hard();
    }
}
