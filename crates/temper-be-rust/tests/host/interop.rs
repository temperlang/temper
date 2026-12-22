//! Host code using the generated `async-turns` crate the standard way,
//! `class-edges`' builder for a generic class and a class's `var`
//! updated from threads at once, `sealed-edges`' and std's enums of
//! sealed interfaces' subtypes, matched with no wildcard, and
//! `nullable-edges`' list parameters, given `vec![…]` and `Some(vec![…])`,
//! for `functional.rs`'s `runs_and_lints`: it prints a line per check,
//! which the test compares with what it expects. Clippy lints it with the
//! generated crates.

use std::future::Future;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Wake, Waker};
use sealed_edges::{
    Add, Both, BoundedEnum, BoundedTrait, ColorEnum_, ColorEnum__, ColorTrait, Color_Trait, Expr,
    ExprEnum, ExprTrait, Fork, HolderEnum, HolderTrait, HoldsEnum, HoldsTrait, Leaf, LitEnum,
    LitTrait, Nick, Num, Opened, OuterEnum, OuterTrait, PairEnum, PairTrait, PickedEnum,
    PickedTrait, Pin, Rank, RanksEnum, RanksTrait, RightEnum, RightTrait, SelfEnum, Self_Trait, Side, Str, TopEnum, TopTrait,
    Tree, TreeEnum, TreeTrait, Uses, Vacant, VacantTrait,
};
use temper_core::{AsyncRunner, MappedTrait, SafeGenerator};
use temper_std::json::{
    parse_json, JsonNumericEnum, JsonNumericTrait, JsonSyntaxTree, JsonSyntaxTreeEnum,
    JsonSyntaxTreeTrait,
};
use temper_std::regex::{
    begin, Capture, CodePoints, CodeRange, CodeSet, CodePart, Or, RegexNode, RegexNodeEnum,
    RegexNodeTrait, Repeat, Sequence,
};

/// A `ListBuilder` of the values, as host code makes one.
fn built_from(values: &[i32]) -> temper_core::ListBuilder<i32> {
    Arc::new(std::sync::RwLock::new(values.to_vec()))
}

/// Runs a future to its end on this thread, with nothing but std, letting
/// the Temper runner take its turns while the future waits: one way to
/// put Temper's runner beside another executor.
fn block_on<F: Future>(runner: &AsyncRunner, future: F) -> F::Output {
    struct Unpark(std::thread::Thread);
    impl Wake for Unpark {
        fn wake(self: Arc<Self>) {
            self.0.unpark();
        }
    }
    let waker = Waker::from(Arc::new(Unpark(std::thread::current())));
    let mut cx = Context::from_waker(&waker);
    let mut future = std::pin::pin!(future);
    loop {
        if let Poll::Ready(output) = future.as_mut().poll(&mut cx) {
            return output;
        }
        runner.run_all_blocking();
        if let Poll::Ready(output) = future.as_mut().poll(&mut cx) {
            return output;
        }
        std::thread::park();
    }
}

fn main() {
    // Its top-level code logs, and queues its async blocks, which run here.
    let runner = async_turns::init(None).unwrap();
    runner.run_all_blocking();

    // `.await` takes a generated promise: it's a `Future`.
    let value = block_on(&runner, async { async_turns::later(1).await });
    println!("await {}", value.unwrap());

    // Blocking inside a turn, before the promise settles, panics.
    std::panic::set_hook(Box::new(|_| {}));
    runner.run_async(Arc::new(|| {
        SafeGenerator::<()>::from_fn(Arc::new(|_| {
            let _ = async_turns::later(4).get();
            None
        }))
    }));
    let blocked = catch_unwind(AssertUnwindSafe(|| runner.run_all_blocking()));
    let message = blocked
        .err()
        .and_then(|e| e.downcast_ref::<&str>().map(|m| m.to_string()));
    println!(
        "in a turn: {}",
        message.is_some_and(|m| m.contains("would deadlock"))
    );
    runner.run_all_blocking();

    // A `for` loop steps a generator: it's an `Iterator`.
    // Its callback's type, a library's fun interface, is an alias of
    // its `Arc<dyn Fn>`, which a closure in an `Arc` fits.
    let seen = Arc::new(Mutex::new(Vec::new()));
    let each = seen.clone();
    let tick: async_turns::Tick = Arc::new(move |i| each.lock().unwrap().push(i));
    for () in async_turns::ticks(3, tick) {}
    println!("for {:?}", seen.lock().unwrap());
    // A core role name is its function type.
    let passed = async_turns::passing([1, 2, 3], Arc::new(|i| i > 1));
    println!("passing {}", passed.len());

    // A generator stepped again after a failed step is done.
    let mut g = async_turns::ticks(
        3,
        Arc::new(|i| {
            if i == 1 {
                panic!("boom");
            }
        }),
    );
    // `Iterator::next`, as `SafeGenerator`'s own `next` gives a `Result`.
    Iterator::next(&mut g);
    if catch_unwind(AssertUnwindSafe(|| Iterator::next(&mut g))).is_err() {
        println!("failed step");
    }
    println!("then done {}", Iterator::next(&mut g).is_none());

    // A `for` loop takes a lazy generator's values, and stops early.
    let fib: Vec<String> = async_turns::fibonacci()
        .take(8)
        .map(|n| n.to_string())
        .collect();
    println!("fibonacci {}", fib.join(","));
    let mut steps = Vec::new();
    for n in async_turns::collatz(7) {
        steps.push(n.to_string());
    }
    println!("collatz {}", steps.join(","));

    // A generic class's builder, without its options and with them.
    use class_edges::builders::DuoBuilder;
    let ann = class_edges::Person::new("Ann", "Dr");
    let duo = DuoBuilder { first: ann.clone() }.build();
    println!("builder {}", duo.names());
    let duo = DuoBuilder { first: ann }
        .options()
        .second(class_edges::Person::new("Cy", "Mr"))
        .joiner(Arc::new(" + ".to_string()))
        .build();
    println!("options {}", duo.names());

    // A `var` updated from four threads at once loses no update.
    let tally = class_edges::Tally::new();
    let threads: Vec<_> = (0..4)
        .map(|_| {
            let tally = tally.clone();
            std::thread::spawn(move || {
                for _ in 0..25_000 {
                    tally.add(1);
                    tally.bump();
                    class_edges::bump_twice(tally.clone());
                }
            })
        })
        .collect();
    for thread in threads {
        thread.join().unwrap();
    }
    println!("tally {}", tally.count());

    // An update that fails under the lock leaves it usable, and one that
    // reads the same object through another reference doesn't deadlock.
    let tally = class_edges::Tally::new();
    tally.add(6);
    let failed = tally.split(0).is_err();
    tally.split(2).unwrap();
    tally.copy_from(tally.clone());
    tally.copy_into(tally.clone());
    tally.clamp_add(1);
    println!("split {failed} {}", tally.count());

    // A sealed interface's enum, matched with no wildcard, so a subtype
    // the library adds breaks this match where it builds. `Lit` is under
    // `Expr` and sealed too, so a `Lit` has both traits' `as_enum`,
    // called by trait; a class two levels down is `Expr`'s `Lit`.
    fn shown(e: &Expr) -> String {
        match e.as_enum() {
            ExprEnum::Lit(lit) => match LitTrait::as_enum(&lit) {
                LitEnum::Num(n) => n.value().to_string(),
                LitEnum::Str(s) => format!("'{}'", s.value()),
            },
            ExprEnum::Add(add) => format!("({} + {})", shown(&add.left()), shown(&add.right())),
        }
    }
    let two = Add::new(Expr::new(Str::new("two")), Expr::new(Num::new(3)));
    let sum = Expr::new(Add::new(Expr::new(Num::new(1)), Expr::new(two)));
    // The enum is `Clone`.
    let first = ExprTrait::as_enum(&Num::new(4));
    let copied = first.clone();
    let deep = matches!(first, ExprEnum::Lit(_)) && matches!(copied, ExprEnum::Lit(_));
    println!("sealed {} {deep}", shown(&sum));
    // A generic one, whose `Pin` is a `Tree<i32>`.
    fn leaves(tree: &Tree<i32>) -> i32 {
        match tree.as_enum() {
            TreeEnum::Leaf(leaf) => leaf.value(),
            TreeEnum::Fork(fork) => leaves(&fork.left()) + leaves(&fork.right()),
            TreeEnum::Pin(pin) => -pin.at(),
        }
    }
    let pins = Fork::new(Tree::new(Pin::new(2)), Tree::new(Leaf::new(30)));
    let tree = Tree::new(Fork::new(Tree::new(Leaf::new(10)), Tree::new(pins)));
    println!("sealed tree {}", leaves(&tree));
    // Type arguments swapped (a `Swap<i32, String>` is a `Pair<String,
    // i32>`), and fixed as a list (`Ints`, a `Holds<List<i32>>`).
    let pairs: Vec<String> = [sealed_edges::swapped(), sealed_edges::kept()]
        .iter()
        .map(|pair| match pair.as_enum() {
            PairEnum::Swap(swap) => format!("swap {} {}", swap.x(), swap.y()),
            PairEnum::Keep(keep) => format!("keep {} {}", keep.a(), keep.b()),
        })
        .collect();
    let ints = match sealed_edges::ints().as_enum() {
        HoldsEnum::Ints(ints) => ints.ints().len(),
        HoldsEnum::Held(held) => held.held().len(),
    };
    let held = match sealed_edges::held().as_enum() {
        HoldsEnum::Ints(ints) => ints.ints().len().to_string(),
        HoldsEnum::Held(held) => held.held().to_string(),
    };
    println!("sealed {} {ints} {held}", pairs.join(" "));
    // A bounded one, whose enum has its bound.
    let same = match sealed_edges::same(Nick::new("Al")).as_enum() {
        BoundedEnum::Same(same) => same.t().name(),
    };
    // One whose bound names its own type parameter, which it keeps.
    let ranked = match sealed_edges::ranks(Rank::new(4)).as_enum() {
        RanksEnum::RankOf(rank) => rank.t().n(),
    };
    // A diamond: `Both` is `Top`'s `Left`, the first breadth-first, and
    // `Right`'s `Both`; `Side` is `Top`'s own.
    let tops = [
        match TopTrait::as_enum(&Both::new()) {
            TopEnum::Left(_) => "left",
            TopEnum::Right(_) => "right",
            TopEnum::Side(_) => "side",
        },
        match RightTrait::as_enum(&Both::new()) {
            RightEnum::Both(_) => "both",
            RightEnum::Side(_) => "side",
        },
        match TopTrait::as_enum(&Side::new()) {
            TopEnum::Left(_) | TopEnum::Right(_) => "other",
            TopEnum::Side(_) => "side",
        },
    ];
    // `Hidden`, which the library doesn't export, is `Outer`'s `Inner`;
    // `Opened` is `Holder`'s `Open`, a plain interface.
    let outer = match sealed_edges::hidden().as_enum() {
        OuterEnum::Inner(_) => "inner",
        OuterEnum::Beside(_) => "beside",
    };
    let holder = match HolderTrait::as_enum(&Opened::new()) {
        HolderEnum::Open(_) => "open",
        HolderEnum::Closed(_) => "closed",
    };
    // An enum of no variants, for an interface nothing implements, which
    // a match with no arms covers.
    fn absurd(vacant: &Vacant) -> ! {
        match vacant.as_enum() {}
    }
    if let Some(vacant) = Uses::new(None, None).e() {
        absurd(&vacant)
    }
    println!("sealed {same} {ranked} {} {outer} {holder}", tops.join(" "));
    // `Color`'s enum, as a class is already `ColorEnum`, and `Color_`'s
    // after it; `Self`'s; and `Picked`'s, whose `asEnum` is `as_enum_`.
    let mut names: Vec<String> = (sealed_edges::colors().colors().iter())
        .map(|c| match c.as_enum() {
            ColorEnum_::Red(red) => red.name().to_string(),
            ColorEnum_::Blue(blue) => blue.name().to_uppercase(),
        })
        .collect();
    names.push(match sealed_edges::green().as_enum() {
        ColorEnum__::Green(green) => green.name().to_string(),
    });
    let me = match sealed_edges::me().as_enum() {
        SelfEnum::Me(_) => "me",
    };
    let first = sealed_edges::First::new();
    let picked = match PickedTrait::as_enum(&first) {
        PickedEnum::First(first) => first.as_enum_(),
        PickedEnum::Second(second) => second.as_enum_(),
    };
    println!("sealed colors {} {me} {picked}", names.join(" "));

    // std's sealed interfaces, matched the same way.
    fn json(tree: &JsonSyntaxTree) -> String {
        match tree.as_enum() {
            JsonSyntaxTreeEnum::JsonObject(object) => format!("object{}", object.properties().len()),
            JsonSyntaxTreeEnum::JsonArray(array) => {
                let items: Vec<String> = array.elements().iter().map(json).collect();
                format!("[{}]", items.join(" "))
            }
            JsonSyntaxTreeEnum::JsonBoolean(b) => b.content().to_string(),
            JsonSyntaxTreeEnum::JsonNull(_) => "null".into(),
            JsonSyntaxTreeEnum::JsonString(s) => format!("'{}'", s.content()),
            JsonSyntaxTreeEnum::JsonNumeric(n) => match JsonNumericTrait::as_enum(&n) {
                JsonNumericEnum::JsonInt32(i) => format!("i32 {}", i.content()),
                JsonNumericEnum::JsonInt64(i) => format!("i64 {}", i.content()),
                JsonNumericEnum::JsonFloat64(f) => format!("f64 {}", f.content()),
                JsonNumericEnum::JsonNumericToken(t) => format!("token {}", t.content()),
            },
        }
    }
    let Ok(tree) = parse_json(r#"[1, 2.5, "x", true, null, {"a": 1}, 12345678901]"#) else {
        panic!("parse_json");
    };
    println!("json {}", json(&tree));
    let nodes = [
        RegexNode::new(Capture::new("c", RegexNode::new(begin()))),
        RegexNode::new(CodePoints::new("ab")),
        RegexNode::new(CodeSet::new(vec![CodePart::new(CodeRange::new(97, 122))], None)),
        RegexNode::new(Or::new(vec![RegexNode::new(begin())])),
        RegexNode::new(Repeat::new(RegexNode::new(begin()), 0, None, None)),
        RegexNode::new(Sequence::new(Vec::<RegexNode>::new())),
        RegexNode::new(begin()),
    ];
    let kinds: Vec<&str> = (nodes.iter())
        .map(|node| match node.as_enum() {
            RegexNodeEnum::Capture(_) => "capture",
            RegexNodeEnum::CodePart(_) => "part",
            RegexNodeEnum::CodeSet(_) => "set",
            RegexNodeEnum::Or(_) => "or",
            RegexNodeEnum::Repeat(_) => "repeat",
            RegexNodeEnum::Sequence(_) => "sequence",
            RegexNodeEnum::Special(_) => "special",
        })
        .collect();
    println!("regex {}", kinds.join(" "));

    // Nullable list parameters take `Option<impl ToList<T>>` and
    // `Option<impl ToListed<T>>`, as Kotlin's did: a `Vec` or an array
    // in `Some`, and `None` with a type for Rust to infer.
    let names = Some(vec![Arc::new("a".to_string())]);
    let counted = [
        nullable_edges::counted(Some(vec![1, 2]), names),
        nullable_edges::counted(Some([1, 2, 3]), None::<Vec<Arc<String>>>),
        nullable_edges::counted(None::<Vec<i32>>, Some(Vec::<Arc<String>>::new())),
        nullable_edges::Picks::new(Some(vec![4])).count(),
        nullable_edges::Picks::new(None::<Vec<i32>>).count(),
        nullable_edges::passed(Some(vec![Arc::new("a".to_string())]), None::<Vec<Arc<String>>>, vec![]),
    ];
    println!("nullable lists {counted:?}");

    // `ListBuilder` parameters take `impl ToListBuilder<T>`, as Kotlin's
    // did: a `Vec`, or a `ListBuilder`, which the function then grows,
    // and in an `Option` where they're nullable.
    let built = built_from(&[]);
    let grown = [
        nullable_edges::grown(vec![1, 2], None::<Vec<i32>>),
        nullable_edges::grown(built.clone(), Some(vec![9])),
        nullable_edges::grown(built.clone(), Some(built_from(&[7, 8]))),
        nullable_edges::grown(built.clone(), None::<temper_core::ListBuilder<i32>>),
    ];
    println!("list builders {grown:?} {:?}", built.read().unwrap());
}
