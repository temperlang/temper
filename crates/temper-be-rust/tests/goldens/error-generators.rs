use std::convert::Infallible;
use std::sync::{Arc, OnceLock, RwLock};

pub(crate) fn init() -> temper_core::Result<()> {
    static INIT_ONCE: OnceLock<temper_core::Result<()>> = OnceLock::new();
    INIT_ONCE
        .get_or_init(|| {
            println!("{}", take(up_to(3), 9));
            let one: temper_core::Generator<i32> = up_to(1);
            println!("{}", take(one.clone(), 9));
            println!("{}", take(one.clone(), 9));
            println!("{}", take(squares(10), 9));
            println!("{}", take(temper_core::Generator::from(count(2)), 9));
            println!(
                "{}",
                take(
                    generated(Arc::new(move || {
                        let case_index: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
                        Ok(temper_core::Generator::from_fn({
                            let case_index = case_index.clone();
                            Arc::new(move |_generator: temper_core::Generator<i32>| {
                                let case_index_local = temper_core::read_locked(&case_index);
                                *case_index.write().unwrap() = -1;
                                if case_index_local == 0 {
                                    *case_index.write().unwrap() = -1;
                                    Ok(Some(5))
                                } else {
                                    Ok(None)
                                }
                            })
                        }))
                    })),
                    9,
                )
            );
            println!("{}", first_two(count(1)));
            println!("{}", take(doubled(up_to(2)), 9));
            println!(
                "{}",
                take(doubled(temper_core::Generator::from(count(2))), 9)
            );
            READY
                .set(temper_core::PromiseBuilder::new())
                .unwrap_or_else(|_| panic!());
            crate::support::run_async(Arc::new(move || {
                let case_index: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
                let e2: Arc<RwLock<Option<Late>>> = Arc::new(RwLock::new(None));
                let e: Arc<RwLock<Option<TooBig>>> = Arc::new(RwLock::new(None));
                let awaited: Arc<RwLock<Option<temper_core::Promise<i32>>>> =
                    Arc::new(RwLock::new(None));
                temper_core::SafeGenerator::from_fn({
                    let e = e.clone();
                    let e2 = e2.clone();
                    let case_index = case_index.clone();
                    let awaited = awaited.clone();
                    Arc::new(move |generator: temper_core::SafeGenerator<()>| loop {
                        let case_index_local = temper_core::read_locked(&case_index);
                        *case_index.write().unwrap() = -1;
                        match case_index_local {
                            0 => {
                                if let Err(failure) = (|| {
                                    too_big(16)?;
                                    Ok::<_, TooBig>(())
                                })() {
                                    *e.write().unwrap() = Some(failure.clone());
                                    *case_index.write().unwrap() = 2;
                                    continue;
                                }
                                *case_index.write().unwrap() = -1;
                            }
                            1 => {
                                println!(
                                    "awaited: {}",
                                    why(temper_core::failure::failure(
                                        temper_core::read_locked(&e2).unwrap(),
                                    ))
                                );
                                *case_index.write().unwrap() = -1;
                            }
                            2 => {
                                *awaited.write().unwrap() = Some(ready().promise());
                                *case_index.write().unwrap() = 4;
                                crate::support::awake_upon(
                                    temper_core::read_locked(&awaited).unwrap(),
                                    generator.clone(),
                                );
                                return Some(());
                            }
                            3 => {
                                if let Err(failure) = Err::<(), Late>(temper_core::with_cause(
                                    Late::new(),
                                    temper_core::read_locked(&e).unwrap(),
                                )) {
                                    *e2.write().unwrap() = Some(failure.clone());
                                    *case_index.write().unwrap() = 1;
                                    continue;
                                }
                            }
                            4 => {
                                if (|| {
                                    temper_core::read_locked(&awaited).as_ref().unwrap().get()?;
                                    Ok::<_, temper_core::BrokenPromise>(())
                                })()
                                .is_err()
                                {
                                    {
                                        *case_index.write().unwrap() = 3;
                                        continue;
                                    };
                                }
                                *case_index.write().unwrap() = 3;
                            }
                            _ => {
                                return None;
                            }
                        }
                    })
                })
            }));
            ready().complete(1);
            Ok(())
        })
        .clone()
}

#[derive(Clone, Debug)]
pub(crate) enum ErrorGeneratorsError {
    TooBig(TooBig),
    Late(Late),
}

temper_core::impl_failure_enum!(ErrorGeneratorsError, TooBig(TooBig), Late(Late));

struct TooBigStruct {
    n: i32,
    cause: temper_core::Cause,
}

#[derive(Clone)]
pub(crate) struct TooBig(Arc<TooBigStruct>);

impl TooBig {
    pub fn new(n: i32) -> TooBig {
        TooBig(Arc::new(TooBigStruct {
            n,
            cause: temper_core::Cause::new(),
        }))
    }

    pub fn message(&self) -> Arc<String> {
        Arc::new(format!("too big (n: {})", self.0.n))
    }
}

temper_core::impl_failure!(TooBig, message, cause);

temper_core::impl_any_value_trait!(TooBig, [ErrorGeneratorsError]);

pub(crate) fn generated<T: Clone + Send + Sync + 'static>(
    make: Arc<dyn Fn() -> Result<temper_core::Generator<T>, Infallible> + Send + Sync>,
) -> temper_core::Generator<T> {
    temper_core::into_ok(make())
}

pub(crate) fn safely<T: Clone + Send + Sync + 'static>(
    make: Arc<dyn Fn() -> Result<temper_core::SafeGenerator<T>, Infallible> + Send + Sync>,
) -> temper_core::SafeGenerator<T> {
    temper_core::into_ok(make())
}

pub(crate) fn why(e: Arc<dyn temper_core::Failure>) -> Arc<String> {
    let mine = if temper_core::is::<TooBig>(e.clone()) {
        Arc::new(format!(
            "too big {}",
            temper_core::cast::<TooBig>(e.clone()).unwrap().0.n
        ))
    } else {
        e.message()
    };
    let cause = temper_core::Failure::cause(&e);
    if let Some(cause) = &cause {
        Arc::new(format!("{mine}: {}", why(cause.clone())))
    } else {
        mine.clone()
    }
}

pub(crate) fn take(g: temper_core::Generator<i32>, n: i32) -> Arc<String> {
    let taken: temper_core::ListBuilder<Arc<String>> = temper_core::listed::new_builder();
    while temper_core::ListedTrait::len(&taken) < n {
        let mut failed = false;
        let mut caught: Option<temper_core::BrokenGenerator> = None;
        let mut held: Option<Option<i32>> = None;
        if let Err(failure) = (|| {
            held = Some(g.next()?);
            Ok::<_, temper_core::BrokenGenerator>(())
        })() {
            caught = Some(failure.clone());
            failed = true;
        }
        let r: Option<i32> = if failed {
            let e = caught.clone().unwrap();
            return Arc::new(format!(
                "{} {}",
                temper_core::listed::join(
                    &taken,
                    Arc::new(" ".to_string()),
                    &(|s: Arc<String>| s.clone()),
                ),
                why(temper_core::failure::failure(e.clone()))
            ));
        } else {
            held.unwrap()
        };
        if let Some(r) = r {
            temper_core::listed::add(&taken, Arc::new(r.to_string()), None);
        } else {
            temper_core::listed::add(&taken, Arc::new("done".to_string()), None);
            break;
        }
    }
    temper_core::listed::join(
        &taken,
        Arc::new(" ".to_string()),
        &(|s: Arc<String>| s.clone()),
    )
}

pub(crate) fn up_to(limit: i32) -> temper_core::Generator<i32> {
    generated(Arc::new(move || {
        let case_index: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
        let i: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
        let caught: Arc<RwLock<Option<TooBig>>> = Arc::new(RwLock::new(None));
        Ok(temper_core::Generator::from_fn({
            let i = i.clone();
            let caught = caught.clone();
            let case_index = case_index.clone();
            Arc::new(move |_generator: temper_core::Generator<i32>| loop {
                let case_index_local = temper_core::read_locked(&case_index);
                *case_index.write().unwrap() = -1;
                match case_index_local {
                    0 => {
                        *i.write().unwrap() = 1;
                        *case_index.write().unwrap() = 2;
                    }
                    1 => {
                        return Err(temper_core::with_cause(
                            temper_core::BrokenGenerator::new(),
                            temper_core::read_locked(&caught).unwrap(),
                        ));
                    }
                    2 => {
                        if let Err(failure) = (|| {
                            if temper_core::read_locked(&i) > limit {
                                return Err(TooBig::new(temper_core::read_locked(&i)));
                            }
                            Ok::<_, TooBig>(())
                        })() {
                            *caught.write().unwrap() = Some(failure.clone());
                            *case_index.write().unwrap() = 1;
                            continue;
                        }
                        *case_index.write().unwrap() = 3;
                        return Ok(Some(temper_core::read_locked(&i)));
                    }
                    3 => {
                        *i.write().unwrap() = temper_core::read_locked(&i).wrapping_add(1);
                        *case_index.write().unwrap() = 2;
                    }
                    _ => {
                        return Ok(None);
                    }
                }
            })
        }))
    }))
}

pub(crate) fn checked(n: i32, limit: i32) -> Result<i32, TooBig> {
    if n > limit {
        return Err(TooBig::new(n));
    }
    Ok(n)
}

pub(crate) fn squares(limit: i32) -> temper_core::Generator<i32> {
    generated(Arc::new(move || {
        let case_index: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
        let i: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
        let caught: Arc<RwLock<Option<TooBig>>> = Arc::new(RwLock::new(None));
        let t: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
        Ok(temper_core::Generator::from_fn({
            let i = i.clone();
            let caught = caught.clone();
            let case_index = case_index.clone();
            let t = t.clone();
            Arc::new(move |_generator: temper_core::Generator<i32>| loop {
                let case_index_local = temper_core::read_locked(&case_index);
                *case_index.write().unwrap() = -1;
                match case_index_local {
                    0 => {
                        *case_index.write().unwrap() = 2;
                        return Ok(Some(checked(50, limit).unwrap_or(0)));
                    }
                    1 => {
                        return Err(temper_core::with_cause(
                            temper_core::BrokenGenerator::new(),
                            temper_core::read_locked(&caught).unwrap(),
                        ));
                    }
                    2 => {
                        *i.write().unwrap() = 1;
                        *case_index.write().unwrap() = 3;
                    }
                    3 => {
                        if let Err(failure) = (|| {
                            *t.write().unwrap() = checked(
                                temper_core::read_locked(&i)
                                    .wrapping_mul(temper_core::read_locked(&i)),
                                limit,
                            )?;
                            Ok::<_, TooBig>(())
                        })() {
                            *caught.write().unwrap() = Some(failure.clone());
                            *case_index.write().unwrap() = 1;
                            continue;
                        }
                        *case_index.write().unwrap() = 4;
                        return Ok(Some(temper_core::read_locked(&t)));
                    }
                    4 => {
                        *i.write().unwrap() = temper_core::read_locked(&i).wrapping_add(1);
                        *case_index.write().unwrap() = 3;
                    }
                    _ => {
                        return Ok(None);
                    }
                }
            })
        }))
    }))
}

pub(crate) fn count(n: i32) -> temper_core::SafeGenerator<i32> {
    safely(Arc::new(move || {
        let case_index: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
        let i: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
        Ok(temper_core::SafeGenerator::from_fn({
            let i = i.clone();
            let case_index = case_index.clone();
            Arc::new(move |_generator: temper_core::SafeGenerator<i32>| loop {
                let case_index_local = temper_core::read_locked(&case_index);
                *case_index.write().unwrap() = -1;
                match case_index_local {
                    0 => {
                        *i.write().unwrap() = 1;
                        *case_index.write().unwrap() = 1;
                    }
                    1 => {
                        if temper_core::read_locked(&i) <= n {
                            *case_index.write().unwrap() = 2;
                        } else {
                            *case_index.write().unwrap() = -1;
                        }
                    }
                    2 => {
                        *case_index.write().unwrap() = 3;
                        return Some(temper_core::read_locked(&i));
                    }
                    3 => {
                        *i.write().unwrap() = temper_core::read_locked(&i).wrapping_add(1);
                        *case_index.write().unwrap() = 1;
                    }
                    _ => {
                        return None;
                    }
                }
            })
        }))
    }))
}

pub(crate) fn shown(r: Option<i32>) -> Arc<String> {
    if let Some(r) = r {
        Arc::new(r.to_string())
    } else {
        Arc::new("done".to_string())
    }
}

pub(crate) fn first_two(g: temper_core::SafeGenerator<i32>) -> Arc<String> {
    let a = shown(g.next_safe());
    let b = (|| {
        Ok::<_, temper_core::BrokenGenerator>(shown(
            temper_core::Generator::from(g.clone()).next()?,
        ))
    })()
    .unwrap_or_else(|_| Arc::new("failed".to_string()));
    Arc::new(format!("{a} {b}"))
}

pub(crate) fn doubled(inner: temper_core::Generator<i32>) -> temper_core::Generator<i32> {
    generated({
        let inner = inner.clone();
        Arc::new(move || {
            let case_index: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
            let r: Arc<RwLock<Option<Option<i32>>>> = Arc::new(RwLock::new(None));
            let caught: Arc<RwLock<Option<temper_core::BrokenGenerator>>> =
                Arc::new(RwLock::new(None));
            Ok(temper_core::Generator::from_fn({
                let inner = inner.clone();
                let r = r.clone();
                let caught = caught.clone();
                let case_index = case_index.clone();
                Arc::new(move |_generator: temper_core::Generator<i32>| loop {
                    let case_index_local = temper_core::read_locked(&case_index);
                    *case_index.write().unwrap() = -1;
                    match case_index_local {
                        0 => {
                            *case_index.write().unwrap() = 2;
                        }
                        1 => {
                            return Err(temper_core::with_cause(
                                temper_core::BrokenGenerator::new(),
                                temper_core::read_locked(&caught).unwrap(),
                            ));
                        }
                        2 => {
                            if let Err(failure) = (|| {
                                *r.write().unwrap() = Some(inner.next()?);
                                if temper_core::read_locked(&r).unwrap().is_some() {
                                    *case_index.write().unwrap() = 3;
                                } else {
                                    *case_index.write().unwrap() = -1;
                                }
                                Ok::<_, temper_core::BrokenGenerator>(())
                            })() {
                                *caught.write().unwrap() = Some(failure.clone());
                                *case_index.write().unwrap() = 1;
                                continue;
                            }
                        }
                        3 => {
                            *case_index.write().unwrap() = 2;
                            return Ok(Some(
                                temper_core::read_locked(&r)
                                    .unwrap()
                                    .unwrap()
                                    .wrapping_mul(2),
                            ));
                        }
                        _ => {
                            return Ok(None);
                        }
                    }
                })
            }))
        })
    })
}

struct LateStruct {
    cause: temper_core::Cause,
}

#[derive(Clone)]
pub(crate) struct Late(Arc<LateStruct>);

impl Late {
    pub fn new() -> Late {
        Late(Arc::new(LateStruct {
            cause: temper_core::Cause::new(),
        }))
    }

    pub fn message(&self) -> Arc<String> {
        Arc::new("late".to_string())
    }
}

temper_core::impl_failure!(Late, message, cause);

temper_core::impl_any_value_trait!(Late, [ErrorGeneratorsError]);

pub(crate) fn too_big(n: i32) -> Result<i32, TooBig> {
    Err(TooBig::new(n))
}

static READY: OnceLock<temper_core::PromiseBuilder<i32>> = OnceLock::new();

pub(crate) fn ready() -> temper_core::PromiseBuilder<i32> {
    crate::support::initialized(|| READY.get()).clone()
}
