use std::sync::{Arc, OnceLock, RwLock};

pub(crate) fn init() -> temper_core::Result<()> {
    static INIT_ONCE: OnceLock<temper_core::Result<()>> = OnceLock::new();
    INIT_ONCE
        .get_or_init(|| {
            println!("before");
            println!("{}", stepped(steps(false)));
            println!("{}", stepped(steps(true)));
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

pub(crate) fn steps(host: bool) -> temper_core::Generator<i32> {
    generated(Arc::new(move || {
        let case_index: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
        temper_core::Generator::from_fn({
            let case_index = case_index.clone();
            Arc::new(move |_generator: temper_core::Generator<i32>| loop {
                let case_index_local = temper_core::read_locked(&case_index);
                *case_index.write().unwrap() = -1;
                match case_index_local {
                    0 => {
                        if host {
                            *case_index.write().unwrap() = 1;
                        } else {
                            *case_index.write().unwrap() = 2;
                        }
                    }
                    1 => {
                        *case_index.write().unwrap() = 2;
                        return Ok(Some(host_fails(1)?));
                    }
                    2 => {
                        return Err(Oops::new().into());
                    }
                    _ => {
                        return Ok(None);
                    }
                }
            })
        })
    }))
}

pub(crate) fn stepped(g: temper_core::Generator<i32>) -> Arc<String> {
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
