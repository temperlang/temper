use std::sync::{Arc, OnceLock, RwLock};
use temper_core::ToArcString;

pub(crate) fn init() -> temper_core::Result<()> {
    static INIT_ONCE: OnceLock<temper_core::Result<()>> = OnceLock::new();
    INIT_ONCE
        .get_or_init(|| {
            let found = lookup("a").unwrap_or(-1);
            let missing = lookup("z").unwrap_or(-1);
            println!("{found} {missing}");
            let n = lookup("q").unwrap_or_else(|e| {
                println!("not found: {}", e.0.key);
                0
            });
            let m = lookup("b").unwrap_or(-1);
            println!("{n} {m}");
            println!(
                "{} {} {}",
                shown("a", "b"),
                shown("a", "x"),
                shown("y", "z")
            );
            let unready = {
                let subject = {
                    let subject2 =
                        (|| Ok::<_, NotFound>(Some(Unready::new()?)))().unwrap_or_else(|e2| {
                            println!("unready: no {}", e2.0.key);
                            None
                        });
                    subject2.as_ref().map(|subject2| subject2.0.value)
                };
                subject.unwrap_or(-1)
            };
            println!("{}, {}, {unready}", made("b"), made("x"));
            {
                let list: temper_core::List<Arc<String>> = Arc::new(vec![
                    Arc::new("+".to_string()),
                    Arc::new("-".to_string()),
                    Arc::new(String::new()),
                    Arc::new("x".to_string()),
                ]);
                let length = temper_core::ListedTrait::len(&list);
                let mut i: i32 = 0;
                while i < length {
                    let t = temper_core::ListedTrait::get(&list, i);
                    i = i.wrapping_add(1);
                    let mut caught: Option<SignError> = None;
                    let mut held: Option<i32> = None;
                    if let Err(failure) = (|| {
                        held = Some(parse_sign(t.clone())?);
                        Ok::<_, SignError>(())
                    })() {
                        caught = Some(failure.clone());
                    }
                    let s = if let Some(held) = held {
                        held
                    } else {
                        let e3 = caught.clone().unwrap();
                        println!("{}", describe(e3.clone()));
                        continue;
                    };
                    println!("{s}");
                }
            }
            let code = parse_sign("?").unwrap_or_else(|e4| {
                if temper_core::is::<EmptyText>(e4.clone()) {
                    0
                } else if temper_core::is::<BadSign>(e4.clone()) {
                    9
                } else {
                    panic!()
                }
            });
            println!("{code}");
            let mut kept = NotFound::new("none");
            let v = lookup("k").unwrap_or_else(|e5| {
                kept = e5.clone();
                -1
            });
            let problems: temper_core::List<NotFound> =
                Arc::new(vec![NotFound::new("x"), kept.clone()]);
            println!(
                "{v} {}",
                temper_core::listed::join(
                    &problems,
                    Arc::new(",".to_string()),
                    &(|p: NotFound| p.0.key.clone()),
                )
            );
            let _w = rethrown(kept.clone()).unwrap_or_else(|e6| {
                println!("again {}", e6.0.key);
                0
            });
            let port = setting("port").unwrap_or_else(|e7| {
                println!("{}", e7.0.setting);
                -1
            });
            let first = setting("a").unwrap_or(-1);
            println!("{port} {first}");
            let called =
                stepper("z").unwrap_or_else(|_| Arc::new(once))(Arc::new(move |x: i32| {
                    x.wrapping_add(1)
                }));
            let called_or_else =
                stepper("a").unwrap_or_else(|_| Arc::new(once))(Arc::new(move |x: i32| {
                    x.wrapping_add(1)
                }));
            let empty = (|| Ok::<_, NotFound>(Arc::new(lookup("z")?.to_string())))()
                .unwrap_or_else(|_| Arc::new(String::new()))
                .is_empty();
            let argued = twice(lookup("z").unwrap_or(4));
            let summed = lookup("b")
                .unwrap_or(0)
                .wrapping_add(lookup("z").unwrap_or(5));
            println!(
                "{called} {called_or_else} {empty} {argued} {summed} <{}>",
                (|| Ok::<_, NotFound>(Arc::new(lookup("z")?.to_string())))()
                    .unwrap_or_else(|e8| e8.0.key.clone())
            );
            println!("{} {}", pair("a", "z"), pair("z", "a"));
            let mut total: i32 = 0;
            {
                let list2: temper_core::List<Arc<String>> = Arc::new(vec![
                    Arc::new("a".to_string()),
                    Arc::new("b".to_string()),
                    Arc::new("c".to_string()),
                    Arc::new("a".to_string()),
                ]);
                let length2 = temper_core::ListedTrait::len(&list2);
                let mut i2: i32 = 0;
                while i2 < length2 {
                    let k = temper_core::ListedTrait::get(&list2, i2);
                    i2 = i2.wrapping_add(1);
                    total = total.wrapping_add({
                        let t2: i32;
                        let mut held2: Option<i32> = None;
                        let _ = (|| {
                            held2 = Some(lookup(k.clone())?);
                            Ok::<_, NotFound>(())
                        })();
                        if let Some(held2) = held2 {
                            t2 = held2;
                        } else {
                            break;
                        }
                        t2
                    });
                }
            }
            println!("{total}");
            let digits: temper_core::Map<Arc<String>, Arc<String>> =
                temper_core::Map::new(Arc::new(vec![
                    (Arc::new("a".to_string()), Arc::new("12".to_string())),
                    (Arc::new("b".to_string()), Arc::new("x".to_string())),
                ]));
            println!(
                "{} {} {}",
                parsed_or(digits.clone(), "a"),
                parsed_or(digits.clone(), "b"),
                parsed_or(digits.clone(), "c")
            );
            println!("{}", Retry::new(503, true).message());
            let range = Range::new(1, 3.0, "s");
            println!("{}, secret {}", range.message(), range.has_secret());
            let wrapped = Wrapped::new(
                NotFound::new("z"),
                DeclaredErrorsError::new(Retry::new(1, false)),
                Some(DeclaredErrorsError::new(NotFound::new("y"))),
                Arc::new(vec![1]),
            );
            println!(
                "{}, of {} {}",
                wrapped.message(),
                wrapped.0.inner.0.key,
                temper_core::ListedTrait::len(&wrapped.0.all)
            );
            let unexpected = Unexpected::new(4, "unexpected `)`");
            let problem = DeclaredErrorsError::new(unexpected.clone());
            let any_error = temper_core::failure::failure(unexpected.clone());
            println!(
                "{} at {}; {}; {}",
                unexpected.0.message,
                unexpected.0.offset,
                problem.message(),
                any_error.message()
            );
            let labeled = Labeled::new(7);
            let labeled_error = DeclaredErrorsError::new(labeled.clone());
            println!(
                "{}; {}; {}; {}",
                labeled.message(),
                labeled_error.message(),
                labeled.to_string(),
                labeled.to_string()
            );
            println!(
                "{} {}",
                joined(Arc::new(vec![
                    Arc::new("a".to_string()),
                    Arc::new("b".to_string()),
                    Arc::new("a".to_string()),
                ]))
                .unwrap_or_else(|_| Arc::new("?".to_string())),
                joined(Arc::new(vec![
                    Arc::new("a".to_string()),
                    Arc::new("q".to_string()),
                ]))
                .unwrap_or_else(|e9| Arc::new(format!("no {}", e9.0.key)))
            );
            println!(
                "{} {} {} {}",
                parity_of("b"),
                parity_of("p"),
                Keyed::new("a").deep(4).unwrap_or(-1),
                Keyed::new("k").deep(4).unwrap_or(-1)
            );
            let _details = detailed().unwrap_or_else(|e10| {
                println!(
                    "{} {} {} {} {}",
                    e10.0.data,
                    e10.0.source,
                    e10.0.stack_trace,
                    e10.0.help_link,
                    e10.get_cause()
                );
                0
            });
            let _ = noted("z");
            if let Err(e11) = noted("a") {
                println!("missing {}", e11.0.key);
            }
            if let Err(e12) = noted("y") {
                println!("missing {}", e12.0.key);
            }
            READY
                .set(temper_core::PromiseBuilder::new())
                .unwrap_or_else(|_| panic!());
            LATER
                .set(temper_core::PromiseBuilder::new())
                .unwrap_or_else(|_| panic!());
            crate::support::run_async(Arc::new(move || {
                let case_index: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
                let before: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
                let r: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
                let m: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
                let c: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
                let around: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
                let a: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
                let waited: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
                let awaited: Arc<RwLock<Option<temper_core::Promise<i32>>>> =
                    Arc::new(RwLock::new(None));
                let e2: Arc<RwLock<Option<Arc<dyn temper_core::Failure>>>> =
                    Arc::new(RwLock::new(None));
                let awaited2: Arc<RwLock<Option<temper_core::Promise<i32>>>> =
                    Arc::new(RwLock::new(None));
                let e3: Arc<RwLock<Option<NotFound>>> = Arc::new(RwLock::new(None));
                let awaited3: Arc<RwLock<Option<temper_core::Promise<i32>>>> =
                    Arc::new(RwLock::new(None));
                temper_core::SafeGenerator::from_fn({
                    let before = before.clone();
                    let r = r.clone();
                    let m = m.clone();
                    let c = c.clone();
                    let around = around.clone();
                    let a = a.clone();
                    let e2 = e2.clone();
                    let waited = waited.clone();
                    let e3 = e3.clone();
                    let case_index = case_index.clone();
                    let awaited = awaited.clone();
                    let awaited2 = awaited2.clone();
                    let awaited3 = awaited3.clone();
                    Arc::new(move |generator: temper_core::SafeGenerator<()>| loop {
                        let case_index_local = temper_core::read_locked(&case_index);
                        *case_index.write().unwrap() = -1;
                        match case_index_local {
                            0 => {
                                *before.write().unwrap() = lookup("x").unwrap_or(-2);
                                let _ = noted("w");
                                *case_index.write().unwrap() = 3;
                            }
                            1 => {
                                *r.write().unwrap() = -3;
                                *case_index.write().unwrap() = 2;
                            }
                            2 => {
                                *m.write().unwrap() = lookup("v").unwrap_or(-2);
                                *c.write().unwrap() = lookup("u").unwrap_or_else(|e| {
                                    println!("async missing {}", e.0.key);
                                    -1
                                });
                                let _ = noted("t");
                                if let Err(e) = noted("s") {
                                    println!("async missing {}", e.0.key);
                                }
                                println!(
                                    "async {} {} {} {}",
                                    temper_core::read_locked(&before),
                                    temper_core::read_locked(&r),
                                    temper_core::read_locked(&m),
                                    temper_core::read_locked(&c)
                                );
                                *case_index.write().unwrap() = 7;
                            }
                            3 => {
                                *awaited.write().unwrap() = Some(ready().promise());
                                *case_index.write().unwrap() = 4;
                                crate::support::awake_upon(
                                    temper_core::read_locked(&awaited).unwrap(),
                                    generator.clone(),
                                );
                                return Some(());
                            }
                            4 => {
                                if (|| {
                                    *r.write().unwrap() = temper_core::read_locked(&awaited)
                                        .as_ref()
                                        .unwrap()
                                        .get()?;
                                    Ok::<_, temper_core::BrokenPromise>(())
                                })()
                                .is_err()
                                {
                                    {
                                        *case_index.write().unwrap() = 1;
                                        continue;
                                    };
                                }
                                *case_index.write().unwrap() = 2;
                            }
                            5 => {
                                *around.write().unwrap() = {
                                    {
                                        if temper_core::is::<NotFound>(
                                            temper_core::read_locked(&e2).unwrap(),
                                        ) {
                                            println!(
                                                "around missing {}",
                                                temper_core::cast::<NotFound>(
                                                    temper_core::read_locked(&e2).unwrap(),
                                                )
                                                .unwrap()
                                                .0
                                                .key
                                            );
                                        } else {
                                            println!("around other");
                                        }
                                    }
                                    -1
                                };
                                *case_index.write().unwrap() = 6;
                            }
                            6 => {
                                if let Err(failure) = (|| {
                                    *waited.write().unwrap() = lookup("q")?;
                                    Ok::<_, NotFound>(())
                                })() {
                                    *e3.write().unwrap() = Some(failure.clone());
                                    *case_index.write().unwrap() = 9;
                                    continue;
                                }
                                *case_index.write().unwrap() = 10;
                            }
                            7 => {
                                *awaited2.write().unwrap() = Some(ready().promise());
                                *case_index.write().unwrap() = 8;
                                crate::support::awake_upon(
                                    temper_core::read_locked(&awaited2).unwrap(),
                                    generator.clone(),
                                );
                                return Some(());
                            }
                            8 => {
                                if let Err(failure) = (|| {
                                    *a.write().unwrap() = temper_core::read_locked(&awaited2)
                                        .as_ref()
                                        .unwrap()
                                        .get()?;
                                    *around.write().unwrap() = lookup(Arc::new(format!(
                                        "r{}",
                                        temper_core::read_locked(&a)
                                    )))?;
                                    Ok::<_, Arc<dyn temper_core::Failure>>(())
                                })() {
                                    *e2.write().unwrap() = Some(failure.clone());
                                    *case_index.write().unwrap() = 5;
                                    continue;
                                }
                                *case_index.write().unwrap() = 6;
                            }
                            9 => {
                                println!(
                                    "waiting, missing {}",
                                    temper_core::read_locked(&e3).as_ref().unwrap().0.key
                                );
                                *case_index.write().unwrap() = 12;
                            }
                            10 => {
                                println!(
                                    "async {} {}",
                                    temper_core::read_locked(&around),
                                    temper_core::read_locked(&waited)
                                );
                                return None;
                            }
                            11 => {
                                *waited.write().unwrap() = -9;
                                *case_index.write().unwrap() = 10;
                            }
                            12 => {
                                *awaited3.write().unwrap() = Some(later().promise());
                                *case_index.write().unwrap() = 13;
                                crate::support::awake_upon(
                                    temper_core::read_locked(&awaited3).unwrap(),
                                    generator.clone(),
                                );
                                return Some(());
                            }
                            13 => {
                                if (|| {
                                    *waited.write().unwrap() = temper_core::read_locked(&awaited3)
                                        .as_ref()
                                        .unwrap()
                                        .get()?;
                                    Ok::<_, temper_core::BrokenPromise>(())
                                })()
                                .is_err()
                                {
                                    {
                                        *case_index.write().unwrap() = 11;
                                        continue;
                                    };
                                }
                                *case_index.write().unwrap() = 10;
                            }
                            _ => {
                                return None;
                            }
                        }
                    })
                })
            }));
            ready().complete(5);
            later().complete(7);
            Ok(())
        })
        .clone()
}

#[derive(Clone, Debug)]
pub(crate) enum DeclaredErrorsError {
    NotFound(NotFound),
    ConfigError(ConfigError),
    Retry(Retry),
    Range(Range),
    Wrapped(Wrapped),
    SyntaxProblem(SyntaxProblem),
    Labeled(Labeled),
    Detailed(Detailed),
}

temper_core::impl_failure_enum!(
    DeclaredErrorsError,
    NotFound(NotFound),
    ConfigError(ConfigError),
    Retry(Retry),
    Range(Range),
    Wrapped(Wrapped),
    SyntaxProblem(SyntaxProblem),
    Labeled(Labeled),
    Detailed(Detailed)
);

temper_core::impl_failure_from!(DeclaredErrorsError, SyntaxProblem, Unexpected);

struct NotFoundStruct {
    key: Arc<String>,
    cause: temper_core::Cause,
}

#[derive(Clone)]
pub(crate) struct NotFound(Arc<NotFoundStruct>);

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
}

temper_core::impl_failure!(NotFound, message, cause);

temper_core::impl_any_value_trait!(NotFound, [DeclaredErrorsError]);

pub(crate) fn lookup(key: impl ToArcString) -> Result<i32, NotFound> {
    let key = key.to_arc_string();
    if key.as_str() == "a" {
        return Ok(1);
    }
    if key.as_str() == "b" {
        return Ok(2);
    }
    Err(NotFound::new(key.clone()))
}

pub(crate) fn sum(a: impl ToArcString, b: impl ToArcString) -> Result<i32, NotFound> {
    let a = a.to_arc_string();
    let b = b.to_arc_string();
    let x = lookup(a.clone())?;
    let y = lookup(b.clone())?;
    Ok(x.wrapping_add(y))
}

pub(crate) fn shown(a: impl ToArcString, b: impl ToArcString) -> Arc<String> {
    let a = a.to_arc_string();
    let b = b.to_arc_string();
    let mut caught: Option<NotFound> = None;
    let mut held: Option<i32> = None;
    if let Err(failure) = (|| {
        held = Some(sum(a.clone(), b.clone())?);
        Ok::<_, NotFound>(())
    })() {
        caught = Some(failure.clone());
    }
    let total = if let Some(held) = held {
        held
    } else {
        let e = caught.clone().unwrap();
        return Arc::new(format!("no {}", e.0.key));
    };
    Arc::new(total.to_string())
}

struct LookupsStruct {
    first: i32,
    second: i32,
}

#[derive(Clone)]
pub(crate) struct Lookups(Arc<LookupsStruct>);

impl Lookups {
    pub fn new(key: impl ToArcString) -> Result<Lookups, NotFound> {
        let key = key.to_arc_string();
        Ok(Lookups(Arc::new(LookupsStruct {
            first: lookup("a")?,
            second: lookup(key.clone())?,
        })))
    }
}

temper_core::impl_any_value_trait!(Lookups, []);

struct UnreadyStruct {
    value: i32,
}

#[derive(Clone)]
pub(crate) struct Unready(Arc<UnreadyStruct>);

impl Unready {
    pub fn new() -> Result<Unready, NotFound> {
        Ok(Unready(Arc::new(UnreadyStruct {
            value: lookup("u")?,
        })))
    }
}

temper_core::impl_any_value_trait!(Unready, []);

pub(crate) fn made(key: impl ToArcString) -> Arc<String> {
    let key = key.to_arc_string();
    let mut caught: Option<NotFound> = None;
    let mut held: Option<Lookups> = None;
    if let Err(failure) = (|| {
        held = Some(Lookups::new(key.clone())?);
        Ok::<_, NotFound>(())
    })() {
        caught = Some(failure.clone());
    }
    let l = if let Some(held) = &held {
        held.clone()
    } else {
        let e = caught.clone().unwrap();
        return Arc::new(format!("no {}", e.0.key));
    };
    Arc::new(format!("{} {}", l.0.first, l.0.second))
}

#[derive(Clone, Debug)]
pub(crate) enum SignError {
    EmptyText(EmptyText),
    BadSign(BadSign),
}

temper_core::impl_failure_enum!(SignError, EmptyText(EmptyText), BadSign(BadSign));

struct EmptyTextStruct {
    cause: temper_core::Cause,
}

#[derive(Clone)]
pub(crate) struct EmptyText(Arc<EmptyTextStruct>);

impl EmptyText {
    pub fn new() -> EmptyText {
        EmptyText(Arc::new(EmptyTextStruct {
            cause: temper_core::Cause::new(),
        }))
    }

    pub fn message(&self) -> Arc<String> {
        Arc::new("empty text".to_string())
    }
}

temper_core::impl_failure!(EmptyText, message, cause);

temper_core::impl_any_value_trait!(EmptyText, [SignError]);

struct BadSignStruct {
    text: Arc<String>,
    cause: temper_core::Cause,
}

#[derive(Clone)]
pub(crate) struct BadSign(Arc<BadSignStruct>);

impl BadSign {
    pub fn new(text: impl ToArcString) -> BadSign {
        let text = text.to_arc_string();
        BadSign(Arc::new(BadSignStruct {
            text,
            cause: temper_core::Cause::new(),
        }))
    }

    pub fn message(&self) -> Arc<String> {
        Arc::new(format!("bad sign (text: {})", self.0.text))
    }
}

temper_core::impl_failure!(BadSign, message, cause);

temper_core::impl_any_value_trait!(BadSign, [SignError]);

pub(crate) fn sign(text: impl ToArcString) -> Result<i32, BadSign> {
    let text = text.to_arc_string();
    if text.as_str() == "+" {
        Ok(1)
    } else if text.as_str() == "-" {
        Ok(-1)
    } else {
        Err(BadSign::new(text.clone()))
    }
}

pub(crate) fn parse_sign(text: impl ToArcString) -> Result<i32, SignError> {
    let text = text.to_arc_string();
    if text.as_str() == "" {
        return Err(EmptyText::new().into());
    }
    Ok(sign(text.clone())?)
}

pub(crate) fn describe(e: SignError) -> Arc<String> {
    if temper_core::is::<EmptyText>(e.clone()) {
        Arc::new("empty".to_string())
    } else if temper_core::is::<BadSign>(e.clone()) {
        Arc::new(format!(
            "bad sign {}",
            temper_core::cast::<BadSign>(e.clone()).unwrap().0.text
        ))
    } else {
        panic!();
    }
}

pub(crate) fn rethrown(p: NotFound) -> Result<i32, NotFound> {
    Err(p.clone())
}

struct ConfigErrorStruct {
    setting: Arc<String>,
    cause: temper_core::Cause,
}

#[derive(Clone)]
pub(crate) struct ConfigError(Arc<ConfigErrorStruct>);

impl ConfigError {
    pub fn new(setting: impl ToArcString) -> ConfigError {
        let setting = setting.to_arc_string();
        ConfigError(Arc::new(ConfigErrorStruct {
            setting,
            cause: temper_core::Cause::new(),
        }))
    }

    pub fn message(&self) -> Arc<String> {
        Arc::new(format!("config error (setting: {})", self.0.setting))
    }
}

temper_core::impl_failure!(ConfigError, message, cause);

temper_core::impl_any_value_trait!(ConfigError, [DeclaredErrorsError]);

pub(crate) fn setting(name: impl ToArcString) -> Result<i32, ConfigError> {
    let name = name.to_arc_string();
    lookup(name.clone()).map_err(|e| {
        temper_core::with_cause(
            ConfigError::new(Arc::new(format!("{name}: missing {}", e.0.key))),
            e.clone(),
        )
    })
}

/// Parameters: `x`.
pub(crate) type Step = Arc<dyn Fn(i32) -> i32 + Send + Sync>;

/// Parameters: `f`.
pub(crate) type Stepper = Arc<dyn Fn(Step) -> i32 + Send + Sync>;

pub(crate) fn stepper(key: impl ToArcString) -> Result<Stepper, NotFound> {
    let key = key.to_arc_string();
    lookup(key.clone())?;
    Ok(Arc::new(move |f: Step| f(10)))
}

pub(crate) fn once(f: Step) -> i32 {
    f(1)
}

pub(crate) fn twice(x: i32) -> i32 {
    x.wrapping_mul(2)
}

pub(crate) fn pair(a: impl ToArcString, b: impl ToArcString) -> Arc<String> {
    let a = a.to_arc_string();
    let b = b.to_arc_string();
    (|| {
        let x = lookup(a.clone())?;
        let y = lookup(b.clone()).unwrap_or(0);
        Ok::<_, NotFound>(Arc::new(format!("{x}+{y}")))
    })()
    .unwrap_or_else(|e| Arc::new(format!("outer {}", e.0.key)))
}

pub(crate) fn parsed_at(
    m: temper_core::Map<Arc<String>, Arc<String>>,
    key: impl ToArcString,
) -> Result<i32, temper_core::CoreError> {
    let key = key.to_arc_string();
    let text = temper_core::MappedTrait::get(&m, key.clone())?;
    Ok(temper_core::string::to_int(&text, None)?)
}

pub(crate) fn parsed_or(
    m: temper_core::Map<Arc<String>, Arc<String>>,
    key: impl ToArcString,
) -> Arc<String> {
    let key = key.to_arc_string();
    (|| Ok::<_, temper_core::CoreError>(Arc::new(parsed_at(m.clone(), key.clone())?.to_string())))()
        .unwrap_or_else(|e| {
            if temper_core::is::<temper_core::MissingKey>(e.clone()) {
                Arc::new("missing".to_string())
            } else {
                Arc::new("bad".to_string())
            }
        })
}

struct RetryStruct {
    status: i32,
    again: bool,
    cause: temper_core::Cause,
}

#[derive(Clone)]
pub(crate) struct Retry(Arc<RetryStruct>);

impl Retry {
    pub fn new(status: i32, again: bool) -> Retry {
        Retry(Arc::new(RetryStruct {
            status,
            again,
            cause: temper_core::Cause::new(),
        }))
    }

    pub fn message(&self) -> Arc<String> {
        Arc::new(format!(
            "retry (status: {}, again: {})",
            self.0.status, self.0.again
        ))
    }
}

temper_core::impl_failure!(Retry, message, cause);

temper_core::impl_any_value_trait!(Retry, [DeclaredErrorsError]);

struct RangeStruct {
    low: i32,
    high: f64,
    secret: Arc<String>,
    note: Option<Arc<String>>,
    cause: temper_core::Cause,
}

#[derive(Clone)]
pub(crate) struct Range(Arc<RangeStruct>);

impl Range {
    pub fn new(low: i32, high: f64, secret: impl ToArcString) -> Range {
        let secret = secret.to_arc_string();
        Range(Arc::new(RangeStruct {
            low,
            high,
            secret,
            note: None,
            cause: temper_core::Cause::new(),
        }))
    }

    pub fn has_secret(&self) -> bool {
        !self.0.secret.is_empty()
    }

    pub fn message(&self) -> Arc<String> {
        Arc::new(format!(
            "range (low: {}, high: {}, note: {})",
            self.0.low,
            temper_core::float64::to_string(self.0.high),
            if self.0.note.is_none() {
                Arc::new("null".to_string())
            } else {
                self.0.note.clone().unwrap()
            }
        ))
    }
}

temper_core::impl_failure!(Range, message, cause);

temper_core::impl_any_value_trait!(Range, [DeclaredErrorsError]);

struct WrappedStruct {
    inner: NotFound,
    any: DeclaredErrorsError,
    maybe: Option<DeclaredErrorsError>,
    all: temper_core::List<i32>,
    cause: temper_core::Cause,
}

#[derive(Clone)]
pub(crate) struct Wrapped(Arc<WrappedStruct>);

impl Wrapped {
    pub fn new(
        inner: NotFound,
        any: DeclaredErrorsError,
        maybe: Option<DeclaredErrorsError>,
        all: impl temper_core::ToList<i32>,
    ) -> Wrapped {
        let all = all.to_list();
        Wrapped(Arc::new(WrappedStruct {
            inner,
            any,
            maybe,
            all,
            cause: temper_core::Cause::new(),
        }))
    }

    pub fn message(&self) -> Arc<String> {
        Arc::new(format!(
            "wrapped (inner: NotFound, any: {}, maybe: {}, all: List)",
            if temper_core::is::<NotFound>(self.0.any.clone()) {
                Arc::new("NotFound".to_string())
            } else if temper_core::is::<ConfigError>(self.0.any.clone()) {
                Arc::new("ConfigError".to_string())
            } else if temper_core::is::<Retry>(self.0.any.clone()) {
                Arc::new("Retry".to_string())
            } else if temper_core::is::<Range>(self.0.any.clone()) {
                Arc::new("Range".to_string())
            } else if temper_core::is::<Wrapped>(self.0.any.clone()) {
                Arc::new("Wrapped".to_string())
            } else if temper_core::is::<Unexpected>(self.0.any.clone()) {
                Arc::new("Unexpected".to_string())
            } else if temper_core::is::<Labeled>(self.0.any.clone()) {
                Arc::new("Labeled".to_string())
            } else if temper_core::is::<Detailed>(self.0.any.clone()) {
                Arc::new("Detailed".to_string())
            } else {
                Arc::new("DeclaredErrorsError".to_string())
            },
            if self.0.maybe.is_none() {
                Arc::new("null".to_string())
            } else if temper_core::is::<NotFound>(self.0.maybe.clone().unwrap()) {
                Arc::new("NotFound".to_string())
            } else if temper_core::is::<ConfigError>(self.0.maybe.clone().unwrap()) {
                Arc::new("ConfigError".to_string())
            } else if temper_core::is::<Retry>(self.0.maybe.clone().unwrap()) {
                Arc::new("Retry".to_string())
            } else if temper_core::is::<Range>(self.0.maybe.clone().unwrap()) {
                Arc::new("Range".to_string())
            } else if temper_core::is::<Wrapped>(self.0.maybe.clone().unwrap()) {
                Arc::new("Wrapped".to_string())
            } else if temper_core::is::<Unexpected>(self.0.maybe.clone().unwrap()) {
                Arc::new("Unexpected".to_string())
            } else if temper_core::is::<Labeled>(self.0.maybe.clone().unwrap()) {
                Arc::new("Labeled".to_string())
            } else if temper_core::is::<Detailed>(self.0.maybe.clone().unwrap()) {
                Arc::new("Detailed".to_string())
            } else {
                Arc::new("DeclaredErrorsError".to_string())
            }
        ))
    }
}

temper_core::impl_failure!(Wrapped, message, cause);

temper_core::impl_any_value_trait!(Wrapped, [DeclaredErrorsError]);

#[derive(Clone, Debug)]
pub(crate) enum SyntaxProblem {
    Unexpected(Unexpected),
}

temper_core::impl_failure_enum!(SyntaxProblem, Unexpected(Unexpected));

struct UnexpectedStruct {
    offset: i32,
    message: Arc<String>,
    cause: temper_core::Cause,
}

#[derive(Clone)]
pub(crate) struct Unexpected(Arc<UnexpectedStruct>);

impl Unexpected {
    pub fn new(offset: i32, message: impl ToArcString) -> Unexpected {
        let message = message.to_arc_string();
        Unexpected(Arc::new(UnexpectedStruct {
            offset,
            message,
            cause: temper_core::Cause::new(),
        }))
    }

    pub fn message(&self) -> Arc<String> {
        self.0.message.clone()
    }
}

temper_core::impl_failure!(Unexpected, message, cause);

temper_core::impl_any_value_trait!(Unexpected, [SyntaxProblem, DeclaredErrorsError]);

struct LabeledStruct {
    code: i32,
    cause: temper_core::Cause,
}

#[derive(Clone)]
pub(crate) struct Labeled(Arc<LabeledStruct>);

impl Labeled {
    pub fn new(code: i32) -> Labeled {
        Labeled(Arc::new(LabeledStruct {
            code,
            cause: temper_core::Cause::new(),
        }))
    }

    pub fn to_string(&self) -> Arc<String> {
        Arc::new(format!("labeled {}", self.0.code))
    }

    pub fn message(&self) -> Arc<String> {
        Arc::new(format!("labeled (code: {})", self.0.code))
    }
}

temper_core::impl_failure!(Labeled, message, cause);

temper_core::impl_any_value_trait!(Labeled, [DeclaredErrorsError]);

pub(crate) fn joined(keys: impl temper_core::ToList<Arc<String>>) -> Result<Arc<String>, NotFound> {
    let keys = keys.to_list();
    #[derive(Clone)]
    struct AddGroup {
        keys: temper_core::List<Arc<String>>,
    }
    impl AddGroup {
        fn add(&self, i: i32) -> Result<Arc<String>, NotFound> {
            let keys = self.keys.clone();
            if i >= temper_core::ListedTrait::len(&keys) {
                return Ok(Arc::new(String::new()));
            }
            Ok(Arc::new(format!(
                "{}{}",
                lookup(temper_core::ListedTrait::get(&keys, i))?,
                self.add(i.wrapping_add(1))?
            )))
        }
    }
    let add_group = AddGroup { keys: keys.clone() };
    let add = Arc::new(move |a0: i32| add_group.add(a0));
    add(0)
}

pub(crate) fn parity(n: i32, key: impl ToArcString) -> Result<Arc<String>, NotFound> {
    let key = key.to_arc_string();
    #[derive(Clone)]
    struct EvenGroup {
        key: Arc<String>,
    }
    impl EvenGroup {
        fn even(&self, k: i32) -> Result<i32, NotFound> {
            let key = self.key.clone();
            if k == 0 {
                lookup(key.clone())
            } else {
                self.odd(k.wrapping_sub(1))
            }
        }

        fn odd(&self, k: i32) -> Result<i32, NotFound> {
            let key = self.key.clone();
            if k == 0 {
                Ok(lookup(key.clone())?.wrapping_neg())
            } else {
                self.even(k.wrapping_sub(1))
            }
        }
    }
    let even_group = EvenGroup { key: key.clone() };
    let even = Arc::new(move |a0: i32| even_group.even(a0));
    let both: temper_core::List<i32> = temper_core::listed::try_map::<_, _, NotFound>(
        &Arc::new(vec![n, n.wrapping_add(1)]),
        &*even,
    )?;
    Ok(Arc::new(format!(
        "{},{}",
        temper_core::ListedTrait::get(&both, 0),
        temper_core::ListedTrait::get(&both, 1)
    )))
}

struct KeyedStruct {
    key: Arc<String>,
}

#[derive(Clone)]
pub(crate) struct Keyed(Arc<KeyedStruct>);

impl Keyed {
    pub fn new(key: impl ToArcString) -> Keyed {
        let key = key.to_arc_string();
        Keyed(Arc::new(KeyedStruct { key }))
    }

    pub fn deep(&self, n: i32) -> Result<i32, NotFound> {
        #[derive(Clone)]
        struct DownGroup {
            this: Keyed,
        }
        impl DownGroup {
            fn down(&self, k: i32) -> Result<i32, NotFound> {
                if k <= 0 {
                    lookup(self.this.0.key.clone())
                } else {
                    Ok(self.up(k.wrapping_sub(1))?.wrapping_add(1))
                }
            }

            fn up(&self, k: i32) -> Result<i32, NotFound> {
                self.down(k.wrapping_sub(1))
            }
        }
        let down_group = DownGroup { this: self.clone() };
        let down = Arc::new(move |a0: i32| down_group.down(a0));
        down(n)
    }
}

temper_core::impl_any_value_trait!(Keyed, []);

pub(crate) fn parity_of(key: impl ToArcString) -> Arc<String> {
    let key = key.to_arc_string();
    parity(3, key.clone()).unwrap_or_else(|e| Arc::new(format!("no {}", e.0.key)))
}

struct DetailedStruct {
    data: i32,
    source: Arc<String>,
    stack_trace: Arc<String>,
    help_link: Arc<String>,
    cause: temper_core::Cause,
}

#[derive(Clone)]
pub(crate) struct Detailed(Arc<DetailedStruct>);

impl Detailed {
    pub fn new(
        data: i32,
        source: impl ToArcString,
        stack_trace: impl ToArcString,
        help_link: impl ToArcString,
    ) -> Detailed {
        let source = source.to_arc_string();
        let stack_trace = stack_trace.to_arc_string();
        let help_link = help_link.to_arc_string();
        Detailed(Arc::new(DetailedStruct {
            data,
            source,
            stack_trace,
            help_link,
            cause: temper_core::Cause::new(),
        }))
    }

    pub fn get_cause(&self) -> Arc<String> {
        Arc::new(format!("{}:{}", self.0.source, self.0.data))
    }

    pub fn message(&self) -> Arc<String> {
        Arc::new(format!(
            "detailed (data: {}, source: {}, stackTrace: {}, helpLink: {})",
            self.0.data, self.0.source, self.0.stack_trace, self.0.help_link
        ))
    }
}

temper_core::impl_failure!(Detailed, message, cause);

temper_core::impl_any_value_trait!(Detailed, [DeclaredErrorsError]);

pub(crate) fn detailed() -> Result<i32, Detailed> {
    Err(Detailed::new(4, "src", "trace", "help"))
}

pub(crate) fn noted(key: impl ToArcString) -> Result<i32, NotFound> {
    let key = key.to_arc_string();
    println!("looking up {key}");
    lookup(key.clone())
}

static READY: OnceLock<temper_core::PromiseBuilder<i32>> = OnceLock::new();

pub(crate) fn ready() -> temper_core::PromiseBuilder<i32> {
    crate::support::initialized(|| READY.get()).clone()
}

static LATER: OnceLock<temper_core::PromiseBuilder<i32>> = OnceLock::new();

pub(crate) fn later() -> temper_core::PromiseBuilder<i32> {
    crate::support::initialized(|| LATER.get()).clone()
}
