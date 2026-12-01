use std::sync::OnceLock;

#[cfg(test)]
use temper_core::ToArcString;

pub(crate) fn init() {
    static INIT_ONCE: OnceLock<()> = OnceLock::new();
    INIT_ONCE.get_or_init(|| {});
}

#[cfg(test)]
pub(crate) fn find(key: impl ToArcString) -> Option<i32> {
    let key = key.to_arc_string();
    if key.as_str() == "one" {
        Some(1)
    } else {
        None
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    #[test]
    fn passes_before() {
        crate::init(None);
        temper_std::init(None);
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        {
            let actual = super::find("one");
            let expected: i32 = 1;
            test.assert(
                actual == Some(expected),
                Arc::new(move || {
                    Arc::new(format!(
                        "expected find(\"one\") == ({expected}) not ({})",
                        if let Some(actual) = actual {
                            Arc::new(actual.to_string())
                        } else {
                            Arc::new("null".to_string())
                        }
                    ))
                }),
            );
        }
        work.finish();
        test.soft_fail_to_hard();
    }

    #[test]
    fn fails_on_purpose() {
        crate::init(None);
        temper_std::init(None);
        let test = temper_std::testing::Test::new();
        let _work = temper_core::TestWork::begin(crate::support::config().runner());
        test.fail("failed on purpose");
        panic!();
    }

    #[test]
    fn narrows_after_fail() {
        crate::init(None);
        temper_std::init(None);
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        let n = super::find("one");
        if n.is_none() {
            test.fail("one not found");
            panic!();
        }
        {
            let actual = n.unwrap().wrapping_add(1);
            let expected: i32 = 2;
            test.assert(
                actual == expected,
                Arc::new(move || Arc::new(format!("expected n + 1 == ({expected}) not ({actual})"))),
            );
        }
        work.finish();
        test.soft_fail_to_hard();
    }

    #[test]
    fn fails_before_narrowing() {
        crate::init(None);
        temper_std::init(None);
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        let n = super::find("two");
        if n.is_none() {
            test.fail("two not found");
            panic!();
        }
        test.assert(
            n.unwrap().wrapping_add(1) == 3,
            Arc::new(move || Arc::new("went on".to_string())),
        );
        work.finish();
        test.soft_fail_to_hard();
    }

    #[test]
    fn collects_soft_failures() {
        crate::init(None);
        temper_std::init(None);
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        test.assert(
            1i32.wrapping_add(1) == 3,
            Arc::new(move || Arc::new("first".to_string())),
        );
        test.assert(true, Arc::new(move || Arc::new("not shown".to_string())));
        test.assert(
            2i32.wrapping_add(2) == 5,
            Arc::new(move || Arc::new("second".to_string())),
        );
        work.finish();
        test.soft_fail_to_hard();
    }

    #[test]
    fn fails_hard_after_soft_failures() {
        crate::init(None);
        temper_std::init(None);
        let test = temper_std::testing::Test::new();
        let _work = temper_core::TestWork::begin(crate::support::config().runner());
        test.assert(false, Arc::new(move || Arc::new("soft before".to_string())));
        test.fail("then hard");
        panic!();
    }

    #[test]
    fn fails_a_hard_assertion() {
        crate::init(None);
        temper_std::init(None);
        let test = temper_std::testing::Test::new();
        let _work = temper_core::TestWork::begin(crate::support::config().runner());
        test.assert_hard(
            1i32.wrapping_add(1) == 3,
            Arc::new(move || Arc::new("hard assertion".to_string())),
        );
        test.fail("swallowed");
        panic!();
    }

    #[test]
    fn hardens_soft_failures() {
        crate::init(None);
        temper_std::init(None);
        let test = temper_std::testing::Test::new();
        let _work = temper_core::TestWork::begin(crate::support::config().runner());
        test.assert(false, Arc::new(move || Arc::new("soft only".to_string())));
        test.soft_fail_to_hard();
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
            let actual = super::find("one");
            let expected: i32 = 1;
            test.assert(
                actual == Some(expected),
                Arc::new(move || {
                    Arc::new(format!(
                        "expected find(\"one\") == ({expected}) not ({})",
                        if let Some(actual) = actual {
                            Arc::new(actual.to_string())
                        } else {
                            Arc::new("null".to_string())
                        }
                    ))
                }),
            );
        }
        work.finish();
        test.soft_fail_to_hard();
    }
}
