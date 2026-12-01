use std::sync::OnceLock;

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
mod tests {
    use std::sync::Arc;

    #[test]
    fn passes_before() {
        crate::init(None);
        temper_std::init(None);
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        {
            let actual = 1i32.wrapping_add(1);
            let expected: i32 = 2;
            test.assert(
                actual == expected,
                Arc::new(move || Arc::new(format!("expected 1 + 1 == ({expected}) not ({actual})"))),
            );
        }
        work.finish();
        test.soft_fail_to_hard();
    }

    #[test]
    fn panics_reading_past_the_end() {
        crate::init(None);
        temper_std::init(None);
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        let n = super::at(Arc::new(vec![1, 2]), 5);
        {
            let actual = n;
            let expected: i32 = -1;
            test.assert(
                actual == expected,
                Arc::new(move || Arc::new(format!("expected n == ({expected}) not ({actual})"))),
            );
        }
        work.finish();
        test.soft_fail_to_hard();
    }

    #[test]
    fn dies_outright() {
        crate::init(None);
        temper_std::init(None);
        let _test = temper_std::testing::Test::new();
        let _work = temper_core::TestWork::begin(crate::support::config().runner());
        panic!();
    }

    #[test]
    fn fails_an_assertion() {
        crate::init(None);
        temper_std::init(None);
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        test.assert(
            1i32.wrapping_add(1) == 3,
            Arc::new(move || Arc::new("wrong on purpose".to_string())),
        );
        work.finish();
        test.soft_fail_to_hard();
    }

    #[test]
    fn passes_after() {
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
    fn dies_after_failing() {
        crate::init(None);
        temper_std::init(None);
        let test = temper_std::testing::Test::new();
        let _work = temper_core::TestWork::begin(crate::support::config().runner());
        test.assert(
            1i32.wrapping_add(1) == 3,
            Arc::new(move || Arc::new("failed before".to_string())),
        );
        panic!();
    }
}
