use std::sync::OnceLock;

#[cfg(test)]
use std::sync::Arc;

pub(crate) fn init() {
    static INIT_ONCE: OnceLock<()> = OnceLock::new();
    INIT_ONCE.get_or_init(|| {});
}

#[cfg(test)]
pub(crate) fn at(ls: impl temper_core::ToList<i32>, i: i32) -> i32 {
    let ls = ls.to_list();
    temper_core::ListedTrait::get(&ls, i)
}

#[cfg(test)]
pub(crate) trait ShapeTrait:
    temper_core::AsAnyValue + temper_core::AnyValueTrait + Send + Sync
{
    #[allow(dead_code)]
    fn clone_boxed(&self) -> Shape;
}

#[cfg(test)]
#[derive(Clone)]
pub(crate) struct Shape(Arc<dyn ShapeTrait>);

#[cfg(test)]
impl Shape {
    pub fn new(selfish: impl ShapeTrait + 'static) -> Shape {
        Shape(Arc::new(selfish))
    }
}

#[cfg(test)]
impl ShapeTrait for Shape {
    fn clone_boxed(&self) -> Shape {
        ShapeTrait::clone_boxed(&*self.0)
    }
}

#[cfg(test)]
temper_core::impl_any_value_trait_for_interface!(Shape);

#[cfg(test)]
impl std::ops::Deref for Shape {
    type Target = dyn ShapeTrait;

    fn deref(&self) -> &Self::Target {
        &*self.0
    }
}

#[cfg(test)]
struct SquareStruct {}

#[cfg(test)]
#[derive(Clone)]
pub(crate) struct Square(Arc<SquareStruct>);

#[cfg(test)]
impl Square {
    pub fn new() -> Square {
        Square(Arc::new(SquareStruct {}))
    }
}

#[cfg(test)]
impl ShapeTrait for Square {
    fn clone_boxed(&self) -> Shape {
        Shape::new(self.clone())
    }
}

#[cfg(test)]
temper_core::impl_any_value_trait!(Square, [Shape]);

#[cfg(test)]
struct CircleStruct {}

#[cfg(test)]
#[derive(Clone)]
pub(crate) struct Circle(Arc<CircleStruct>);

#[cfg(test)]
impl Circle {
    pub fn new() -> Circle {
        Circle(Arc::new(CircleStruct {}))
    }
}

#[cfg(test)]
impl ShapeTrait for Circle {
    fn clone_boxed(&self) -> Shape {
        Shape::new(self.clone())
    }
}

#[cfg(test)]
temper_core::impl_any_value_trait!(Circle, [Shape]);

#[cfg(test)]
pub(crate) fn divide(a: i32, b: i32) -> i32 {
    a.wrapping_div(b)
}

#[cfg(test)]
pub(crate) fn remainder(a: i64, b: i64) -> i64 {
    a.wrapping_rem(b)
}

#[cfg(test)]
pub(crate) fn squared(s: Shape) -> Square {
    temper_core::cast::<Square>(s.clone()).unwrap()
}

#[cfg(test)]
pub(crate) fn code_point(n: i32) -> i32 {
    n
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::RwLock;

    #[test]
    fn passes_before() {
        crate::init(None);
        temper_std::init(None);
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        {
            let actual = super::at(Arc::new(vec![1, 2]), 1);
            let expected: i32 = 2;
            test.assert(
                actual == expected,
                Arc::new(move || {
                    Arc::new(format!(
                        "expected at([1, 2], 1) == ({expected}) not ({actual})"
                    ))
                }),
            );
        }
        work.finish();
        test.soft_fail_to_hard();
    }

    #[test]
    fn passes_when_the_block_panics() {
        crate::init(None);
        temper_std::init(None);
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        test.assert_panics(
            Arc::new(move || {
                super::at(Arc::new(vec![1, 2]), 5);
            }),
            None::<Arc<String>>,
        );
        test.assert_panics(
            Arc::new(move || {
                panic!();
            }),
            None::<Arc<String>>,
        );
        work.finish();
        test.soft_fail_to_hard();
    }

    #[test]
    fn passes_when_division_by_zero_or_a_cast_panics() {
        crate::init(None);
        temper_std::init(None);
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        test.assert_panics(
            Arc::new(move || {
                super::divide(1, 0);
            }),
            None::<Arc<String>>,
        );
        test.assert_panics(
            Arc::new(move || {
                super::remainder(1, 0);
            }),
            None::<Arc<String>>,
        );
        test.assert_panics(
            Arc::new(move || {
                super::squared(super::Shape::new(super::Circle::new()));
            }),
            None::<Arc<String>>,
        );
        super::squared(super::Shape::new(super::Square::new()));
        {
            let actual = super::divide(-7, 2);
            let expected: i32 = -3;
            test.assert(
                actual == expected,
                Arc::new(move || {
                    Arc::new(format!(
                        "expected divide(-7, 2) == ({expected}) not ({actual})"
                    ))
                }),
            );
        }
        work.finish();
        test.soft_fail_to_hard();
    }

    #[test]
    fn passes_when_builtins_bugs_panic() {
        crate::init(None);
        temper_std::init(None);
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        test.assert_panics(
            Arc::new(move || {
                temper_core::string::from_code_point(super::code_point(1114112));
            }),
            None::<Arc<String>>,
        );
        test.assert_panics(
            Arc::new(move || {
                temper_core::string::from_code_points(&*temper_core::Listed::new(Arc::new(vec![
                    65,
                    super::code_point(55296),
                ])));
            }),
            None::<Arc<String>>,
        );
        test.assert_panics(
            Arc::new(move || {
                temper_core::string::builder::append_code_point(
                    &Arc::new(std::sync::RwLock::new(String::new())),
                    super::code_point(-1),
                );
            }),
            None::<Arc<String>>,
        );
        let m: temper_core::Map<Arc<String>, i32> =
            temper_core::Map::new(Arc::new(vec![(Arc::new("a".to_string()), 1)]));
        test.assert_panics(
            {
                let m = m.clone();
                Arc::new(move || {
                    temper_core::MappedTrait::get(&m, Arc::new("b".to_string()));
                })
            },
            None::<Arc<String>>,
        );
        let mb: temper_core::MapBuilder<Arc<String>, i32> = temper_core::MapBuilder::new();
        test.assert_panics(
            {
                let mb = mb.clone();
                Arc::new(move || {
                    temper_core::MapBuilder::remove(&mb, Arc::new("b".to_string()));
                })
            },
            None::<Arc<String>>,
        );
        let nothing: Option<Arc<String>> = None;
        test.assert_panics(
            {
                let nothing = nothing.clone();
                Arc::new(move || {
                    nothing.clone().unwrap();
                })
            },
            None::<Arc<String>>,
        );
        test.assert_panics(
            Arc::new(move || {
                temper_std::temporal::Date::new(2023, 2, 30);
            }),
            None::<Arc<String>>,
        );
        {
            let actual = temper_core::MappedTrait::get(&m, Arc::new("a".to_string()));
            let expected: i32 = 1;
            test.assert(
                actual == expected,
                Arc::new(move || {
                    Arc::new(format!("expected m[\"a\"] == ({expected}) not ({actual})"))
                }),
            );
        }
        {
            let actual2 = temper_core::MappedTrait::get_or(&m, Arc::new("b".to_string()), 7);
            let expected2: i32 = 7;
            test.assert(
                actual2 == expected2,
                Arc::new(move || {
                    Arc::new(format!(
                        "expected m.getOr(\"b\", 7) == ({expected2}) not ({actual2})"
                    ))
                }),
            );
        }
        {
            let actual3 = temper_core::string::from_code_point(super::code_point(65));
            let expected3 = Arc::new("A".to_string());
            test.assert(actual3 == expected3, {
                let actual3 = actual3.clone();
                let expected3 = expected3.clone();
                Arc::new(move || {
                    Arc::new(format!(
                        "expected String.fromCodePoint(codePoint(0x41)) == ({expected3}) not ({actual3})"
                    ))
                })
            });
        }
        work.finish();
        test.soft_fail_to_hard();
    }

    #[test]
    fn fails_when_the_block_returns() {
        crate::init(None);
        temper_std::init(None);
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        test.assert_panics(
            Arc::new(move || {
                super::at(Arc::new(vec![1, 2]), 0);
            }),
            None::<Arc<String>>,
        );
        work.finish();
        test.soft_fail_to_hard();
    }

    #[test]
    fn fails_with_its_message() {
        crate::init(None);
        temper_std::init(None);
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        test.assert_panics(
            Arc::new(move || {
                super::at(Arc::new(vec![1, 2]), 1);
            }),
            Some("reading index 1 panics"),
        );
        work.finish();
        test.soft_fail_to_hard();
    }

    #[test]
    fn goes_on_after_failing() {
        crate::init(None);
        temper_std::init(None);
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        test.assert_panics(
            Arc::new(move || {
                super::at(Arc::new(vec![1, 2]), 0);
            }),
            None::<Arc<String>>,
        );
        test.assert(false, Arc::new(move || Arc::new("went on".to_string())));
        work.finish();
        test.soft_fail_to_hard();
    }

    #[test]
    fn nests() {
        crate::init(None);
        temper_std::init(None);
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        test.assert_panics(
            {
                let test = test.clone();
                Arc::new(move || {
                    test.assert_panics(
                        Arc::new(move || {
                            panic!();
                        }),
                        None::<Arc<String>>,
                    );
                    test.assert_panics(
                        Arc::new(move || {
                            super::at(Arc::new(vec![1, 2]), 0);
                        }),
                        Some("inner returns"),
                    );
                    panic!();
                })
            },
            None::<Arc<String>>,
        );
        work.finish();
        test.soft_fail_to_hard();
    }

    #[test]
    fn keeps_what_the_block_changed() {
        crate::init(None);
        temper_std::init(None);
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        let n: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
        test.assert_panics(
            {
                let n = n.clone();
                Arc::new(move || {
                    *n.write().unwrap() = temper_core::read_locked(&n).wrapping_add(1);
                    panic!();
                })
            },
            None::<Arc<String>>,
        );
        test.assert(
            temper_core::read_locked(&n) == 1,
            Arc::new(move || Arc::new("lost the change".to_string())),
        );
        work.finish();
        test.soft_fail_to_hard();
    }

    #[test]
    fn fails_on_a_panic_after_the_block() {
        crate::init(None);
        temper_std::init(None);
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        test.assert_panics(
            Arc::new(move || {
                panic!();
            }),
            None::<Arc<String>>,
        );
        super::at(Arc::new(vec![1, 2]), 7);
        work.finish();
        test.soft_fail_to_hard();
    }

    #[test]
    fn ends_on_a_fail_in_the_block() {
        crate::init(None);
        temper_std::init(None);
        let test = temper_std::testing::Test::new();
        let _work = temper_core::TestWork::begin(crate::support::config().runner());
        test.assert_panics(
            {
                let test = test.clone();
                Arc::new(move || {
                    test.fail("failed inside");
                    panic!();
                })
            },
            None::<Arc<String>>,
        );
        test.fail("swallowed");
        panic!();
    }

    #[test]
    fn passes_after() {
        crate::init(None);
        temper_std::init(None);
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        {
            let actual = super::at(Arc::new(vec![1, 2]), 0);
            let expected: i32 = 1;
            test.assert(
                actual == expected,
                Arc::new(move || {
                    Arc::new(format!(
                        "expected at([1, 2], 0) == ({expected}) not ({actual})"
                    ))
                }),
            );
        }
        work.finish();
        test.soft_fail_to_hard();
    }
}
