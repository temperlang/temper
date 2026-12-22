//! Host code using the generated `async-turns` crate the standard way,
//! `class-edges`' builder for a generic class and a class's `var`
//! updated from threads at once, and `nullable-generics`' nullables and
//! function types as every backend's host test does,
//! for `functional.rs`'s `runs_and_lints`: it prints a line per check,
//! which the test compares with what it expects. Clippy lints it with the
//! generated crates.

use std::future::Future;
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::sync::{Arc, Mutex};
use std::task::{Context, Poll, Wake, Waker};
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

    nullables();
}

/// `nullable-generics`, as every backend's host test uses it
/// (`temper_be_testkit::host_nullables_expected`): a nullable is an
/// `Option`, and a function an `Arc<dyn Fn>`, a `@fun` interface's an
/// alias of one.
fn nullables() {
    use nullable_generics as ng;
    use temper_core::{List, ListBuilder, Map};
    fn shown<T: ToString>(ls: &[Option<T>]) -> String {
        let shown: Vec<String> = ls
            .iter()
            .map(|x| x.as_ref().map_or("null".into(), T::to_string))
            .collect();
        shown.join(",")
    }
    // Its top-level code logs.
    ng::init(None).unwrap();

    // A host's lists with nones, and a list of them read back.
    let ints: List<Option<i32>> = Arc::new(vec![None, Some(2)]);
    let first = ng::pick(1, ints.clone());
    let first_str = ng::pick(
        Arc::new("b".to_string()),
        [Some(Arc::new("a".into())), None],
    );
    let compacted = ng::compact(ints);
    let all = ng::Box::new(4).all();
    let all_strs = ng::Box::new(Arc::new("s".to_string())).all();
    println!(
        "lists {first} {first_str} {} {} {}",
        compacted.len(),
        shown(&all),
        shown(&all_strs)
    );

    // A host's builder, which `fill` adds a none to.
    let built: ListBuilder<Option<i32>> = Arc::new(std::sync::RwLock::new(vec![Some(1)]));
    ng::fill(built.clone());
    println!("builder {}", shown(&built.read().unwrap()));

    // A host's map with a none, and a pair's `Option` read back.
    let counts = Map::new([
        (Arc::new("a".to_string()), None),
        (Arc::new("b".to_string()), Some(3)),
    ]);
    let (key, value) = ng::pair_up(1, Arc::new("x".to_string()));
    println!("maps {} {key} {}", ng::total(counts), value.unwrap());

    // A generic function type's `T?` is an `Option<T>`, given and got.
    let mapped = ng::try_map(3, Arc::new(|i| (i <= 2).then_some(i * 2)));
    let kept = ng::try_map(2, Arc::new(|i| (i <= 2).then_some(i * 2)));
    let keeps = ng::maker(7, true);
    let drops = ng::maker(7, false);
    println!(
        "generic {mapped} {kept} {} {}",
        keeps(1).unwrap(),
        shown(&[drops(1)])
    );

    // A `@fun` interface's own `Int?` is an `Option<i32>` too, as a core
    // role's is.
    let halve: ng::IntMaybe = Arc::new(|i| (i % 2 == 0).then_some(i / 2));
    println!(
        "callbacks {} {} {} {}",
        ng::apply_or(4, halve.clone()),
        ng::apply_or(3, halve.clone()),
        ng::map_int_or(6, halve.clone()),
        ng::map_int_or(5, Arc::new(|i| (i % 2 == 0).then_some(i / 2)))
    );

    // A nullable function value is an `Option<Arc<dyn Fn>>`.
    let made = ng::make_maybe(1).unwrap();
    println!(
        "nullable functions {} {} {} {} {}",
        ng::call_or(None, 8),
        ng::call_or(Some(halve.clone()), 8),
        ng::call_or(Some(halve.clone()), 5),
        made(6).unwrap(),
        ng::make_maybe(0).is_none()
    );

    // Lists of callbacks, a `@fun` interface's own and a generic one's.
    let all_four = ng::apply_all(4, [halve, Arc::new(|_| None)]);
    let mixers: Vec<ng::Mixed<Arc<String>>> = vec![Arc::new(|s| s.map(|_| 1))];
    let mixed_a = ng::apply_mixed(Some(Arc::new("a".to_string())), mixers.clone());
    let mixed_none = ng::apply_mixed(None, mixers);
    println!("callback lists {all_four} {mixed_a} {mixed_none}");

    // A host's implementation of an interface with a `T?` in a type
    // argument.
    #[derive(Clone)]
    struct HostPile(Arc<()>);
    impl ng::PileTrait<i32> for HostPile {
        fn clone_boxed(&self) -> ng::Pile<i32> {
            ng::Pile::new(self.clone())
        }
        fn all(&self) -> List<Option<i32>> {
            Arc::new(vec![Some(1), None])
        }
    }
    temper_core::impl_any_value_trait!(HostPile, [ng::Pile<i32>]);
    println!(
        "pile {}",
        ng::present(ng::Pile::new(HostPile(Arc::new(()))))
    );

    // A nullable formal's `V` is an `Option<V>`, so `V` binds the type
    // without `?`: a `Cell<String?>` is a `Cell<Arc<String>>`, never an
    // `Option<Option<_>>`.
    let either: Option<Arc<String>> = ng::either_or(None, Some(Arc::new("b".into())));
    let both = ng::either_or(Some(Arc::new("a".to_string())), Some(Arc::new("b".into())));
    let neither: Option<Arc<String>> = ng::either_or(None, None);
    let cell: ng::Cell<Arc<String>> = ng::Cell::new(None);
    let was_held = cell.held();
    cell.set_held(Some(Arc::new("c".into())));
    println!(
        "nullable formals {} {} {} {}",
        either.unwrap(),
        both.unwrap(),
        shown(&[neither, was_held]),
        cell.held().unwrap()
    );

    // A `List<Int>` is `i32`s, which can't be null, so no host passes
    // one.
    let two = Arc::new(vec![2]);
    println!(
        "checks {} {}",
        ng::first_is_null(two.clone()),
        ng::any_null(two)
    );
}
