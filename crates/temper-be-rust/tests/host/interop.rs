//! Host code using the generated `async-turns` crate the standard way,
//! `class-edges`' builder for a generic class and a class's `var`
//! updated from threads at once, and `sealed-types`' enums of sealed
//! interfaces' subtypes, matched with no wildcard,
//! for `functional.rs`'s `runs_and_lints`: it prints a line per check,
//! which the test compares with what it expects. Clippy lints it with the
//! generated crates.

use std::future::Future;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Wake, Waker};
use sealed_types::{
    Add, ColorEnum_, ColorTrait, Expr, ExprEnum, ExprTrait, Fork, Leaf, LitEnum, LitTrait, Num,
    Pin, Str, Tree, TreeEnum, TreeTrait,
};
use temper_core::{AsyncRunner, SafeGenerator};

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
    let deep = matches!(ExprTrait::as_enum(&Num::new(4)), ExprEnum::Lit(_));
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
    // `Color`'s enum, as a class is already `ColorEnum`.
    let names: Vec<String> = (sealed_types::colors().colors().iter())
        .map(|c| match c.as_enum() {
            ColorEnum_::Red(red) => red.name().to_string(),
            ColorEnum_::Blue(blue) => blue.name().to_uppercase(),
        })
        .collect();
    println!("sealed colors {}", names.join(" "));
}
