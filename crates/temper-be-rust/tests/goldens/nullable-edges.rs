use std::sync::{Arc, OnceLock, RwLock};
use temper_core::ToArcString;

pub(crate) fn init() -> temper_core::Result<()> {
    static INIT_ONCE: OnceLock<temper_core::Result<()>> = OnceLock::new();
    INIT_ONCE
        .get_or_init(|| {
            let label = Label::new(None::<Arc<String>>);
            println!("{}", label.shown());
            *label.0.text.write().unwrap() = Some(Arc::new("hi".to_string()));
            println!("{}", label.shown());
            println!(
                "{} {} {}",
                same_float(Some(1.5), Some(1.5)),
                same_float(None, Some(0.0)),
                same_float(None, None)
            );
            println!(
                "{} {}",
                same_long(Some(2), Some(2)),
                same_long(Some(2), None)
            );
            println!(
                "{} {} {}",
                longer(Some("41")),
                longer(None::<Arc<String>>),
                longer(Some("x"))
            );
            println!(
                "{}",
                must(Some("ok")).unwrap_or_else(|_| Arc::new("bad".to_string()))
            );
            println!("{} {}", tried("7"), tried("x"));
            println!(
                "{} {}",
                first_code(Part::new(Code::new("a"))).unwrap_or(-1),
                first_code(Part::new(NoCode::new())).unwrap_or(-1)
            );
            let maybe: Option<temper_core::List<i32>> = if label.shown().as_str() == "hi" {
                Some(Arc::new(vec![4, 5, 6]))
            } else {
                None
            };
            println!(
                "counted {} {} {} {}",
                counted(
                    Some(Arc::new(vec![1, 2])),
                    Some(Arc::new(vec![Arc::new("a".to_string())])),
                ),
                counted(maybe.clone(), None::<temper_core::Listed<_>>),
                counted(None::<temper_core::List<_>>, None::<temper_core::Listed<_>>),
                counter(Arc::new(
                    move |ints: Option<temper_core::List<i32>>,
                          names: Option<temper_core::Listed<Arc<String>>>| {
                        counted(ints.clone(), names.clone())
                    },
                ))
            );
            BUILT
                .set(temper_core::listed::new_builder())
                .unwrap_or_else(|_| panic!());
            let extra: temper_core::ListBuilder<i32> =
                temper_core::ListedTrait::to_list_builder(&Arc::new(vec![9]));
            println!(
                "grown {} {} {} {}",
                grown(built(), None::<temper_core::ListBuilder<_>>),
                grown(built(), None::<temper_core::ListBuilder<_>>),
                grown(built(), Some(extra.clone())),
                grower(Arc::new(
                    move |b: temper_core::ListBuilder<i32>,
                          more: Option<temper_core::ListBuilder<i32>>| {
                        grown(b.clone(), more.clone())
                    },
                ))
            );
            println!(
                "picks {} {} {}",
                Picks::new(Some(Arc::new(vec![7]))).count(),
                Picks::new(None::<temper_core::List<_>>).count(),
                Picks::new(maybe.clone()).count()
            );
            let letters: temper_core::ListBuilder<Arc<String>> = temper_core::listed::new_builder();
            temper_core::listed::add(&letters, Arc::new("b".to_string()), None);
            println!(
                "passed {} {}",
                passed(
                    Some(Arc::new(vec![Arc::new("a".to_string())])),
                    Some(letters.clone()),
                    Arc::new(vec![Arc::new("c".to_string()), Arc::new("d".to_string())]),
                ),
                passed(
                    None::<temper_core::List<_>>,
                    None::<temper_core::ListBuilder<_>>,
                    Arc::new(vec![]),
                )
            );
            Ok(())
        })
        .clone()
}

struct LabelStruct {
    text: RwLock<Option<Arc<String>>>,
}

#[derive(Clone)]
pub struct Label(Arc<LabelStruct>);

impl Label {
    pub fn new(text: Option<impl ToArcString>) -> Label {
        let text = text.map(|x| x.to_arc_string());
        Label(Arc::new(LabelStruct {
            text: RwLock::new(text),
        }))
    }

    pub fn shown(&self) -> Arc<String> {
        let t = self.text();
        t.clone().unwrap_or_else(|| Arc::new("(none)".to_string()))
    }

    pub fn text(&self) -> Option<Arc<String>> {
        self.0.text.read().unwrap().clone()
    }

    pub fn set_text(&self, value: Option<Arc<String>>) {
        *self.0.text.write().unwrap() = value;
    }
}

temper_core::impl_any_value_trait!(Label, []);

pub(crate) fn same_float(a: Option<f64>, b: Option<f64>) -> bool {
    a.zip(b).map_or(a.is_none() && b.is_none(), |(a, b)| {
        temper_core::float64::cmp(a, b) == 0
    })
}

pub(crate) fn same_long(a: Option<i64>, b: Option<i64>) -> bool {
    a == b
}

pub(crate) fn must(s: Option<impl ToArcString>) -> temper_core::Result<Arc<String>> {
    let s = s.map(|x| x.to_arc_string());
    s.clone().ok_or_else(temper_core::Error::new)
}

pub(crate) fn longer(s: Option<impl ToArcString>) -> i32 {
    let s = s.map(|x| x.to_arc_string());
    (|| {
        let t = must(s.clone())?;
        let n = temper_core::string::to_int(&t, None)?;
        Ok::<_, temper_core::Error>(n.wrapping_add(1))
    })()
    .unwrap_or(0)
}

pub(crate) fn tried(s: impl ToArcString) -> i32 {
    let s = s.to_arc_string();
    {
        println!("trying {s}");
        temper_core::string::to_int(&s, None)
    }
    .unwrap_or(-1)
}

pub(crate) trait PartTrait:
    temper_core::AsAnyValue + temper_core::AnyValueTrait + Send + Sync
{
    #[allow(dead_code)]
    fn clone_boxed(&self) -> Part;
}

#[derive(Clone)]
pub(crate) struct Part(Arc<dyn PartTrait>);

impl Part {
    pub fn new(selfish: impl PartTrait + 'static) -> Part {
        Part(Arc::new(selfish))
    }
}

impl PartTrait for Part {
    fn clone_boxed(&self) -> Part {
        PartTrait::clone_boxed(&*self.0)
    }
}

temper_core::impl_any_value_trait_for_interface!(Part);

impl std::ops::Deref for Part {
    type Target = dyn PartTrait;

    fn deref(&self) -> &Self::Target {
        &*self.0
    }
}

struct CodeStruct {
    text: Arc<String>,
}

#[derive(Clone)]
pub(crate) struct Code(Arc<CodeStruct>);

impl Code {
    pub fn new(text: impl ToArcString) -> Code {
        let text = text.to_arc_string();
        Code(Arc::new(CodeStruct { text }))
    }
}

impl PartTrait for Code {
    fn clone_boxed(&self) -> Part {
        Part::new(self.clone())
    }
}

temper_core::impl_any_value_trait!(Code, [Part]);

struct NoCodeStruct {}

#[derive(Clone)]
pub(crate) struct NoCode(Arc<NoCodeStruct>);

impl NoCode {
    pub fn new() -> NoCode {
        NoCode(Arc::new(NoCodeStruct {}))
    }
}

impl PartTrait for NoCode {
    fn clone_boxed(&self) -> Part {
        Part::new(self.clone())
    }
}

temper_core::impl_any_value_trait!(NoCode, [Part]);

pub(crate) fn first_code(attempt: Part) -> temper_core::Result<i32> {
    Ok({
        let attempt2 = (|| {
            Ok::<_, temper_core::Error>(temper_core::string::get(
                &temper_core::cast::<Code>(attempt.clone())
                    .ok_or_else(temper_core::Error::new)?
                    .0
                    .text,
                0usize,
            ))
        })();
        if let Ok(v) = attempt2 {
            v
        } else {
            println!("no code");
            return Err(temper_core::Error::new());
        }
    })
}

pub fn counted(
    ints: Option<impl temper_core::ToList<i32>>,
    names: Option<impl temper_core::ToListed<Arc<String>>>,
) -> i32 {
    let ints = ints.map(|x| x.to_list());
    let names = names.map(|x| x.to_listed());
    let mut n: i32 = 0;
    if let Some(ints) = &ints {
        n = n.wrapping_add(temper_core::ListedTrait::len(ints));
    }
    if let Some(names) = &names {
        n = n.wrapping_add(temper_core::ListedTrait::len(&**names).wrapping_mul(10));
    }
    n
}

pub fn passed(
    names: Option<impl temper_core::ToList<Arc<String>>>,
    built: Option<impl temper_core::ToListBuilder<Arc<String>>>,
    plain: impl temper_core::ToList<Arc<String>>,
) -> i32 {
    let names = names.map(|x| x.to_list());
    let built = built.map(|x| x.to_list_builder());
    let plain = plain.to_list();
    counted(None::<temper_core::List<_>>, names.clone())
        .wrapping_add(counted(None::<temper_core::List<_>>, built.clone()))
        .wrapping_add(counted(None::<temper_core::List<_>>, Some(plain.clone())))
}

struct PicksStruct {
    picks: Option<temper_core::List<i32>>,
}

#[derive(Clone)]
pub struct Picks(Arc<PicksStruct>);

impl Picks {
    pub fn new(picks: Option<impl temper_core::ToList<i32>>) -> Picks {
        let picks = picks.map(|x| x.to_list());
        Picks(Arc::new(PicksStruct { picks }))
    }

    pub fn count(&self) -> i32 {
        let p: Option<temper_core::List<i32>> = self.0.picks.clone();
        if let Some(p) = &p {
            temper_core::ListedTrait::len(p)
        } else {
            -1
        }
    }

    pub fn picks(&self) -> Option<temper_core::List<i32>> {
        self.0.picks.clone()
    }
}

temper_core::impl_any_value_trait!(Picks, []);

pub fn grown(
    b: impl temper_core::ToListBuilder<i32>,
    more: Option<impl temper_core::ToListBuilder<i32>>,
) -> i32 {
    let b = b.to_list_builder();
    let more = more.map(|x| x.to_list_builder());
    temper_core::listed::add(&b, temper_core::ListedTrait::len(&b), None);
    if let Some(more) = &more {
        temper_core::listed::add_all(&b, temper_core::Listed::new(more.clone()), None);
    }
    temper_core::ListedTrait::len(&b)
}

/// Parameters: `b`, `more`.
pub(crate) type Grower = Arc<
    dyn Fn(temper_core::ListBuilder<i32>, Option<temper_core::ListBuilder<i32>>) -> i32
        + Send
        + Sync,
>;

/// Parameters: `ints`, `names`.
pub(crate) type Counter = Arc<
    dyn Fn(Option<temper_core::List<i32>>, Option<temper_core::Listed<Arc<String>>>) -> i32
        + Send
        + Sync,
>;

pub(crate) fn counter(c: Counter) -> i32 {
    c(
        None,
        Some(temper_core::Listed::new(Arc::new(vec![
            Arc::new("b".to_string()),
            Arc::new("c".to_string()),
        ]))),
    )
}

static BUILT: OnceLock<temper_core::ListBuilder<i32>> = OnceLock::new();

pub(crate) fn built() -> temper_core::ListBuilder<i32> {
    crate::support::initialized(|| BUILT.get()).clone()
}

pub(crate) fn grower(g: Grower) -> i32 {
    g(built(), None)
}
