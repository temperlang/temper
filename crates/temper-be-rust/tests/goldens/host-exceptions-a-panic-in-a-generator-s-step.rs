use std::sync::{Arc, OnceLock, RwLock};

pub(crate) fn init() -> temper_core::Result<()> {
    static INIT_ONCE: OnceLock<temper_core::Result<()>> = OnceLock::new();
    INIT_ONCE
        .get_or_init(|| {
            println!("before");
            let out_of_bounds: temper_core::Generator<i32> = generated(Arc::new(move || {
                let case_index: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
                let ls: Arc<RwLock<Option<temper_core::List<i32>>>> = Arc::new(RwLock::new(None));
                let caught: Arc<RwLock<Option<Oops>>> = Arc::new(RwLock::new(None));
                temper_core::Generator::from_fn({
                    let ls = ls.clone();
                    let caught = caught.clone();
                    let case_index = case_index.clone();
                    Arc::new(move |_generator: temper_core::Generator<i32>| loop {
                        let case_index_local = temper_core::read_locked(&case_index);
                        *case_index.write().unwrap() = -1;
                        match case_index_local {
                            0 => {
                                *ls.write().unwrap() = Some(Arc::new(vec![1]));
                                *case_index.write().unwrap() = 4;
                            }
                            1 => {
                                return Err(temper_core::with_cause(
                                    temper_core::BrokenGenerator::new(),
                                    temper_core::read_locked(&caught).unwrap(),
                                ));
                            }
                            2 => {
                                *case_index.write().unwrap() = 3;
                                return Ok(Some(-1));
                            }
                            3 => {
                                if let Err(failure) = Err::<(), Oops>(Oops::new()) {
                                    *caught.write().unwrap() = Some(failure.clone());
                                    *case_index.write().unwrap() = 1;
                                    continue;
                                }
                            }
                            4 => {
                                *case_index.write().unwrap() = 5;
                                return Ok(Some(temper_core::ListedTrait::get(
                                    temper_core::read_locked(&ls).as_ref().unwrap(),
                                    0,
                                )));
                            }
                            5 => {
                                *case_index.write().unwrap() = 6;
                                return Ok(Some(temper_core::ListedTrait::get(
                                    temper_core::read_locked(&ls).as_ref().unwrap(),
                                    5,
                                )));
                            }
                            6 => {
                                if Err::<(), Oops>(Oops::new()).is_err() {
                                    {
                                        *case_index.write().unwrap() = 2;
                                        continue;
                                    };
                                }
                            }
                            _ => {
                                return Ok(None);
                            }
                        }
                    })
                })
            }));
            let _ = out_of_bounds.next();
            let r: Option<Option<i32>> =
                (|| Ok::<_, temper_core::BrokenGenerator>(Some(out_of_bounds.next()?)))()
                    .unwrap_or_else(|e| {
                        println!("caught {}", e.message());
                        None
                    });
            println!("after {}", r.is_none());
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

pub(crate) fn generated(
    make: Arc<dyn Fn() -> temper_core::Generator<i32> + Send + Sync>,
) -> temper_core::Generator<i32> {
    make()
}
