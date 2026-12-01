use std::sync::OnceLock;

pub(crate) fn init() {
    static INIT_ONCE: OnceLock<()> = OnceLock::new();
    INIT_ONCE.get_or_init(|| {
        let x = crate::exporter::ExportedClass::new(42);
        println!("foo = {}", x.foo());
    });
}
