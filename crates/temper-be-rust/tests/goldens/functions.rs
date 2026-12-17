use std::convert::Infallible;
use std::sync::{Arc, OnceLock, RwLock};
use temper_core::AsAnyValue;
use temper_core::ToArcString;

pub(crate) fn init() -> temper_core::Result<()> {
    static INIT_ONCE: OnceLock<temper_core::Result<()>> = OnceLock::new();
    INIT_ONCE
        .get_or_init(|| {
            let counter = make_counter(10);
            counter();
            println!("count {}", counter());
            let other = make_counter(0);
            println!("other {} count {}", other(), counter());
            let add_two = twice(Arc::new(add_one));
            println!("twice {} {}", add_two(5), apply_to(Arc::new(add_one), 1));
            println!(
                "triple {} {}",
                apply_to(Arc::new(Scaler::triple), 4),
                twice(Arc::new(Scaler::triple))(2)
            );
            NS.set(Arc::new(vec![5, 2, 8, 1, 4]))
                .unwrap_or_else(|_| panic!());
            let doubled: temper_core::List<i32> =
                temper_core::listed::map(&ns(), &(|n: i32| n.wrapping_mul(2)));
            let big: temper_core::List<i32> =
                temper_core::listed::filter(&doubled, &(|n: i32| n > 4));
            println!(
                "{}",
                temper_core::listed::join(
                    &big,
                    Arc::new(", ".to_string()),
                    &(|n: i32| Arc::new(n.to_string())),
                )
            );
            let order: temper_core::List<i32> =
                temper_core::listed::sorted(&ns(), &(|a: i32, b: i32| a.wrapping_sub(b)));
            println!(
                "{}",
                temper_core::listed::join(
                    &order,
                    Arc::new(" ".to_string()),
                    &(|n: i32| Arc::new(n.to_string())),
                )
            );
            let mut total: i32 = 0;
            {
                let length = temper_core::ListedTrait::len(&ns());
                let mut i2: i32 = 0;
                while i2 < length {
                    let n = temper_core::ListedTrait::get(&ns(), i2);
                    i2 = i2.wrapping_add(1);
                    total = total.wrapping_add(n);
                }
            }
            println!("total {total}");
            let button = Button::new("hits", make_counter(0));
            button.press();
            println!("{}", button.press());
            let makers: temper_core::ListBuilder<Counter> = temper_core::listed::new_builder();
            {
                let mut i: i32 = 0;
                while i < 3 {
                    let k = i.wrapping_mul(10);
                    temper_core::listed::add(&makers, Arc::new(move || k), None);
                    i = i.wrapping_add(1);
                }
            }
            println!(
                "{}",
                temper_core::listed::join(
                    &makers,
                    Arc::new(" ".to_string()),
                    &(|c: Counter| Arc::new(c().to_string())),
                )
            );
            drive(
                5,
                Arc::new(move || {
                    let case_index: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
                    let fs: Arc<RwLock<Option<temper_core::ListBuilder<Counter>>>> =
                        Arc::new(RwLock::new(None));
                    let i: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
                    let j: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
                    Ok(temper_core::SafeGenerator::from_fn({
                        let fs = fs.clone();
                        let i = i.clone();
                        let j = j.clone();
                        let case_index = case_index.clone();
                        Arc::new(move |_generator: temper_core::SafeGenerator<()>| loop {
                            let case_index_local = temper_core::read_locked(&case_index);
                            *case_index.write().unwrap() = -1;
                            match case_index_local {
                                0 => {
                                    *fs.write().unwrap() = Some(temper_core::listed::new_builder());
                                    *i.write().unwrap() = 0;
                                    *case_index.write().unwrap() = 1;
                                }
                                1 => {
                                    if temper_core::read_locked(&i) < 3 {
                                        *case_index.write().unwrap() = 2;
                                    } else {
                                        *case_index.write().unwrap() = 3;
                                    }
                                }
                                2 => {
                                    *j.write().unwrap() =
                                        temper_core::read_locked(&i).wrapping_mul(10);
                                    temper_core::listed::add(
                                        temper_core::read_locked(&fs).as_ref().unwrap(),
                                        {
                                            let j2 = temper_core::read_locked(&j);
                                            Arc::new(move || j2)
                                        },
                                        None,
                                    );
                                    *case_index.write().unwrap() = 4;
                                    return Some(());
                                }
                                3 => {
                                    println!(
                                        "{}",
                                        temper_core::listed::join(
                                            temper_core::read_locked(&fs).as_ref().unwrap(),
                                            Arc::new(" ".to_string()),
                                            &(|c: Counter| Arc::new(c().to_string())),
                                        )
                                    );
                                    *case_index.write().unwrap() = -1;
                                    return Some(());
                                }
                                4 => {
                                    temper_core::listed::add(
                                        temper_core::read_locked(&fs).as_ref().unwrap(),
                                        {
                                            let j3 = temper_core::read_locked(&j);
                                            Arc::new(move || j3.wrapping_add(1))
                                        },
                                        None,
                                    );
                                    *i.write().unwrap() =
                                        temper_core::read_locked(&i).wrapping_add(1);
                                    *case_index.write().unwrap() = 1;
                                }
                                _ => {
                                    return None;
                                }
                            }
                        })
                    }))
                }),
            );
            println!(
                "sum {} doubles {}",
                sum_from(ns(), 4),
                doubles("bookkeeper")
            );
            println!("climb {} {}", climb(0), climb(1));
            let gate = Gate::new();
            println!("gate {} {}", gate.allows(0), gate.passed(4));
            *gate.0.check.write().unwrap() = Some(Arc::new(move |x: i32| x.wrapping_sub(1)));
            println!(
                "gate {} {} {}",
                gate.allows(1),
                gate.allows(2),
                gate.passed(4)
            );
            let none = if gate.allows(0) { Some(3) } else { None };
            println!(
                "{} {}",
                string_is_palindrome("step on no pets"),
                string_is_palindrome("steps")
            );
            println!(
                "{} {} {}",
                int_or_zero(none),
                list_first_or(Arc::new(vec![4, 5]), 0),
                list_first_or(
                    Arc::new(vec![Arc::new("x".to_string())]),
                    Arc::new("-".to_string()),
                )
            );
            println!(
                "{} {}",
                string_padded("ab", 2, None::<Arc<String>>),
                string_padded("ab", 1, Some("*"))
            );
            println!("{} {}", gate.passed(4), gate_passed(gate.clone(), "gate"));
            let tags: temper_core::List<Arc<String>> =
                temper_core::listed::map(&ns(), &(|n: i32| Arc::new(format!("<{n}>"))));
            let digits = temper_core::listed::reduce_from(
                &ns(),
                Arc::new(String::new()),
                &(|s: Arc<String>, n: i32| Arc::new(format!("{s}{n}"))),
            );
            NAMED
                .set(temper_core::Map::new(Arc::new(vec![
                    (Arc::new("a".to_string()), 1),
                    (Arc::new("b".to_string()), 2),
                ])))
                .unwrap_or_else(|_| panic!());
            let entries: temper_core::List<Arc<String>> = temper_core::mapped::to_list_with(
                &named(),
                &(|k: Arc<String>, v: i32| Arc::new(format!("{k}={v}"))),
            );
            println!(
                "{}{} {digits} {}",
                temper_core::ListedTrait::get(&tags, 0),
                temper_core::ListedTrait::get(&tags, 4),
                temper_core::listed::join(
                    &entries,
                    Arc::new(",".to_string()),
                    &(|e: Arc<String>| e.clone()),
                )
            );
            let hashed = list_first_through(
                Arc::new(vec![3]),
                Arc::new(move |n: i32| Ok(Arc::new(format!("#{n}")))),
            );
            let bumped = list_first_through(
                Arc::new(vec![3]),
                Arc::new(move |n: i32| Ok(n.wrapping_add(1))),
            );
            println!(
                "{hashed} {bumped} {}",
                list_first_or(Arc::new(vec![4, 5]), 0)
            );
            let via_step = add_two.clone();
            let back_to_op = via_step.clone();
            let step_ref = Arc::new(add_one);
            let mapping: Mapping<i32, i32> = step_ref.clone();
            let explicit: Mapping<i32, i32> = via_step.clone();
            println!(
                "converted {} {} {} {} {}",
                via_step(1),
                back_to_op(2),
                apply_to(step_ref.clone(), 4),
                mapping(5),
                explicit(6)
            );
            let odd: temper_core::List<i32> =
                kept(ns(), Arc::new(move |n: i32| Ok(n.wrapping_rem(2) == 1)));
            let down: temper_core::List<i32> =
                ordered(ns(), Arc::new(move |a: i32, b: i32| Ok(b.wrapping_sub(a))));
            let sum = summed(ns(), Arc::new(move |a: i32, n: i32| Ok(a.wrapping_add(n))));
            let pairs: temper_core::List<Arc<String>> = shown(
                named(),
                Arc::new(move |k: Arc<String>, v: i32| Ok(Arc::new(format!("{k}{v}")))),
            );
            let reversed: Arc<dyn Fn(i32, i32) -> Result<i32, Infallible> + Send + Sync> =
                Arc::new(|a0: i32, a1: i32| Ok(backwards(a0, a1)));
            let via_order = {
                let f = reversed.clone();
                Arc::new(move |a0: i32, a1: i32| temper_core::into_ok(f(a0, a1)))
            };
            let back: temper_core::List<i32> = ordered(ns(), {
                let f = via_order.clone();
                Arc::new(move |a0: i32, a1: i32| Ok(f(a0, a1)))
            });
            let widened = Arc::new(move |x: i32| or_zero(Some(x)));
            let maybe_ref = Arc::new(move |n: i32| Some(add_one(n)));
            let maybe_val = {
                let f = widened.clone();
                {
                    let f = f.clone();
                    Arc::new(move |n: i32| Some(f(n)))
                }
            };
            *SEEN.write().unwrap() = Some(Arc::new(String::new()));
            visited(
                named(),
                Arc::new(move |k: Arc<String>, _v: i32| {
                    crate::support::initialized(|| {
                        let mut seen = SEEN.write().unwrap();
                        *seen = Some(Arc::new(format!("{}{k}", seen.clone()?)));
                        Some(())
                    });
                    Ok(())
                }),
            );
            println!(
                "roles {} {} {sum} {} {} {} {}",
                temper_core::listed::join(
                    &odd,
                    Arc::new(",".to_string()),
                    &(|n: i32| Arc::new(n.to_string())),
                ),
                temper_core::ListedTrait::get(&down, 0),
                temper_core::listed::join(
                    &pairs,
                    Arc::new(",".to_string()),
                    &(|e: Arc<String>| e.clone()),
                ),
                seen(),
                via_order(1, 2),
                temper_core::ListedTrait::get(&back, 0)
            );
            println!(
                "adapted {} {} {}",
                or_zero(Some(4)),
                or_less(maybe_ref.clone(), 1),
                or_less(maybe_val.clone(), 2)
            );
            primitive_roles();
            let positive = Arc::new(move |x: i32| x > 0);
            let doubler = Arc::new(move |x: i32| x.wrapping_mul(2));
            *CONSUMED.write().unwrap() = Some(0);
            let consume: Arc<dyn Fn(i32) -> Result<(), Infallible> + Send + Sync> =
                Arc::new(move |n: i32| {
                    crate::support::initialized(|| {
                        let mut consumed = CONSUMED.write().unwrap();
                        *consumed = Some((*consumed)?.wrapping_add(n));
                        Some(())
                    });
                    Ok(())
                });
            let maybe_double = if positive(1) {
                Some(doubler.clone())
            } else {
                None
            };
            if let Some(maybe_double) = &maybe_double {
                println!(
                    "module {} {} {} {}",
                    positive(2),
                    doubler(3),
                    maybe_double(4),
                    maybe_double(5)
                );
            }
            temper_core::into_ok(consume(1));
            temper_core::into_ok(consume(2));
            let shown_as: Arc<dyn Fn(i32) -> Result<Arc<String>, Infallible> + Send + Sync> =
                Arc::new(move |n: i32| Ok(Arc::new(format!("n{n}"))));
            let plus_one: Arc<dyn Fn(i32) -> Result<i32, Infallible> + Send + Sync> =
                Arc::new(|a0: i32| Ok(add_one(a0)));
            let cmp: Arc<dyn Fn(i32, i32) -> Result<i32, Infallible> + Send + Sync> =
                Arc::new(move |a: i32, b: i32| Ok(a.wrapping_sub(b)));
            println!(
                "applied {} {} {} {} {} {} {} {}",
                positive(-1),
                doubler(6),
                consumed(),
                temper_core::into_ok(shown_as(7)),
                applied(plus_one.clone(), 8),
                temper_core::into_ok(plus_one(9)),
                temper_core::into_ok(cmp(1, 2)),
                tiny_or_not(Some(Arc::new(move |x: f64| {
                    Ok(temper_core::float64::cmp(x, 1.0) < 0)
                })))
            );
            *TALLY_NOW.write().unwrap() = Some(Tally::new(1));
            let bound_early = {
                let receiver = tally_now();
                {
                    let receiver = receiver.clone();
                    Arc::new(move || receiver.get())
                }
            };
            *TALLIES.write().unwrap() = Some(0);
            let from_next = {
                let receiver2 = next_tally();
                {
                    let receiver2 = receiver2.clone();
                    Arc::new(move || receiver2.get())
                }
            };
            retally();
            println!(
                "bound {} {} {} {} {} {} {}",
                bound_early(),
                tally_now().get(),
                bound_local(),
                tallies(),
                from_next(),
                from_next(),
                tallies()
            );
            let early_factorial = factorial_of(5);
            println!(
                "declared {early_factorial} {} {} {} {}",
                half_of(9),
                apply_to(Arc::new(half_of), 7),
                twice(Arc::new(factorial_of))(3),
                untyped_local()
            );
            let solved_shown: temper_core::List<Arc<String>> = temper_core::listed::map(
                &Arc::new(vec![1, 22]),
                &(|n: i32| Arc::new(n.to_string())),
            );
            let marked: temper_core::List<Arc<String>> = temper_core::listed::map(
                &Arc::new(vec![3, 4]),
                &(|x: i32| Arc::new(format!("{x}!"))),
            );
            println!(
                "solved {} {} {}",
                temper_core::ListedTrait::get(&solved_shown, 1),
                solved_local(),
                temper_core::ListedTrait::get(&marked, 0)
            );
            SELF_CALLED
                .set(Arc::new(move |n: i32| {
                    Ok(
                        n <= 0 || !temper_core::into_ok(self_called()(n.wrapping_sub(1))),
                    )
                }))
                .unwrap_or_else(|_| panic!());
            ODD_AT_TOP
                .set(Arc::new(move |n: i32| {
                    Ok(
                        n != 0 && temper_core::into_ok(even_at_top()(n.wrapping_sub(1))),
                    )
                }))
                .unwrap_or_else(|_| panic!());
            EVEN_AT_TOP
                .set(Arc::new(move |n: i32| {
                    Ok(
                        n == 0 || temper_core::into_ok(odd_at_top()(n.wrapping_sub(1))),
                    )
                }))
                .unwrap_or_else(|_| panic!());
            println!(
                "itself {} {} {} {} {}",
                temper_core::into_ok(self_called()(4)),
                temper_core::into_ok(self_called()(3)),
                temper_core::into_ok(even_at_top()(4)),
                temper_core::into_ok(odd_at_top()(3)),
                self_referring()
            );
            let picked: IntCheck = if check_of(None)(6) {
                Arc::new(move |n: i32| n < 0)
            } else {
                Arc::new(move |n: i32| n > 0)
            };
            let same_literal = same(Arc::new(move |x: i32| x.wrapping_add(2)));
            let same_ref = same(Arc::new(add_one));
            println!(
                "branches {} {} {} {} {} {}",
                check_of(None)(6),
                check_of(Some(self_called()))(3),
                picked(-1),
                same_literal(1),
                same_ref(1),
                picked_here(false)
            );
            let climber = Climber::new(3);
            println!(
                "this {} {} {}",
                climber.evens(),
                climber.odds(1),
                climber.ping(3)
            );
            *VOIDED.write().unwrap() = Some(0);
            let pure_last: Arc<dyn Fn(i32) -> Result<(), Infallible> + Send + Sync> =
                Arc::new(move |n: i32| {
                    crate::support::initialized(|| {
                        let mut voided = VOIDED.write().unwrap();
                        *voided = Some((*voided)?.wrapping_add(n));
                        Some(())
                    });
                    Ok(())
                });
            let compared: Arc<dyn Fn(Arc<String>) -> Result<(), Infallible> + Send + Sync> =
                Arc::new(move |_s: Arc<String>| Ok(()));
            let empty_key: Arc<dyn Fn(Arc<String>, i32) -> Result<(), Infallible> + Send + Sync> =
                Arc::new(move |_k: Arc<String>, _v: i32| Ok(()));
            let called_last: Arc<dyn Fn(i32) -> Result<(), Infallible> + Send + Sync> =
                Arc::new(move |n: i32| {
                    bumped_by(n);
                    Ok(())
                });
            let short_cut: Arc<dyn Fn(i32) -> Result<(), Infallible> + Send + Sync> =
                Arc::new(move |n: i32| {
                    if n > 0 {
                        bumped_by(n);
                    }
                    Ok(())
                });
            let branched_last: Arc<dyn Fn(i32) -> Result<(), Infallible> + Send + Sync> =
                Arc::new(move |n: i32| {
                    if n > 0 {
                        bumped_by(n);
                    }
                    Ok(())
                });
            temper_core::into_ok(pure_last(1));
            temper_core::into_ok(compared(Arc::new("x".to_string())));
            temper_core::into_ok(empty_key(Arc::new(String::new()), 1));
            temper_core::into_ok(called_last(10));
            temper_core::into_ok(short_cut(-1));
            temper_core::into_ok(short_cut(100));
            temper_core::into_ok(branched_last(1000));
            {
                let list: temper_core::List<i32> = Arc::new(vec![1, 2]);
                let length2 = temper_core::ListedTrait::len(&list);
                let mut i3: i32 = 0;
                while i3 < length2 {
                    let _n2 = temper_core::ListedTrait::get(&list, i3);
                    i3 = i3.wrapping_add(1);
                }
            }
            {
                let list2: temper_core::List<i32> = Arc::new(vec![20000, 0]);
                let length3 = temper_core::ListedTrait::len(&list2);
                let mut i4: i32 = 0;
                while i4 < length3 {
                    let n3 = temper_core::ListedTrait::get(&list2, i4);
                    i4 = i4.wrapping_add(1);
                    bumped_by(n3);
                }
            }
            println!("voided {}", voided());
            let any_positive = temper_core::fun_any_value(positive.clone());
            let mixed: temper_core::List<temper_core::AnyValue> = Arc::new(vec![
                temper_core::fun_any_value(positive.clone()),
                1.as_any_value(),
                Arc::new("two".to_string()).as_any_value(),
                temper_core::fun_any_value(doubler.clone()),
            ]);
            let any_map: temper_core::Map<Arc<String>, temper_core::AnyValue> =
                temper_core::Map::new(Arc::new(vec![(
                    Arc::new("p".to_string()),
                    any_positive.clone(),
                )]));
            let maybe_any = maybe_double.clone().map(temper_core::fun_any_value);
            let maybe_int = if positive(2) { Some(3) } else { None };
            let maybe_any_int = maybe_int.map(|it| it.as_any_value());
            println!(
                "any {} {} {} {}",
                temper_core::ListedTrait::len(&mixed),
                temper_core::MappedTrait::len(&any_map),
                maybe_any.is_some(),
                maybe_any_int.is_some()
            );
            let flip: Flip<i32, Arc<String>> = Arc::new(move |s: Arc<String>| {
                if s.as_str() == "abc" {
                    3
                } else {
                    0
                }
            });
            let tag: Arc<dyn Fn(i32) -> i32 + Send + Sync> =
                Arc::new(move |x: i32| x.wrapping_add(1));
            let namer: Namer<Dog> = Arc::new(move |d: Dog| Arc::new(format!("<{}>", d.0.name)));
            let shown_int: Flip<Arc<String>, i32> = Arc::new(move |i: i32| Arc::new(i.to_string()));
            println!(
                "shapes {} {} {} {} {} {}",
                flipped(flip.clone()),
                tagged::<bool>(tag.clone()),
                tagged::<Arc<String>>(Arc::new(move |x: i32| x.wrapping_mul(5))),
                TagBox::new().run::<bool>(tag.clone()),
                name_with(namer.clone(), Dog::new("rex")),
                shown_int(5)
            );
            specialized();
            Ok(())
        })
        .clone()
}

pub(crate) type Counter = Arc<dyn Fn() -> i32 + Send + Sync>;

/// Parameters: `x`.
pub(crate) type IntOp = Arc<dyn Fn(i32) -> i32 + Send + Sync>;

pub(crate) fn make_counter(start: i32) -> Counter {
    let count: Arc<RwLock<i32>> = Arc::new(RwLock::new(start));
    {
        let count = count.clone();
        Arc::new(move || {
            *count.write().unwrap() = temper_core::read_locked(&count).wrapping_add(1);
            temper_core::read_locked(&count)
        })
    }
}

pub(crate) fn twice(f: IntOp) -> IntOp {
    {
        let f = f.clone();
        Arc::new(move |x: i32| f(f(x)))
    }
}

pub(crate) fn apply_to(f: IntOp, x: i32) -> i32 {
    f(x)
}

pub(crate) fn add_one(x: i32) -> i32 {
    x.wrapping_add(1)
}

struct ScalerStruct {}

#[derive(Clone)]
pub(crate) struct Scaler(Arc<ScalerStruct>);

impl Scaler {
    #[allow(dead_code)]
    pub fn new() -> Scaler {
        Scaler(Arc::new(ScalerStruct {}))
    }

    pub fn triple(x: i32) -> i32 {
        x.wrapping_mul(3)
    }
}

temper_core::impl_any_value_trait!(Scaler, []);

struct ButtonStruct {
    label: Arc<String>,
    on_press: Counter,
}

#[derive(Clone)]
pub(crate) struct Button(Arc<ButtonStruct>);

impl Button {
    pub fn new(label: impl ToArcString, on_press: Counter) -> Button {
        let label = label.to_arc_string();
        Button(Arc::new(ButtonStruct { label, on_press }))
    }

    pub fn press(&self) -> Arc<String> {
        Arc::new(format!("{} {}", self.0.label, (self.0.on_press)()))
    }
}

temper_core::impl_any_value_trait!(Button, []);

static NS: OnceLock<temper_core::List<i32>> = OnceLock::new();

pub(crate) fn ns() -> temper_core::List<i32> {
    crate::support::initialized(|| NS.get()).clone()
}

pub(crate) fn drive(
    steps: i32,
    body: Arc<dyn Fn() -> Result<temper_core::SafeGenerator<()>, Infallible> + Send + Sync>,
) {
    let g: temper_core::SafeGenerator<()> = temper_core::into_ok(body());
    let mut s: i32 = 0;
    while s < steps {
        g.next_safe();
        s = s.wrapping_add(1);
    }
}

pub(crate) fn sum_from(xs: impl temper_core::ToList<i32>, least: i32) -> i32 {
    let xs = xs.to_list();
    let mut sum: i32 = 0;
    {
        let length = temper_core::ListedTrait::len(&xs);
        let mut i: i32 = 0;
        while i < length {
            let x = temper_core::ListedTrait::get(&xs, i);
            i = i.wrapping_add(1);
            if x < least {
                continue;
            }
            sum = sum.wrapping_add(x);
        }
    }
    sum
}

pub(crate) fn doubles(s: impl ToArcString) -> i32 {
    let s = s.to_arc_string();
    let mut n: i32 = 0;
    let end = s.len();
    {
        let mut i: usize = 0usize;
        let mut prev = i;
        while (Some(i).cmp(&Some(end)) as i32) < 0 {
            if (Some(prev).cmp(&Some(i)) as i32) < 0
                && temper_core::string::get(&s, prev) == temper_core::string::get(&s, i)
            {
                n = n.wrapping_add(1);
            }
            prev = i;
            i = temper_core::string::next(&s, i);
        }
    }
    n
}

pub(crate) fn climb(x: i32) -> i32 {
    let mut d = if x == 0 {
        #[derive(Clone)]
        struct DownGroup {
            x: i32,
        }
        impl DownGroup {
            fn down(&self, n: i32) -> i32 {
                let x = self.x;
                if n <= x {
                    0
                } else {
                    self.down(n.wrapping_sub(1)).wrapping_add(1)
                }
            }
        }
        let down_group = DownGroup { x };
        let down = Arc::new(move |a0: i32| down_group.down(a0));
        down(3)
    } else {
        return -1;
    };
    d = d.wrapping_add(1);
    if d == 4 {
        let top = d.wrapping_add(1);
        #[derive(Clone)]
        struct UpGroup {
            top: i32,
        }
        impl UpGroup {
            fn up(&self, n: i32) -> i32 {
                let top = self.top;
                if n >= top {
                    n
                } else {
                    self.up(n.wrapping_add(1))
                }
            }
        }
        let up_group = UpGroup { top };
        let up = Arc::new(move |a0: i32| up_group.up(a0));
        up(d)
    } else {
        d
    }
}

struct GateStruct {
    check: RwLock<Option<IntOp>>,
}

#[derive(Clone)]
pub(crate) struct Gate(Arc<GateStruct>);

impl Gate {
    pub fn new() -> Gate {
        Gate(Arc::new(GateStruct {
            check: RwLock::new(None),
        }))
    }

    pub fn allows(&self, n: i32) -> bool {
        let c = self.check();
        if let Some(c) = &c {
            c(n) > 0
        } else {
            true
        }
    }

    pub fn passed(&self, n: i32) -> i32 {
        let c = self.check();
        if let Some(c) = &c {
            c(n)
        } else {
            n
        }
    }

    pub fn check(&self) -> Option<IntOp> {
        self.0.check.read().unwrap().clone()
    }
}

temper_core::impl_any_value_trait!(Gate, []);

pub(crate) fn string_is_palindrome(s: impl ToArcString) -> bool {
    let s = s.to_arc_string();
    let mut i: usize = 0usize;
    let mut j = s.len();
    while (Some(i).cmp(&Some(j)) as i32) < 0 {
        j = temper_core::string::prev(&s, j);
        if temper_core::string::get(&s, i) != temper_core::string::get(&s, j) {
            return false;
        }
        i = temper_core::string::next(&s, i);
    }
    true
}

pub(crate) fn int_or_zero(n: Option<i32>) -> i32 {
    n.unwrap_or(0)
}

pub(crate) fn list_first_or<T: Clone + Send + Sync + 'static>(
    ls: impl temper_core::ToList<T>,
    d: T,
) -> T {
    let ls = ls.to_list();
    if temper_core::ListedTrait::is_empty(&ls) {
        d.clone()
    } else {
        temper_core::ListedTrait::get(&ls, 0)
    }
}

pub(crate) fn string_padded(
    s: impl ToArcString,
    n: i32,
    fill: Option<impl ToArcString>,
) -> Arc<String> {
    let s = s.to_arc_string();
    let fill = fill.map(|x| x.to_arc_string());
    let fill = fill.unwrap_or_else(|| Arc::new(".".to_string()));
    let mut out = s.clone();
    {
        let mut i: i32 = 0;
        while i < n {
            out = Arc::new(format!("{out}{fill}"));
            i = i.wrapping_add(1);
        }
    }
    out.clone()
}

pub(crate) fn gate_passed(g: Gate, s: impl ToArcString) -> Arc<String> {
    let s = s.to_arc_string();
    Arc::new(format!("{s} {}", g.allows(1)))
}

static NAMED: OnceLock<temper_core::Map<Arc<String>, i32>> = OnceLock::new();

pub(crate) fn named() -> temper_core::Map<Arc<String>, i32> {
    crate::support::initialized(|| NAMED.get()).clone()
}

pub(crate) fn list_first_through<
    T: Clone + Send + Sync + 'static,
    O: Clone + Send + Sync + 'static,
>(
    ls: impl temper_core::ToList<T>,
    f: Arc<dyn Fn(T) -> Result<O, Infallible> + Send + Sync>,
) -> O {
    let ls = ls.to_list();
    temper_core::into_ok(f(temper_core::ListedTrait::get(&ls, 0)))
}

#[allow(dead_code)]
/// Parameters: `n`.
pub(crate) type Step = Arc<dyn Fn(i32) -> i32 + Send + Sync>;

/// Parameters: `a`.
pub(crate) type Mapping<A, B> = Arc<dyn Fn(A) -> B + Send + Sync>;

pub(crate) fn kept(
    xs: impl temper_core::ToList<i32>,
    keep: Arc<dyn Fn(i32) -> Result<bool, Infallible> + Send + Sync>,
) -> temper_core::List<i32> {
    let xs = xs.to_list();
    temper_core::into_ok(temper_core::listed::try_filter::<_, Infallible>(
        &xs,
        &*keep,
    ))
}

pub(crate) fn ordered(
    xs: impl temper_core::ToList<i32>,
    order: Arc<dyn Fn(i32, i32) -> Result<i32, Infallible> + Send + Sync>,
) -> temper_core::List<i32> {
    let xs = xs.to_list();
    temper_core::into_ok(temper_core::listed::try_sorted::<_, Infallible>(
        &xs,
        &*order,
    ))
}

pub(crate) fn summed(
    xs: impl temper_core::ToList<i32>,
    add: Arc<dyn Fn(i32, i32) -> Result<i32, Infallible> + Send + Sync>,
) -> i32 {
    let xs = xs.to_list();
    temper_core::into_ok(temper_core::listed::try_reduce_from::<_, _, Infallible>(
        &xs,
        0,
        &*add,
    ))
}

pub(crate) fn shown(
    m: temper_core::Map<Arc<String>, i32>,
    show: Arc<dyn Fn(Arc<String>, i32) -> Result<Arc<String>, Infallible> + Send + Sync>,
) -> temper_core::List<Arc<String>> {
    temper_core::into_ok(temper_core::mapped::try_to_list_with::<_, _, _, Infallible>(&m, &*show))
}

pub(crate) fn visited(
    m: temper_core::Map<Arc<String>, i32>,
    see: Arc<dyn Fn(Arc<String>, i32) -> Result<(), Infallible> + Send + Sync>,
) {
    temper_core::into_ok(temper_core::mapped::try_for_each::<_, _, Infallible>(
        &m,
        &*see,
    ));
}

#[allow(dead_code)]
/// Parameters: `a`, `b`.
pub(crate) type IntOrder = Arc<dyn Fn(i32, i32) -> i32 + Send + Sync>;

pub(crate) fn backwards(a: i32, b: i32) -> i32 {
    b.wrapping_sub(a)
}

/// Parameters: `n`.
pub(crate) type MaybeInt = Arc<dyn Fn(i32) -> Option<i32> + Send + Sync>;

pub(crate) fn or_zero(n: Option<i32>) -> i32 {
    n.unwrap_or(0)
}

static SEEN: RwLock<Option<Arc<String>>> = RwLock::new(None);

pub(crate) fn seen() -> Arc<String> {
    crate::support::initialized(|| SEEN.read().unwrap().clone())
}

pub(crate) fn or_less(m: MaybeInt, n: i32) -> i32 {
    let subject = m(n);
    subject.unwrap_or(-1)
}

pub(crate) fn scale_all(
    xs: impl temper_core::ToList<f64>,
    f: Arc<dyn Fn(f64) -> Result<f64, Infallible> + Send + Sync>,
) -> temper_core::List<f64> {
    let xs = xs.to_list();
    temper_core::into_ok(temper_core::listed::try_map::<_, _, Infallible>(&xs, &*f))
}

pub(crate) fn size_all(
    xs: impl temper_core::ToList<Arc<String>>,
    f: Arc<dyn Fn(Arc<String>) -> Result<i32, Infallible> + Send + Sync>,
) -> temper_core::List<i32> {
    let xs = xs.to_list();
    temper_core::into_ok(temper_core::listed::try_map::<_, _, Infallible>(&xs, &*f))
}

pub(crate) fn name_all(
    xs: impl temper_core::ToList<i32>,
    f: Arc<dyn Fn(i32) -> Result<Arc<String>, Infallible> + Send + Sync>,
) -> temper_core::List<Arc<String>> {
    let xs = xs.to_list();
    temper_core::into_ok(temper_core::listed::try_map::<_, _, Infallible>(&xs, &*f))
}

pub(crate) fn halve_all(
    xs: impl temper_core::ToList<i32>,
    f: Arc<dyn Fn(i32) -> Result<f64, Infallible> + Send + Sync>,
) -> temper_core::List<f64> {
    let xs = xs.to_list();
    temper_core::into_ok(temper_core::listed::try_map::<_, _, Infallible>(&xs, &*f))
}

pub(crate) fn map_twice<T: Clone + Send + Sync + 'static>(
    f: Arc<dyn Fn(T) -> Result<T, Infallible> + Send + Sync>,
    x: T,
) -> T {
    temper_core::into_ok(f(temper_core::into_ok(f(x.clone()))))
}

pub(crate) fn scaler(k: f64) -> Arc<dyn Fn(f64) -> Result<f64, Infallible> + Send + Sync> {
    Arc::new(move |x: f64| Ok(x * k))
}

pub(crate) fn bump_with(
    n: i32,
    f: Option<Arc<dyn Fn(i32) -> Result<i32, Infallible> + Send + Sync>>,
) -> i32 {
    let f: Arc<dyn Fn(i32) -> Result<i32, Infallible> + Send + Sync> = if let Some(f) = f {
        f
    } else {
        Arc::new(|a0: i32| Ok(add_one(a0)))
    };
    temper_core::into_ok(f(n))
}

pub(crate) fn or_never(
    maybe: Option<Arc<dyn Fn(f64) -> Result<bool, Infallible> + Send + Sync>>,
) -> Arc<dyn Fn(f64) -> Result<bool, Infallible> + Send + Sync> {
    if let Some(maybe) = &maybe {
        maybe.clone()
    } else {
        Arc::new(move |_x: f64| Ok(false))
    }
}

pub(crate) fn primitive_roles() {
    let incr: Arc<dyn Fn(i32) -> Result<i32, Infallible> + Send + Sync> =
        Arc::new(|a0: i32| Ok(add_one(a0)));
    let double_it: Arc<dyn Fn(f64) -> Result<f64, Infallible> + Send + Sync> = scaler(2.0);
    let wide: Arc<dyn Fn(i64) -> Result<i64, Infallible> + Send + Sync> =
        Arc::new(move |n: i64| Ok(n.wrapping_mul(3)));
    let tiny: Arc<dyn Fn(f64) -> Result<bool, Infallible> + Send + Sync> =
        Arc::new(move |x: f64| Ok(temper_core::float64::cmp(x, 1.0) < 0));
    let three: Arc<dyn Fn() -> Result<i32, Infallible> + Send + Sync> = Arc::new(move || Ok(3));
    let half: Arc<dyn Fn() -> Result<f64, Infallible> + Send + Sync> = Arc::new(move || Ok(0.5));
    let yes: Arc<dyn Fn() -> Result<bool, Infallible> + Send + Sync> = Arc::new(move || Ok(true));
    let tally: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
    let count: Arc<dyn Fn(i32) -> Result<(), Infallible> + Send + Sync> = {
        let tally = tally.clone();
        Arc::new(move |n: i32| {
            *tally.write().unwrap() = temper_core::read_locked(&tally).wrapping_add(n);
            Ok(())
        })
    };
    let times: Arc<dyn Fn(f64, f64) -> Result<f64, Infallible> + Send + Sync> =
        Arc::new(move |a: f64, x: f64| Ok(a * x));
    let keyed: Arc<dyn Fn(Arc<String>, i32) -> Result<i32, Infallible> + Send + Sync> =
        Arc::new(move |_k: Arc<String>, v: i32| Ok(v.wrapping_mul(10)));
    let notes: Arc<RwLock<Arc<String>>> = Arc::new(RwLock::new(Arc::new(String::new())));
    let note: Arc<dyn Fn(Arc<String>, i32) -> Result<(), Infallible> + Send + Sync> = {
        let notes = notes.clone();
        Arc::new(move |k: Arc<String>, v: i32| {
            *notes.write().unwrap() =
                Arc::new(format!("{}{k}{v}", temper_core::read_locked(&notes)));
            Ok(())
        })
    };
    let floats: temper_core::List<f64> = Arc::new(vec![0.5, 1.5, 2.0]);
    {
        let length = temper_core::ListedTrait::len(&ns());
        let mut i: i32 = 0;
        while i < length {
            let item = temper_core::ListedTrait::get(&ns(), i);
            i = i.wrapping_add(1);
            temper_core::into_ok(count(item));
        }
    }
    temper_core::into_ok(temper_core::mapped::try_for_each::<_, _, Infallible>(
        &named(),
        &*note,
    ));
    let scaled: temper_core::List<f64> = scale_all(floats.clone(), double_it.clone());
    let sizes: temper_core::List<i32> = size_all(
        Arc::new(vec![Arc::new("ab".to_string()), Arc::new("c".to_string())]),
        Arc::new(move |s: Arc<String>| {
            if s.as_str() == "c" {
                Ok(1)
            } else {
                Ok(2)
            }
        }),
    );
    let names: temper_core::List<Arc<String>> = name_all(
        Arc::new(vec![1, 2]),
        Arc::new(move |n: i32| Ok(Arc::new(format!("n{n}")))),
    );
    let halves: temper_core::List<f64> = halve_all(
        Arc::new(vec![1, 3]),
        Arc::new(move |n: i32| Ok(n as f64 * 0.5)),
    );
    println!(
        "primitive {} {} {} {} {} {} {} {}",
        temper_core::float64::to_string(temper_core::ListedTrait::get(&scaled, 2)),
        temper_core::ListedTrait::get(&sizes, 0),
        temper_core::ListedTrait::get(&names, 1),
        temper_core::float64::to_string(temper_core::ListedTrait::get(&halves, 1)),
        map_twice(incr.clone(), 3),
        temper_core::float64::to_string(map_twice(double_it.clone(), 1.5)),
        apply_to(
            {
                let f = incr.clone();
                Arc::new(move |a0: i32| temper_core::into_ok(f(a0)))
            },
            1,
        ),
        temper_core::into_ok(wide(2))
    );
    println!(
        "primitive {} {} {} {} {} {} {} {}",
        temper_core::ListedTrait::len(&temper_core::into_ok(
            temper_core::listed::try_filter::<_, Infallible>(&floats, &*tiny),
        )),
        temper_core::into_ok(three()),
        temper_core::float64::to_string(temper_core::into_ok(half())),
        temper_core::into_ok(yes()),
        temper_core::read_locked(&tally),
        temper_core::float64::to_string(temper_core::into_ok(
            temper_core::listed::try_reduce_from::<_, _, Infallible>(&floats, 1.0, &*times),
        )),
        temper_core::ListedTrait::get(
            &temper_core::into_ok(
                temper_core::mapped::try_to_list_with::<_, _, _, Infallible>(&named(), &*keyed),
            ),
            1,
        ),
        temper_core::read_locked(&notes)
    );
    let scalers: temper_core::List<Arc<dyn Fn(f64) -> Result<f64, Infallible> + Send + Sync>> =
        Arc::new(vec![double_it.clone(), scaler(3.0)]);
    let maybe_tiny: Option<Arc<dyn Fn(f64) -> Result<bool, Infallible> + Send + Sync>> =
        Some(tiny.clone());
    let tiny_again: Arc<dyn Fn(f64) -> Result<bool, Infallible> + Send + Sync> =
        or_never(maybe_tiny.clone());
    let kept: temper_core::List<f64> =
        temper_core::into_ok(temper_core::listed::try_filter::<_, Infallible>(
            &floats,
            &*(if let Some(maybe_tiny) = &maybe_tiny {
                maybe_tiny.clone()
            } else {
                Arc::new(move |_x: f64| Ok(true))
            }),
        ));
    println!(
        "held {} {} {} {} {} {} {} {}",
        temper_core::float64::to_string(temper_core::into_ok(temper_core::ListedTrait::get(
            &scalers,
            1,
        )(
            2.0,
        ))),
        temper_core::float64::to_string(temper_core::ListedTrait::get(
            &scale_all(floats.clone(), temper_core::ListedTrait::get(&scalers, 0)),
            1,
        )),
        bump_with(1, None),
        bump_with(2, Some(incr.clone())),
        temper_core::into_ok(tiny_again(0.5)),
        temper_core::ListedTrait::len(&temper_core::into_ok(
            temper_core::listed::try_filter::<_, Infallible>(&floats, &*tiny_again),
        )),
        temper_core::into_ok(or_never(None)(0.5)),
        temper_core::ListedTrait::len(&kept)
    );
    let checks: temper_core::List<Arc<dyn Fn(f64) -> Result<bool, Infallible> + Send + Sync>> =
        Arc::new(vec![
            if let Some(maybe_tiny) = &maybe_tiny {
                maybe_tiny.clone()
            } else {
                Arc::new(move |_x: f64| Ok(true))
            },
            tiny.clone(),
        ]);
    let bumps: temper_core::List<Arc<dyn Fn(i32) -> Result<i32, Infallible> + Send + Sync>> =
        Arc::new(vec![Arc::new(move |x: i32| Ok(x.wrapping_add(1)))]);
    println!(
        "listed {} {} {}",
        temper_core::into_ok(temper_core::ListedTrait::get(&checks, 0)(0.5)),
        temper_core::ListedTrait::len(&temper_core::into_ok(
            temper_core::listed::try_filter::<_, Infallible>(
                &floats,
                &*temper_core::ListedTrait::get(&checks, 1),
            ),
        )),
        temper_core::into_ok(temper_core::ListedTrait::get(&bumps, 0)(2))
    );
}

#[allow(dead_code)]
/// Parameters: `x`.
pub(crate) type Pred = Arc<dyn Fn(i32) -> bool + Send + Sync>;

static CONSUMED: RwLock<Option<i32>> = RwLock::new(None);

pub(crate) fn consumed() -> i32 {
    crate::support::initialized(|| *CONSUMED.read().unwrap())
}

pub(crate) fn applied<T: Clone + Send + Sync + 'static>(
    f: Arc<dyn Fn(T) -> Result<T, Infallible> + Send + Sync>,
    x: T,
) -> T {
    temper_core::into_ok(f(x.clone()))
}

pub(crate) fn tiny_or_not(
    p: Option<Arc<dyn Fn(f64) -> Result<bool, Infallible> + Send + Sync>>,
) -> bool {
    if let Some(p) = &p {
        temper_core::into_ok(p(0.5))
    } else {
        false
    }
}

struct TallyStruct {
    n: i32,
}

#[derive(Clone)]
pub(crate) struct Tally(Arc<TallyStruct>);

impl Tally {
    pub fn new(n: i32) -> Tally {
        Tally(Arc::new(TallyStruct { n }))
    }

    pub fn get(&self) -> i32 {
        self.0.n
    }
}

temper_core::impl_any_value_trait!(Tally, []);

static TALLY_NOW: RwLock<Option<Tally>> = RwLock::new(None);

pub(crate) fn tally_now() -> Tally {
    crate::support::initialized(|| TALLY_NOW.read().unwrap().clone())
}

pub(crate) fn retally() {
    *TALLY_NOW.write().unwrap() = Some(Tally::new(2));
}

static TALLIES: RwLock<Option<i32>> = RwLock::new(None);

pub(crate) fn tallies() -> i32 {
    crate::support::initialized(|| *TALLIES.read().unwrap())
}

pub(crate) fn next_tally() -> Tally {
    crate::support::initialized(|| {
        let mut tallies = TALLIES.write().unwrap();
        *tallies = Some((*tallies)?.wrapping_add(1));
        Some(())
    });
    Tally::new(tallies().wrapping_mul(10))
}

pub(crate) fn bound_local() -> Arc<String> {
    let mut t = Tally::new(3);
    let g = {
        let receiver = t.clone();
        {
            let receiver = receiver.clone();
            Arc::new(move || receiver.get())
        }
    };
    t = Tally::new(4);
    Arc::new(format!("{} {}", g(), t.get()))
}

pub(crate) fn factorial_of(n: i32) -> i32 {
    if n <= 1 {
        1
    } else {
        n.wrapping_mul(factorial_of(n.wrapping_sub(1)))
    }
}

pub fn half_of(x: i32) -> i32 {
    x.wrapping_div(2)
}

pub(crate) fn untyped_local() -> i32 {
    let thrice = Arc::new(move |x: i32| x.wrapping_mul(3));
    #[derive(Clone)]
    struct CountDownGroup {}
    impl CountDownGroup {
        fn count_down(n: i32) -> i32 {
            if n <= 0 {
                0
            } else {
                CountDownGroup::count_down(n.wrapping_sub(1)).wrapping_add(2)
            }
        }
    }
    let count_down = Arc::new(move |a0: i32| CountDownGroup::count_down(a0));
    thrice(2)
        .wrapping_add(apply_to(thrice.clone(), 3))
        .wrapping_add(count_down(2))
}

pub(crate) fn solved_local() -> i32 {
    let doubled: temper_core::List<i32> =
        temper_core::listed::map(&Arc::new(vec![1, 2, 3]), &(|n: i32| n.wrapping_mul(2)));
    temper_core::ListedTrait::get(&doubled, 2)
}

static SELF_CALLED: OnceLock<Arc<dyn Fn(i32) -> Result<bool, Infallible> + Send + Sync>> =
    OnceLock::new();

pub(crate) fn self_called() -> Arc<dyn Fn(i32) -> Result<bool, Infallible> + Send + Sync> {
    crate::support::initialized(|| SELF_CALLED.get()).clone()
}

static ODD_AT_TOP: OnceLock<Arc<dyn Fn(i32) -> Result<bool, Infallible> + Send + Sync>> =
    OnceLock::new();

pub(crate) fn odd_at_top() -> Arc<dyn Fn(i32) -> Result<bool, Infallible> + Send + Sync> {
    crate::support::initialized(|| ODD_AT_TOP.get()).clone()
}

static EVEN_AT_TOP: OnceLock<Arc<dyn Fn(i32) -> Result<bool, Infallible> + Send + Sync>> =
    OnceLock::new();

pub(crate) fn even_at_top() -> Arc<dyn Fn(i32) -> Result<bool, Infallible> + Send + Sync> {
    crate::support::initialized(|| EVEN_AT_TOP.get()).clone()
}

pub(crate) fn self_referring() -> Arc<String> {
    let step: i32 = 2;
    #[derive(Clone)]
    struct EvenlyGroup {
        step: i32,
    }
    impl EvenlyGroup {
        fn evenly(&self, n: i32) -> Result<bool, Infallible> {
            let step = self.step;
            Ok(
                n == 0 || n > 0 && temper_core::into_ok(self.evenly(n.wrapping_sub(step))),
            )
        }
    }
    let evenly_group = EvenlyGroup { step };
    let evenly = Arc::new(move |a0: i32| evenly_group.evenly(a0));
    #[derive(Clone)]
    struct SizesGroup {}
    impl SizesGroup {
        fn sizes(n: i32) -> Result<Arc<String>, Infallible> {
            if n <= 0 {
                Ok(Arc::new(".".to_string()))
            } else {
                Ok(Arc::new(format!(
                    "{n}{}",
                    temper_core::into_ok(SizesGroup::sizes(n.wrapping_sub(1)))
                )))
            }
        }
    }
    let sizes = Arc::new(move |a0: i32| SizesGroup::sizes(a0));
    #[derive(Clone)]
    struct PassedGroup {}
    impl PassedGroup {
        fn passed(x: i32) -> i32 {
            if x <= 1 {
                x
            } else {
                apply_to(
                    Arc::new(move |a0: i32| PassedGroup::passed(a0)),
                    x.wrapping_sub(2),
                )
            }
        }
    }
    let passed = Arc::new(move |a0: i32| PassedGroup::passed(a0));
    Arc::new(format!(
        "{} {} {} {}",
        temper_core::into_ok(evenly(6)),
        temper_core::into_ok(evenly(3)),
        temper_core::into_ok(sizes(3)),
        passed(7)
    ))
}

/// Parameters: `n`.
pub(crate) type IntCheck = Arc<dyn Fn(i32) -> bool + Send + Sync>;

pub(crate) fn check_of(
    maybe: Option<Arc<dyn Fn(i32) -> Result<bool, Infallible> + Send + Sync>>,
) -> IntCheck {
    if let Some(maybe) = &maybe {
        let f = maybe.clone();
        Arc::new(move |a0: i32| temper_core::into_ok(f(a0)))
    } else {
        Arc::new(move |n: i32| n > 5)
    }
}

pub(crate) fn same<T: Clone + Send + Sync + 'static>(x: T) -> T {
    x.clone()
}

pub(crate) fn picked_here(c: bool) -> bool {
    let held: IntCheck = if c {
        Arc::new(move |n: i32| n < 0)
    } else {
        Arc::new(move |n: i32| n > 0)
    };
    held(-1)
}

struct ClimberStruct {
    limit: i32,
}

#[derive(Clone)]
pub(crate) struct Climber(Arc<ClimberStruct>);

impl Climber {
    pub fn new(limit: i32) -> Climber {
        Climber(Arc::new(ClimberStruct { limit }))
    }

    pub fn scaled(&self, x: i32) -> i32 {
        x.wrapping_mul(self.0.limit)
    }

    pub fn evens(&self) -> Arc<String> {
        #[derive(Clone)]
        struct DescendGroup {
            this: Climber,
        }
        impl DescendGroup {
            fn descend(&self, n: i32) -> Result<i32, Infallible> {
                if n <= self.this.0.limit {
                    Ok(0)
                } else {
                    Ok(temper_core::into_ok(self.descend(n.wrapping_sub(2))).wrapping_add(1))
                }
            }
        }
        let descend_group = DescendGroup { this: self.clone() };
        let descend = Arc::new(move |a0: i32| descend_group.descend(a0));
        Arc::new(format!(
            "{} {}",
            temper_core::into_ok(descend(10)),
            temper_core::listed::join(
                &temper_core::into_ok(temper_core::listed::try_map::<_, _, Infallible>(
                    &Arc::new(vec![5, 7]),
                    &*descend,
                )),
                Arc::new(",".to_string()),
                &(|n: i32| Arc::new(n.to_string())),
            )
        ))
    }

    pub fn odds(&self, from: i32) -> i32 {
        #[derive(Clone)]
        struct AscendGroup {
            this: Climber,
        }
        impl AscendGroup {
            fn ascend(&self, n: i32) -> i32 {
                if n >= self.this.0.limit {
                    n
                } else {
                    self.ascend(n.wrapping_add(2))
                }
            }
        }
        let ascend_group = AscendGroup { this: self.clone() };
        let ascend = Arc::new(move |a0: i32| ascend_group.ascend(a0));
        ascend(from)
    }

    pub fn ping(&self, k: i32) -> i32 {
        #[derive(Clone)]
        struct PingedGroup {
            this: Climber,
        }
        impl PingedGroup {
            fn pinged(&self, j: i32) -> i32 {
                if j <= 0 {
                    self.this.0.limit
                } else {
                    self.ponged(j.wrapping_sub(1))
                }
            }

            fn ponged(&self, j: i32) -> i32 {
                self.pinged(j.wrapping_sub(1)).wrapping_add(temper_core::ListedTrait::get(
                    &temper_core::listed::map(&Arc::new(vec![1]), &*{
                        let this = self.this.clone();
                        Arc::new(move |x: i32| this.scaled(x))
                    }),
                    0,
                ))
            }
        }
        let pinged_group = PingedGroup { this: self.clone() };
        let pinged = Arc::new(move |a0: i32| pinged_group.pinged(a0));
        pinged(k)
    }
}

temper_core::impl_any_value_trait!(Climber, []);

static VOIDED: RwLock<Option<i32>> = RwLock::new(None);

pub(crate) fn voided() -> i32 {
    crate::support::initialized(|| *VOIDED.read().unwrap())
}

pub(crate) fn bumped_by(n: i32) -> i32 {
    crate::support::initialized(|| {
        let mut voided = VOIDED.write().unwrap();
        *voided = Some((*voided)?.wrapping_add(n));
        Some(())
    });
    n
}

pub(crate) trait NamedTrait:
    temper_core::AsAnyValue + temper_core::AnyValueTrait + Send + Sync
{
    #[allow(dead_code)]
    fn clone_boxed(&self) -> Named;

    fn name(&self) -> Arc<String>;
}

#[derive(Clone)]
pub(crate) struct Named(Arc<dyn NamedTrait>);

impl Named {
    pub fn new(selfish: impl NamedTrait + 'static) -> Named {
        Named(Arc::new(selfish))
    }
}

impl NamedTrait for Named {
    fn clone_boxed(&self) -> Named {
        NamedTrait::clone_boxed(&*self.0)
    }

    fn name(&self) -> Arc<String> {
        NamedTrait::name(&*self.0)
    }
}

temper_core::impl_any_value_trait_for_interface!(Named);

impl std::ops::Deref for Named {
    type Target = dyn NamedTrait;

    fn deref(&self) -> &Self::Target {
        &*self.0
    }
}

struct DogStruct {
    name: Arc<String>,
}

#[derive(Clone)]
pub(crate) struct Dog(Arc<DogStruct>);

impl Dog {
    pub fn new(name: impl ToArcString) -> Dog {
        let name = name.to_arc_string();
        Dog(Arc::new(DogStruct { name }))
    }

    pub fn name(&self) -> Arc<String> {
        self.0.name.clone()
    }
}

impl NamedTrait for Dog {
    fn clone_boxed(&self) -> Named {
        Named::new(self.clone())
    }

    fn name(&self) -> Arc<String> {
        self.name()
    }
}

temper_core::impl_any_value_trait!(Dog, [Named]);

/// Parameters: `b`.
pub(crate) type Flip<A, B> = Arc<dyn Fn(B) -> A + Send + Sync>;

/// Parameters: `x`.
pub(crate) type Namer<T> = Arc<dyn Fn(T) -> Arc<String> + Send + Sync>;

pub(crate) fn flipped(f: Flip<i32, Arc<String>>) -> i32 {
    f(Arc::new("abc".to_string()))
}

#[allow(clippy::extra_unused_type_parameters)]
pub(crate) fn tagged<T: Clone + Send + Sync + 'static>(
    t: Arc<dyn Fn(i32) -> i32 + Send + Sync>,
) -> i32 {
    t(1)
}

pub(crate) fn name_with<T: NamedTrait + Clone + Send + Sync + 'static>(
    n: Namer<T>,
    x: T,
) -> Arc<String> {
    Arc::new(format!("{}/{}", n(x.clone()), NamedTrait::name(&x)))
}

struct TagBoxStruct {}

#[derive(Clone)]
pub(crate) struct TagBox(Arc<TagBoxStruct>);

impl TagBox {
    pub fn new() -> TagBox {
        TagBox(Arc::new(TagBoxStruct {}))
    }

    #[allow(clippy::extra_unused_type_parameters)]
    pub fn run<T: Clone + Send + Sync + 'static>(
        &self,
        t: Arc<dyn Fn(i32) -> i32 + Send + Sync>,
    ) -> i32 {
        t(2)
    }
}

temper_core::impl_any_value_trait!(TagBox, []);

pub(crate) fn specialized() {
    let longs: temper_core::List<i64> = Arc::new(vec![1, 2, 3]);
    let halves: temper_core::List<f64> = Arc::new(vec![0.5, 1.5]);
    let counts: temper_core::List<i32> = Arc::new(vec![3, 1, 2]);
    let by_float: temper_core::Map<Arc<String>, f64> = temper_core::Map::new(Arc::new(vec![
        (Arc::new("a".to_string()), 1.5),
        (Arc::new("b".to_string()), 2.5),
    ]));
    let by_long: temper_core::Map<Arc<String>, i64> =
        temper_core::Map::new(Arc::new(vec![(Arc::new("a".to_string()), 1)]));
    let by_int: temper_core::Map<i32, i32> = temper_core::Map::new(Arc::new(vec![(1, 2)]));
    let add_d: Arc<dyn Fn(f64, f64) -> Result<f64, Infallible> + Send + Sync> =
        Arc::new(move |a: f64, x: f64| Ok(a + x));
    let add_i: Arc<dyn Fn(i32, i32) -> Result<i32, Infallible> + Send + Sync> =
        Arc::new(move |a: i32, x: i32| Ok(a.wrapping_add(x)));
    let add_l: Arc<dyn Fn(i64, i64) -> Result<i64, Infallible> + Send + Sync> =
        Arc::new(move |a: i64, x: i64| Ok(a.wrapping_add(x)));
    let down_l: Arc<dyn Fn(i64, i64) -> Result<i32, Infallible> + Send + Sync> =
        Arc::new(move |a: i64, b: i64| {
            if a < b {
                Ok(1)
            } else if a > b {
                Ok(-1)
            } else {
                Ok(0)
            }
        });
    println!(
        "accumulated {} {} {} {} {} {} {} {}",
        temper_core::float64::to_string(temper_core::into_ok(
            temper_core::listed::try_reduce_from::<_, _, Infallible>(&halves, 1.0, &*add_d),
        )),
        temper_core::into_ok(temper_core::listed::try_reduce_from::<_, _, Infallible>(
            &counts,
            0,
            &*add_i,
        )),
        temper_core::into_ok(temper_core::listed::try_reduce::<_, Infallible>(
            &longs,
            &*add_l,
        )),
        temper_core::float64::to_string(temper_core::into_ok(add_d(1.0, 2.0))),
        temper_core::into_ok(add_i(1, 2)),
        temper_core::into_ok(add_l(1, 2)),
        temper_core::ListedTrait::get(
            &temper_core::into_ok(temper_core::listed::try_sorted::<_, Infallible>(
                &longs,
                &*down_l,
            )),
            0,
        ),
        temper_core::into_ok(down_l(1, 2))
    );
    let sunk: Arc<RwLock<Arc<String>>> = Arc::new(RwLock::new(Arc::new(String::new())));
    let sink_d: Arc<dyn Fn(f64) -> Result<(), Infallible> + Send + Sync> = {
        let sunk = sunk.clone();
        Arc::new(move |x: f64| {
            *sunk.write().unwrap() = Arc::new(format!(
                "{} d{}",
                temper_core::read_locked(&sunk),
                temper_core::float64::to_string(x)
            ));
            Ok(())
        })
    };
    let sink_i: Arc<dyn Fn(i32) -> Result<(), Infallible> + Send + Sync> = {
        let sunk = sunk.clone();
        Arc::new(move |x: i32| {
            *sunk.write().unwrap() = Arc::new(format!("{} i{x}", temper_core::read_locked(&sunk)));
            Ok(())
        })
    };
    let sink_l: Arc<dyn Fn(i64) -> Result<(), Infallible> + Send + Sync> = {
        let sunk = sunk.clone();
        Arc::new(move |x: i64| {
            *sunk.write().unwrap() = Arc::new(format!("{} l{x}", temper_core::read_locked(&sunk)));
            Ok(())
        })
    };
    let see_d: Arc<dyn Fn(Arc<String>, f64) -> Result<(), Infallible> + Send + Sync> = {
        let sunk = sunk.clone();
        Arc::new(move |k: Arc<String>, v: f64| {
            *sunk.write().unwrap() = Arc::new(format!(
                "{} {k}{}",
                temper_core::read_locked(&sunk),
                temper_core::float64::to_string(v)
            ));
            Ok(())
        })
    };
    let see_i: Arc<dyn Fn(i32, i32) -> Result<(), Infallible> + Send + Sync> = {
        let sunk = sunk.clone();
        Arc::new(move |k: i32, v: i32| {
            *sunk.write().unwrap() =
                Arc::new(format!("{} {k}:{v}", temper_core::read_locked(&sunk)));
            Ok(())
        })
    };
    let see_l: Arc<dyn Fn(Arc<String>, i64) -> Result<(), Infallible> + Send + Sync> = {
        let sunk = sunk.clone();
        Arc::new(move |k: Arc<String>, v: i64| {
            *sunk.write().unwrap() =
                Arc::new(format!("{} {k}{v}", temper_core::read_locked(&sunk)));
            Ok(())
        })
    };
    {
        let length = temper_core::ListedTrait::len(&halves);
        let mut i: i32 = 0;
        while i < length {
            let item = temper_core::ListedTrait::get(&halves, i);
            i = i.wrapping_add(1);
            temper_core::into_ok(sink_d(item));
        }
    }
    {
        let length = temper_core::ListedTrait::len(&counts);
        let mut i: i32 = 0;
        while i < length {
            let item = temper_core::ListedTrait::get(&counts, i);
            i = i.wrapping_add(1);
            temper_core::into_ok(sink_i(item));
        }
    }
    {
        let length = temper_core::ListedTrait::len(&longs);
        let mut i: i32 = 0;
        while i < length {
            let item = temper_core::ListedTrait::get(&longs, i);
            i = i.wrapping_add(1);
            temper_core::into_ok(sink_l(item));
        }
    }
    temper_core::into_ok(temper_core::mapped::try_for_each::<_, _, Infallible>(
        &by_float,
        &*see_d,
    ));
    temper_core::into_ok(temper_core::mapped::try_for_each::<_, _, Infallible>(
        &by_int,
        &*see_i,
    ));
    temper_core::into_ok(temper_core::mapped::try_for_each::<_, _, Infallible>(
        &by_long,
        &*see_l,
    ));
    temper_core::into_ok(sink_d(9.5));
    temper_core::into_ok(sink_i(9));
    temper_core::into_ok(sink_l(9));
    temper_core::into_ok(see_d(Arc::new("z".to_string()), 0.5));
    temper_core::into_ok(see_i(7, 8));
    temper_core::into_ok(see_l(Arc::new("y".to_string()), 4));
    println!("consumed{}", temper_core::read_locked(&sunk));
    let mix_d: Arc<dyn Fn(f64, f64) -> Result<f64, Infallible> + Send + Sync> =
        Arc::new(move |k: f64, v: f64| Ok(k * v));
    let mix_i: Arc<dyn Fn(i32, i32) -> Result<i32, Infallible> + Send + Sync> =
        Arc::new(move |k: i32, v: i32| Ok(k.wrapping_add(v)));
    let mix_l: Arc<dyn Fn(i64, i64) -> Result<i64, Infallible> + Send + Sync> =
        Arc::new(move |k: i64, v: i64| Ok(k.wrapping_sub(v)));
    let to_d: Arc<dyn Fn(Arc<String>, f64) -> Result<f64, Infallible> + Send + Sync> =
        Arc::new(move |_k: Arc<String>, v: f64| Ok(v * 2.0));
    let to_i: Arc<dyn Fn(Arc<String>, i64) -> Result<i32, Infallible> + Send + Sync> =
        Arc::new(move |_k: Arc<String>, _v: i64| Ok(7));
    let to_l: Arc<dyn Fn(Arc<String>, i64) -> Result<i64, Infallible> + Send + Sync> =
        Arc::new(move |_k: Arc<String>, v: i64| Ok(v.wrapping_add(1)));
    println!(
        "entries {} {} {} {} {} {} {} {} {} {}",
        temper_core::float64::to_string(temper_core::into_ok(mix_d(2.0, 1.5))),
        temper_core::into_ok(mix_i(1, 2)),
        temper_core::into_ok(mix_l(5, 2)),
        temper_core::ListedTrait::get(
            &temper_core::into_ok(
                temper_core::mapped::try_to_list_with::<_, _, _, Infallible>(&by_int, &*mix_i),
            ),
            0,
        ),
        temper_core::float64::to_string(temper_core::ListedTrait::get(
            &temper_core::into_ok(
                temper_core::mapped::try_to_list_with::<_, _, _, Infallible>(&by_float, &*to_d),
            ),
            1,
        )),
        temper_core::ListedTrait::get(
            &temper_core::into_ok(
                temper_core::mapped::try_to_list_with::<_, _, _, Infallible>(&by_long, &*to_i),
            ),
            0,
        ),
        temper_core::ListedTrait::get(
            &temper_core::into_ok(
                temper_core::mapped::try_to_list_with::<_, _, _, Infallible>(&by_long, &*to_l),
            ),
            0,
        ),
        temper_core::float64::to_string(temper_core::into_ok(to_d(Arc::new("k".to_string()), 1.0))),
        temper_core::into_ok(to_i(Arc::new("k".to_string()), 1)),
        temper_core::into_ok(to_l(Arc::new("k".to_string()), 1))
    );
    let m_dd: Arc<dyn Fn(f64) -> Result<f64, Infallible> + Send + Sync> =
        Arc::new(move |x: f64| Ok(x * 2.0));
    let m_di: Arc<dyn Fn(f64) -> Result<i32, Infallible> + Send + Sync> =
        Arc::new(move |x: f64| {
            if temper_core::float64::cmp(x, 1.0) > 0 {
                Ok(1)
            } else {
                Ok(0)
            }
        });
    let m_dl: Arc<dyn Fn(f64) -> Result<i64, Infallible> + Send + Sync> =
        Arc::new(move |_x: f64| Ok(2));
    let m_id: Arc<dyn Fn(i32) -> Result<f64, Infallible> + Send + Sync> =
        Arc::new(move |x: i32| Ok(x as f64 * 0.25));
    let m_ii: Arc<dyn Fn(i32) -> Result<i32, Infallible> + Send + Sync> =
        Arc::new(move |x: i32| Ok(x.wrapping_mul(10)));
    let m_il: Arc<dyn Fn(i32) -> Result<i64, Infallible> + Send + Sync> =
        Arc::new(move |x: i32| Ok(x as i64));
    let m_ld: Arc<dyn Fn(i64) -> Result<f64, Infallible> + Send + Sync> =
        Arc::new(move |_x: i64| Ok(0.25));
    let m_li: Arc<dyn Fn(i64) -> Result<i32, Infallible> + Send + Sync> =
        Arc::new(move |_x: i64| Ok(4));
    let m_ll: Arc<dyn Fn(i64) -> Result<i64, Infallible> + Send + Sync> =
        Arc::new(move |x: i64| Ok(x.wrapping_mul(3)));
    let m_do: Arc<dyn Fn(f64) -> Result<Arc<String>, Infallible> + Send + Sync> =
        Arc::new(move |x: f64| Ok(Arc::new(format!("d{}", temper_core::float64::to_string(x)))));
    let m_io: Arc<dyn Fn(i32) -> Result<Arc<String>, Infallible> + Send + Sync> =
        Arc::new(move |x: i32| Ok(Arc::new(format!("i{x}"))));
    let m_lo: Arc<dyn Fn(i64) -> Result<Arc<String>, Infallible> + Send + Sync> =
        Arc::new(move |x: i64| Ok(Arc::new(format!("l{x}"))));
    let m_od: Arc<dyn Fn(Arc<String>) -> Result<f64, Infallible> + Send + Sync> =
        Arc::new(move |_s: Arc<String>| Ok(1.0));
    let m_oi: Arc<dyn Fn(Arc<String>) -> Result<i32, Infallible> + Send + Sync> =
        Arc::new(move |_s: Arc<String>| Ok(5));
    let m_ol: Arc<dyn Fn(Arc<String>) -> Result<i64, Infallible> + Send + Sync> =
        Arc::new(move |_s: Arc<String>| Ok(9));
    println!(
        "mapped {} {} {} {} {} {} {} {} {}",
        temper_core::float64::to_string(temper_core::ListedTrait::get(
            &temper_core::into_ok(temper_core::listed::try_map::<_, _, Infallible>(
                &halves,
                &*m_dd,
            )),
            1,
        )),
        temper_core::ListedTrait::get(
            &temper_core::into_ok(temper_core::listed::try_map::<_, _, Infallible>(
                &halves,
                &*m_di,
            )),
            1,
        ),
        temper_core::ListedTrait::get(
            &temper_core::into_ok(temper_core::listed::try_map::<_, _, Infallible>(
                &halves,
                &*m_dl,
            )),
            0,
        ),
        temper_core::float64::to_string(temper_core::ListedTrait::get(
            &temper_core::into_ok(temper_core::listed::try_map::<_, _, Infallible>(
                &counts,
                &*m_id,
            )),
            0,
        )),
        temper_core::ListedTrait::get(
            &temper_core::into_ok(temper_core::listed::try_map::<_, _, Infallible>(
                &counts,
                &*m_ii,
            )),
            1,
        ),
        temper_core::ListedTrait::get(
            &temper_core::into_ok(temper_core::listed::try_map::<_, _, Infallible>(
                &counts,
                &*m_il,
            )),
            2,
        ),
        temper_core::float64::to_string(temper_core::ListedTrait::get(
            &temper_core::into_ok(temper_core::listed::try_map::<_, _, Infallible>(
                &longs,
                &*m_ld,
            )),
            0,
        )),
        temper_core::ListedTrait::get(
            &temper_core::into_ok(temper_core::listed::try_map::<_, _, Infallible>(
                &longs,
                &*m_li,
            )),
            0,
        ),
        temper_core::ListedTrait::get(
            &temper_core::into_ok(temper_core::listed::try_map::<_, _, Infallible>(
                &longs,
                &*m_ll,
            )),
            2,
        )
    );
    println!(
        "mapped {} {} {} {} {} {}",
        temper_core::ListedTrait::get(
            &temper_core::into_ok(temper_core::listed::try_map::<_, _, Infallible>(
                &halves,
                &*m_do,
            )),
            0,
        ),
        temper_core::ListedTrait::get(
            &temper_core::into_ok(temper_core::listed::try_map::<_, _, Infallible>(
                &counts,
                &*m_io,
            )),
            0,
        ),
        temper_core::ListedTrait::get(
            &temper_core::into_ok(temper_core::listed::try_map::<_, _, Infallible>(
                &longs,
                &*m_lo,
            )),
            0,
        ),
        temper_core::float64::to_string(temper_core::ListedTrait::get(
            &temper_core::into_ok(temper_core::listed::try_map::<_, _, Infallible>(
                &Arc::new(vec![Arc::new("s".to_string())]),
                &*m_od,
            )),
            0,
        )),
        temper_core::ListedTrait::get(
            &temper_core::into_ok(temper_core::listed::try_map::<_, _, Infallible>(
                &Arc::new(vec![Arc::new("s".to_string())]),
                &*m_oi,
            )),
            0,
        ),
        temper_core::ListedTrait::get(
            &temper_core::into_ok(temper_core::listed::try_map::<_, _, Infallible>(
                &Arc::new(vec![Arc::new("s".to_string())]),
                &*m_ol,
            )),
            0,
        )
    );
    println!(
        "mapped {} {} {} {} {} {} {} {} {} {} {} {} {} {} {}",
        temper_core::float64::to_string(temper_core::into_ok(m_dd(1.0))),
        temper_core::into_ok(m_di(0.5)),
        temper_core::into_ok(m_dl(0.5)),
        temper_core::float64::to_string(temper_core::into_ok(m_id(2))),
        temper_core::into_ok(m_ii(2)),
        temper_core::into_ok(m_il(2)),
        temper_core::float64::to_string(temper_core::into_ok(m_ld(1))),
        temper_core::into_ok(m_li(1)),
        temper_core::into_ok(m_ll(2)),
        temper_core::into_ok(m_do(1.5)),
        temper_core::into_ok(m_io(2)),
        temper_core::into_ok(m_lo(3)),
        temper_core::float64::to_string(temper_core::into_ok(m_od(Arc::new("s".to_string())))),
        temper_core::into_ok(m_oi(Arc::new("s".to_string()))),
        temper_core::into_ok(m_ol(Arc::new("s".to_string())))
    );
    let p_d: Arc<dyn Fn(f64) -> Result<bool, Infallible> + Send + Sync> =
        Arc::new(move |x: f64| Ok(temper_core::float64::cmp(x, 1.0) < 0));
    let p_i: Arc<dyn Fn(i32) -> Result<bool, Infallible> + Send + Sync> =
        Arc::new(move |x: i32| Ok(x > 1));
    let p_l: Arc<dyn Fn(i64) -> Result<bool, Infallible> + Send + Sync> =
        Arc::new(move |n: i64| Ok(n > 1));
    let s_b: Arc<dyn Fn() -> Result<bool, Infallible> + Send + Sync> = Arc::new(move || Ok(true));
    let s_d: Arc<dyn Fn() -> Result<f64, Infallible> + Send + Sync> = Arc::new(move || Ok(0.5));
    let s_i: Arc<dyn Fn() -> Result<i32, Infallible> + Send + Sync> = Arc::new(move || Ok(3));
    let s_l: Arc<dyn Fn() -> Result<i64, Infallible> + Send + Sync> = Arc::new(move || Ok(7));
    let maybe_l: Option<Arc<dyn Fn(i64) -> Result<bool, Infallible> + Send + Sync>> =
        Some(p_l.clone());
    let no_l: Option<Arc<dyn Fn(i64) -> Result<bool, Infallible> + Send + Sync>> = None;
    println!(
        "tested {} {} {} {} {} {} {} {} {} {} {} {}",
        temper_core::ListedTrait::len(&temper_core::into_ok(
            temper_core::listed::try_filter::<_, Infallible>(&halves, &*p_d),
        )),
        temper_core::ListedTrait::len(&temper_core::into_ok(
            temper_core::listed::try_filter::<_, Infallible>(&counts, &*p_i),
        )),
        temper_core::ListedTrait::len(&temper_core::into_ok(
            temper_core::listed::try_filter::<_, Infallible>(&longs, &*p_l),
        )),
        temper_core::into_ok(p_d(0.5)),
        temper_core::into_ok(p_i(1)),
        temper_core::into_ok(p_l(2)),
        temper_core::into_ok(s_b()),
        temper_core::float64::to_string(temper_core::into_ok(s_d())),
        temper_core::into_ok(s_i()),
        temper_core::into_ok(s_l()),
        temper_core::ListedTrait::len(&temper_core::into_ok(
            temper_core::listed::try_filter::<_, Infallible>(
                &longs,
                &*(if let Some(maybe_l) = &maybe_l {
                    maybe_l.clone()
                } else {
                    Arc::new(move |_n: i64| Ok(true))
                }),
            ),
        )),
        temper_core::ListedTrait::len(&temper_core::into_ok(
            temper_core::listed::try_filter::<_, Infallible>(
                &longs,
                &*(if let Some(no_l) = &no_l {
                    no_l.clone()
                } else {
                    Arc::new(move |_n: i64| Ok(true))
                }),
            ),
        ))
    );
}
