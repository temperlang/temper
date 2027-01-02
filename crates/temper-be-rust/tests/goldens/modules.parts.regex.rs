use std::sync::{Arc, OnceLock};

pub(crate) fn init() -> temper_core::Result<()> {
    static INIT_ONCE: OnceLock<temper_core::Result<()>> = OnceLock::new();
    INIT_ONCE.get_or_init(|| Ok(())).clone()
}

pub fn wheels() -> i32 {
    4
}

struct WheelStruct {}

#[derive(Clone)]
pub struct Wheel(Arc<WheelStruct>);

impl Wheel {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Wheel {
        Wheel(Arc::new(WheelStruct {}))
    }

    pub fn spokes(&self) -> i32 {
        wheels().wrapping_add(
            temper_std::regex::one_or_more(
                temper_std::regex::RegexNode::new(temper_std::regex::dot()),
                None,
            )
            .min(),
        )
    }
}

temper_core::impl_any_value_trait!(Wheel, []);
