use std::sync::{Arc, OnceLock};
use temper_core::ToArcString;

pub(crate) fn init() {
    static INIT_ONCE: OnceLock<()> = OnceLock::new();
    INIT_ONCE.get_or_init(|| {
        println!(
            "sum: {} {} {}",
            show(sum("1", "2")),
            show(sum("1", "x")),
            show(sum("y", "2"))
        );
        let r#box = Box::new("outer", Some(Box::new("in", None)));
        println!(
            "inner: {} {} {}",
            {
                let subject = inner_label(Some(r#box.clone()));
                subject
                    .clone()
                    .unwrap_or_else(|| Arc::new("none".to_string()))
            },
            {
                let subject2 = inner_label(r#box.0.inner.clone());
                subject2
                    .clone()
                    .unwrap_or_else(|| Arc::new("none".to_string()))
            },
            {
                let subject3 = inner_label(None);
                subject3
                    .clone()
                    .unwrap_or_else(|| Arc::new("none".to_string()))
            }
        );
        println!(
            "depth: {} {}",
            show(r#box.depth()),
            show(Box::new("leaf", None).depth())
        );
        println!(
            "digits: {} {}",
            temper_core::ListedTrait::len(&{
                let subject4: Option<temper_core::List<i32>> = first_digits(Arc::new(vec![
                    Arc::new("1".to_string()),
                    Arc::new("2".to_string()),
                ]));
                subject4.clone().unwrap_or_else(|| Arc::new(vec![]))
            }),
            first_digits(Arc::new(vec![
                Arc::new("1".to_string()),
                Arc::new("z".to_string()),
            ]))
            .is_none()
        );
        println!(
            "literal: {} {}",
            applied("4", Arc::new(double)),
            applied("w", Arc::new(double))
        );
    });
}

struct BoxStruct {
    label: Arc<String>,
    inner: Option<Box>,
}

#[derive(Clone)]
pub(crate) struct Box(Arc<BoxStruct>);

impl Box {
    pub fn new(label: impl ToArcString, inner: Option<Box>) -> Box {
        let label = label.to_arc_string();
        Box(Arc::new(BoxStruct { label, inner }))
    }

    pub fn depth(&self) -> Option<i32> {
        Some(
            {
                let t: Box;
                let subject = self.0.inner.clone();
                if let Some(subject) = &subject {
                    t = subject.clone();
                } else {
                    return None;
                }
                t
            }
            .label_length()
            .wrapping_add(1),
        )
    }

    pub fn label_length(&self) -> i32 {
        temper_core::string::count_between(&self.0.label, 0usize, self.0.label.len())
    }
}

temper_core::impl_any_value_trait!(Box, []);

pub(crate) fn parse(s: impl ToArcString) -> Option<i32> {
    let s = s.to_arc_string();
    temper_core::string::to_int(&s, None)
}

pub(crate) fn sum(a: impl ToArcString, b: impl ToArcString) -> Option<i32> {
    let a = a.to_arc_string();
    let b = b.to_arc_string();
    Some(
        {
            let t: i32;
            let subject = parse(a.clone());
            if let Some(subject) = subject {
                t = subject;
            } else {
                return None;
            }
            t
        }
        .wrapping_add({
            let t: i32;
            let subject = parse(b.clone());
            if let Some(subject) = subject {
                t = subject;
            } else {
                return None;
            }
            t
        }),
    )
}

pub(crate) fn inner_label(r#box: Option<Box>) -> Option<Arc<String>> {
    Some(Arc::new(format!("[{}]", {
        let t: Arc<String>;
        let subject = {
            let subject = if let Some(r#box) = &r#box {
                r#box.0.inner.clone()
            } else {
                None
            };
            subject.as_ref().map(|subject| subject.0.label.clone())
        };
        if let Some(subject) = &subject {
            t = subject.clone();
        } else {
            return None;
        }
        t
    })))
}

pub(crate) fn first_digits(
    texts: impl temper_core::ToList<Arc<String>>,
) -> Option<temper_core::List<i32>> {
    let texts = texts.to_list();
    let out: temper_core::ListBuilder<i32> = temper_core::listed::new_builder();
    {
        let length = temper_core::ListedTrait::len(&texts);
        let mut i: i32 = 0;
        while i < length {
            let text = temper_core::ListedTrait::get(&texts, i);
            i = i.wrapping_add(1);
            temper_core::listed::add(
                &out,
                {
                    let t: i32;
                    let subject = parse(text.clone());
                    if let Some(subject) = subject {
                        t = subject;
                    } else {
                        return None;
                    }
                    t
                },
                None,
            );
        }
    }
    Some(temper_core::ListedTrait::to_list(&out))
}

pub(crate) fn applied(
    s: impl ToArcString,
    f: Arc<dyn Fn(Option<i32>) -> Option<i32> + Send + Sync>,
) -> Arc<String> {
    let s = s.to_arc_string();
    Arc::new(
        {
            let subject = f(parse(s.clone()));
            subject.unwrap_or(-1)
        }
        .to_string(),
    )
}

pub(crate) fn show(x: Option<i32>) -> Arc<String> {
    Arc::new(x.unwrap_or(-1).to_string())
}

pub(crate) fn double(x: Option<i32>) -> Option<i32> {
    Some(
        {
            let t: i32;
            if let Some(x) = x {
                t = x;
            } else {
                return None;
            }
            t
        }
        .wrapping_mul(2),
    )
}
