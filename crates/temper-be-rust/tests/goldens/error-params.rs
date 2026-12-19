use std::convert::Infallible;
use std::sync::{Arc, OnceLock};
use temper_core::ToArcString;

pub(crate) fn init() -> temper_core::Result<()> {
    static INIT_ONCE: OnceLock<temper_core::Result<()>> = OnceLock::new();
    INIT_ONCE
        .get_or_init(|| {
            let doubled: temper_core::List<i32> =
                temper_core::into_ok(map_all::<_, _, Infallible>(
                    Arc::new(vec![1, 2, 3]),
                    Arc::new(move |n: i32| Ok(n.wrapping_mul(2))),
                ));
            let safe: Arc<dyn Fn(i32) -> Result<i32, Infallible> + Send + Sync> =
                Arc::new(move |n: i32| Ok(n.wrapping_add(1)));
            println!(
                "{} {}",
                temper_core::listed::join(
                    &doubled,
                    Arc::new(",".to_string()),
                    &(|n: i32| Arc::new(n.to_string())),
                ),
                temper_core::into_ok(safe(1))
            );
            let named: temper_core::List<i32> = map_all::<_, _, Missing>(
                Arc::new(vec![
                    Arc::new("two".to_string()),
                    Arc::new("one".to_string()),
                ]),
                Arc::new(|a0: Arc<String>| find(a0)),
            )
            .unwrap_or_else(|_| Arc::new(vec![]));
            println!(
                "{} {} {}",
                shown(Arc::new(vec![
                    Arc::new("one".to_string()),
                    Arc::new("two".to_string()),
                ])),
                shown(Arc::new(vec![
                    Arc::new("one".to_string()),
                    Arc::new("six".to_string()),
                    Arc::new("ten".to_string()),
                ])),
                temper_core::ListedTrait::len(&named)
            );
            let six = applied(Arc::new(move |n: i32| Ok(n.wrapping_mul(3))), 2).unwrap_or(-1);
            println!("{six}");
            let twelve = both::<Missing>(
                Arc::new(|a0: Arc<String>| find(a0)),
                Arc::new(move |_k: Arc<String>| Ok(10)),
                "two",
            )
            .unwrap_or(-1);
            let lost = both::<Missing>(
                Arc::new(|a0: Arc<String>| find(a0)),
                Arc::new(|a0: Arc<String>| find(a0)),
                "six",
            )
            .unwrap_or_else(|e| {
                println!("lost {}", e.0.key);
                -1
            });
            println!("{twelve} {lost}");
            println!("{} {}", either("one"), either("ten"));
            println!(
                "{}",
                parts(Arc::new(vec![
                    Arc::new("one".to_string()),
                    Arc::new("two".to_string()),
                ]))
                .unwrap_or_else(|_| Arc::new("?".to_string()))
            );
            println!(
                "{}",
                parts(Arc::new(vec![
                    Arc::new("one".to_string()),
                    Arc::new("six".to_string()),
                ]))
                .unwrap_or_else(|e2| Arc::new(format!("missing {}", e2.0.key)))
            );
            println!(
                "{}",
                temper_core::listed::join(
                    &temper_core::listed::sorted(
                        &Arc::new(vec![3, 1, 2]),
                        &(|a: i32, b: i32| a.wrapping_sub(b)),
                    ),
                    Arc::new(",".to_string()),
                    &(|n: i32| Arc::new(n.to_string())),
                )
            );
            KS.set(Arc::new(vec![
                Arc::new("one".to_string()),
                Arc::new("two".to_string()),
                Arc::new("six".to_string()),
            ]))
            .unwrap_or_else(|_| panic!());
            M.set(temper_core::Map::new(Arc::new(vec![
                (Arc::new("one".to_string()), 1),
                (Arc::new("six".to_string()), 2),
            ])))
            .unwrap_or_else(|_| panic!());
            let safe_built: temper_core::ListBuilder<i32> =
                temper_core::ListedTrait::to_list_builder(&temper_core::mapped::to_list_with(
                    &m(),
                    &(|_k: Arc<String>, v: i32| v.wrapping_mul(10)),
                ));
            temper_core::listed::add(&safe_built, 30, None);
            println!(
                "{} {}",
                reduced().unwrap_or_else(|_| Arc::new("r".to_string())),
                (|| Ok::<_, Missing>(temper_core::ListedTrait::len(&sorted_by_key()?)))()
                    .unwrap_or(-1)
            );
            if sorted_here().is_err() {
                println!("sort failed");
            }
            if each().is_err() {
                println!("each failed");
            }
            if codes().is_err() {
                println!("codes failed");
            }
            if entries().is_err() {
                println!("entries failed");
            }
            println!(
                "{} {} {}",
                (|| Ok::<_, Missing>(temper_core::ListedTrait::len(&listed()?)))().unwrap_or(-2),
                (|| Ok::<_, Missing>(temper_core::ListedTrait::len(&built()?)))().unwrap_or(-3),
                temper_core::listed::join(
                    &safe_built,
                    Arc::new(",".to_string()),
                    &(|n: i32| Arc::new(n.to_string())),
                )
            );
            let held: Holder<Infallible> =
                temper_core::into_ok(Holder::new(Arc::new(move |_k: Arc<String>| Ok(4)), "four"));
            let held_two: Option<Holder<Missing>> =
                (|| Ok::<_, Missing>(Some(holding("two")?)))().unwrap_or(None);
            let held_six: Option<Holder<Missing>> = (|| Ok::<_, Missing>(Some(holding("six")?)))()
                .unwrap_or_else(|e3| {
                    println!("missing {}", e3.0.key);
                    None
                });
            println!(
                "{} {} {}",
                held.0.n,
                {
                    let subject = held_two.as_ref().map(|held_two| held_two.0.n);
                    subject.unwrap_or(-1)
                },
                {
                    let subject2 = held_six.as_ref().map(|held_six| held_six.0.n);
                    subject2.unwrap_or(-1)
                }
            );
            let bumped: temper_core::List<i32> = temper_core::into_ok(
                temper_core::listed::try_map::<_, _, Infallible>(&Arc::new(vec![1, 2]), &*safe),
            );
            let twice: temper_core::List<i32> = temper_core::into_ok(map_twice::<_, Infallible>(
                Arc::new(vec![1, 2]),
                safe.clone(),
            ));
            let failed: temper_core::List<i32> =
                map_twice::<_, Missing>(Arc::new(vec![1, 2]), Arc::new(up_to_two)).unwrap_or_else(
                    |e4| {
                        println!("missing {}", e4.0.key);
                        Arc::new(vec![])
                    },
                );
            println!(
                "{} {} {}",
                temper_core::listed::join(
                    &bumped,
                    Arc::new(",".to_string()),
                    &(|n: i32| Arc::new(n.to_string())),
                ),
                temper_core::listed::join(
                    &twice,
                    Arc::new(",".to_string()),
                    &(|n: i32| Arc::new(n.to_string())),
                ),
                temper_core::ListedTrait::len(&failed)
            );
            let step_list: temper_core::List<Step<Infallible>> = Arc::new(vec![
                Arc::new(|a0: i32| Ok(plus_one(a0))),
                Arc::new(move |n: i32| Ok(n.wrapping_mul(2))),
            ]);
            let step_builder: temper_core::ListBuilder<Step<Infallible>> =
                temper_core::listed::new_builder();
            temper_core::listed::add(&step_builder, Arc::new(|a0: i32| Ok(plus_one(a0))), None);
            add_step::<Infallible>(
                step_builder.clone(),
                Arc::new(move |n: i32| Ok(n.wrapping_mul(10))),
            );
            println!(
                "steps {} {} {}",
                temper_core::into_ok(run_steps::<Infallible>(step_list.clone(), 3)),
                temper_core::into_ok(run_steps::<Infallible>(
                    temper_core::ListedTrait::to_list(&step_builder),
                    1,
                )),
                temper_core::ListedTrait::len(&step_builder)
            );
            let failing_steps: temper_core::ListBuilder<Step<Missing>> =
                temper_core::listed::new_builder();
            add_step::<Missing>(
                failing_steps.clone(),
                Arc::new(move |n: i32| Ok(find("three")?.wrapping_add(n))),
            );
            let steps_failed =
                run_steps::<Missing>(temper_core::ListedTrait::to_list(&failing_steps), 0)
                    .unwrap_or_else(|e5| {
                        println!("missing {}", e5.0.key);
                        -1
                    });
            let first_plain = {
                let f = temper_core::ListedTrait::get(&step_builder, 0);
                Arc::new(move |a0: i32| temper_core::into_ok(f(a0)))
            };
            let back_to_step: Step<Infallible> = {
                let f = first_plain.clone();
                Arc::new(move |a0: i32| Ok(f(a0)))
            };
            let as_mapper: Arc<dyn Fn(i32) -> Result<i32, Infallible> + Send + Sync> = {
                let f = first_plain.clone();
                Arc::new(move |a0: i32| Ok(f(a0)))
            };
            let mapped_once: temper_core::List<i32> =
                temper_core::listed::map(&Arc::new(vec![1, 2]), &*first_plain);
            let mapped_kept: temper_core::List<i32> = temper_core::into_ok(
                temper_core::listed::try_map::<_, _, Infallible>(&Arc::new(vec![3]), &*as_mapper),
            );
            let mapper_plain = {
                let f = as_mapper.clone();
                Arc::new(move |a0: i32| temper_core::into_ok(f(a0)))
            };
            println!(
                "converted {} {} {} {} {steps_failed}",
                first_plain(1),
                apply_plain(first_plain.clone(), 2),
                temper_core::into_ok(back_to_step(3)),
                temper_core::into_ok(run_steps::<Infallible>(
                    Arc::new(vec![back_to_step.clone(), {
                        let f = first_plain.clone();
                        Arc::new(move |a0: i32| Ok(f(a0)))
                    }]),
                    0,
                ))
            );
            println!(
                "mapped {} {} {}",
                temper_core::listed::join(
                    &mapped_once,
                    Arc::new(",".to_string()),
                    &(|n: i32| Arc::new(n.to_string())),
                ),
                temper_core::ListedTrait::get(&mapped_kept, 0),
                apply_plain(mapper_plain.clone(), 5)
            );
            let all_keyed = keyed("one+two").unwrap_or_else(|_| Arc::new("?".to_string()));
            let none_keyed =
                keyed("one+six+ten").unwrap_or_else(|e6| Arc::new(format!("missing {}", e6.0.key)));
            let plain = temper_core::into_ok(
                temper_std::regex::Regex::new(temper_std::regex::RegexNode::new(
                    temper_std::regex::CodePoints::new("o"),
                ))
                .replace::<Infallible>(
                    "two",
                    Arc::new(move |_m: temper_std::regex::Match| Ok(Arc::new("0".to_string()))),
                ),
            );
            println!(
                "{all_keyed} {none_keyed} {plain} {}",
                temper_core::into_ok(
                    temper_std::regex::Regex::new(temper_std::regex::RegexNode::new(
                        temper_std::regex::CodePoints::new("w"),
                    ))
                    .replace::<Infallible>(
                        "two",
                        Arc::new(|a0: temper_std::regex::Match| Ok(bracketed(a0))),
                    ),
                )
            );
            Ok(())
        })
        .clone()
}

#[derive(Clone, Debug)]
pub(crate) enum ErrorParamsError {
    Missing(Missing),
    Unknown(Unknown),
}

temper_core::impl_failure_enum!(ErrorParamsError, Missing(Missing), Unknown(Unknown));

struct MissingStruct {
    key: Arc<String>,
    cause: temper_core::Cause,
}

#[derive(Clone)]
pub(crate) struct Missing(Arc<MissingStruct>);

impl Missing {
    pub fn new(key: impl ToArcString) -> Missing {
        let key = key.to_arc_string();
        Missing(Arc::new(MissingStruct {
            key,
            cause: temper_core::Cause::new(),
        }))
    }

    pub fn message(&self) -> Arc<String> {
        Arc::new(format!("missing (key: {})", self.0.key))
    }
}

temper_core::impl_failure!(Missing, message, cause);

temper_core::impl_any_value_trait!(Missing, [ErrorParamsError]);

pub(crate) fn find(key: impl ToArcString) -> Result<i32, Missing> {
    let key = key.to_arc_string();
    if key.as_str() == "one" {
        return Ok(1);
    }
    if key.as_str() == "two" {
        return Ok(2);
    }
    Err(Missing::new(key.clone()))
}

pub(crate) fn map_all<
    T: Clone + Send + Sync + 'static,
    R: Clone + Send + Sync + 'static,
    E: temper_core::Failure + Clone + Send + Sync + 'static,
>(
    xs: impl temper_core::ToList<T>,
    f: Arc<dyn Fn(T) -> Result<R, E> + Send + Sync>,
) -> Result<temper_core::List<R>, E> {
    let xs = xs.to_list();
    let out: temper_core::ListBuilder<R> = temper_core::listed::new_builder();
    {
        let length = temper_core::ListedTrait::len(&xs);
        let mut i: i32 = 0;
        while i < length {
            let x = temper_core::ListedTrait::get(&xs, i);
            i = i.wrapping_add(1);
            temper_core::listed::add(&out, f(x.clone())?, None);
        }
    }
    Ok(temper_core::ListedTrait::to_list(&out))
}

pub(crate) fn found(
    keys: impl temper_core::ToList<Arc<String>>,
) -> Result<temper_core::List<i32>, Missing> {
    let keys = keys.to_list();
    map_all::<_, _, Missing>(
        keys.clone(),
        Arc::new(move |k: Arc<String>| find(k.clone())),
    )
}

pub(crate) fn shown(keys: impl temper_core::ToList<Arc<String>>) -> Arc<String> {
    let keys = keys.to_list();
    let mut caught: Option<Missing> = None;
    let mut held: Option<temper_core::List<i32>> = None;
    if let Err(failure) = (|| {
        held = Some(found(keys.clone())?);
        Ok::<_, Missing>(())
    })() {
        caught = Some(failure.clone());
    }
    let ns: temper_core::List<i32> = if let Some(held) = &held {
        held.clone()
    } else {
        let e = caught.clone().unwrap();
        return Arc::new(format!("missing {}", e.0.key));
    };
    temper_core::listed::join(
        &ns,
        Arc::new(",".to_string()),
        &(|n: i32| Arc::new(n.to_string())),
    )
}

pub(crate) fn applied(
    f: Arc<dyn Fn(i32) -> Result<i32, Missing> + Send + Sync>,
    n: i32,
) -> Result<i32, Missing> {
    f(n)
}

pub(crate) fn both<E: temper_core::Failure + Clone + Send + Sync + 'static>(
    a: Arc<dyn Fn(Arc<String>) -> Result<i32, E> + Send + Sync>,
    b: Arc<dyn Fn(Arc<String>) -> Result<i32, E> + Send + Sync>,
    key: impl ToArcString,
) -> Result<i32, E> {
    let key = key.to_arc_string();
    Ok(a(key.clone())?.wrapping_add(b(key.clone())?))
}

struct UnknownStruct {
    word: Arc<String>,
    cause: temper_core::Cause,
}

#[derive(Clone)]
pub(crate) struct Unknown(Arc<UnknownStruct>);

impl Unknown {
    pub fn new(word: impl ToArcString) -> Unknown {
        let word = word.to_arc_string();
        Unknown(Arc::new(UnknownStruct {
            word,
            cause: temper_core::Cause::new(),
        }))
    }

    pub fn message(&self) -> Arc<String> {
        Arc::new(format!("unknown (word: {})", self.0.word))
    }
}

temper_core::impl_failure!(Unknown, message, cause);

temper_core::impl_any_value_trait!(Unknown, [ErrorParamsError]);

pub(crate) fn word(key: impl ToArcString) -> Result<i32, Unknown> {
    let key = key.to_arc_string();
    if key.as_str() == "ten" {
        return Ok(10);
    }
    Err(Unknown::new(key.clone()))
}

pub(crate) fn either(key: impl ToArcString) -> Arc<String> {
    let key = key.to_arc_string();
    let mut caught: Option<ErrorParamsError> = None;
    let mut held: Option<i32> = None;
    if let Err(failure) = (|| {
        held = Some(both::<ErrorParamsError>(
            Arc::new(move |item: Arc<String>| Ok(find(item.clone())?)),
            Arc::new(move |item: Arc<String>| Ok(word(item.clone())?)),
            key.clone(),
        )?);
        Ok::<_, ErrorParamsError>(())
    })() {
        caught = Some(failure.clone());
    }
    let n = if let Some(held) = held {
        held
    } else {
        let e = caught.clone().unwrap();
        return if temper_core::is::<Missing>(e.clone()) {
            Arc::new(format!(
                "no {}",
                temper_core::cast::<Missing>(e.clone()).unwrap().0.key
            ))
        } else if temper_core::is::<Unknown>(e.clone()) {
            Arc::new(format!(
                "unknown {}",
                temper_core::cast::<Unknown>(e.clone()).unwrap().0.word
            ))
        } else {
            panic!()
        };
    };
    Arc::new(n.to_string())
}

pub(crate) fn parts(keys: impl temper_core::ToList<Arc<String>>) -> Result<Arc<String>, Missing> {
    let keys = keys.to_list();
    let found: temper_core::List<Arc<String>> = temper_core::listed::try_filter::<_, Missing>(
        &keys,
        &(|k: Arc<String>| Ok(find(k.clone())? > 1)),
    )?;
    let total = temper_core::listed::try_reduce_from::<_, _, Missing>(
        &keys,
        0,
        &(|n: i32, k: Arc<String>| Ok(n.wrapping_add(find(k.clone())?))),
    )?;
    Ok(Arc::new(format!(
        "{} {total} {}",
        temper_core::listed::join(
            &found,
            Arc::new(",".to_string()),
            &(|k: Arc<String>| k.clone()),
        ),
        temper_core::listed::try_join::<_, Missing>(
            &keys,
            Arc::new("+".to_string()),
            &(|k: Arc<String>| Ok(Arc::new(find(k.clone())?.to_string()))),
        )?
    )))
}

static KS: OnceLock<temper_core::List<Arc<String>>> = OnceLock::new();

pub(crate) fn ks() -> temper_core::List<Arc<String>> {
    crate::support::initialized(|| KS.get()).clone()
}

pub(crate) fn reduced() -> Result<Arc<String>, Missing> {
    temper_core::listed::try_reduce::<_, Missing>(
        &ks(),
        &(|a: Arc<String>, b: Arc<String>| {
            if find(b.clone())? > 0 {
                Ok(Arc::new(format!("{a}{b}")))
            } else {
                Ok(a.clone())
            }
        }),
    )
}

pub(crate) fn sorted_by_key() -> Result<temper_core::List<Arc<String>>, Missing> {
    temper_core::listed::try_sorted::<_, Missing>(
        &ks(),
        &(|a: Arc<String>, b: Arc<String>| Ok(find(a.clone())?.wrapping_sub(find(b.clone())?))),
    )
}

pub(crate) fn sorted_here() -> Result<(), Missing> {
    let b: temper_core::ListBuilder<Arc<String>> = temper_core::listed::new_builder();
    temper_core::listed::add_all(&b, temper_core::Listed::new(ks()), None);
    temper_core::listed::try_sort::<_, Missing>(
        &b,
        &(|x: Arc<String>, y: Arc<String>| Ok(find(y.clone())?.wrapping_sub(find(x.clone())?))),
    )?;
    Ok(())
}

pub(crate) fn each() -> Result<(), Missing> {
    let length = temper_core::ListedTrait::len(&ks());
    let mut i: i32 = 0;
    while i < length {
        let k = temper_core::ListedTrait::get(&ks(), i);
        i = i.wrapping_add(1);
        println!("each {}", find(k.clone())?);
    }
    Ok(())
}

pub(crate) fn codes() -> Result<(), Missing> {
    let string = Arc::new("ox".to_string());
    let mut i: usize = 0usize;
    while temper_core::string::has_index(&string, i) {
        let c = temper_core::string::get(&string, i);
        i = temper_core::string::next(&string, i);
        println!("code {}", find(if c == 111 { "one" } else { "six" })?);
    }
    Ok(())
}

static M: OnceLock<temper_core::Map<Arc<String>, i32>> = OnceLock::new();

pub(crate) fn m() -> temper_core::Map<Arc<String>, i32> {
    crate::support::initialized(|| M.get()).clone()
}

pub(crate) fn entries() -> Result<(), Missing> {
    temper_core::mapped::for_each(
        &m(),
        &(|k: Arc<String>, v: i32| {
            println!("entry {k} {v}");
        }),
    );
    temper_core::mapped::try_for_each::<_, _, Missing>(
        &m(),
        &(|k: Arc<String>, v: i32| {
            println!("entry {} {v}", find(k.clone())?);
            Ok(())
        }),
    )?;
    Ok(())
}

pub(crate) fn listed() -> Result<temper_core::List<i32>, Missing> {
    temper_core::mapped::try_to_list_with::<_, _, _, Missing>(
        &m(),
        &(|k: Arc<String>, v: i32| Ok(find(k.clone())?.wrapping_add(v))),
    )
}

pub(crate) fn built() -> Result<temper_core::ListBuilder<i32>, Missing> {
    Ok(temper_core::ListedTrait::to_list_builder(
        &temper_core::mapped::try_to_list_with::<_, _, _, Missing>(
            &m(),
            &(|k: Arc<String>, v: i32| Ok(find(k.clone())?.wrapping_add(v))),
        )?,
    ))
}

struct HolderStruct<E: temper_core::Failure + Clone + Send + Sync + 'static> {
    n: i32,
    phantom_e: std::marker::PhantomData<E>,
}

#[derive(Clone)]
pub(crate) struct Holder<E: temper_core::Failure + Clone + Send + Sync + 'static>(
    Arc<HolderStruct<E>>,
);

impl<E: temper_core::Failure + Clone + Send + Sync + 'static> Holder<E> {
    pub fn new(
        f: Arc<dyn Fn(Arc<String>) -> Result<i32, E> + Send + Sync>,
        key: impl ToArcString,
    ) -> Result<Holder<E>, E> {
        let key = key.to_arc_string();
        Ok(Holder(Arc::new(HolderStruct {
            n: f(key.clone())?,
            phantom_e: std::marker::PhantomData,
        })))
    }
}

temper_core::impl_any_value_trait!(Holder<E>, [] where E: temper_core::Failure);

pub(crate) fn holding(key: impl ToArcString) -> Result<Holder<Missing>, Missing> {
    let key = key.to_arc_string();
    Holder::new(Arc::new(|a0: Arc<String>| find(a0)), key.clone())
}

pub(crate) fn map_twice<
    T: Clone + Send + Sync + 'static,
    E: temper_core::Failure + Clone + Send + Sync + 'static,
>(
    xs: impl temper_core::ToList<T>,
    f: Arc<dyn Fn(T) -> Result<T, E> + Send + Sync>,
) -> Result<temper_core::List<T>, E> {
    let xs = xs.to_list();
    let once: temper_core::List<T> = map_all::<_, _, E>(xs.clone(), f.clone())?;
    temper_core::listed::try_map::<_, _, E>(&once, &*f)
}

pub(crate) fn up_to_two(n: i32) -> Result<i32, Missing> {
    if n > 2 {
        return Err(Missing::new(Arc::new(n.to_string())));
    }
    Ok(n.wrapping_add(1))
}

/// Parameters: `x`.
pub(crate) type Step<E> = Arc<dyn Fn(i32) -> Result<i32, E> + Send + Sync>;

/// Parameters: `x`.
pub(crate) type PlainStep = Arc<dyn Fn(i32) -> i32 + Send + Sync>;

pub(crate) fn run_steps<E: temper_core::Failure + Clone + Send + Sync + 'static>(
    steps: impl temper_core::ToList<Step<E>>,
    x: i32,
) -> Result<i32, E> {
    let steps = steps.to_list();
    let mut t: i32 = 0;
    {
        let length = temper_core::ListedTrait::len(&steps);
        let mut i: i32 = 0;
        while i < length {
            let s: Step<E> = temper_core::ListedTrait::get(&steps, i);
            i = i.wrapping_add(1);
            t = t.wrapping_add(s(x)?);
        }
    }
    Ok(t)
}

pub(crate) fn add_step<E: temper_core::Failure + Clone + Send + Sync + 'static>(
    steps: temper_core::ListBuilder<Step<E>>,
    f: Step<E>,
) {
    temper_core::listed::add(&steps, f.clone(), None);
}

pub(crate) fn apply_plain(f: PlainStep, x: i32) -> i32 {
    f(x)
}

pub(crate) fn plus_one(n: i32) -> i32 {
    n.wrapping_add(1)
}

pub(crate) fn keyed(text: impl ToArcString) -> Result<Arc<String>, Missing> {
    let text = text.to_arc_string();
    temper_std::regex::Regex::new(temper_std::regex::RegexNode::new(
        temper_std::regex::Repeat::new(
            temper_std::regex::RegexNode::new(temper_std::regex::CodeSet::new(
                Arc::new(vec![temper_std::regex::CodePart::new(
                    temper_std::regex::CodeRange::new(97, 122),
                )]),
                Some(false),
            )),
            1,
            None,
            Some(false),
        ),
    ))
    .replace::<Missing>(
        text.clone(),
        Arc::new(move |m: temper_std::regex::Match| {
            println!("seen {}", m.full().value());
            Ok(Arc::new(find(m.full().value())?.to_string()))
        }),
    )
}

pub(crate) fn bracketed(m: temper_std::regex::Match) -> Arc<String> {
    Arc::new(format!("<{}>", m.full().value()))
}
