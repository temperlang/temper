use std::convert::Infallible;
use std::sync::{Arc, OnceLock, RwLock};

pub(crate) fn init() -> temper_core::Result<()> {
    static INIT_ONCE: OnceLock<temper_core::Result<()>> = OnceLock::new();
    INIT_ONCE
        .get_or_init(|| {
            let m: Arc<dyn Fn(Arc<String>) -> Result<Arc<String>, Infallible> + Send + Sync> =
                Arc::new(move |item: Arc<String>| Ok(identity(item.clone())));
            let op = Arc::new(move |x: i32| identity(x));
            let present: Arc<dyn Fn(i32) -> Result<bool, Infallible> + Send + Sync> =
                Arc::new(move |item: i32| Ok(is_present(Some(item))));
            let pairs2: Arc<
                dyn Fn(Arc<String>, i32) -> Result<(Arc<String>, i32),
                Infallible> + Send + Sync,
            > = Arc::new(move |key: Arc<String>, value: i32| Ok(pair_of(key.clone(), value)));
            let one: Arc<dyn Fn(i32) -> Result<temper_core::List<i32>, Infallible> + Send + Sync> =
                Arc::new(move |item: i32| Ok(single(item)));
            let none: Arc<
                dyn Fn() -> Result<temper_core::List<Arc<String>>,
                Infallible> + Send + Sync,
            > = Arc::new(move || Ok(nothing::<Arc<String>>()));
            let explicit: Arc<dyn Fn(i32) -> Result<i32, Infallible> + Send + Sync> =
                Arc::new(move |item: i32| Ok(identity(item)));
            let maybe: Option<Arc<dyn Fn(i32) -> Result<i32, Infallible> + Send + Sync>> =
                Some(Arc::new(move |item: i32| Ok(identity(item))));
            println!(
                "lets {} {} {} {} {} {} {} {}",
                temper_core::into_ok(m(Arc::new("a".to_string()))),
                op(1),
                temper_core::into_ok(present(2)),
                temper_core::into_ok(pairs2(Arc::new("k".to_string()), 3)).0,
                temper_core::ListedTrait::get(&temper_core::into_ok(one(4)), 0),
                temper_core::ListedTrait::len(&temper_core::into_ok(none())),
                temper_core::into_ok(explicit(5)),
                or_less(maybe.clone(), 6)
            );
            let holder = Holder::new(
                Arc::new(move |x: i32| identity(x)),
                Arc::new(move |x: Arc<String>| identity(x.clone())),
            );
            let ops: temper_core::List<IntOp> =
                Arc::new(vec![Arc::new(move |x: i32| identity(x)), op.clone()]);
            println!(
                "places {} {} {} {} {} {}",
                apply(Arc::new(move |x: i32| identity(x)), 7),
                (holder.0.op)(8),
                (holder.0.same)(Arc::new("h".to_string())),
                temper_core::ListedTrait::get(&ops, 0)(9),
                temper_core::into_ok(same_of::<i32>()(10)),
                twice(Arc::new(move |item: i32| Ok(identity(item))), 11)
            );
            OF_INT.set(same_of::<i32>()).unwrap_or_else(|_| panic!());
            let boxed: Arc<dyn Fn(i32) -> Result<i32, Infallible> + Send + Sync> =
                Box::new(4).self_mapper();
            let twin: Twin<i32> = Twin::new(of_int());
            let from_field: Arc<dyn Fn(i32) -> Result<i32, Infallible> + Send + Sync> =
                twin.0.f.clone();
            println!(
                "instantiated {} {} {} {} {} {}",
                temper_core::into_ok(of_int()(13)),
                temper_core::into_ok(boxed(14)),
                temper_core::into_ok((twin.0.f)(15)),
                temper_core::into_ok(from_field(16)),
                twice(same_of::<i32>(), 17),
                temper_core::float64::to_string(temper_core::into_ok(Box::new(2.5).self_mapper()(
                    1.5,
                )))
            );
            let ns: temper_core::List<i32> = Arc::new(vec![1, 2, 3]);
            let same: temper_core::List<i32> =
                temper_core::listed::map(&ns, &(|item: i32| identity(item)));
            let kept: temper_core::List<Arc<String>> = keep_all(Arc::new(vec![
                Arc::new("x".to_string()),
                Arc::new("y".to_string()),
            ]));
            let wrapped: temper_core::List<Box<i32>> =
                temper_core::listed::map(&ns, &(|item: i32| Boxes::wrap(item)));
            println!(
                "generic calls {} {} {}",
                temper_core::listed::join(
                    &same,
                    Arc::new(",".to_string()),
                    &(|n: i32| Arc::new(n.to_string())),
                ),
                temper_core::listed::join(
                    &kept,
                    Arc::new(",".to_string()),
                    &(|s: Arc<String>| s.clone()),
                ),
                temper_core::ListedTrait::get(&wrapped, 2).0.value
            );
            let s: Same<Arc<String>> = Arc::new(move |x: Arc<String>| identity(x.clone()));
            let back: Arc<dyn Fn(Arc<String>) -> Result<Arc<String>, Infallible> + Send + Sync> = {
                let f = s.clone();
                Arc::new(move |a0: Arc<String>| Ok(f(a0)))
            };
            let direct: Same<i32> = Arc::new(move |arg0: i32| identity(arg0));
            let inferred: Same<bool> = Arc::new(move |arg0: bool| identity(arg0));
            println!(
                "converted {} {} {}",
                temper_core::into_ok(back(Arc::new("b".to_string()))),
                direct(12),
                inferred(true)
            );
            let wrap: Arc<dyn Fn(i32) -> Result<Box<i32>, Infallible> + Send + Sync> =
                Arc::new(move |item: i32| Ok(Boxes::wrap(item)));
            let r#box: Box<Arc<String>> = Box::new(Arc::new("v".to_string()));
            let pairs: Arc<dyn Fn(i32) -> Result<(Arc<String>, i32), Infallible> + Send + Sync> = {
                let receiver: Box<Arc<String>> = r#box.clone();
                {
                    let receiver = receiver.clone();
                    Arc::new(move |item: i32| Ok(receiver.pair_with(item)))
                }
            };
            let pairer: Arc<dyn Fn(bool) -> Result<(Arc<String>, bool), Infallible> + Send + Sync> =
                r#box.pairer::<bool>();
            println!(
                "methods {} {} {}{} {} {} {} {}",
                temper_core::into_ok(wrap(13)).0.value,
                Boxes::wrap(14).0.value,
                temper_core::into_ok(pairs(15)).0,
                temper_core::into_ok(pairs(15)).1,
                r#box.pair_with(16).1,
                r#box
                    .mapped(Arc::new(move |item: Arc<String>| {
                        Ok(identity(item.clone()))
                    }))
                    .0
                    .value,
                temper_core::into_ok(r#box.self_mapper()(Arc::new("w".to_string()))),
                temper_core::into_ok(pairer(true)).1
            );
            nested_roles();
            Ok(())
        })
        .clone()
}

pub fn identity<T: Clone + Send + Sync + 'static>(x: T) -> T {
    x.clone()
}

pub fn is_present<T: Clone + Send + Sync + 'static>(x: Option<T>) -> bool {
    x.is_some()
}

pub(crate) fn pair_of<A: Clone + Send + Sync + 'static, B: Clone + Send + Sync + 'static>(
    a: A,
    b: B,
) -> (A, B) {
    (a.clone(), b.clone())
}

pub fn single<T: Clone + Send + Sync + 'static>(x: T) -> temper_core::List<T> {
    Arc::new(vec![x.clone()])
}

pub fn nothing<T: Clone + Send + Sync + 'static>() -> temper_core::List<T> {
    Arc::new(vec![])
}

/// Parameters: `x`.
pub(crate) type Same<T> = Arc<dyn Fn(T) -> T + Send + Sync>;

/// Parameters: `x`.
pub(crate) type IntOp = Arc<dyn Fn(i32) -> i32 + Send + Sync>;

struct BoxStruct<T: Clone + Send + Sync + 'static> {
    value: T,
}

#[derive(Clone)]
pub(crate) struct Box<T: Clone + Send + Sync + 'static>(Arc<BoxStruct<T>>);

impl<T: Clone + Send + Sync + 'static> Box<T> {
    pub fn new(value: T) -> Box<T> {
        Box(Arc::new(BoxStruct { value }))
    }

    pub fn pair_with<U: Clone + Send + Sync + 'static>(&self, other: U) -> (T, U) {
        (self.0.value.clone(), other.clone())
    }

    pub fn mapped<R: Clone + Send + Sync + 'static>(
        &self,
        f: Arc<dyn Fn(T) -> Result<R, Infallible> + Send + Sync>,
    ) -> Box<R> {
        Box::new(temper_core::into_ok(f(self.0.value.clone())))
    }

    pub fn self_mapper(&self) -> Arc<dyn Fn(T) -> Result<T, Infallible> + Send + Sync> {
        Arc::new(move |item: T| Ok(identity(item.clone())))
    }

    pub fn pairer<U: Clone + Send + Sync + 'static>(
        &self,
    ) -> Arc<dyn Fn(U) -> Result<(T, U), Infallible> + Send + Sync> {
        {
            let this = self.clone();
            Arc::new(move |item: U| Ok(this.pair_with(item.clone())))
        }
    }
}

temper_core::impl_any_value_trait!(Box<T>, []);

struct BoxesStruct {}

#[derive(Clone)]
pub(crate) struct Boxes(Arc<BoxesStruct>);

impl Boxes {
    #[allow(dead_code)]
    pub fn new() -> Boxes {
        Boxes(Arc::new(BoxesStruct {}))
    }

    pub fn wrap<U: Clone + Send + Sync + 'static>(x: U) -> Box<U> {
        Box::new(x.clone())
    }
}

temper_core::impl_any_value_trait!(Boxes, []);

struct HolderStruct {
    op: IntOp,
    same: Same<Arc<String>>,
}

#[derive(Clone)]
pub(crate) struct Holder(Arc<HolderStruct>);

impl Holder {
    pub fn new(op: IntOp, same: Same<Arc<String>>) -> Holder {
        Holder(Arc::new(HolderStruct { op, same }))
    }
}

temper_core::impl_any_value_trait!(Holder, []);

struct TwinStruct<T: Clone + Send + Sync + 'static> {
    f: Arc<dyn Fn(T) -> Result<T, Infallible> + Send + Sync>,
}

#[derive(Clone)]
pub(crate) struct Twin<T: Clone + Send + Sync + 'static>(Arc<TwinStruct<T>>);

impl<T: Clone + Send + Sync + 'static> Twin<T> {
    pub fn new(f: Arc<dyn Fn(T) -> Result<T, Infallible> + Send + Sync>) -> Twin<T> {
        Twin(Arc::new(TwinStruct { f }))
    }
}

temper_core::impl_any_value_trait!(Twin<T>, []);

pub(crate) fn apply(f: IntOp, x: i32) -> i32 {
    f(x)
}

pub(crate) fn twice<T: Clone + Send + Sync + 'static>(
    f: Arc<dyn Fn(T) -> Result<T, Infallible> + Send + Sync>,
    x: T,
) -> T {
    temper_core::into_ok(f(temper_core::into_ok(f(x.clone()))))
}

pub(crate) fn same_of<T: Clone + Send + Sync + 'static>(
) -> Arc<dyn Fn(T) -> Result<T, Infallible> + Send + Sync> {
    Arc::new(move |item: T| Ok(identity(item.clone())))
}

pub(crate) fn keep_all<T: Clone + Send + Sync + 'static>(
    xs: impl temper_core::ToList<T>,
) -> temper_core::List<T> {
    let xs = xs.to_list();
    let f: Arc<dyn Fn(T) -> Result<T, Infallible> + Send + Sync> =
        Arc::new(move |item: T| Ok(identity(item.clone())));
    temper_core::into_ok(temper_core::listed::try_map::<_, _, Infallible>(&xs, &*f))
}

pub(crate) fn or_less(
    f: Option<Arc<dyn Fn(i32) -> Result<i32, Infallible> + Send + Sync>>,
    x: i32,
) -> i32 {
    if let Some(f) = &f {
        temper_core::into_ok(f(x))
    } else {
        -1
    }
}

static OF_INT: OnceLock<Arc<dyn Fn(i32) -> Result<i32, Infallible> + Send + Sync>> =
    OnceLock::new();

pub(crate) fn of_int() -> Arc<dyn Fn(i32) -> Result<i32, Infallible> + Send + Sync> {
    crate::support::initialized(|| OF_INT.get()).clone()
}

pub(crate) fn incr(n: i32) -> i32 {
    n.wrapping_add(1)
}

pub(crate) fn lifted(f: Arc<dyn Fn(i32) -> Result<i32, Infallible> + Send + Sync>, x: i32) -> i32 {
    temper_core::into_ok(f(x))
}

pub(crate) fn maybe_of<T: Clone + Send + Sync + 'static>(
    keep: bool,
) -> Option<Arc<dyn Fn(T) -> Result<T, Infallible> + Send + Sync>> {
    if keep {
        Some(Arc::new(move |item: T| Ok(identity(item.clone()))))
    } else {
        None
    }
}

pub(crate) fn all_of<T: Clone + Send + Sync + 'static>(
) -> temper_core::List<Arc<dyn Fn(T) -> Result<T, Infallible> + Send + Sync>> {
    Arc::new(vec![
        Arc::new(move |item: T| Ok(identity(item.clone()))),
        Arc::new(move |item: T| Ok(identity(item.clone()))),
    ])
}

struct PackStruct<T: Clone + Send + Sync + 'static> {
    fs: temper_core::List<Arc<dyn Fn(T) -> Result<T, Infallible> + Send + Sync>>,
    last: RwLock<Option<Arc<dyn Fn(T) -> Result<T, Infallible> + Send + Sync>>>,
}

#[derive(Clone)]
pub(crate) struct Pack<T: Clone + Send + Sync + 'static>(Arc<PackStruct<T>>);

impl<T: Clone + Send + Sync + 'static> Pack<T> {
    pub fn new(
        fs: impl temper_core::ToList<Arc<dyn Fn(T) -> Result<T, Infallible> + Send + Sync>>,
        last: Option<Arc<dyn Fn(T) -> Result<T, Infallible> + Send + Sync>>,
    ) -> Pack<T> {
        let fs = fs.to_list();
        Pack(Arc::new(PackStruct {
            fs,
            last: RwLock::new(last),
        }))
    }

    pub fn last(&self) -> Option<Arc<dyn Fn(T) -> Result<T, Infallible> + Send + Sync>> {
        self.0.last.read().unwrap().clone()
    }
}

temper_core::impl_any_value_trait!(Pack<T>, []);

struct CellStruct<T: Clone + Send + Sync + 'static> {
    value: RwLock<T>,
}

#[derive(Clone)]
pub(crate) struct Cell<T: Clone + Send + Sync + 'static>(Arc<CellStruct<T>>);

impl<T: Clone + Send + Sync + 'static> Cell<T> {
    pub fn new(value: T) -> Cell<T> {
        Cell(Arc::new(CellStruct {
            value: RwLock::new(value),
        }))
    }

    pub fn value(&self) -> T {
        self.0.value.read().unwrap().clone()
    }
}

temper_core::impl_any_value_trait!(Cell<T>, []);

#[allow(dead_code)]
/// Parameters: `f`.
pub(crate) type IntLift =
    Arc<dyn Fn(Arc<dyn Fn(i32) -> Result<i32, Infallible> + Send + Sync>) -> i32 + Send + Sync>;

pub(crate) fn nested_roles() {
    let plus: Arc<dyn Fn(i32) -> Result<i32, Infallible> + Send + Sync> =
        Arc::new(|a0: i32| Ok(incr(a0)));
    let ops: temper_core::List<Arc<dyn Fn(i32) -> Result<i32, Infallible> + Send + Sync>> =
        Arc::new(vec![
            plus.clone(),
            of_int(),
            Arc::new(|a0: i32| Ok(incr(a0))),
        ]);
    let first: Arc<dyn Fn(i32) -> Result<i32, Infallible> + Send + Sync> =
        temper_core::ListedTrait::get(&ops, 0);
    let by_name: temper_core::Map<
        Arc<String>,
        Arc<dyn Fn(i32) -> Result<i32, Infallible> + Send + Sync>,
    > = temper_core::Map::new(Arc::new(vec![
        (Arc::new("plus".to_string()), plus.clone()),
        (Arc::new("same".to_string()), of_int()),
    ]));
    let fallback: Arc<dyn Fn(i32) -> Result<i32, Infallible> + Send + Sync> =
        temper_core::MappedTrait::get_or(&by_name, Arc::new("none".to_string()), plus.clone());
    let from_list: temper_core::List<Arc<dyn Fn(i32) -> Result<i32, Infallible> + Send + Sync>> =
        all_of::<i32>();
    let maybe_int: Option<Arc<dyn Fn(i32) -> Result<i32, Infallible> + Send + Sync>> =
        maybe_of::<i32>(true);
    let none_int: Option<Arc<dyn Fn(i32) -> Result<i32, Infallible> + Send + Sync>> =
        maybe_of::<i32>(false);
    let mine: Option<Arc<dyn Fn(i32) -> Result<i32, Infallible> + Send + Sync>> =
        Some(plus.clone());
    let pack: Pack<i32> = Pack::new(Arc::new(vec![plus.clone()]), None);
    *pack.0.last.write().unwrap() = Some(plus.clone());
    let held: Box<Arc<dyn Fn(i32) -> Result<i32, Infallible> + Send + Sync>> =
        Box::new(plus.clone());
    let cell: Cell<Arc<dyn Fn(i32) -> Result<i32, Infallible> + Send + Sync>> = Cell::new(of_int());
    *cell.0.value.write().unwrap() = plus.clone();
    let lift: Arc<
        dyn Fn(Arc<dyn Fn(i32) -> Result<i32, Infallible> + Send + Sync>) -> Result<i32, Infallible> + Send + Sync,
    > = Arc::new(move |f: Arc<dyn Fn(i32) -> Result<i32, Infallible> + Send + Sync>| {
        Ok(temper_core::into_ok(f(30)))
    });
    let lift_named =
        Arc::new(move |f: Arc<dyn Fn(i32) -> Result<i32, Infallible> + Send + Sync>| {
            temper_core::into_ok(f(31))
        });
    let give: Arc<
        dyn Fn() -> Result<Arc<dyn Fn(i32) -> Result<i32, Infallible> + Send + Sync>, Infallible> + Send + Sync,
    > = {
        let plus = plus.clone();
        Arc::new(move || Ok(plus.clone()))
    };
    let ones: temper_core::List<i32> = temper_core::listed::map(
        &ops,
        &(|f: Arc<dyn Fn(i32) -> Result<i32, Infallible> + Send + Sync>| temper_core::into_ok(f(1))),
    );
    let mut total: i32 = 0;
    {
        let length = temper_core::ListedTrait::len(&ops);
        let mut i: i32 = 0;
        while i < length {
            let f: Arc<dyn Fn(i32) -> Result<i32, Infallible> + Send + Sync> =
                temper_core::ListedTrait::get(&ops, i);
            i = i.wrapping_add(1);
            total = total.wrapping_add(temper_core::into_ok(f(2)));
        }
    }
    println!(
        "nested {} {} {} {} {} {}",
        temper_core::into_ok(temper_core::ListedTrait::get(&ops, 1)(20)),
        temper_core::into_ok(first(21)),
        lifted(temper_core::ListedTrait::get(&ops, 2), 22),
        temper_core::into_ok(temper_core::MappedTrait::get_or(
            &by_name,
            Arc::new("plus".to_string()),
            of_int(),
        )(
            23,
        )),
        temper_core::into_ok(fallback(24)),
        temper_core::into_ok(temper_core::ListedTrait::get(&from_list, 0)(25))
    );
    println!(
        "nested {} {} {} {} {} {} {}",
        or_less(maybe_int.clone(), 26),
        or_less(none_int.clone(), 27),
        or_less(mine.clone(), 28),
        temper_core::into_ok(temper_core::ListedTrait::get(&pack.0.fs, 0)(29)),
        or_less(pack.last(), 30),
        temper_core::into_ok((held.0.value)(33)),
        lifted(held.0.value.clone(), 34)
    );
    println!(
        "nested {} {} {} {} {total} {} {}",
        temper_core::into_ok(lift(plus.clone())),
        lift_named(plus.clone()),
        temper_core::into_ok(temper_core::into_ok(give())(32)),
        temper_core::listed::join(
            &ones,
            Arc::new(",".to_string()),
            &(|n: i32| Arc::new(n.to_string())),
        ),
        temper_core::into_ok(cell.value()(35)),
        temper_core::into_ok(temper_core::ListedTrait::get(&single(plus.clone()), 0)(40))
    );
}
