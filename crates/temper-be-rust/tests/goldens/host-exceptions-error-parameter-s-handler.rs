use std::sync::{Arc, OnceLock};

pub(crate) fn init() -> temper_core::Result<()> {
    static INIT_ONCE: OnceLock<temper_core::Result<()>> = OnceLock::new();
    INIT_ONCE
        .get_or_init(|| {
            println!("before");
            let g = attempt::<Oops>(Arc::new(move || host_fails(1)));
            println!("after {g}");
            let h = host_fails(1).unwrap_or(-2);
            println!("after {h}");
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

pub(crate) fn said(e: Arc<dyn temper_core::Failure>) -> Arc<String> {
    Arc::new(format!("{}, caused by {}", e.message(), {
        let subject = {
            let subject = temper_core::Failure::cause(&*e);
            subject.as_ref().map(|subject| subject.message())
        };
        subject
            .clone()
            .unwrap_or_else(|| Arc::new("nothing".to_string()))
    }))
}

pub fn attempt<E: temper_core::Failure + Clone + Send + Sync + 'static>(
    f: Arc<dyn Fn() -> Result<i32, E> + Send + Sync>,
) -> i32 {
    f().unwrap_or_else(|e| {
        println!("caught {}", said(temper_core::failure::failure(e.clone())));
        -1
    })
}
