//! Services (Temper RFC 674): `import(I)` of an interface calls the
//! provider the environment has for `I`, keyed by `I`'s qname, and gives
//! what it makes.

use crate::{AnyValue, AsAnyValue, Error, Result};
use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};

type Provider = Arc<dyn Fn() -> AnyValue + Send + Sync>;

fn services() -> &'static Mutex<HashMap<String, Provider>> {
    static SERVICES: OnceLock<Mutex<HashMap<String, Provider>>> = OnceLock::new();
    SERVICES.get_or_init(|| Mutex::new(HashMap::new()))
}

/// Makes `provider` what later `link_service`s of the qname call.
pub fn provide_service<T: AsAnyValue + 'static>(
    qname: &str,
    provider: Arc<dyn Fn() -> T + Send + Sync>,
) {
    let provider: Provider = Arc::new(move || provider().as_any_value());
    let mut services = services().lock().unwrap_or_else(|e| e.into_inner());
    services.insert(qname.to_string(), provider);
}

/// What the provider for the interface `T` makes, by `T`'s qname, as
/// `T`'s handle: an error, a bubble, if there's no provider or it makes
/// something else. The provider runs outside the lock, so it may link too.
pub fn link_service<T: 'static>(qname: &str) -> Result<T> {
    let provider = {
        let services = services().lock().unwrap_or_else(|e| e.into_inner());
        services.get(qname).cloned()
    };
    (provider.map(|provider| provider()))
        .and_then(crate::cast::<T>)
        .ok_or_else(Error::new)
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
