use std::sync::{Arc, OnceLock, RwLock};

pub(crate) fn init() {
    static INIT_ONCE: OnceLock<()> = OnceLock::new();
    INIT_ONCE.get_or_init(|| {
        crate::support::run_async(Arc::new(move || {
            let case_index4: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
            let b: Arc<RwLock<Option<temper_core::PromiseBuilder<i32>>>> =
                Arc::new(RwLock::new(None));
            let first_done: Arc<RwLock<Option<temper_core::PromiseBuilder<i32>>>> =
                Arc::new(RwLock::new(None));
            let second_done: Arc<RwLock<Option<temper_core::PromiseBuilder<i32>>>> =
                Arc::new(RwLock::new(None));
            let first: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
            let second: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
            let awaited3: Arc<RwLock<Option<temper_core::Promise<i32>>>> =
                Arc::new(RwLock::new(None));
            let awaited4: Arc<RwLock<Option<temper_core::Promise<i32>>>> =
                Arc::new(RwLock::new(None));
            temper_core::SafeGenerator::from_fn({
                let b = b.clone();
                let first_done = first_done.clone();
                let second_done = second_done.clone();
                let first = first.clone();
                let second = second.clone();
                let case_index4 = case_index4.clone();
                let awaited3 = awaited3.clone();
                let awaited4 = awaited4.clone();
                Arc::new(move |generator2: temper_core::SafeGenerator<()>| {
                    let case_index_local = temper_core::read_locked(&case_index4);
                    *case_index4.write().unwrap() = -1;
                    match case_index_local {
                        0 => {
                            *b.write().unwrap() = Some(temper_core::PromiseBuilder::new());
                            *first_done.write().unwrap() = Some(temper_core::PromiseBuilder::new());
                            *second_done.write().unwrap() =
                                Some(temper_core::PromiseBuilder::new());
                            crate::support::run_async({
                                let b = b.clone();
                                let first_done = first_done.clone();
                                Arc::new(move || {
                                    let case_index: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
                                    let v: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
                                    let awaited: Arc<RwLock<Option<temper_core::Promise<i32>>>> =
                                        Arc::new(RwLock::new(None));
                                    temper_core::SafeGenerator::from_fn({
                                        let b = b.clone();
                                        let first_done = first_done.clone();
                                        let v = v.clone();
                                        let case_index = case_index.clone();
                                        let awaited = awaited.clone();
                                        Arc::new(move |generator: temper_core::SafeGenerator<()>| {
                                            let case_index_local =
                                                temper_core::read_locked(&case_index);
                                            *case_index.write().unwrap() = -1;
                                            match case_index_local {
                                                0 => {
                                                    *awaited.write().unwrap() = Some(
                                                        temper_core::read_locked(&b)
                                                            .as_ref()
                                                            .unwrap()
                                                            .promise(),
                                                    );
                                                    *case_index.write().unwrap() = 1;
                                                    crate::support::awake_upon(
                                                        temper_core::read_locked(&awaited).unwrap(),
                                                        generator.clone(),
                                                    );
                                                    Some(())
                                                }
                                                1 => {
                                                    *v.write().unwrap() =
                                                        temper_core::read_locked(&awaited)
                                                            .as_ref()
                                                            .unwrap()
                                                            .get();
                                                    temper_core::read_locked(&first_done)
                                                        .as_ref()
                                                        .unwrap()
                                                        .complete(temper_core::read_locked(&v));
                                                    None
                                                }
                                                _ => None,
                                            }
                                        })
                                    })
                                })
                            });
                            crate::support::run_async({
                                let b = b.clone();
                                let second_done = second_done.clone();
                                Arc::new(move || {
                                    let case_index2: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
                                    let v2: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
                                    let awaited2: Arc<RwLock<Option<temper_core::Promise<i32>>>> =
                                        Arc::new(RwLock::new(None));
                                    temper_core::SafeGenerator::from_fn({
                                        let b = b.clone();
                                        let second_done = second_done.clone();
                                        let v2 = v2.clone();
                                        let case_index2 = case_index2.clone();
                                        let awaited2 = awaited2.clone();
                                        Arc::new(move |generator: temper_core::SafeGenerator<()>| {
                                            let case_index_local =
                                                temper_core::read_locked(&case_index2);
                                            *case_index2.write().unwrap() = -1;
                                            match case_index_local {
                                                0 => {
                                                    *awaited2.write().unwrap() = Some(
                                                        temper_core::read_locked(&b)
                                                            .as_ref()
                                                            .unwrap()
                                                            .promise(),
                                                    );
                                                    *case_index2.write().unwrap() = 1;
                                                    crate::support::awake_upon(
                                                        temper_core::read_locked(&awaited2)
                                                            .unwrap(),
                                                        generator.clone(),
                                                    );
                                                    Some(())
                                                }
                                                1 => {
                                                    *v2.write().unwrap() =
                                                        temper_core::read_locked(&awaited2)
                                                            .as_ref()
                                                            .unwrap()
                                                            .get();
                                                    temper_core::read_locked(&second_done)
                                                        .as_ref()
                                                        .unwrap()
                                                        .complete(temper_core::read_locked(&v2));
                                                    None
                                                }
                                                _ => None,
                                            }
                                        })
                                    })
                                })
                            });
                            crate::support::run_async({
                                let b = b.clone();
                                Arc::new(move || {
                                    let case_index3: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
                                    temper_core::SafeGenerator::from_fn({
                                        let b = b.clone();
                                        let case_index3 = case_index3.clone();
                                        Arc::new(move |_generator: temper_core::SafeGenerator<()>| {
                                            let case_index_local =
                                                temper_core::read_locked(&case_index3);
                                            *case_index3.write().unwrap() = -1;
                                            if case_index_local == 0 {
                                                temper_core::read_locked(&b)
                                                    .as_ref()
                                                    .unwrap()
                                                    .complete(7);
                                                None
                                            } else {
                                                None
                                            }
                                        })
                                    })
                                })
                            });
                            *awaited3.write().unwrap() = Some(
                                temper_core::read_locked(&first_done)
                                    .as_ref()
                                    .unwrap()
                                    .promise(),
                            );
                            *case_index4.write().unwrap() = 1;
                            crate::support::awake_upon(
                                temper_core::read_locked(&awaited3).unwrap(),
                                generator2.clone(),
                            );
                            Some(())
                        }
                        1 => {
                            *first.write().unwrap() =
                                temper_core::read_locked(&awaited3).as_ref().unwrap().get();
                            *awaited4.write().unwrap() = Some(
                                temper_core::read_locked(&second_done)
                                    .as_ref()
                                    .unwrap()
                                    .promise(),
                            );
                            *case_index4.write().unwrap() = 2;
                            crate::support::awake_upon(
                                temper_core::read_locked(&awaited4).unwrap(),
                                generator2.clone(),
                            );
                            Some(())
                        }
                        2 => {
                            *second.write().unwrap() =
                                temper_core::read_locked(&awaited4).as_ref().unwrap().get();
                            println!(
                                "after complete: first got {}, second got {}",
                                temper_core::read_locked(&first),
                                temper_core::read_locked(&second)
                            );
                            None
                        }
                        _ => None,
                    }
                })
            })
        }));
    });
}
