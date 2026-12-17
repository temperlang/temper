use std::convert::Infallible;
use std::sync::{Arc, OnceLock, RwLock};
use temper_core::ToArcString;

pub(crate) fn init() -> temper_core::Result<()> {
    static INIT_ONCE: OnceLock<temper_core::Result<()>> = OnceLock::new();
    INIT_ONCE
        .get_or_init(|| {
            println!("{}", first_cause("x"));
            println!("{}; {}", retry_cause("y", 1), retry_cause("z", 3));
            *KEPT.write().unwrap() = Some(First::new(0));
            if let Err(e) = first(5) {
                *KEPT.write().unwrap() = Some(e.clone());
            }
            FRESH.set(First::new(7)).unwrap_or_else(|_| panic!());
            if let Err(e2) = again() {
                report("again", temper_core::failure::failure(e2.clone()));
            }
            if let Err(e3) = wrapped() {
                report("wrapped", temper_core::failure::failure(e3.clone()));
            }
            if let Err(e4) = called() {
                report("called", temper_core::failure::failure(e4.clone()));
            }
            if let Err(e5) = twice() {
                report("twice", temper_core::failure::failure(e5.clone()));
            }
            if let Err(e6) = rewrapped() {
                report("rewrapped", temper_core::failure::failure(e6.clone()));
            }
            if let Err(e7) = thrown_before() {
                report("thrown before", temper_core::failure::failure(e7.clone()));
            }
            if let Err(e8) = made_before(8) {
                report("made before", temper_core::failure::failure(e8.clone()));
            }
            if let Err(e9) = made_before(9) {
                report("made before", temper_core::failure::failure(e9.clone()));
            }
            if let Err(e10) = looped(Arc::new(vec![15])) {
                report("looped", temper_core::failure::failure(e10.clone()));
            }
            if let Err(e11) = nested() {
                report("nested", temper_core::failure::failure(e11.clone()));
            }
            if let Err(e12) = after() {
                report("after", temper_core::failure::failure(e12.clone()));
            }
            if let Err(e13) = literal() {
                report("literal", temper_core::failure::failure(e13.clone()));
            }
            let g: temper_core::SafeGenerator<i32> = made(Arc::new(move || {
                let case_index: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
                let e2: Arc<RwLock<Option<Second>>> = Arc::new(RwLock::new(None));
                let e: Arc<RwLock<Option<First>>> = Arc::new(RwLock::new(None));
                Ok(temper_core::SafeGenerator::from_fn({
                    let e = e.clone();
                    let e2 = e2.clone();
                    let case_index = case_index.clone();
                    Arc::new(move |_generator: temper_core::SafeGenerator<i32>| loop {
                        let case_index_local = temper_core::read_locked(&case_index);
                        *case_index.write().unwrap() = -1;
                        match case_index_local {
                            0 => {
                                if let Err(failure) = (|| {
                                    first(17)?;
                                    Ok::<_, First>(())
                                })() {
                                    *e.write().unwrap() = Some(failure.clone());
                                    *case_index.write().unwrap() = 2;
                                    continue;
                                }
                                *case_index.write().unwrap() = -1;
                            }
                            1 => {
                                {
                                    report(
                                        "yielded",
                                        temper_core::failure::failure(
                                            temper_core::read_locked(&e2).unwrap(),
                                        ),
                                    );
                                };
                                *case_index.write().unwrap() = -1;
                            }
                            2 => {
                                *case_index.write().unwrap() = 3;
                                return Some(1);
                            }
                            3 => {
                                if let Err(failure) = Err::<(), Second>(temper_core::with_cause(
                                    Second::new(),
                                    temper_core::read_locked(&e).unwrap(),
                                )) {
                                    *e2.write().unwrap() = Some(failure.clone());
                                    *case_index.write().unwrap() = 1;
                                    continue;
                                }
                            }
                            _ => {
                                return None;
                            }
                        }
                    })
                }))
            }));
            g.next_safe();
            g.next_safe();
            Ok(())
        })
        .clone()
}

#[derive(Clone, Debug)]
#[non_exhaustive]
#[allow(private_interfaces)]
pub enum ErrorCausesError {
    NotFound(NotFound),
    Wrapped(Wrapped),
    Retry(Retry),
    First(First),
    Second(Second),
}

temper_core::impl_failure_enum!(
    ErrorCausesError,
    NotFound(NotFound),
    Wrapped(Wrapped),
    Retry(Retry),
    First(First),
    Second(Second)
);

struct NotFoundStruct {
    key: Arc<String>,
    cause: temper_core::Cause,
}

#[derive(Clone)]
pub struct NotFound(Arc<NotFoundStruct>);

impl NotFound {
    pub fn new(key: impl ToArcString) -> NotFound {
        let key = key.to_arc_string();
        NotFound(Arc::new(NotFoundStruct {
            key,
            cause: temper_core::Cause::new(),
        }))
    }

    pub fn message(&self) -> Arc<String> {
        Arc::new(format!("not found (key: {})", self.0.key))
    }

    pub fn key(&self) -> Arc<String> {
        self.0.key.clone()
    }
}

temper_core::impl_failure!(NotFound, message, cause);

temper_core::impl_any_value_trait!(NotFound, [ErrorCausesError]);

pub fn lookup(key: impl ToArcString) -> Result<i32, NotFound> {
    let key = key.to_arc_string();
    if key.as_str() == "a" {
        return Ok(1);
    }
    Err(NotFound::new(key.clone()))
}

struct WrappedStruct {
    label: Arc<String>,
    first: Option<Wrapped>,
    cause: temper_core::Cause,
}

#[derive(Clone)]
pub struct Wrapped(Arc<WrappedStruct>);

impl Wrapped {
    pub fn new(label: impl ToArcString, first: Option<Wrapped>) -> Wrapped {
        let label = label.to_arc_string();
        Wrapped(Arc::new(WrappedStruct {
            label,
            first,
            cause: temper_core::Cause::new(),
        }))
    }

    pub fn message(&self) -> Arc<String> {
        Arc::new(format!(
            "wrapped (label: {}, first: {})",
            self.0.label,
            if self.0.first.is_none() {
                "null"
            } else {
                "Wrapped"
            }
        ))
    }

    pub fn label(&self) -> Arc<String> {
        self.0.label.clone()
    }

    pub fn first(&self) -> Option<Wrapped> {
        self.0.first.clone()
    }
}

temper_core::impl_failure!(Wrapped, message, cause);

temper_core::impl_any_value_trait!(Wrapped, [ErrorCausesError]);

pub fn wrap_lookup(name: impl ToArcString) -> Result<i32, Wrapped> {
    let name = name.to_arc_string();
    lookup(name.clone()).map_err(|failure| {
        temper_core::with_cause(
            Wrapped::new("outer", Some(Wrapped::new("inner", None))),
            failure.clone(),
        )
    })
}

struct RetryStruct {
    reason: Arc<String>,
    tries: i32,
    cause: temper_core::Cause,
}

#[derive(Clone)]
pub struct Retry(Arc<RetryStruct>);

impl Retry {
    pub fn new(cause: impl ToArcString, tries: Option<i32>) -> Retry {
        let cause = cause.to_arc_string();
        let tries = tries.unwrap_or(1);
        Retry(Arc::new(RetryStruct {
            reason: Arc::new(format!("retry {cause}")),
            tries,
            cause: temper_core::Cause::new(),
        }))
    }

    pub fn message(&self) -> Arc<String> {
        Arc::new(format!(
            "retry (reason: {}, tries: {})",
            self.0.reason, self.0.tries
        ))
    }

    pub fn reason(&self) -> Arc<String> {
        self.0.reason.clone()
    }

    pub fn tries(&self) -> i32 {
        self.0.tries
    }
}

temper_core::impl_failure!(Retry, message, cause);

temper_core::impl_any_value_trait!(Retry, [ErrorCausesError]);

pub fn retried(name: impl ToArcString, n: i32) -> Result<i32, Retry> {
    let name = name.to_arc_string();
    lookup(name.clone()).or_else(|failure| {
        (|| {
            if n > 1 {
                return Err(temper_core::with_cause(
                    Retry::new(name.clone(), Some(n)),
                    failure.clone(),
                ));
            }
            Err(temper_core::with_cause(
                Retry::new(name.clone(), None),
                failure.clone(),
            ))
        })()
    })
}

pub(crate) fn first_cause(name: impl ToArcString) -> Arc<String> {
    let name = name.to_arc_string();
    (|| Ok::<_, Wrapped>(Arc::new(wrap_lookup(name.clone())?.to_string())))().unwrap_or_else(|e| {
        let first = e.0.first.clone();
        let inner =
            if first.is_some() && temper_core::Failure::cause(first.as_ref().unwrap()).is_none() {
                Arc::new("none".to_string())
            } else {
                Arc::new("some".to_string())
            };
        Arc::new(format!(
            "{} {}, {} {inner}",
            e.0.label,
            {
                let subject = {
                    let subject = temper_core::Failure::cause(&e);
                    subject.as_ref().map(|subject| subject.message())
                };
                subject
                    .clone()
                    .unwrap_or_else(|| Arc::new("none".to_string()))
            },
            {
                let subject = first.as_ref().map(|first| first.0.label.clone());
                subject.clone().unwrap_or_else(|| Arc::new("-".to_string()))
            }
        ))
    })
}

pub(crate) fn retry_cause(name: impl ToArcString, n: i32) -> Arc<String> {
    let name = name.to_arc_string();
    (|| Ok::<_, Retry>(Arc::new(retried(name.clone(), n)?.to_string())))().unwrap_or_else(|e| {
        Arc::new(format!("{} {} {}", e.0.reason, e.0.tries, {
            let subject = {
                let subject = temper_core::Failure::cause(&e);
                subject.as_ref().map(|subject| subject.message())
            };
            subject
                .clone()
                .unwrap_or_else(|| Arc::new("none".to_string()))
        }))
    })
}

struct FirstStruct {
    n: i32,
    cause: temper_core::Cause,
}

#[derive(Clone)]
pub(crate) struct First(Arc<FirstStruct>);

impl First {
    pub fn new(n: i32) -> First {
        First(Arc::new(FirstStruct {
            n,
            cause: temper_core::Cause::new(),
        }))
    }

    pub fn message(&self) -> Arc<String> {
        Arc::new(format!("first (n: {})", self.0.n))
    }
}

temper_core::impl_failure!(First, message, cause);

temper_core::impl_any_value_trait!(First, [ErrorCausesError]);

struct SecondStruct {
    cause: temper_core::Cause,
}

#[derive(Clone)]
pub(crate) struct Second(Arc<SecondStruct>);

impl Second {
    pub fn new() -> Second {
        Second(Arc::new(SecondStruct {
            cause: temper_core::Cause::new(),
        }))
    }

    pub fn message(&self) -> Arc<String> {
        Arc::new("second".to_string())
    }
}

temper_core::impl_failure!(Second, message, cause);

temper_core::impl_any_value_trait!(Second, [ErrorCausesError]);

pub(crate) fn first(n: i32) -> Result<i32, First> {
    Err(First::new(n))
}

pub(crate) fn second() -> Result<i32, Second> {
    Err(Second::new())
}

pub(crate) fn again() -> Result<i32, First> {
    first(1)
}

pub(crate) fn wrapped() -> Result<i32, ErrorCausesError> {
    Ok(first(2).map_err(|e| temper_core::with_cause(Second::new(), e.clone()))?)
}

pub(crate) fn called() -> Result<i32, Second> {
    Ok(if let Ok(v) = first(3) { v } else { second()? })
}

pub(crate) fn twice() -> Result<i32, ErrorCausesError> {
    wrapped()
}

pub(crate) fn rewrapped() -> Result<i32, ErrorCausesError> {
    Ok(wrapped().map_err(|e| temper_core::with_cause(First::new(4), e.clone()))?)
}

static KEPT: RwLock<Option<First>> = RwLock::new(None);

pub(crate) fn kept() -> First {
    crate::support::initialized(|| KEPT.read().unwrap().clone())
}

pub(crate) fn thrown_before() -> Result<i32, First> {
    Ok(if let Ok(v) = first(6) {
        v
    } else {
        return Err(kept());
    })
}

static FRESH: OnceLock<First> = OnceLock::new();

pub(crate) fn fresh() -> First {
    crate::support::initialized(|| FRESH.get()).clone()
}

pub(crate) fn made_before(n: i32) -> Result<i32, First> {
    Ok(if let Ok(v) = first(n) {
        v
    } else {
        return Err(fresh());
    })
}

pub(crate) fn chain(e: Arc<dyn temper_core::Failure>) -> Arc<String> {
    let c = temper_core::Failure::cause(&e);
    if let Some(c) = &c {
        Arc::new(format!("{} <- {}", e.message(), chain(c.clone())))
    } else {
        e.message()
    }
}

pub(crate) fn report(name: impl ToArcString, e: Arc<dyn temper_core::Failure>) -> i32 {
    let name = name.to_arc_string();
    println!("{name}: {}", chain(e.clone()));
    0
}

pub(crate) fn looped(ns: impl temper_core::ToList<i32>) -> Result<i32, ErrorCausesError> {
    let ns = ns.to_list();
    Ok(first(10).or_else(|e| {
        (|| {
            {
                let length = temper_core::ListedTrait::len(&ns);
                let mut i: i32 = 0;
                while i < length {
                    let n = temper_core::ListedTrait::get(&ns, i);
                    i = i.wrapping_add(1);
                    if n > 12 {
                        return Err(temper_core::with_cause(First::new(n), e.clone()));
                    }
                }
            }
            Ok::<_, First>(0)
        })()
    })?)
}

pub(crate) fn nested() -> Result<i32, ErrorCausesError> {
    Ok(if let Ok(v) = first(11) {
        v
    } else {
        second().map_err(|f| temper_core::with_cause(First::new(12), f.clone()))?
    })
}

pub(crate) fn after() -> Result<i32, ErrorCausesError> {
    Ok(first(13).map_err(|e| {
        let _ = second();
        temper_core::with_cause(Second::new(), e.clone())
    })?)
}

pub(crate) fn calling(
    f: Arc<dyn Fn() -> Result<i32, Second> + Send + Sync>,
) -> Result<i32, Second> {
    f()
}

pub(crate) fn literal() -> Result<i32, ErrorCausesError> {
    Ok(if let Ok(v) = first(14) {
        v
    } else {
        calling(Arc::new(move || Err(Second::new())))?
    })
}

pub(crate) fn made(
    make: Arc<dyn Fn() -> Result<temper_core::SafeGenerator<i32>, Infallible> + Send + Sync>,
) -> temper_core::SafeGenerator<i32> {
    temper_core::into_ok(make())
}

pub mod builders {
    use super::*;

    #[derive(Clone)]
    pub struct WrappedBuilder {
        pub label: Arc<String>,
        pub first: Option<Wrapped>,
    }

    impl WrappedBuilder {
        pub fn build(self) -> Wrapped {
            Wrapped::new(self.label, self.first)
        }
    }

    #[derive(Clone)]
    pub struct RetryBuilder {
        pub cause: Arc<String>,
    }

    #[derive(Clone)]
    pub struct RetryOptions {
        selfish: RetryBuilder,
        tries: Option<i32>,
    }

    impl RetryOptions {
        pub fn new(selfish: RetryBuilder) -> Self {
            Self {
                selfish,
                tries: None,
            }
        }

        pub fn tries(mut self, tries: i32) -> Self {
            self.tries = Some(tries);
            self
        }

        pub fn build(self) -> Retry {
            Retry::new(self.selfish.cause, self.tries)
        }
    }

    impl RetryBuilder {
        pub fn build(self) -> Retry {
            self.options().build()
        }

        pub fn options(self) -> RetryOptions {
            RetryOptions::new(self)
        }
    }
}
