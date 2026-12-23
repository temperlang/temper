use std::sync::{OnceLock, RwLock};

#[cfg(test)]
use std::sync::Arc;

pub(crate) fn init() -> temper_core::Result<()> {
    static INIT_ONCE: OnceLock<temper_core::Result<()>> = OnceLock::new();
    INIT_ONCE
        .get_or_init(|| {
            *SHOWN_COUNT.write().unwrap() = Some(0);
            BASE.set(1).unwrap_or_else(|_| panic!());
            CHECKED.set(shown(2)).unwrap_or_else(|_| panic!());
            println!("shown {}", shown(1));
            #[cfg(test)]
            {
                TEST_FACTOR
                    .set(base().wrapping_mul(2))
                    .unwrap_or_else(|_| panic!());
                *TEST_COUNT.write().unwrap() = Some(0);
                let test_pairs: temper_core::List<TestPair> =
                    Arc::new(vec![TestPair::new(1, Some(2)), TestPair::new(3, None)]);
                TEST_PAIR_GROUPS
                    .set(Arc::new(vec![
                        test_pairs.clone(),
                        Arc::new(vec![TestPair::new(-4, Some(-8))]),
                    ]))
                    .unwrap_or_else(|_| panic!());
            }
            Ok(())
        })
        .clone()
}

static SHOWN_COUNT: RwLock<Option<i32>> = RwLock::new(None);

#[cfg(test)]
pub(crate) fn shown_count() -> i32 {
    crate::support::initialized(|| *SHOWN_COUNT.read().unwrap())
}

static BASE: OnceLock<i32> = OnceLock::new();

pub(crate) fn base() -> i32 {
    *crate::support::initialized(|| BASE.get())
}

static CHECKED: OnceLock<i32> = OnceLock::new();

#[cfg(test)]
pub(crate) fn checked() -> i32 {
    *crate::support::initialized(|| CHECKED.get())
}

pub fn shown(n: i32) -> i32 {
    crate::support::initialized(|| {
        let mut shown_count = SHOWN_COUNT.write().unwrap();
        *shown_count = Some((*shown_count)?.wrapping_add(1));
        Some(())
    });
    n.wrapping_add(base())
}

#[cfg(test)]
pub(crate) trait TestShapeTrait:
    temper_core::AsAnyValue + temper_core::AnyValueTrait + Send + Sync
{
    #[allow(dead_code)]
    fn clone_boxed(&self) -> TestShape;

    fn area(&self) -> i32;
}

#[cfg(test)]
#[derive(Clone)]
pub(crate) struct TestShape(Arc<dyn TestShapeTrait>);

#[cfg(test)]
impl TestShape {
    pub fn new(selfish: impl TestShapeTrait + 'static) -> TestShape {
        TestShape(Arc::new(selfish))
    }
}

#[cfg(test)]
impl TestShapeTrait for TestShape {
    fn clone_boxed(&self) -> TestShape {
        TestShapeTrait::clone_boxed(&*self.0)
    }

    fn area(&self) -> i32 {
        TestShapeTrait::area(&*self.0)
    }
}

#[cfg(test)]
temper_core::impl_any_value_trait_for_interface!(TestShape);

#[cfg(test)]
impl std::ops::Deref for TestShape {
    type Target = dyn TestShapeTrait;

    fn deref(&self) -> &Self::Target {
        &*self.0
    }
}

#[cfg(test)]
struct TestSquareStruct {
    side: i32,
}

#[cfg(test)]
#[derive(Clone)]
pub(crate) struct TestSquare(Arc<TestSquareStruct>);

#[cfg(test)]
impl TestSquare {
    pub fn new(side: i32) -> TestSquare {
        TestSquare(Arc::new(TestSquareStruct { side }))
    }

    pub fn area(&self) -> i32 {
        self.0.side.wrapping_mul(self.0.side)
    }
}

#[cfg(test)]
impl TestShapeTrait for TestSquare {
    fn clone_boxed(&self) -> TestShape {
        TestShape::new(self.clone())
    }

    fn area(&self) -> i32 {
        self.area()
    }
}

#[cfg(test)]
temper_core::impl_any_value_trait!(TestSquare, [TestShape]);

#[cfg(test)]
static TEST_FACTOR: OnceLock<i32> = OnceLock::new();

#[cfg(test)]
pub(crate) fn test_factor() -> i32 {
    *crate::support::initialized(|| TEST_FACTOR.get())
}

#[cfg(test)]
pub(crate) fn for_tests(n: i32) -> i32 {
    n.wrapping_mul(test_factor())
}

#[cfg(test)]
static TEST_COUNT: RwLock<Option<i32>> = RwLock::new(None);

#[cfg(test)]
pub(crate) fn test_count() -> i32 {
    crate::support::initialized(|| *TEST_COUNT.read().unwrap())
}

#[cfg(test)]
pub(crate) fn add_area(shape: TestShape) {
    *TEST_COUNT.write().unwrap() = Some(test_count().wrapping_add(shape.area()));
}

#[cfg(test)]
struct TestPairStruct {
    n: i32,
    twice: i32,
}

#[cfg(test)]
#[derive(Clone)]
pub(crate) struct TestPair(Arc<TestPairStruct>);

#[cfg(test)]
impl TestPair {
    pub fn new(n: i32, twice: Option<i32>) -> TestPair {
        let twice = twice.unwrap_or_else(|| n.wrapping_mul(2));
        TestPair(Arc::new(TestPairStruct { n, twice }))
    }
}

#[cfg(test)]
temper_core::impl_any_value_trait!(TestPair, []);

#[cfg(test)]
static TEST_PAIR_GROUPS: OnceLock<temper_core::List<temper_core::List<TestPair>>> = OnceLock::new();

#[cfg(test)]
pub(crate) fn test_pair_groups() -> temper_core::List<temper_core::List<TestPair>> {
    crate::support::initialized(|| TEST_PAIR_GROUPS.get()).clone()
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    #[test]
    fn test_parts() -> temper_core::Result<()> {
        crate::init(None)?;
        temper_std::init(None)?;
        let test = temper_std::testing::Test::new();
        let shape = super::TestShape::new(super::TestSquare::new(super::for_tests(2)));
        super::add_area(shape.clone());
        *super::TEST_COUNT.write().unwrap() =
            Some(super::test_count().wrapping_add(super::TestShapeTrait::area(&shape)));
        {
            let actual = super::test_count();
            let expected: i32 = 32;
            test.assert(
                actual == expected,
                Arc::new(move || {
                    Arc::new(format!("expected testCount == ({expected}) not ({actual})"))
                }),
            );
        }
        {
            let actual2 = super::checked();
            let expected2: i32 = 3;
            test.assert(
                actual2 == expected2,
                Arc::new(move || {
                    Arc::new(format!("expected checked == ({expected2}) not ({actual2})"))
                }),
            );
        }
        {
            let actual3 = super::shown_count();
            let expected3: i32 = 2;
            test.assert(
                actual3 == expected3,
                Arc::new(move || {
                    Arc::new(format!(
                        "expected shownCount == ({expected3}) not ({actual3})"
                    ))
                }),
            );
        }
        *super::SHOWN_COUNT.write().unwrap() = Some(0);
        super::shown(0);
        {
            let actual4 = super::shown_count();
            let expected4: i32 = 1;
            test.assert(
                actual4 == expected4,
                Arc::new(move || {
                    Arc::new(format!(
                        "expected shownCount == ({expected4}) not ({actual4})"
                    ))
                }),
            );
        }
        let mut pairs: i32 = 0;
        {
            let length = temper_core::ListedTrait::len(&super::test_pair_groups());
            let mut i: i32 = 0;
            while i < length {
                let group: temper_core::List<super::TestPair> =
                    temper_core::ListedTrait::get(&super::test_pair_groups(), i);
                i = i.wrapping_add(1);
                {
                    let length2 = temper_core::ListedTrait::len(&group);
                    let mut i2: i32 = 0;
                    while i2 < length2 {
                        let pair = temper_core::ListedTrait::get(&group, i2);
                        i2 = i2.wrapping_add(1);
                        {
                            let actual5 = pair.0.twice;
                            let expected5 = pair.0.n.wrapping_mul(2);
                            test.assert(
                                actual5 == expected5,
                                Arc::new(move || {
                                    Arc::new(format!(
                                        "expected pair.twice == ({expected5}) not ({actual5})"
                                    ))
                                }),
                            );
                        }
                        pairs = pairs.wrapping_add(1);
                    }
                }
            }
        }
        {
            let actual6 = pairs;
            let expected6: i32 = 3;
            test.assert(
                actual6 == expected6,
                Arc::new(move || {
                    Arc::new(format!("expected pairs == ({expected6}) not ({actual6})"))
                }),
            );
        }
        test.soft_fail_to_hard()
    }
}
