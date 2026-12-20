use std::sync::{Arc, OnceLock, RwLock};
use temper_core::ToArcString;

pub(crate) fn init() -> temper_core::Result<()> {
    static INIT_ONCE: OnceLock<temper_core::Result<()>> = OnceLock::new();
    INIT_ONCE
        .get_or_init(|| {
            let builder = Arc::new(std::sync::RwLock::new(String::new()));
            temper_core::string::builder::append(&builder, Arc::new("Hi ".to_string()));
            temper_core::string::builder::append_code_point(&builder, 127759)?;
            let source = Arc::new("Wow!! Neato!".to_string());
            let bang_index = temper_core::string::step(&source, 0usize, 3);
            let space_index = temper_core::string::step(&source, bang_index, 2);
            temper_core::string::builder::append_between(
                &builder,
                source.clone(),
                bang_index,
                space_index,
            );
            let built = temper_core::string::builder::to_string(&builder);
            temper_core::string::builder::append(&builder, Arc::new("\n".to_string()));
            temper_core::string::builder::append(&builder, built.clone());
            println!("{}", temper_core::string::builder::to_string(&builder));
            if temper_core::string::builder::append_code_point(&builder, 1114112).is_err() {
                println!("High code blocked.");
            }
            if temper_core::string::builder::append_code_point(&builder, 55296).is_err() {
                println!("Surrogate blocked.");
            }
            println!("{}", temper_core::string::builder::to_string(&builder));
            temper_core::string::builder::clear(&builder);
            temper_core::string::builder::append(
                &builder,
                Arc::new("Back to square zero.".to_string()),
            );
            println!("{}", temper_core::string::builder::to_string(&builder));
            temper_core::string::builder::clear(&builder);
            temper_core::string::builder::append(
                &builder,
                Arc::new("a??=b??/c??>d???e".to_string()),
            );
            let marks = temper_core::string::builder::to_string(&builder);
            println!("{marks}");
            println!("Same: {}", marks.as_str() == "a??=b??/c??>d???e");
            temper_core::string::builder::clear(&builder);
            temper_core::string::builder::append(&builder, Arc::new("??".to_string()));
            if temper_core::string::builder::append_code_point(&builder, 1).is_err() {
                println!("No U+1.");
            }
            temper_core::string::builder::append(&builder, Arc::new("0".to_string()));
            if temper_core::string::builder::append_code_point(&builder, 8364).is_err() {
                println!("No euro.");
            }
            temper_core::string::builder::append(&builder, Arc::new("1".to_string()));
            println!(
                "Digits after escapes: {}",
                temper_core::string::builder::to_string(&builder).as_str() == "??\u{1}0€1"
            );
            let owner = StringBuilderOwner::new(Arc::new(std::sync::RwLock::new(String::new())));
            temper_core::string::builder::append(
                &owner.0.builder,
                Arc::new("Hi from inside.".to_string()),
            );
            println!(
                "{}",
                temper_core::string::builder::to_string(&owner.0.builder)
            );
            temper_core::string::builder::clear(&builder);
            temper_core::string::builder::append(&builder, Arc::new("a".to_string()));
            temper_core::string::builder::append(&builder, spaced(builder.clone(), "b"));
            let cd = Arc::new("cd".to_string());
            temper_core::string::builder::append_between(
                &builder,
                spaced(builder.clone(), cd.clone()),
                0usize,
                cd.len(),
            );
            println!("[{}]", temper_core::string::builder::to_string(&builder));
            let joiner = Joiner::new(Arc::new(std::sync::RwLock::new(String::new())));
            joiner.add("x");
            joiner.add("y");
            joiner.add("z");
            println!(
                "[{}]",
                temper_core::string::builder::to_string(&joiner.0.parts)
            );
            Ok(())
        })
        .clone()
}

struct StringBuilderOwnerStruct {
    builder: Arc<std::sync::RwLock<String>>,
}

#[derive(Clone)]
pub(crate) struct StringBuilderOwner(Arc<StringBuilderOwnerStruct>);

impl StringBuilderOwner {
    pub fn new(builder: Arc<std::sync::RwLock<String>>) -> StringBuilderOwner {
        StringBuilderOwner(Arc::new(StringBuilderOwnerStruct { builder }))
    }
}

temper_core::impl_any_value_trait!(StringBuilderOwner, []);

pub(crate) fn spaced(b: Arc<std::sync::RwLock<String>>, s: impl ToArcString) -> Arc<String> {
    let s = s.to_arc_string();
    temper_core::string::builder::append(&b, Arc::new(" ".to_string()));
    s.clone()
}

struct JoinerStruct {
    parts: Arc<std::sync::RwLock<String>>,
    count: RwLock<i32>,
}

#[derive(Clone)]
pub(crate) struct Joiner(Arc<JoinerStruct>);

impl Joiner {
    pub fn new(parts: Arc<std::sync::RwLock<String>>) -> Joiner {
        Joiner(Arc::new(JoinerStruct {
            parts,
            count: RwLock::new(0),
        }))
    }

    fn separated(&self, s: impl ToArcString) -> Arc<String> {
        let s = s.to_arc_string();
        if self.count() > 0 {
            temper_core::string::builder::append(&self.0.parts, Arc::new(", ".to_string()));
        }
        {
            let mut count = self.0.count.write().unwrap();
            *count = (*count).wrapping_add(1);
        }
        s.clone()
    }

    pub fn add(&self, s: impl ToArcString) {
        let s = s.to_arc_string();
        temper_core::string::builder::append(&self.0.parts, self.separated(s.clone()));
    }

    fn count(&self) -> i32 {
        *self.0.count.read().unwrap()
    }
}

temper_core::impl_any_value_trait!(Joiner, []);
