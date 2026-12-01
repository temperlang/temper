use std::sync::OnceLock;

pub(crate) fn init() {
    static INIT_ONCE: OnceLock<()> = OnceLock::new();
    INIT_ONCE.get_or_init(|| {
        let counter = Counter::new();
        counter.add(2);
        counter.add(3);
        println!("counter.total(): {}", counter.total());
        println!("new Doubler().twice(5): {}", Doubler::new().twice(5));
    });
}

pub use crate::_connected::Counter;
pub use crate::_connected::Doubler;
