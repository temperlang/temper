use std::sync::OnceLock;

pub(crate) fn init() {
    static INIT_ONCE: OnceLock<()> = OnceLock::new();
    INIT_ONCE.get_or_init(|| {});
}

pub fn host_fails(n: i32) -> i32 {
    crate::_connected::host_fails(n)
}

pub fn host_fails_test() {
    crate::_connected::host_fails_test()
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;

    #[test]
    fn host_errors_are_panics() {
        crate::init(None);
        temper_std::init(None);
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        test.assert_panics(
            Arc::new(move || {
                super::host_fails(1);
            }),
            Some("host error 1"),
        );
        test.assert_panics(
            Arc::new(move || {
                super::host_fails(2);
            }),
            Some("host error 2"),
        );
        test.assert_panics(
            Arc::new(move || {
                super::host_fails(3);
            }),
            Some("host error 3"),
        );
        work.finish();
        test.soft_fail_to_hard();
    }

    #[test]
    fn host_test_failure_is_no_panic() {
        crate::init(None);
        temper_std::init(None);
        let test = temper_std::testing::Test::new();
        let work = temper_core::TestWork::begin(crate::support::config().runner());
        test.assert_panics(
            Arc::new(move || {
                super::host_fails_test();
            }),
            None::<Arc<String>>,
        );
        work.finish();
        test.soft_fail_to_hard();
    }
}
