use std::sync::{Arc, OnceLock};

pub(crate) fn init() -> temper_core::Result<()> {
    static INIT_ONCE: OnceLock<temper_core::Result<()>> = OnceLock::new();
    INIT_ONCE
        .get_or_init(|| {
            println!("before");
            let d: temper_core::List<i32> =
                temper_core::listed::try_map::<_, _, Arc<dyn temper_core::Failure>>(
                    &Arc::new(vec![Arc::new("zero".to_string())]),
                    &(|t: Arc<String>| Ok(divided(count_errors::parse_count(t.clone())?)?)),
                )
                .unwrap_or_else(|_| Arc::new(vec![-1]));
            println!("after {}", temper_core::ListedTrait::get(&d, 0));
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

pub(crate) fn divided(n: i32) -> Result<i32, Oops> {
    if n < 0 {
        return Err(Oops::new());
    }
    Ok(10i32.wrapping_div(n))
}
