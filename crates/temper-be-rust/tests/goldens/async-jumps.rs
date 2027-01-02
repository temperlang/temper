use std::sync::{Arc, OnceLock, RwLock};
use temper_core::ToArcString;

pub(crate) fn init() -> temper_core::Result<()> {
    static INIT_ONCE: OnceLock<temper_core::Result<()>> = OnceLock::new();
    INIT_ONCE
        .get_or_init(|| {
            crate::support::run_async(Arc::new(move || {
                let case_index: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
                let steps: Arc<RwLock<Option<temper_core::List<Step>>>> =
                    Arc::new(RwLock::new(None));
                let turns: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
                let i: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
                let j: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
                let more: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
                let awaited: Arc<RwLock<Option<temper_core::Promise<i32>>>> =
                    Arc::new(RwLock::new(None));
                temper_core::SafeGenerator::from_fn({
                    let steps = steps.clone();
                    let turns = turns.clone();
                    let i = i.clone();
                    let j = j.clone();
                    let more = more.clone();
                    let case_index = case_index.clone();
                    let awaited = awaited.clone();
                    Arc::new(move |generator: temper_core::SafeGenerator<()>| loop {
                        let case_index_local = temper_core::read_locked(&case_index);
                        *case_index.write().unwrap() = -1;
                        match case_index_local {
                            0 => {
                                *steps.write().unwrap() = Some(Arc::new(vec![
                                    Arc::new(move || {
                                        returning(1);
                                    }),
                                    Arc::new(move || {
                                        returning(-1);
                                    }),
                                    Arc::new(move || {
                                        branching(1);
                                    }),
                                    Arc::new(move || {
                                        branching(3);
                                    }),
                                    Arc::new(move || {
                                        bubbling(1);
                                    }),
                                    Arc::new(move || {
                                        bubbling(-1);
                                    }),
                                    Arc::new(move || {
                                        panicking(1);
                                    }),
                                    Arc::new(move || {
                                        summing(1);
                                    }),
                                    Arc::new(move || {
                                        summing(-1);
                                    }),
                                    Arc::new(move || {
                                        Meter::new("meter").add(4);
                                    }),
                                    Arc::new(move || {
                                        Gauge::new(0).fill(6);
                                    }),
                                ]));
                                *turns.write().unwrap() = 0;
                                *i.write().unwrap() = 0;
                                *case_index.write().unwrap() = 1;
                            }
                            1 => {
                                if temper_core::read_locked(&i)
                                    < temper_core::ListedTrait::len(
                                        temper_core::read_locked(&steps).as_ref().unwrap(),
                                    )
                                {
                                    *case_index.write().unwrap() = 2;
                                } else {
                                    *case_index.write().unwrap() = 3;
                                }
                            }
                            2 => {
                                temper_core::ListedTrait::get(
                                    temper_core::read_locked(&steps).as_ref().unwrap(),
                                    temper_core::read_locked(&i),
                                )();
                                *j.write().unwrap() = 0;
                                *case_index.write().unwrap() = 4;
                            }
                            3 => {
                                println!("after {} turns", temper_core::read_locked(&turns));
                                return None;
                            }
                            4 => {
                                if temper_core::read_locked(&j) < 12 {
                                    *case_index.write().unwrap() = 5;
                                } else {
                                    *case_index.write().unwrap() = 6;
                                }
                            }
                            5 => {
                                *awaited.write().unwrap() = Some(pause());
                                *case_index.write().unwrap() = 9;
                                crate::support::awake_upon(
                                    temper_core::read_locked(&awaited).unwrap(),
                                    generator.clone(),
                                );
                                return Some(());
                            }
                            6 => {
                                *i.write().unwrap() = temper_core::read_locked(&i).wrapping_add(1);
                                *case_index.write().unwrap() = 1;
                            }
                            7 => {
                                *more.write().unwrap() = 0;
                                *case_index.write().unwrap() = 8;
                            }
                            8 => {
                                *turns.write().unwrap() = temper_core::read_locked(&turns)
                                    .wrapping_add(temper_core::read_locked(&more));
                                *j.write().unwrap() = temper_core::read_locked(&j).wrapping_add(1);
                                *case_index.write().unwrap() = 4;
                            }
                            9 => {
                                if (|| {
                                    *more.write().unwrap() = temper_core::read_locked(&awaited)
                                        .as_ref()
                                        .unwrap()
                                        .get()?;
                                    *case_index.write().unwrap() = 8;
                                    Ok::<_, temper_core::Error>(())
                                })()
                                .is_err()
                                {
                                    {
                                        *case_index.write().unwrap() = 7;
                                    };
                                }
                            }
                            _ => {
                                return None;
                            }
                        }
                    })
                })
            }));
            Ok(())
        })
        .clone()
}

pub(crate) fn soon(n: i32) -> temper_core::Promise<i32> {
    let pb: temper_core::PromiseBuilder<i32> = temper_core::PromiseBuilder::new();
    crate::support::run_async({
        let pb = pb.clone();
        Arc::new(move || {
            let case_index: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
            temper_core::SafeGenerator::from_fn({
                let pb = pb.clone();
                let case_index = case_index.clone();
                Arc::new(move |_generator: temper_core::SafeGenerator<()>| {
                    let case_index_local = temper_core::read_locked(&case_index);
                    *case_index.write().unwrap() = -1;
                    if case_index_local == 0 {
                        if n < 0 {
                            pb.break_promise();
                        } else {
                            pb.complete(n.wrapping_mul(2));
                        }
                        None
                    } else {
                        None
                    }
                })
            })
        })
    });
    pb.promise()
}

pub(crate) fn returning(n: i32) {
    crate::support::run_async(Arc::new(move || {
        let case_index: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
        let got: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
        let held: Arc<RwLock<Option<i32>>> = Arc::new(RwLock::new(None));
        let awaited: Arc<RwLock<Option<temper_core::Promise<i32>>>> = Arc::new(RwLock::new(None));
        temper_core::SafeGenerator::from_fn({
            let got = got.clone();
            let held = held.clone();
            let case_index = case_index.clone();
            let awaited = awaited.clone();
            Arc::new(move |generator: temper_core::SafeGenerator<()>| loop {
                let case_index_local = temper_core::read_locked(&case_index);
                *case_index.write().unwrap() = -1;
                match case_index_local {
                    0 => {
                        *held.write().unwrap() = None;
                        *case_index.write().unwrap() = 2;
                    }
                    1 => {
                        if temper_core::read_locked(&held).is_none() {
                            println!("returning {n}: broken");
                            return None;
                        } else {
                            *got.write().unwrap() = temper_core::read_locked(&held).unwrap();
                        }
                        println!("returning {n}: got {}", temper_core::read_locked(&got));
                        return None;
                    }
                    2 => {
                        *awaited.write().unwrap() = Some(soon(n));
                        *case_index.write().unwrap() = 3;
                        crate::support::awake_upon(
                            temper_core::read_locked(&awaited).unwrap(),
                            generator.clone(),
                        );
                        return Some(());
                    }
                    3 => {
                        if (|| {
                            *held.write().unwrap() =
                                Some(temper_core::read_locked(&awaited).as_ref().unwrap().get()?);
                            *case_index.write().unwrap() = 1;
                            Ok::<_, temper_core::Error>(())
                        })()
                        .is_err()
                        {
                            {
                                *case_index.write().unwrap() = 1;
                            };
                        }
                    }
                    _ => {
                        return None;
                    }
                }
            })
        })
    }));
}

pub(crate) fn branching(n: i32) {
    crate::support::run_async(Arc::new(move || {
        let case_index: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
        let first: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
        let size: Arc<RwLock<Arc<String>>> = Arc::new(RwLock::new(Arc::new(String::new())));
        let awaited: Arc<RwLock<Option<temper_core::Promise<i32>>>> = Arc::new(RwLock::new(None));
        temper_core::SafeGenerator::from_fn({
            let first = first.clone();
            let size = size.clone();
            let case_index = case_index.clone();
            let awaited = awaited.clone();
            Arc::new(move |generator: temper_core::SafeGenerator<()>| loop {
                let case_index_local = temper_core::read_locked(&case_index);
                *case_index.write().unwrap() = -1;
                match case_index_local {
                    0 => {
                        *awaited.write().unwrap() = Some(soon(1));
                        *case_index.write().unwrap() = 3;
                        crate::support::awake_upon(
                            temper_core::read_locked(&awaited).unwrap(),
                            generator.clone(),
                        );
                        return Some(());
                    }
                    1 => {
                        *first.write().unwrap() = -1;
                        *case_index.write().unwrap() = 2;
                    }
                    2 => {
                        if n > temper_core::read_locked(&first) {
                            println!("branching {n}: big");
                            return None;
                        } else {
                            *size.write().unwrap() = Arc::new("small".to_string());
                        }
                        println!("branching {n}: {}", temper_core::read_locked(&size));
                        return None;
                    }
                    3 => {
                        if (|| {
                            *first.write().unwrap() =
                                temper_core::read_locked(&awaited).as_ref().unwrap().get()?;
                            *case_index.write().unwrap() = 2;
                            Ok::<_, temper_core::Error>(())
                        })()
                        .is_err()
                        {
                            {
                                *case_index.write().unwrap() = 1;
                            };
                        }
                    }
                    _ => {
                        return None;
                    }
                }
            })
        })
    }));
}

pub(crate) fn bubbling(n: i32) {
    crate::support::run_async(Arc::new(move || {
        let case_index: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
        let got: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
        let awaited: Arc<RwLock<Option<temper_core::Promise<i32>>>> = Arc::new(RwLock::new(None));
        temper_core::SafeGenerator::from_fn({
            let got = got.clone();
            let case_index = case_index.clone();
            let awaited = awaited.clone();
            Arc::new(move |generator: temper_core::SafeGenerator<()>| loop {
                let case_index_local = temper_core::read_locked(&case_index);
                *case_index.write().unwrap() = -1;
                match case_index_local {
                    0 => {
                        *awaited.write().unwrap() = Some(soon(n));
                        *case_index.write().unwrap() = 4;
                        crate::support::awake_upon(
                            temper_core::read_locked(&awaited).unwrap(),
                            generator.clone(),
                        );
                        return Some(());
                    }
                    1 => {
                        println!("bubbling {n}: caught");
                        *case_index.write().unwrap() = -1;
                    }
                    2 => {
                        println!("bubbling {n}: broken");
                        {
                            *case_index.write().unwrap() = 1;
                        };
                    }
                    3 => {
                        println!("bubbling {n}: got {}", temper_core::read_locked(&got));
                        *case_index.write().unwrap() = -1;
                    }
                    4 => {
                        if (|| {
                            *got.write().unwrap() =
                                temper_core::read_locked(&awaited).as_ref().unwrap().get()?;
                            *case_index.write().unwrap() = 3;
                            Ok::<_, temper_core::Error>(())
                        })()
                        .is_err()
                        {
                            {
                                *case_index.write().unwrap() = 2;
                            };
                        }
                    }
                    _ => {
                        return None;
                    }
                }
            })
        })
    }));
}

pub(crate) fn shown(n: Option<i32>) -> Arc<String> {
    if let Some(n) = n {
        Arc::new(n.to_string())
    } else {
        Arc::new("none".to_string())
    }
}

pub(crate) fn panicking(n: i32) {
    crate::support::run_async(Arc::new(move || {
        let case_index: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
        let got: Arc<RwLock<Option<i32>>> = Arc::new(RwLock::new(None));
        let awaited: Arc<RwLock<Option<temper_core::Promise<i32>>>> = Arc::new(RwLock::new(None));
        temper_core::SafeGenerator::from_fn({
            let got = got.clone();
            let case_index = case_index.clone();
            let awaited = awaited.clone();
            Arc::new(move |generator: temper_core::SafeGenerator<()>| loop {
                let case_index_local = temper_core::read_locked(&case_index);
                *case_index.write().unwrap() = -1;
                match case_index_local {
                    0 => {
                        *awaited.write().unwrap() = Some(soon(n));
                        *case_index.write().unwrap() = 3;
                        crate::support::awake_upon(
                            temper_core::read_locked(&awaited).unwrap(),
                            generator.clone(),
                        );
                        return Some(());
                    }
                    1 => {
                        println!("unreached");
                        panic!();
                    }
                    2 => {
                        println!(
                            "panicking {n}: got {}",
                            shown(temper_core::read_locked(&got))
                        );
                        return None;
                    }
                    3 => {
                        if (|| {
                            *got.write().unwrap() =
                                Some(temper_core::read_locked(&awaited).as_ref().unwrap().get()?);
                            *case_index.write().unwrap() = 2;
                            Ok::<_, temper_core::Error>(())
                        })()
                        .is_err()
                        {
                            {
                                *case_index.write().unwrap() = 1;
                            };
                        }
                    }
                    _ => {
                        return None;
                    }
                }
            })
        })
    }));
}

pub(crate) fn summing(last: i32) {
    crate::support::run_async(Arc::new(move || {
        let case_index: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
        let sum: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
        let i: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
        let got: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
        let got2: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
        let awaited: Arc<RwLock<Option<temper_core::Promise<i32>>>> = Arc::new(RwLock::new(None));
        let awaited2: Arc<RwLock<Option<temper_core::Promise<i32>>>> = Arc::new(RwLock::new(None));
        temper_core::SafeGenerator::from_fn({
            let sum = sum.clone();
            let i = i.clone();
            let got = got.clone();
            let got2 = got2.clone();
            let case_index = case_index.clone();
            let awaited = awaited.clone();
            let awaited2 = awaited2.clone();
            Arc::new(move |generator: temper_core::SafeGenerator<()>| loop {
                let case_index_local = temper_core::read_locked(&case_index);
                *case_index.write().unwrap() = -1;
                match case_index_local {
                    0 => {
                        *sum.write().unwrap() = 0;
                        *case_index.write().unwrap() = 3;
                    }
                    1 => {
                        *sum.write().unwrap() = temper_core::read_locked(&sum).wrapping_neg();
                        *case_index.write().unwrap() = 2;
                    }
                    2 => {
                        println!("summing to {last}: {}", temper_core::read_locked(&sum));
                        return None;
                    }
                    3 => {
                        *i.write().unwrap() = 3;
                        *case_index.write().unwrap() = 4;
                    }
                    4 => {
                        if temper_core::read_locked(&i) >= last {
                            *case_index.write().unwrap() = 5;
                        } else {
                            *case_index.write().unwrap() = 6;
                        }
                    }
                    5 => {
                        *awaited.write().unwrap() = Some(soon(temper_core::read_locked(&i)));
                        *case_index.write().unwrap() = 7;
                        crate::support::awake_upon(
                            temper_core::read_locked(&awaited).unwrap(),
                            generator.clone(),
                        );
                        return Some(());
                    }
                    6 => {
                        if temper_core::read_locked(&sum) > 11 {
                            *case_index.write().unwrap() = 8;
                        } else {
                            *case_index.write().unwrap() = 9;
                        }
                    }
                    7 => {
                        if (|| {
                            *got.write().unwrap() =
                                temper_core::read_locked(&awaited).as_ref().unwrap().get()?;
                            *sum.write().unwrap() = temper_core::read_locked(&sum)
                                .wrapping_add(temper_core::read_locked(&got));
                            *i.write().unwrap() = temper_core::read_locked(&i).wrapping_sub(1);
                            *case_index.write().unwrap() = 4;
                            Ok::<_, temper_core::Error>(())
                        })()
                        .is_err()
                        {
                            {
                                *case_index.write().unwrap() = 1;
                            };
                        }
                    }
                    8 => {
                        *awaited2.write().unwrap() = Some(soon(50));
                        *case_index.write().unwrap() = 10;
                        crate::support::awake_upon(
                            temper_core::read_locked(&awaited2).unwrap(),
                            generator.clone(),
                        );
                        return Some(());
                    }
                    9 => {
                        *case_index.write().unwrap() = 2;
                    }
                    10 => {
                        if (|| {
                            *got2.write().unwrap() = temper_core::read_locked(&awaited2)
                                .as_ref()
                                .unwrap()
                                .get()?;
                            *sum.write().unwrap() = temper_core::read_locked(&sum)
                                .wrapping_add(temper_core::read_locked(&got2));
                            *case_index.write().unwrap() = 9;
                            Ok::<_, temper_core::Error>(())
                        })()
                        .is_err()
                        {
                            {
                                *case_index.write().unwrap() = 1;
                            };
                        }
                    }
                    _ => {
                        return None;
                    }
                }
            })
        })
    }));
}

struct MeterStruct {
    name: Arc<String>,
    total: RwLock<i32>,
}

#[derive(Clone)]
pub(crate) struct Meter(Arc<MeterStruct>);

impl Meter {
    pub fn new(name: impl ToArcString) -> Meter {
        let name = name.to_arc_string();
        Meter(Arc::new(MeterStruct {
            name,
            total: RwLock::new(0),
        }))
    }

    pub fn add(&self, n: i32) {
        crate::support::run_async({
            let this = self.clone();
            Arc::new(move || {
                let case_index: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
                let got: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
                let awaited: Arc<RwLock<Option<temper_core::Promise<i32>>>> =
                    Arc::new(RwLock::new(None));
                temper_core::SafeGenerator::from_fn({
                    let got = got.clone();
                    let case_index = case_index.clone();
                    let awaited = awaited.clone();
                    let this = this.clone();
                    Arc::new(move |generator: temper_core::SafeGenerator<()>| loop {
                        let case_index_local = temper_core::read_locked(&case_index);
                        *case_index.write().unwrap() = -1;
                        match case_index_local {
                            0 => {
                                *awaited.write().unwrap() = Some(soon(n));
                                *case_index.write().unwrap() = 3;
                                crate::support::awake_upon(
                                    temper_core::read_locked(&awaited).unwrap(),
                                    generator.clone(),
                                );
                                return Some(());
                            }
                            1 => {
                                *got.write().unwrap() = 0;
                                *case_index.write().unwrap() = 2;
                            }
                            2 => {
                                {
                                    let mut total = this.0.total.write().unwrap();
                                    *total = (*total).wrapping_add(temper_core::read_locked(&got));
                                }
                                println!("{} {}", this.0.name, this.total());
                                return None;
                            }
                            3 => {
                                if (|| {
                                    *got.write().unwrap() = temper_core::read_locked(&awaited)
                                        .as_ref()
                                        .unwrap()
                                        .get()?;
                                    *case_index.write().unwrap() = 2;
                                    Ok::<_, temper_core::Error>(())
                                })()
                                .is_err()
                                {
                                    {
                                        *case_index.write().unwrap() = 1;
                                    };
                                }
                            }
                            _ => {
                                return None;
                            }
                        }
                    })
                })
            })
        });
    }

    pub fn total(&self) -> i32 {
        *self.0.total.read().unwrap()
    }
}

temper_core::impl_any_value_trait!(Meter, []);

struct GaugeStruct {
    level: RwLock<i32>,
}

#[derive(Clone)]
pub(crate) struct Gauge(Arc<GaugeStruct>);

impl Gauge {
    pub fn new(level: i32) -> Gauge {
        Gauge(Arc::new(GaugeStruct {
            level: RwLock::new(level),
        }))
    }

    pub fn fill(&self, n: i32) {
        crate::support::run_async({
            let this = self.clone();
            Arc::new(move || {
                let case_index: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
                let t: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
                let awaited: Arc<RwLock<Option<temper_core::Promise<i32>>>> =
                    Arc::new(RwLock::new(None));
                temper_core::SafeGenerator::from_fn({
                    let case_index = case_index.clone();
                    let t = t.clone();
                    let awaited = awaited.clone();
                    let this = this.clone();
                    Arc::new(move |generator: temper_core::SafeGenerator<()>| loop {
                        let case_index_local = temper_core::read_locked(&case_index);
                        *case_index.write().unwrap() = -1;
                        match case_index_local {
                            0 => {
                                *awaited.write().unwrap() = Some(soon(n));
                                *case_index.write().unwrap() = 3;
                                crate::support::awake_upon(
                                    temper_core::read_locked(&awaited).unwrap(),
                                    generator.clone(),
                                );
                                return Some(());
                            }
                            1 => {
                                *t.write().unwrap() = -1;
                                *case_index.write().unwrap() = 2;
                            }
                            2 => {
                                *this.0.level.write().unwrap() = temper_core::read_locked(&t);
                                println!("gauge {}", this.level());
                                return None;
                            }
                            3 => {
                                if (|| {
                                    *t.write().unwrap() = temper_core::read_locked(&awaited)
                                        .as_ref()
                                        .unwrap()
                                        .get()?;
                                    *case_index.write().unwrap() = 2;
                                    Ok::<_, temper_core::Error>(())
                                })()
                                .is_err()
                                {
                                    {
                                        *case_index.write().unwrap() = 1;
                                    };
                                }
                            }
                            _ => {
                                return None;
                            }
                        }
                    })
                })
            })
        });
    }

    pub fn level(&self) -> i32 {
        *self.0.level.read().unwrap()
    }
}

temper_core::impl_any_value_trait!(Gauge, []);

pub(crate) type Step = Arc<dyn Fn() + Send + Sync>;

pub(crate) fn pause() -> temper_core::Promise<i32> {
    soon(1)
}
