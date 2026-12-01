use std::sync::{Arc, OnceLock, RwLock};

pub(crate) fn init() {
    static INIT_ONCE: OnceLock<()> = OnceLock::new();
    INIT_ONCE.get_or_init(|| {
        crate::support::run_async(Arc::new(move || {
            let case_index4: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
            let b: Arc<RwLock<Option<temper_core::PromiseBuilder<Arc<String>>>>> =
                Arc::new(RwLock::new(None));
            let b2: Arc<RwLock<Option<temper_core::PromiseBuilder<Arc<String>>>>> =
                Arc::new(RwLock::new(None));
            let b3: Arc<RwLock<Option<temper_core::PromiseBuilder<Arc<String>>>>> =
                Arc::new(RwLock::new(None));
            let a: Arc<RwLock<Option<temper_core::PromiseBuilder<()>>>> =
                Arc::new(RwLock::new(None));
            let b4: Arc<RwLock<Option<temper_core::PromiseBuilder<()>>>> =
                Arc::new(RwLock::new(None));
            let b5: Arc<RwLock<Option<temper_core::PromiseBuilder<Arc<String>>>>> =
                Arc::new(RwLock::new(None));
            let t: Arc<RwLock<Arc<String>>> = Arc::new(RwLock::new(Arc::new(String::new())));
            let awaited2: Arc<RwLock<Option<temper_core::Promise<Arc<String>>>>> =
                Arc::new(RwLock::new(None));
            let t2: Arc<RwLock<Arc<String>>> = Arc::new(RwLock::new(Arc::new(String::new())));
            let awaited3: Arc<RwLock<Option<temper_core::Promise<Arc<String>>>>> =
                Arc::new(RwLock::new(None));
            let t3: Arc<RwLock<Arc<String>>> = Arc::new(RwLock::new(Arc::new(String::new())));
            let awaited4: Arc<RwLock<Option<temper_core::Promise<Arc<String>>>>> =
                Arc::new(RwLock::new(None));
            let t4: Arc<RwLock<Arc<String>>> = Arc::new(RwLock::new(Arc::new(String::new())));
            let awaited5: Arc<RwLock<Option<temper_core::Promise<Arc<String>>>>> =
                Arc::new(RwLock::new(None));
            let awaited6: Arc<RwLock<Option<temper_core::Promise<()>>>> =
                Arc::new(RwLock::new(None));
            let t5: Arc<RwLock<Arc<String>>> = Arc::new(RwLock::new(Arc::new(String::new())));
            let awaited7: Arc<RwLock<Option<temper_core::Promise<Arc<String>>>>> =
                Arc::new(RwLock::new(None));
            temper_core::SafeGenerator::from_fn({
                let b = b.clone();
                let b2 = b2.clone();
                let b3 = b3.clone();
                let a = a.clone();
                let b4 = b4.clone();
                let b5 = b5.clone();
                let case_index4 = case_index4.clone();
                let t = t.clone();
                let awaited2 = awaited2.clone();
                let t2 = t2.clone();
                let awaited3 = awaited3.clone();
                let t3 = t3.clone();
                let awaited4 = awaited4.clone();
                let t4 = t4.clone();
                let awaited5 = awaited5.clone();
                let awaited6 = awaited6.clone();
                let t5 = t5.clone();
                let awaited7 = awaited7.clone();
                Arc::new(move |generator2: temper_core::SafeGenerator<()>| {
                    let case_index_local = temper_core::read_locked(&case_index4);
                    *case_index4.write().unwrap() = -1;
                    match case_index_local {
                        0 => {
                            *b.write().unwrap() = Some(temper_core::PromiseBuilder::new());
                            temper_core::read_locked(&b)
                                .as_ref()
                                .unwrap()
                                .complete(Arc::new("Completed synchronously".to_string()));
                            *awaited2.write().unwrap() =
                                Some(temper_core::read_locked(&b).as_ref().unwrap().promise());
                            *case_index4.write().unwrap() = 1;
                            crate::support::awake_upon(
                                temper_core::read_locked(&awaited2).unwrap(),
                                generator2.clone(),
                            );
                            Some(())
                        }
                        1 => {
                            *t.write().unwrap() =
                                temper_core::read_locked(&awaited2).as_ref().unwrap().get();
                            println!("{}", temper_core::read_locked(&t));
                            *b2.write().unwrap() = Some(temper_core::PromiseBuilder::new());
                            crate::support::run_async({
                                let b2 = b2.clone();
                                Arc::new(move || {
                                    let case_index: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
                                    temper_core::SafeGenerator::from_fn({
                                        let b2 = b2.clone();
                                        let case_index = case_index.clone();
                                        Arc::new(move |_generator: temper_core::SafeGenerator<()>| {
                                            let case_index_local =
                                                temper_core::read_locked(&case_index);
                                            *case_index.write().unwrap() = -1;
                                            if case_index_local == 0 {
                                                temper_core::read_locked(&b2)
                                                    .as_ref()
                                                    .unwrap()
                                                    .complete(Arc::new(
                                                        "Completed asynchronously".to_string(),
                                                    ));
                                                None
                                            } else {
                                                None
                                            }
                                        })
                                    })
                                })
                            });
                            *awaited3.write().unwrap() =
                                Some(temper_core::read_locked(&b2).as_ref().unwrap().promise());
                            *case_index4.write().unwrap() = 2;
                            crate::support::awake_upon(
                                temper_core::read_locked(&awaited3).unwrap(),
                                generator2.clone(),
                            );
                            Some(())
                        }
                        2 => {
                            *t2.write().unwrap() =
                                temper_core::read_locked(&awaited3).as_ref().unwrap().get();
                            println!("{}", temper_core::read_locked(&t2));
                            *b3.write().unwrap() = Some(temper_core::PromiseBuilder::new());
                            temper_core::read_locked(&b3)
                                .as_ref()
                                .unwrap()
                                .complete(Arc::new("Worth doing twice".to_string()));
                            *awaited4.write().unwrap() =
                                Some(temper_core::read_locked(&b3).as_ref().unwrap().promise());
                            *case_index4.write().unwrap() = 3;
                            crate::support::awake_upon(
                                temper_core::read_locked(&awaited4).unwrap(),
                                generator2.clone(),
                            );
                            Some(())
                        }
                        3 => {
                            *t3.write().unwrap() =
                                temper_core::read_locked(&awaited4).as_ref().unwrap().get();
                            println!("{}", temper_core::read_locked(&t3));
                            *awaited5.write().unwrap() =
                                Some(temper_core::read_locked(&b3).as_ref().unwrap().promise());
                            *case_index4.write().unwrap() = 4;
                            crate::support::awake_upon(
                                temper_core::read_locked(&awaited5).unwrap(),
                                generator2.clone(),
                            );
                            Some(())
                        }
                        4 => {
                            *t4.write().unwrap() =
                                temper_core::read_locked(&awaited5).as_ref().unwrap().get();
                            println!("{}", temper_core::read_locked(&t4));
                            *a.write().unwrap() = Some(temper_core::PromiseBuilder::new());
                            *b4.write().unwrap() = Some(temper_core::PromiseBuilder::new());
                            crate::support::run_async({
                                let a = a.clone();
                                let b4 = b4.clone();
                                Arc::new(move || {
                                    let case_index2: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
                                    let awaited: Arc<RwLock<Option<temper_core::Promise<()>>>> =
                                        Arc::new(RwLock::new(None));
                                    temper_core::SafeGenerator::from_fn({
                                        let a = a.clone();
                                        let b4 = b4.clone();
                                        let case_index2 = case_index2.clone();
                                        let awaited = awaited.clone();
                                        Arc::new(move |generator: temper_core::SafeGenerator<()>| {
                                            let case_index_local =
                                                temper_core::read_locked(&case_index2);
                                            *case_index2.write().unwrap() = -1;
                                            match case_index_local {
                                                0 => {
                                                    *awaited.write().unwrap() = Some(
                                                        temper_core::read_locked(&b4)
                                                            .as_ref()
                                                            .unwrap()
                                                            .promise(),
                                                    );
                                                    *case_index2.write().unwrap() = 1;
                                                    crate::support::awake_upon(
                                                        temper_core::read_locked(&awaited).unwrap(),
                                                        generator.clone(),
                                                    );
                                                    Some(())
                                                }
                                                1 => {
                                                    temper_core::read_locked(&awaited)
                                                        .as_ref()
                                                        .unwrap()
                                                        .get();
                                                    println!("After");
                                                    temper_core::read_locked(&a)
                                                        .as_ref()
                                                        .unwrap()
                                                        .complete(());
                                                    None
                                                }
                                                _ => None,
                                            }
                                        })
                                    })
                                })
                            });
                            crate::support::run_async({
                                let b4 = b4.clone();
                                Arc::new(move || {
                                    let case_index3: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
                                    temper_core::SafeGenerator::from_fn({
                                        let b4 = b4.clone();
                                        let case_index3 = case_index3.clone();
                                        Arc::new(move |_generator: temper_core::SafeGenerator<()>| {
                                            let case_index_local =
                                                temper_core::read_locked(&case_index3);
                                            *case_index3.write().unwrap() = -1;
                                            if case_index_local == 0 {
                                                println!("Before");
                                                temper_core::read_locked(&b4)
                                                    .as_ref()
                                                    .unwrap()
                                                    .complete(());
                                                None
                                            } else {
                                                None
                                            }
                                        })
                                    })
                                })
                            });
                            *awaited6.write().unwrap() =
                                Some(temper_core::read_locked(&a).as_ref().unwrap().promise());
                            *case_index4.write().unwrap() = 5;
                            crate::support::awake_upon(
                                temper_core::read_locked(&awaited6).unwrap(),
                                generator2.clone(),
                            );
                            Some(())
                        }
                        5 => {
                            temper_core::read_locked(&awaited6).as_ref().unwrap().get();
                            println!("What is your favourite colour?");
                            *b5.write().unwrap() = Some(temper_core::PromiseBuilder::new());
                            temper_core::read_locked(&b5)
                                .as_ref()
                                .unwrap()
                                .complete(Arc::new("Blue".to_string()));
                            temper_core::read_locked(&b5)
                                .as_ref()
                                .unwrap()
                                .complete(Arc::new("No, yell...".to_string()));
                            *awaited7.write().unwrap() =
                                Some(temper_core::read_locked(&b5).as_ref().unwrap().promise());
                            *case_index4.write().unwrap() = 6;
                            crate::support::awake_upon(
                                temper_core::read_locked(&awaited7).unwrap(),
                                generator2.clone(),
                            );
                            Some(())
                        }
                        6 => {
                            *t5.write().unwrap() =
                                temper_core::read_locked(&awaited7).as_ref().unwrap().get();
                            println!("{}", temper_core::read_locked(&t5));
                            None
                        }
                        _ => None,
                    }
                })
            })
        }));
    });
}
