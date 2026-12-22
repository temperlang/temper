use std::sync::{Arc, OnceLock};
use temper_core::ToArcString;

pub(crate) fn init() -> temper_core::Result<()> {
    static INIT_ONCE: OnceLock<temper_core::Result<()>> = OnceLock::new();
    INIT_ONCE
        .get_or_init(|| {
            FIRST_ID.set(1).unwrap_or_else(|_| panic!());
            Ok(())
        })
        .clone()
}

struct StateStruct {
    id: i32,
}

#[derive(Clone)]
pub struct State(Arc<StateStruct>);

impl State {
    pub fn new(id: i32) -> State {
        State(Arc::new(StateStruct { id }))
    }

    pub fn id(&self) -> i32 {
        self.0.id
    }
}

temper_core::impl_any_value_trait!(State, []);

struct EngineStruct {
    n: i32,
}

#[derive(Clone)]
pub struct Engine(Arc<EngineStruct>);

impl Engine {
    pub fn new(n: i32) -> Engine {
        Engine(Arc::new(EngineStruct { n }))
    }

    pub fn n(&self) -> i32 {
        self.0.n
    }
}

temper_core::impl_any_value_trait!(Engine, []);

struct PartsStruct {
    count: i32,
}

#[derive(Clone)]
pub struct Parts(Arc<PartsStruct>);

impl Parts {
    pub fn new(count: i32) -> Parts {
        Parts(Arc::new(PartsStruct { count }))
    }

    pub fn count(&self) -> i32 {
        self.0.count
    }
}

temper_core::impl_any_value_trait!(Parts, []);

static FIRST_ID: OnceLock<i32> = OnceLock::new();

pub fn first_id() -> i32 {
    *crate::support::initialized(|| FIRST_ID.get())
}

struct SpotStruct {
    x: i32,
    y: i32,
}

#[derive(Clone)]
pub struct Spot(Arc<SpotStruct>);

impl Spot {
    pub fn new(x: i32, y: i32) -> Spot {
        Spot(Arc::new(SpotStruct { x, y }))
    }

    pub fn x(&self) -> i32 {
        self.0.x
    }

    pub fn y(&self) -> i32 {
        self.0.y
    }
}

temper_core::impl_any_value_trait!(Spot, []);

struct TagStruct {
    name: Option<Arc<String>>,
    size: i32,
}

#[derive(Clone)]
pub struct Tag(Arc<TagStruct>);

impl Tag {
    pub fn new(name: Option<impl ToArcString>, size: Option<i32>) -> Tag {
        let name = name.map(|x| x.to_arc_string());
        let size = size.unwrap_or(1);
        Tag(Arc::new(TagStruct { name, size }))
    }

    pub fn with(&self, n: i32) -> i32 {
        self.0.size.wrapping_add(n)
    }

    pub fn name(&self) -> Option<Arc<String>> {
        self.0.name.clone()
    }

    pub fn size(&self) -> i32 {
        self.0.size
    }
}

temper_core::impl_any_value_trait!(Tag, []);

struct BothStruct<T: Clone + Send + Sync + 'static> {
    first: T,
    second: T,
}

#[derive(Clone)]
pub struct Both<T: Clone + Send + Sync + 'static>(Arc<BothStruct<T>>);

impl<T: Clone + Send + Sync + 'static> Both<T> {
    pub fn new(first: T, second: T) -> Both<T> {
        Both(Arc::new(BothStruct { first, second }))
    }

    pub fn first(&self) -> T {
        self.0.first.clone()
    }

    pub fn second(&self) -> T {
        self.0.second.clone()
    }
}

temper_core::impl_any_value_trait!(Both<T>, []);

pub mod builders {
    use super::*;

    #[derive(Clone)]
    pub struct SpotBuilder {
        pub x: i32,
        pub y: i32,
    }

    impl SpotBuilder {
        pub fn build(self) -> Spot {
            Spot::new(self.x, self.y)
        }
    }

    #[derive(Clone)]
    pub struct TagBuilder {
        pub name: Option<Arc<String>>,
    }

    #[derive(Clone)]
    pub struct TagOptions {
        selfish: TagBuilder,
        size: Option<i32>,
    }

    impl TagOptions {
        pub fn new(selfish: TagBuilder) -> Self {
            Self {
                selfish,
                size: None,
            }
        }

        pub fn size(mut self, size: i32) -> Self {
            self.size = Some(size);
            self
        }

        pub fn build(self) -> Tag {
            Tag::new(self.selfish.name, self.size)
        }
    }

    impl TagBuilder {
        pub fn build(self) -> Tag {
            self.options().build()
        }

        pub fn options(self) -> TagOptions {
            TagOptions::new(self)
        }
    }

    #[derive(Clone)]
    pub struct BothBuilder<T: Clone + Send + Sync + 'static> {
        pub first: T,
        pub second: T,
    }

    impl<T: Clone + Send + Sync + 'static> BothBuilder<T> {
        pub fn build(self) -> Both<T> {
            Both::new(self.first, self.second)
        }
    }
}
