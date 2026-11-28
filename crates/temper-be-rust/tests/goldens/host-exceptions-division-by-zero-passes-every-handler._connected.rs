// A host's exception is a panic on Rust, whose errors are values.
pub(crate) fn host_fails(_n: i32) -> Result<i32, crate::Oops> {
    panic!("host io failed")
}
