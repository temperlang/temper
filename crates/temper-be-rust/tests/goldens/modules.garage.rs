use std::sync::{Arc, OnceLock};

pub(crate) fn init() -> temper_core::Result<()> {
    static INIT_ONCE: OnceLock<temper_core::Result<()>> = OnceLock::new();
    INIT_ONCE.get_or_init(|| Ok(())).clone()
}

pub(crate) trait EngineTrait:
    temper_core::AsAnyValue + temper_core::AnyValueTrait + Send + Sync
{
    #[allow(dead_code)]
    fn clone_boxed(&self) -> Engine;
}

#[derive(Clone)]
pub(crate) struct Engine(Arc<dyn EngineTrait>);

impl Engine {
    pub fn new(selfish: impl EngineTrait + 'static) -> Engine {
        Engine(Arc::new(selfish))
    }
}

impl EngineTrait for Engine {
    fn clone_boxed(&self) -> Engine {
        EngineTrait::clone_boxed(&*self.0)
    }
}

temper_core::impl_any_value_trait_for_interface!(Engine);

impl std::ops::Deref for Engine {
    type Target = dyn EngineTrait;

    fn deref(&self) -> &Self::Target {
        &*self.0
    }
}

struct DieselStruct {
    n: i32,
}

#[derive(Clone)]
pub(crate) struct Diesel(Arc<DieselStruct>);

impl Diesel {
    pub fn new(n: i32) -> Diesel {
        Diesel(Arc::new(DieselStruct { n }))
    }
}

impl EngineTrait for Diesel {
    fn clone_boxed(&self) -> Engine {
        Engine::new(self.clone())
    }
}

temper_core::impl_any_value_trait!(Diesel, [Engine]);

pub(crate) fn kind(engine: Engine) -> Arc<String> {
    if temper_core::is::<Diesel>(engine.clone()) {
        Arc::new(format!(
            "diesel {}",
            temper_core::cast::<Diesel>(engine.clone()).unwrap().0.n
        ))
    } else {
        Arc::new("other".to_string())
    }
}

pub fn garage() -> Arc<String> {
    let parts = crate::core::Ratio::new(1, 2);
    let state = crate::state::State::new(3);
    Arc::new(format!(
        "{} parts {} state {}",
        kind(Engine::new(Diesel::new(
            crate::state::first_id().wrapping_add(1),
        ))),
        parts.d(),
        state.id()
    ))
}
