use std::any::{Any, TypeId};
use std::collections::VecDeque;
use std::mem::forget;
use std::sync::{Arc, RwLock};

// The failure macros name the crate's items by its name, here too.
extern crate self as temper_core;

pub mod failure;
pub use failure::{
    into_ok, with_cause, BrokenGenerator, BrokenPromise, Cause, CoreError, Failure,
    InvalidCodePoint, MissingKey, ParseError,
};
pub mod float64;
pub mod generator;
pub use generator::{Generator, GeneratorTrait, SafeGenerator, SafeGeneratorTrait};
pub mod listed;
pub use listed::{List, ListBuilder, Listed, ListedTrait, ToList, ToListBuilder, ToListed};
pub mod mapped;
pub use mapped::{Map, MapBuilder, Mapped, MappedTrait, Pair};
pub mod promise;
#[cfg(feature = "test-work")]
pub use promise::TestWork;
pub use promise::{
    in_turn, AsyncRunner, AsyncRunnerTrait, Hold, Promise, PromiseBuilder, SingleThreadAsyncRunner,
    Task,
};
pub mod string;
pub use string::AsStr;

// Accessors

// Putting these in a separate scope avoids deadlock when in a context where
// there's also a write to the same lock.

thread_local! {
    /// How many library inits are running on this thread, nested.
    static INITIALIZING: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// Runs a library's init, marking this thread as initializing meanwhile, so a
/// read of a module-level value that isn't set yet panics rather than
/// re-entering init.
pub fn initializing<T>(init: impl FnOnce() -> T) -> T {
    struct Guard;
    impl Drop for Guard {
        fn drop(&mut self) {
            INITIALIZING.with(|depth| depth.set(depth.get() - 1));
        }
    }
    INITIALIZING.with(|depth| depth.set(depth.get() + 1));
    let _guard = Guard;
    init()
}

/// Reads a module-level value, first initializing its library if it isn't
/// set yet, so libraries work without an explicit `init` call. Libraries
/// initialize whole, each module after those it imports, as `init` does.
pub fn initialized<T>(get: impl Fn() -> Option<T>, init: impl FnOnce()) -> T {
    if let Some(value) = get() {
        return value;
    }
    if INITIALIZING.with(|depth| depth.get()) > 0 {
        panic!("Temper module-level value read before its module initialized it");
    }
    init();
    get().expect("Temper module-level value unset after its library's init")
}

pub fn read_locked<T: Clone>(x: &Arc<RwLock<T>>) -> T {
    x.read().unwrap().clone()
}

// AnyValue

#[macro_export]
macro_rules! impl_any_value_trait { // for concrete types
    // A macro body resolves names where it is used, in a module that may define its own `Option` or `Box`,
    // so every std name here is written out in full.
    // Two versions here. One for type args and one without.
    ($type:ident$(<$($param:tt),*>)?, [$($target:ty),*] $(where $($bounds:tt)*)?) => {
        impl$(<$($param: std::clone::Clone + std::marker::Send + std::marker::Sync + 'static),*>)? temper_core::AnyValueTrait for $type $(<$($param),*>)?
        $(where $($bounds)*)?
        {
            fn cast(&self, type_id: std::any::TypeId) -> std::option::Option<std::boxed::Box<dyn std::any::Any>> {
                match () {
                    // Check the concrete type first, expecting it to be most common.
                    _ if type_id == std::any::TypeId::of::<$type$(<$($param),*>)?>() => std::option::Option::Some(std::boxed::Box::new(self.clone())),
                    $(
                        _ if type_id == std::any::TypeId::of::<$target>() => {
                            std::option::Option::Some(std::boxed::Box::new(<$target>::new(self.clone())))
                        }
                    )*
                    _ => std::option::Option::None,
                }
            }
            fn is(&self, type_id: std::any::TypeId) -> bool {
                type_id == std::any::TypeId::of::<$type$(<$($param),*>)?>()
                $(|| type_id == std::any::TypeId::of::<$target>())*
            }
            fn ptr_id(&self) -> usize {
                std::sync::Arc::as_ptr(&self.0) as usize
            }
        }

        impl$(<$($param: std::clone::Clone + std::marker::Send + std::marker::Sync + 'static),*>)? temper_core::AsAnyValue for $type$(<$($param),*>)?
        $(where $($bounds)*)?
        {
            fn as_any_value(&self) -> temper_core::AnyValue {
                temper_core::AnyValue::new(self.clone())
            }
        }
    };
}

#[macro_export]
macro_rules! impl_any_value_trait_for_interface { // for abstract types
    ($type:ident $(<$($param:tt),*>)? $(where $($bounds:tt)*)?) => {
        impl$(<$($param: std::clone::Clone + std::marker::Send + std::marker::Sync + 'static),*>)? temper_core::AnyValueTrait for $type $(<$($param),*>)?
        $(where $($bounds)*)?
        {
            fn cast(&self, type_id: std::any::TypeId) -> std::option::Option<std::boxed::Box<dyn std::any::Any>> {
                temper_core::AnyValueTrait::cast(&*self.0, type_id)
            }
            fn is(&self, type_id: std::any::TypeId) -> bool {
                temper_core::AnyValueTrait::is(&*self.0, type_id)
            }
            fn ptr_id(&self) -> usize {
                temper_core::AnyValueTrait::ptr_id(&*self.0)
            }
        }

        impl$(<$($param: std::clone::Clone + std::marker::Send + std::marker::Sync + 'static),*>)? temper_core::AsAnyValue for $type $(<$($param),*>)?
        $(where $($bounds)*)?
        {
            fn as_any_value(&self) -> temper_core::AnyValue {
                temper_core::AsAnyValue::as_any_value(&*self.0)
            }
        }
    };
}

pub trait AsAnyValue {
    fn as_any_value(&self) -> AnyValue;
}

pub fn cast<T: 'static>(any_value: impl AsAnyValue) -> Option<T> {
    let any_value = any_value.as_any_value();
    let type_id = TypeId::of::<T>();
    if type_id == TypeId::of::<AnyValue>() {
        // We have an AnyValue, but we need to convince Rust that it's a T.
        // This special case prevents needing to handle it in every impl.
        let ptr = &any_value as *const AnyValue as *const T;
        let result = Some(unsafe { ptr.read() });
        // But don't decrement the instance above, since ptr read doesn't move.
        forget(any_value);
        return result;
    }
    let down = any_value.cast(type_id)?.downcast::<T>();
    Some(*down.expect("valid cast result"))
}

pub fn is<T: 'static>(any_value: impl AsAnyValue) -> bool {
    let type_id = TypeId::of::<T>();
    if type_id == TypeId::of::<AnyValue>() {
        return true;
    }
    any_value.as_any_value().is(type_id)
}

pub trait AnyValueTrait: Send + Sync {
    // Supports also casting to supertraits of the base type.
    fn cast(&self, type_id: TypeId) -> Option<Box<dyn Any>>;
    fn is(&self, type_id: TypeId) -> bool;
    fn ptr_id(&self) -> usize;
}

#[derive(Clone)]
pub struct AnyValue(std::sync::Arc<dyn AnyValueTrait>);

impl AnyValue {
    pub fn new(selfish: impl AnyValueTrait + 'static) -> AnyValue {
        AnyValue(std::sync::Arc::new(selfish))
    }
}

impl AnyValueTrait for AnyValue {
    fn cast(&self, type_id: TypeId) -> Option<Box<dyn Any>> {
        self.0.cast(type_id)
    }

    fn is(&self, type_id: TypeId) -> bool {
        self.0.is(type_id)
    }

    fn ptr_id(&self) -> usize {
        self.0.ptr_id()
    }
}

impl AsAnyValue for AnyValue {
    fn as_any_value(&self) -> AnyValue {
        self.clone()
    }
}

impl std::ops::Deref for AnyValue {
    type Target = dyn AnyValueTrait;
    fn deref(&self) -> &Self::Target {
        &(*self.0)
    }
}

// AnyValue for function values, which no `is` or `as` names: only
// `AnyValue` sees one.

struct FunAnyValue<F: ?Sized + Send + Sync + 'static>(Arc<F>);

impl<F: ?Sized + Send + Sync + 'static> AnyValueTrait for FunAnyValue<F> {
    fn cast(&self, _type_id: TypeId) -> Option<Box<dyn Any>> {
        None
    }

    fn is(&self, _type_id: TypeId) -> bool {
        false
    }

    fn ptr_id(&self) -> usize {
        Arc::as_ptr(&self.0) as *const () as usize
    }
}

/// A function value, an `Arc` of a closure or of a `dyn Fn`, as an
/// `AnyValue`.
pub fn fun_any_value<F: ?Sized + Send + Sync + 'static>(f: Arc<F>) -> AnyValue {
    AnyValue::new(FunAnyValue(f))
}

// AnyValue for ()

impl AnyValueTrait for () {
    fn cast(&self, type_id: TypeId) -> Option<Box<dyn Any>> {
        match () {
            _ if type_id == TypeId::of::<()>() => Some(Box::new(())),
            _ => None,
        }
    }

    fn is(&self, type_id: TypeId) -> bool {
        type_id == TypeId::of::<()>()
    }

    fn ptr_id(&self) -> usize {
        self as *const _ as usize
    }
}

impl AsAnyValue for () {
    fn as_any_value(&self) -> AnyValue {
        AnyValue::new(())
    }
}

// AnyValue for bool

impl AnyValueTrait for bool {
    fn cast(&self, type_id: TypeId) -> Option<Box<dyn Any>> {
        match () {
            _ if type_id == TypeId::of::<bool>() => Some(Box::new(*self)),
            _ => None,
        }
    }

    fn is(&self, type_id: TypeId) -> bool {
        type_id == TypeId::of::<bool>()
    }

    fn ptr_id(&self) -> usize {
        self as *const _ as usize
    }
}

impl AsAnyValue for bool {
    fn as_any_value(&self) -> AnyValue {
        AnyValue::new(*self)
    }
}

// AnyValue for f64

impl AnyValueTrait for f64 {
    fn cast(&self, type_id: TypeId) -> Option<Box<dyn Any>> {
        match () {
            _ if type_id == TypeId::of::<f64>() => Some(Box::new(*self)),
            _ => None,
        }
    }

    fn is(&self, type_id: TypeId) -> bool {
        type_id == TypeId::of::<f64>()
    }

    fn ptr_id(&self) -> usize {
        self as *const _ as usize
    }
}

impl AsAnyValue for f64 {
    fn as_any_value(&self) -> AnyValue {
        AnyValue::new(*self)
    }
}

// AnyValue for i32

impl AnyValueTrait for i32 {
    fn cast(&self, type_id: TypeId) -> Option<Box<dyn Any>> {
        match () {
            _ if type_id == TypeId::of::<i32>() => Some(Box::new(*self)),
            _ => None,
        }
    }

    fn is(&self, type_id: TypeId) -> bool {
        type_id == TypeId::of::<i32>()
    }

    fn ptr_id(&self) -> usize {
        // Shouldn't actually use this for ints. TODO Keep out of AnyValueTrait?
        self as *const _ as usize
    }
}

impl AsAnyValue for i32 {
    fn as_any_value(&self) -> AnyValue {
        AnyValue::new(*self)
    }
}

// AnyValue for i64

impl AnyValueTrait for i64 {
    fn cast(&self, type_id: TypeId) -> Option<Box<dyn Any>> {
        match () {
            _ if type_id == TypeId::of::<i64>() => Some(Box::new(*self)),
            _ => None,
        }
    }

    fn is(&self, type_id: TypeId) -> bool {
        type_id == TypeId::of::<i64>()
    }

    fn ptr_id(&self) -> usize {
        // Shouldn't actually use this for ints. TODO Keep out of AnyValueTrait?
        self as *const _ as usize
    }
}

impl AsAnyValue for i64 {
    fn as_any_value(&self) -> AnyValue {
        AnyValue::new(*self)
    }
}

// AnyValue for Arc<String>

impl AnyValueTrait for Arc<String> {
    fn cast(&self, type_id: TypeId) -> Option<Box<dyn Any>> {
        match () {
            _ if type_id == TypeId::of::<Arc<String>>() => Some(Box::new(self.clone())),
            _ => None,
        }
    }

    fn is(&self, type_id: TypeId) -> bool {
        type_id == TypeId::of::<Arc<String>>()
    }

    fn ptr_id(&self) -> usize {
        Arc::as_ptr(self) as usize
    }
}

impl AsAnyValue for Arc<String> {
    fn as_any_value(&self) -> AnyValue {
        AnyValue::new(self.clone())
    }
}

// Config

#[derive(Clone)]
pub struct Config {
    runner: AsyncRunner,
}

impl Config {
    pub fn runner(&self) -> &AsyncRunner {
        &self.runner
    }
}

impl Default for Config {
    fn default() -> Self {
        ConfigBuilder::default().build()
    }
}

#[derive(Clone, Default)]
pub struct ConfigBuilder {
    runner: Option<AsyncRunner>,
}

impl ConfigBuilder {
    pub fn build(self) -> Config {
        Config {
            runner: self.runner.unwrap_or_else(SingleThreadAsyncRunner::new),
        }
    }

    pub fn set_runner(&mut self, runner: AsyncRunner) -> &mut Self {
        self.runner = Some(runner);
        self
    }
}

// BitVector, std's `std/collections`

// TODO Could use bit-vec crate or other, but our current needs are small.
// TODO And we might not want to expose some arbitrary 3rd-party crate for small needs.
#[derive(Clone)]
pub struct BitVector(Arc<RwLock<Vec<BitChunk>>>);
type BitChunk = u32;
const BIT_CHUNK_SIZE: usize = 8 * std::mem::size_of::<BitChunk>();

impl BitVector {
    /// Room for `capacity` bits, all false; a negative capacity is none.
    pub fn with_capacity(capacity: i32) -> BitVector {
        let capacity = usize::try_from(capacity).unwrap_or(0);
        let chunk_capacity = (capacity + BIT_CHUNK_SIZE - 1) / BIT_CHUNK_SIZE;
        let bits = Vec::with_capacity(chunk_capacity);
        BitVector(Arc::new(RwLock::new(bits)))
    }

    /// Panics for a negative index, as a list's set out of bounds does.
    fn split_index(index: i32) -> (usize, u32) {
        let Ok(index) = usize::try_from(index) else {
            // For length 0: a bit vector has none.
            index_out_of_bounds(index, 0);
        };
        (index / BIT_CHUNK_SIZE, 1 << (index % BIT_CHUNK_SIZE))
    }

    /// False past the end and at a negative index.
    pub fn get(&self, index: i32) -> bool {
        if index < 0 {
            return false;
        }
        let (chunk_index, bit) = BitVector::split_index(index);
        let chunks = self.0.read().unwrap();
        match chunks.get(chunk_index) {
            Some(chunk) => (chunk & bit) != 0,
            None => false,
        }
    }

    /// Grows to hold `index`; panics for a negative index.
    pub fn set(&self, index: i32, value: bool) {
        let (chunk_index, bit) = BitVector::split_index(index);
        let mut chunks = self.0.write().unwrap();
        if chunk_index >= chunks.len() {
            chunks.resize(chunk_index + 1, 0);
        }
        match value {
            true => chunks[chunk_index] |= bit,
            false => chunks[chunk_index] &= !bit,
        }
    }
}

// Queue, std's `std/collections`

pub type Queue<T> = Arc<RwLock<VecDeque<T>>>;

pub mod queue {
    use super::Queue;
    use std::collections::VecDeque;
    use std::sync::{Arc, RwLock};

    pub fn new<T>() -> Queue<T> {
        Arc::new(RwLock::new(VecDeque::new()))
    }

    pub fn add<T>(queue: &Queue<T>, value: T) {
        queue.write().unwrap().push_back(value);
    }

    pub fn is_empty<T>(queue: &Queue<T>) -> bool {
        queue.read().unwrap().is_empty()
    }

    /// Panics if empty, as reading a list out of bounds does.
    pub fn remove_first<T>(queue: &Queue<T>) -> T {
        let first = queue.write().unwrap().pop_front();
        first.unwrap_or_else(|| crate::index_out_of_bounds(0, 0))
    }
}

// Error

/// Core's `Error`: any library's declared failure, what a module's init
/// and a test may fail with ([`Failure`]).
pub type Error = Arc<dyn Failure>;

/// A failure that nothing handled, from a program's `main`: a panic,
/// saying the failure's message, then each cause's on a line of its own,
/// `caused by: …`.
pub fn uncaught<T>(error: Error) -> T {
    let mut said = error.to_string();
    let mut cause = error.as_error().source();
    while let Some(c) = cause {
        said.push_str(&format!("\ncaused by: {c}"));
        cause = c.source();
    }
    panic!("uncaught failure: {said}")
}

pub fn i32_to_usize(i: i32) -> std::result::Result<usize, std::num::TryFromIntError> {
    i.try_into()
}

pub fn usize_to_i32(u: usize) -> std::result::Result<i32, std::num::TryFromIntError> {
    u.try_into()
}

/// Panics for an index out of bounds of a list or string of `length`, as
/// core's docs say reading or writing there does, with the message every
/// backend gives for a list; for a string, in its own units (UTF-8 bytes).
#[track_caller]
pub(crate) fn index_out_of_bounds(index: impl std::fmt::Display, length: usize) -> ! {
    panic!("index {index} out of bounds for length {length}")
}

// Ignore

pub fn ignore<T>(_: T) {}

// Testing

/// Runs `block`, giving whether it panicked, for std's
/// `Test.assertPanics`. The panic hook says nothing of a panic caught
/// here, so a test's failure, reported after, is the only one it shows.
/// What the block changed before it panicked stays changed, as std's
/// docs say; a value it was writing when it panicked is poisoned, so
/// reading it later panics too.
pub fn block_panics(block: Arc<dyn Fn() + Send + Sync>) -> bool {
    catch_quietly(|| block()).is_err()
}

/// Runs `block`, catching its panic, which the panic hook says nothing
/// of: for `block_panics`, and a test's async work ([`TestWork`]). A
/// caught panic comes with where it happened, as the hook would have
/// said (`file:line:col`).
pub(crate) fn catch_quietly(block: impl FnOnce()) -> std::result::Result<(), Caught> {
    use std::cell::{Cell, RefCell};
    use std::panic::{self, AssertUnwindSafe};
    thread_local! {
        // How many `catch_quietly` calls this thread is in.
        static CATCHING: Cell<u32> = const { Cell::new(0) };
        // Where this thread's latest quiet panic happened.
        static AT: RefCell<Option<String>> = const { RefCell::new(None) };
    }
    static QUIET: std::sync::Once = std::sync::Once::new();
    QUIET.call_once(|| {
        let reported = panic::take_hook();
        panic::set_hook(Box::new(move |info| match CATCHING.with(Cell::get) {
            0 => reported(info),
            _ => AT.with(|at| *at.borrow_mut() = info.location().map(|l| l.to_string())),
        }));
    });
    // Nothing stale, as from a `resume_unwind`, which skips the hook.
    AT.with(|at| at.borrow_mut().take());
    CATCHING.with(|c| c.set(c.get() + 1));
    let result = panic::catch_unwind(AssertUnwindSafe(block));
    CATCHING.with(|c| c.set(c.get() - 1));
    result.map_err(|payload| Caught {
        payload,
        at: AT.with(|at| at.borrow_mut().take()),
    })
}

/// A panic [`catch_quietly`] caught, and where it happened, if known,
/// which only tests' async work reads.
#[cfg_attr(not(feature = "test-work"), allow(dead_code))]
pub(crate) struct Caught {
    pub(crate) payload: Box<dyn Any + Send>,
    pub(crate) at: Option<String>,
}

// Parts

/// Runs `part`, a part of a function too big for rustc to compile
/// quickly in one (a long list literal, or a long run of statements), as
/// a function of its own, which a closure is.
pub fn part<T>(part: impl FnOnce() -> T) -> T {
    part()
}

// Int

pub fn int_to_string(i: i32, radix: Option<i32>) -> Arc<String> {
    int64_to_string(i as i64, radix)
}

// Int64

const MANTISSA_MAX_I64: i64 = 1i64 << 53;

/// The value as a float, or a `ParseError` where that isn't exact.
pub fn int64_to_float64(i: i64) -> std::result::Result<f64, ParseError> {
    match () {
        _ if i > -MANTISSA_MAX_I64 && i < MANTISSA_MAX_I64 => Ok(i as f64),
        _ => Err(ParseError::new("not exact as Float64")),
    }
}

/// The value as an `i32`, or a `ParseError` out of range.
pub fn int64_to_int32(i: i64) -> std::result::Result<i32, ParseError> {
    i32::try_from(i).map_err(|_| ParseError::new("out of Int32 range"))
}

pub fn int64_to_string(i: i64, radix: Option<i32>) -> Arc<String> {
    let radix = TryInto::<u64>::try_into(radix.unwrap_or(10)).unwrap();
    let negative = i < 0;
    let mut i = i.unsigned_abs();
    let mut result = vec![];
    loop {
        let value = i % radix;
        i /= radix;
        // Panics on radix outside 2 through 36, which is ok.
        result.push(char::from_digit(value as u32, radix as u32).unwrap() as u8);
        if i == 0 {
            break;
        }
    }
    if negative {
        result.push(b'-');
    }
    result.reverse();
    Arc::new(String::from_utf8(result).unwrap())
}

// Result

pub type Result<T> = std::result::Result<T, Error>;

// String

pub trait ToArcString {
    fn to_arc_string(self) -> Arc<String>;
}

impl ToArcString for Arc<String> {
    fn to_arc_string(self) -> Arc<String> {
        self
    }
}

impl ToArcString for char {
    fn to_arc_string(self) -> Arc<String> {
        Arc::new(self.to_string())
    }
}

impl ToArcString for String {
    fn to_arc_string(self) -> Arc<String> {
        Arc::new(self)
    }
}

impl ToArcString for &str {
    fn to_arc_string(self) -> Arc<String> {
        Arc::new(self.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn block_panics_catches_panics_nested_too() {
        assert!(!block_panics(Arc::new(|| {})));
        assert!(block_panics(Arc::new(|| panic!("inner"))));
        // What the inner calls gave, as an assertion failing in the
        // block would only be caught as its panic.
        let inner = Arc::new(std::sync::Mutex::new(Vec::new()));
        let seen = inner.clone();
        let outer = block_panics(Arc::new(move || {
            let mut seen = seen.lock().unwrap();
            seen.push(block_panics(Arc::new(|| panic!("inner"))));
            seen.push(block_panics(Arc::new(|| {})));
            drop(seen);
            panic!("outer");
        }));
        assert!(outer);
        assert_eq!(*inner.lock().unwrap(), [true, false]);
    }
}
