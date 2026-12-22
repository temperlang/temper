use std::sync::{Arc, OnceLock, RwLock};
use temper_core::ToArcString;

pub(crate) fn init() -> temper_core::Result<()> {
    static INIT_ONCE: OnceLock<temper_core::Result<()>> = OnceLock::new();
    INIT_ONCE
        .get_or_init(|| {
            println!(
                "{} {}",
                {
                    let part = first_or_null::<Arc<String>>(Arc::new(vec![]));
                    part.clone().unwrap_or_else(|| Arc::new("null".to_string()))
                },
                {
                    let part2 = first_or_null(Arc::new(vec![Arc::new("foo".to_string())]));
                    part2
                        .clone()
                        .unwrap_or_else(|| Arc::new("null".to_string()))
                }
            );
            let no_nameds: temper_core::List<Named> = Arc::new(vec![]);
            let one_named = first_or_null(Arc::new(vec![Named::new("n")]));
            println!(
                "{} {} {}",
                {
                    let subject = {
                        let subject2 = first_or_null(no_nameds.clone());
                        subject2.as_ref().map(|subject2| subject2.0.name.clone())
                    };
                    subject
                        .clone()
                        .unwrap_or_else(|| Arc::new("none".to_string()))
                },
                {
                    let subject3 = one_named.as_ref().map(|one_named| one_named.0.name.clone());
                    subject3
                        .clone()
                        .unwrap_or_else(|| Arc::new("none".to_string()))
                },
                {
                    let subject4 = first_or_null(Arc::new(vec![3]));
                    subject4.unwrap_or(-1)
                }
            );
            println!(
                "{} {} {} {}",
                not_null(Named::new("n")),
                name_or(Named::new("o"), Named::new("p")),
                {
                    let subject5 = name_of(Named::new("q"));
                    subject5
                        .clone()
                        .unwrap_or_else(|| Arc::new("none".to_string()))
                },
                name_or_else(Named::new("r"), "s")
            );
            println!("{}", branched(Named::new("b")));
            println!(
                "{} {} {} {} {}",
                Keep::new(1).has(),
                Keep::new(1).or(2),
                checked(1, 2),
                checked(true, false),
                checked(1.5, 2.5)
            );
            println!(
                "{} {} {}",
                held_name(Named::new("t")),
                kept_name(Named::new("v"), "v"),
                kept_name(Named::new("w"), "x")
            );
            println!(
                "{} {} {} {} {} {}",
                guarded("g"),
                sum_or(1, 2),
                is_counted(),
                or_counted(),
                and_counted(),
                counted_past(1)
            );
            println!(
                "{} {} {}",
                indexed("ab", 0usize),
                reads(Named::new("r"), 1, 2, 2.5, true),
                looped(1, 1.5)
            );
            println!(
                "{} {} {}",
                {
                    let part3 = either_or::<Arc<String>>(None, Some(Arc::new("b".to_string())));
                    part3
                        .clone()
                        .unwrap_or_else(|| Arc::new("null".to_string()))
                },
                {
                    let part4 = either_or(
                        Some(Arc::new("a".to_string())),
                        Some(Arc::new("b".to_string())),
                    );
                    part4
                        .clone()
                        .unwrap_or_else(|| Arc::new("null".to_string()))
                },
                {
                    let subject6 = either_or::<i32>(None, None);
                    subject6.unwrap_or(-1)
                }
            );
            println!(
                "{} {} {}",
                is_null::<Arc<String>>(None),
                is_null(Some(Arc::new("a".to_string()))),
                is_null(Some(Arc::new("a".to_string())))
            );
            println!(
                "{} {} {}",
                is_null::<i32>(None),
                is_null(Some(1)),
                is_null(Some(1))
            );
            println!(
                "{} {}",
                is_null::<Named>(None),
                is_null(Some(Named::new("n")))
            );
            println!(
                "{} {} {}",
                {
                    let subject7 = or_else::<Arc<String>>(None, Some(Arc::new("y".to_string())));
                    subject7
                        .clone()
                        .unwrap_or_else(|| Arc::new("null".to_string()))
                },
                {
                    let part5 = or_else(
                        Some(Arc::new("x".to_string())),
                        Some(Arc::new("y".to_string())),
                    );
                    part5
                        .clone()
                        .unwrap_or_else(|| Arc::new("null".to_string()))
                },
                {
                    let subject8 = or_else::<i32>(None, Some(2));
                    subject8.unwrap_or(-1)
                }
            );
            println!(
                "firstNonNull: {}",
                first_non_null::<Arc<String>, Arc<String>>(Arc::new(vec![
                    None,
                    None,
                    Some(Arc::new("foo".to_string())),
                    Some(Arc::new("bar".to_string())),
                ]))
            );
            let maybe_ints: temper_core::List<Option<i32>> = Arc::new(vec![None, Some(4)]);
            println!(
                "{} {}",
                first_non_null::<i32, i32>(maybe_ints.clone()).wrapping_add(1),
                first_non_null::<Named, Named>(Arc::new(vec![Some(Named::new("m"))]))
                    .0
                    .name
            );
            println!(
                "{} {} {}",
                describe(Some(Crate::new())),
                describe::<Crate>(None),
                describe_both::<Crate, Crate>(Some(Crate::new()))
            );
            println!(
                "{} {} {}",
                through_a::<Crate, Crate>(Crate::new()),
                after::<Crate, Crate>(Some(Crate::new())),
                after::<Crate, Crate>(None)
            );
            println!(
                "{} {} {} {}",
                label(Tin::new()),
                label_via::<Tin, Tin>(Tin::new()),
                maybe_label::<Tin>(None),
                maybe_label(Some(Tin::new()))
            );
            let no_int = None;
            let chained: temper_core::List<Option<i32>> = chain(no_int, Some(1), Some(2));
            let forwards: temper_core::List<Option<i32>> = forward(Some(3), Some(4), no_int);
            let written = sides(no_int, no_int, Some(5));
            let inferred = sides(no_int, no_int, Some(6));
            let nulled = sides::<Option<i32>, Option<i32>, Option<i32>>(None, no_int, Some(7));
            println!(
                "{} {} {} {written} {inferred} {nulled}",
                temper_core::ListedTrait::len(&chained),
                {
                    let subject9 = temper_core::ListedTrait::get(&chained, 0);
                    subject9.unwrap_or(-1)
                },
                {
                    let subject10 = temper_core::ListedTrait::get(&forwards, 2);
                    subject10.unwrap_or(-1)
                }
            );
            let words: temper_core::List<Option<Arc<String>>> = Arc::new(vec![
                Some(Arc::new("a".to_string())),
                None,
                Some(Arc::new("c".to_string())),
            ]);
            let marked: temper_core::List<Option<Arc<String>>> = temper_core::listed::map(
                &words,
                &(|w: Option<Arc<String>>| w.as_ref().map(|w| Arc::new(format!("{w}!")))),
            );
            let shown = temper_core::listed::join(
                &marked,
                Arc::new(",".to_string()),
                &(|a0: Option<Arc<String>>| or_null(a0)),
            );
            let no_word = None;
            let last_word = temper_core::listed::reduce_from(
                &words,
                no_word.clone(),
                &(|acc: Option<Arc<String>>, w: Option<Arc<String>>| {
                    if w.is_none() {
                        acc.clone()
                    } else {
                        w.clone()
                    }
                }),
            );
            let present: temper_core::List<Option<Arc<String>>> =
                temper_core::listed::filter(&words, &(|w: Option<Arc<String>>| w.is_some()));
            println!(
                "{shown} {} {} {}",
                last_word
                    .clone()
                    .unwrap_or_else(|| Arc::new("null".to_string())),
                temper_core::ListedTrait::len(&present),
                first_non_null::<Arc<String>, Arc<String>>(marked.clone())
            );
            let steps: temper_core::SafeGenerator<Option<Arc<String>>> = maybe_words();
            let step1 = stepped(steps.next_safe());
            let step2 = stepped(steps.next_safe());
            let step3 = stepped(steps.next_safe());
            println!("{step1} {step2} {step3}");
            println!("{}", folded(Named::new("n")));
            println!("{}", shown_loud(Named::new("s"), true));
            let maybes: temper_core::List<Option<Arc<String>>> =
                list_of2::<Option<Arc<String>>>(None, Some(Arc::new("a".to_string())));
            println!(
                "{} {} {} {}",
                temper_core::ListedTrait::len(&maybes),
                {
                    let subject11 = last_of(maybes.clone());
                    subject11
                        .clone()
                        .unwrap_or_else(|| Arc::new("null".to_string()))
                },
                {
                    let subject12 = last_of(list_of2::<Option<i32>>(Some(1), None));
                    subject12.unwrap_or(-1)
                },
                last_of(list_of2(2, 3))
            );
            let empties: temper_core::List<()> = list_of2((), ());
            let maybe_empty = either_or::<()>(None, Some(()));
            println!(
                "{} {} {} {}",
                temper_core::ListedTrait::len(&empties),
                maybe_empty.is_some(),
                first_or_null::<()>(Arc::new(vec![])).is_none(),
                is_null(Some(()))
            );
            let firsts: temper_core::List<Option<Arc<String>>> = list_of2(
                first_or_null(Arc::new(vec![Arc::new("p".to_string())])),
                first_or_null::<Arc<String>>(Arc::new(vec![])),
            );
            println!(
                "{} {} {} {}",
                temper_core::ListedTrait::len(&firsts),
                {
                    let subject13 = relay(temper_core::ListedTrait::get(&firsts, 0));
                    subject13
                        .clone()
                        .unwrap_or_else(|| Arc::new("null".to_string()))
                },
                {
                    let subject14 = relay(temper_core::ListedTrait::get(&firsts, 1));
                    subject14
                        .clone()
                        .unwrap_or_else(|| Arc::new("null".to_string()))
                },
                temper_core::ListedTrait::get(&firsts, 1).is_none()
            );
            println!("{}", {
                let subject15 = either_or(
                    first_or_null::<Arc<String>>(Arc::new(vec![])),
                    first_or_null(Arc::new(vec![Arc::new("q".to_string())])),
                );
                subject15
                    .clone()
                    .unwrap_or_else(|| Arc::new("null".to_string()))
            });
            let boxed: Box<Option<Arc<String>>> = Box::<Option<Arc<String>>>::new(None);
            let inner_box: Box<Option<Arc<String>>> =
                Box::new(first_or_null(Arc::new(vec![Arc::new("r".to_string())])));
            let boxed_box: Box<Box<Option<Arc<String>>>> = Box::new(inner_box.clone());
            println!(
                "{} {}",
                {
                    let subject16 = boxed.get();
                    subject16
                        .clone()
                        .unwrap_or_else(|| Arc::new("null".to_string()))
                },
                {
                    let subject17 = boxed_box.get().get();
                    subject17
                        .clone()
                        .unwrap_or_else(|| Arc::new("null".to_string()))
                }
            );
            let no_string = None;
            println!(
                "{} {} {}",
                {
                    let subject18 =
                        with_default(Some(Arc::new("a".to_string())), no_string.clone());
                    subject18
                        .clone()
                        .unwrap_or_else(|| Arc::new("null".to_string()))
                },
                {
                    let subject19 = with_default(
                        Some(Arc::new("a".to_string())),
                        Some(Arc::new("b".to_string())),
                    );
                    subject19
                        .clone()
                        .unwrap_or_else(|| Arc::new("null".to_string()))
                },
                {
                    let subject20 = with_default(Some(Arc::new("a".to_string())), None);
                    subject20
                        .clone()
                        .unwrap_or_else(|| Arc::new("null".to_string()))
                }
            );
            println!(
                "{} {}",
                {
                    let subject21 = with_default::<i32>(Some(1), None);
                    subject21.unwrap_or(-1)
                },
                {
                    let subject22 = with_default(Some(Arc::new("c".to_string())), None);
                    subject22
                        .clone()
                        .unwrap_or_else(|| Arc::new("null".to_string()))
                }
            );
            let dd: temper_core::List<Arc<String>> = pair_with(Arc::new("d".to_string()), None);
            let de: temper_core::List<Arc<String>> =
                pair_with(Arc::new("d".to_string()), Some(Arc::new("e".to_string())));
            let df: temper_core::List<Arc<String>> =
                pair_with::<Arc<String>>(Arc::new("f".to_string()), None);
            let dg: temper_core::List<Arc<String>> =
                pair_with(Arc::new("f".to_string()), no_string.clone());
            println!(
                "{}{} {}{} {}{} {}{} {}",
                temper_core::ListedTrait::get(&dd, 0),
                temper_core::ListedTrait::get(&dd, 1),
                temper_core::ListedTrait::get(&de, 0),
                temper_core::ListedTrait::get(&de, 1),
                temper_core::ListedTrait::get(&df, 0),
                temper_core::ListedTrait::get(&df, 1),
                temper_core::ListedTrait::get(&dg, 0),
                temper_core::ListedTrait::get(&dg, 1),
                {
                    let subject23 =
                        with_default(Some(Arc::new("v".to_string())), no_string.clone());
                    subject23
                        .clone()
                        .unwrap_or_else(|| Arc::new("null".to_string()))
                }
            );
            println!(
                "{} {} {} {} {}",
                maybe_with(Arc::new("g".to_string()), None),
                maybe_with(Arc::new("g".to_string()), Some(Arc::new("h".to_string()))),
                maybe_with::<i32>(1, None),
                ignoring(Arc::new("i".to_string()), None),
                ignoring(2, Some(3))
            );
            println!(
                "{} {} {}",
                radixed(0),
                radixed(2),
                temper_core::int_to_string(
                    {
                        let subject24 = logged(Some(5), "receiver");
                        subject24.unwrap_or(0)
                    },
                    logged(None, "radix"),
                )
            );
            println!("{} {}", added(0), added(1));
            println!(
                "{} {} {} {}",
                spliced(1, -1, 1),
                spliced(-1, 1, 1),
                spliced(1, 1, -1),
                spliced(2, 0, 1)
            );
            println!("{} {}", others(0), others(1));
            let cells: temper_core::List<Cell<i32>> =
                Arc::new(vec![Cell::<i32>::new(None), Cell::new(Some(1))]);
            *temper_core::ListedTrait::get(&cells, 0)
                .0
                .held
                .write()
                .unwrap() = None;
            let old = temper_core::ListedTrait::get(&cells, 1).swap(None);
            let held_now: temper_core::List<Option<i32>> =
                temper_core::listed::map(&cells, &(|c: Cell<i32>| c.held()));
            println!(
                "{} {} {} {} {}",
                old.unwrap_or(-1),
                {
                    let subject25 = temper_core::ListedTrait::get(&cells, 1).held();
                    subject25.unwrap_or(-1)
                },
                temper_core::ListedTrait::len(&held_now),
                {
                    let subject26 = either_int(None, Some(3));
                    subject26.unwrap_or(-1)
                },
                {
                    let subject27 = last_of(list_of2::<Option<i32>>(Some(2), None));
                    subject27.unwrap_or(-1)
                }
            );
            let by_key: temper_core::Map<Arc<String>, Option<Arc<String>>> =
                temper_core::Map::new(Arc::new(vec![
                    (Arc::new("a".to_string()), None),
                    (Arc::new("b".to_string()), Some(Arc::new("x".to_string()))),
                ]));
            let from_a = lookup(by_key.clone(), "a", Some(Arc::new("f".to_string())));
            let from_b = lookup::<Arc<String>>(by_key.clone(), "b", None);
            let from_c = lookup(by_key.clone(), "c", Some(Arc::new("f".to_string())));
            let first_of: Pick<Arc<String>> = Arc::new(
                move |a: Option<Arc<String>>, b: Option<Arc<String>>| {
                    if a.is_none() {
                        b.clone()
                    } else {
                        a.clone()
                    }
                },
            );
            let picked1 =
                picked::<Arc<String>>(first_of.clone(), None, Some(Arc::new("y".to_string())));
            let picked2 =
                picked::<Arc<String>>(first_of.clone(), Some(Arc::new("z".to_string())), None);
            let picked3 = picked::<Arc<String>>(first_of.clone(), None, None);
            println!(
                "{} {} {} {} {} {}",
                {
                    let part6 = from_a.clone();
                    part6
                        .clone()
                        .unwrap_or_else(|| Arc::new("null".to_string()))
                },
                {
                    let part7 = from_b.clone();
                    part7
                        .clone()
                        .unwrap_or_else(|| Arc::new("null".to_string()))
                },
                {
                    let part8 = from_c.clone();
                    part8
                        .clone()
                        .unwrap_or_else(|| Arc::new("null".to_string()))
                },
                {
                    let part9 = picked1.clone();
                    part9
                        .clone()
                        .unwrap_or_else(|| Arc::new("null".to_string()))
                },
                {
                    let part10 = picked2.clone();
                    part10
                        .clone()
                        .unwrap_or_else(|| Arc::new("null".to_string()))
                },
                {
                    let part11 = picked3.clone();
                    part11
                        .clone()
                        .unwrap_or_else(|| Arc::new("null".to_string()))
                }
            );
            println!(
                "{} {} {}",
                name_held(Holder::new(C5::<Named>::new(None))),
                name_held(Holder::new(C5::new(Some(Named::new("w"))))),
                name_held(Holder::new(C5::new(Some(Named::new("v")))))
            );
            let fixed_none: Source<Named> = Source::new(Fixed::new(None));
            let fixed_a: Source<Named> = Source::new(Fixed::new(Some(Named::new("a"))));
            println!(
                "{} {} {} {}",
                source_name(fixed_none.clone()),
                source_name(fixed_a.clone()),
                fixed_none.put(None),
                fixed_a.put(Some(Named::new("b")))
            );
            let picker = Picker::new();
            println!(
                "{} {} {} {}",
                source_name(Source::new(Passing::<Named>::new(None))),
                source_name(Source::new(Passing::new(Some(Named::new("c"))))),
                {
                    let subject28 = picker.pick::<i32>(None, Some(1));
                    subject28.unwrap_or(-1)
                },
                {
                    let part12 = picker.pick(
                        Some(Arc::new("d".to_string())),
                        Some(Arc::new("e".to_string())),
                    );
                    part12
                        .clone()
                        .unwrap_or_else(|| Arc::new("null".to_string()))
                }
            );
            let no_titled = up_titled::<Crate, Crate>(None);
            let titled = up_titled::<Crate, Crate>(Some(Crate::new()));
            println!(
                "{} {} {} {} {} {}",
                {
                    let subject29 = up_formal::<i32, i32>(None);
                    subject29.unwrap_or(-1)
                },
                {
                    let subject30 = up_formal::<i32, i32>(Some(2));
                    subject30.unwrap_or(-1)
                },
                {
                    let subject31 = up_nullable_formal::<i32, i32>(None);
                    subject31.unwrap_or(-1)
                },
                {
                    let subject32 = up_nullable_formal::<i32, i32>(Some(3));
                    subject32.unwrap_or(-1)
                },
                no_titled.is_none(),
                {
                    let subject33 = titled.as_ref().map(|titled| titled.title());
                    subject33
                        .clone()
                        .unwrap_or_else(|| Arc::new("-".to_string()))
                }
            );
            let slot: Slot<Option<i32>> = Slot::new(IntSlot::new(Some(1)));
            let next_int = if slot.value().is_none() {
                Some(1)
            } else {
                None
            };
            slot.set_value(next_int);
            let slotted = {
                let subject34 = slot.value();
                subject34.unwrap_or(-1)
            };
            set_seven(slot.clone());
            let mut shout: Arc<dyn Fn(Arc<String>) -> Option<Arc<String>> + Send + Sync> =
                Arc::new(move |s: Arc<String>| {
                    if s.is_empty() {
                        None
                    } else {
                        Some(Arc::new(format!("{s}!")))
                    }
                });
            {
                let mut i: i32 = 0;
                while i < 200000 {
                    shout = same(shout.clone());
                    i = i.wrapping_add(1);
                }
            }
            println!(
                "{slotted} {} {} {}",
                {
                    let subject35 = slot.value();
                    subject35.unwrap_or(-1)
                },
                {
                    let subject36 = shout(Arc::new("a".to_string()));
                    subject36
                        .clone()
                        .unwrap_or_else(|| Arc::new("null".to_string()))
                },
                {
                    let subject37 = shout(Arc::new(String::new()));
                    subject37
                        .clone()
                        .unwrap_or_else(|| Arc::new("null".to_string()))
                }
            );
            let nothing: temper_core::List<Option<Arc<String>>> = Arc::new(vec![None]);
            println!("before");
            println!(
                "{}",
                first_non_null::<Arc<String>, Arc<String>>(nothing.clone())
            );
            println!("after");
            Ok(())
        })
        .clone()
}

struct NamedStruct {
    name: Arc<String>,
}

#[derive(Clone)]
pub struct Named(Arc<NamedStruct>);

impl Named {
    pub fn new(name: impl ToArcString) -> Named {
        let name = name.to_arc_string();
        Named(Arc::new(NamedStruct { name }))
    }

    pub fn name(&self) -> Arc<String> {
        self.0.name.clone()
    }
}

temper_core::impl_any_value_trait!(Named, []);

pub(crate) fn first_or_null<U: Clone + Send + Sync + 'static>(
    ls: impl temper_core::ToList<U>,
) -> Option<U> {
    let ls = ls.to_list();
    if temper_core::ListedTrait::is_empty(&ls) {
        None
    } else {
        Some(temper_core::ListedTrait::get(&ls, 0))
    }
}

pub(crate) fn not_null<U: Clone + Send + Sync + 'static + Into<Named>>(_u: U) -> Arc<String> {
    Arc::new(format!("{} {}", true, false))
}

pub(crate) fn name_or<U: Clone + Send + Sync + 'static + Into<Named>>(
    u: U,
    _fallback: U,
) -> Arc<String> {
    Into::<Named>::into(u.clone()).0.name.clone()
}

pub(crate) fn name_of<U: Clone + Send + Sync + 'static + Into<Named>>(u: U) -> Option<Arc<String>> {
    Some(Into::<Named>::into(u.clone()).0.name.clone())
}

pub(crate) fn name_or_else<U: Clone + Send + Sync + 'static + Into<Named>>(
    u: U,
    _fallback: impl ToArcString,
) -> Arc<String> {
    Into::<Named>::into(u.clone()).0.name.clone()
}

pub(crate) fn branched<U: Clone + Send + Sync + 'static + Into<Named>>(u: U) -> Arc<String> {
    let mut s = Into::<Named>::into(u.clone()).0.name.clone();
    {
        s = Arc::new(format!("{s}."));
    }
    {
        s = Arc::new(format!("{s}!"));
    }
    Arc::new(format!("{s}~"))
}

struct KeepStruct<U: Clone + Send + Sync + 'static> {
    u: U,
}

#[derive(Clone)]
pub struct Keep<U: Clone + Send + Sync + 'static>(Arc<KeepStruct<U>>);

impl<U: Clone + Send + Sync + 'static> Keep<U> {
    pub fn new(u: U) -> Keep<U> {
        Keep(Arc::new(KeepStruct { u }))
    }

    pub fn has(&self) -> bool {
        true
    }

    pub fn or(&self, _o: U) -> U {
        self.0.u.clone()
    }

    pub fn u(&self) -> U {
        self.0.u.clone()
    }
}

temper_core::impl_any_value_trait!(Keep<U>, []);

pub(crate) fn checked<U: Clone + Send + Sync + 'static>(_u: U, _o: U) -> Arc<String> {
    Arc::new(format!("{} {} {}", true, false, false))
}

pub(crate) fn held_name<U: Clone + Send + Sync + 'static + Into<Named>>(u: U) -> Arc<String> {
    let name = Into::<Named>::into(u.clone()).0.name.clone();
    let empty = name.is_empty();
    Arc::new(format!(
        "{} {empty} {}",
        true,
        Into::<Named>::into(u.clone()).0.name
    ))
}

pub(crate) fn kept_name<U: Clone + Send + Sync + 'static + Into<Named>>(
    u: U,
    fallback: impl ToArcString,
) -> Arc<String> {
    let fallback = fallback.to_arc_string();
    let declared = Some(Into::<Named>::into(u.clone()).0.name.clone());
    let mut changing = Some(Into::<Named>::into(u.clone()).0.name.clone());
    if fallback.as_str() == "x" {
        changing = None;
    }
    let first = declared.clone().unwrap_or_else(|| fallback.clone());
    Arc::new(format!("{first} {}", {
        let part = if changing.is_none() {
            Some(fallback.clone())
        } else {
            changing.clone()
        };
        part.clone().unwrap_or_else(|| Arc::new("null".to_string()))
    }))
}

pub(crate) fn guarded(s: impl ToArcString) -> Arc<String> {
    let s = s.to_arc_string();
    s.clone()
}

pub(crate) fn sum_or(i: i32, _j: i32) -> i32 {
    i
}

pub(crate) fn counted() -> i32 {
    println!("counted");
    1
}

pub(crate) fn is_counted() -> bool {
    {
        counted();
        true
    }
}

pub(crate) fn yes() -> bool {
    println!("yes");
    true
}

pub(crate) fn no() -> bool {
    println!("no");
    false
}

pub(crate) fn or_counted() -> bool {
    if yes() {
        true
    } else {
        {
            counted();
            true
        }
    }
}

pub(crate) fn and_counted() -> bool {
    if no() {
        {
            counted();
            false
        }
    } else {
        false
    }
}

pub(crate) fn counted_past(n: i32) -> i32 {
    let mut i: i32 = 0;
    loop {
        counted();
        i = i.wrapping_add(1);
        if i > n {
            return i.wrapping_mul(2);
        }
    }
}

pub(crate) fn indexed(s: impl ToArcString, si: usize) -> Arc<String> {
    let s = s.to_arc_string();
    let _sio = Some(si);
    Arc::new(format!(
        "{} {} {}",
        false,
        true,
        temper_core::string::count_between(&s, si, s.len())
    ))
}

pub(crate) fn reads(_n: Named, _i: i32, _l: i64, _f: f64, _b: bool) -> Arc<String> {
    Arc::new(format!(
        "{} {} {} {} {} {} {} {}",
        false, false, true, false, true, false, true, false
    ))
}

pub(crate) fn looped(_i: i32, _f: f64) -> i32 {
    let mut n: i32 = 0;
    n = n.wrapping_add(2);
    counted();
    counted();
    n
}

pub(crate) fn either_or<V: Clone + Send + Sync + 'static>(a: Option<V>, b: Option<V>) -> Option<V> {
    if a.is_some() {
        a.clone()
    } else {
        b.clone()
    }
}

pub(crate) fn is_null<V: Clone + Send + Sync + 'static>(x: Option<V>) -> bool {
    x.is_none()
}

pub(crate) fn or_else<V: Clone + Send + Sync + 'static>(x: Option<V>, y: Option<V>) -> Option<V> {
    if x.is_none() {
        y.clone()
    } else {
        x.clone()
    }
}

pub(crate) fn first_non_null<
    U: Clone + Send + Sync + 'static,
    T: Clone + Send + Sync + 'static + Into<U>,
>(
    ls: impl temper_core::ToList<Option<T>>,
) -> U {
    let ls = ls.to_list();
    {
        let length = temper_core::ListedTrait::len(&ls);
        let mut i: i32 = 0;
        while i < length {
            let el = temper_core::ListedTrait::get(&ls, i);
            i = i.wrapping_add(1);
            if let Some(el) = &el {
                return Into::<U>::into(el.clone());
            }
        }
    }
    panic!();
}

pub trait TitledTrait: temper_core::AsAnyValue + temper_core::AnyValueTrait + Send + Sync {
    fn clone_boxed(&self) -> Titled;

    fn title(&self) -> Arc<String>;
}

#[derive(Clone)]
pub struct Titled(Arc<dyn TitledTrait>);

impl Titled {
    pub fn new(selfish: impl TitledTrait + 'static) -> Titled {
        Titled(Arc::new(selfish))
    }
}

impl TitledTrait for Titled {
    fn clone_boxed(&self) -> Titled {
        TitledTrait::clone_boxed(&*self.0)
    }

    fn title(&self) -> Arc<String> {
        TitledTrait::title(&*self.0)
    }
}

temper_core::impl_any_value_trait_for_interface!(Titled);

impl std::ops::Deref for Titled {
    type Target = dyn TitledTrait;

    fn deref(&self) -> &Self::Target {
        &*self.0
    }
}

pub trait SizedTrait: temper_core::AsAnyValue + temper_core::AnyValueTrait + Send + Sync {
    fn clone_boxed(&self) -> Sized;

    fn size(&self) -> i32;
}

#[derive(Clone)]
pub struct Sized(Arc<dyn SizedTrait>);

impl Sized {
    pub fn new(selfish: impl SizedTrait + 'static) -> Sized {
        Sized(Arc::new(selfish))
    }
}

impl SizedTrait for Sized {
    fn clone_boxed(&self) -> Sized {
        SizedTrait::clone_boxed(&*self.0)
    }

    fn size(&self) -> i32 {
        SizedTrait::size(&*self.0)
    }
}

temper_core::impl_any_value_trait_for_interface!(Sized);

impl std::ops::Deref for Sized {
    type Target = dyn SizedTrait;

    fn deref(&self) -> &Self::Target {
        &*self.0
    }
}

struct CrateStruct {}

#[derive(Clone)]
pub struct Crate(Arc<CrateStruct>);

impl Crate {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Crate {
        Crate(Arc::new(CrateStruct {}))
    }

    pub fn title(&self) -> Arc<String> {
        Arc::new("crate".to_string())
    }

    pub fn size(&self) -> i32 {
        3
    }
}

impl TitledTrait for Crate {
    fn clone_boxed(&self) -> Titled {
        Titled::new(self.clone())
    }

    fn title(&self) -> Arc<String> {
        self.title()
    }
}

impl SizedTrait for Crate {
    fn clone_boxed(&self) -> Sized {
        Sized::new(self.clone())
    }

    fn size(&self) -> i32 {
        self.size()
    }
}

temper_core::impl_any_value_trait!(Crate, [Titled, Sized]);

pub(crate) fn describe<V: SizedTrait + TitledTrait + Clone + Send + Sync + 'static>(
    v: Option<V>,
) -> Arc<String> {
    if let Some(v) = &v {
        Arc::new(format!(
            "{}: {}",
            TitledTrait::title(v),
            SizedTrait::size(v)
        ))
    } else {
        Arc::new("none".to_string())
    }
}

#[allow(clippy::extra_unused_type_parameters)]
pub(crate) fn describe_both<
    W: TitledTrait + Clone + Send + Sync + 'static,
    V: SizedTrait + TitledTrait + Clone + Send + Sync + 'static + Into<W>,
>(
    v: Option<V>,
) -> Arc<String> {
    if let Some(v) = &v {
        Arc::new(format!("{} {}", TitledTrait::title(v), SizedTrait::size(v)))
    } else {
        Arc::new("none".to_string())
    }
}

#[allow(clippy::extra_unused_type_parameters)]
pub(crate) fn through_a<
    A: SizedTrait + TitledTrait + Clone + Send + Sync + 'static,
    B: SizedTrait + TitledTrait + Clone + Send + Sync + 'static + Into<A>,
>(
    b: B,
) -> Arc<String> {
    Arc::new(format!(
        "{} {}",
        TitledTrait::title(&b),
        SizedTrait::size(&b)
    ))
}

#[allow(clippy::extra_unused_type_parameters)]
pub(crate) fn after<
    W: TitledTrait + Clone + Send + Sync + 'static,
    V: TitledTrait + SizedTrait + Clone + Send + Sync + 'static + Into<W>,
>(
    v: Option<V>,
) -> Arc<String> {
    if let Some(v) = &v {
        Arc::new(format!("{} {}", SizedTrait::size(v), TitledTrait::title(v)))
    } else {
        Arc::new("none".to_string())
    }
}

pub trait LabeledTrait: temper_core::AsAnyValue + temper_core::AnyValueTrait + Send + Sync {
    fn clone_boxed(&self) -> Labeled;

    fn to_string(&self) -> Arc<String>;
}

#[derive(Clone)]
pub struct Labeled(Arc<dyn LabeledTrait>);

impl Labeled {
    pub fn new(selfish: impl LabeledTrait + 'static) -> Labeled {
        Labeled(Arc::new(selfish))
    }
}

impl LabeledTrait for Labeled {
    fn clone_boxed(&self) -> Labeled {
        LabeledTrait::clone_boxed(&*self.0)
    }

    fn to_string(&self) -> Arc<String> {
        LabeledTrait::to_string(&*self.0)
    }
}

temper_core::impl_any_value_trait_for_interface!(Labeled);

impl std::ops::Deref for Labeled {
    type Target = dyn LabeledTrait;

    fn deref(&self) -> &Self::Target {
        &*self.0
    }
}

struct TinStruct {}

#[derive(Clone)]
pub struct Tin(Arc<TinStruct>);

impl Tin {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Tin {
        Tin(Arc::new(TinStruct {}))
    }

    pub fn size(&self) -> i32 {
        1
    }

    pub fn to_string(&self) -> Arc<String> {
        Arc::new("tin".to_string())
    }
}

impl std::fmt::Display for Tin {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.to_string())
    }
}

impl SizedTrait for Tin {
    fn clone_boxed(&self) -> Sized {
        Sized::new(self.clone())
    }

    fn size(&self) -> i32 {
        self.size()
    }
}

impl LabeledTrait for Tin {
    fn clone_boxed(&self) -> Labeled {
        Labeled::new(self.clone())
    }

    fn to_string(&self) -> Arc<String> {
        self.to_string()
    }
}

temper_core::impl_any_value_trait!(Tin, [Sized, Labeled]);

pub(crate) fn label<U: LabeledTrait + SizedTrait + Clone + Send + Sync + 'static>(
    u: U,
) -> Arc<String> {
    LabeledTrait::to_string(&u)
}

#[allow(clippy::extra_unused_type_parameters)]
pub(crate) fn label_via<
    U: LabeledTrait + SizedTrait + Clone + Send + Sync + 'static,
    W: LabeledTrait + SizedTrait + Clone + Send + Sync + 'static + Into<U>,
>(
    w: W,
) -> Arc<String> {
    LabeledTrait::to_string(&w)
}

pub(crate) fn maybe_label<V: LabeledTrait + SizedTrait + Clone + Send + Sync + 'static>(
    v: Option<V>,
) -> Arc<String> {
    if let Some(v) = &v {
        LabeledTrait::to_string(v)
    } else {
        Arc::new("null".to_string())
    }
}

pub(crate) fn chain<
    T: Clone + Send + Sync + 'static,
    W: Clone + Send + Sync + 'static + Into<T>,
    X: Clone + Send + Sync + 'static + Into<W> + Into<T>,
>(
    t: T,
    w: W,
    x: X,
) -> temper_core::List<T> {
    Arc::new(vec![
        t.clone(),
        Into::<T>::into(w.clone()),
        Into::<T>::into(x.clone()),
    ])
}

pub(crate) fn forward<
    X: Clone + Send + Sync + 'static + Into<W> + Into<T>,
    W: Clone + Send + Sync + 'static + Into<T>,
    T: Clone + Send + Sync + 'static,
>(
    x: X,
    w: W,
    t: T,
) -> temper_core::List<T> {
    Arc::new(vec![
        t.clone(),
        Into::<T>::into(w.clone()),
        Into::<T>::into(x.clone()),
    ])
}

pub(crate) fn sides<
    S: Clone + Send + Sync + 'static,
    T: Clone + Send + Sync + 'static,
    W: Clone + Send + Sync + 'static + Into<S> + Into<T>,
>(
    s: S,
    t: T,
    w: W,
) -> i32 {
    let ss: temper_core::List<S> = Arc::new(vec![s.clone(), Into::<S>::into(w.clone())]);
    let ts: temper_core::List<T> = Arc::new(vec![t.clone(), Into::<T>::into(w.clone())]);
    temper_core::ListedTrait::len(&ss).wrapping_add(temper_core::ListedTrait::len(&ts))
}

pub(crate) fn or_null(w: Option<impl ToArcString>) -> Arc<String> {
    let w = w.map(|x| x.to_arc_string());
    w.clone().unwrap_or_else(|| Arc::new("null".to_string()))
}

pub(crate) fn generated<T: Clone + Send + Sync + 'static>(
    make: Arc<dyn Fn() -> temper_core::SafeGenerator<T> + Send + Sync>,
) -> temper_core::SafeGenerator<T> {
    make()
}

pub(crate) fn maybe_words() -> temper_core::SafeGenerator<Option<Arc<String>>> {
    generated(Arc::new(move || {
        let case_index: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
        let words: Arc<RwLock<Option<temper_core::List<Option<Arc<String>>>>>> =
            Arc::new(RwLock::new(None));
        let i: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
        temper_core::SafeGenerator::from_fn({
            let words = words.clone();
            let i = i.clone();
            let case_index = case_index.clone();
            Arc::new(
                move |_generator: temper_core::SafeGenerator<Option<Arc<String>>>| loop {
                    let case_index_local = temper_core::read_locked(&case_index);
                    *case_index.write().unwrap() = -1;
                    match case_index_local {
                        0 => {
                            *words.write().unwrap() =
                                Some(Arc::new(vec![None, Some(Arc::new("a".to_string()))]));
                            *i.write().unwrap() = 0;
                            *case_index.write().unwrap() = 1;
                        }
                        1 => {
                            if temper_core::read_locked(&i)
                                < temper_core::ListedTrait::len(
                                    temper_core::read_locked(&words).as_ref().unwrap(),
                                )
                            {
                                *case_index.write().unwrap() = 2;
                            } else {
                                *case_index.write().unwrap() = -1;
                            }
                        }
                        2 => {
                            *case_index.write().unwrap() = 3;
                            return Some(temper_core::ListedTrait::get(
                                temper_core::read_locked(&words).as_ref().unwrap(),
                                temper_core::read_locked(&i),
                            ));
                        }
                        3 => {
                            *i.write().unwrap() = temper_core::read_locked(&i).wrapping_add(1);
                            *case_index.write().unwrap() = 1;
                        }
                        _ => {
                            return None;
                        }
                    }
                },
            )
        })
    }))
}

pub(crate) fn stepped(r: Option<Option<Arc<String>>>) -> Arc<String> {
    if let Some(r) = &r {
        let subject = r.clone();
        subject
            .clone()
            .unwrap_or_else(|| Arc::new("null".to_string()))
    } else {
        Arc::new("done".to_string())
    }
}

pub(crate) fn loud<U: Clone + Send + Sync + 'static + Into<Named>>(
    u: U,
    what: impl ToArcString,
) -> U {
    let what = what.to_arc_string();
    println!("{what}");
    u.clone()
}

pub(crate) fn folded<U: Clone + Send + Sync + 'static + Into<Named>>(u: U) -> Arc<String> {
    let a = {
        loud(u.clone(), "subject");
        true
    };
    let b = Into::<Named>::into(u.clone()).0.name.clone();
    let c = {
        let subject = loud(u.clone(), "chain");
        Into::<Named>::into(subject.clone()).0.name.clone()
    };
    Arc::new(format!("{a} {b} {c}"))
}

pub(crate) fn shown_loud<U: Clone + Send + Sync + 'static + Into<Named>>(
    u: U,
    b: bool,
) -> Arc<String> {
    Arc::new(format!("{b} {}", {
        let subject = loud(u.clone(), "shown");
        Into::<Named>::into(subject.clone()).0.name.clone()
    }))
}

pub(crate) fn list_of2<T: Clone + Send + Sync + 'static>(a: T, b: T) -> temper_core::List<T> {
    Arc::new(vec![a.clone(), b.clone()])
}

pub(crate) fn last_of<T: Clone + Send + Sync + 'static>(ls: impl temper_core::ToList<T>) -> T {
    let ls = ls.to_list();
    let last =
        temper_core::ListedTrait::get(&ls, temper_core::ListedTrait::len(&ls).wrapping_sub(1));
    last.clone()
}

struct BoxStruct<T: Clone + Send + Sync + 'static> {
    item: T,
}

#[derive(Clone)]
pub struct Box<T: Clone + Send + Sync + 'static>(Arc<BoxStruct<T>>);

impl<T: Clone + Send + Sync + 'static> Box<T> {
    pub fn new(item: T) -> Box<T> {
        Box(Arc::new(BoxStruct { item }))
    }

    pub fn get(&self) -> T {
        self.0.item.clone()
    }

    pub fn item(&self) -> T {
        self.0.item.clone()
    }
}

temper_core::impl_any_value_trait!(Box<T>, []);

pub(crate) fn identity<T: Clone + Send + Sync + 'static>(t: T) -> T {
    t.clone()
}

pub(crate) fn relay<T: Clone + Send + Sync + 'static>(t: T) -> T {
    identity(identity(t.clone()))
}

pub(crate) fn with_default<V: Clone + Send + Sync + 'static>(
    x: Option<V>,
    y: Option<V>,
) -> Option<V> {
    let y = y.or_else(|| x.clone());
    y.clone()
}

pub(crate) fn pair_with<U: Clone + Send + Sync + 'static>(
    x: U,
    y: Option<U>,
) -> temper_core::List<U> {
    let y = y.unwrap_or_else(|| x.clone());
    Arc::new(vec![x.clone(), y.clone()])
}

pub(crate) fn maybe_with<U: Clone + Send + Sync + 'static>(x: U, y: Option<U>) -> U {
    y.clone().unwrap_or_else(|| x.clone())
}

pub(crate) fn ignoring<U: Clone + Send + Sync + 'static>(x: U, y: Option<U>) -> U {
    let _y = y;
    x.clone()
}

pub(crate) fn maybe_int(n: i32) -> Option<i32> {
    if n > 0 {
        Some(n)
    } else {
        None
    }
}

pub(crate) fn logged(i: Option<i32>, what: impl ToArcString) -> Option<i32> {
    let what = what.to_arc_string();
    println!("{what}");
    i
}

pub(crate) fn radixed(n: i32) -> Arc<String> {
    temper_core::int_to_string(5i32, maybe_int(n))
}

pub(crate) fn maybe_list(n: i32) -> Option<temper_core::List<i32>> {
    if n > 0 {
        Some(Arc::new(vec![8]))
    } else {
        None
    }
}

pub(crate) fn added(n: i32) -> Arc<String> {
    let b: temper_core::ListBuilder<i32> = temper_core::listed::new_builder();
    temper_core::listed::add(&b, 1, None);
    temper_core::listed::add(&b, 2, None);
    temper_core::listed::add(&b, 9, maybe_int(n));
    temper_core::listed::add(
        &b,
        {
            let subject = logged(Some(7), "value");
            subject.unwrap_or(0)
        },
        logged(None, "at"),
    );
    temper_core::listed::splice(
        &b,
        Some(1),
        Some(0),
        maybe_list(n).map(temper_core::Listed::new),
    );
    temper_core::listed::join(
        &temper_core::ListedTrait::to_list(&b),
        Arc::new(",".to_string()),
        &(|i: i32| Arc::new(i.to_string())),
    )
}

pub(crate) fn spliced(at: i32, count: i32, adding: i32) -> Arc<String> {
    let b: temper_core::ListBuilder<i32> = temper_core::listed::new_builder();
    temper_core::listed::add(&b, 1, None);
    temper_core::listed::add(&b, 2, None);
    temper_core::listed::add(&b, 3, None);
    let removed: temper_core::List<i32> = temper_core::listed::splice(
        &b,
        maybe_int(at),
        maybe_int(count),
        maybe_list(adding).map(temper_core::Listed::new),
    );
    let joined = temper_core::listed::join(
        &temper_core::ListedTrait::to_list(&b),
        Arc::new(",".to_string()),
        &(|i: i32| Arc::new(i.to_string())),
    );
    Arc::new(format!(
        "{joined}/{}",
        temper_core::ListedTrait::len(&removed)
    ))
}

pub(crate) fn maybe_start(s: impl ToArcString, n: i32) -> Option<usize> {
    let s = s.to_arc_string();
    if n > 0 {
        Some(temper_core::string::next(&s, 0usize))
    } else {
        None
    }
}

pub(crate) fn maybe_tolerance(n: i32) -> Option<f64> {
    if n > 0 {
        Some(0.1)
    } else {
        None
    }
}

pub(crate) fn maybe_name(n: i32) -> Option<Arc<String>> {
    if n > 0 {
        Some(Arc::new("flat".to_string()))
    } else {
        None
    }
}

pub(crate) fn others(n: i32) -> Arc<String> {
    let name = maybe_name(n);
    println!(
        "named {}",
        name.clone().unwrap_or_else(|| Arc::new("none".to_string()))
    );
    let b: temper_core::ListBuilder<i32> = temper_core::listed::new_builder();
    temper_core::listed::add(&b, 1, None);
    temper_core::listed::add_all(
        &b,
        temper_core::Listed::new(Arc::new(vec![5, 6])),
        maybe_int(n),
    );
    let big: i64 = 255i64;
    let r64 = temper_core::int64_to_string(big, maybe_int(n.wrapping_mul(16)));
    let p32 = temper_core::string::to_int("11", maybe_int(n.wrapping_mul(2))).unwrap_or(-1);
    let p64 = temper_core::string::to_int64("11", maybe_int(n.wrapping_mul(2))).unwrap_or(big);
    let s = Arc::new("abab".to_string());
    let found =
        temper_core::string::index_of(&s, Arc::new("a".to_string()), maybe_start(s.clone(), n));
    let at = if let Some(found) = found {
        temper_core::string::count_between(&s, 0usize, found)
    } else {
        -1
    };
    let near = temper_core::float64::near(
        1.0,
        1.05,
        maybe_tolerance(n),
        maybe_tolerance(n.wrapping_sub(1)),
    );
    Arc::new(format!(
        "{} {r64} {p32} {p64} {at} {near}",
        temper_core::listed::join(
            &temper_core::ListedTrait::to_list(&b),
            Arc::new(",".to_string()),
            &(|i: i32| Arc::new(i.to_string())),
        )
    ))
}

struct CellStruct<V: Clone + Send + Sync + 'static> {
    held: RwLock<Option<V>>,
}

#[derive(Clone)]
pub(crate) struct Cell<V: Clone + Send + Sync + 'static>(Arc<CellStruct<V>>);

impl<V: Clone + Send + Sync + 'static> Cell<V> {
    pub fn new(held: Option<V>) -> Cell<V> {
        Cell(Arc::new(CellStruct {
            held: RwLock::new(held),
        }))
    }

    pub fn swap(&self, v: Option<V>) -> Option<V> {
        let old = self.held();
        *self.0.held.write().unwrap() = v.clone();
        old.clone()
    }

    pub fn held(&self) -> Option<V> {
        self.0.held.read().unwrap().clone()
    }
}

temper_core::impl_any_value_trait!(Cell<V>, []);

pub(crate) fn either_int(a: Option<i32>, b: Option<i32>) -> Option<i32> {
    if a.is_none() {
        b
    } else {
        a
    }
}

pub(crate) fn lookup<V: Clone + Send + Sync + 'static>(
    m: temper_core::Map<Arc<String>, Option<V>>,
    k: impl ToArcString,
    fallback: Option<V>,
) -> Option<V> {
    let k = k.to_arc_string();
    temper_core::MappedTrait::get_or(&m, k.clone(), fallback.clone())
}

/// Parameters: `a`, `b`.
pub(crate) type Pick<V> = Arc<dyn Fn(Option<V>, Option<V>) -> Option<V> + Send + Sync>;

pub(crate) fn picked<V: Clone + Send + Sync + 'static>(
    p: Pick<V>,
    a: Option<V>,
    b: Option<V>,
) -> Option<V> {
    p(a.clone(), b.clone())
}

pub(crate) trait HolderTrait<T: Clone + Send + Sync + 'static>:
    temper_core::AsAnyValue + temper_core::AnyValueTrait + Send + Sync
{
    #[allow(dead_code)]
    fn clone_boxed(&self) -> Holder<T>;

    fn get(&self) -> T;
}

#[derive(Clone)]
pub(crate) struct Holder<T: Clone + Send + Sync + 'static>(Arc<dyn HolderTrait<T>>);

impl<T: Clone + Send + Sync + 'static> Holder<T> {
    pub fn new(selfish: impl HolderTrait<T> + 'static) -> Holder<T> {
        Holder(Arc::new(selfish))
    }
}

impl<T: Clone + Send + Sync + 'static> HolderTrait<T> for Holder<T> {
    fn clone_boxed(&self) -> Holder<T> {
        HolderTrait::clone_boxed(&*self.0)
    }

    fn get(&self) -> T {
        HolderTrait::get(&*self.0)
    }
}

temper_core::impl_any_value_trait_for_interface!(Holder<T>);

impl<T: Clone + Send + Sync + 'static> std::ops::Deref for Holder<T> {
    type Target = dyn HolderTrait<T>;

    fn deref(&self) -> &Self::Target {
        &*self.0
    }
}

struct C5Struct<W: Clone + Send + Sync + 'static + Into<Named>> {
    w: Option<W>,
}

#[derive(Clone)]
pub(crate) struct C5<W: Clone + Send + Sync + 'static + Into<Named>>(Arc<C5Struct<W>>);

impl<W: Clone + Send + Sync + 'static + Into<Named>> C5<W> {
    pub fn new(w: Option<W>) -> C5<W> {
        C5(Arc::new(C5Struct { w }))
    }

    pub fn get(&self) -> Option<W> {
        self.0.w.clone()
    }
}

impl<W: Clone + Send + Sync + 'static + Into<Named>> HolderTrait<Option<W>> for C5<W> {
    fn clone_boxed(&self) -> Holder<Option<W>> {
        Holder::new(self.clone())
    }

    fn get(&self) -> Option<W> {
        self.get()
    }
}

temper_core::impl_any_value_trait!(C5<W>, [Holder<Option<W>>] where W: Into<Named>);

pub(crate) fn name_held<W: Clone + Send + Sync + 'static + Into<Named>>(
    h: Holder<Option<W>>,
) -> Arc<String> {
    let subject = {
        let subject = h.get();
        subject
            .as_ref()
            .map(|subject| Into::<Named>::into(subject.clone()).0.name.clone())
    };
    subject
        .clone()
        .unwrap_or_else(|| Arc::new("none".to_string()))
}

pub trait SourceTrait<V: Clone + Send + Sync + 'static + Into<Named>>:
    temper_core::AsAnyValue + temper_core::AnyValueTrait + Send + Sync
{
    fn clone_boxed(&self) -> Source<V>;

    fn get(&self) -> Option<V>;

    fn put(&self, v: Option<V>) -> Arc<String> {
        if let Some(v) = &v {
            Into::<Named>::into(v.clone()).0.name.clone()
        } else {
            Arc::new("none".to_string())
        }
    }
}

#[derive(Clone)]
pub struct Source<V: Clone + Send + Sync + 'static + Into<Named>>(Arc<dyn SourceTrait<V>>);

impl<V: Clone + Send + Sync + 'static + Into<Named>> Source<V> {
    pub fn new(selfish: impl SourceTrait<V> + 'static) -> Source<V> {
        Source(Arc::new(selfish))
    }
}

impl<V: Clone + Send + Sync + 'static + Into<Named>> SourceTrait<V> for Source<V> {
    fn clone_boxed(&self) -> Source<V> {
        SourceTrait::clone_boxed(&*self.0)
    }

    fn get(&self) -> Option<V> {
        SourceTrait::get(&*self.0)
    }

    fn put(&self, v: Option<V>) -> Arc<String> {
        SourceTrait::put(&*self.0, v)
    }
}

temper_core::impl_any_value_trait_for_interface!(Source<V> where V: Into<Named>);

impl<V: Clone + Send + Sync + 'static + Into<Named>> std::ops::Deref for Source<V> {
    type Target = dyn SourceTrait<V>;

    fn deref(&self) -> &Self::Target {
        &*self.0
    }
}

struct FixedStruct {
    held: Option<Named>,
}

#[derive(Clone)]
pub struct Fixed(Arc<FixedStruct>);

impl Fixed {
    pub fn new(held: Option<Named>) -> Fixed {
        Fixed(Arc::new(FixedStruct { held }))
    }

    pub fn get(&self) -> Option<Named> {
        self.0.held.clone()
    }
}

impl SourceTrait<Named> for Fixed {
    fn clone_boxed(&self) -> Source<Named> {
        Source::new(self.clone())
    }

    fn get(&self) -> Option<Named> {
        self.get()
    }
}

temper_core::impl_any_value_trait!(Fixed, [Source<Named>]);

struct PassingStruct<W: Clone + Send + Sync + 'static + Into<Named>> {
    held: Option<W>,
}

#[derive(Clone)]
pub struct Passing<W: Clone + Send + Sync + 'static + Into<Named>>(Arc<PassingStruct<W>>);

impl<W: Clone + Send + Sync + 'static + Into<Named>> Passing<W> {
    pub fn new(held: Option<W>) -> Passing<W> {
        Passing(Arc::new(PassingStruct { held }))
    }

    pub fn get(&self) -> Option<W> {
        self.0.held.clone()
    }
}

impl<W: Clone + Send + Sync + 'static + Into<Named>> SourceTrait<W> for Passing<W> {
    fn clone_boxed(&self) -> Source<W> {
        Source::new(self.clone())
    }

    fn get(&self) -> Option<W> {
        self.get()
    }
}

temper_core::impl_any_value_trait!(Passing<W>, [Source<W>] where W: Into<Named>);

struct PickerStruct {}

#[derive(Clone)]
pub(crate) struct Picker(Arc<PickerStruct>);

impl Picker {
    pub fn new() -> Picker {
        Picker(Arc::new(PickerStruct {}))
    }

    pub fn pick<V: Clone + Send + Sync + 'static>(&self, a: Option<V>, b: Option<V>) -> Option<V> {
        if a.is_some() {
            a.clone()
        } else {
            b.clone()
        }
    }
}

temper_core::impl_any_value_trait!(Picker, []);

pub(crate) fn source_name<V: Clone + Send + Sync + 'static + Into<Named>>(
    s: Source<V>,
) -> Arc<String> {
    let subject = {
        let subject = s.get();
        subject
            .as_ref()
            .map(|subject| Into::<Named>::into(subject.clone()).0.name.clone())
    };
    subject
        .clone()
        .unwrap_or_else(|| Arc::new("none".to_string()))
}

pub(crate) fn up_formal<
    U: Clone + Send + Sync + 'static,
    W: Clone + Send + Sync + 'static + Into<U>,
>(
    w: Option<W>,
) -> Option<U> {
    w.clone().map(Into::<U>::into)
}

pub(crate) fn up_nullable_formal<
    V: Clone + Send + Sync + 'static,
    W: Clone + Send + Sync + 'static + Into<V>,
>(
    w: Option<W>,
) -> Option<V> {
    w.clone().map(Into::<V>::into)
}

#[allow(clippy::extra_unused_type_parameters)]
pub(crate) fn up_titled<
    W: TitledTrait + Clone + Send + Sync + 'static,
    U: TitledTrait + Clone + Send + Sync + 'static + Into<W>,
>(
    u: Option<U>,
) -> Option<Titled> {
    u.clone().map(Titled::new)
}

pub(crate) trait SlotTrait<T: Clone + Send + Sync + 'static>:
    temper_core::AsAnyValue + temper_core::AnyValueTrait + Send + Sync
{
    #[allow(dead_code)]
    fn clone_boxed(&self) -> Slot<T>;

    fn value(&self) -> T;

    fn set_value(&self, v: T);
}

#[derive(Clone)]
pub(crate) struct Slot<T: Clone + Send + Sync + 'static>(Arc<dyn SlotTrait<T>>);

impl<T: Clone + Send + Sync + 'static> Slot<T> {
    pub fn new(selfish: impl SlotTrait<T> + 'static) -> Slot<T> {
        Slot(Arc::new(selfish))
    }
}

impl<T: Clone + Send + Sync + 'static> SlotTrait<T> for Slot<T> {
    fn clone_boxed(&self) -> Slot<T> {
        SlotTrait::clone_boxed(&*self.0)
    }

    fn value(&self) -> T {
        SlotTrait::value(&*self.0)
    }

    fn set_value(&self, v: T) {
        SlotTrait::set_value(&*self.0, v)
    }
}

temper_core::impl_any_value_trait_for_interface!(Slot<T>);

impl<T: Clone + Send + Sync + 'static> std::ops::Deref for Slot<T> {
    type Target = dyn SlotTrait<T>;

    fn deref(&self) -> &Self::Target {
        &*self.0
    }
}

struct IntSlotStruct {
    v: RwLock<Option<i32>>,
}

#[derive(Clone)]
pub(crate) struct IntSlot(Arc<IntSlotStruct>);

impl IntSlot {
    pub fn new(v: Option<i32>) -> IntSlot {
        IntSlot(Arc::new(IntSlotStruct { v: RwLock::new(v) }))
    }

    pub fn value(&self) -> Option<i32> {
        self.v()
    }

    pub fn set_value(&self, x: Option<i32>) {
        *self.0.v.write().unwrap() = x;
    }

    fn v(&self) -> Option<i32> {
        *self.0.v.read().unwrap()
    }
}

impl SlotTrait<Option<i32>> for IntSlot {
    fn clone_boxed(&self) -> Slot<Option<i32>> {
        Slot::new(self.clone())
    }

    fn value(&self) -> Option<i32> {
        self.value()
    }

    fn set_value(&self, v: Option<i32>) {
        self.set_value(v)
    }
}

temper_core::impl_any_value_trait!(IntSlot, [Slot<Option<i32>>]);

pub(crate) fn set_seven(s: Slot<Option<i32>>) {
    s.set_value(Some(7));
}

pub(crate) fn same<U: Clone + Send + Sync + 'static>(
    f: Arc<dyn Fn(U) -> Option<U> + Send + Sync>,
) -> Arc<dyn Fn(U) -> Option<U> + Send + Sync> {
    f.clone()
}
