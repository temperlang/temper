use std::sync::OnceLock;

#[cfg(test)]
use std::convert::Infallible;

#[cfg(test)]
use std::sync::Arc;

#[cfg(test)]
use temper_core::ToArcString;

pub(crate) fn init() -> temper_core::Result<()> {
    static INIT_ONCE: OnceLock<temper_core::Result<()>> = OnceLock::new();
    INIT_ONCE
        .get_or_init(|| {
            #[cfg(test)]
            {}
            Ok(())
        })
        .clone()
}

#[cfg(test)]
#[derive(Clone, Debug)]
pub(crate) enum Problem {
    Oops(Oops),
}

#[cfg(test)]
temper_core::impl_failure_enum!(Problem, Oops(Oops));

#[cfg(test)]
struct OopsStruct {
    cause: temper_core::Cause,
}

#[cfg(test)]
#[derive(Clone)]
pub(crate) struct Oops(Arc<OopsStruct>);

#[cfg(test)]
impl Oops {
    pub fn new() -> Oops {
        Oops(Arc::new(OopsStruct {
            cause: temper_core::Cause::new(),
        }))
    }

    pub fn message(&self) -> Arc<String> {
        Arc::new("oops".to_string())
    }
}

#[cfg(test)]
temper_core::impl_failure!(Oops, message, cause);

#[cfg(test)]
temper_core::impl_any_value_trait!(Oops, [Problem]);

#[cfg(test)]
pub(crate) fn at(i: i32) -> Result<i32, Oops> {
    if i == 99 {
        return Err(Oops::new());
    }
    Ok(i)
}

#[cfg(test)]
pub(crate) fn built() -> temper_core::ListBuilder<i32> {
    let lb: temper_core::ListBuilder<i32> = temper_core::listed::new_builder();
    temper_core::listed::add(&lb, 1, None);
    lb.clone()
}

#[cfg(test)]
pub(crate) fn read(ls: impl temper_core::ToListed<i32>, i: i32) -> Result<i32, Oops> {
    let ls = ls.to_listed();
    Ok(temper_core::ListedTrait::get(&*ls, at(i)?))
}

#[cfg(test)]
pub(crate) fn write(lb: temper_core::ListBuilder<i32>, i: i32) -> Result<i32, Oops> {
    temper_core::listed::set(&lb, at(i)?, 3);
    Ok(temper_core::ListedTrait::len(&lb))
}

#[cfg(test)]
pub(crate) fn insert(lb: temper_core::ListBuilder<i32>, i: i32) -> Result<i32, Oops> {
    temper_core::listed::add(&lb, 2, Some(at(i)?));
    Ok(temper_core::ListedTrait::len(&lb))
}

#[cfg(test)]
pub(crate) fn remove_last(lb: temper_core::ListBuilder<i32>, i: i32) -> Result<i32, Oops> {
    at(i)?;
    Ok(temper_core::listed::remove_last(&lb))
}

#[cfg(test)]
pub(crate) fn remove_first(d: temper_core::Queue<i32>, i: i32) -> Result<i32, Oops> {
    at(i)?;
    Ok(temper_core::queue::remove_first(&d))
}

#[cfg(test)]
pub(crate) fn sum(ls: impl temper_core::ToList<i32>, i: i32) -> Result<i32, Oops> {
    let ls = ls.to_list();
    at(i)?;
    Ok(temper_core::listed::reduce(
        &ls,
        &(|a: i32, b: i32| a.wrapping_add(b)),
    ))
}

#[cfg(test)]
pub(crate) fn code_at(s: impl ToArcString, i: i32) -> Result<i32, Oops> {
    let s = s.to_arc_string();
    at(i)?;
    Ok(temper_core::string::get(&s, s.len()))
}

#[cfg(test)]
pub(crate) fn replaced(i: i32) -> Result<Arc<String>, Oops> {
    at(i)?;
    Ok(temper_core::into_ok(
        temper_std::regex::Regex::new(temper_std::regex::RegexNode::new(
            temper_std::regex::CodePoints::new("b"),
        ))
        .replace::<Infallible>(
            "abc",
            Arc::new(move |_match: temper_std::regex::Match| {
                Ok(temper_core::ListedTrait::get(
                    &Arc::new(vec![Arc::new("x".to_string())]),
                    i,
                ))
            }),
        ),
    ))
}

#[cfg(test)]
pub(crate) fn divided(n: i32) -> Result<i32, Oops> {
    at(n)?;
    Ok(10i32.wrapping_div(n))
}

#[cfg(test)]
pub(crate) fn remainder(n: i32) -> Result<i32, Oops> {
    at(n)?;
    Ok(10i32.wrapping_rem(n))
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
struct SquareStruct {
    side: i32,
}

#[cfg(test)]
#[derive(Clone)]
pub(crate) struct Square(Arc<SquareStruct>);

#[cfg(test)]
impl Square {
    pub fn new(side: i32) -> Square {
        Square(Arc::new(SquareStruct { side }))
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
pub(crate) fn generated(
    make: Arc<dyn Fn() -> Result<temper_core::Generator<i32>, Infallible> + Send + Sync>,
) -> temper_core::Generator<i32> {
    temper_core::into_ok(make())
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::sync::RwLock;

    #[test]
    fn list_read() -> temper_core::Result<()> {
        crate::init(None)?;
        temper_std::init(None)?;
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        let r = super::read(Arc::new(vec![1, 2]), 5).unwrap_or(-1);
        test.assert(
            r != -1,
            Arc::new(move || Ok(Arc::new("caught".to_string()))),
        );
        work.finish();
        test.soft_fail_to_hard();
        Ok(())
    }

    #[test]
    fn list_read_at_the_end() -> temper_core::Result<()> {
        crate::init(None)?;
        temper_std::init(None)?;
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        let ls: temper_core::List<i32> = Arc::new(vec![1, 2]);
        let r = super::read(ls.clone(), temper_core::ListedTrait::len(&ls)).unwrap_or(-1);
        test.assert(
            r != -1,
            Arc::new(move || Ok(Arc::new("caught".to_string()))),
        );
        work.finish();
        test.soft_fail_to_hard();
        Ok(())
    }

    #[test]
    fn negative_index() -> temper_core::Result<()> {
        crate::init(None)?;
        temper_std::init(None)?;
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        let r = super::read(super::built(), -1).unwrap_or(-1);
        test.assert(
            r != -1,
            Arc::new(move || Ok(Arc::new("caught".to_string()))),
        );
        work.finish();
        test.soft_fail_to_hard();
        Ok(())
    }

    #[test]
    fn set() -> temper_core::Result<()> {
        crate::init(None)?;
        temper_std::init(None)?;
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        let r = super::write(super::built(), 5).unwrap_or(-1);
        test.assert(
            r != -1,
            Arc::new(move || Ok(Arc::new("caught".to_string()))),
        );
        work.finish();
        test.soft_fail_to_hard();
        Ok(())
    }

    #[test]
    fn set_at_the_end() -> temper_core::Result<()> {
        crate::init(None)?;
        temper_std::init(None)?;
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        let lb: temper_core::ListBuilder<i32> = super::built();
        let r = super::write(lb.clone(), temper_core::ListedTrait::len(&lb)).unwrap_or(-1);
        test.assert(
            r != -1,
            Arc::new(move || Ok(Arc::new("caught".to_string()))),
        );
        work.finish();
        test.soft_fail_to_hard();
        Ok(())
    }

    #[test]
    fn insert() -> temper_core::Result<()> {
        crate::init(None)?;
        temper_std::init(None)?;
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        let r = super::insert(super::built(), 5).unwrap_or(-1);
        test.assert(
            r != -1,
            Arc::new(move || Ok(Arc::new("caught".to_string()))),
        );
        work.finish();
        test.soft_fail_to_hard();
        Ok(())
    }

    #[test]
    fn insert_past_the_end() -> temper_core::Result<()> {
        crate::init(None)?;
        temper_std::init(None)?;
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        let lb: temper_core::ListBuilder<i32> = super::built();
        let r = super::insert(
            lb.clone(),
            temper_core::ListedTrait::len(&lb).wrapping_add(1),
        )
        .unwrap_or(-1);
        test.assert(
            r != -1,
            Arc::new(move || Ok(Arc::new("caught".to_string()))),
        );
        work.finish();
        test.soft_fail_to_hard();
        Ok(())
    }

    #[test]
    fn insert_at_the_end_appends() -> temper_core::Result<()> {
        crate::init(None)?;
        temper_std::init(None)?;
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        let lb: temper_core::ListBuilder<i32> = super::built();
        let n = super::insert(lb.clone(), temper_core::ListedTrait::len(&lb)).unwrap_or(-1);
        test.assert(
            n == 2 && temper_core::ListedTrait::get(&lb, 1) == 2,
            Arc::new(move || Ok(Arc::new("didn't append".to_string()))),
        );
        work.finish();
        test.soft_fail_to_hard();
        Ok(())
    }

    #[test]
    fn remove_last() -> temper_core::Result<()> {
        crate::init(None)?;
        temper_std::init(None)?;
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        let r = super::remove_last(temper_core::listed::new_builder(), 0).unwrap_or(-1);
        test.assert(
            r != -1,
            Arc::new(move || Ok(Arc::new("caught".to_string()))),
        );
        work.finish();
        test.soft_fail_to_hard();
        Ok(())
    }

    #[test]
    fn remove_first() -> temper_core::Result<()> {
        crate::init(None)?;
        temper_std::init(None)?;
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        let r = super::remove_first(temper_core::queue::new(), 0).unwrap_or(-1);
        test.assert(
            r != -1,
            Arc::new(move || Ok(Arc::new("caught".to_string()))),
        );
        work.finish();
        test.soft_fail_to_hard();
        Ok(())
    }

    #[test]
    fn reduce() -> temper_core::Result<()> {
        crate::init(None)?;
        temper_std::init(None)?;
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        let r = super::sum(Arc::new(vec![]), 0).unwrap_or(-1);
        test.assert(
            r != -1,
            Arc::new(move || Ok(Arc::new("caught".to_string()))),
        );
        work.finish();
        test.soft_fail_to_hard();
        Ok(())
    }

    #[test]
    fn string_read() -> temper_core::Result<()> {
        crate::init(None)?;
        temper_std::init(None)?;
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        let r = super::code_at("ab", 0).unwrap_or(-1);
        test.assert(
            r != -1,
            Arc::new(move || Ok(Arc::new("caught".to_string()))),
        );
        work.finish();
        test.soft_fail_to_hard();
        Ok(())
    }

    #[test]
    fn replace_callback() -> temper_core::Result<()> {
        crate::init(None)?;
        temper_std::init(None)?;
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        let r = super::replaced(3).unwrap_or_else(|_| Arc::new(String::new()));
        test.assert(
            r.as_str() != "",
            Arc::new(move || Ok(Arc::new("caught".to_string()))),
        );
        work.finish();
        test.soft_fail_to_hard();
        Ok(())
    }

    #[test]
    fn division_by_zero() -> temper_core::Result<()> {
        crate::init(None)?;
        temper_std::init(None)?;
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        let r = super::divided(0).unwrap_or(-1);
        test.assert(
            r != -1,
            Arc::new(move || Ok(Arc::new("caught".to_string()))),
        );
        work.finish();
        test.soft_fail_to_hard();
        Ok(())
    }

    #[test]
    fn division_by_zero_in_a_generic_call() -> temper_core::Result<()> {
        crate::init(None)?;
        temper_std::init(None)?;
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        let d: temper_core::List<i32> =
            temper_core::listed::try_map::<_, _, Arc<dyn temper_core::Failure>>(
                &Arc::new(vec![Arc::new("0".to_string())]),
                &(|t: Arc<String>| Ok(super::divided(temper_core::string::to_int(&t, None)?)?)),
            )
            .unwrap_or_else(|_| Arc::new(vec![-1]));
        test.assert(
            temper_core::ListedTrait::get(&d, 0) != -1,
            Arc::new(move || Ok(Arc::new("caught".to_string()))),
        );
        work.finish();
        test.soft_fail_to_hard();
        Ok(())
    }

    #[test]
    fn remainder_by_zero() -> temper_core::Result<()> {
        crate::init(None)?;
        temper_std::init(None)?;
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        let r = super::remainder(0).unwrap_or_else(|e| {
            println!("caught {}", e.message());
            -1
        });
        test.assert(
            r != -1,
            Arc::new(move || Ok(Arc::new("caught".to_string()))),
        );
        work.finish();
        test.soft_fail_to_hard();
        Ok(())
    }

    #[test]
    fn failed_cast() -> temper_core::Result<()> {
        crate::init(None)?;
        temper_std::init(None)?;
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        let shapes: temper_core::List<super::Shape> = Arc::new(vec![
            super::Shape::new(super::Square::new(2)),
            super::Shape::new(super::Circle::new()),
        ]);
        let total = (|| {
            let side = temper_core::cast::<super::Square>(temper_core::ListedTrait::get(&shapes, 1))
                .unwrap()
                .0
                .side;
            Ok::<_, Arc<dyn temper_core::Failure>>(
                temper_core::string::to_int("2", None)?.wrapping_add(super::at(side)?),
            )
        })()
        .unwrap_or_else(|e| {
            println!("caught {}", e.message());
            -1
        });
        test.assert(
            total != -1,
            Arc::new(move || Ok(Arc::new("caught".to_string()))),
        );
        work.finish();
        test.soft_fail_to_hard();
        Ok(())
    }

    #[test]
    fn generator_step() -> temper_core::Result<()> {
        crate::init(None)?;
        temper_std::init(None)?;
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        let out_of_bounds: temper_core::Generator<i32> = super::generated(Arc::new(move || {
            let case_index: Arc<RwLock<i32>> = Arc::new(RwLock::new(0));
            let ls: Arc<RwLock<Option<temper_core::List<i32>>>> = Arc::new(RwLock::new(None));
            let caught: Arc<RwLock<Option<super::Oops>>> = Arc::new(RwLock::new(None));
            Ok(temper_core::Generator::from_fn({
                let ls = ls.clone();
                let caught = caught.clone();
                let case_index = case_index.clone();
                Arc::new(move |_generator: temper_core::Generator<i32>| loop {
                    let case_index_local = temper_core::read_locked(&case_index);
                    *case_index.write().unwrap() = -1;
                    match case_index_local {
                        0 => {
                            *ls.write().unwrap() = Some(Arc::new(vec![1]));
                            *case_index.write().unwrap() = 4;
                        }
                        1 => {
                            return Err(temper_core::with_cause(
                                temper_core::BrokenGenerator::new(),
                                temper_core::read_locked(&caught).unwrap(),
                            ));
                        }
                        2 => {
                            *case_index.write().unwrap() = 3;
                            return Ok(Some(-1));
                        }
                        3 => {
                            if let Err(failure) = Err::<(), super::Oops>(super::Oops::new()) {
                                *caught.write().unwrap() = Some(failure.clone());
                                *case_index.write().unwrap() = 1;
                                continue;
                            }
                        }
                        4 => {
                            *case_index.write().unwrap() = 5;
                            return Ok(Some(temper_core::ListedTrait::get(
                                temper_core::read_locked(&ls).as_ref().unwrap(),
                                0,
                            )));
                        }
                        5 => {
                            *case_index.write().unwrap() = 6;
                            return Ok(Some(temper_core::ListedTrait::get(
                                temper_core::read_locked(&ls).as_ref().unwrap(),
                                5,
                            )));
                        }
                        6 => {
                            if Err::<(), super::Oops>(super::Oops::new()).is_err() {
                                {
                                    *case_index.write().unwrap() = 2;
                                    continue;
                                };
                            }
                        }
                        _ => {
                            return Ok(None);
                        }
                    }
                })
            }))
        }));
        let _ = out_of_bounds.next();
        let r: Option<Option<i32>> =
            (|| Ok::<_, temper_core::BrokenGenerator>(Some(out_of_bounds.next()?)))()
                .unwrap_or_else(|e| {
                    println!("caught {}", e.message());
                    None
                });
        test.assert(
            r.is_some(),
            Arc::new(move || Ok(Arc::new("caught".to_string()))),
        );
        work.finish();
        test.soft_fail_to_hard();
        Ok(())
    }
}
