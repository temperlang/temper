use std::sync::{Arc, OnceLock, RwLock};

pub(crate) fn init() -> temper_core::Result<()> {
    static INIT_ONCE: OnceLock<temper_core::Result<()>> = OnceLock::new();
    INIT_ONCE
        .get_or_init(|| {
            constant_capture(Arc::new(vec![1, 2, 3]), 1);
            constant_capture_nested(Arc::new(vec![1, 2, 3]), 1);
            mutable_capture(Arc::new(vec![1, 2, 3]));
            mutable_capture_nested(Arc::new(vec![1, 2, 3]));
            thresh(Arc::new(vec![4, 5, 6]), 4);
            thresh2(Arc::new(vec![4, 5, 6]), 4);
            self_recursion(Arc::new(vec![1, 2, 3]));
            self_recursion_nested(Arc::new(vec![1, 2, 3]));
            mutual_recursion(Arc::new(vec![1, 2, 3]));
            println!("sumTallies = {}", sum_tallies(1));
            println!(
                "pickOf = {}",
                pick_of(
                    Arc::new("a".to_string()),
                    Arc::new("b".to_string()),
                    Arc::new("c".to_string()),
                    1,
                )
            );
            println!("kinds = {}", kinds(2));
            println!(
                "last = {}",
                Trio::new(
                    Arc::new("x".to_string()),
                    Arc::new("y".to_string()),
                    Arc::new("z".to_string()),
                )
                .last()
            );
            let hub: Hub<i32> = Hub::new();
            let _items: temper_core::ListBuilder<i32> = gather_handlers(hub.clone());
            hub.action_performed(1);
            Ok(())
        })
        .clone()
}

pub(crate) fn show(x: impl temper_core::ToListed<i32>) -> Arc<String> {
    let x = x.to_listed();
    let s: temper_core::ListBuilder<Arc<String>> = temper_core::listed::new_builder();
    temper_core::listed::add(&s, Arc::new("[".to_string()), None);
    let mut c = Arc::new(String::new());
    {
        let mut i: i32 = 0;
        while i < temper_core::ListedTrait::len(&*x) {
            temper_core::listed::add(&s, c.clone(), None);
            temper_core::listed::add(
                &s,
                Arc::new(temper_core::ListedTrait::get(&*x, i).to_string()),
                None,
            );
            c = Arc::new(", ".to_string());
            i = i.wrapping_add(1);
        }
    }
    temper_core::listed::add(&s, Arc::new("]".to_string()), None);
    temper_core::listed::join(&s, Arc::new(String::new()), &(|v: Arc<String>| v.clone()))
}

pub(crate) fn nest_block<T: Clone + Send + Sync + 'static>(
    b: Arc<dyn Fn() -> T + Send + Sync>,
) -> T {
    b()
}

pub(crate) type BlockBody = Arc<dyn Fn() + Send + Sync>;

pub(crate) fn nest_block_void(b: BlockBody) {
    b();
}

pub(crate) fn constant_capture(x: impl temper_core::ToListed<i32>, a: i32) {
    let x = x.to_listed();
    let b = a.wrapping_mul(1);
    let out: temper_core::List<i32> = temper_core::listed::map(&*x, &(|n: i32| n.wrapping_add(b)));
    println!("constantCapture = {}", show(out.clone()));
}

pub(crate) fn constant_capture_nested(x: impl temper_core::ToListed<i32>, a: i32) {
    let x = x.to_listed();
    let b = a.wrapping_mul(1);
    let out: temper_core::List<i32> = nest_block({
        let x = x.clone();
        Arc::new(move || temper_core::listed::map(&*x, &(|n: i32| n.wrapping_add(b))))
    });
    println!("constantCaptureNested = {}", show(out.clone()));
}

pub(crate) fn mutable_capture(x: impl temper_core::ToListed<i32>) {
    let x = x.to_listed();
    let sum: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
    let out: temper_core::List<i32> = temper_core::listed::map(
        &*x,
        &(|n: i32| {
            *sum.write().unwrap() = temper_core::read_locked(&sum).wrapping_add(n);
            temper_core::read_locked(&sum)
        }),
    );
    println!(
        "mutableCapture = {}; sum={}",
        show(out.clone()),
        temper_core::read_locked(&sum)
    );
}

pub(crate) fn mutable_capture_nested(x: impl temper_core::ToListed<i32>) {
    let x = x.to_listed();
    let sum: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
    let out: temper_core::List<i32> = nest_block({
        let x = x.clone();
        let sum = sum.clone();
        Arc::new(move || {
            temper_core::listed::map(
                &*x,
                &(|n: i32| {
                    *sum.write().unwrap() = temper_core::read_locked(&sum).wrapping_add(n);
                    temper_core::read_locked(&sum)
                }),
            )
        })
    });
    println!(
        "mutableCaptureNested = {}; sum={}",
        show(out.clone()),
        temper_core::read_locked(&sum)
    );
}

pub fn thresh(values: impl temper_core::ToListed<i32>, value: i32) {
    let values = values.to_listed();
    let value: Arc<RwLock<i32>> = Arc::new(RwLock::new(value));
    *value.write().unwrap() = temper_core::read_locked(&value).wrapping_add(1);
    let result: temper_core::List<i32> =
        temper_core::listed::filter(&*values, &(|it: i32| it > temper_core::read_locked(&value)));
    println!("thresh length = {}", temper_core::ListedTrait::len(&result));
}

pub fn thresh2(values: impl temper_core::ToListed<i32>, value: i32) {
    let values = values.to_listed();
    let value: Arc<RwLock<i32>> = Arc::new(RwLock::new(value));
    *value.write().unwrap() = temper_core::read_locked(&value).wrapping_add(1);
    let result: temper_core::List<i32> =
        temper_core::listed::filter(&*values, &(|it: i32| it > temper_core::read_locked(&value)));
    println!(
        "thresh2 length = {}",
        temper_core::ListedTrait::len(&result)
    );
}

pub(crate) fn self_recursion(x: impl temper_core::ToList<i32>) {
    let x = x.to_list();
    #[derive(Clone)]
    struct MapperGroup {
        x: temper_core::List<i32>,
    }
    impl MapperGroup {
        fn mapper(&self, i: i32, out: temper_core::ListBuilder<i32>) {
            let x = self.x.clone();
            if i < temper_core::ListedTrait::len(&x) {
                temper_core::listed::add(
                    &out,
                    temper_core::ListedTrait::get(&x, i).wrapping_mul(2),
                    None,
                );
                self.mapper(i.wrapping_add(1), out.clone());
            }
        }
    }
    let mapper_group = MapperGroup { x: x.clone() };
    let mapper =
        Arc::new(move |a0: i32, a1: temper_core::ListBuilder<i32>| mapper_group.mapper(a0, a1));
    let out: temper_core::ListBuilder<i32> = temper_core::listed::new_builder();
    mapper(0, out.clone());
    println!("selfRecursion = {}", show(out.clone()));
}

pub(crate) fn self_recursion_nested(x: impl temper_core::ToList<i32>) {
    let x = x.to_list();
    #[derive(Clone)]
    struct MapperGroup {
        x: temper_core::List<i32>,
    }
    impl MapperGroup {
        fn mapper(&self, i: i32, out: temper_core::ListBuilder<i32>) {
            let x = self.x.clone();
            nest_block_void({
                let x = x.clone();
                let mapper = {
                    let group = self.clone();
                    Arc::new(move |a0: i32, a1: temper_core::ListBuilder<i32>| group.mapper(a0, a1))
                };
                let out = out.clone();
                Arc::new(move || {
                    if i < temper_core::ListedTrait::len(&x) {
                        temper_core::listed::add(
                            &out,
                            temper_core::ListedTrait::get(&x, i).wrapping_mul(2),
                            None,
                        );
                        mapper(i.wrapping_add(1), out.clone());
                    }
                })
            });
        }
    }
    let mapper_group = MapperGroup { x: x.clone() };
    let mapper =
        Arc::new(move |a0: i32, a1: temper_core::ListBuilder<i32>| mapper_group.mapper(a0, a1));
    let out2: temper_core::ListBuilder<i32> = temper_core::listed::new_builder();
    mapper(0, out2.clone());
    println!("selfRecursionNested = {}", show(out2.clone()));
}

pub(crate) fn mutual_recursion(x: impl temper_core::ToList<i32>) {
    let x = x.to_list();
    #[derive(Clone)]
    struct WalkerGroup {
        x: temper_core::List<i32>,
    }
    impl WalkerGroup {
        fn walker(&self, i: i32, out: temper_core::ListBuilder<i32>) {
            let x = self.x.clone();
            if i < temper_core::ListedTrait::len(&x) {
                self.putter(i, out.clone());
            }
        }

        fn putter(&self, i: i32, out: temper_core::ListBuilder<i32>) {
            let x = self.x.clone();
            temper_core::listed::add(
                &out,
                temper_core::ListedTrait::get(&x, i).wrapping_mul(2),
                None,
            );
            self.walker(i.wrapping_add(1), out.clone());
        }
    }
    let walker_group = WalkerGroup { x: x.clone() };
    let walker =
        Arc::new(move |a0: i32, a1: temper_core::ListBuilder<i32>| walker_group.walker(a0, a1));
    let out: temper_core::ListBuilder<i32> = temper_core::listed::new_builder();
    walker(0, out.clone());
    println!("mutualRecursion = {}", show(out.clone()));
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
}

temper_core::impl_any_value_trait!(Tally, []);

pub(crate) fn sum_tallies(n: i32) -> i32 {
    let add = Arc::new(move |a: Tally, b: Tally, c: Tally| {
        Tally::new(a.0.n.wrapping_add(b.0.n).wrapping_add(c.0.n))
    });
    let scale = Arc::new(move |a: Tally, k: i32, b: Tally| {
        Tally::new(a.0.n.wrapping_add(b.0.n).wrapping_mul(k))
    });
    add(
        Tally::new(n),
        scale(Tally::new(n), 2, Tally::new(n)),
        Tally::new(n),
    )
    .0
    .n
}

pub(crate) fn pick_of<T: Clone + Send + Sync + 'static>(a: T, b: T, c: T, i: i32) -> T {
    let pick = Arc::new(move |x: T, y: T, z: T| {
        if i == 0 {
            x.clone()
        } else if i == 1 {
            y.clone()
        } else {
            z.clone()
        }
    });
    pick(a.clone(), b.clone(), c.clone())
}

pub(crate) fn kinds(n: i32) -> Arc<String> {
    let out: temper_core::ListBuilder<Arc<String>> = temper_core::listed::new_builder();
    let describe = Arc::new(move |a: i64, b: bool, c: Option<i32>| {
        Arc::new(format!("{a} {b} {}", c.unwrap_or(-1)))
    });
    let weigh = Arc::new(move |s: Arc<String>, i: i32, d: f64| {
        i as f64 * d + temper_core::string::count_between(&s, 0usize, s.len()) as f64
    });
    let joins_to = Arc::new(move |a: Arc<String>, b: Arc<String>, c: Arc<String>| {
        format!("{a}{b}").as_str() == c.as_str()
    });
    let note = {
        let out = out.clone();
        Arc::new(move |a: Arc<String>, b: i32, c: f64| {
            temper_core::listed::add(
                &out,
                Arc::new(format!("{a}{b}:{}", temper_core::float64::to_string(c))),
                None,
            );
        })
    };
    let note_two = {
        let out = out.clone();
        Arc::new(move |a: Arc<String>, k: i32| {
            temper_core::listed::add(&out, Arc::new(format!("{a}{k}")), None);
        })
    };
    note(
        Arc::new("w".to_string()),
        n,
        weigh(Arc::new("ab".to_string()), n, 0.5),
    );
    note_two(Arc::new("k".to_string()), n);
    Arc::new(format!(
        "{} {} {}",
        describe(1234567890123, n > 1, None),
        joins_to(
            Arc::new("a".to_string()),
            Arc::new("b".to_string()),
            Arc::new("ab".to_string()),
        ),
        temper_core::listed::join(
            &out,
            Arc::new(" ".to_string()),
            &(|x: Arc<String>| x.clone()),
        )
    ))
}

struct TrioStruct<T: Clone + Send + Sync + 'static> {
    a: T,
    b: T,
    c: T,
}

#[derive(Clone)]
pub(crate) struct Trio<T: Clone + Send + Sync + 'static>(Arc<TrioStruct<T>>);

impl<T: Clone + Send + Sync + 'static> Trio<T> {
    pub fn new(a: T, b: T, c: T) -> Trio<T> {
        Trio(Arc::new(TrioStruct { a, b, c }))
    }

    pub fn last(&self) -> T {
        let pick = Arc::new(move |_x: T, _y: T, z: T| z.clone());
        pick(self.0.a.clone(), self.0.b.clone(), self.0.c.clone())
    }
}

temper_core::impl_any_value_trait!(Trio<T>, []);

/// Parameters: `item`.
pub(crate) type Handler<T> = Arc<dyn Fn(T) + Send + Sync>;

struct HubStruct<T: Clone + Send + Sync + 'static> {
    handlers: temper_core::ListBuilder<Handler<T>>,
}

#[derive(Clone)]
pub(crate) struct Hub<T: Clone + Send + Sync + 'static>(Arc<HubStruct<T>>);

impl<T: Clone + Send + Sync + 'static> Hub<T> {
    pub fn new() -> Hub<T> {
        Hub(Arc::new(HubStruct {
            handlers: temper_core::listed::new_builder(),
        }))
    }

    pub fn on_action(&self, handler: Handler<T>) {
        temper_core::listed::add(&self.0.handlers, handler.clone(), None);
    }

    pub fn action_performed(&self, item: T) {
        let mut i: i32 = 0;
        while i < temper_core::ListedTrait::len(&self.0.handlers) {
            temper_core::ListedTrait::get(&self.0.handlers, i)(item.clone());
            i = i.wrapping_add(1);
        }
    }
}

temper_core::impl_any_value_trait!(Hub<T>, []);

pub(crate) fn gather_handlers(hub: Hub<i32>) -> temper_core::ListBuilder<i32> {
    let items: temper_core::ListBuilder<i32> = temper_core::listed::new_builder();
    {
        let mut i: i32 = 0;
        while i < 3 {
            let i2 = i;
            hub.on_action({
                let items = items.clone();
                Arc::new(move |item: i32| {
                    temper_core::listed::add(&items, item.wrapping_add(i2), None);
                })
            });
            i = i.wrapping_add(1);
        }
    }
    items.clone()
}
