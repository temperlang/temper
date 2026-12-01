use std::sync::{Arc, OnceLock};

pub(crate) fn init() -> temper_core::Result<()> {
    static INIT_ONCE: OnceLock<temper_core::Result<()>> = OnceLock::new();
    INIT_ONCE
        .get_or_init(|| {
            println!("before");
            println!(
                "counted {}",
                counted(Arc::new(vec![
                    Arc::new("zero".to_string()),
                    Arc::new("zero".to_string()),
                ]))
            );
            println!(
                "counted {}",
                counted(Arc::new(vec![
                    Arc::new("zero".to_string()),
                    Arc::new("nine".to_string()),
                ]))
            );
            println!(
                "counted {}",
                counted(Arc::new(vec![Arc::new("two".to_string())]))
            );
            let h: temper_core::List<i32> =
                temper_core::listed::try_map::<_, _, Arc<dyn temper_core::Failure>>(
                    &Arc::new(vec![Arc::new("zero".to_string())]),
                    &(|t: Arc<String>| {
                        Ok(count_errors::parse_count(t.clone())?.wrapping_add(host_fails(1)?))
                    }),
                )
                .unwrap_or_else(|_| Arc::new(vec![-1]));
            println!("after {}", temper_core::ListedTrait::get(&h, 0));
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

pub(crate) fn checked(n: i32) -> Result<i32, Oops> {
    if n > 1 {
        return Err(Oops::new());
    }
    Ok(n)
}

pub(crate) fn counted(texts: impl temper_core::ToList<Arc<String>>) -> Arc<String> {
    let texts = texts.to_list();
    let counts: temper_core::List<i32> =
        temper_core::listed::try_map::<_, _, Arc<dyn temper_core::Failure>>(
            &texts,
            &(|t: Arc<String>| Ok(checked(count_errors::parse_count(t.clone())?)?)),
        )
        .unwrap_or_else(|e| {
            println!("caught {}", e.message());
            Arc::new(vec![])
        });
    Arc::new(format!(
        "[{}]",
        temper_core::listed::join(
            &counts,
            Arc::new(",".to_string()),
            &(|n: i32| Arc::new(n.to_string())),
        )
    ))
}
