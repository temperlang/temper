use std::sync::OnceLock;

#[cfg(test)]
use std::sync::{Arc, RwLock};

pub(crate) fn init() -> temper_core::Result<()> {
    static INIT_ONCE: OnceLock<temper_core::Result<()>> = OnceLock::new();
    INIT_ONCE
        .get_or_init(|| {
            #[cfg(test)]
            {}
            Ok(())
        })
        .clone()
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
pub(crate) fn reduce_from_growing() -> i32 {
    let g: temper_core::ListBuilder<i32> =
        temper_core::ListedTrait::to_list_builder(&Arc::new(vec![1, 2]));
    temper_core::listed::reduce_from(
        &g,
        0,
        &(|sum: i32, n: i32| {
            if temper_core::ListedTrait::len(&g) < 4 {
                temper_core::listed::add(&g, 9, None);
            }
            sum.wrapping_mul(10).wrapping_add(n)
        }),
    )
}

#[cfg(test)]
pub(crate) fn map_shrinking() -> i32 {
    let w: temper_core::ListBuilder<Arc<String>> = words();
    temper_core::ListedTrait::len(&temper_core::listed::map(
        &w,
        &(|s: Arc<String>| {
            if temper_core::ListedTrait::len(&w) > 1 {
                temper_core::listed::remove_last(&w);
            }
            s.clone()
        }),
    ))
}

#[cfg(test)]
pub(crate) fn reduce_shrinking() -> i32 {
    let w: temper_core::ListBuilder<Arc<String>> = words();
    let all = temper_core::listed::reduce(
        &w,
        &(|all: Arc<String>, _s: Arc<String>| {
            if temper_core::ListedTrait::len(&w) > 1 {
                temper_core::listed::remove_last(&w);
            }
            all.clone()
        }),
    );
    if all.is_empty() {
        0
    } else {
        1
    }
}

#[cfg(test)]
pub(crate) fn filter_growing() -> i32 {
    let g: temper_core::ListBuilder<i32> =
        temper_core::ListedTrait::to_list_builder(&Arc::new(vec![1, 2]));
    temper_core::ListedTrait::len(&temper_core::listed::filter(
        &g,
        &(|_n: i32| {
            if temper_core::ListedTrait::len(&g) < 4 {
                temper_core::listed::add(&g, 9, None);
            }
            true
        }),
    ))
}

#[cfg(test)]
pub(crate) fn join_growing() -> i32 {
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
    if joined.is_empty() {
        0
    } else {
        1
    }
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
pub(crate) fn for_each_removing() -> i32 {
    let m: temper_core::MapBuilder<Arc<String>, i32> = letters();
    let sum: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
    temper_core::MappedTrait::for_each(
        &m,
        &(|_k: Arc<String>, v: i32| {
            if temper_core::MappedTrait::has(&m, Arc::new("c3".to_string())) {
                let _ = temper_core::MapBuilder::remove(&m, Arc::new("c3".to_string()));
            }
            *sum.write().unwrap() = temper_core::read_locked(&sum).wrapping_add(v);
        }),
    );
    temper_core::read_locked(&sum)
}

#[cfg(test)]
pub(crate) fn for_each_adding() -> i32 {
    let m: temper_core::MapBuilder<Arc<String>, i32> = letters();
    let count: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
    temper_core::MappedTrait::for_each(
        &m,
        &(|_k: Arc<String>, _v: i32| {
            *count.write().unwrap() = temper_core::read_locked(&count).wrapping_add(1);
            if temper_core::MappedTrait::len(&m) < 30 {
                temper_core::MapBuilder::set(
                    &m,
                    Arc::new(format!("k{}", temper_core::MappedTrait::len(&m))),
                    1,
                );
            }
        }),
    );
    temper_core::read_locked(&count)
}

#[cfg(test)]
pub(crate) fn to_list_with_removing() -> i32 {
    let m: temper_core::MapBuilder<Arc<String>, i32> = letters();
    temper_core::ListedTrait::len(&temper_core::mapped_to_list_with(
        &m,
        &(|_k: Arc<String>, v: i32| {
            if temper_core::MappedTrait::has(&m, Arc::new("c3".to_string())) {
                let _ = temper_core::MapBuilder::remove(&m, Arc::new("c3".to_string()));
            }
            v
        }),
    ))
}

#[cfg(test)]
mod tests {
    #[test]
    fn walk_reduce_from_growing() -> temper_core::Result<()> {
        crate::init(None)?;
        temper_std::init(None)?;
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        println!("reduceFrom growing {}", super::reduce_from_growing());
        work.finish();
        test.soft_fail_to_hard();
        Ok(())
    }

    #[test]
    fn walk_map_shrinking() -> temper_core::Result<()> {
        crate::init(None)?;
        temper_std::init(None)?;
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        println!("map shrinking {}", super::map_shrinking());
        work.finish();
        test.soft_fail_to_hard();
        Ok(())
    }

    #[test]
    fn walk_reduce_shrinking() -> temper_core::Result<()> {
        crate::init(None)?;
        temper_std::init(None)?;
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        println!("reduce shrinking {}", super::reduce_shrinking());
        work.finish();
        test.soft_fail_to_hard();
        Ok(())
    }

    #[test]
    fn walk_filter_growing() -> temper_core::Result<()> {
        crate::init(None)?;
        temper_std::init(None)?;
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        println!("filter growing {}", super::filter_growing());
        work.finish();
        test.soft_fail_to_hard();
        Ok(())
    }

    #[test]
    fn walk_join_growing() -> temper_core::Result<()> {
        crate::init(None)?;
        temper_std::init(None)?;
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        println!("join growing {}", super::join_growing());
        work.finish();
        test.soft_fail_to_hard();
        Ok(())
    }

    #[test]
    fn walk_for_each_removing() -> temper_core::Result<()> {
        crate::init(None)?;
        temper_std::init(None)?;
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        println!("forEach removing {}", super::for_each_removing());
        work.finish();
        test.soft_fail_to_hard();
        Ok(())
    }

    #[test]
    fn walk_for_each_adding() -> temper_core::Result<()> {
        crate::init(None)?;
        temper_std::init(None)?;
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        println!("forEach adding {}", super::for_each_adding());
        work.finish();
        test.soft_fail_to_hard();
        Ok(())
    }

    #[test]
    fn walk_to_list_with_removing() -> temper_core::Result<()> {
        crate::init(None)?;
        temper_std::init(None)?;
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        println!("toListWith removing {}", super::to_list_with_removing());
        work.finish();
        test.soft_fail_to_hard();
        Ok(())
    }
}
