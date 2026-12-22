use std::sync::{Arc, OnceLock, RwLock};
use temper_core::ToArcString;

pub(crate) fn init() -> temper_core::Result<()> {
    static INIT_ONCE: OnceLock<temper_core::Result<()>> = OnceLock::new();
    INIT_ONCE
        .get_or_init(|| {
            let strings: temper_core::List<Arc<String>> =
                Arc::new(vec![Arc::new("a".to_string()), Arc::new("b".to_string())]);
            let no_strings: temper_core::List<Arc<String>> = Arc::new(vec![]);
            let ints: temper_core::List<i32> = Arc::new(vec![1, 2]);
            let a = first_or_null(strings.clone());
            let b = first_or_null(no_strings.clone());
            let c = first_or_null(ints.clone());
            println!("{} {} {}", a.is_none(), b.is_none(), c.is_none());
            println!("{}", {
                let subject = first_or_null(Arc::new(vec![Arc::new("x".to_string())]));
                subject
                    .clone()
                    .unwrap_or_else(|| Arc::new("none".to_string()))
            });
            println!(
                "{} {}",
                {
                    let subject2 = first_or_null(temper_core::listed::slice(&ints, 1, 2));
                    subject2.unwrap_or(-1)
                },
                {
                    let subject3 = first_or_null(Arc::new(vec![3]));
                    subject3.unwrap_or(-1)
                }
            );
            let slot: Slot<Arc<String>> = Slot::new(Arc::new("s".to_string()));
            println!(
                "{} {}",
                slot.kept(true).is_none(),
                slot.kept(false).is_none()
            );
            println!("{}", {
                let subject4 = Slot::new(Arc::new("s".to_string())).kept(true);
                subject4
                    .clone()
                    .unwrap_or_else(|| Arc::new("none".to_string()))
            });
            let nameds: temper_core::List<Named> = Arc::new(vec![Named::new("m")]);
            let no_nameds: temper_core::List<Named> = Arc::new(vec![]);
            let n = first_or_null(Arc::new(vec![Named::new("n")]));
            println!(
                "{} {} {}",
                first_or_null(nameds.clone()).is_none(),
                first_or_null(no_nameds.clone()).is_none(),
                {
                    let subject5 = n.as_ref().map(|n| n.0.name.clone());
                    subject5
                        .clone()
                        .unwrap_or_else(|| Arc::new("none".to_string()))
                }
            );
            println!("{}", {
                let subject6 = {
                    let subject7 = first_or_null(no_nameds.clone());
                    subject7.as_ref().map(|subject7| subject7.0.name.clone())
                };
                subject6
                    .clone()
                    .unwrap_or_else(|| Arc::new("none".to_string()))
            });
            println!(
                "{}",
                with_default(Arc::new("a".to_string()), Some(Arc::new("b".to_string())))
            );
            println!("{}", with_default(Arc::new("a".to_string()), None));
            println!(
                "{} {} {}",
                with_default(1, None),
                with_default(Arc::new("c".to_string()), None),
                with_default(4, Some(5))
            );
            let half_three: (i32, Option<Named>) = half_named::<i32, Named>(3);
            let half_made: (i32, Option<Named>) = half_named::<i32, Named>(9);
            println!(
                "{} {} {}",
                half_three.0,
                half_three.1.is_none(),
                half_made.1.is_none()
            );
            let got = known(half_three.1.clone()).unwrap_or_else(|_| Named::new("bubbled"));
            let minus = known(positive(0)).unwrap_or(-1);
            println!(
                "{} {} {} {minus}",
                known(Some(Named::new("n")))?.0.name,
                got.0.name,
                known(Some(2))?
            );
            let some_ints: temper_core::List<Option<i32>> = Arc::new(vec![None, Some(2)]);
            let some_strs: temper_core::List<Option<Arc<String>>> =
                Arc::new(vec![Some(Arc::new("a".to_string())), None]);
            println!(
                "{} {} {} {}",
                pick(1, some_ints.clone()),
                pick(Arc::new("b".to_string()), some_strs.clone()),
                relay(6),
                relay(Arc::new("r".to_string()))
            );
            println!(
                "{} {} {} {}",
                try_map(8, Arc::new(halve)),
                try_map(3, Arc::new(halve)),
                try_map(
                    Arc::new("s".to_string()),
                    Arc::new(|a0: Arc<String>| drop_s(a0)),
                ),
                try_map(
                    Arc::new("t".to_string()),
                    Arc::new(move |s: Arc<String>| Some(Arc::new(format!("{s}!")))),
                )
            );
            let r#box: Box<i32> = Box::new(4);
            let all: temper_core::List<Option<i32>> = r#box.all();
            println!(
                "{} {} {} {} {}",
                temper_core::ListedTrait::len(&all),
                {
                    let subject8 = temper_core::ListedTrait::get(&all, 0);
                    subject8.unwrap_or(-1)
                },
                {
                    let subject9 = temper_core::ListedTrait::get(&all, 1);
                    subject9.unwrap_or(-1)
                },
                size(Box::new(Arc::new("s".to_string()))),
                size(r#box.clone())
            );
            let pair: (i32, Option<Arc<String>>) = pair_up(1, Arc::new("x".to_string()));
            println!(
                "{} {} {}",
                pair.0,
                {
                    let subject10 = pair.1.clone();
                    subject10
                        .clone()
                        .unwrap_or_else(|| Arc::new("none".to_string()))
                },
                {
                    let subject11 = pair_up(Arc::new("k".to_string()), 2).1;
                    subject11.unwrap_or(-1)
                }
            );
            let built: temper_core::ListBuilder<Option<i32>> = temper_core::listed::new_builder();
            temper_core::listed::add(&built, Some(1), None);
            fill(built.clone());
            let counts: temper_core::Map<Arc<String>, Option<i32>> =
                temper_core::Map::new(Arc::new(vec![
                    (Arc::new("a".to_string()), None),
                    (Arc::new("b".to_string()), Some(3)),
                ]));
            let second = {
                let subject12 = temper_core::ListedTrait::get(&built, 1);
                subject12.unwrap_or(-1)
            };
            let third = {
                let subject13 = temper_core::ListedTrait::get(&built, 2);
                subject13.unwrap_or(-1)
            };
            let got_a = {
                let subject14 =
                    temper_core::MappedTrait::get_or(&counts, Arc::new("a".to_string()), Some(-1));
                subject14.unwrap_or(-2)
            };
            println!(
                "{} {} {} {second} {third} {} {} {got_a}",
                temper_core::ListedTrait::len(&compact(some_ints.clone())),
                temper_core::ListedTrait::get(&compact(some_strs.clone()), 0),
                temper_core::ListedTrait::len(&built),
                temper_core::ListedTrait::len(&compact(temper_core::ListedTrait::to_list(&built))),
                total(counts.clone())
            );
            let held: Holder<Option<i32>> = Holder::new(Held::new(1));
            let holders: temper_core::List<Holder<Option<i32>>> = Arc::new(vec![
                Holder::new(Held::new(4)),
                Holder::new(IntBox::new(5)),
                Holder::new(Empty::<i32>::new()),
                Holder::new(Deep::new(6)),
            ]);
            let mid: Mid<Option<i32>> = Mid::new(Deep::new(7));
            let deep: Holder<Option<i32>> = Holder::new(Deep::new(8));
            let nine: Holder<Option<i32>> = Holder::new(Held::new(9));
            let from_held = {
                let subject15 = held.get();
                subject15.unwrap_or(0)
            };
            let from_mk = {
                let subject16 = mk().get();
                subject16.unwrap_or(0)
            };
            let from_mid = {
                let subject17 = mid.get();
                subject17.unwrap_or(0)
            };
            let from_deep = {
                let subject18 = deep.get();
                subject18.unwrap_or(0)
            };
            println!(
                "{from_held} {} {from_mk} {} {from_mid} {from_deep} {}",
                take(Holder::new(Held::new(2))),
                temper_core::listed::join(&holders, Arc::new(",".to_string()), &shown),
                nine.name()
            );
            let shelved: Holder<Option<Named>> = Holder::new(Shelf::new(Named::new("sh")));
            let upped: Holder<Option<Arc<String>>> = up(Held::new(Arc::new("w".to_string())));
            let valued: Valued<Option<i32>> = Valued::new(IntCell::new(None));
            let sink = IntSink::new();
            let as_sink: Sink<Option<i32>> = Sink::new(sink.clone());
            as_sink.put(None);
            let was_null = sink.last().is_none();
            as_sink.put(Some(5));
            let stack: Pile<i32> = Pile::new(Labeled::new(1, 2));
            let shelf = {
                let subject19 = {
                    let subject20 = shelved.get();
                    subject20.as_ref().map(|subject20| subject20.0.name.clone())
                };
                subject19
                    .clone()
                    .unwrap_or_else(|| Arc::new("none".to_string()))
            };
            let upped_or = {
                let subject21 = upped.get();
                subject21
                    .clone()
                    .unwrap_or_else(|| Arc::new("none".to_string()))
            };
            let valued_or = {
                let subject22 = valued.value();
                subject22.unwrap_or(-1)
            };
            let last_or = {
                let subject23 = sink.last();
                subject23.unwrap_or(-1)
            };
            let top = {
                let subject24 = temper_core::ListedTrait::get(&stack.all(), 0);
                subject24.unwrap_or(-1)
            };
            let below = {
                let subject25 = temper_core::ListedTrait::get(&stack.all(), 1);
                subject25.unwrap_or(-1)
            };
            println!("{shelf} {upped_or} {valued_or} {was_null} {last_or}");
            println!("{top} {below} {}", present(stack.clone()));
            let keeps: Arc<dyn Fn(i32) -> Option<i32> + Send + Sync> = maker(5, true);
            let drops: Arc<dyn Fn(i32) -> Option<i32> + Send + Sync> = maker(5, false);
            let holds_f: Arc<dyn Fn(i32) -> Option<i32> + Send + Sync> =
                Holds::new(Arc::new(halve_or)).0.f.clone();
            let maybes: temper_core::List<IntMaybe> =
                Arc::<Vec<IntMaybe>>::new(vec![Arc::new(halve_or), keeps.clone()]);
            let first_maybe = temper_core::ListedTrait::get(&maybes, 0);
            let second_maybe = temper_core::ListedTrait::get(&maybes, 1);
            let on_maybe = Arc::new(move |f: IntMaybe| f(4));
            let from_held6 = {
                let subject26 = holds_f(6);
                subject26.unwrap_or(-1)
            };
            let from_held7 = {
                let subject27 = holds_f(7);
                subject27.unwrap_or(-1)
            };
            let from_first = {
                let subject28 = first_maybe(3);
                subject28.unwrap_or(-1)
            };
            let from_second = {
                let subject29 = second_maybe(0);
                subject29.unwrap_or(-1)
            };
            let from_on = {
                let subject30 = on_maybe(Arc::new(halve_or));
                subject30.unwrap_or(-1)
            };
            let applied = apply_or(3, Arc::new(halve_or));
            println!(
                "{} {} {from_held6} {from_held7}",
                apply_or(1, keeps.clone()),
                apply_or(1, drops.clone())
            );
            println!(
                "{from_first} {from_second} {from_on} {applied} {} {}",
                map_int_or(6, Arc::new(halve_or)),
                map_int_or(5, Arc::new(halve_or))
            );
            let mixeds: temper_core::List<Mixed<Arc<String>>> =
                Arc::<Vec<Mixed<Arc<String>>>>::new(vec![
                    Arc::new(|a0: Option<Arc<String>>| sized(a0)),
                    Arc::new(move |_s: Option<Arc<String>>| None),
                ]);
            let first_mixed: Mixed<Arc<String>> = temper_core::ListedTrait::get(&mixeds, 0);
            println!(
                "{} {} {} {} {}",
                apply_all(4, maybes.clone()),
                apply_all(3, maybes.clone()),
                apply_mixed(Some(Arc::new("a".to_string())), mixeds.clone()),
                apply_mixed::<Arc<String>>(None, mixeds.clone()),
                {
                    let subject31 = first_mixed(Some(Arc::new("b".to_string())));
                    subject31.unwrap_or(-1)
                }
            );
            let m2 = first_of(Arc::<Vec<Option<IntMaybe>>>::new(vec![
                Some(Arc::new(halve_or)),
                None,
            ]));
            let m2_none = first_of(Arc::<Vec<Option<IntMaybe>>>::new(vec![
                None,
                Some(Arc::new(halve_or)),
            ]));
            println!(
                "{} {} {}",
                call_or(m2.clone(), 8),
                call_or(m2.clone(), 5),
                call_or(m2_none.clone(), 8)
            );
            let m3 = same::<MaybeMaker>(Arc::new(make_maybe));
            let cell: Pod<MaybeMaker> = Pod::<MaybeMaker>::new(Arc::new(make_maybe), None);
            let from_cell = cell.0.item.clone();
            let spare = cell.0.spare.clone();
            println!(
                "{} {} {} {} {}",
                call_or(m3(1), 6),
                call_or(m3(1), 5),
                call_or(m3(0), 6),
                make_or(Some(from_cell.clone()), 1, 4),
                make_or(spare.clone(), 1, 4)
            );
            let m4 = first_of(Arc::<Vec<Option<MaybeMaker>>>::new(vec![
                Some(Arc::new(make_maybe)),
                None,
            ]));
            let m4_none = first_of(Arc::new(vec![None]));
            println!(
                "{} {} {} {}",
                make_or(m4.clone(), 1, 2),
                make_or(m4.clone(), 1, 3),
                make_or(m4.clone(), 0, 2),
                make_or(m4_none.clone(), 1, 2)
            );
            let p3 = same::<OnMaybeOr>(Arc::new(on_maybe_or));
            let p4 = first_of(Arc::<Vec<Option<OnMaybeOr>>>::new(vec![Some(Arc::new(
                on_maybe_or,
            ))]));
            println!(
                "{} {} {} {} {}",
                {
                    let subject32 = p3(Some(Arc::new(halve_or)));
                    subject32.unwrap_or(-1)
                },
                {
                    let subject33 = p3(None);
                    subject33.unwrap_or(-1)
                },
                on_or(p4.clone(), Some(Arc::new(halve_or))),
                on_or(p4.clone(), None),
                on_or(first_of(Arc::new(vec![None])), Some(Arc::new(halve_or)))
            );
            let w2 = call_with::<IntMaybe>(Arc::new(call_six), Some(Arc::new(halve_or)));
            let w2_none = call_with::<IntMaybe>(Arc::new(call_six), None);
            let w4 = call_with::<MaybeMaker>(Arc::new(make_four), Some(Arc::new(make_maybe)));
            let w4_none = call_with::<MaybeMaker>(Arc::new(make_four), None);
            println!("{w2} {w2_none} {w4} {w4_none}");
            let makers: temper_core::List<MaybeMaker> =
                Arc::<Vec<MaybeMaker>>::new(vec![Arc::new(make_maybe)]);
            let ors: temper_core::List<Option<OnMaybeOr>> =
                Arc::<Vec<Option<OnMaybeOr>>>::new(vec![Some(Arc::new(on_maybe_or)), None]);
            let maker0 = temper_core::ListedTrait::get(&makers, 0);
            println!(
                "{} {} {} {}",
                call_or(maker0(2), 8),
                make_or(Some(temper_core::ListedTrait::get(&makers, 0)), 0, 8),
                on_or(
                    temper_core::ListedTrait::get(&ors, 0),
                    Some(Arc::new(halve_or)),
                ),
                on_or(
                    temper_core::ListedTrait::get(&ors, 1),
                    Some(Arc::new(halve_or)),
                )
            );
            let halves: temper_core::List<Option<Make<Option<i32>>>> =
                Arc::<Vec<Option<Make<Option<i32>>>>>::new(vec![Some(Arc::new(halve_or)), None]);
            let null_first: temper_core::List<Option<Make<Option<i32>>>> =
                Arc::<Vec<Option<Make<Option<i32>>>>>::new(vec![None, Some(Arc::new(halve_or))]);
            let g2: Option<Make<Option<i32>>> = first_of(halves.clone());
            let g2_none: Option<Make<Option<i32>>> = first_of(null_first.clone());
            println!(
                "{} {} {}",
                map_or(g2.clone(), 8),
                map_or(g2.clone(), 5),
                map_or(g2_none.clone(), 8)
            );
            let makers2: temper_core::List<Option<Make<Option<Make<Option<i32>>>>>> =
                Arc::<Vec<Option<Make<Option<Make<Option<i32>>>>>>>::new(vec![
                    Some(Arc::new(make_mapper)),
                    None,
                ]);
            let g3: Make<Option<Make<Option<i32>>>> =
                same::<Make<Option<Make<Option<i32>>>>>(Arc::new(make_mapper));
            let g4: Option<Make<Option<Make<Option<i32>>>>> = first_of(makers2.clone());
            let g4_none: Option<Make<Option<Make<Option<i32>>>>> = first_of(Arc::new(vec![None]));
            println!(
                "{} {} {} {} {}",
                map_or(g3(1), 6),
                map_or(g3(0), 6),
                make_map_or(g4.clone(), 1, 2),
                make_map_or(g4.clone(), 0, 2),
                make_map_or(g4_none.clone(), 1, 2)
            );
            let on_mappers: temper_core::List<Option<OnOr<Option<Make<Option<i32>>>>>> =
                Arc::<Vec<Option<OnOr<Option<Make<Option<i32>>>>>>>::new(vec![Some(Arc::new(
                    on_mapper,
                ))]);
            let q5: Option<OnOr<Option<Make<Option<i32>>>>> = first_of(on_mappers.clone());
            let w2_m = call_with::<Make<Option<i32>>>(Arc::new(map_six), Some(Arc::new(halve_or)));
            let w2_m_none = call_with::<Make<Option<i32>>>(Arc::new(map_six), None);
            println!(
                "{} {} {w2_m} {w2_m_none}",
                on_map_or(q5.clone(), Some(Arc::new(halve_or))),
                on_map_or(q5.clone(), None)
            );
            let bag: temper_core::ListBuilder<Option<IntMaybe>> =
                temper_core::listed::new_builder();
            temper_core::listed::add(&bag, None, None);
            temper_core::listed::add(&bag, Some(Arc::new(halve_or)), None);
            temper_core::listed::set(&bag, 0, make_maybe(1));
            temper_core::listed::add(&bag, make_maybe(0), None);
            let some_maker: Option<MaybeMaker> = Some(Arc::new(make_maybe));
            let by_name: temper_core::Map<Arc<String>, Option<MaybeMaker>> =
                temper_core::Map::new(Arc::new(vec![
                    (Arc::new("m".to_string()), some_maker.clone()),
                    (Arc::new("n".to_string()), None),
                ]));
            let on_builder: temper_core::MapBuilder<Arc<String>, Option<OnMaybeOr>> =
                temper_core::MapBuilder::new();
            temper_core::MapBuilder::set(
                &on_builder,
                Arc::new("o".to_string()),
                Some(Arc::new(on_maybe_or)),
            );
            temper_core::MapBuilder::set(&on_builder, Arc::new("p".to_string()), None);
            let perch: Perch<MaybeMaker> = Perch::<MaybeMaker>::new(Some(Arc::new(make_maybe)));
            *perch.0.held.write().unwrap() = None;
            let was_empty = make_or(perch.held(), 1, 4);
            *perch.0.held.write().unwrap() = Some(Arc::new(make_maybe));
            let bagged: temper_core::List<Option<IntMaybe>> =
                temper_core::ListedTrait::to_list(&bag);
            println!(
                "{} {} {} {}",
                call_or(temper_core::ListedTrait::get(&bag, 0), 6),
                call_or(temper_core::ListedTrait::get(&bag, 1), 7),
                call_or(temper_core::ListedTrait::get(&bagged, 2), 6),
                temper_core::ListedTrait::len(&bag)
            );
            println!(
                "{} {} {}",
                make_or(
                    temper_core::MappedTrait::get_or(&by_name, Arc::new("m".to_string()), None),
                    1,
                    2,
                ),
                make_or(
                    temper_core::MappedTrait::get_or(&by_name, Arc::new("m".to_string()), None),
                    0,
                    2,
                ),
                make_or(
                    temper_core::MappedTrait::get_or(&by_name, Arc::new("n".to_string()), None),
                    1,
                    2,
                )
            );
            println!(
                "{} {} {} {was_empty} {}",
                on_or(
                    temper_core::MappedTrait::get_or(&on_builder, Arc::new("o".to_string()), None),
                    Some(Arc::new(halve_or)),
                ),
                on_or(
                    temper_core::MappedTrait::get_or(&on_builder, Arc::new("o".to_string()), None),
                    None,
                ),
                on_or(
                    temper_core::MappedTrait::get_or(&on_builder, Arc::new("p".to_string()), None),
                    Some(Arc::new(halve_or)),
                ),
                make_or(perch.held(), 1, 8)
            );
            let mbag: temper_core::ListBuilder<Option<Make<Option<i32>>>> =
                temper_core::listed::new_builder();
            temper_core::listed::add(&mbag, None, None);
            temper_core::listed::add(&mbag, Some(Arc::new(halve_or)), None);
            temper_core::listed::set(&mbag, 0, make_mapper(1));
            let by_key: temper_core::Map<Arc<String>, Option<Make<Option<i32>>>> =
                temper_core::Map::new(Arc::new(vec![
                    (Arc::new("h".to_string()), make_mapper(1)),
                    (Arc::new("n".to_string()), None),
                ]));
            println!(
                "{} {} {} {} {}",
                map_or(temper_core::ListedTrait::get(&mbag, 0), 6),
                map_or(temper_core::ListedTrait::get(&mbag, 1), 7),
                temper_core::ListedTrait::len(&mbag),
                map_or(
                    temper_core::MappedTrait::get_or(&by_key, Arc::new("h".to_string()), None),
                    4,
                ),
                map_or(
                    temper_core::MappedTrait::get_or(&by_key, Arc::new("n".to_string()), None),
                    4,
                )
            );
            let no_string = None;
            let stored: Cell<Arc<String>> = Cell::<Arc<String>>::new(None);
            let was_held = stored.held();
            *stored.0.held.write().unwrap() = Some(Arc::new("c".to_string()));
            println!(
                "{} {} {} {} {}",
                {
                    let part = either_or(no_string.clone(), Some(Arc::new("b".to_string())));
                    part.clone().unwrap_or_else(|| Arc::new("null".to_string()))
                },
                {
                    let part2 = either_or(
                        Some(Arc::new("a".to_string())),
                        Some(Arc::new("b".to_string())),
                    );
                    part2
                        .clone()
                        .unwrap_or_else(|| Arc::new("null".to_string()))
                },
                {
                    let part3 = either_or(no_string.clone(), no_string.clone());
                    part3
                        .clone()
                        .unwrap_or_else(|| Arc::new("null".to_string()))
                },
                {
                    let part4 = was_held.clone();
                    part4
                        .clone()
                        .unwrap_or_else(|| Arc::new("null".to_string()))
                },
                {
                    let part5 = held_now(stored.clone());
                    part5
                        .clone()
                        .unwrap_or_else(|| Arc::new("null".to_string()))
                }
            );
            let some: temper_core::List<i32> = Arc::new(vec![3, 1, 2]);
            println!(
                "{} {} {} {}",
                first_is_null(some.clone()),
                any_null(some.clone()),
                count_nulls(some.clone()),
                made_null(Arc::new(move || 1))
            );
            Ok(())
        })
        .clone()
}

pub fn first_or_null<T: Clone + Send + Sync + 'static>(
    ls: impl temper_core::ToList<T>,
) -> Option<T> {
    let ls = ls.to_list();
    if temper_core::ListedTrait::is_empty(&ls) {
        None
    } else {
        Some(temper_core::ListedTrait::get(&ls, 0))
    }
}

struct SlotStruct<T: Clone + Send + Sync + 'static> {
    value: T,
}

#[derive(Clone)]
pub struct Slot<T: Clone + Send + Sync + 'static>(Arc<SlotStruct<T>>);

impl<T: Clone + Send + Sync + 'static> Slot<T> {
    pub fn new(value: T) -> Slot<T> {
        Slot(Arc::new(SlotStruct { value }))
    }

    pub fn kept(&self, keep: bool) -> Option<T> {
        if keep {
            Some(self.0.value.clone())
        } else {
            None
        }
    }

    pub fn value(&self) -> T {
        self.0.value.clone()
    }
}

temper_core::impl_any_value_trait!(Slot<T>, []);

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

pub fn with_default<T: Clone + Send + Sync + 'static>(x: T, y: Option<T>) -> T {
    let y = y.unwrap_or_else(|| x.clone());
    y.clone()
}

pub(crate) fn half_named<
    A: Clone + Send + Sync + 'static,
    B: Clone + Send + Sync + 'static + Into<Named>,
>(
    a: A,
) -> (A, Option<B>) {
    (a.clone(), None)
}

pub(crate) fn known<T: Clone + Send + Sync + 'static>(x: Option<T>) -> temper_core::Result<T> {
    x.clone().ok_or_else(temper_core::Error::new)
}

pub(crate) fn positive(n: i32) -> Option<i32> {
    if n > 0 {
        Some(n)
    } else {
        None
    }
}

pub fn pick<T: Clone + Send + Sync + 'static>(x: T, ls: impl temper_core::ToList<Option<T>>) -> T {
    let ls = ls.to_list();
    let subject = temper_core::ListedTrait::get(&ls, 0);
    subject.clone().unwrap_or_else(|| x.clone())
}

pub fn try_map<T: Clone + Send + Sync + 'static>(
    x: T,
    f: Arc<dyn Fn(T) -> Option<T> + Send + Sync>,
) -> T {
    let subject = f(x.clone());
    subject.clone().unwrap_or_else(|| x.clone())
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

    pub fn all(&self) -> temper_core::List<Option<T>> {
        Arc::new(vec![Some(self.0.item.clone()), None])
    }

    pub fn item(&self) -> T {
        self.0.item.clone()
    }
}

temper_core::impl_any_value_trait!(Box<T>, []);

pub fn pair_up<TA: Clone + Send + Sync + 'static, TB: Clone + Send + Sync + 'static>(
    a: TA,
    b: TB,
) -> (TA, Option<TB>) {
    (a.clone(), Some(b.clone()))
}

pub fn compact<T: Clone + Send + Sync + 'static>(
    ls: impl temper_core::ToList<Option<T>>,
) -> temper_core::List<T> {
    let ls = ls.to_list();
    let b: temper_core::ListBuilder<T> = temper_core::listed::new_builder();
    {
        let length = temper_core::ListedTrait::len(&ls);
        let mut i: i32 = 0;
        while i < length {
            let x = temper_core::ListedTrait::get(&ls, i);
            i = i.wrapping_add(1);
            if let Some(x) = &x {
                temper_core::listed::add(&b, x.clone(), None);
            }
        }
    }
    temper_core::ListedTrait::to_list(&b)
}

pub fn fill(b: temper_core::ListBuilder<Option<i32>>) {
    temper_core::listed::add(&b, None, None);
    temper_core::listed::add(&b, Some(7), None);
}

pub fn total(m: temper_core::Map<Arc<String>, Option<i32>>) -> i32 {
    let n: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
    temper_core::MappedTrait::for_each(
        &m,
        &(|_k: Arc<String>, v: Option<i32>| {
            if let Some(v) = v {
                *n.write().unwrap() = temper_core::read_locked(&n).wrapping_add(v);
            }
        }),
    );
    temper_core::read_locked(&n)
}

pub(crate) fn size<W: Clone + Send + Sync + 'static>(b: Box<W>) -> i32 {
    temper_core::ListedTrait::len(&b.all())
}

pub(crate) fn relay<W: Clone + Send + Sync + 'static>(w: W) -> W {
    pick(w.clone(), Arc::new(vec![None]))
}

pub(crate) fn halve(i: i32) -> Option<i32> {
    if i.wrapping_rem(2) == 0 {
        Some(i.wrapping_div(2))
    } else {
        None
    }
}

pub(crate) fn drop_s(s: impl ToArcString) -> Option<Arc<String>> {
    let s = s.to_arc_string();
    if s.as_str() == "s" {
        None
    } else {
        Some(s.clone())
    }
}

pub(crate) trait HolderTrait<T: Clone + Send + Sync + 'static>:
    temper_core::AsAnyValue + temper_core::AnyValueTrait + Send + Sync
{
    #[allow(dead_code)]
    fn clone_boxed(&self) -> Holder<T>;

    fn get(&self) -> T;

    fn name(&self) -> Arc<String> {
        Arc::new("h".to_string())
    }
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

    fn name(&self) -> Arc<String> {
        HolderTrait::name(&*self.0)
    }
}

temper_core::impl_any_value_trait_for_interface!(Holder<T>);

impl<T: Clone + Send + Sync + 'static> std::ops::Deref for Holder<T> {
    type Target = dyn HolderTrait<T>;

    fn deref(&self) -> &Self::Target {
        &*self.0
    }
}

pub(crate) trait MidTrait<V: Clone + Send + Sync + 'static>:
    temper_core::AsAnyValue + temper_core::AnyValueTrait + Send + Sync + HolderTrait<V>
{
    #[allow(dead_code)]
    fn clone_boxed(&self) -> Mid<V>;
}

#[derive(Clone)]
pub(crate) struct Mid<V: Clone + Send + Sync + 'static>(Arc<dyn MidTrait<V>>);

impl<V: Clone + Send + Sync + 'static> Mid<V> {
    pub fn new(selfish: impl MidTrait<V> + 'static) -> Mid<V> {
        Mid(Arc::new(selfish))
    }
}

impl<V: Clone + Send + Sync + 'static> MidTrait<V> for Mid<V> {
    fn clone_boxed(&self) -> Mid<V> {
        MidTrait::clone_boxed(&*self.0)
    }
}

impl<V: Clone + Send + Sync + 'static> HolderTrait<V> for Mid<V> {
    fn clone_boxed(&self) -> Holder<V> {
        HolderTrait::clone_boxed(&*self.0)
    }

    fn get(&self) -> V {
        HolderTrait::get(&*self.0)
    }

    fn name(&self) -> Arc<String> {
        HolderTrait::name(&*self.0)
    }
}

temper_core::impl_any_value_trait_for_interface!(Mid<V>);

impl<V: Clone + Send + Sync + 'static> std::ops::Deref for Mid<V> {
    type Target = dyn MidTrait<V>;

    fn deref(&self) -> &Self::Target {
        &*self.0
    }
}

pub(crate) trait ValuedTrait<T: Clone + Send + Sync + 'static>:
    temper_core::AsAnyValue + temper_core::AnyValueTrait + Send + Sync
{
    #[allow(dead_code)]
    fn clone_boxed(&self) -> Valued<T>;

    fn value(&self) -> T;
}

#[derive(Clone)]
pub(crate) struct Valued<T: Clone + Send + Sync + 'static>(Arc<dyn ValuedTrait<T>>);

impl<T: Clone + Send + Sync + 'static> Valued<T> {
    pub fn new(selfish: impl ValuedTrait<T> + 'static) -> Valued<T> {
        Valued(Arc::new(selfish))
    }
}

impl<T: Clone + Send + Sync + 'static> ValuedTrait<T> for Valued<T> {
    fn clone_boxed(&self) -> Valued<T> {
        ValuedTrait::clone_boxed(&*self.0)
    }

    fn value(&self) -> T {
        ValuedTrait::value(&*self.0)
    }
}

temper_core::impl_any_value_trait_for_interface!(Valued<T>);

impl<T: Clone + Send + Sync + 'static> std::ops::Deref for Valued<T> {
    type Target = dyn ValuedTrait<T>;

    fn deref(&self) -> &Self::Target {
        &*self.0
    }
}

pub(crate) trait SinkTrait<T: Clone + Send + Sync + 'static>:
    temper_core::AsAnyValue + temper_core::AnyValueTrait + Send + Sync
{
    #[allow(dead_code)]
    fn clone_boxed(&self) -> Sink<T>;

    fn put(&self, x: T);
}

#[derive(Clone)]
pub(crate) struct Sink<T: Clone + Send + Sync + 'static>(Arc<dyn SinkTrait<T>>);

impl<T: Clone + Send + Sync + 'static> Sink<T> {
    pub fn new(selfish: impl SinkTrait<T> + 'static) -> Sink<T> {
        Sink(Arc::new(selfish))
    }
}

impl<T: Clone + Send + Sync + 'static> SinkTrait<T> for Sink<T> {
    fn clone_boxed(&self) -> Sink<T> {
        SinkTrait::clone_boxed(&*self.0)
    }

    fn put(&self, x: T) {
        SinkTrait::put(&*self.0, x)
    }
}

temper_core::impl_any_value_trait_for_interface!(Sink<T>);

impl<T: Clone + Send + Sync + 'static> std::ops::Deref for Sink<T> {
    type Target = dyn SinkTrait<T>;

    fn deref(&self) -> &Self::Target {
        &*self.0
    }
}

struct HeldStruct<U: Clone + Send + Sync + 'static> {
    item: U,
}

#[derive(Clone)]
pub(crate) struct Held<U: Clone + Send + Sync + 'static>(Arc<HeldStruct<U>>);

impl<U: Clone + Send + Sync + 'static> Held<U> {
    pub fn new(item: U) -> Held<U> {
        Held(Arc::new(HeldStruct { item }))
    }

    pub fn get(&self) -> Option<U> {
        Some(self.0.item.clone())
    }
}

impl<U: Clone + Send + Sync + 'static> HolderTrait<Option<U>> for Held<U> {
    fn clone_boxed(&self) -> Holder<Option<U>> {
        Holder::new(self.clone())
    }

    fn get(&self) -> Option<U> {
        self.get()
    }
}

temper_core::impl_any_value_trait!(Held<U>, [Holder<Option<U>>]);

struct DeepStruct<U: Clone + Send + Sync + 'static> {
    item: U,
}

#[derive(Clone)]
pub(crate) struct Deep<U: Clone + Send + Sync + 'static>(Arc<DeepStruct<U>>);

impl<U: Clone + Send + Sync + 'static> Deep<U> {
    pub fn new(item: U) -> Deep<U> {
        Deep(Arc::new(DeepStruct { item }))
    }

    pub fn get(&self) -> Option<U> {
        Some(self.0.item.clone())
    }
}

impl<U: Clone + Send + Sync + 'static> MidTrait<Option<U>> for Deep<U> {
    fn clone_boxed(&self) -> Mid<Option<U>> {
        Mid::new(self.clone())
    }
}

impl<U: Clone + Send + Sync + 'static> HolderTrait<Option<U>> for Deep<U> {
    fn clone_boxed(&self) -> Holder<Option<U>> {
        Holder::new(self.clone())
    }

    fn get(&self) -> Option<U> {
        self.get()
    }
}

temper_core::impl_any_value_trait!(Deep<U>, [Mid<Option<U>>, Holder<Option<U>>]);

struct IntBoxStruct {
    item: i32,
}

#[derive(Clone)]
pub(crate) struct IntBox(Arc<IntBoxStruct>);

impl IntBox {
    pub fn new(item: i32) -> IntBox {
        IntBox(Arc::new(IntBoxStruct { item }))
    }

    pub fn get(&self) -> Option<i32> {
        Some(self.0.item)
    }
}

impl HolderTrait<Option<i32>> for IntBox {
    fn clone_boxed(&self) -> Holder<Option<i32>> {
        Holder::new(self.clone())
    }

    fn get(&self) -> Option<i32> {
        self.get()
    }
}

temper_core::impl_any_value_trait!(IntBox, [Holder<Option<i32>>]);

struct ShelfStruct<U: Clone + Send + Sync + 'static + Into<Named>> {
    item: U,
}

#[derive(Clone)]
pub(crate) struct Shelf<U: Clone + Send + Sync + 'static + Into<Named>>(Arc<ShelfStruct<U>>);

impl<U: Clone + Send + Sync + 'static + Into<Named>> Shelf<U> {
    pub fn new(item: U) -> Shelf<U> {
        Shelf(Arc::new(ShelfStruct { item }))
    }

    pub fn get(&self) -> Option<U> {
        Some(self.0.item.clone())
    }
}

impl<U: Clone + Send + Sync + 'static + Into<Named>> HolderTrait<Option<U>> for Shelf<U> {
    fn clone_boxed(&self) -> Holder<Option<U>> {
        Holder::new(self.clone())
    }

    fn get(&self) -> Option<U> {
        self.get()
    }
}

temper_core::impl_any_value_trait!(Shelf<U>, [Holder<Option<U>>] where U: Into<Named>);

struct EmptyStruct<U: Clone + Send + Sync + 'static> {
    phantom_u: std::marker::PhantomData<U>,
}

#[derive(Clone)]
pub(crate) struct Empty<U: Clone + Send + Sync + 'static>(Arc<EmptyStruct<U>>);

impl<U: Clone + Send + Sync + 'static> Empty<U> {
    pub fn new() -> Empty<U> {
        Empty(Arc::new(EmptyStruct {
            phantom_u: std::marker::PhantomData,
        }))
    }

    pub fn get(&self) -> Option<U> {
        None
    }
}

impl<U: Clone + Send + Sync + 'static> HolderTrait<Option<U>> for Empty<U> {
    fn clone_boxed(&self) -> Holder<Option<U>> {
        Holder::new(self.clone())
    }

    fn get(&self) -> Option<U> {
        self.get()
    }
}

temper_core::impl_any_value_trait!(Empty<U>, [Holder<Option<U>>]);

struct IntCellStruct {
    value: Option<i32>,
}

#[derive(Clone)]
pub(crate) struct IntCell(Arc<IntCellStruct>);

impl IntCell {
    pub fn new(value: Option<i32>) -> IntCell {
        IntCell(Arc::new(IntCellStruct { value }))
    }

    pub fn value(&self) -> Option<i32> {
        self.0.value
    }
}

impl ValuedTrait<Option<i32>> for IntCell {
    fn clone_boxed(&self) -> Valued<Option<i32>> {
        Valued::new(self.clone())
    }

    fn value(&self) -> Option<i32> {
        self.value()
    }
}

temper_core::impl_any_value_trait!(IntCell, [Valued<Option<i32>>]);

struct IntSinkStruct {
    last: RwLock<Option<i32>>,
}

#[derive(Clone)]
pub(crate) struct IntSink(Arc<IntSinkStruct>);

impl IntSink {
    pub fn new() -> IntSink {
        IntSink(Arc::new(IntSinkStruct {
            last: RwLock::new(Some(0)),
        }))
    }

    pub fn put(&self, x: Option<i32>) {
        *self.0.last.write().unwrap() = x;
    }

    pub fn last(&self) -> Option<i32> {
        *self.0.last.read().unwrap()
    }
}

impl SinkTrait<Option<i32>> for IntSink {
    fn clone_boxed(&self) -> Sink<Option<i32>> {
        Sink::new(self.clone())
    }

    fn put(&self, x: Option<i32>) {
        self.put(x)
    }
}

temper_core::impl_any_value_trait!(IntSink, [Sink<Option<i32>>]);

pub trait PileTrait<T: Clone + Send + Sync + 'static>:
    temper_core::AsAnyValue + temper_core::AnyValueTrait + Send + Sync
{
    fn clone_boxed(&self) -> Pile<T>;

    fn all(&self) -> temper_core::List<Option<T>>;
}

#[derive(Clone)]
pub struct Pile<T: Clone + Send + Sync + 'static>(Arc<dyn PileTrait<T>>);

impl<T: Clone + Send + Sync + 'static> Pile<T> {
    pub fn new(selfish: impl PileTrait<T> + 'static) -> Pile<T> {
        Pile(Arc::new(selfish))
    }
}

impl<T: Clone + Send + Sync + 'static> PileTrait<T> for Pile<T> {
    fn clone_boxed(&self) -> Pile<T> {
        PileTrait::clone_boxed(&*self.0)
    }

    fn all(&self) -> temper_core::List<Option<T>> {
        PileTrait::all(&*self.0)
    }
}

temper_core::impl_any_value_trait_for_interface!(Pile<T>);

impl<T: Clone + Send + Sync + 'static> std::ops::Deref for Pile<T> {
    type Target = dyn PileTrait<T>;

    fn deref(&self) -> &Self::Target {
        &*self.0
    }
}

struct LabeledStruct<T: Clone + Send + Sync + 'static> {
    top: T,
    label: T,
}

#[derive(Clone)]
pub struct Labeled<T: Clone + Send + Sync + 'static>(Arc<LabeledStruct<T>>);

impl<T: Clone + Send + Sync + 'static> Labeled<T> {
    pub fn new(top: T, label: T) -> Labeled<T> {
        Labeled(Arc::new(LabeledStruct { top, label }))
    }

    pub fn all(&self) -> temper_core::List<Option<T>> {
        Arc::new(vec![Some(self.0.top.clone()), None])
    }

    pub fn top(&self) -> T {
        self.0.top.clone()
    }

    pub fn label(&self) -> T {
        self.0.label.clone()
    }
}

impl<T: Clone + Send + Sync + 'static> PileTrait<T> for Labeled<T> {
    fn clone_boxed(&self) -> Pile<T> {
        Pile::new(self.clone())
    }

    fn all(&self) -> temper_core::List<Option<T>> {
        self.all()
    }
}

temper_core::impl_any_value_trait!(Labeled<T>, [Pile<T>]);

pub fn present<T: Clone + Send + Sync + 'static>(p: Pile<T>) -> i32 {
    temper_core::ListedTrait::len(&compact(p.all()))
}

pub(crate) fn take(h: Holder<Option<i32>>) -> i32 {
    let subject = h.get();
    subject.unwrap_or(0)
}

pub(crate) fn mk() -> Holder<Option<i32>> {
    Holder::new(Held::new(3))
}

pub(crate) fn up<W: Clone + Send + Sync + 'static>(b: Held<W>) -> Holder<Option<W>> {
    Holder::new(b.clone())
}

pub(crate) fn shown(h: Holder<Option<i32>>) -> Arc<String> {
    Arc::new(
        {
            let subject = h.get();
            subject.unwrap_or(-1)
        }
        .to_string(),
    )
}

/// Parameters: `i`.
pub type IntMaybe = Arc<dyn Fn(i32) -> Option<i32> + Send + Sync>;

/// Parameters: `f`.
pub type OnMaybe = Arc<dyn Fn(IntMaybe) -> Option<i32> + Send + Sync>;

pub fn apply_or(x: i32, f: IntMaybe) -> i32 {
    let subject = f(x);
    subject.unwrap_or(-1)
}

pub fn map_int_or(x: i32, f: Arc<dyn Fn(i32) -> Option<i32> + Send + Sync>) -> i32 {
    let subject = f(x);
    subject.unwrap_or(-1)
}

pub fn maker<T: Clone + Send + Sync + 'static>(
    x: T,
    keep: bool,
) -> Arc<dyn Fn(T) -> Option<T> + Send + Sync> {
    if keep {
        {
            let x = x.clone();
            Arc::new(move |_y: T| Some(x.clone()))
        }
    } else {
        Arc::new(move |_y: T| None)
    }
}

struct HoldsStruct<T: Clone + Send + Sync + 'static> {
    f: Arc<dyn Fn(T) -> Option<T> + Send + Sync>,
}

#[derive(Clone)]
pub(crate) struct Holds<T: Clone + Send + Sync + 'static>(Arc<HoldsStruct<T>>);

impl<T: Clone + Send + Sync + 'static> Holds<T> {
    pub fn new(f: Arc<dyn Fn(T) -> Option<T> + Send + Sync>) -> Holds<T> {
        Holds(Arc::new(HoldsStruct { f }))
    }
}

temper_core::impl_any_value_trait!(Holds<T>, []);

pub fn apply_all(x: i32, fs: impl temper_core::ToList<IntMaybe>) -> i32 {
    let fs = fs.to_list();
    let mut sum: i32 = 0;
    {
        let length = temper_core::ListedTrait::len(&fs);
        let mut i: i32 = 0;
        while i < length {
            let f = temper_core::ListedTrait::get(&fs, i);
            i = i.wrapping_add(1);
            sum = sum.wrapping_add({
                let subject = f(x);
                subject.unwrap_or(-1)
            });
        }
    }
    sum
}

/// Parameters: `x`.
pub type Mixed<T> = Arc<dyn Fn(Option<T>) -> Option<i32> + Send + Sync>;

pub fn apply_mixed<T: Clone + Send + Sync + 'static>(
    x: Option<T>,
    fs: impl temper_core::ToList<Mixed<T>>,
) -> i32 {
    let fs = fs.to_list();
    let mut sum: i32 = 0;
    {
        let length = temper_core::ListedTrait::len(&fs);
        let mut i: i32 = 0;
        while i < length {
            let f: Mixed<T> = temper_core::ListedTrait::get(&fs, i);
            i = i.wrapping_add(1);
            sum = sum.wrapping_add({
                let subject = f(x.clone());
                subject.unwrap_or(-1)
            });
        }
    }
    sum
}

pub(crate) fn halve_or(i: i32) -> Option<i32> {
    if i.wrapping_rem(2) == 0 {
        Some(i.wrapping_div(2))
    } else {
        None
    }
}

pub(crate) fn sized(s: Option<impl ToArcString>) -> Option<i32> {
    let s = s.map(|x| x.to_arc_string());
    if s.is_none() {
        None
    } else {
        Some(1)
    }
}

/// Parameters: `i`.
pub type MaybeMaker = Arc<dyn Fn(i32) -> Option<IntMaybe> + Send + Sync>;

/// Parameters: `f`.
pub type OnMaybeOr = Arc<dyn Fn(Option<IntMaybe>) -> Option<i32> + Send + Sync>;

pub(crate) fn first_of<U: Clone + Send + Sync + 'static>(
    ls: impl temper_core::ToList<Option<U>>,
) -> Option<U> {
    let ls = ls.to_list();
    temper_core::ListedTrait::get(&ls, 0)
}

pub(crate) fn same<U: Clone + Send + Sync + 'static>(x: U) -> U {
    x.clone()
}

pub(crate) fn call_with<U: Clone + Send + Sync + 'static>(
    f: Arc<dyn Fn(Option<U>) -> i32 + Send + Sync>,
    x: Option<U>,
) -> i32 {
    f(x.clone())
}

struct PodStruct<U: Clone + Send + Sync + 'static> {
    item: U,
    spare: Option<U>,
}

#[derive(Clone)]
pub(crate) struct Pod<U: Clone + Send + Sync + 'static>(Arc<PodStruct<U>>);

impl<U: Clone + Send + Sync + 'static> Pod<U> {
    pub fn new(item: U, spare: Option<U>) -> Pod<U> {
        Pod(Arc::new(PodStruct { item, spare }))
    }
}

temper_core::impl_any_value_trait!(Pod<U>, []);

pub fn make_maybe(i: i32) -> Option<IntMaybe> {
    if i > 0 {
        Some(Arc::new(halve_or))
    } else {
        None
    }
}

pub(crate) fn on_maybe_or(f: Option<IntMaybe>) -> Option<i32> {
    if let Some(f) = &f {
        f(10)
    } else {
        None
    }
}

pub fn call_or(f: Option<IntMaybe>, x: i32) -> i32 {
    if f.is_none() {
        return -2;
    }
    let subject = f.as_ref().unwrap()(x);
    subject.unwrap_or(-1)
}

pub(crate) fn make_or(f: Option<MaybeMaker>, i: i32, x: i32) -> i32 {
    if let Some(f) = &f {
        call_or(f(i), x)
    } else {
        -3
    }
}

pub(crate) fn on_or(f: Option<OnMaybeOr>, g: Option<IntMaybe>) -> i32 {
    if f.is_none() {
        return -4;
    }
    let subject = f.as_ref().unwrap()(g.clone());
    subject.unwrap_or(-1)
}

pub(crate) fn call_six(g: Option<IntMaybe>) -> i32 {
    call_or(g.clone(), 6)
}

pub(crate) fn make_four(g: Option<MaybeMaker>) -> i32 {
    make_or(g.clone(), 1, 4)
}

/// Parameters: `i`.
pub(crate) type Make<T> = Arc<dyn Fn(i32) -> T + Send + Sync>;

/// Parameters: `f`.
pub(crate) type OnOr<T> = Arc<dyn Fn(T) -> Option<i32> + Send + Sync>;

pub(crate) fn map_or(f: Option<Make<Option<i32>>>, x: i32) -> i32 {
    if f.is_none() {
        return -2;
    }
    let subject = f.as_ref().unwrap()(x);
    subject.unwrap_or(-1)
}

pub(crate) fn make_mapper(i: i32) -> Option<Make<Option<i32>>> {
    if i > 0 {
        Some(Arc::new(halve_or))
    } else {
        None
    }
}

pub(crate) fn make_map_or(f: Option<Make<Option<Make<Option<i32>>>>>, i: i32, x: i32) -> i32 {
    if let Some(f) = &f {
        map_or(f(i), x)
    } else {
        -3
    }
}

pub(crate) fn on_mapper(f: Option<Make<Option<i32>>>) -> Option<i32> {
    if let Some(f) = &f {
        f(10)
    } else {
        None
    }
}

pub(crate) fn on_map_or(
    f: Option<OnOr<Option<Make<Option<i32>>>>>,
    g: Option<Make<Option<i32>>>,
) -> i32 {
    if f.is_none() {
        return -4;
    }
    let subject = f.as_ref().unwrap()(g.clone());
    subject.unwrap_or(-1)
}

pub(crate) fn map_six(g: Option<Make<Option<i32>>>) -> i32 {
    map_or(g.clone(), 6)
}

struct PerchStruct<U: Clone + Send + Sync + 'static> {
    held: RwLock<Option<U>>,
}

#[derive(Clone)]
pub(crate) struct Perch<U: Clone + Send + Sync + 'static>(Arc<PerchStruct<U>>);

impl<U: Clone + Send + Sync + 'static> Perch<U> {
    pub fn new(held: Option<U>) -> Perch<U> {
        Perch(Arc::new(PerchStruct {
            held: RwLock::new(held),
        }))
    }

    pub fn held(&self) -> Option<U> {
        self.0.held.read().unwrap().clone()
    }
}

temper_core::impl_any_value_trait!(Perch<U>, []);

pub fn either_or<V: Clone + Send + Sync + 'static>(a: Option<V>, b: Option<V>) -> Option<V> {
    if a.is_some() {
        a.clone()
    } else {
        b.clone()
    }
}

struct CellStruct<V: Clone + Send + Sync + 'static> {
    held: RwLock<Option<V>>,
}

#[derive(Clone)]
pub struct Cell<V: Clone + Send + Sync + 'static>(Arc<CellStruct<V>>);

impl<V: Clone + Send + Sync + 'static> Cell<V> {
    pub fn new(held: Option<V>) -> Cell<V> {
        Cell(Arc::new(CellStruct {
            held: RwLock::new(held),
        }))
    }

    pub fn held(&self) -> Option<V> {
        self.0.held.read().unwrap().clone()
    }

    pub fn set_held(&self, value: Option<V>) {
        *self.0.held.write().unwrap() = value;
    }
}

temper_core::impl_any_value_trait!(Cell<V>, []);

pub(crate) fn held_now(c: Cell<Arc<String>>) -> Option<Arc<String>> {
    c.held()
}

pub fn first_is_null(ls: impl temper_core::ToList<i32>) -> bool {
    let ls = ls.to_list();
    {
        temper_core::ListedTrait::get(&ls, 0);
        false
    }
}

pub(crate) fn some_of<T: Clone + Send + Sync + 'static>(
    ls: impl temper_core::ToList<T>,
    p: Arc<dyn Fn(T) -> bool + Send + Sync>,
) -> bool {
    let ls = ls.to_list();
    {
        let mut i: i32 = 0;
        while i < temper_core::ListedTrait::len(&ls) {
            if p(temper_core::ListedTrait::get(&ls, i)) {
                return true;
            }
            i = i.wrapping_add(1);
        }
    }
    false
}

pub fn any_null(ls: impl temper_core::ToList<i32>) -> bool {
    let ls = ls.to_list();
    some_of(ls.clone(), Arc::new(move |_x: i32| false))
}

pub fn count_nulls(ls: impl temper_core::ToList<i32>) -> i32 {
    let ls = ls.to_list();
    temper_core::ListedTrait::len(&temper_core::listed::filter(&ls, &(|_x: i32| false)))
}

pub type Making<R> = Arc<dyn Fn() -> R + Send + Sync>;

pub fn made_null(m: Making<i32>) -> bool {
    {
        m();
        false
    }
}

pub mod builders {
    use super::*;

    #[derive(Clone)]
    pub struct LabeledBuilder<T: Clone + Send + Sync + 'static> {
        pub top: T,
        pub label: T,
    }

    impl<T: Clone + Send + Sync + 'static> LabeledBuilder<T> {
        pub fn build(self) -> Labeled<T> {
            Labeled::new(self.top, self.label)
        }
    }
}
