// A host's exception is a panic on Rust, whose errors are values.
pub(crate) fn host_fails(_n: i32) -> Result<i32, crate::Oops> {
    panic!("host io failed")
}

// A promise host code breaks as Temper does, as Rust has no exception of
// a promise's.
pub(crate) fn host_broken() -> temper_core::Promise<i32> {
    let broken = temper_core::PromiseBuilder::new();
    broken.break_promise();
    broken.promise()
}
