use std::sync::{Arc, OnceLock, RwLock};

pub(crate) fn init() -> temper_core::Result<()> {
    static INIT_ONCE: OnceLock<temper_core::Result<()>> = OnceLock::new();
    INIT_ONCE
        .get_or_init(|| {
            println!("before");
            crate::support::run_async(Arc::new(move || {
                let case_index: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
                let p: Arc<RwLock<Option<temper_core::Promise<i32>>>> = Arc::new(RwLock::new(None));
                let first: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
                let again: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
                let ours: Arc<RwLock<Option<temper_core::PromiseBuilder<i32>>>> =
                    Arc::new(RwLock::new(None));
                let o: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
                let m: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
                let e: Arc<RwLock<Option<temper_core::BrokenPromise>>> =
                    Arc::new(RwLock::new(None));
                let awaited: Arc<RwLock<Option<temper_core::Promise<i32>>>> =
                    Arc::new(RwLock::new(None));
                let e2: Arc<RwLock<Option<temper_core::BrokenPromise>>> =
                    Arc::new(RwLock::new(None));
                let awaited2: Arc<RwLock<Option<temper_core::Promise<i32>>>> =
                    Arc::new(RwLock::new(None));
                let e3: Arc<RwLock<Option<temper_core::BrokenPromise>>> =
                    Arc::new(RwLock::new(None));
                let awaited3: Arc<RwLock<Option<temper_core::Promise<i32>>>> =
                    Arc::new(RwLock::new(None));
                temper_core::SafeGenerator::from_fn({
                    let p = p.clone();
                    let first = first.clone();
                    let e = e.clone();
                    let again = again.clone();
                    let e2 = e2.clone();
                    let ours = ours.clone();
                    let o = o.clone();
                    let e3 = e3.clone();
                    let m = m.clone();
                    let case_index = case_index.clone();
                    let awaited = awaited.clone();
                    let awaited2 = awaited2.clone();
                    let awaited3 = awaited3.clone();
                    Arc::new(move |generator: temper_core::SafeGenerator<()>| loop {
                        let case_index_local = temper_core::read_locked(&case_index);
                        *case_index.write().unwrap() = -1;
                        match case_index_local {
                            0 => {
                                *p.write().unwrap() = Some(host_broken());
                                *case_index.write().unwrap() = 3;
                            }
                            1 => {
                                *first.write().unwrap() = {
                                    println!(
                                        "first caused by {}",
                                        caused(temper_core::failure::failure(
                                            temper_core::read_locked(&e).unwrap(),
                                        ))
                                    );
                                    -1
                                };
                                *case_index.write().unwrap() = 2;
                            }
                            2 => {
                                *awaited2.write().unwrap() =
                                    Some(temper_core::read_locked(&p).unwrap());
                                *case_index.write().unwrap() = 7;
                                crate::support::awake_upon(
                                    temper_core::read_locked(&awaited2).unwrap(),
                                    generator.clone(),
                                );
                                return Some(());
                            }
                            3 => {
                                *awaited.write().unwrap() =
                                    Some(temper_core::read_locked(&p).unwrap());
                                *case_index.write().unwrap() = 4;
                                crate::support::awake_upon(
                                    temper_core::read_locked(&awaited).unwrap(),
                                    generator.clone(),
                                );
                                return Some(());
                            }
                            4 => {
                                if let Err(failure) = (|| {
                                    *first.write().unwrap() = temper_core::read_locked(&awaited)
                                        .as_ref()
                                        .unwrap()
                                        .get()?;
                                    Ok::<_, temper_core::BrokenPromise>(())
                                })() {
                                    *e.write().unwrap() = Some(failure.clone());
                                    *case_index.write().unwrap() = 1;
                                    continue;
                                }
                                *case_index.write().unwrap() = 2;
                            }
                            5 => {
                                *again.write().unwrap() = {
                                    println!(
                                        "again caused by {}",
                                        caused(temper_core::failure::failure(
                                            temper_core::read_locked(&e2).unwrap(),
                                        ))
                                    );
                                    -2
                                };
                                *case_index.write().unwrap() = 6;
                            }
                            6 => {
                                println!(
                                    "after {} {}",
                                    temper_core::read_locked(&first),
                                    temper_core::read_locked(&again)
                                );
                                *ours.write().unwrap() = Some(temper_core::PromiseBuilder::new());
                                temper_core::read_locked(&ours)
                                    .as_ref()
                                    .unwrap()
                                    .break_promise();
                                *case_index.write().unwrap() = 10;
                            }
                            7 => {
                                if let Err(failure) = (|| {
                                    *again.write().unwrap() = temper_core::read_locked(&awaited2)
                                        .as_ref()
                                        .unwrap()
                                        .get()?;
                                    Ok::<_, temper_core::BrokenPromise>(())
                                })() {
                                    *e2.write().unwrap() = Some(failure.clone());
                                    *case_index.write().unwrap() = 5;
                                    continue;
                                }
                                *case_index.write().unwrap() = 6;
                            }
                            8 => {
                                *o.write().unwrap() = {
                                    println!(
                                        "ours caused by {}",
                                        caused(temper_core::failure::failure(
                                            temper_core::read_locked(&e3).unwrap(),
                                        ))
                                    );
                                    -3
                                };
                                *case_index.write().unwrap() = 9;
                            }
                            9 => {
                                println!("after {}", temper_core::read_locked(&o));
                                *m.write().unwrap() = host_fails(1).unwrap_or(-4);
                                println!("after {}", temper_core::read_locked(&m));
                                return None;
                            }
                            10 => {
                                *awaited3.write().unwrap() = Some(
                                    temper_core::read_locked(&ours).as_ref().unwrap().promise(),
                                );
                                *case_index.write().unwrap() = 11;
                                crate::support::awake_upon(
                                    temper_core::read_locked(&awaited3).unwrap(),
                                    generator.clone(),
                                );
                                return Some(());
                            }
                            11 => {
                                if let Err(failure) = (|| {
                                    *o.write().unwrap() = temper_core::read_locked(&awaited3)
                                        .as_ref()
                                        .unwrap()
                                        .get()?;
                                    Ok::<_, temper_core::BrokenPromise>(())
                                })() {
                                    *e3.write().unwrap() = Some(failure.clone());
                                    *case_index.write().unwrap() = 8;
                                    continue;
                                }
                                *case_index.write().unwrap() = 9;
                            }
                            _ => {
                                return None;
                            }
                        }
                    })
                })
            }));
            Ok(())
        })
        .clone()
}

#[derive(Clone, Debug)]
#[non_exhaustive]
pub enum OopsError {
    Oops(Oops),
}

temper_core::impl_failure_enum!(OopsError, Oops(Oops));

struct OopsStruct {
    cause: temper_core::Cause,
}

#[derive(Clone)]
pub struct Oops(Arc<OopsStruct>);

impl Oops {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Oops {
        Oops(Arc::new(OopsStruct {
            cause: temper_core::Cause::new(),
        }))
    }

    pub fn message(&self) -> Arc<String> {
        Arc::new("oops".to_string())
    }
}

temper_core::impl_failure!(Oops, message, cause);

temper_core::impl_any_value_trait!(Oops, [OopsError]);

pub fn host_fails(n: i32) -> Result<i32, Oops> {
    crate::_connected::host_fails(n)
}

pub fn specific(f: Arc<dyn Fn() -> Result<i32, Oops> + Send + Sync>) -> i32 {
    f().unwrap_or(-1)
}

pub fn host_broken() -> temper_core::Promise<i32> {
    crate::_connected::host_broken()
}

pub(crate) fn caused(e: Arc<dyn temper_core::Failure>) -> Arc<String> {
    let subject = {
        let subject = temper_core::Failure::cause(&*e);
        subject.as_ref().map(|subject| subject.message())
    };
    subject
        .clone()
        .unwrap_or_else(|| Arc::new("nothing".to_string()))
}
