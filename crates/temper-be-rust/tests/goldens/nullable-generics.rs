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
                Holder::new(Empty::new()),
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
            println!("{top} {below}");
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
