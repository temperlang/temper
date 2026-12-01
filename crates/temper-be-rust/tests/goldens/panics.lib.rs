mod r#mod;
mod support;

/// Initializes the library, once, with `config` or the default
/// configuration, and gives the runner of its async tasks.
pub fn init(config: Option<temper_core::Config>) -> temper_core::AsyncRunner {
    support::CONFIG.get_or_init(|| config.unwrap_or_default());
    temper_core::initializing(|| {
        temper_std::init(Some(support::config().clone()));
        r#mod::init();
    });
    support::config().runner().clone()
}
