//! Settling time grows linearly with the code, errors and all: error-heavy
//! input, as editors send while code is typed, takes the settle loop's
//! recovery paths, such as forcing items whose waits can't end (RFC 675,
//! S5).
//!
//! `settling_time_grows_linearly` settles each shape at two sizes.
//! Settling four times as much should take about four times as long, and
//! quadratic work sixteen; the bound, eight, is twice from each, so
//! timing noise on a busy machine or CI runner doesn't fail linear work,
//! and quadratic work can't pass. Each size is timed at its best of three
//! runs, the two sizes taking turns so a busy spell slows both. Every slow
//! shape is listed, not only the first. temper-driver's
//! `building_time_grows_linearly` does the same from source through every
//! backend, for code without errors.

use temper_frontend::engine::{Engine, Next};
use temper_frontend::library::Library;
use temper_frontend::settle::settle;
use temper_syntax::lex::SourceKind;

/// `n` items, each made from its index, joined.
fn items(n: usize, item: impl Fn(usize) -> String) -> String {
    (0..n).map(item).collect()
}

/// A shape's source at size `n`.
fn make(what: &str, n: usize) -> String {
    match what {
        // Once quadratic: each forced item searched every item for the
        // earliest stuck one.
        "type cycles" => items(n, |i| format!("let a{i} = b{i};\nlet b{i} = a{i};\n")),
        // Once quartic: each use of a name in a cycle of plain lets
        // followed the cycle, keeping a list of the aliases passed, once
        // per alias in it.
        "alias cycle" => items(n, |i| format!("let a{i} = a{};\n", (i + 1) % n)),
        // Once cubic, the same way, along the chain.
        "alias chain" => items(n, |i| match i {
            0 => "let a0 = 0;\n".into(),
            _ => format!("let a{i} = a{};\n", i - 1),
        }),
        // Once quadratic: each lookup that reached the module scanned
        // its names.
        "typed top-level names" => items(n, |i| format!("let x{i}: Int = {i};\n")),
        // Once quadratic: each declaration scanned the lookups that
        // passed its scope incomplete, here each function's own `let`.
        "functions" => items(n, |i| format!("let f{i}() {{}}\n")),
        // A baseline.
        "distinct top-level names" => items(n, |i| format!("let x{i} = {i};\n")),
        // The scheduler alone ([`force_many`]).
        _ => String::new(),
    }
}

/// Runs the scheduler alone over `n` items that each wait on one fact
/// nothing produces, so each is forced in turn: what settling does with
/// many uses of one name it can never type.
fn force_many(n: usize) {
    let mut engine: Engine<u32> = Engine::new(u64::MAX);
    for i in 0..n {
        engine.add(0, i as u32);
    }
    let mut forced = 0;
    loop {
        match engine.next_step() {
            Next::Run(id) => engine.wait(id, 0),
            Next::Force(id, _) => {
                forced += 1;
                engine.done(id);
            }
            Next::Settled => break,
            Next::OutOfBudget(_) => unreachable!(),
        }
    }
    assert_eq!(forced, n);
}

/// Settles a library of one file's text, without std, errors and all.
fn build(text: &str) {
    let mut library = Library::new();
    library.add_file("a.temper", text, SourceKind::Standalone);
    let settled = settle(library);
    assert!(settled.steps > 0);
}

#[test]
fn settling_time_grows_linearly() {
    // Sizes small enough for debug builds, which CI tests, and large
    // enough that quadratic work dominates.
    let shapes = [
        ("many items forced waiting on one fact", 5000),
        ("type cycles", 250),
        ("alias cycle", 250),
        ("alias chain", 250),
        ("typed top-level names", 1000),
        ("functions", 1000),
        ("distinct top-level names", 1000),
    ];
    let (step, bound) = (4, 8.0);
    // Room for the settle loop's recursion over long statement lists in
    // debug builds, as the to_tmpl tests give it.
    let slow = std::thread::Builder::new()
        .stack_size(64 << 20)
        .spawn(move || {
            let mut slow = Vec::new();
            for (what, n) in shapes {
                let time = |n: usize| {
                    let text = make(what, n);
                    let start = std::time::Instant::now();
                    match what {
                        "many items forced waiting on one fact" => force_many(n),
                        _ => build(&text),
                    }
                    start.elapsed().as_secs_f64()
                };
                let (mut once, mut more) = (f64::INFINITY, f64::INFINITY);
                for _ in 0..3 {
                    once = once.min(time(n));
                    more = more.min(time(step * n));
                }
                let message = format!(
                    "{what}: {n}: {:.1} ms, {}: {:.1} ms",
                    once * 1e3,
                    step * n,
                    more * 1e3
                );
                println!("{message}");
                // The floor keeps a tiny first timing from making the bound tiny.
                if more >= bound * once.max(0.005) {
                    slow.push(message);
                }
            }
            slow
        })
        .unwrap()
        .join()
        .unwrap();
    assert!(slow.is_empty(), "grew faster than linearly: {slow:#?}");
}
