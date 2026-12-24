//! Services (Temper RFC 674): `import(I)` of an interface links to the
//! implementation the environment provides for `I`, keyed by `I`'s qname.

use crate::{AnyValue, AsAnyValue, Error, Result};
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};

fn services() -> &'static Mutex<HashMap<String, AnyValue>> {
    static SERVICES: OnceLock<Mutex<HashMap<String, AnyValue>>> = OnceLock::new();
    SERVICES.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Makes `implementation` what later `link_service`s of the qname give.
pub fn provide_service(qname: &str, implementation: impl AsAnyValue) {
    let implementation = implementation.as_any_value();
    let mut services = services().lock().unwrap_or_else(|e| e.into_inner());
    services.insert(qname.to_string(), implementation);
}

/// The implementation provided for the interface `T`, by its qname, as
/// `T`'s handle: an error, a bubble, if none is or it isn't a `T`.
pub fn link_service<T: 'static>(qname: &str) -> Result<T> {
    let found = {
        let services = services().lock().unwrap_or_else(|e| e.into_inner());
        services.get(qname).cloned()
    };
    found.and_then(crate::cast::<T>).ok_or_else(Error::new)
}

/// 64 random bits for std/random's `SystemStrongRandom`: a counter hashed
/// by a hasher that Rust's std keys from the operating system's
/// randomness, so no dependency is needed.
pub fn system_strong_random_int64() -> i64 {
    use std::collections::hash_map::RandomState;
    use std::hash::{BuildHasher, Hasher};
    use std::sync::atomic::{AtomicU64, Ordering};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let mut hasher = RandomState::new().build_hasher();
    hasher.write_u64(COUNTER.fetch_add(1, Ordering::Relaxed));
    hasher.finish() as i64
}
