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
                    let subject5 = either_or::<i32>(None, None);
                    subject5.unwrap_or(-1)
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
                    let subject6 = or_else::<Arc<String>>(None, Some(Arc::new("y".to_string())));
                    subject6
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
                    let subject7 = or_else::<i32>(None, Some(2));
                    subject7.unwrap_or(-1)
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
                "{} {} {} {} {}",
                label(Tin::new()),
                label_via::<Tin, Tin>(Tin::new()),
                maybe_label::<Tin>(None),
                maybe_label(Some(Tin::new())),
                same_tin(Tin::new(), Tin::new())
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
            let maybes: temper_core::List<Option<Arc<String>>> =
                list_of2::<Option<Arc<String>>>(None, Some(Arc::new("a".to_string())));
            println!(
                "{} {} {} {}",
                temper_core::ListedTrait::len(&maybes),
                {
                    let subject8 = last_of(maybes.clone());
                    subject8
                        .clone()
                        .unwrap_or_else(|| Arc::new("null".to_string()))
                },
                {
                    let subject9 = last_of(list_of2::<Option<i32>>(Some(1), None));
                    subject9.unwrap_or(-1)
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
                    let subject10 = relay(temper_core::ListedTrait::get(&firsts, 0));
                    subject10
                        .clone()
                        .unwrap_or_else(|| Arc::new("null".to_string()))
                },
                {
                    let subject11 = relay(temper_core::ListedTrait::get(&firsts, 1));
                    subject11
                        .clone()
                        .unwrap_or_else(|| Arc::new("null".to_string()))
                },
                temper_core::ListedTrait::get(&firsts, 1).is_none()
            );
            println!("{}", {
                let subject12 = either_or(
                    first_or_null::<Arc<String>>(Arc::new(vec![])),
                    first_or_null(Arc::new(vec![Arc::new("q".to_string())])),
                );
                subject12
                    .clone()
                    .unwrap_or_else(|| Arc::new("null".to_string()))
            });
            let boxed: Box<Option<Arc<String>>> = Box::new(None);
            let inner_box: Box<Option<Arc<String>>> =
                Box::new(first_or_null(Arc::new(vec![Arc::new("r".to_string())])));
            let boxed_box: Box<Box<Option<Arc<String>>>> = Box::new(inner_box.clone());
            println!(
                "{} {}",
                {
                    let subject13 = boxed.get();
                    subject13
                        .clone()
                        .unwrap_or_else(|| Arc::new("null".to_string()))
                },
                {
                    let subject14 = boxed_box.get().get();
                    subject14
                        .clone()
                        .unwrap_or_else(|| Arc::new("null".to_string()))
                }
            );
            let no_string = None;
            println!(
                "{} {} {}",
                {
                    let subject15 =
                        with_default(Some(Arc::new("a".to_string())), no_string.clone());
                    subject15
                        .clone()
                        .unwrap_or_else(|| Arc::new("null".to_string()))
                },
                {
                    let subject16 = with_default(
                        Some(Arc::new("a".to_string())),
                        Some(Arc::new("b".to_string())),
                    );
                    subject16
                        .clone()
                        .unwrap_or_else(|| Arc::new("null".to_string()))
                },
                {
                    let subject17 = with_default(Some(Arc::new("a".to_string())), None);
                    subject17
                        .clone()
                        .unwrap_or_else(|| Arc::new("null".to_string()))
                }
            );
            println!(
                "{} {}",
                {
                    let subject18 = with_default::<i32>(Some(1), None);
                    subject18.unwrap_or(-1)
                },
                {
                    let subject19 = with_default(Some(Arc::new("c".to_string())), None);
                    subject19
                        .clone()
                        .unwrap_or_else(|| Arc::new("null".to_string()))
                }
            );
            let dd: temper_core::List<Arc<String>> = pair_with(Arc::new("d".to_string()), None);
            let de: temper_core::List<Arc<String>> =
                pair_with(Arc::new("d".to_string()), Some(Arc::new("e".to_string())));
            println!(
                "{}{} {}{}",
                temper_core::ListedTrait::get(&dd, 0),
                temper_core::ListedTrait::get(&dd, 1),
                temper_core::ListedTrait::get(&de, 0),
                temper_core::ListedTrait::get(&de, 1)
            );
            let cells: temper_core::List<Cell<i32>> =
                Arc::new(vec![Cell::new(Some(0)), Cell::new(Some(1))]);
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
                    let subject20 = temper_core::ListedTrait::get(&cells, 1).held();
                    subject20.unwrap_or(-1)
                },
                temper_core::ListedTrait::len(&held_now),
                {
                    let subject21 = either_int(None, Some(3));
                    subject21.unwrap_or(-1)
                },
                {
                    let subject22 = last_of(list_of2::<Option<i32>>(Some(2), None));
                    subject22.unwrap_or(-1)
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

    #[allow(clippy::should_implement_trait)]
    pub fn eq(&self, other: Tin) -> bool {
        self.size() == other.size()
    }
}

impl std::fmt::Display for Tin {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.to_string())
    }
}

impl PartialEq for Tin {
    fn eq(&self, other: &Tin) -> bool {
        Tin::eq(self, other.clone())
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

pub(crate) fn same_tin<U: Clone + Send + Sync + 'static + Into<Tin>>(tin: Tin, u: U) -> bool {
    tin == Into::<Tin>::into(u.clone())
}

pub(crate) fn or_null(w: Option<impl ToArcString>) -> Arc<String> {
    let w = w.map(|x| x.to_arc_string());
    w.clone().unwrap_or_else(|| Arc::new("null".to_string()))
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
