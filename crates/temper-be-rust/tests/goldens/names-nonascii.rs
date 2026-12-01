use std::sync::OnceLock;
use temper_core::ToArcString;

pub(crate) fn init() {
    static INIT_ONCE: OnceLock<()> = OnceLock::new();
    INIT_ONCE.get_or_init(|| {
        say_hello("World");
    });
}

pub(crate) fn say_hello(όνομα: impl ToArcString) {
    let όνομα = όνομα.to_arc_string();
    println!("Hello, {όνομα}!");
}
