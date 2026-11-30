use std::sync::{Arc, OnceLock};

pub(crate) fn init() -> temper_core::Result<()> {
    static INIT_ONCE: OnceLock<temper_core::Result<()>> = OnceLock::new();
    INIT_ONCE
        .get_or_init(|| {
            println!("before");
            let shapes: temper_core::List<Shape> =
                Arc::new(vec![Shape::new(Square::new(2)), Shape::new(Circle::new())]);
            let total = (|| {
                let side = temper_core::cast::<Square>(temper_core::ListedTrait::get(&shapes, 1))
                    .unwrap()
                    .0
                    .side;
                Ok::<_, Arc<dyn temper_core::Failure>>(
                    count_errors::parse_count("two")?.wrapping_add(checked(side)?),
                )
            })()
            .unwrap_or_else(|e| {
                println!("caught {}", e.message());
                -1
            });
            println!("after {total}");
            Ok(())
        })
        .clone()
}

#[derive(Clone, Debug)]
#[non_exhaustive]
pub enum OopsError {
    Oops(Oops),
}

temper_core::impl_failure_enum!(OopsError, Oops(Oops));

struct OopsStruct {
    cause: temper_core::Cause,
}

#[derive(Clone)]
pub struct Oops(Arc<OopsStruct>);

impl Oops {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Oops {
        Oops(Arc::new(OopsStruct {
            cause: temper_core::Cause::new(),
        }))
    }

    pub fn message(&self) -> Arc<String> {
        Arc::new("oops".to_string())
    }
}

temper_core::impl_failure!(Oops, message, cause);

temper_core::impl_any_value_trait!(Oops, [OopsError]);

pub fn host_fails(n: i32) -> Result<i32, Oops> {
    crate::_connected::host_fails(n)
}

pub fn specific(f: Arc<dyn Fn() -> Result<i32, Oops> + Send + Sync>) -> i32 {
    f().unwrap_or(-1)
}

pub fn host_broken() -> temper_core::Promise<i32> {
    crate::_connected::host_broken()
}

pub trait ShapeTrait: temper_core::AsAnyValue + temper_core::AnyValueTrait + Send + Sync {
    fn clone_boxed(&self) -> Shape;
}

#[derive(Clone)]
pub struct Shape(Arc<dyn ShapeTrait>);

impl Shape {
    pub fn new(selfish: impl ShapeTrait + 'static) -> Shape {
        Shape(Arc::new(selfish))
    }
}

impl ShapeTrait for Shape {
    fn clone_boxed(&self) -> Shape {
        ShapeTrait::clone_boxed(&*self.0)
    }
}

temper_core::impl_any_value_trait_for_interface!(Shape);

impl std::ops::Deref for Shape {
    type Target = dyn ShapeTrait;

    fn deref(&self) -> &Self::Target {
        &*self.0
    }
}

struct SquareStruct {
    side: i32,
}

#[derive(Clone)]
pub struct Square(Arc<SquareStruct>);

impl Square {
    pub fn new(side: i32) -> Square {
        Square(Arc::new(SquareStruct { side }))
    }

    pub fn side(&self) -> i32 {
        self.0.side
    }
}

impl ShapeTrait for Square {
    fn clone_boxed(&self) -> Shape {
        Shape::new(self.clone())
    }
}

temper_core::impl_any_value_trait!(Square, [Shape]);

struct CircleStruct {}

#[derive(Clone)]
pub struct Circle(Arc<CircleStruct>);

impl Circle {
    #[allow(clippy::new_without_default)]
    pub fn new() -> Circle {
        Circle(Arc::new(CircleStruct {}))
    }
}

impl ShapeTrait for Circle {
    fn clone_boxed(&self) -> Shape {
        Shape::new(self.clone())
    }
}

temper_core::impl_any_value_trait!(Circle, [Shape]);

pub(crate) fn checked(n: i32) -> Result<i32, Oops> {
    if n < 0 {
        return Err(Oops::new());
    }
    Ok(n)
}
