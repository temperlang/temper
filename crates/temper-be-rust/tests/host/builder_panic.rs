use std::panic::{AssertUnwindSafe, catch_unwind};
use std::sync::{Arc, RwLock};
use temper_core::bytes::builder;

fn message(caught: Box<dyn std::any::Any + Send>) -> String {
    match caught.downcast::<String>() {
        Ok(text) => *text,
        Err(other) => other.downcast::<&str>().map_or_else(|_| "?".into(), |t| t.to_string()),
    }
}

fn main() {
    std::panic::set_hook(Box::new(|_| {}));
    let b = Arc::new(RwLock::new(Vec::new()));
    builder::append_u8(&b, 1);
    let value = catch_unwind(AssertUnwindSafe(|| builder::set_u8(&b, 0, 300)));
    let span = catch_unwind(AssertUnwindSafe(|| builder::set_u16_be(&b, 0, 5)));
    let both = catch_unwind(AssertUnwindSafe(|| builder::set_u8(&b, 5, 300)));
    let append = catch_unwind(AssertUnwindSafe(|| builder::append_u16_be(&b, -1)));
    builder::append_u8(&b, 2);
    builder::set_u8(&b, 0, 3);
    println!("{}", message(value.unwrap_err()));
    println!("{}", message(span.unwrap_err()));
    println!("{}", message(both.unwrap_err()));
    println!("{}", message(append.unwrap_err()));
    println!("{:?}", builder::to_bytes(&b));
}
