use std::sync::{Arc, OnceLock};

#[cfg(test)]
use std::convert::Infallible;

#[cfg(test)]
use std::sync::RwLock;

#[cfg(test)]
use temper_core::ToArcString;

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

pub fn host_fails_test() {
    crate::_connected::host_fails_test()
}

#[cfg(test)]
pub(crate) fn specific(f: Arc<dyn Fn() -> Result<i32, Oops> + Send + Sync>) -> i32 {
    f().unwrap_or(-1)
}

#[cfg(test)]
pub(crate) fn parsed(text: impl ToArcString) -> Result<i32, temper_core::ParseError> {
    let text = text.to_arc_string();
    let n = temper_core::string::to_int(&text, None)?;
    let h = host_fails(1).unwrap_or_else(|e| panic!("panic\ncaused by: {e}"));
    Ok(n.wrapping_add(h))
}

#[cfg(test)]
pub(crate) fn checked(n: i32) -> Result<i32, Oops> {
    if n > 1 {
        return Err(Oops::new());
    }
    Ok(n)
}

#[cfg(test)]
pub(crate) fn counted(texts: impl temper_core::ToList<Arc<String>>) -> Arc<String> {
    let texts = texts.to_list();
    let counts: temper_core::List<i32> =
        temper_core::listed::try_map::<_, _, Arc<dyn temper_core::Failure>>(
            &texts,
            &(|t: Arc<String>| Ok(checked(temper_core::string::to_int(&t, None)?)?)),
        )
        .unwrap_or_else(|_| Arc::new(vec![]));
    Arc::new(format!(
        "[{}]",
        temper_core::listed::join(
            &counts,
            Arc::new(",".to_string()),
            &(|n: i32| Arc::new(n.to_string())),
        )
    ))
}

#[cfg(test)]
pub(crate) fn generated(
    make: Arc<dyn Fn() -> Result<temper_core::Generator<i32>, Infallible> + Send + Sync>,
) -> temper_core::Generator<i32> {
    temper_core::into_ok(make())
}

#[cfg(test)]
pub(crate) fn steps(host: bool) -> temper_core::Generator<i32> {
    generated(Arc::new(move || {
        let case_index: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
        let caught: Arc<RwLock<Option<Oops>>> = Arc::new(RwLock::new(None));
        Ok(temper_core::Generator::from_fn({
            let caught = caught.clone();
            let case_index = case_index.clone();
            Arc::new(move |_generator: temper_core::Generator<i32>| loop {
                let case_index_local = temper_core::read_locked(&case_index);
                *case_index.write().unwrap() = -1;
                match case_index_local {
                    0 => {
                        *case_index.write().unwrap() = 4;
                        return Ok(Some(0));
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
                        if (|| {
                            if host {
                                host_fails(1)?;
                            }
                            Ok::<_, Oops>(())
                        })()
                        .is_err()
                        {
                            {
                                *case_index.write().unwrap() = 2;
                                continue;
                            };
                        }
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

#[cfg(test)]
pub(crate) fn stepped(g: temper_core::Generator<i32>) -> Arc<String> {
    let _ = g.next();
    let mut failed = false;
    let mut caught: Option<temper_core::BrokenGenerator> = None;
    if let Err(failure) = (|| {
        g.next()?;
        Ok::<_, temper_core::BrokenGenerator>(())
    })() {
        caught = Some(failure.clone());
        failed = true;
    }
    if failed {
        {
            let e = caught.clone().unwrap();
            return Arc::new(format!("{}, caused by an Oops: {}", e.message(), {
                let it = temper_core::Failure::cause(&e);
                it.is_some() && temper_core::is::<Oops>(it.clone().unwrap())
            }));
        }
    }
    Arc::new("no error".to_string())
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    #[test]
    fn host_errors_are_panics() -> temper_core::Result<()> {
        crate::init(None)?;
        temper_std::init(None)?;
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        test.assert_panics(
            {
                let test = test.clone();
                Arc::new(move || {
                    let r = super::host_fails(1).unwrap_or(-1);
                    test.assert(
                        r != -1,
                        Arc::new(move || Ok(Arc::new("expected r != -1".to_string()))),
                    );
                })
            },
            Some("host error 1"),
        );
        test.assert_panics(
            {
                let test = test.clone();
                Arc::new(move || {
                    let r = super::host_fails(2).unwrap_or(-1);
                    test.assert(
                        r != -1,
                        Arc::new(move || Ok(Arc::new("expected r != -1".to_string()))),
                    );
                })
            },
            Some("host error 2"),
        );
        test.assert_panics(
            {
                let test = test.clone();
                Arc::new(move || {
                    let r = super::host_fails(3).unwrap_or(-1);
                    test.assert(
                        r != -1,
                        Arc::new(move || Ok(Arc::new("expected r != -1".to_string()))),
                    );
                })
            },
            Some("host error 3"),
        );
        work.finish();
        test.soft_fail_to_hard();
        Ok(())
    }

    #[test]
    fn host_test_failure_is_no_panic() -> temper_core::Result<()> {
        crate::init(None)?;
        temper_std::init(None)?;
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        test.assert_panics(
            Arc::new(move || {
                super::host_fails_test();
            }),
            None::<Arc<String>>,
        );
        work.finish();
        test.soft_fail_to_hard();
        Ok(())
    }

    #[test]
    fn declared_type_handler() -> temper_core::Result<()> {
        crate::init(None)?;
        temper_std::init(None)?;
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        let h = super::specific(Arc::new(move || super::host_fails(1)));
        test.assert(
            h != -1,
            Arc::new(move || Ok(Arc::new("caught".to_string()))),
        );
        work.finish();
        test.soft_fail_to_hard();
        Ok(())
    }

    #[test]
    fn parse_error_handler() -> temper_core::Result<()> {
        crate::init(None)?;
        temper_std::init(None)?;
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        let v = super::parsed("1").unwrap_or(-1);
        test.assert(
            v != -1,
            Arc::new(move || Ok(Arc::new("caught".to_string()))),
        );
        work.finish();
        test.soft_fail_to_hard();
        Ok(())
    }

    #[test]
    fn several_libraries_handler() -> temper_core::Result<()> {
        crate::init(None)?;
        temper_std::init(None)?;
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        let j = (|| {
            Ok::<_, Arc<dyn temper_core::Failure>>(
                temper_core::string::to_int("2", None)?.wrapping_add(super::host_fails(1)?),
            )
        })()
        .unwrap_or_else(|e| {
            println!("caught {}", e.message());
            -1
        });
        test.assert(
            j != -1,
            Arc::new(move || Ok(Arc::new("caught".to_string()))),
        );
        work.finish();
        test.soft_fail_to_hard();
        Ok(())
    }

    #[test]
    fn generic_call_handler() -> temper_core::Result<()> {
        crate::init(None)?;
        temper_std::init(None)?;
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        let all = Arc::new(format!(
            "{} {} {}",
            super::counted(Arc::new(vec![
                Arc::new("0".to_string()),
                Arc::new("1".to_string()),
            ])),
            super::counted(Arc::new(vec![
                Arc::new("0".to_string()),
                Arc::new("x".to_string()),
            ])),
            super::counted(Arc::new(vec![
                Arc::new("0".to_string()),
                Arc::new("9".to_string()),
            ]))
        ));
        test.assert(all.as_str() == "[0,1] [] []", {
            let all = all.clone();
            Arc::new(move || Ok(all.clone()))
        });
        let h: temper_core::List<i32> =
            temper_core::listed::try_map::<_, _, Arc<dyn temper_core::Failure>>(
                &Arc::new(vec![Arc::new("0".to_string())]),
                &(|t: Arc<String>| {
                    Ok(temper_core::string::to_int(&t, None)?.wrapping_add(super::host_fails(1)?))
                }),
            )
            .unwrap_or_else(|_| Arc::new(vec![-1]));
        test.assert(
            temper_core::ListedTrait::get(&h, 0) != -1,
            Arc::new(move || Ok(Arc::new("caught".to_string()))),
        );
        work.finish();
        test.soft_fail_to_hard();
        Ok(())
    }

    #[test]
    fn generator_step() -> temper_core::Result<()> {
        crate::init(None)?;
        temper_std::init(None)?;
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        let ours = super::stepped(super::steps(false));
        let want = Arc::new("broken generator, caused by an Oops: true".to_string());
        test.assert(ours == want, {
            let ours = ours.clone();
            Arc::new(move || Ok(ours.clone()))
        });
        let theirs = super::stepped(super::steps(true));
        test.assert(theirs.as_str() == "", {
            let theirs = theirs.clone();
            Arc::new(move || Ok(Arc::new(format!("caught: {theirs}"))))
        });
        work.finish();
        test.soft_fail_to_hard();
        Ok(())
    }
}
