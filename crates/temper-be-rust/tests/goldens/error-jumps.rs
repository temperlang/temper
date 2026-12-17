use std::convert::Infallible;
use std::sync::{Arc, OnceLock, RwLock};
use temper_core::ToArcString;

pub(crate) fn init() -> temper_core::Result<()> {
    static INIT_ONCE: OnceLock<temper_core::Result<()>> = OnceLock::new();
    INIT_ONCE
        .get_or_init(|| {
            println!(
                "{}",
                scan(Arc::new(vec![
                    Arc::new("a".to_string()),
                    Arc::new("x".to_string()),
                    Arc::new("stop".to_string()),
                    Arc::new("a".to_string()),
                ]))
            );
            println!("{} {}", found("x"), found("a"));
            println!(
                "{}",
                skim(Arc::new(vec![
                    Arc::new("a".to_string()),
                    Arc::new("z".to_string()),
                    Arc::new("y".to_string()),
                    Arc::new("skip".to_string()),
                    Arc::new("b".to_string()),
                    Arc::new("stop".to_string()),
                    Arc::new("c".to_string()),
                ]))
            );
            let caught: temper_core::Generator<i32> = generated(Arc::new(move || {
                let case_index: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
                let i: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
                let e: Arc<RwLock<Option<TooBig>>> = Arc::new(RwLock::new(None));
                let t: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
                Ok(temper_core::Generator::from_fn({
                    let i = i.clone();
                    let e = e.clone();
                    let case_index = case_index.clone();
                    let t = t.clone();
                    Arc::new(move |_generator: temper_core::Generator<i32>| loop {
                        let case_index_local = temper_core::read_locked(&case_index);
                        *case_index.write().unwrap() = -1;
                        match case_index_local {
                            0 => {
                                *i.write().unwrap() = 1;
                                *case_index.write().unwrap() = 1;
                            }
                            1 => {
                                if temper_core::read_locked(&i) < 5 {
                                    *case_index.write().unwrap() = 2;
                                } else {
                                    *case_index.write().unwrap() = -1;
                                }
                            }
                            2 => {
                                *case_index.write().unwrap() = 5;
                                return Ok(Some(temper_core::read_locked(&i).wrapping_mul(10)));
                            }
                            3 => {
                                *case_index.write().unwrap() = 4;
                                return Ok(Some(
                                    temper_core::read_locked(&e)
                                        .as_ref()
                                        .unwrap()
                                        .0
                                        .n
                                        .wrapping_neg(),
                                ));
                            }
                            4 => {
                                *i.write().unwrap() = temper_core::read_locked(&i).wrapping_add(1);
                                *case_index.write().unwrap() = 1;
                            }
                            5 => {
                                if let Err(failure) = (|| {
                                    *t.write().unwrap() = checked(temper_core::read_locked(&i))?;
                                    Ok::<_, TooBig>(())
                                })() {
                                    *e.write().unwrap() = Some(failure.clone());
                                    *case_index.write().unwrap() = 3;
                                    continue;
                                }
                                *case_index.write().unwrap() = 4;
                                return Ok(Some(temper_core::read_locked(&t)));
                            }
                            _ => {
                                return Ok(None);
                            }
                        }
                    })
                }))
            }));
            let taken: temper_core::ListBuilder<Arc<String>> = temper_core::listed::new_builder();
            loop {
                let mut failed = false;
                let mut held: Option<Option<i32>> = None;
                if (|| {
                    held = Some(caught.next()?);
                    Ok::<_, temper_core::BrokenGenerator>(())
                })()
                .is_err()
                {
                    {
                        failed = true;
                    };
                }
                let r: Option<i32> = if failed {
                    break;
                } else {
                    held.unwrap()
                };
                if let Some(r) = r {
                    temper_core::listed::add(&taken, Arc::new(r.to_string()), None);
                } else {
                    break;
                }
            }
            println!(
                "{}",
                temper_core::listed::join(
                    &taken,
                    Arc::new(" ".to_string()),
                    &(|s: Arc<String>| s.clone()),
                )
            );
            let nested: temper_core::Generator<i32> = generated(Arc::new(move || {
                let case_index: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
                let caught: Arc<RwLock<Option<TooBig>>> = Arc::new(RwLock::new(None));
                let e2: Arc<RwLock<Option<TooBig>>> = Arc::new(RwLock::new(None));
                let e: Arc<RwLock<Option<TooBig>>> = Arc::new(RwLock::new(None));
                let t: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
                let t2: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
                let t3: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
                Ok(temper_core::Generator::from_fn({
                    let e = e.clone();
                    let e2 = e2.clone();
                    let caught = caught.clone();
                    let case_index = case_index.clone();
                    let t = t.clone();
                    let t2 = t2.clone();
                    let t3 = t3.clone();
                    Arc::new(move |_generator: temper_core::Generator<i32>| loop {
                        let case_index_local = temper_core::read_locked(&case_index);
                        *case_index.write().unwrap() = -1;
                        match case_index_local {
                            0 => {
                                *case_index.write().unwrap() = 4;
                                return Ok(Some(1));
                            }
                            1 => {
                                return Err(temper_core::with_cause(
                                    temper_core::BrokenGenerator::new(),
                                    temper_core::read_locked(&caught).unwrap(),
                                ));
                            }
                            2 => {
                                *case_index.write().unwrap() = 3;
                                return Ok(Some(
                                    temper_core::read_locked(&e2)
                                        .as_ref()
                                        .unwrap()
                                        .0
                                        .n
                                        .wrapping_mul(100),
                                ));
                            }
                            3 => {
                                if let Err(failure) = (|| {
                                    *t3.write().unwrap() = checked(7)?;
                                    Ok::<_, TooBig>(())
                                })() {
                                    *caught.write().unwrap() = Some(failure.clone());
                                    *case_index.write().unwrap() = 1;
                                    continue;
                                }
                                *case_index.write().unwrap() = -1;
                                return Ok(Some(temper_core::read_locked(&t3)));
                            }
                            4 => {
                                if let Err(failure) = (|| {
                                    *t.write().unwrap() = checked(5)?;
                                    Ok::<_, TooBig>(())
                                })() {
                                    *e.write().unwrap() = Some(failure.clone());
                                    *case_index.write().unwrap() = 5;
                                    continue;
                                }
                                *case_index.write().unwrap() = 6;
                                return Ok(Some(temper_core::read_locked(&t)));
                            }
                            5 => {
                                *case_index.write().unwrap() = 7;
                                return Ok(Some(
                                    temper_core::read_locked(&e)
                                        .as_ref()
                                        .unwrap()
                                        .0
                                        .n
                                        .wrapping_neg(),
                                ));
                            }
                            6 => {
                                *case_index.write().unwrap() = 3;
                                return Ok(Some(99));
                            }
                            7 => {
                                if let Err(failure) = (|| {
                                    *t2.write().unwrap() = checked(
                                        temper_core::read_locked(&e)
                                            .as_ref()
                                            .unwrap()
                                            .0
                                            .n
                                            .wrapping_add(1),
                                    )?;
                                    Ok::<_, TooBig>(())
                                })() {
                                    *e2.write().unwrap() = Some(failure.clone());
                                    *case_index.write().unwrap() = 2;
                                    continue;
                                }
                                *case_index.write().unwrap() = 6;
                                return Ok(Some(temper_core::read_locked(&t2)));
                            }
                            _ => {
                                return Ok(None);
                            }
                        }
                    })
                }))
            }));
            let got: temper_core::ListBuilder<Arc<String>> = temper_core::listed::new_builder();
            loop {
                let mut failed2 = false;
                let mut caught2: Option<temper_core::BrokenGenerator> = None;
                let mut held2: Option<Option<i32>> = None;
                if let Err(failure) = (|| {
                    held2 = Some(nested.next()?);
                    Ok::<_, temper_core::BrokenGenerator>(())
                })() {
                    caught2 = Some(failure.clone());
                    failed2 = true;
                }
                let r2: Option<i32> = if failed2 {
                    let e = caught2.clone().unwrap();
                    temper_core::listed::add(
                        &got,
                        Arc::new(format!("broken by {}", {
                            let subject = {
                                let subject2 = temper_core::Failure::cause(&e);
                                subject2.as_ref().map(|subject2| subject2.message())
                            };
                            subject
                                .clone()
                                .unwrap_or_else(|| Arc::new("nothing".to_string()))
                        })),
                        None,
                    );
                    break;
                } else {
                    held2.unwrap()
                };
                if let Some(r2) = r2 {
                    temper_core::listed::add(&got, Arc::new(r2.to_string()), None);
                } else {
                    break;
                }
            }
            println!(
                "{}",
                temper_core::listed::join(
                    &got,
                    Arc::new(" ".to_string()),
                    &(|s: Arc<String>| s.clone()),
                )
            );
            let leaving: temper_core::Generator<i32> = generated(Arc::new(move || {
                let case_index: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
                let i: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
                let v: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
                let caught: Arc<RwLock<Option<TooBig>>> = Arc::new(RwLock::new(None));
                let held: Arc<RwLock<Option<i32>>> = Arc::new(RwLock::new(None));
                let e: Arc<RwLock<Option<TooBig>>> = Arc::new(RwLock::new(None));
                Ok(temper_core::Generator::from_fn({
                    let i = i.clone();
                    let v = v.clone();
                    let caught = caught.clone();
                    let held = held.clone();
                    let e = e.clone();
                    let case_index = case_index.clone();
                    Arc::new(move |_generator: temper_core::Generator<i32>| loop {
                        let case_index_local = temper_core::read_locked(&case_index);
                        *case_index.write().unwrap() = -1;
                        match case_index_local {
                            0 => {
                                *i.write().unwrap() = 1;
                                *case_index.write().unwrap() = 1;
                            }
                            1 => {
                                if temper_core::read_locked(&i) < 9 {
                                    *case_index.write().unwrap() = 2;
                                } else {
                                    *case_index.write().unwrap() = 3;
                                }
                            }
                            2 => {
                                {}
                                *caught.write().unwrap() = None;
                                *held.write().unwrap() = None;
                                if let Err(failure) = (|| {
                                    *held.write().unwrap() =
                                        Some(checked(temper_core::read_locked(&i))?);
                                    Ok::<_, TooBig>(())
                                })() {
                                    *caught.write().unwrap() = Some(failure.clone());
                                }
                                if temper_core::read_locked(&held).is_none() {
                                    *case_index.write().unwrap() = 4;
                                } else {
                                    *case_index.write().unwrap() = 6;
                                }
                            }
                            3 => {
                                *case_index.write().unwrap() = -1;
                                return Ok(Some(100));
                            }
                            4 => {
                                *e.write().unwrap() =
                                    Some(temper_core::read_locked(&caught).unwrap());
                                *case_index.write().unwrap() = 7;
                                return Ok(Some(
                                    temper_core::read_locked(&e)
                                        .as_ref()
                                        .unwrap()
                                        .0
                                        .n
                                        .wrapping_neg(),
                                ));
                            }
                            5 => {
                                *case_index.write().unwrap() = 8;
                                return Ok(Some(temper_core::read_locked(&v)));
                            }
                            6 => {
                                {
                                    *v.write().unwrap() = temper_core::read_locked(&held).unwrap();
                                }
                                *case_index.write().unwrap() = 5;
                            }
                            7 => {
                                if temper_core::read_locked(&e).as_ref().unwrap().0.n == 3 {
                                    {
                                        *i.write().unwrap() =
                                            temper_core::read_locked(&i).wrapping_add(1);
                                        {
                                            *case_index.write().unwrap() = 1;
                                            continue;
                                        }
                                    }
                                }
                                *case_index.write().unwrap() = 3;
                            }
                            8 => {
                                *i.write().unwrap() = temper_core::read_locked(&i).wrapping_add(1);
                                *case_index.write().unwrap() = 1;
                            }
                            _ => {
                                return Ok(None);
                            }
                        }
                    })
                }))
            }));
            let left: temper_core::ListBuilder<Arc<String>> = temper_core::listed::new_builder();
            loop {
                let mut failed3 = false;
                let mut held3: Option<Option<i32>> = None;
                if (|| {
                    held3 = Some(leaving.next()?);
                    Ok::<_, temper_core::BrokenGenerator>(())
                })()
                .is_err()
                {
                    {
                        failed3 = true;
                    };
                }
                let r3: Option<i32> = if failed3 {
                    break;
                } else {
                    held3.unwrap()
                };
                if let Some(r3) = r3 {
                    temper_core::listed::add(&left, Arc::new(r3.to_string()), None);
                } else {
                    break;
                }
            }
            println!(
                "{}",
                temper_core::listed::join(
                    &left,
                    Arc::new(" ".to_string()),
                    &(|s: Arc<String>| s.clone()),
                )
            );
            crate::support::run_async(Arc::new(move || {
                let case_index: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
                let a: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
                let b: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
                let inner: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
                let d: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
                let x: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
                let c: Arc<RwLock<Arc<String>>> = Arc::new(RwLock::new(Arc::new(String::new())));
                let i: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
                let got: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
                let n: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
                let left: Arc<RwLock<Arc<String>>> = Arc::new(RwLock::new(Arc::new(String::new())));
                let i2: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
                let v: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
                let caught: Arc<RwLock<Option<TooBig>>> = Arc::new(RwLock::new(None));
                let held: Arc<RwLock<Option<i32>>> = Arc::new(RwLock::new(None));
                let big: Arc<RwLock<Option<TooBig>>> = Arc::new(RwLock::new(None));
                let m: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
                let e: Arc<RwLock<Option<TooBig>>> = Arc::new(RwLock::new(None));
                let t: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
                let awaited: Arc<RwLock<Option<temper_core::Promise<i32>>>> =
                    Arc::new(RwLock::new(None));
                let t2: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
                let awaited2: Arc<RwLock<Option<temper_core::Promise<i32>>>> =
                    Arc::new(RwLock::new(None));
                let e2: Arc<RwLock<Option<TooBig>>> = Arc::new(RwLock::new(None));
                let awaited3: Arc<RwLock<Option<temper_core::Promise<i32>>>> =
                    Arc::new(RwLock::new(None));
                let awaited4: Arc<RwLock<Option<temper_core::Promise<i32>>>> =
                    Arc::new(RwLock::new(None));
                let t3: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
                let awaited5: Arc<RwLock<Option<temper_core::Promise<i32>>>> =
                    Arc::new(RwLock::new(None));
                let awaited6: Arc<RwLock<Option<temper_core::Promise<i32>>>> =
                    Arc::new(RwLock::new(None));
                let t4: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
                let awaited7: Arc<RwLock<Option<temper_core::Promise<i32>>>> =
                    Arc::new(RwLock::new(None));
                let e3: Arc<RwLock<Option<TooBig>>> = Arc::new(RwLock::new(None));
                let awaited8: Arc<RwLock<Option<temper_core::Promise<i32>>>> =
                    Arc::new(RwLock::new(None));
                let awaited9: Arc<RwLock<Option<temper_core::Promise<i32>>>> =
                    Arc::new(RwLock::new(None));
                let failure: Arc<RwLock<Option<TooBig>>> = Arc::new(RwLock::new(None));
                let t5: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
                let awaited10: Arc<RwLock<Option<temper_core::Promise<i32>>>> =
                    Arc::new(RwLock::new(None));
                let awaited11: Arc<RwLock<Option<temper_core::Promise<i32>>>> =
                    Arc::new(RwLock::new(None));
                temper_core::SafeGenerator::from_fn({
                    let a = a.clone();
                    let e = e.clone();
                    let b = b.clone();
                    let inner = inner.clone();
                    let e2 = e2.clone();
                    let d = d.clone();
                    let x = x.clone();
                    let c = c.clone();
                    let i = i.clone();
                    let got = got.clone();
                    let e3 = e3.clone();
                    let n = n.clone();
                    let left = left.clone();
                    let i2 = i2.clone();
                    let v = v.clone();
                    let caught = caught.clone();
                    let failure = failure.clone();
                    let held = held.clone();
                    let big = big.clone();
                    let m = m.clone();
                    let case_index = case_index.clone();
                    let t = t.clone();
                    let awaited = awaited.clone();
                    let t2 = t2.clone();
                    let awaited2 = awaited2.clone();
                    let awaited3 = awaited3.clone();
                    let awaited4 = awaited4.clone();
                    let t3 = t3.clone();
                    let awaited5 = awaited5.clone();
                    let awaited6 = awaited6.clone();
                    let t4 = t4.clone();
                    let awaited7 = awaited7.clone();
                    let awaited8 = awaited8.clone();
                    let awaited9 = awaited9.clone();
                    let t5 = t5.clone();
                    let awaited10 = awaited10.clone();
                    let awaited11 = awaited11.clone();
                    Arc::new(move |generator: temper_core::SafeGenerator<()>| loop {
                        let case_index_local = temper_core::read_locked(&case_index);
                        *case_index.write().unwrap() = -1;
                        match case_index_local {
                            0 => {
                                *awaited.write().unwrap() = Some(resolved(3));
                                *case_index.write().unwrap() = 5;
                                crate::support::awake_upon(
                                    temper_core::read_locked(&awaited).unwrap(),
                                    generator.clone(),
                                );
                                return Some(());
                            }
                            1 => {
                                *awaited2.write().unwrap() = Some(resolved(100));
                                *case_index.write().unwrap() = 8;
                                crate::support::awake_upon(
                                    temper_core::read_locked(&awaited2).unwrap(),
                                    generator.clone(),
                                );
                                return Some(());
                            }
                            2 => {
                                *awaited3.write().unwrap() = Some(broken());
                                *case_index.write().unwrap() = 13;
                                crate::support::awake_upon(
                                    temper_core::read_locked(&awaited3).unwrap(),
                                    generator.clone(),
                                );
                                return Some(());
                            }
                            3 => {
                                *t.write().unwrap() = 0;
                                *case_index.write().unwrap() = 4;
                            }
                            4 => {
                                if let Err(failure2) = (|| {
                                    *a.write().unwrap() = checked(temper_core::read_locked(&t))?;
                                    Ok::<_, TooBig>(())
                                })() {
                                    *e.write().unwrap() = Some(failure2.clone());
                                    *case_index.write().unwrap() = 1;
                                    continue;
                                }
                                *case_index.write().unwrap() = 2;
                            }
                            5 => {
                                if (|| {
                                    *t.write().unwrap() = temper_core::read_locked(&awaited)
                                        .as_ref()
                                        .unwrap()
                                        .get()?;
                                    Ok::<_, temper_core::BrokenPromise>(())
                                })()
                                .is_err()
                                {
                                    {
                                        *case_index.write().unwrap() = 3;
                                        continue;
                                    };
                                }
                                *case_index.write().unwrap() = 4;
                            }
                            6 => {
                                *t2.write().unwrap() = 0;
                                *case_index.write().unwrap() = 7;
                            }
                            7 => {
                                *a.write().unwrap() = temper_core::read_locked(&t2).wrapping_add(
                                    temper_core::read_locked(&e).as_ref().unwrap().0.n,
                                );
                                *case_index.write().unwrap() = 2;
                            }
                            8 => {
                                if (|| {
                                    *t2.write().unwrap() = temper_core::read_locked(&awaited2)
                                        .as_ref()
                                        .unwrap()
                                        .get()?;
                                    Ok::<_, temper_core::BrokenPromise>(())
                                })()
                                .is_err()
                                {
                                    {
                                        *case_index.write().unwrap() = 6;
                                        continue;
                                    };
                                }
                                *case_index.write().unwrap() = 7;
                            }
                            9 => {
                                *b.write().unwrap() = temper_core::read_locked(&e2)
                                    .as_ref()
                                    .unwrap()
                                    .0
                                    .n
                                    .wrapping_neg();
                                *case_index.write().unwrap() = 10;
                            }
                            10 => {
                                *awaited6.write().unwrap() = Some(resolved(1));
                                *case_index.write().unwrap() = 21;
                                crate::support::awake_upon(
                                    temper_core::read_locked(&awaited6).unwrap(),
                                    generator.clone(),
                                );
                                return Some(());
                            }
                            11 => {
                                *awaited4.write().unwrap() = Some(resolved(7));
                                *case_index.write().unwrap() = 15;
                                crate::support::awake_upon(
                                    temper_core::read_locked(&awaited4).unwrap(),
                                    generator.clone(),
                                );
                                return Some(());
                            }
                            12 => {
                                *awaited5.write().unwrap() = Some(resolved(1));
                                *case_index.write().unwrap() = 18;
                                crate::support::awake_upon(
                                    temper_core::read_locked(&awaited5).unwrap(),
                                    generator.clone(),
                                );
                                return Some(());
                            }
                            13 => {
                                if (|| {
                                    *inner.write().unwrap() = temper_core::read_locked(&awaited3)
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
                                *case_index.write().unwrap() = 12;
                            }
                            14 => {
                                *inner.write().unwrap() = 0;
                                *case_index.write().unwrap() = 12;
                            }
                            15 => {
                                if (|| {
                                    *inner.write().unwrap() = temper_core::read_locked(&awaited4)
                                        .as_ref()
                                        .unwrap()
                                        .get()?;
                                    Ok::<_, temper_core::BrokenPromise>(())
                                })()
                                .is_err()
                                {
                                    {
                                        *case_index.write().unwrap() = 14;
                                        continue;
                                    };
                                }
                                *case_index.write().unwrap() = 12;
                            }
                            16 => {
                                *t3.write().unwrap() = 0;
                                *case_index.write().unwrap() = 17;
                            }
                            17 => {
                                if let Err(failure2) = (|| {
                                    *b.write().unwrap() = checked(
                                        temper_core::read_locked(&inner)
                                            .wrapping_add(temper_core::read_locked(&t3)),
                                    )?;
                                    Ok::<_, TooBig>(())
                                })() {
                                    *e2.write().unwrap() = Some(failure2.clone());
                                    *case_index.write().unwrap() = 9;
                                    continue;
                                }
                                *case_index.write().unwrap() = 10;
                            }
                            18 => {
                                if (|| {
                                    *t3.write().unwrap() = temper_core::read_locked(&awaited5)
                                        .as_ref()
                                        .unwrap()
                                        .get()?;
                                    Ok::<_, temper_core::BrokenPromise>(())
                                })()
                                .is_err()
                                {
                                    {
                                        *case_index.write().unwrap() = 16;
                                        continue;
                                    };
                                }
                                *case_index.write().unwrap() = 17;
                            }
                            19 => {
                                *d.write().unwrap() = -1;
                                *case_index.write().unwrap() = 20;
                            }
                            20 => {
                                *c.write().unwrap() = Arc::new(String::new());
                                *i.write().unwrap() = 1;
                                *case_index.write().unwrap() = 23;
                            }
                            21 => {
                                if (|| {
                                    *x.write().unwrap() = temper_core::read_locked(&awaited6)
                                        .as_ref()
                                        .unwrap()
                                        .get()?;
                                    *awaited7.write().unwrap() = Some(broken());
                                    Ok::<_, temper_core::BrokenPromise>(())
                                })()
                                .is_err()
                                {
                                    {
                                        *case_index.write().unwrap() = 19;
                                        continue;
                                    };
                                }
                                *case_index.write().unwrap() = 22;
                                crate::support::awake_upon(
                                    temper_core::read_locked(&awaited7).unwrap(),
                                    generator.clone(),
                                );
                                return Some(());
                            }
                            22 => {
                                if (|| {
                                    *t4.write().unwrap() = temper_core::read_locked(&awaited7)
                                        .as_ref()
                                        .unwrap()
                                        .get()?;
                                    *d.write().unwrap() = temper_core::read_locked(&x)
                                        .wrapping_add(temper_core::read_locked(&t4));
                                    Ok::<_, temper_core::BrokenPromise>(())
                                })()
                                .is_err()
                                {
                                    {
                                        *case_index.write().unwrap() = 19;
                                        continue;
                                    };
                                }
                                *case_index.write().unwrap() = 20;
                            }
                            23 => {
                                if temper_core::read_locked(&i) < 5 {
                                    *case_index.write().unwrap() = 24;
                                } else {
                                    *case_index.write().unwrap() = 25;
                                }
                            }
                            24 => {
                                *awaited8.write().unwrap() =
                                    Some(resolved(temper_core::read_locked(&i)));
                                *case_index.write().unwrap() = 30;
                                crate::support::awake_upon(
                                    temper_core::read_locked(&awaited8).unwrap(),
                                    generator.clone(),
                                );
                                return Some(());
                            }
                            25 => {
                                println!(
                                    "{} {} {}{}",
                                    temper_core::read_locked(&a),
                                    temper_core::read_locked(&b),
                                    temper_core::read_locked(&d),
                                    temper_core::read_locked(&c)
                                );
                                *left.write().unwrap() = Arc::new(String::new());
                                *i2.write().unwrap() = 1;
                                *case_index.write().unwrap() = 37;
                            }
                            26 => {
                                *awaited9.write().unwrap() = Some(resolved(
                                    temper_core::read_locked(&e3)
                                        .as_ref()
                                        .unwrap()
                                        .0
                                        .n
                                        .wrapping_neg(),
                                ));
                                *case_index.write().unwrap() = 36;
                                crate::support::awake_upon(
                                    temper_core::read_locked(&awaited9).unwrap(),
                                    generator.clone(),
                                );
                                return Some(());
                            }
                            27 => {
                                *i.write().unwrap() = temper_core::read_locked(&i).wrapping_add(1);
                                *case_index.write().unwrap() = 23;
                            }
                            28 => {
                                *got.write().unwrap() = 0;
                                *case_index.write().unwrap() = 29;
                            }
                            29 => {
                                if temper_core::read_locked(&got) == 2 {
                                    *case_index.write().unwrap() = 31;
                                } else {
                                    *case_index.write().unwrap() = 32;
                                }
                            }
                            30 => {
                                if (|| {
                                    *got.write().unwrap() = temper_core::read_locked(&awaited8)
                                        .as_ref()
                                        .unwrap()
                                        .get()?;
                                    Ok::<_, temper_core::BrokenPromise>(())
                                })()
                                .is_err()
                                {
                                    {
                                        *case_index.write().unwrap() = 28;
                                        continue;
                                    };
                                }
                                *case_index.write().unwrap() = 29;
                            }
                            31 => {
                                *i.write().unwrap() = temper_core::read_locked(&i).wrapping_add(1);
                                *case_index.write().unwrap() = 23;
                            }
                            32 => {
                                if temper_core::read_locked(&got) == 4 {
                                    *case_index.write().unwrap() = 25;
                                } else {
                                    *case_index.write().unwrap() = 33;
                                }
                            }
                            33 => {
                                if let Err(failure2) = (|| {
                                    *c.write().unwrap() = Arc::new(format!(
                                        "{} {}",
                                        temper_core::read_locked(&c),
                                        checked(temper_core::read_locked(&got))?
                                    ));
                                    Ok::<_, TooBig>(())
                                })() {
                                    *e3.write().unwrap() = Some(failure2.clone());
                                    *case_index.write().unwrap() = 26;
                                    continue;
                                }
                                *case_index.write().unwrap() = 27;
                            }
                            34 => {
                                *n.write().unwrap() = 0;
                                *case_index.write().unwrap() = 35;
                            }
                            35 => {
                                *c.write().unwrap() = Arc::new(format!(
                                    "{} {}",
                                    temper_core::read_locked(&c),
                                    temper_core::read_locked(&n)
                                ));
                                *case_index.write().unwrap() = 27;
                            }
                            36 => {
                                if (|| {
                                    *n.write().unwrap() = temper_core::read_locked(&awaited9)
                                        .as_ref()
                                        .unwrap()
                                        .get()?;
                                    Ok::<_, temper_core::BrokenPromise>(())
                                })()
                                .is_err()
                                {
                                    {
                                        *case_index.write().unwrap() = 34;
                                        continue;
                                    };
                                }
                                *case_index.write().unwrap() = 35;
                            }
                            37 => {
                                if temper_core::read_locked(&i2) < 9 {
                                    *case_index.write().unwrap() = 38;
                                } else {
                                    *case_index.write().unwrap() = 39;
                                }
                            }
                            38 => {
                                {}
                                *caught.write().unwrap() = None;
                                *held.write().unwrap() = None;
                                *case_index.write().unwrap() = 42;
                            }
                            39 => {
                                println!("left{}", temper_core::read_locked(&left));
                                return None;
                            }
                            40 => {
                                {
                                    *caught.write().unwrap() =
                                        Some(temper_core::read_locked(&failure).unwrap());
                                };
                                *case_index.write().unwrap() = 41;
                            }
                            41 => {
                                if temper_core::read_locked(&held).is_none() {
                                    *case_index.write().unwrap() = 46;
                                } else {
                                    *case_index.write().unwrap() = 48;
                                }
                            }
                            42 => {
                                *awaited10.write().unwrap() =
                                    Some(resolved(temper_core::read_locked(&i2)));
                                *case_index.write().unwrap() = 45;
                                crate::support::awake_upon(
                                    temper_core::read_locked(&awaited10).unwrap(),
                                    generator.clone(),
                                );
                                return Some(());
                            }
                            43 => {
                                *t5.write().unwrap() = 0;
                                *case_index.write().unwrap() = 44;
                            }
                            44 => {
                                if let Err(failure2) = (|| {
                                    *held.write().unwrap() =
                                        Some(checked(temper_core::read_locked(&t5))?);
                                    Ok::<_, TooBig>(())
                                })() {
                                    *failure.write().unwrap() = Some(failure2.clone());
                                    *case_index.write().unwrap() = 40;
                                    continue;
                                }
                                *case_index.write().unwrap() = 41;
                            }
                            45 => {
                                if (|| {
                                    *t5.write().unwrap() = temper_core::read_locked(&awaited10)
                                        .as_ref()
                                        .unwrap()
                                        .get()?;
                                    Ok::<_, temper_core::BrokenPromise>(())
                                })()
                                .is_err()
                                {
                                    {
                                        *case_index.write().unwrap() = 43;
                                        continue;
                                    };
                                }
                                *case_index.write().unwrap() = 44;
                            }
                            46 => {
                                *big.write().unwrap() =
                                    Some(temper_core::read_locked(&caught).unwrap());
                                *case_index.write().unwrap() = 51;
                            }
                            47 => {
                                *left.write().unwrap() = Arc::new(format!(
                                    "{} {}",
                                    temper_core::read_locked(&left),
                                    temper_core::read_locked(&v)
                                ));
                                *i2.write().unwrap() =
                                    temper_core::read_locked(&i2).wrapping_add(1);
                                *case_index.write().unwrap() = 37;
                            }
                            48 => {
                                {
                                    *v.write().unwrap() = temper_core::read_locked(&held).unwrap();
                                }
                                *case_index.write().unwrap() = 47;
                            }
                            49 => {
                                *m.write().unwrap() = 0;
                                *case_index.write().unwrap() = 50;
                            }
                            50 => {
                                *left.write().unwrap() = Arc::new(format!(
                                    "{} !{}",
                                    temper_core::read_locked(&left),
                                    temper_core::read_locked(&m)
                                ));
                                if temper_core::read_locked(&m) == 3 {
                                    {
                                        *i2.write().unwrap() =
                                            temper_core::read_locked(&i2).wrapping_add(1);
                                        {
                                            *case_index.write().unwrap() = 37;
                                            continue;
                                        }
                                    }
                                }
                                *case_index.write().unwrap() = 39;
                            }
                            51 => {
                                *awaited11.write().unwrap() = Some(resolved(
                                    temper_core::read_locked(&big).as_ref().unwrap().0.n,
                                ));
                                *case_index.write().unwrap() = 52;
                                crate::support::awake_upon(
                                    temper_core::read_locked(&awaited11).unwrap(),
                                    generator.clone(),
                                );
                                return Some(());
                            }
                            52 => {
                                if (|| {
                                    *m.write().unwrap() = temper_core::read_locked(&awaited11)
                                        .as_ref()
                                        .unwrap()
                                        .get()?;
                                    Ok::<_, temper_core::BrokenPromise>(())
                                })()
                                .is_err()
                                {
                                    {
                                        *case_index.write().unwrap() = 49;
                                        continue;
                                    };
                                }
                                *case_index.write().unwrap() = 50;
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

#[derive(Clone, Debug)]
#[non_exhaustive]
#[allow(private_interfaces)]
pub enum ErrorJumpsError {
    NotFound(NotFound),
    TooBig(TooBig),
}

temper_core::impl_failure_enum!(ErrorJumpsError, NotFound(NotFound), TooBig(TooBig));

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

temper_core::impl_any_value_trait!(NotFound, [ErrorJumpsError]);

pub fn lookup(key: impl ToArcString) -> Result<i32, NotFound> {
    let key = key.to_arc_string();
    if key.as_str() == "a" {
        return Ok(1);
    }
    Err(NotFound::new(key.clone()))
}

pub fn scan(keys: impl temper_core::ToList<Arc<String>>) -> Arc<String> {
    let keys = keys.to_list();
    let mut out = Arc::new(String::new());
    {
        let length = temper_core::ListedTrait::len(&keys);
        let mut i: i32 = 0;
        'outer: while i < length {
            let k = temper_core::ListedTrait::get(&keys, i);
            i = i.wrapping_add(1);
            'ok: {
                let e: NotFound;
                'catch: {
                    if k.as_str() == "stop" {
                        break 'outer;
                    }
                    out = Arc::new(format!(
                        "{out}{}",
                        match lookup(k.clone()) {
                            Ok(v) => v,
                            Err(failure3) => {
                                e = Into::into(failure3);
                                break 'catch;
                            }
                        }
                    ));
                    break 'ok;
                }
                out = Arc::new(format!("{out}!{}", e.0.key));
            }
        }
    }
    out.clone()
}

pub(crate) fn found(k: impl ToArcString) -> i32 {
    let k = k.to_arc_string();
    'ok: {
        'orelse: {
            if (if let Ok(v) = lookup(k.clone()) {
                v
            } else {
                break 'orelse;
            }) == 1
            {
                return 10;
            }
            break 'ok;
        }
        println!("no {k}");
    }
    0
}

pub(crate) fn noisy(k: impl ToArcString) -> Arc<String> {
    let k = k.to_arc_string();
    println!("made {k}");
    k.clone()
}

pub(crate) fn skim(keys: impl temper_core::ToList<Arc<String>>) -> Arc<String> {
    let keys = keys.to_list();
    let mut out = Arc::new(String::new());
    {
        let mut i: i32 = 0;
        'outer: while i < temper_core::ListedTrait::len(&keys) {
            let k = temper_core::ListedTrait::get(&keys, i);
            'ok: {
                'orelse: {
                    if k.as_str() == "z" {
                        let _ = NotFound::new(noisy(k.clone()));
                        break 'orelse;
                    }
                    if k.as_str() == "stop" {
                        break 'outer;
                    }
                    'ok2: {
                        'orelse2: {
                            if k.as_str() == "y" {
                                let _ = NotFound::new(noisy(k.clone()));
                                break 'orelse2;
                            }
                            if k.as_str() == "skip" {
                                {
                                    i = i.wrapping_add(1);
                                    continue 'outer;
                                }
                            }
                            break 'ok2;
                        }
                        {
                            out = Arc::new(format!("{out}!"));
                        };
                    }
                    out = Arc::new(format!("{out}{k}"));
                    break 'ok;
                }
                println!("fallback");
            }
            i = i.wrapping_add(1);
        }
    }
    out.clone()
}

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

temper_core::impl_any_value_trait!(TooBig, [ErrorJumpsError]);

pub(crate) fn checked(n: i32) -> Result<i32, TooBig> {
    if n > 2 {
        return Err(TooBig::new(n));
    }
    Ok(n)
}

pub(crate) fn generated(
    make: Arc<dyn Fn() -> Result<temper_core::Generator<i32>, Infallible> + Send + Sync>,
) -> temper_core::Generator<i32> {
    temper_core::into_ok(make())
}

pub(crate) fn resolved(n: i32) -> temper_core::Promise<i32> {
    let b: temper_core::PromiseBuilder<i32> = temper_core::PromiseBuilder::new();
    b.complete(n);
    b.promise()
}

pub(crate) fn broken() -> temper_core::Promise<i32> {
    let b: temper_core::PromiseBuilder<i32> = temper_core::PromiseBuilder::new();
    b.break_promise();
    b.promise()
}
