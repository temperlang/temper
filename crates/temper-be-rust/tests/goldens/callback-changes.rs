use std::sync::{Arc, OnceLock, RwLock};
use temper_core::ToArcString;

pub(crate) fn init() -> temper_core::Result<()> {
    static INIT_ONCE: OnceLock<temper_core::Result<()>> = OnceLock::new();
    INIT_ONCE
        .get_or_init(|| {
            let b: temper_core::ListBuilder<i32> =
                temper_core::ListedTrait::to_list_builder(&Arc::new(vec![1, 2]));
            temper_core::listed::add_all(&b, temper_core::Listed::new(b.clone()), None);
            let c: temper_core::ListBuilder<i32> =
                temper_core::ListedTrait::to_list_builder(&Arc::new(vec![1, 2]));
            temper_core::listed::add_all(&c, temper_core::Listed::new(c.clone()), Some(1));
            let d: temper_core::ListBuilder<i32> =
                temper_core::ListedTrait::to_list_builder(&Arc::new(vec![1, 2, 3]));
            let removed: temper_core::List<i32> = temper_core::listed::splice(
                &d,
                Some(1),
                Some(1),
                Some(temper_core::Listed::new(d.clone())),
            );
            println!(
                "self {} {} {} {}",
                show(b.clone()),
                show(c.clone()),
                show(d.clone()),
                show(removed.clone())
            );
            let e: temper_core::ListBuilder<i32> =
                temper_core::ListedTrait::to_list_builder(&Arc::new(vec![1, 2]));
            let kept: temper_core::List<i32> = temper_core::listed::filter(&e, &(|n: i32| n > 0));
            temper_core::listed::add(&e, 3, None);
            println!("filter {} {}", show(kept.clone()), show(e.clone()));
            F.set(temper_core::ListedTrait::to_list_builder(
                &Arc::new(vec![3, 1, 2]),
            ))
            .unwrap_or_else(|_| panic!());
            *PEEKS.write().unwrap() = Some(0);
            temper_core::listed::sort(
                &f(),
                &(|a: i32, z: i32| {
                    *PEEKS.write().unwrap() =
                        Some(peeks().wrapping_add(temper_core::ListedTrait::len(&f())));
                    a.wrapping_sub(z)
                }),
            );
            println!("peeking {}", show(f()));
            G.set(temper_core::ListedTrait::to_list_builder(
                &Arc::new(vec![1, 2]),
            ))
            .unwrap_or_else(|_| panic!());
            let grown = temper_core::listed::reduce_from(
                &g(),
                0,
                &(|sum: i32, n: i32| {
                    if temper_core::ListedTrait::len(&g()) < 4 {
                        temper_core::listed::add(&g(), 9, None);
                    }
                    sum.wrapping_mul(10).wrapping_add(n)
                }),
            );
            println!("reduceFrom growing {grown}");
            W.set(words(3)).unwrap_or_else(|_| panic!());
            let shrunk: temper_core::List<Arc<String>> = temper_core::listed::map(
                &w(),
                &(|s: Arc<String>| {
                    if temper_core::ListedTrait::len(&w()) > 1 {
                        temper_core::listed::remove_last(&w());
                    }
                    s.clone()
                }),
            );
            println!("map shrinking {}", show_words(shrunk.clone()));
            V.set(words(3)).unwrap_or_else(|_| panic!());
            let all = temper_core::listed::reduce(
                &v(),
                &(|acc: Arc<String>, s: Arc<String>| {
                    if temper_core::ListedTrait::len(&v()) > 1 {
                        temper_core::listed::remove_last(&v());
                    }
                    Arc::new(format!("{acc}{s}"))
                }),
            );
            println!("reduce shrinking {all}");
            H.set(temper_core::ListedTrait::to_list_builder(
                &Arc::new(vec![1, 2]),
            ))
            .unwrap_or_else(|_| panic!());
            let filtered: temper_core::List<i32> = temper_core::listed::filter(
                &h(),
                &(|_n: i32| {
                    if temper_core::ListedTrait::len(&h()) < 4 {
                        temper_core::listed::add(&h(), 9, None);
                    }
                    true
                }),
            );
            println!("filter growing {}", show(filtered.clone()));
            J.set(temper_core::ListedTrait::to_list_builder(
                &Arc::new(vec![1, 2]),
            ))
            .unwrap_or_else(|_| panic!());
            let joined = temper_core::listed::join(
                &j(),
                Arc::new(",".to_string()),
                &(|n: i32| {
                    if temper_core::ListedTrait::len(&j()) < 4 {
                        temper_core::listed::add(&j(), 9, None);
                    }
                    Arc::new(n.to_string())
                }),
            );
            println!("join growing {joined}");
            K.set(temper_core::ListedTrait::to_list_builder(
                &Arc::new(vec![1, 2, 3]),
            ))
            .unwrap_or_else(|_| panic!());
            let seen: temper_core::List<i32> = temper_core::listed::map(
                &k(),
                &(|n: i32| {
                    if n == 1 {
                        temper_core::listed::set(&k(), 1, 7);
                    }
                    n
                }),
            );
            println!("map setting {}", show(seen.clone()));
            R.set(temper_core::ListedTrait::to_list_builder(
                &Arc::new(vec![1, 2, 3, 4]),
            ))
            .unwrap_or_else(|_| panic!());
            let from_index = temper_core::listed::reduce_from_index(
                &r(),
                0,
                1,
                &(|sum: i32, n: i32| {
                    temper_core::listed::remove_last(&r());
                    sum.wrapping_mul(10).wrapping_add(n)
                }),
            );
            println!("reduceFromIndex shrinking {from_index}");
            X.set(words(4)).unwrap_or_else(|_| panic!());
            let skipping: temper_core::List<Arc<String>> = temper_core::listed::map(
                &x(),
                &(|s: Arc<String>| {
                    if s.as_str() == "w1" {
                        temper_core::listed::splice(
                            &x(),
                            Some(0),
                            Some(1),
                            None::<temper_core::Listed<_>>,
                        );
                    }
                    s.clone()
                }),
            );
            println!(
                "map removing before {} {}",
                show_words(skipping.clone()),
                show_words(x())
            );
            Y.set(words(3)).unwrap_or_else(|_| panic!());
            let cleared: temper_core::List<Arc<String>> = temper_core::listed::map(
                &y(),
                &(|s: Arc<String>| {
                    temper_core::listed::clear(&y());
                    s.clone()
                }),
            );
            println!(
                "map clearing {} {}",
                show_words(cleared.clone()),
                temper_core::ListedTrait::len(&y())
            );
            Z.set(words(3)).unwrap_or_else(|_| panic!());
            let fewer: temper_core::List<Arc<String>> = temper_core::listed::filter(
                &z(),
                &(|_s: Arc<String>| {
                    if temper_core::ListedTrait::len(&z()) > 1 {
                        temper_core::listed::remove_last(&z());
                    }
                    true
                }),
            );
            println!("filter shrinking {}", show_words(fewer.clone()));
            JW.set(words(2)).unwrap_or_else(|_| panic!());
            let joined_words = temper_core::listed::join(
                &jw(),
                Arc::new(",".to_string()),
                &(|s: Arc<String>| {
                    if temper_core::ListedTrait::len(&jw()) < 4 {
                        temper_core::listed::add(
                            &jw(),
                            Arc::new(format!("x{}", temper_core::ListedTrait::len(&jw()))),
                            None,
                        );
                    }
                    s.clone()
                }),
            );
            println!("join growing words {joined_words}");
            NEST.set(temper_core::ListedTrait::to_list_builder(
                &Arc::new(vec![1, 2]),
            ))
            .unwrap_or_else(|_| panic!());
            let outer: temper_core::List<Arc<String>> = temper_core::listed::map(
                &nest(),
                &(|_n: i32| {
                    temper_core::listed::join(
                        &nest(),
                        Arc::new(String::new()),
                        &(|m: i32| {
                            if temper_core::ListedTrait::len(&nest()) < 5 {
                                temper_core::listed::add(&nest(), m.wrapping_mul(10), None);
                            }
                            Arc::new(m.to_string())
                        }),
                    )
                }),
            );
            println!("nested {} {}", show_words(outer.clone()), show(nest()));
            let counts: temper_core::Map<Arc<String>, i32> = temper_core::Map::new(Arc::new(vec![
                (Arc::new("a".to_string()), 1),
                (Arc::new("b".to_string()), 2),
            ]));
            println!(
                "type parameters {} {}",
                total(Arc::new(vec![1, 2, 3])),
                total_values(counts.clone())
            );
            *CURRENT.write().unwrap() = Some(fresh());
            *CURRENT.write().unwrap() = Some(generated(Arc::new(move || {
                let case_index: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
                let i: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
                temper_core::SafeGenerator::from_fn({
                    let i = i.clone();
                    let case_index = case_index.clone();
                    Arc::new(move |_generator: temper_core::SafeGenerator<Arc<String>>| loop {
                        let case_index_local = temper_core::read_locked(&case_index);
                        *case_index.write().unwrap() = -1;
                        match case_index_local {
                            0 => {
                                *i.write().unwrap() = 0;
                                *case_index.write().unwrap() = 1;
                            }
                            1 => {
                                if temper_core::read_locked(&i) < 2 {
                                    *case_index.write().unwrap() = 2;
                                } else {
                                    *case_index.write().unwrap() = -1;
                                }
                            }
                            2 => {
                                if temper_core::read_locked(&i) == 1 {
                                    *case_index.write().unwrap() = 3;
                                } else {
                                    *case_index.write().unwrap() = 5;
                                }
                            }
                            3 => {
                                {
                                    *CURRENT.write().unwrap() = Some(fresh());
                                }
                                *case_index.write().unwrap() = 4;
                            }
                            4 => {
                                *i.write().unwrap() = temper_core::read_locked(&i).wrapping_add(1);
                                *case_index.write().unwrap() = 1;
                            }
                            5 => {
                                *case_index.write().unwrap() = 4;
                                return Some(Arc::new("first".to_string()));
                            }
                            _ => {
                                return None;
                            }
                        }
                    })
                })
            })));
            let first_step = stepped(current());
            let last_step = stepped(current());
            println!(
                "generator reassigning {first_step} {last_step} {}",
                stepped(current())
            );
            *SPOKEN.write().unwrap() = Some(show_words(words(3)));
            *SPOKEN_LIST.write().unwrap() = Some(temper_core::ListedTrait::to_list(&words(3)));
            *WRAPPED.write().unwrap() = Some(Wrapped::new(show_words(words(2))));
            let from_module = kept_text(
                spoken(),
                Arc::new(move || {
                    *SPOKEN.write().unwrap() = Some(Arc::new("x".to_string()));
                }),
            );
            let from_module_list = kept_length(
                spoken_list(),
                Arc::new(move || {
                    *SPOKEN_LIST.write().unwrap() = Some(Arc::new(vec![]));
                }),
            );
            let from_field = kept_text(
                wrapped().0.s.clone(),
                Arc::new(move || {
                    *WRAPPED.write().unwrap() = Some(Wrapped::new("y"));
                }),
            );
            println!(
                "arguments {from_module} {from_module_list} {from_field} {} {}",
                from_local(),
                spoken()
            );
            *HELD.write().unwrap() = Some(Wrapped::new(show_words(words(2))));
            *HOLDING.write().unwrap() = Some(Outer::new(Wrapped::new(show_words(words(2)))));
            let from_receiver = held().read(Arc::new(move || {
                *HELD.write().unwrap() = Some(Wrapped::new("y"));
            }));
            let from_inner = holding()
                .0
                .inner
                .read(Arc::new(move || {
                    *HOLDING.write().unwrap() = Some(Outer::new(Wrapped::new("y")));
                }));
            *HOOK.write().unwrap() = Some(
                Arc::new(move || {}),
            );
            *HOOKED.write().unwrap() = Some(Arc::new("none".to_string()));
            *HOOK.write().unwrap() = Some(hook_of(show_words(words(2))));
            hook()();
            HOLDER
                .set(Holder::new(
                    Arc::new(move || {}),
                ))
                .unwrap_or_else(|_| panic!());
            *PRESSED.write().unwrap() = Some(Arc::new("none".to_string()));
            *holder().0.on_press.write().unwrap() = press_of(show_words(words(2)));
            holder().press();
            println!(
                "receivers {from_receiver} {from_inner} {} {} {}",
                from_local_receiver(),
                hooked(),
                pressed()
            );
            *WRAPPED_TOO.write().unwrap() = Some(Wrapped::new(show_words(words(2))));
            *MAPPED.write().unwrap() = Some(temper_core::Map::new(Arc::new(vec![(
                Arc::new("a".to_string()),
                show_words(words(2)),
            )])));
            *TOLD.write().unwrap() = Some(show_words(words(2)));
            *TOLD_STATIC.write().unwrap() = Some(show_words(words(2)));
            *CHAINED.write().unwrap() = Some(Outer::new(Wrapped::new(show_words(words(2)))));
            *COUNT.write().unwrap() = Some(1);
            let keeps = Keeps::new(Keeper::new());
            let from_object = kept_wrapped(
                wrapped_too(),
                Arc::new(move || {
                    *WRAPPED_TOO.write().unwrap() = Some(Wrapped::new("y"));
                }),
            );
            let from_map = kept_mapped(
                mapped(),
                Arc::new(move || {
                    *MAPPED.write().unwrap() = Some(temper_core::Map::new(Arc::new(vec![])));
                }),
            );
            let from_interface = keeps.keep(
                told(),
                Arc::new(move || {
                    *TOLD.write().unwrap() = Some(Arc::new("z".to_string()));
                }),
            );
            let from_static = Keeper::kept(
                told_static(),
                Arc::new(move || {
                    *TOLD_STATIC.write().unwrap() = Some(Arc::new("z".to_string()));
                }),
            );
            let from_chain = kept_text(
                chained().0.inner.0.s.clone(),
                Arc::new(move || {
                    *CHAINED.write().unwrap() = Some(Outer::new(Wrapped::new("y")));
                }),
            );
            let from_generator = stepped(generated(Arc::new(move || {
                let case_index: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
                let g: Arc<RwLock<Arc<String>>> = Arc::new(RwLock::new(Arc::new(String::new())));
                let got: Arc<RwLock<Arc<String>>> = Arc::new(RwLock::new(Arc::new(String::new())));
                let i: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
                temper_core::SafeGenerator::from_fn({
                    let g = g.clone();
                    let got = got.clone();
                    let i = i.clone();
                    let case_index = case_index.clone();
                    Arc::new(move |_generator: temper_core::SafeGenerator<Arc<String>>| loop {
                        let case_index_local = temper_core::read_locked(&case_index);
                        *case_index.write().unwrap() = -1;
                        match case_index_local {
                            0 => {
                                *g.write().unwrap() = show_words(words(2));
                                *got.write().unwrap() = kept_text(temper_core::read_locked(&g), {
                                    let g = g.clone();
                                    Arc::new(move || {
                                        *g.write().unwrap() = Arc::new("z".to_string());
                                    })
                                });
                                *i.write().unwrap() = 0;
                                *case_index.write().unwrap() = 1;
                            }
                            1 => {
                                if temper_core::read_locked(&i) < 1 {
                                    *case_index.write().unwrap() = 2;
                                } else {
                                    *case_index.write().unwrap() = -1;
                                }
                            }
                            2 => {
                                *case_index.write().unwrap() = 3;
                                return Some(temper_core::read_locked(&got));
                            }
                            3 => {
                                *i.write().unwrap() = temper_core::read_locked(&i).wrapping_add(1);
                                *case_index.write().unwrap() = 1;
                            }
                            _ => {
                                return None;
                            }
                        }
                    })
                })
            })));
            let from_count = kept_count(
                count(),
                Arc::new(move || {
                    *COUNT.write().unwrap() = Some(2);
                }),
            );
            let going = true;
            *LISTED.write().unwrap() = Some(show_words(words(2)));
            *REPLACED.write().unwrap() = Some(show_words(words(2)));
            let letter_w = temper_std::regex::RegexNodeTrait::compiled(
                &temper_std::regex::CodePoints::new("w"),
            );
            let from_list_item = going && kept_length(
                Arc::new(vec![listed()]),
                Arc::new(move || {
                    *LISTED.write().unwrap() = Some(Arc::new("z".to_string()));
                }),
            ) == 1;
            let from_regex = if going {
                letter_w.replace(
                    replaced(),
                    Arc::new(move |_m: temper_std::regex::Match| {
                        *REPLACED.write().unwrap() = Some(Arc::new("z".to_string()));
                        Arc::new("W".to_string())
                    }),
                )
            } else {
                Arc::new("none".to_string())
            };
            println!(
                "more arguments {from_object} {from_map} {from_interface} {from_static} {from_chain} {from_generator} {} {from_count} {from_list_item} {from_regex}",
                from_nested()
            );
            T.set(temper_core::ListedTrait::to_list_builder(
                &Arc::new(vec![3, 1, 2]),
            ))
            .unwrap_or_else(|_| panic!());
            temper_core::listed::sort(
                &t(),
                &(|a: i32, z: i32| {
                    temper_core::listed::set(&t(), 0, 99);
                    a.wrapping_sub(z)
                }),
            );
            U.set(temper_core::ListedTrait::to_list_builder(
                &Arc::new(vec![3, 1, 2]),
            ))
            .unwrap_or_else(|_| panic!());
            temper_core::listed::sort(
                &u(),
                &(|a: i32, z: i32| {
                    let last = temper_core::listed::remove_last(&u());
                    temper_core::listed::add(&u(), last.wrapping_add(10), None);
                    a.wrapping_sub(z)
                }),
            );
            println!("same length {} {}", show(t()), show(u()));
            S.set(temper_core::ListedTrait::to_list_builder(
                &Arc::new(vec![3, 1, 2]),
            ))
            .unwrap_or_else(|_| panic!());
            temper_core::listed::sort(
                &s(),
                &(|a: i32, z: i32| {
                    if temper_core::ListedTrait::len(&s()) < 40 {
                        temper_core::listed::add(&s(), 0, None);
                    }
                    a.wrapping_sub(z)
                }),
            );
            println!("sorted {}", temper_core::ListedTrait::len(&s()));
            Ok(())
        })
        .clone()
}

pub(crate) fn show(ls: impl temper_core::ToListed<i32>) -> Arc<String> {
    let ls = ls.to_listed();
    temper_core::listed::join(
        &*ls,
        Arc::new(",".to_string()),
        &(|n: i32| Arc::new(n.to_string())),
    )
}

static F: OnceLock<temper_core::ListBuilder<i32>> = OnceLock::new();

pub(crate) fn f() -> temper_core::ListBuilder<i32> {
    crate::support::initialized(|| F.get()).clone()
}

static PEEKS: RwLock<Option<i32>> = RwLock::new(None);

pub(crate) fn peeks() -> i32 {
    crate::support::initialized(|| *PEEKS.read().unwrap())
}

pub(crate) fn words(n: i32) -> temper_core::ListBuilder<Arc<String>> {
    let w: temper_core::ListBuilder<Arc<String>> = temper_core::listed::new_builder();
    {
        let mut i: i32 = 0;
        while i < n {
            temper_core::listed::add(&w, Arc::new(format!("w{i}")), None);
            i = i.wrapping_add(1);
        }
    }
    w.clone()
}

pub(crate) fn show_words(ls: impl temper_core::ToListed<Arc<String>>) -> Arc<String> {
    let ls = ls.to_listed();
    temper_core::listed::join(
        &*ls,
        Arc::new(",".to_string()),
        &(|s: Arc<String>| s.clone()),
    )
}

static G: OnceLock<temper_core::ListBuilder<i32>> = OnceLock::new();

pub(crate) fn g() -> temper_core::ListBuilder<i32> {
    crate::support::initialized(|| G.get()).clone()
}

static W: OnceLock<temper_core::ListBuilder<Arc<String>>> = OnceLock::new();

pub(crate) fn w() -> temper_core::ListBuilder<Arc<String>> {
    crate::support::initialized(|| W.get()).clone()
}

static V: OnceLock<temper_core::ListBuilder<Arc<String>>> = OnceLock::new();

pub(crate) fn v() -> temper_core::ListBuilder<Arc<String>> {
    crate::support::initialized(|| V.get()).clone()
}

static H: OnceLock<temper_core::ListBuilder<i32>> = OnceLock::new();

pub(crate) fn h() -> temper_core::ListBuilder<i32> {
    crate::support::initialized(|| H.get()).clone()
}

static J: OnceLock<temper_core::ListBuilder<i32>> = OnceLock::new();

pub(crate) fn j() -> temper_core::ListBuilder<i32> {
    crate::support::initialized(|| J.get()).clone()
}

static K: OnceLock<temper_core::ListBuilder<i32>> = OnceLock::new();

pub(crate) fn k() -> temper_core::ListBuilder<i32> {
    crate::support::initialized(|| K.get()).clone()
}

static R: OnceLock<temper_core::ListBuilder<i32>> = OnceLock::new();

pub(crate) fn r() -> temper_core::ListBuilder<i32> {
    crate::support::initialized(|| R.get()).clone()
}

static X: OnceLock<temper_core::ListBuilder<Arc<String>>> = OnceLock::new();

pub(crate) fn x() -> temper_core::ListBuilder<Arc<String>> {
    crate::support::initialized(|| X.get()).clone()
}

static Y: OnceLock<temper_core::ListBuilder<Arc<String>>> = OnceLock::new();

pub(crate) fn y() -> temper_core::ListBuilder<Arc<String>> {
    crate::support::initialized(|| Y.get()).clone()
}

static Z: OnceLock<temper_core::ListBuilder<Arc<String>>> = OnceLock::new();

pub(crate) fn z() -> temper_core::ListBuilder<Arc<String>> {
    crate::support::initialized(|| Z.get()).clone()
}

static JW: OnceLock<temper_core::ListBuilder<Arc<String>>> = OnceLock::new();

pub(crate) fn jw() -> temper_core::ListBuilder<Arc<String>> {
    crate::support::initialized(|| JW.get()).clone()
}

static NEST: OnceLock<temper_core::ListBuilder<i32>> = OnceLock::new();

pub(crate) fn nest() -> temper_core::ListBuilder<i32> {
    crate::support::initialized(|| NEST.get()).clone()
}

pub(crate) fn total<L: temper_core::ListedTrait<i32> + Clone + Send + Sync + 'static>(
    ls: L,
) -> i32 {
    temper_core::listed::reduce_from(&ls, 0, &(|sum: i32, n: i32| sum.wrapping_add(n)))
}

pub(crate) fn total_values<
    M: temper_core::MappedTrait<Arc<String>, i32> + Clone + Send + Sync + 'static,
>(
    m: M,
) -> i32 {
    temper_core::listed::reduce_from(
        &temper_core::MappedTrait::to_list(&m),
        0,
        &(|sum: i32, e: (Arc<String>, i32)| sum.wrapping_add(e.1)),
    )
}

pub(crate) fn generated<T: Clone + Send + Sync + 'static>(
    make: Arc<dyn Fn() -> temper_core::SafeGenerator<T> + Send + Sync>,
) -> temper_core::SafeGenerator<T> {
    make()
}

pub(crate) fn fresh() -> temper_core::SafeGenerator<Arc<String>> {
    generated(Arc::new(move || {
        let case_index: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
        let i: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
        temper_core::SafeGenerator::from_fn({
            let i = i.clone();
            let case_index = case_index.clone();
            Arc::new(move |_generator: temper_core::SafeGenerator<Arc<String>>| loop {
                let case_index_local = temper_core::read_locked(&case_index);
                *case_index.write().unwrap() = -1;
                match case_index_local {
                    0 => {
                        *i.write().unwrap() = 0;
                        *case_index.write().unwrap() = 1;
                    }
                    1 => {
                        if temper_core::read_locked(&i) < 1 {
                            *case_index.write().unwrap() = 2;
                        } else {
                            *case_index.write().unwrap() = -1;
                        }
                    }
                    2 => {
                        *case_index.write().unwrap() = 3;
                        return Some(show_words(words(1)));
                    }
                    3 => {
                        *i.write().unwrap() = temper_core::read_locked(&i).wrapping_add(1);
                        *case_index.write().unwrap() = 1;
                    }
                    _ => {
                        return None;
                    }
                }
            })
        })
    }))
}

pub(crate) fn stepped(g: temper_core::SafeGenerator<Arc<String>>) -> Arc<String> {
    let got: temper_core::ListBuilder<Arc<String>> = temper_core::listed::new_builder();
    let r: Option<Arc<String>> = g.next_safe();
    if let Some(r) = &r {
        temper_core::listed::add(&got, r.clone(), None);
    }
    if temper_core::ListedTrait::is_empty(&got) {
        Arc::new("done".to_string())
    } else {
        temper_core::ListedTrait::get(&got, 0)
    }
}

static CURRENT: RwLock<Option<temper_core::SafeGenerator<Arc<String>>>> = RwLock::new(None);

pub(crate) fn current() -> temper_core::SafeGenerator<Arc<String>> {
    crate::support::initialized(|| CURRENT.read().unwrap().clone())
}

pub(crate) type Hook = Arc<dyn Fn() + Send + Sync>;

pub(crate) fn kept_text(s: impl ToArcString, cb: Hook) -> Arc<String> {
    let s = s.to_arc_string();
    cb();
    s.clone()
}

pub(crate) fn kept_length(ls: impl temper_core::ToListed<Arc<String>>, cb: Hook) -> i32 {
    let ls = ls.to_listed();
    cb();
    temper_core::ListedTrait::len(&*ls)
}

struct WrappedStruct {
    s: Arc<String>,
}

#[derive(Clone)]
pub(crate) struct Wrapped(Arc<WrappedStruct>);

impl Wrapped {
    pub fn new(s: impl ToArcString) -> Wrapped {
        let s = s.to_arc_string();
        Wrapped(Arc::new(WrappedStruct { s }))
    }

    pub fn read(&self, cb: Hook) -> Arc<String> {
        cb();
        self.0.s.clone()
    }
}

temper_core::impl_any_value_trait!(Wrapped, []);

pub(crate) fn kept_wrapped(w: Wrapped, cb: Hook) -> Arc<String> {
    cb();
    w.0.s.clone()
}

pub(crate) fn kept_mapped(m: temper_core::Map<Arc<String>, Arc<String>>, cb: Hook) -> Arc<String> {
    cb();
    temper_core::MappedTrait::get_or(&m, Arc::new("a".to_string()), Arc::new("none".to_string()))
}

pub(crate) fn kept_count(n: i32, cb: Hook) -> i32 {
    cb();
    n
}

pub(crate) trait KeepsTrait:
    temper_core::AsAnyValue + temper_core::AnyValueTrait + Send + Sync
{
    #[allow(dead_code)]
    fn clone_boxed(&self) -> Keeps;

    fn keep(&self, s: Arc<String>, cb: Hook) -> Arc<String>;
}

#[derive(Clone)]
pub(crate) struct Keeps(Arc<dyn KeepsTrait>);

impl Keeps {
    pub fn new(selfish: impl KeepsTrait + 'static) -> Keeps {
        Keeps(Arc::new(selfish))
    }
}

impl KeepsTrait for Keeps {
    fn clone_boxed(&self) -> Keeps {
        KeepsTrait::clone_boxed(&*self.0)
    }

    fn keep(&self, s: Arc<String>, cb: Hook) -> Arc<String> {
        KeepsTrait::keep(&*self.0, s, cb)
    }
}

temper_core::impl_any_value_trait_for_interface!(Keeps);

impl std::ops::Deref for Keeps {
    type Target = dyn KeepsTrait;

    fn deref(&self) -> &Self::Target {
        &*self.0
    }
}

struct KeeperStruct {}

#[derive(Clone)]
pub(crate) struct Keeper(Arc<KeeperStruct>);

impl Keeper {
    pub fn new() -> Keeper {
        Keeper(Arc::new(KeeperStruct {}))
    }

    pub fn keep(&self, s: impl ToArcString, cb: Hook) -> Arc<String> {
        let s = s.to_arc_string();
        cb();
        s.clone()
    }

    pub fn kept(s: impl ToArcString, cb: Hook) -> Arc<String> {
        let s = s.to_arc_string();
        cb();
        s.clone()
    }
}

impl KeepsTrait for Keeper {
    fn clone_boxed(&self) -> Keeps {
        Keeps::new(self.clone())
    }

    fn keep(&self, s: Arc<String>, cb: Hook) -> Arc<String> {
        self.keep(s, cb)
    }
}

temper_core::impl_any_value_trait!(Keeper, [Keeps]);

struct KeptStruct {
    s: Arc<String>,
}

#[derive(Clone)]
pub(crate) struct Kept(Arc<KeptStruct>);

impl Kept {
    pub fn new(s: impl ToArcString, cb: Hook) -> Kept {
        let s = s.to_arc_string();
        cb();
        Kept(Arc::new(KeptStruct { s }))
    }
}

temper_core::impl_any_value_trait!(Kept, []);

struct OuterStruct {
    inner: Wrapped,
}

#[derive(Clone)]
pub(crate) struct Outer(Arc<OuterStruct>);

impl Outer {
    pub fn new(inner: Wrapped) -> Outer {
        Outer(Arc::new(OuterStruct { inner }))
    }
}

temper_core::impl_any_value_trait!(Outer, []);

static SPOKEN: RwLock<Option<Arc<String>>> = RwLock::new(None);

pub(crate) fn spoken() -> Arc<String> {
    crate::support::initialized(|| SPOKEN.read().unwrap().clone())
}

static SPOKEN_LIST: RwLock<Option<temper_core::List<Arc<String>>>> = RwLock::new(None);

pub(crate) fn spoken_list() -> temper_core::List<Arc<String>> {
    crate::support::initialized(|| SPOKEN_LIST.read().unwrap().clone())
}

static WRAPPED: RwLock<Option<Wrapped>> = RwLock::new(None);

pub(crate) fn wrapped() -> Wrapped {
    crate::support::initialized(|| WRAPPED.read().unwrap().clone())
}

pub(crate) fn from_local() -> Arc<String> {
    let mine: Arc<RwLock<Arc<String>>> = Arc::new(RwLock::new(show_words(words(2))));
    let a = kept_text(temper_core::read_locked(&mine), {
        let mine = mine.clone();
        Arc::new(move || {
            *mine.write().unwrap() = Arc::new("p".to_string());
        })
    });
    let b = Keeper::new().keep(temper_core::read_locked(&mine), {
        let mine = mine.clone();
        Arc::new(move || {
            *mine.write().unwrap() = Arc::new("q".to_string());
        })
    });
    let c = Kept::new(temper_core::read_locked(&mine), {
        let mine = mine.clone();
        Arc::new(move || {
            *mine.write().unwrap() = Arc::new("r".to_string());
        })
    });
    Arc::new(format!(
        "{a} {b} {} {}",
        c.0.s,
        temper_core::read_locked(&mine)
    ))
}

static HELD: RwLock<Option<Wrapped>> = RwLock::new(None);

pub(crate) fn held() -> Wrapped {
    crate::support::initialized(|| HELD.read().unwrap().clone())
}

static HOLDING: RwLock<Option<Outer>> = RwLock::new(None);

pub(crate) fn holding() -> Outer {
    crate::support::initialized(|| HOLDING.read().unwrap().clone())
}

pub(crate) fn from_local_receiver() -> Arc<String> {
    let w: Arc<RwLock<Wrapped>> = Arc::new(RwLock::new(Wrapped::new(show_words(words(2)))));
    temper_core::read_locked(&w).read({
        let w = w.clone();
        Arc::new(move || {
            *w.write().unwrap() = Wrapped::new("y");
        })
    })
}

static HOOK: RwLock<Option<Hook>> = RwLock::new(None);

pub(crate) fn hook() -> Hook {
    crate::support::initialized(|| HOOK.read().unwrap().clone())
}

static HOOKED: RwLock<Option<Arc<String>>> = RwLock::new(None);

pub(crate) fn hooked() -> Arc<String> {
    crate::support::initialized(|| HOOKED.read().unwrap().clone())
}

pub(crate) fn hook_of(s: impl ToArcString) -> Hook {
    let s = s.to_arc_string();
    {
        let s = s.clone();
        Arc::new(move || {
            *HOOK.write().unwrap() = Some(
                Arc::new(move || {}),
            );
            *HOOKED.write().unwrap() = Some(s.clone());
        })
    }
}

struct HolderStruct {
    on_press: RwLock<Hook>,
}

#[derive(Clone)]
pub(crate) struct Holder(Arc<HolderStruct>);

impl Holder {
    pub fn new(on_press: Hook) -> Holder {
        Holder(Arc::new(HolderStruct {
            on_press: RwLock::new(on_press),
        }))
    }

    pub fn press(&self) {
        self.on_press()();
    }

    pub fn on_press(&self) -> Hook {
        self.0.on_press.read().unwrap().clone()
    }
}

temper_core::impl_any_value_trait!(Holder, []);

static HOLDER: OnceLock<Holder> = OnceLock::new();

pub(crate) fn holder() -> Holder {
    crate::support::initialized(|| HOLDER.get()).clone()
}

static PRESSED: RwLock<Option<Arc<String>>> = RwLock::new(None);

pub(crate) fn pressed() -> Arc<String> {
    crate::support::initialized(|| PRESSED.read().unwrap().clone())
}

pub(crate) fn press_of(s: impl ToArcString) -> Hook {
    let s = s.to_arc_string();
    {
        let s = s.clone();
        Arc::new(move || {
            *holder().0.on_press.write().unwrap() = Arc::new(move || {});
            *PRESSED.write().unwrap() = Some(s.clone());
        })
    }
}

static WRAPPED_TOO: RwLock<Option<Wrapped>> = RwLock::new(None);

pub(crate) fn wrapped_too() -> Wrapped {
    crate::support::initialized(|| WRAPPED_TOO.read().unwrap().clone())
}

static MAPPED: RwLock<Option<temper_core::Map<Arc<String>, Arc<String>>>> = RwLock::new(None);

pub(crate) fn mapped() -> temper_core::Map<Arc<String>, Arc<String>> {
    crate::support::initialized(|| MAPPED.read().unwrap().clone())
}

static TOLD: RwLock<Option<Arc<String>>> = RwLock::new(None);

pub(crate) fn told() -> Arc<String> {
    crate::support::initialized(|| TOLD.read().unwrap().clone())
}

static TOLD_STATIC: RwLock<Option<Arc<String>>> = RwLock::new(None);

pub(crate) fn told_static() -> Arc<String> {
    crate::support::initialized(|| TOLD_STATIC.read().unwrap().clone())
}

static CHAINED: RwLock<Option<Outer>> = RwLock::new(None);

pub(crate) fn chained() -> Outer {
    crate::support::initialized(|| CHAINED.read().unwrap().clone())
}

static COUNT: RwLock<Option<i32>> = RwLock::new(None);

pub(crate) fn count() -> i32 {
    crate::support::initialized(|| *COUNT.read().unwrap())
}

pub(crate) fn from_nested() -> Arc<String> {
    let mine: Arc<RwLock<Arc<String>>> = Arc::new(RwLock::new(show_words(words(2))));
    let outer = {
        let mine = mine.clone();
        Arc::new(move || {
            kept_text(temper_core::read_locked(&mine), {
                let mine = mine.clone();
                Arc::new(move || {
                    *mine.write().unwrap() = Arc::new("z".to_string());
                })
            })
        })
    };
    outer()
}

static LISTED: RwLock<Option<Arc<String>>> = RwLock::new(None);

pub(crate) fn listed() -> Arc<String> {
    crate::support::initialized(|| LISTED.read().unwrap().clone())
}

static REPLACED: RwLock<Option<Arc<String>>> = RwLock::new(None);

pub(crate) fn replaced() -> Arc<String> {
    crate::support::initialized(|| REPLACED.read().unwrap().clone())
}

static T: OnceLock<temper_core::ListBuilder<i32>> = OnceLock::new();

pub(crate) fn t() -> temper_core::ListBuilder<i32> {
    crate::support::initialized(|| T.get()).clone()
}

static U: OnceLock<temper_core::ListBuilder<i32>> = OnceLock::new();

pub(crate) fn u() -> temper_core::ListBuilder<i32> {
    crate::support::initialized(|| U.get()).clone()
}

static S: OnceLock<temper_core::ListBuilder<i32>> = OnceLock::new();

pub(crate) fn s() -> temper_core::ListBuilder<i32> {
    crate::support::initialized(|| S.get()).clone()
}
