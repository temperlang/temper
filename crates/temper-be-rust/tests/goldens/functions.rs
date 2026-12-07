use std::sync::{Arc, OnceLock, RwLock};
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
                    temper_core::SafeGenerator::from_fn({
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
                    })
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
            let entries: temper_core::List<Arc<String>> = temper_core::mapped_to_list_with(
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
                Arc::new(move |n: i32| Arc::new(format!("#{n}"))),
            );
            let bumped =
                list_first_through(Arc::new(vec![3]), Arc::new(move |n: i32| n.wrapping_add(1)));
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
                kept(ns(), Arc::new(move |n: i32| n.wrapping_rem(2) == 1));
            let down: temper_core::List<i32> =
                ordered(ns(), Arc::new(move |a: i32, b: i32| b.wrapping_sub(a)));
            let sum = summed(ns(), Arc::new(move |a: i32, n: i32| a.wrapping_add(n)));
            let pairs: temper_core::List<Arc<String>> = shown(
                named(),
                Arc::new(move |k: Arc<String>, v: i32| Arc::new(format!("{k}{v}"))),
            );
            let reversed: Arc<dyn Fn(i32, i32) -> i32 + Send + Sync> = Arc::new(backwards);
            let via_order = reversed.clone();
            let back: temper_core::List<i32> = ordered(ns(), via_order.clone());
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
            let consume: Arc<dyn Fn(i32) + Send + Sync> = Arc::new(move |n: i32| {
                crate::support::initialized(|| {
                    let mut consumed = CONSUMED.write().unwrap();
                    *consumed = Some((*consumed)?.wrapping_add(n));
                    Some(())
                });
            });
            let maybe_double = if positive(1) {
                Some(doubler.clone())
            } else {
                None
            };
            if maybe_double.is_some() {
                println!(
                    "module {} {} {} {}",
                    positive(2),
                    doubler(3),
                    maybe_double.as_ref().unwrap()(4),
                    maybe_double.as_ref().unwrap()(5)
                );
            }
            consume(1);
            consume(2);
            let shown_as: Arc<dyn Fn(i32) -> Arc<String> + Send + Sync> =
                Arc::new(move |n: i32| Arc::new(format!("n{n}")));
            let plus_one: Arc<dyn Fn(i32) -> i32 + Send + Sync> = Arc::new(add_one);
            let cmp: Arc<dyn Fn(i32, i32) -> i32 + Send + Sync> =
                Arc::new(move |a: i32, b: i32| a.wrapping_sub(b));
            println!(
                "applied {} {} {} {} {} {} {} {}",
                positive(-1),
                doubler(6),
                consumed(),
                shown_as(7),
                applied(plus_one.clone(), 8),
                plus_one(9),
                cmp(1, 2),
                tiny_or_not(Some(
                    Arc::new(move |x: f64| temper_core::float64::cmp(x, 1.0) < 0),
                ))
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
            WIDE_SUM
                .set(Arc::new(
                    move |a1: i32, a2: i32, a3: i32, a4: i32, a5: i32, a6: i32, a7: i32, a8: i32, a9: i32, a10: i32, a11: i32, a12: i32, a13: i32, a14: i32, a15: i32, a16: i32, a17: i32| {
                        a1.wrapping_add(a2)
                            .wrapping_add(a3)
                            .wrapping_add(a4)
                            .wrapping_add(a5)
                            .wrapping_add(a6)
                            .wrapping_add(a7)
                            .wrapping_add(a8)
                            .wrapping_add(a9)
                            .wrapping_add(a10)
                            .wrapping_add(a11)
                            .wrapping_add(a12)
                            .wrapping_add(a13)
                            .wrapping_add(a14)
                            .wrapping_add(a15)
                            .wrapping_add(a16)
                            .wrapping_add(a17)
                    },
                ))
                .unwrap_or_else(|_| panic!());
            println!(
                "solved {} {} {} {}",
                temper_core::ListedTrait::get(&solved_shown, 1),
                solved_local(),
                temper_core::ListedTrait::get(&marked, 0),
                wide_sum()(1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17)
            );
            SELF_CALLED
                .set(
                    Arc::new(move |n: i32| n <= 0 || !self_called()(n.wrapping_sub(1))),
                )
                .unwrap_or_else(|_| panic!());
            ODD_AT_TOP
                .set(
                    Arc::new(move |n: i32| n != 0 && even_at_top()(n.wrapping_sub(1))),
                )
                .unwrap_or_else(|_| panic!());
            EVEN_AT_TOP
                .set(
                    Arc::new(move |n: i32| n == 0 || odd_at_top()(n.wrapping_sub(1))),
                )
                .unwrap_or_else(|_| panic!());
            println!(
                "itself {} {} {} {} {}",
                self_called()(4),
                self_called()(3),
                even_at_top()(4),
                odd_at_top()(3),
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
            Ok(())
        })
        .clone()
}

#[allow(dead_code)]
pub(crate) type Counter = Arc<dyn Fn() -> i32 + Send + Sync>;

#[allow(dead_code)]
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
    body: Arc<dyn Fn() -> temper_core::SafeGenerator<()> + Send + Sync>,
) {
    let g: temper_core::SafeGenerator<()> = body();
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
    let mut d: i32;
    if x == 0 {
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
        d = down(3);
    } else {
        return -1;
    }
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
    f: Arc<dyn Fn(T) -> O + Send + Sync>,
) -> O {
    let ls = ls.to_list();
    f(temper_core::ListedTrait::get(&ls, 0))
}

#[allow(dead_code)]
pub(crate) type Step = Arc<dyn Fn(i32) -> i32 + Send + Sync>;

#[allow(dead_code)]
pub(crate) type Mapping<A, B> = Arc<dyn Fn(A) -> B + Send + Sync>;

pub(crate) fn kept(
    xs: impl temper_core::ToList<i32>,
    keep: Arc<dyn Fn(i32) -> bool + Send + Sync>,
) -> temper_core::List<i32> {
    let xs = xs.to_list();
    temper_core::listed::filter(&xs, &*keep)
}

pub(crate) fn ordered(
    xs: impl temper_core::ToList<i32>,
    order: Arc<dyn Fn(i32, i32) -> i32 + Send + Sync>,
) -> temper_core::List<i32> {
    let xs = xs.to_list();
    temper_core::listed::sorted(&xs, &*order)
}

pub(crate) fn summed(
    xs: impl temper_core::ToList<i32>,
    add: Arc<dyn Fn(i32, i32) -> i32 + Send + Sync>,
) -> i32 {
    let xs = xs.to_list();
    temper_core::listed::reduce_from(&xs, 0, &*add)
}

pub(crate) fn shown(
    m: temper_core::Map<Arc<String>, i32>,
    show: Arc<dyn Fn(Arc<String>, i32) -> Arc<String> + Send + Sync>,
) -> temper_core::List<Arc<String>> {
    temper_core::mapped_to_list_with(&m, &*show)
}

pub(crate) fn visited(
    m: temper_core::Map<Arc<String>, i32>,
    see: Arc<dyn Fn(Arc<String>, i32) + Send + Sync>,
) {
    temper_core::MappedTrait::for_each(&m, &*see);
}

#[allow(dead_code)]
pub(crate) type IntOrder = Arc<dyn Fn(i32, i32) -> i32 + Send + Sync>;

pub(crate) fn backwards(a: i32, b: i32) -> i32 {
    b.wrapping_sub(a)
}

#[allow(dead_code)]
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
    f: Arc<dyn Fn(f64) -> f64 + Send + Sync>,
) -> temper_core::List<f64> {
    let xs = xs.to_list();
    temper_core::listed::map(&xs, &*f)
}

pub(crate) fn size_all(
    xs: impl temper_core::ToList<Arc<String>>,
    f: Arc<dyn Fn(Arc<String>) -> i32 + Send + Sync>,
) -> temper_core::List<i32> {
    let xs = xs.to_list();
    temper_core::listed::map(&xs, &*f)
}

pub(crate) fn name_all(
    xs: impl temper_core::ToList<i32>,
    f: Arc<dyn Fn(i32) -> Arc<String> + Send + Sync>,
) -> temper_core::List<Arc<String>> {
    let xs = xs.to_list();
    temper_core::listed::map(&xs, &*f)
}

pub(crate) fn halve_all(
    xs: impl temper_core::ToList<i32>,
    f: Arc<dyn Fn(i32) -> f64 + Send + Sync>,
) -> temper_core::List<f64> {
    let xs = xs.to_list();
    temper_core::listed::map(&xs, &*f)
}

pub(crate) fn map_twice<T: Clone + Send + Sync + 'static>(
    f: Arc<dyn Fn(T) -> T + Send + Sync>,
    x: T,
) -> T {
    f(f(x.clone()))
}

pub(crate) fn scaler(k: f64) -> Arc<dyn Fn(f64) -> f64 + Send + Sync> {
    Arc::new(move |x: f64| x * k)
}

pub(crate) fn bump_with(n: i32, f: Option<Arc<dyn Fn(i32) -> i32 + Send + Sync>>) -> i32 {
    let f: Arc<dyn Fn(i32) -> i32 + Send + Sync> = f.unwrap_or_else(|| Arc::new(add_one));
    f(n)
}

pub(crate) fn or_never(
    maybe: Option<Arc<dyn Fn(f64) -> bool + Send + Sync>>,
) -> Arc<dyn Fn(f64) -> bool + Send + Sync> {
    if let Some(maybe) = &maybe {
        maybe.clone()
    } else {
        Arc::new(move |_x: f64| false)
    }
}

pub(crate) fn primitive_roles() {
    let incr: Arc<dyn Fn(i32) -> i32 + Send + Sync> = Arc::new(add_one);
    let double_it: Arc<dyn Fn(f64) -> f64 + Send + Sync> = scaler(2.0);
    let wide: Arc<dyn Fn(i64) -> i64 + Send + Sync> = Arc::new(move |n: i64| n.wrapping_mul(3));
    let tiny: Arc<dyn Fn(f64) -> bool + Send + Sync> =
        Arc::new(move |x: f64| temper_core::float64::cmp(x, 1.0) < 0);
    let three: Arc<dyn Fn() -> i32 + Send + Sync> = Arc::new(move || 3);
    let half: Arc<dyn Fn() -> f64 + Send + Sync> = Arc::new(move || 0.5);
    let yes: Arc<dyn Fn() -> bool + Send + Sync> = Arc::new(move || true);
    let tally: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
    let count: Arc<dyn Fn(i32) + Send + Sync> = {
        let tally = tally.clone();
        Arc::new(move |n: i32| {
            *tally.write().unwrap() = temper_core::read_locked(&tally).wrapping_add(n);
        })
    };
    let times: Arc<dyn Fn(f64, f64) -> f64 + Send + Sync> = Arc::new(move |a: f64, x: f64| a * x);
    let keyed: Arc<dyn Fn(Arc<String>, i32) -> i32 + Send + Sync> =
        Arc::new(move |_k: Arc<String>, v: i32| v.wrapping_mul(10));
    let notes: Arc<RwLock<Arc<String>>> = Arc::new(RwLock::new(Arc::new(String::new())));
    let note: Arc<dyn Fn(Arc<String>, i32) + Send + Sync> = {
        let notes = notes.clone();
        Arc::new(move |k: Arc<String>, v: i32| {
            *notes.write().unwrap() =
                Arc::new(format!("{}{k}{v}", temper_core::read_locked(&notes)));
        })
    };
    let floats: temper_core::List<f64> = Arc::new(vec![0.5, 1.5, 2.0]);
    {
        let length = temper_core::ListedTrait::len(&ns());
        let mut i: i32 = 0;
        while i < length {
            let item = temper_core::ListedTrait::get(&ns(), i);
            i = i.wrapping_add(1);
            count(item);
        }
    }
    temper_core::MappedTrait::for_each(&named(), &*note);
    let scaled: temper_core::List<f64> = scale_all(floats.clone(), double_it.clone());
    let sizes: temper_core::List<i32> = size_all(
        Arc::new(vec![Arc::new("ab".to_string()), Arc::new("c".to_string())]),
        Arc::new(move |s: Arc<String>| {
            if s.as_str() == "c" {
                1
            } else {
                2
            }
        }),
    );
    let names: temper_core::List<Arc<String>> = name_all(
        Arc::new(vec![1, 2]),
        Arc::new(move |n: i32| Arc::new(format!("n{n}"))),
    );
    let halves: temper_core::List<f64> =
        halve_all(Arc::new(vec![1, 3]), Arc::new(move |n: i32| n as f64 * 0.5));
    println!(
        "primitive {} {} {} {} {} {} {} {}",
        temper_core::float64::to_string(temper_core::ListedTrait::get(&scaled, 2)),
        temper_core::ListedTrait::get(&sizes, 0),
        temper_core::ListedTrait::get(&names, 1),
        temper_core::float64::to_string(temper_core::ListedTrait::get(&halves, 1)),
        map_twice(incr.clone(), 3),
        temper_core::float64::to_string(map_twice(double_it.clone(), 1.5)),
        apply_to(incr.clone(), 1),
        wide(2)
    );
    println!(
        "primitive {} {} {} {} {} {} {} {}",
        temper_core::ListedTrait::len(&temper_core::listed::filter(&floats, &*tiny)),
        three(),
        temper_core::float64::to_string(half()),
        yes(),
        temper_core::read_locked(&tally),
        temper_core::float64::to_string(temper_core::listed::reduce_from(&floats, 1.0, &*times)),
        temper_core::ListedTrait::get(&temper_core::mapped_to_list_with(&named(), &*keyed), 1),
        temper_core::read_locked(&notes)
    );
    let scalers: temper_core::List<Arc<dyn Fn(f64) -> f64 + Send + Sync>> =
        Arc::new(vec![double_it.clone(), scaler(3.0)]);
    let maybe_tiny: Option<Arc<dyn Fn(f64) -> bool + Send + Sync>> = Some(tiny.clone());
    let tiny_again: Arc<dyn Fn(f64) -> bool + Send + Sync> = or_never(maybe_tiny.clone());
    let kept: temper_core::List<f64> = temper_core::listed::filter(
        &floats,
        &*(if let Some(maybe_tiny) = &maybe_tiny {
            maybe_tiny.clone()
        } else {
            Arc::new(move |_x: f64| true)
        }),
    );
    println!(
        "held {} {} {} {} {} {} {} {}",
        temper_core::float64::to_string(temper_core::ListedTrait::get(&scalers, 1)(2.0)),
        temper_core::float64::to_string(temper_core::ListedTrait::get(
            &scale_all(floats.clone(), temper_core::ListedTrait::get(&scalers, 0)),
            1,
        )),
        bump_with(1, None),
        bump_with(2, Some(incr.clone())),
        tiny_again(0.5),
        temper_core::ListedTrait::len(&temper_core::listed::filter(&floats, &*tiny_again)),
        or_never(None)(0.5),
        temper_core::ListedTrait::len(&kept)
    );
    let checks: temper_core::List<Arc<dyn Fn(f64) -> bool + Send + Sync>> = Arc::new(vec![
        if let Some(maybe_tiny) = &maybe_tiny {
            maybe_tiny.clone()
        } else {
            Arc::new(move |_x: f64| true)
        },
        tiny.clone(),
    ]);
    let bumps: temper_core::List<Arc<dyn Fn(i32) -> i32 + Send + Sync>> =
        Arc::new(vec![Arc::new(move |x: i32| x.wrapping_add(1))]);
    println!(
        "listed {} {} {}",
        temper_core::ListedTrait::get(&checks, 0)(0.5),
        temper_core::ListedTrait::len(&temper_core::listed::filter(
            &floats,
            &*temper_core::ListedTrait::get(&checks, 1),
        )),
        temper_core::ListedTrait::get(&bumps, 0)(2)
    );
}

#[allow(dead_code)]
pub(crate) type Pred = Arc<dyn Fn(i32) -> bool + Send + Sync>;

static CONSUMED: RwLock<Option<i32>> = RwLock::new(None);

pub(crate) fn consumed() -> i32 {
    crate::support::initialized(|| *CONSUMED.read().unwrap())
}

pub(crate) fn applied<T: Clone + Send + Sync + 'static>(
    f: Arc<dyn Fn(T) -> T + Send + Sync>,
    x: T,
) -> T {
    f(x.clone())
}

pub(crate) fn tiny_or_not(p: Option<Arc<dyn Fn(f64) -> bool + Send + Sync>>) -> bool {
    if let Some(p) = &p {
        p(0.5)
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

pub type Wide =
    Arc<dyn Fn(i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32, i32) -> i32 + Send + Sync>;

static WIDE_SUM: OnceLock<Wide> = OnceLock::new();

pub fn wide_sum() -> Wide {
    crate::support::initialized(|| WIDE_SUM.get()).clone()
}

static SELF_CALLED: OnceLock<Arc<dyn Fn(i32) -> bool + Send + Sync>> = OnceLock::new();

pub(crate) fn self_called() -> Arc<dyn Fn(i32) -> bool + Send + Sync> {
    crate::support::initialized(|| SELF_CALLED.get()).clone()
}

static ODD_AT_TOP: OnceLock<Arc<dyn Fn(i32) -> bool + Send + Sync>> = OnceLock::new();

pub(crate) fn odd_at_top() -> Arc<dyn Fn(i32) -> bool + Send + Sync> {
    crate::support::initialized(|| ODD_AT_TOP.get()).clone()
}

static EVEN_AT_TOP: OnceLock<Arc<dyn Fn(i32) -> bool + Send + Sync>> = OnceLock::new();

pub(crate) fn even_at_top() -> Arc<dyn Fn(i32) -> bool + Send + Sync> {
    crate::support::initialized(|| EVEN_AT_TOP.get()).clone()
}

pub(crate) fn self_referring() -> Arc<String> {
    let step: i32 = 2;
    #[derive(Clone)]
    struct EvenlyGroup {
        step: i32,
    }
    impl EvenlyGroup {
        fn evenly(&self, n: i32) -> bool {
            let step = self.step;
            n == 0 || n > 0 && self.evenly(n.wrapping_sub(step))
        }
    }
    let evenly_group = EvenlyGroup { step };
    let evenly = Arc::new(move |a0: i32| evenly_group.evenly(a0));
    #[derive(Clone)]
    struct SizesGroup {}
    impl SizesGroup {
        fn sizes(n: i32) -> Arc<String> {
            if n <= 0 {
                Arc::new(".".to_string())
            } else {
                Arc::new(format!("{n}{}", SizesGroup::sizes(n.wrapping_sub(1))))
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
        evenly(6),
        evenly(3),
        sizes(3),
        passed(7)
    ))
}

#[allow(dead_code)]
pub(crate) type IntCheck = Arc<dyn Fn(i32) -> bool + Send + Sync>;

pub(crate) fn check_of(maybe: Option<Arc<dyn Fn(i32) -> bool + Send + Sync>>) -> IntCheck {
    if let Some(maybe) = &maybe {
        maybe.clone()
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
