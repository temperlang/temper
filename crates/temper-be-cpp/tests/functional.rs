//! The C++ backend on Kotlin Temper's functional tests that tmpl's
//! translation covers so far, in `temper-funtests`'s
//! `cases/`, with the class tests (`kit::CLASSES`) and those
//! with nullables and `orelse` (`kit::NULLABLES`), and those with
//! core's other types and members (`kit::CORE_TYPES`: string indices,
//! `StringBuilder`, `Empty`, `Deque`, `DenseBitVector`, and more of
//! `String`'s and `Float64`'s), and those with host code
//! (`kit::CONNECTED`, each as is and under `--no-connected`), those of
//! divisions that can't fail and maps (`kit::DIVISIONS`), those of
//! labeled loops' jumps and classes declared in functions
//! (`kit::LOOPS_AND_CLASSES`), those of generators, `async`, and `await`,
//! as state machines run by the runtime's `async_run` (`kit::ASYNC`), on the
//! shared programs (`crates/temper-be-testkit/programs/`), which cover
//! operators, jumps, module state, string order, nullables, and classes beyond
//! those tests, and on programs of C++'s own: names C++ takes
//! ([`HIDING`]), a nullable result discarded ([`DISCARDED`]), writes
//! to module state under one lock ([`LOCK_RUNS`]),
//! `Float64.toString` across its range ([`FLOAT_FORMAT`]), and objects
//! a call frees while it runs ([`LIFETIMES`]); and the testkit's programs
//! of declared errors (`declared-errors`, `host-declared-errors`, whose host code
//! returns its failures in `Expected`s, and `errors-interop`).
//!
//! - `no_try_forms_where_nothing_fails`: goldens of programs where
//!   nothing fails have none of the forms for failing, a performance guard.
//! - `goldens`: each program's generated library, laid out as Kotlin's,
//!   with its `init.cpp` matching the golden in `tests/goldens/`, named
//!   for the test's path (`algos-fibonacci.cpp`), and its header and
//!   `main.cpp` as the test expects; a library of several modules, or
//!   with tests (`modules`, `imports-library`, and `testing`), has every
//!   file in its golden. Its files, and std's, include only the part of
//!   the runtime they use ([`light_includes`]). To accept new or changed
//!   output, run with `UPDATE_SNAPSHOTS=1` and review the diff.
//! - `runs`: without CMake, `g++` (or `CXX`) compiles every generated
//!   `.cpp` against the runtime (`crates/temper-be-cpp/runtime`), C++14
//!   as Kotlin's, with every warning [`STRICT`] lists an error, through a
//!   precompiled header of the runtime, built once per set of options
//!   and kept under `CARGO_TARGET_TMPDIR` until the runtime, the options,
//!   or `g++` change (when it's built, the runtime is checked with every
//!   warning it tolerates, [`RUNTIME_WARNINGS`], and each of its headers
//!   alone). For this build, that header has none of the runtime, only
//!   standard headers ([`pch_header`]), so each file is checked to
//!   include the runtime's headers it uses ([`light_includes`]). It links one library's
//!   `main.cpp` as Kotlin's program, and a runner of every library, which
//!   runs a library's init by name, entry points with no init first
//!   ([`FIRST_USE`]), which run it themselves, and `module-state` from 8
//!   threads, which all enter it at once with no init first; each logs
//!   what the test expects of Kotlin's `cpp` backend. Then the same under
//!   AddressSanitizer and UndefinedBehaviorSanitizer, and the threads
//!   under ThreadSanitizer (built of `module-state` alone, and with
//!   libcurl, the `netresponse` tests, whose client has a thread of its
//!   own), which catch
//!   the data races and use-after-free that Kotlin's C++ can have (the
//!   class tests and `classes` chain calls on returned objects, and
//!   `lifetimes` frees objects and lists in use). The sanitizers' build
//!   of every library compiles several files to one object
//!   ([`compile_bulk`]), since the plain build has checked each alone;
//!   with `TEMPER_CPP_BULK=0`, each compiles alone there too
//!   (notes/test-speed.md, "C++'s functional tests in bulk").
//!   `TEMPER_CXXFLAGS` adds options to every build but ThreadSanitizer's,
//!   as the nightly workflow's sanitized job does. Every library is built in
//!   one directory, so `imports-library` finds `modules` beside it, but
//!   a library with host code, which names it `work`, builds alone, its
//!   host `.cpp`s with C++14 alone, since the test's host code isn't
//!   written for the warnings. Each library with tests builds again with
//!   `TEMPER_TESTS`, with std's `testing` and its `test.cpp`, strictly,
//!   and runs, writing JUnit's XML, its failures compared with its
//!   `expectedFailures` (none but for those that run as tests, `TESTS`,
//!   which run only so). Skipped, with a message,
//!   without `g++`; with `TEMPER_REQUIRE_CHECKERS` set, as in CI, that
//!   fails it instead.
//! - `strict`: every library's generated `.cpp`s (std's too, and the
//!   generated files of those with host code) compiled, not linked, at
//!   `-O2`, as other people's release builds are, with [`STRICT`] by
//!   `g++-12` and `g++-14`, whichever are installed, or the compilers
//!   `TEMPER_STRICT_CXX` names (clang++ with [`CLANG_STRICT`]), as CI
//!   does; the newest GCC at `-O3` too. `-O2` inlines more, and GCC's
//!   path-following warnings (`-Wnull-dereference`, `-Warray-bounds`,
//!   `-Wmaybe-uninitialized`) see what `-O1`'s builds don't. In bulk,
//!   which inlines across files.
//! - `net_client_from_host`: `host/net.cpp` plugs a client of its own
//!   into std `net` and runs the `netresponse` tests' libraries, under
//!   the sanitizers. In `runs`, those tests pass where `g++` finds
//!   libcurl's headers ([`curl`]), and otherwise give Kotlin's expected
//!   failures.
//! - `co_await_interop`: `co_await.cpp`, a C++20 coroutine that awaits
//!   Temper promises, built with `-std=c++20` under the sanitizers,
//!   logs as they settle, then range-for loops over a generator, which a
//!   failed step leaves done, and `host/interop.cpp` does the same with
//!   the `async-turns` program's generated library; skipped where `g++`
//!   has no coroutines.
//! - `expected_shim`: `expected.cpp`, the runtime's `Expected` and
//!   `Failure`, built as C++14 and as C++23, strictly and under the
//!   sanitizers, each printing the lines `std::expected` would; and by
//!   clang++ ([`find_clang`]), strictly, where there's one.
//! - `expected_mixed`: `expected_mixed/`, a C++14 library and a C++23
//!   host agreeing on `Expected` (by `-flto -Wodr` too), and the host
//!   converting results to `std::expected` and back, which the library
//!   does only with a type shaped like it; and by clang++ too, without
//!   `-flto`, where there's one, converting only where it has
//!   `std::expected` (g++ must at C++23).
//! - `errors_interop`: `host/errors.cpp`, host code using the
//!   testkit's `errors-interop` program's declared errors, built with
//!   its generated library as C++14 and as C++23, under the sanitizers.
//! - `list_builder_self`: `host/list_builder.cpp` adds a list to itself
//!   with the runtime's `addAll` and `splice`, under libstdc++'s checked
//!   debug mode.
//! - `nullable_value_of_temporary`: `host/nullable_value.cpp` keeps the
//!   runtime's `value_of` of a temporary `Nullable` by reference, under
//!   AddressSanitizer.
//! - `host_walks`: `host/walks.cpp` walks a map builder that its
//!   callback grows, and a string whose variable its callback
//!   reassigns, under the sanitizers.

use std::fmt::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::{env, fs};
use temper_be_cpp::{CPP, OutFile, names, runtime, tools, translate};
use temper_be_testkit::{self as kit, Case, Goldens};

/// A library of names that C++ reserves or the translator prints
/// (`std`, `core`, `int32_t`, a keyword, and a macro, `M_PI`), each
/// taking `_`; `Boolean`'s `<`; strings that C++ would read otherwise (a
/// trigraph, `??=`, and a NUL, which would end a literal); and shifts by
/// more than the width, which Temper masks and C++ leaves undefined;
/// and functions named as `std`'s, which argument-dependent lookup
/// would find for a `std::string` or `shared_ptr` argument (Kotlin's
/// `swap(xs, ys)` calls `std::swap`, and `move(xs)` `std::move`).
const HIDING: &str = "# Hiding

    let std = \"s\";
    let explicit(int32_t: Int): Int { int32_t + 1 }
    let core(a: Int, b: Int): Int { a / b }
    let before(a: Boolean, b: Boolean): Boolean { a < b }
    let M_PI = 3;
    let shifts(n: Int): String { \"${1 << n} ${-8 >> n} ${-8 >>> (n - 4)}\" }
    console.log(\"${std} ${explicit(1).toString()} ${core(7, 2).toString()} ${M_PI.toString()}\");
    console.log(\"${before(false, true).toString()} ${(\"??=\" < \"??>\").toString()}\");
    console.log(shifts(33));
    console.log(\"${(\"a\\u{0}b\" == \"a\\u{0}b\").toString()} ${(\"a\\u{0}b\" == \"a\\u{0}c\").toString()}\");
    let quoted(s: String): String { \"[${s}]\" }
    let swap(a: List<String>, b: List<String>): String { \"${b[0]}${a[0]}\" }
    let move(xs: List<String>): String { xs[0] }
    let xs = [\"x\"];
    let ys = [\"y\"];
    console.log(\"${quoted(std)} ${swap(xs, ys)} ${move(xs)}\");
";

/// A write to module state, then a local whose initializer calls: the
/// write takes the lock alone, once, and the call runs outside it.
const LOCK_RUNS: &str = "# Lock runs

    var count = 0;
    let g(): Int { count }
    export let f(): Int { count = count + 1; let x = g(); x }
    console.log(f().toString());
";

/// A nullable result discarded where tmpl knows it isn't null (Wherewith's
/// `if (lexer.inLineComment) { lexer.scan("\n"); }`), which is the call
/// alone, not its `NullableParam`'s `.value`, which C++ can't take as a
/// statement.
const DISCARDED: &str = "# Discarded

    class Lexer {
      public var seen: Int = 0;
      public get inComment(): Boolean { seen > 0 }
      public scan(text: String): String? {
        seen += 1;
        if (seen > 100) { \"too long\" } else { null }
      }
    }

    let finish(texts: List<String>): String {
      let lexer = new Lexer();
      var problem: String? = null;
      for (let text of texts) {
        var found: String? = null;
        found = lexer.scan(text);
        if (problem == null) { problem = found; }
      }
      if (lexer.inComment) { lexer.scan(\"\\n\"); }
      if (problem == null) { \"ok ${lexer.seen.toString()}\" } else { \"problem\" }
    }
    console.log(finish([\"a\", \"b\"]));
";

/// `Float64.toString` across its range, as Kotlin's interpreter and the
/// Java runtime give it: plain from 1e-3 up to 1e7, shortest round-trip
/// digits, at least two and the closest such (`4.9e-324`), and at a
/// power of two the digits above where the closest below don't read back
/// (2^-1017). Other backends move where exponents start, so the shared
/// `types/float/basics` checks only where all agree; Kotlin's C++ wrote
/// `-1.5e+03`.
const FLOAT_FORMAT: &str = "# Float format

    var one = 1.0;
    one = one;
    let show(xs: List<Float64>): Void {
      console.log(xs.join(\" \") { x => (x * one).toString() });
    }
    show([-1500.0, 1e6, 9999999.0, 1e7, 1e15, 1e16, 1e20, 1e21]);
    show([0.001, 9.999999999999998e-4, 1e-4, 1e-5, 1e-6, 1e-7]);
    show([0.1, 1.0 / 3.0, 0.1 + 0.2, 123456789012345680.0, 9999999.999999998]);
    show([5e-324, 2.2250738585072014e-308, 7.120236347223045e-307]);
    show([1.7976931348623157e308, -0.0, NaN, 1e999, -1e999]);
";

/// A type parameter's `B?` in a generic call's result, `B` unconstrained,
/// a class's `shared_ptr` (its bound, `AnyValue`, or given) or a value:
/// the runtime's `core::Nullable<B>`, the type the caller's local names
/// (`Pair<int32_t, std::shared_ptr<Named>>`, not a `NullableParam` of
/// it). Not yet in C# (t1321), so not in the shared `nullable-generics`
/// program, which has a class's bound and `x as T`.
const NULLABLE_TYPE_ARGS: &str = "# Nullable type arguments

    class Named(public name: String) {}
    let halfPair<A, B>(a: A): Pair<A, B?> { new Pair<A, B?>(a, null) }
    let half = halfPair<Int>(8);
    let halfMade = halfPair<Int, Named>(9);
    let halfInt = halfPair<Int, Int>(1);
    console.log(\"${half.key} ${half.value == null} ${halfMade.value == null} ${halfInt.value ?? -1}\");
";

/// std's `BitVector` past its end, as its Temper body has it: `get`
/// gives false, and `set` grows it for a true bit (the runtime failed,
/// as Kotlin's does, failing the regex engine's `ctype`).
const BIT_VECTOR: &str = "# Bit vector

    let { BitVector } = import(\"std/collections\");
    let v = new BitVector(0);
    v.set(5, false);
    let before = v.get(5);
    v.set(9, true);
    console.log(\"${before} ${v.get(9)} ${v.get(8)} ${v.get(100)}\");
";

/// Objects that a call frees while it runs, which C++ must keep alive:
/// a method's object that only a field held, which the method replaces;
/// arguments read from a field the callee replaces, which Kotlin's C++
/// passes as references to the field (`this_->replace(this_->box)` logs
/// `new`, not `old`); calls chained on objects nothing else holds; the
/// same for nullables: a nullable field passed to a method that
/// replaces it, a nullable string field read then replaced, and a
/// nullable object a call returns, used after `??` and a null check;
/// and a regex's replacement of a module's `var` that its callback
/// reassigns (the runtime once read the new string at the old one's
/// offsets, past its end). ASan checks it with the rest.
const LIFETIMES: &str = "# Lifetimes

    class Item(public name: String) {
      public leave(h: Holder): String {
        h.box = new Box(new Item(\"other\"));
        name
      }
    }

    class Box(public var item: Item) {}

    class Holder(public var box: Box) {
      public replace(old: Box): String {
        box = new Box(new Item(\"new\"));
        old.item.name
      }
      public replaceItem(old: Item): String {
        box = new Box(new Item(\"newer\"));
        old.name
      }
      public run(): String { replace(box) }
      public runItem(): String { replaceItem(box.item) }
      public drop(): String { box.item.leave(this) }
    }

    class Slot(public var item: Item?, public var tag: String?) {
      public swap(old: Item?): String {
        item = null;
        tag = null;
        if (old == null) { \"none\" } else { old.name }
      }
      public run(): String { swap(item) }
      public relabel(): String {
        let was = tag;
        tag = \"after\";
        was ?? \"unlabeled\"
      }
    }

    let maybeItem(make: Boolean): Item? { if (make) { new Item(\"temp\") } else { null } }

    class Names(public var list: List<String>) {
      public swap(old: List<String>): String {
        list = [\"fresh\"];
        old[0]
      }
      public run(): String { swap(list) }
      public firstThen(): String {
        let first = list[0];
        list = [\"replaced\"];
        first
      }
    }

    let made(): List<String> { [\"made\", \"list\"] }

    let h = new Holder(new Box(new Item(\"old\")));
    console.log(h.run());
    console.log(h.runItem());
    console.log(h.box.item.name);
    console.log(h.drop());
    console.log(h.box.item.name);
    console.log(new Holder(new Box(new Item(\"chained\"))).box.item.name);
    let slot = new Slot(new Item(\"slotted\"), \"before\");
    console.log(slot.run());
    console.log(slot.run());
    slot.tag = \"first\";
    console.log(slot.relabel());
    console.log(slot.relabel());
    console.log((maybeItem(true) ?? new Item(\"fallback\")).name);
    console.log((maybeItem(false) ?? new Item(\"fallback\")).name);
    let got = maybeItem(true);
    if (got != null) {
      console.log(got.name);
    }
    let names = new Names([\"kept\"]);
    console.log(names.run());
    console.log(names.firstThen());
    console.log(names.list[0]);
    let second = made()[1];
    console.log(second);
    console.log(made().length.toString());
    let joined(n: Int): String {
      let b = new ListBuilder<String>();
      for (var i = 0; i < n; i += 1) { b.add(\"w${i}\"); }
      b.join(\",\") { (s: String): String => s }
    }
    var text = joined(20);
    let replaced = /w/.replace(text) { (m): String =>
      text = joined(1);
      \"W\"
    };
    console.log(\"${replaced} ${text}\");
";

/// Building tests: plain, with the tests defined.
const TESTS: Mode = Mode {
    name: "tests",
    options: &["-O1", "-DTEMPER_TESTS"],
};

/// `g++`'s options for generated code: C++14, as Kotlin's, and every
/// warning below an error. The runtime's headers are a system directory
/// (`-isystem`), so only generated code answers to the four that the
/// runtime breaks ([`RUNTIME_WARNINGS`] has the rest). Not on: `-Weffc++`,
/// whose rules (members initialized in constructors' lists, and the like)
/// are older advice than C++11's, and which the runtime breaks too.
const STRICT: &[&str] = &[
    "-std=c++14",
    "-Wall",
    "-Wextra",
    "-Wpedantic",
    "-Werror",
    // What the runtime tolerates too.
    "-Wcast-align=strict",
    "-Wcast-qual",
    "-Wconversion",
    "-Wdate-time",
    "-Wdeprecated-copy-dtor",
    "-Wdouble-promotion",
    "-Wduplicated-branches",
    "-Wduplicated-cond",
    "-Wextra-semi",
    "-Wformat=2",
    "-Wnull-dereference",
    "-Wimplicit-fallthrough=5",
    "-Winvalid-pch",
    "-Wlogical-op",
    "-Wmissing-declarations",
    "-Wnon-virtual-dtor",
    "-Wold-style-cast",
    "-Woverloaded-virtual",
    "-Wpessimizing-move",
    "-Wredundant-decls",
    "-Wredundant-move",
    "-Wsign-promo",
    "-Wstrict-null-sentinel",
    "-Wsuggest-override",
    "-Wswitch-enum",
    "-Wundef",
    "-Wvla",
    "-Walloca",
    "-Wzero-as-null-pointer-constant",
    // What only generated code answers to: the runtime shadows names,
    // converts between signed and unsigned implicitly, casts to the same
    // type, and compares floats with `==`.
    "-Wshadow",
    "-Wsign-conversion",
    "-Wuseless-cast",
    "-Wfloat-equal",
];

/// The warnings, of [`STRICT`], that the runtime's headers compile
/// without, checked once, with the runtime included as an ordinary
/// directory (`-I`).
const RUNTIME_WARNINGS: usize = STRICT.len() - 4;

fn cases() -> Vec<Case> {
    let tests = [
        &kit::CLASSES[..],
        &kit::NULLABLES[..],
        &kit::GENERICS[..],
        &kit::NAMES[..],
        &kit::FUNCTIONS[..],
        &kit::DEFAULTS[..],
        &kit::CORE_TYPES[..],
        &kit::CONNECTED[..],
        &kit::DIVISIONS[..],
        &kit::LOOPS_AND_CLASSES[..],
        &kit::TYPING[..],
        &kit::ANY_VALUES[..],
        &kit::ERRORS[..],
        &kit::TYPE_VALUES[..],
        &kit::ASYNC[..],
        &kit::TESTS[..],
        &kit::WITH_STD[..],
        &kit::NET[..],
    ]
    .concat();
    let mut cases = kit::cases_with("cpp", &kit::PROGRAMS, &tests);
    cases.iter_mut().for_each(rename_host_code);
    let all = kit::all_libraries(&kit::PROGRAMS, &tests);
    // Kotlin's suite expects std `net`'s tests to fail on C++, which has
    // no `net`; here they pass where libcurl's headers are.
    if !curl() {
        kit::without_net(&mut cases);
    }
    // `regex/match` passes, `/a[^a-c]/` finding the one code point after
    // `a` in "a🌍", with the runtime's code sets rewritten into UTF-8
    // byte sequences (Kotlin's issue 198, fixed in its #645).
    cases.push(Case::inline(
        "hiding",
        "hiding.temper.md",
        HIDING,
        vec![
            "s 2 3 3".into(),
            "true true".into(),
            "2 -4 7".into(),
            "true false".into(),
            "[s] yx x".into(),
        ],
    ));
    cases.push(Case::inline(
        "discarded",
        "discarded.temper.md",
        DISCARDED,
        vec!["ok 3".into()],
    ));
    cases.push(Case::inline(
        "lock-runs",
        "lock-runs.temper.md",
        LOCK_RUNS,
        vec!["1".into()],
    ));
    cases.push(Case::inline(
        "float-format",
        "float-format.temper.md",
        FLOAT_FORMAT,
        [
            "-1500.0 1000000.0 9999999.0 1.0e+7 1.0e+15 1.0e+16 1.0e+20 1.0e+21",
            "0.001 9.999999999999998e-4 1.0e-4 1.0e-5 1.0e-6 1.0e-7",
            "0.1 0.3333333333333333 0.30000000000000004 1.2345678901234568e+17 9999999.999999998",
            "4.9e-324 2.2250738585072014e-308 7.120236347223045e-307",
            "1.7976931348623157e+308 -0.0 NaN Infinity -Infinity",
        ]
        .map(String::from)
        .to_vec(),
    ));
    cases.push(Case::inline(
        "bit-growth",
        "bit-growth.temper.md",
        BIT_VECTOR,
        vec!["false true false false".into()],
    ));
    cases.push(Case::inline(
        "nullable-type-args",
        "nullable-type-args.temper.md",
        NULLABLE_TYPE_ARGS,
        vec!["8 true true -1".into()],
    ));
    cases.push(Case::inline(
        "lifetimes",
        "lifetimes.temper.md",
        LIFETIMES,
        [
            "old",
            "new",
            "newer",
            "newer",
            "other",
            "chained",
            "slotted",
            "none",
            "first",
            "after",
            "temp",
            "fallback",
            "temp",
            "kept",
            "fresh",
            "replaced",
            "list",
            "2",
            "W0,W1,W2,W3,W4,W5,W6,W7,W8,W9,W10,W11,W12,W13,W14,W15,W16,W17,W18,W19 w0",
        ]
        .map(String::from)
        .to_vec(),
    ));
    // Libraries of one name (`types/int/basics` and `types/float/basics`)
    // would be one in a build of every library, so a later one is named
    // for its test, or where that's taken too (the `functions` program,
    // after `imports/functions`), for its test and `-program`. Named
    // among every case, whichever `TEMPER_CASES` keeps, so that the
    // goldens don't change with it.
    let mut seen = std::collections::HashSet::new();
    let mut named = std::collections::HashMap::new();
    // Libraries with host code keep their name, `work`, which the host
    // code includes, each built alone ([`runs`]).
    for (key, library) in all.into_iter().filter(|(_, l)| l != "work") {
        let library = if !seen.insert(library.clone()) {
            let renamed = if seen.contains(&key) {
                format!("{key}-program")
            } else {
                key.clone()
            };
            seen.insert(renamed.clone());
            renamed
        } else {
            library
        };
        named.insert(key, library);
    }
    for case in cases.iter_mut().filter(|c| c.host_files.is_empty()) {
        if let Some(library) = named.get(&case.key) {
            case.library = library.clone();
        } else if !seen.insert(case.library.clone()) {
            // This file's own cases, after the others.
            case.library = case.key.clone();
            seen.insert(case.library.clone());
        }
    }
    cases
}

/// A run of a program in sections (`host-declared-errors-cause`, of
/// `host-declared-errors`), a library of its own, with the program's host code
/// in its namespace (`host_declared_errors_cause`).
fn rename_host_code(case: &mut Case) {
    let Some(program) = case.dir.file_name().and_then(|f| f.to_str()) else {
        return;
    };
    if case.host_files.is_empty() || program == case.library {
        return;
    }
    let from = format!("namespace {} {{", names::namespace(program));
    let to = format!("namespace {} {{", names::namespace(&case.library));
    for (_, text) in &mut case.host_files {
        *text = text.replace(&from, &to);
    }
}

/// A case's generated files; `kit::split_shape`'s at [`shape_variant`]'s
/// low limits, so `runs` runs split code on every push.
fn generate(case: &Case) -> Vec<OutFile> {
    let program = kit::program_for(case, &CPP.rules);
    let files = match case.key == kit::split_shape().key {
        true => translate(&program, &shape_variant()),
        false => translate(&program, &CPP),
    };
    files.unwrap_or_else(|e| panic!("{}: {e}", case.key))
}

/// C++ with limits low enough that `kit::split_shape`'s list and map
/// literals go in parts and its top level's statements in groups
/// (`tree::Limits`).
fn shape_variant() -> temper_be_cpp::Variant {
    temper_be_cpp::Variant {
        name: CPP.name,
        profile: CPP.profile.clone(),
        rules: names::RULES,
        standard: CPP.standard,
        limits: temper_be_cpp::tree::Limits {
            list_part: 4,
            run: 6,
            group: 4,
        },
    }
}

/// A library's generated headers and `.cpp`s include the runtime's
/// headers they use, never the whole runtime (`core.hpp`), so a user's
/// file that includes one parses only what it needs; a module's `.cpp`
/// includes it only for its host code (`_connected.hpp`), which may have
/// been written against it. `runs` compiles each file so, with no part of
/// the runtime before it. Every standard name the file spells is one
/// whose header [`runtime::includes_for`] knows, and it includes that
/// header itself.
fn light_includes(key: &str, files: &[OutFile], host_files: &[(String, String)]) {
    let ident = |c: char| c == '_' || c.is_ascii_alphanumeric();
    for file in files {
        let rest = file.path.split_once('/').map_or("", |(_, r)| r);
        if host_files.iter().any(|(path, _)| path == rest) || file.path.ends_with(".txt") {
            continue;
        }
        let text = &file.text;
        let whole = text.contains("#include <temper-core/core.hpp>");
        let host = text.contains("_connected.hpp\"");
        assert!(
            !whole || (host && file.path.ends_with(".cpp")),
            "{key}: {} includes core.hpp",
            file.path
        );
        assert!(
            !text.contains("temper-core/base.hpp"),
            "{key}: {}",
            file.path
        );
        for (i, _) in text.match_indices("std::") {
            if text[..i].ends_with(ident) {
                continue;
            }
            let after = &text[i + 5..];
            let name = &after[..after.find(|c| !ident(c)).unwrap_or(after.len())];
            assert!(
                runtime::STD.iter().any(|(n, _)| *n == name),
                "{key}: {} spells std::{name}, which runtime::STD lacks",
                file.path
            );
        }
        for (i, _) in text.match_indices("_t") {
            let (before, after) = (&text[..i], &text[i + 2..]);
            if after.starts_with(ident) || before.ends_with("std::") {
                continue;
            }
            let start = before.rfind(|c| !ident(c)).map_or(0, |j| j + 1);
            let name = &text[start..i + 2];
            if name == "_t" || before[..start].ends_with("::") {
                continue;
            }
            assert!(
                runtime::BARE_STD.iter().any(|(n, _)| *n == name),
                "{key}: {} spells {name}, which runtime::BARE_STD lacks",
                file.path
            );
        }
        // The standard headers it needs, which compiles here can't
        // check, as their precompiled header has every one: its own, or
        // those of a generated header it includes, as a module's `.cpp`
        // its `.hpp`.
        let included = |text: &str, line: &str| text.lines().any(|l| l == line);
        let headers: Vec<&OutFile> = (files.iter())
            .filter(|h| included(text, &format!("#include <{}>", h.path)))
            .collect();
        for header in runtime::includes_for(text) {
            if !header.starts_with("<temper-core/") {
                let line = format!("#include {header}");
                assert!(
                    included(text, &line) || headers.iter().any(|h| included(&h.text, &line)),
                    "{key}: {} lacks {line}",
                    file.path
                );
            }
        }
    }
}

fn runtime_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("runtime")
}

/// A callback that can't fail, written at a call of core's member that
/// takes callbacks (a lambda, inline or declared before its statement,
/// or a function's name), takes its plain form: `core::List::sorted(ls,
/// [](…) { … })`, not `trySorted` and `*`
/// (`kit::assert_written_callbacks_plain`). A value of a role, or of
/// another `@fun` interface with an error parameter, kept in a
/// parameter, a local, a field, or a list, returns
/// `core::Expected<R, core::Never>` on purpose, and takes the try form:
/// generic code over the error parameter takes it as it is, as it must a
/// `List<Step<Never>>` or a `ListBuilder` it shares, which nothing could
/// convert.
#[test]
fn no_try_forms_where_nothing_fails() {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/goldens");
    kit::assert_written_callbacks_plain(
        &dir,
        &["functions", "generics", "classes", "big-lists"],
        "cpp",
        |name| {
            (name.strip_prefix("try"))
                .is_some_and(|r| r.starts_with(|c: char| c.is_ascii_uppercase()))
        },
        |text, arg| arg.starts_with('[') || declared_function(text, arg),
    );
}

/// Whether `name` is declared in `text` as a function, at the top level
/// (`static int32_t addOne(`, `int32_t Scaler::triple(`), or as a lambda
/// before its statement (`auto fn6 = [`).
fn declared_function(text: &str, name: &str) -> bool {
    let ident = |c: char| c == '_' || c.is_ascii_alphanumeric() || c == ':';
    if name.is_empty() || !name.chars().all(ident) {
        return false;
    }
    let lambda = format!("auto {name} = [");
    let function = format!(" {name}(");
    text.lines().any(|line| {
        line.trim_start().starts_with(&lambda)
            || (!line.starts_with([' ', '#', '/'])
                && line.contains(&function)
                && line.ends_with('{'))
    })
}

#[test]
fn goldens() {
    kit::with_stack(|| {
        let mut goldens = Goldens::new(env!("CARGO_MANIFEST_DIR"));
        let std = translate(&kit::std_program(), &CPP).unwrap_or_else(|e| panic!("std: {e}"));
        light_includes("std", &std, &[]);
        for case in cases() {
            let files = generate(&case);
            light_includes(&case.key, &files, &case.host_files);
            let library = &case.library;
            let namespace = names::namespace(library);
            let paths: Vec<&str> = files.iter().map(|f| f.path.as_str()).collect();
            if paths.len() != 4 {
                // Several modules, tests, or host code: every file in one
                // golden, but host code's copies only by their paths.
                let mut all = String::new();
                for file in &files {
                    let rest = &file.path[library.len() + 1..];
                    if case.host_files.iter().any(|(path, _)| path == rest) {
                        assert!(
                            case.host_files
                                .contains(&(rest.to_string(), file.text.clone())),
                            "{}: {rest}",
                            case.key
                        );
                        all.push_str(&format!("// {rest}: host code, as it is\n"));
                        continue;
                    }
                    all.push_str(&format!("// {rest}\n{}\n", file.text));
                }
                goldens.check(&format!("{}.cpp", case.key), &all);
                continue;
            }
            assert_eq!(
                paths,
                [
                    format!("{library}/init.hpp"),
                    format!("{library}/init.cpp"),
                    format!("{library}/main.cpp"),
                    format!("{library}/CMakeLists.txt"),
                ],
                "{}",
                case.key
            );
            let header = &files[0].text;
            assert!(
                header.starts_with("#pragma once\n\n")
                    && header.contains(&format!("namespace {namespace} {{\n"))
                    && header.contains("void global_init_init();\n"),
                "{}: {header}",
                case.key
            );
            assert_eq!(
                files[2].text,
                format!(
                    "#include \"{library}/init.hpp\"\n#include \"temper-core/stack_trace.hpp\"\n\nint main() {{\n  temper::core::install_stack_traces();\n  {namespace}::global_init_init();\n}}\n"
                ),
                "{}",
                case.key
            );
            let module = &files[1].text;
            assert!(
                module.starts_with(&format!("#include <{library}/init.hpp>\n")),
                "{}",
                case.key
            );
            // The header and the module, one golden.
            let both = format!("// init.hpp\n{header}\n// init.cpp\n{module}");
            goldens.check(&format!("{}.cpp", case.key), &both);
        }
        goldens.finish();
    });
}

/// `g++`, or `CXX`, and its version, if it runs.
fn find_gxx() -> Option<(String, String)> {
    kit::tool_with("CXX", "g++", "--version")
}

/// `clang++`, or `TEMPER_CLANG_CXX`, if it runs, for the runtime's own
/// C++ tests that clang++ builds too ([`expected_shim`],
/// [`expected_mixed`]). Skipped, with a message, where there's none
/// (the container has none); one that's named and doesn't run is
/// [`kit::missing`], which fails with `TEMPER_REQUIRE_CHECKERS`, as in
/// CI.
fn find_clang() -> Option<String> {
    let named = env::var("TEMPER_CLANG_CXX").ok();
    let name = named.clone().unwrap_or_else(|| "clang++".into());
    let runs = (Command::new(&name).arg("--version").output()).is_ok_and(|o| o.status.success());
    match (runs, named) {
        (true, _) => return Some(name),
        (false, Some(_)) => kit::missing(&format!("{name} (TEMPER_CLANG_CXX)")),
        (false, None) => eprintln!("skipped: clang++ builds (no clang++)"),
    }
    None
}

/// Whether `g++` finds libcurl's headers, for std `net`'s default client
/// (`TEMPER_NET_CURL`, linked with `-lcurl`): where it doesn't, the
/// libraries build without it, and `net`'s requests fail at run time
/// ([`NO_CLIENT`]), as Kotlin's suite expects of C++ (`kit::without_net`).
fn curl() -> bool {
    static FOUND: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *FOUND.get_or_init(|| {
        let Some((gxx, _)) = find_gxx() else {
            return false;
        };
        let probe = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("curl-probe.cpp");
        fs::write(&probe, "#include <curl/curl.h>\n").unwrap();
        let found = (Command::new(gxx).args(["-fsyntax-only"]).arg(&probe))
            .output()
            .is_ok_and(|o| o.status.success());
        if !found {
            eprintln!("std net's libcurl client skipped: no libcurl headers (curl/curl.h)");
        }
        found
    })
}

/// What a request says, once, on stderr, without a client: no libcurl,
/// and none plugged in.
const NO_CLIENT: &str = "std/net: no client: build with libcurl (TEMPER_NET_CURL), \
    or call temper::core::net::set_client\n";

/// A way of building: its name, and the options it adds to [`STRICT`].
struct Mode {
    name: &'static str,
    options: &'static [&'static str],
}

impl Mode {
    /// [`Mode::options`], then `TEMPER_CXXFLAGS`, split at spaces, for every
    /// mode but [`TSAN`], whose sanitizer can't be combined with others (the
    /// nightly workflow builds with AddressSanitizer this way), and
    /// [`strict`]'s, which only compile.
    fn flags(&self) -> Vec<String> {
        let mut flags: Vec<String> = self.options.iter().map(|o| o.to_string()).collect();
        let strict = [STRICT_O2, STRICT_O2_TESTS, STRICT_O3, STRICT_O3_TESTS].map(|m| m.name);
        if self.name != TSAN.name && !strict.contains(&self.name) {
            let extra = env::var("TEMPER_CXXFLAGS").unwrap_or_default();
            flags.extend(extra.split_whitespace().map(String::from));
        }
        if curl() {
            flags.push("-DTEMPER_NET_CURL".into());
        }
        flags
    }
}

const PLAIN: Mode = Mode {
    name: "plain",
    options: &["-O1"],
};

/// AddressSanitizer and UndefinedBehaviorSanitizer, any report fatal.
/// GCC 13 warns, wrongly, of a `std::function` maybe uninitialized in
/// libstdc++'s own `<regex>` (which the runtime's `regex.hpp` uses, for
/// std's regex) when sanitizing, so that warning isn't an error here.
const ASAN: Mode = Mode {
    name: "asan",
    options: &[
        "-O1",
        "-g",
        "-fno-omit-frame-pointer",
        "-fsanitize=address,undefined",
        "-fno-sanitize-recover=all",
        "-Wno-error=maybe-uninitialized",
    ],
};

/// ThreadSanitizer, without position-independent code, which leaves
/// fewer mappings where TSan's shadow memory goes (below, "tsan").
const TSAN: Mode = Mode {
    name: "tsan",
    options: &["-O1", "-g", "-fsanitize=thread", "-fno-pie", "-no-pie"],
};

/// [`strict`]'s build: compiled only, optimized as a release is (CMake's
/// `RelWithDebInfo`), where GCC's warnings that follow the code's paths
/// (`-Wnull-dereference`, `-Wmaybe-uninitialized`, `-Warray-bounds`, and
/// the like) see what `-O1` doesn't inline.
const STRICT_O2: Mode = Mode {
    name: "strict-o2",
    options: &["-O2"],
};

/// [`STRICT_O2`], with the tests defined.
const STRICT_O2_TESTS: Mode = Mode {
    name: "strict-o2-tests",
    options: &["-O2", "-DTEMPER_TESTS"],
};

/// [`STRICT_O2`] at `-O3`, CMake's `Release`, which inlines and unrolls
/// more again (g++'s `-Warray-bounds` in libstdc++'s `vector<bool>` showed
/// only here), for the newest GCC [`strict`] has.
const STRICT_O3: Mode = Mode {
    name: "strict-o3",
    options: &["-O3"],
};

/// [`STRICT_O3`], with the tests defined.
const STRICT_O3_TESTS: Mode = Mode {
    name: "strict-o3-tests",
    options: &["-O3", "-DTEMPER_TESTS"],
};

/// `clang++`'s options for generated code, for [`strict`]: [`STRICT`]'s,
/// as clang names them, less GCC's own (`-Wduplicated-branches`,
/// `-Wduplicated-cond`, `-Wlogical-op`, `-Wuseless-cast`,
/// `-Wstrict-null-sentinel`, `-Wredundant-decls`'s GCC sense, and the
/// levels of `-Wcast-align=strict` and `-Wimplicit-fallthrough=5`), with
/// `-Wmissing-prototypes`, which is GCC's `-Wmissing-declarations` for
/// C++. Checked only in CI: the container has no clang.
const CLANG_STRICT: &[&str] = &[
    "-std=c++14",
    "-Wall",
    "-Wextra",
    "-Wpedantic",
    "-Werror",
    "-Wcast-align",
    "-Wcast-qual",
    "-Wconversion",
    "-Wdate-time",
    "-Wdouble-promotion",
    "-Wextra-semi",
    "-Wfloat-equal",
    "-Wformat=2",
    "-Wimplicit-fallthrough",
    "-Wmissing-prototypes",
    "-Wnon-virtual-dtor",
    "-Wnull-dereference",
    "-Wold-style-cast",
    "-Woverloaded-virtual",
    "-Wpessimizing-move",
    "-Wredundant-move",
    "-Wshadow",
    "-Wsign-conversion",
    "-Wsuggest-override",
    "-Wswitch-enum",
    "-Wundef",
    "-Wvla",
    "-Wzero-as-null-pointer-constant",
];

/// The compilers [`strict`] builds with, each with its `--version`:
/// `TEMPER_STRICT_CXX`, split at spaces (empty for none), or else
/// `g++-12` and `g++-14`, the oldest and newest GCC that CI has, those
/// that run. With `TEMPER_REQUIRE_CHECKERS`, one that's named and
/// doesn't run fails.
fn strict_compilers() -> Vec<(String, String)> {
    let named = env::var("TEMPER_STRICT_CXX").ok();
    let names: Vec<String> = match &named {
        Some(list) => list.split_whitespace().map(String::from).collect(),
        None => vec!["g++-12".into(), "g++-14".into()],
    };
    let mut found = Vec::new();
    for name in names {
        let out = Command::new(&name).arg("--version").output();
        match out {
            Ok(out) if out.status.success() => {
                found.push((name, String::from_utf8_lossy(&out.stdout).into_owned()));
            }
            _ if named.is_some() => kit::missing(&format!("{name} (TEMPER_STRICT_CXX)")),
            _ => eprintln!("strict: skipped {name}, which isn't installed"),
        }
    }
    found
}

/// Runs a command, panicking with its errors if it fails.
fn check(what: &str, mut command: Command) -> Output {
    let out = command.output().unwrap();
    assert!(
        out.status.success(),
        "{what}:\n{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    out
}

/// The runtime's precompiled header for a mode, built once and kept
/// under `CARGO_TARGET_TMPDIR` until the runtime's headers, the options,
/// or `g++` change: a directory holding `runtime.hpp`, which includes
/// [`pch_header`], and its `.gch`, for `-include runtime.hpp`.
/// The first build also checks the runtime itself with every warning it
/// tolerates, and, for [`PLAIN`], each of its headers alone.
fn runtime_pch(gxx: &str, version: &str, mode: &Mode) -> PathBuf {
    runtime_pch_with(
        gxx,
        version,
        mode,
        STRICT,
        Some(&STRICT[..RUNTIME_WARNINGS]),
    )
}

/// [`runtime_pch`], with these warning options in place of [`STRICT`],
/// and the runtime checked with `runtime`'s, if any, when it's built.
fn runtime_pch_with(
    gxx: &str,
    version: &str,
    mode: &Mode,
    warnings: &[&str],
    runtime: Option<&[&str]>,
) -> PathBuf {
    let header = pch_header(mode);
    let compiler = Path::new(gxx).file_name().unwrap().to_string_lossy();
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR"))
        .join(format!("be-cpp-runtime-{}-{compiler}", mode.name));
    let mut headers: Vec<PathBuf> = fs::read_dir(runtime_dir().join("temper-core"))
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    headers.sort();
    let gch = root.join("runtime.hpp.gch");
    kit::cached(
        &root,
        (version, warnings, mode.flags(), &header),
        &headers,
        &gch,
        || {
            // The runtime as it is, an ordinary directory.
            if let Some(runtime) = runtime {
                let probe = root.join("probe.cpp");
                fs::write(
                    &probe,
                    "#include <temper-core/core.hpp>\n#include <temper-core/net.hpp>\n\
                     #include <temper-core/test_main.hpp>\n",
                )
                .unwrap();
                let mut command = Command::new(gxx);
                command
                    .args(runtime)
                    .args(mode.flags())
                    .arg("-I")
                    .arg(runtime_dir())
                    .args(["-fsyntax-only"])
                    .arg(&probe);
                check("g++, the runtime with its warnings", command);
                if mode.name == PLAIN.name {
                    // Headers, not the stack traces' CMake and `.cpp`.
                    let hpps: Vec<PathBuf> = (headers.iter())
                        .filter(|h| h.extension().is_some_and(|e| e == "hpp"))
                        .cloned()
                        .collect();
                    headers_alone(gxx, runtime, mode, &root, &hpps);
                }
            }
            fs::write(root.join("runtime.hpp"), &header).unwrap();
            let mut command = Command::new(gxx);
            command
                .args(warnings)
                .args(mode.flags())
                .arg("-isystem")
                .arg(runtime_dir())
                .args(["-x", "c++-header"])
                .arg(root.join("runtime.hpp"))
                .arg("-o")
                .arg(&gch);
            check("g++, the runtime's precompiled header", command);
        },
    );
    root
}

/// How many compilers run at once: as many as `temper test -b cpp`
/// builds with ([`tools::jobs`]): `TEMPER_CXX_JOBS`, which can ask for
/// fewer where memory's short (an `-O3` group's `cc1plus` takes up to a
/// gigabyte), else one per CPU, four at most.
fn jobs() -> usize {
    tools::jobs().unwrap_or_else(|why| panic!("{why}"))
}

/// Held by [`runs`] and [`strict`] while they build, so that only one
/// has [`jobs`] compilers running at a time (an optimized group's
/// `cc1plus` takes half a gigabyte).
static BUILDS: Mutex<()> = Mutex::new(());

/// Runs `work` on every item, [`jobs`] at a time, each thread taking the
/// next item as it finishes one, giving the results in order.
fn parallel<T: Sync, R: Send>(items: &[T], work: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let next = AtomicUsize::new(0);
    let results: Vec<Mutex<Option<R>>> = items.iter().map(|_| Mutex::new(None)).collect();
    std::thread::scope(|scope| {
        for _ in 0..jobs().min(items.len()) {
            scope.spawn(|| {
                loop {
                    let i = next.fetch_add(1, Ordering::Relaxed);
                    let Some(item) = items.get(i) else { break };
                    *results[i].lock().unwrap() = Some(work(item));
                }
            });
        }
    });
    (results.into_iter())
        .map(|r| r.into_inner().unwrap().unwrap())
        .collect()
}

/// Warnings that a test's own code trips on purpose, off for its library:
/// `semantics/type-checked-locals`' `if` whose branches do the same, and
/// its functions, which only code after its first error's panic calls,
/// which isn't written, so they're unused.
const ALLOWED_WARNINGS: [(&str, &str); 2] = [
    ("type-checked-locals", "-Wno-duplicated-branches"),
    ("type-checked-locals", "-Wno-unused-function"),
];

/// Warnings that `-Wall` turns on in g++ and clang++ alike, which
/// [`ALLOWED_WARNINGS`] may turn off where a set has `-Wall`.
const IN_WALL: [&str; 1] = ["-Wunused-function"];

/// Compiles one `.cpp` (or a bulk group's) to `object`, with the
/// generated libraries' root (`src`) as an include directory, giving
/// `g++`'s errors, under `what`, if it fails.
fn compile_one(
    gxx: &str,
    warnings: &[&str],
    mode: &Mode,
    pch: &Path,
    src: &Path,
    source: &Path,
    object: &Path,
) -> Result<(), String> {
    fs::create_dir_all(object.parent().unwrap()).unwrap();
    // A library's file, or a bulk group that includes one.
    let text = fs::read_to_string(source).unwrap_or_default();
    let allowed = (ALLOWED_WARNINGS.iter())
        .filter(|(library, _)| {
            let dir = format!("{library}/");
            source.to_string_lossy().contains(&format!("/{dir}")) || text.contains(&dir)
        })
        .map(|&(_, flag)| flag)
        // Of warnings the set has, itself or by `-Wall`: clang++ has no
        // `-Wduplicated-branches`.
        .filter(|flag| {
            let on = flag.replacen("-Wno-", "-W", 1);
            warnings.contains(&on.as_str())
                || (warnings.contains(&"-Wall") && IN_WALL.contains(&on.as_str()))
        });
    let out = Command::new(gxx)
        .args(warnings)
        .args(allowed)
        .args(mode.flags())
        .arg("-isystem")
        .arg(runtime_dir())
        .arg("-I")
        .arg(src)
        .arg("-include")
        .arg(pch.join("runtime.hpp"))
        .arg("-c")
        .arg(source)
        .arg("-o")
        .arg(object)
        .output()
        .unwrap();
    if out.status.success() {
        return Ok(());
    }
    Err(format!(
        "g++ ({}), {}:\n{}{}",
        mode.name,
        source.display(),
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    ))
}

/// What a mode's precompiled header includes: for [`PLAIN`]'s and
/// [`TESTS`]'s builds, which compile each file alone, only the standard
/// headers that generated code includes, none of the runtime's, so each
/// generated header and `.cpp` is checked to include the runtime's
/// headers it uses ([`light_includes`]); for the rest, which build what
/// those have checked, the whole runtime. (With no precompiled header,
/// the plain build took 2.5 times as long.)
fn pch_header(mode: &Mode) -> String {
    if mode.name != PLAIN.name && mode.name != TESTS.name {
        return "#include <temper-core/core.hpp>\n".into();
    }
    let mut std: Vec<&str> = (runtime::STD.iter().chain(runtime::BARE_STD))
        .map(|(_, h)| *h)
        .collect();
    std.sort();
    std.dedup();
    let mut text = String::new();
    for h in std {
        let _ = writeln!(text, "#include {h}");
    }
    text
}

/// Each of the runtime's headers compiles alone, so including only what
/// a file uses ([`light_includes`]) works whatever it uses; `net.hpp`'s
/// libcurl client only where `g++` finds libcurl ([`curl`]).
fn headers_alone(gxx: &str, warnings: &[&str], mode: &Mode, root: &Path, headers: &[PathBuf]) {
    let errors: Vec<String> = parallel(headers, |header| {
        let name = header.file_name().unwrap().to_string_lossy();
        let probe = root.join(format!("alone-{name}.cpp"));
        fs::write(&probe, format!("#include <temper-core/{name}>\n")).unwrap();
        let out = Command::new(gxx)
            .args(warnings)
            .args(mode.flags())
            .arg("-I")
            .arg(runtime_dir())
            .arg("-fsyntax-only")
            .arg(&probe)
            .output()
            .unwrap();
        match out.status.success() {
            true => None,
            false => Some(format!(
                "g++, {name} alone:\n{}",
                String::from_utf8_lossy(&out.stderr)
            )),
        }
    })
    .into_iter()
    .flatten()
    .collect();
    assert!(errors.is_empty(), "{}", errors.join("\n"));
}

/// Compiles `.cpp` files to objects beside `out`, each alone, [`jobs`]
/// at a time, failing with every file's errors.
fn compile(
    gxx: &str,
    mode: &Mode,
    pch: &Path,
    src: &Path,
    out: &Path,
    sources: &[PathBuf],
) -> Vec<PathBuf> {
    compile_with(gxx, STRICT, mode, pch, src, out, sources)
}

/// [`compile`], with these warning options in place of [`STRICT`].
fn compile_with(
    gxx: &str,
    warnings: &[&str],
    mode: &Mode,
    pch: &Path,
    src: &Path,
    out: &Path,
    sources: &[PathBuf],
) -> Vec<PathBuf> {
    let objects: Vec<PathBuf> = sources
        .iter()
        .map(|s| {
            let rel = s.strip_prefix(src).unwrap_or(s);
            out.join(rel).with_extension("o")
        })
        .collect();
    let pairs: Vec<(&PathBuf, &PathBuf)> = sources.iter().zip(&objects).collect();
    let errors: Vec<String> = parallel(&pairs, |(source, object)| {
        compile_one(gxx, warnings, mode, pch, src, source, object)
    })
    .into_iter()
    .filter_map(Result::err)
    .collect();
    assert!(errors.is_empty(), "{}", errors.join("\n"));
    objects
}

/// Whether to build the sanitizers' libraries in bulk ([`compile_bulk`]):
/// unless `TEMPER_CPP_BULK=0`, which builds each file alone.
fn bulk() -> bool {
    env::var("TEMPER_CPP_BULK").map_or(true, |v| v != "0")
}

/// [`compile`], but several files to one object, which instantiates the
/// runtime's templates once a group rather than once a file: [`jobs`]
/// groups, or more, each a `.cpp` including its files, of like sizes,
/// with at most one file of each library, whose modules share a
/// namespace and may share a private name. A group that fails is
/// compiled file by file, and those errors are the ones reported, as
/// alone; if they all pass, the group clashed only with itself. Only for
/// what the plain build has already checked file by file.
fn compile_bulk(
    gxx: &str,
    mode: &Mode,
    pch: &Path,
    src: &Path,
    out: &Path,
    sources: &[PathBuf],
) -> Vec<PathBuf> {
    compile_bulk_with(gxx, STRICT, mode, pch, src, out, sources)
}

/// [`compile_bulk`], with these warning options in place of [`STRICT`].
fn compile_bulk_with(
    gxx: &str,
    warnings: &[&str],
    mode: &Mode,
    pch: &Path,
    src: &Path,
    out: &Path,
    sources: &[PathBuf],
) -> Vec<PathBuf> {
    if !bulk() {
        return compile_with(gxx, warnings, mode, pch, src, out, sources);
    }
    let library = |s: &PathBuf| {
        s.strip_prefix(src)
            .unwrap()
            .components()
            .next()
            .map(|c| c.as_os_str().to_owned())
    };
    let size = |s: &PathBuf| fs::metadata(s).unwrap().len();
    let mut sorted: Vec<&PathBuf> = sources.iter().collect();
    sorted.sort_by_key(|s| std::cmp::Reverse(size(s)));
    let mut groups: Vec<(u64, Vec<PathBuf>)> = vec![(0, Vec::new()); jobs()];
    for source in sorted {
        let open = (groups.iter_mut())
            .filter(|(_, files)| files.iter().all(|f| library(f) != library(source)))
            .min_by_key(|(load, _)| *load);
        match open {
            Some((load, files)) => {
                *load += size(source);
                files.push(source.clone());
            }
            None => groups.push((size(source), vec![source.clone()])),
        }
    }
    groups.retain(|(_, files)| !files.is_empty());
    let units: Vec<(PathBuf, PathBuf, Vec<PathBuf>)> = (groups.into_iter().enumerate())
        .map(|(i, (_, files))| {
            let unit = out.join(format!("bulk-{i}.cpp"));
            let mut text = String::new();
            for file in &files {
                writeln!(text, "#include \"{}\"", file.display()).unwrap();
            }
            fs::create_dir_all(out).unwrap();
            fs::write(&unit, text).unwrap();
            (unit.clone(), unit.with_extension("o"), files)
        })
        .collect();
    let results = parallel(&units, |(unit, object, _)| {
        compile_one(gxx, warnings, mode, pch, src, unit, object)
    });
    let mut objects = Vec::new();
    for ((_, object, files), result) in units.iter().zip(results) {
        if result.is_ok() {
            objects.push(object.clone());
        } else {
            objects.extend(compile_with(gxx, warnings, mode, pch, src, out, files));
            eprintln!(
                "g++ ({}): a bulk group failed, but each file alone passed",
                mode.name
            );
        }
    }
    objects
}

fn link(gxx: &str, mode: &Mode, objects: &[PathBuf], exe: &Path) {
    let mut command = Command::new(gxx);
    command.args(mode.flags()).args(objects).arg("-o").arg(exe);
    if curl() {
        command.arg("-lcurl");
    }
    check(
        &format!("g++ ({}), linking {}", mode.name, exe.display()),
        command,
    );
}

/// An entry point, or a few, that users call with no init first, which
/// run it themselves.
struct FirstUse {
    /// The runner's argument.
    name: &'static str,
    /// The cases whose logs come first.
    logs: &'static [&'static str],
    /// The C++ that prints what each gives, and the lines printed after.
    prints: &'static [(&'static str, &'static str)],
}

/// [`FirstUse`] runs. `first-use-order` enters a module that another
/// imports, then that one, which initializes the first only once, before
/// it. `first-use-palette` reads `module-state`'s `Palette.warm` first,
/// whose init sets it and `favorite`, which reads it, in order.
const FIRST_USE: &[FirstUse] = &[
    FirstUse {
        name: "first-use-function",
        logs: &["modules"],
        prints: &[("modules::sum(3)", "17")],
    },
    FirstUse {
        name: "first-use-order",
        logs: &[],
        prints: &[
            ("modules::twice(2)", "hello, helpers from deep\n4"),
            (
                "modules::sum(3)",
                "hello, modules from deep\nsum 17\nshare 3 42\nown, state 1 engine 4 parts 5\ncalls 0\ncalls now 3\nruled 7\ntrue true true\npaired a2 at at a5\n17",
            ),
        ],
    },
    FirstUse {
        name: "first-use-import",
        logs: &["imports-values"],
        prints: &[("values::timesMagic(2)", "84")],
    },
    FirstUse {
        name: "first-use-value",
        logs: &[],
        prints: &[("values::magicNumber()", "42")],
    },
    FirstUse {
        name: "first-use-static",
        logs: &["classes-static-properties"],
        prints: &[("static_properties::Simple::other()", "22")],
    },
    FirstUse {
        name: "first-use-palette",
        logs: &["module-state"],
        prints: &[(
            "module_state::Palette::warm()->name << \" \" << module_state::favorite()->name",
            "p-warm p-warm",
        )],
    },
];

/// What a [`FIRST_USE`] run logs.
fn first_use_expected(cases: &[Case], run: &FirstUse) -> Vec<String> {
    let mut out = Vec::new();
    for key in run.logs {
        let case = cases.iter().find(|c| c.key == *key).unwrap();
        out.extend(case.expected.iter().cloned());
    }
    for (_, printed) in run.prints {
        out.extend(printed.lines().map(String::from));
    }
    out
}

/// The runner: runs the init of the library named on its command line;
/// a [`FIRST_USE`] run; or, for `threads`, `module-state`'s `tick` and
/// `report` from 8 threads, 1,000 times each, the first calls of which
/// run its init, once. It installs stack traces, as a generated
/// `main.cpp` does, so an uncaught error says what it was.
fn runner(cases: &[Case], first_use: &[FirstUse]) -> String {
    let mut includes = String::new();
    let mut branches = String::new();
    for case in cases {
        includes.push_str(&format!("#include \"{}/init.hpp\"\n", case.library));
        branches.push_str(&format!(
            "  if (name == \"{}\") {{\n    {}::global_init_init();\n  }}\n",
            case.key,
            names::namespace(&case.library)
        ));
    }
    for run in first_use {
        branches.push_str(&format!("  if (name == \"{}\") {{\n", run.name));
        for (code, _) in run.prints {
            branches.push_str(&format!("    std::cout << {code} << \"\\n\";\n"));
        }
        branches.push_str("  }\n");
    }
    format!(
        r#"{includes}#include "temper-core/stack_trace.hpp"

#include <iostream>
#include <string>
#include <thread>
#include <vector>

namespace {{

void threads() {{
  std::vector<std::thread> threads;
  for (int i = 0; i < 8; i++) {{
    threads.emplace_back([] {{
      for (int j = 0; j < 1000; j++) {{
        module_state::tick();
        module_state::report();
      }}
    }});
  }}
  for (std::thread &thread : threads) {{
    thread.join();
  }}
  std::cout << "ticks " << module_state::ticks() << "\n";
}}

}}  // namespace

int main(int argc, char **argv) {{
  temper::core::install_stack_traces();
  if (argc < 2) {{
    return 2;
  }}
  std::string name = argv[1];
  if (name == "threads") {{
    threads();
    return 0;
  }}
{branches}}}
"#
    )
}

/// Runs an executable, comparing what it logs, retrying where
/// ThreadSanitizer can't place its shadow memory (it exits with 66 and
/// "unexpected memory mapping" when the kernel randomizes mappings over
/// more bits than it expects, as Linux 6's default does; disabling that
/// takes `setarch -R` or a sysctl, which a sandbox may not allow, so a
/// few tries do instead), or crashes silently as it starts.
fn run(failures: &mut Vec<String>, name: &str, exe: &Path, args: &[&str], expected: &[String]) {
    for _ in 0..40 {
        let out = Command::new(exe).args(args).output().unwrap();
        let stdout = String::from_utf8_lossy(&out.stdout);
        let stderr = String::from_utf8_lossy(&out.stderr);
        if out.status.code() == Some(66) && stderr.contains("unexpected memory mapping") {
            continue;
        }
        // Or it crashes as it starts, before the program prints or
        // ThreadSanitizer reports anything.
        let silent_crash =
            out.status.code().is_none() && out.stdout.is_empty() && stderr.is_empty();
        if name.ends_with("(tsan)") && silent_crash {
            continue;
        }
        let actual: Vec<&str> = stdout.lines().collect();
        // Without libcurl, std `net`'s requests say so.
        let stderr = stderr.strip_prefix(NO_CLIENT).unwrap_or(&stderr);
        if !out.status.success() || actual != expected || !stderr.is_empty() {
            failures.push(format!(
                "{name}: expected {expected:?}, got {actual:?} ({})\n{stderr}",
                out.status
            ));
        }
        return;
    }
    failures.push(format!(
        "{name}: ThreadSanitizer couldn't map its memory in 40 tries"
    ));
}

/// [`run`] for a case: one expected to fail ([`Case::fails`]) must fail,
/// after logging what's expected, as [`kit::check_case`] checks.
fn run_case(failures: &mut Vec<String>, name: &str, exe: &Path, args: &[&str], case: &Case) {
    if !case.fails {
        return run(failures, name, exe, args, &case.expected);
    }
    let out = Command::new(exe).args(args).output().unwrap();
    kit::check_case(failures, "cpp", name, &out, case);
}

#[test]
fn runs() {
    let Some((gxx, version)) = find_gxx() else {
        kit::missing("no g++ (on PATH, or named by CXX)");
        return;
    };
    let _builds = BUILDS.lock().unwrap_or_else(|e| e.into_inner());
    kit::with_stack(move || {
        let out = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("be-cpp");
        let _ = fs::remove_dir_all(&out);
        let src = out.join("src");
        // Libraries with host code are each `work`, so each builds alone,
        // but those that run as tests, which are named as themselves and
        // build with std's `testing` as other tests do (their host code
        // a header, as the shared `host-error-tests`' is).
        let (connected, cases): (Vec<Case>, Vec<Case>) = kit::with_split_programs(cases())
            .into_iter()
            .partition(connected_alone);
        // Those that run as tests alone, and the rest also as programs.
        let (as_tests, cases): (Vec<Case>, Vec<Case>) =
            cases.into_iter().partition(|c| c.tests.is_some());
        let mut inits = Vec::new();
        let mut mains = Vec::new();
        // std, which tests and the libraries that import std's modules
        // use, beside the libraries.
        let std = translate(&kit::std_program(), &CPP).unwrap_or_else(|e| panic!("std: {e}"));
        let mut std_sources = Vec::new();
        for file in std {
            let path = src.join(&file.path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, &file.text).unwrap();
            if file.path.ends_with(".cpp") && !file.path.ends_with("/main.cpp") {
                std_sources.push(path);
            }
        }
        // Each library with tests: its modules, std's, then its `test.cpp`.
        let mut tested: Vec<(&Case, Vec<PathBuf>)> = Vec::new();
        for case in cases.iter().chain(&as_tests) {
            let files = generate(case);
            if files.iter().any(|f| f.path.ends_with("/test.cpp")) {
                let mut sources: Vec<PathBuf> = (files.iter())
                    .filter(|f| f.path.ends_with(".cpp") && !f.path.ends_with("/main.cpp"))
                    .map(|f| src.join(&f.path))
                    .chain(std_sources.iter().cloned())
                    .collect();
                sources.sort_by_key(|s| s.ends_with("test.cpp"));
                tested.push((case, sources));
            }
            if case.tests.is_some() {
                for file in files {
                    let path = src.join(&file.path);
                    fs::create_dir_all(path.parent().unwrap()).unwrap();
                    fs::write(&path, &file.text).unwrap();
                }
                continue;
            }
            for file in files {
                let path = src.join(&file.path);
                fs::create_dir_all(path.parent().unwrap()).unwrap();
                fs::write(&path, &file.text).unwrap();
                if file.path.ends_with("/main.cpp") {
                    mains.push(path);
                } else if file.path.ends_with(".cpp") && !file.path.ends_with("/test.cpp") {
                    inits.push(path);
                }
            }
        }
        // std's modules, for the runner, where a library imports them.
        if cases.iter().any(Case::needs_std) {
            inits.extend(std_sources.iter().cloned());
        }
        let runner_cpp = src.join("runner.cpp");
        fs::write(&runner_cpp, runner(&cases, FIRST_USE)).unwrap();
        let mut failures = Vec::new();

        // Every library, strictly, each `main.cpp` too, and the runner;
        // one `main.cpp` linked as Kotlin's program is.
        let pch = runtime_pch(&gxx, &version, &PLAIN);
        let bin = out.join("plain");
        let mut sources = inits.clone();
        sources.extend(mains.iter().cloned());
        sources.push(runner_cpp.clone());
        let objects = compile(&gxx, &PLAIN, &pch, &src, &bin, &sources);
        let (init_objects, rest) = objects.split_at(inits.len());
        let (main_objects, runner_object) = rest.split_at(mains.len());
        let program = bin.join("program");
        let first = src.join(&cases[0].library);
        let first_objects = (inits.iter().zip(init_objects))
            .filter(|(source, _)| source.starts_with(&first))
            .map(|(_, object)| object.clone());
        let mut program_objects = vec![main_objects[0].clone()];
        program_objects.extend(first_objects);
        link(&gxx, &PLAIN, &program_objects, &program);
        run(&mut failures, "main.cpp", &program, &[], &cases[0].expected);
        let mut all = init_objects.to_vec();
        all.extend(runner_object.iter().cloned());
        let runner_exe = bin.join("runner");
        link(&gxx, &PLAIN, &all, &runner_exe);
        let threads_expected = kit::threads_expected(&cases);
        for case in &cases {
            run_case(&mut failures, &case.key, &runner_exe, &[&case.key], case);
        }
        run(
            &mut failures,
            "module-state threads",
            &runner_exe,
            &["threads"],
            &threads_expected,
        );
        for first in FIRST_USE {
            let expected = first_use_expected(&cases, first);
            run(
                &mut failures,
                first.name,
                &runner_exe,
                &[first.name],
                &expected,
            );
        }

        // Tests, with std's `testing`, their failures compared with what
        // each case expects.
        if !tested.is_empty() {
            let pch = runtime_pch(&gxx, &version, &TESTS);
            let bin = out.join("tests");
            for (case, sources) in &tested {
                let key = &case.key;
                let objects = compile(&gxx, &TESTS, &pch, &src, &bin.join(key), sources);
                let exe = bin.join(key).join("test");
                link(&gxx, &TESTS, &objects, &exe);
                let dir = exe.parent().unwrap();
                let run = Command::new(&exe).current_dir(dir).output().unwrap();
                let actual = kit::junit_file_results(&dir.join("test-results.xml"))
                    .filter(|_| run.status.success());
                kit::check_tests(&mut failures, case, actual, &run, kit::test_name_words);
            }
        }

        // Each library with host code, alone, its host `.cpp`s with its
        // modules and those of the shared libraries it imports, as its
        // CMake project builds them, and its `main.cpp`
        // linked as Kotlin's program, plainly and under the sanitizers.
        // Host `.cpp`s aren't written for [`STRICT`] (the functional
        // test's `length` converts `size()` to `int32_t`), so they build
        // with C++14 alone; the `_connected.hpp` that generated `.cpp`s
        // include answers to it with them.
        for case in &connected {
            let root = out.join("connected").join(&case.key);
            let src = root.join("src");
            let mut sources = imported(case, &src);
            let mut host = Vec::new();
            for file in generate(case) {
                let path = src.join(&file.path);
                fs::create_dir_all(path.parent().unwrap()).unwrap();
                fs::write(&path, &file.text).unwrap();
                let rest = &file.path[case.library.len() + 1..];
                if case.host_files.iter().any(|(p, _)| p == rest) {
                    if rest.ends_with(".cpp") {
                        host.push(path);
                    }
                } else if file.path.ends_with(".cpp") {
                    sources.push(path);
                }
            }
            for mode in [&PLAIN, &ASAN] {
                let pch = runtime_pch(&gxx, &version, mode);
                let bin = root.join(mode.name);
                let mut objects = compile(&gxx, mode, &pch, &src, &bin, &sources);
                objects.extend(compile_with(
                    &gxx,
                    &["-std=c++14"],
                    mode,
                    &pch,
                    &src,
                    &bin,
                    &host,
                ));
                let exe = bin.join("program");
                link(&gxx, mode, &objects, &exe);
                let name = format!("{} ({})", case.key, mode.name);
                run_case(&mut failures, &name, &exe, &[], case);
            }
        }

        // The same under AddressSanitizer and UndefinedBehaviorSanitizer.
        // In bulk, as the plain build checked each file alone.
        let pch = runtime_pch(&gxx, &version, &ASAN);
        let bin = out.join("asan");
        let mut sources = inits.clone();
        sources.push(runner_cpp.clone());
        let objects = compile_bulk(&gxx, &ASAN, &pch, &src, &bin, &sources);
        let runner_exe = bin.join("runner");
        link(&gxx, &ASAN, &objects, &runner_exe);
        for case in &cases {
            let name = format!("{} (asan, ubsan)", case.key);
            run_case(&mut failures, &name, &runner_exe, &[&case.key], case);
        }
        let name = "module-state threads (asan, ubsan)";
        run(
            &mut failures,
            name,
            &runner_exe,
            &["threads"],
            &threads_expected,
        );
        for first in FIRST_USE {
            let expected = first_use_expected(&cases, first);
            let label = format!("{} (asan, ubsan)", first.name);
            run(&mut failures, &label, &runner_exe, &[first.name], &expected);
        }

        // The threads under ThreadSanitizer, with only what they run:
        // `module-state`, std if it imports std, and a runner of its own;
        // with libcurl, std `net`'s tests too, whose default client
        // answers from a thread of its own.
        let state = (cases.iter())
            .find(|c| c.library == "module-state")
            .unwrap();
        let mut tsan_cases = vec![state.clone()];
        if curl() {
            let net = |c: &&Case| kit::NET.iter().any(|t| c.key == t.replace('/', "-"));
            tsan_cases.extend(cases.iter().filter(net).cloned());
        }
        let tsan_cpp = src.join("runner-tsan.cpp");
        fs::write(&tsan_cpp, runner(&tsan_cases, &[])).unwrap();
        let pch = runtime_pch(&gxx, &version, &TSAN);
        let bin = out.join("tsan");
        let wanted = |s: &PathBuf| {
            (tsan_cases.iter()).any(|c| {
                s.starts_with(src.join(&c.library)) || c.needs_std() && std_sources.contains(s)
            })
        };
        let mut sources: Vec<PathBuf> = inits.iter().filter(|s| wanted(s)).cloned().collect();
        sources.push(tsan_cpp);
        let objects = compile(&gxx, &TSAN, &pch, &src, &bin, &sources);
        let runner_exe = bin.join("runner");
        link(&gxx, &TSAN, &objects, &runner_exe);
        let name = "module-state threads (tsan)";
        run(
            &mut failures,
            name,
            &runner_exe,
            &["threads"],
            &threads_expected,
        );
        for case in &tsan_cases[1..] {
            let name = format!("{} (tsan)", case.key);
            run_case(&mut failures, &name, &runner_exe, &[&case.key], case);
        }

        kit::assert_none(&failures);
    });
}

/// The shared libraries a library with host code imports, which builds
/// alone ([`connected_alone`]), written beside it under `src`: their
/// modules' `.cpp`s, to build with it.
fn imported(case: &Case, src: &Path) -> Vec<PathBuf> {
    let mut sources = Vec::new();
    for library in kit::libraries(case, "cpp") {
        for file in generate(&library) {
            let path = src.join(&file.path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, &file.text).unwrap();
            let module = !file.path.ends_with("/main.cpp") && !file.path.ends_with("/test.cpp");
            if file.path.ends_with(".cpp") && module {
                sources.push(path);
            }
        }
    }
    sources
}

/// Every library's generated C++, as other people build it: each `.cpp`
/// of every case [`runs`] builds, std's, and the generated files of the
/// libraries with host code, compiled (not linked) at `-O2` with every
/// warning an error, by each of [`strict_compilers`]: g++ with
/// [`STRICT`], clang++ with [`CLANG_STRICT`]; the newest GCC again at
/// `-O3` ([`STRICT_O3`]), but not the libraries with host code. Every
/// library compiles without `TEMPER_TESTS`, as users build it, and those
/// with tests, and std, again with it. In bulk ([`compile_bulk`]),
/// which inlines across a group's files, a library with host code alone.
#[test]
fn strict() {
    let compilers = strict_compilers();
    if compilers.is_empty() {
        eprintln!("strict: skipped, no compiler (TEMPER_STRICT_CXX, or g++-12 and g++-14)");
        return;
    }
    let _builds = BUILDS.lock().unwrap_or_else(|e| e.into_inner());
    kit::with_stack(move || {
        let out = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("be-cpp-strict");
        let _ = fs::remove_dir_all(&out);
        let src = out.join("src");
        let write = |root: &Path, files: Vec<OutFile>| -> Vec<PathBuf> {
            let mut written = Vec::new();
            for file in files {
                let path = root.join(&file.path);
                fs::create_dir_all(path.parent().unwrap()).unwrap();
                fs::write(&path, &file.text).unwrap();
                written.push((path, file.path));
            }
            (written.into_iter())
                .filter(|(_, p)| p.ends_with(".cpp"))
                .map(|(path, _)| path)
                .collect()
        };
        let (connected, cases): (Vec<Case>, Vec<Case>) =
            cases().into_iter().partition(connected_alone);
        let std = translate(&kit::std_program(), &CPP).unwrap_or_else(|e| panic!("std: {e}"));
        let std_sources: Vec<PathBuf> = (write(&src, std).into_iter())
            .filter(|s| !s.ends_with("main.cpp"))
            .collect();
        let mut plain = std_sources.clone();
        let mut tested = std_sources;
        // Every `main.cpp` is the same few lines, which one stands for;
        // and each defines `main`, as each `test.cpp` does, so they're
        // compiled alone, not in bulk.
        let mut main = None;
        let mut test_mains = Vec::new();
        for case in &cases {
            let sources = write(&src, generate(case));
            let main_cpp = |s: &PathBuf| s.ends_with("main.cpp");
            if sources.iter().any(|s| s.ends_with("test.cpp")) {
                let (test, rest): (Vec<PathBuf>, Vec<PathBuf>) = (sources.iter())
                    .filter(|&s| !main_cpp(s))
                    .cloned()
                    .partition(|s| s.ends_with("test.cpp"));
                tested.extend(rest);
                test_mains.extend(test);
            }
            // Every library's modules, those with tests too, as a user's
            // build without `TEMPER_TESTS` has them (what only tests call
            // is in their `#ifdef`); a `main` of one that runs as a
            // program, as in [`runs`].
            if case.tests.is_none() {
                main = main.or_else(|| sources.iter().find(|s| main_cpp(s)).cloned());
            }
            let module = |s: &PathBuf| !main_cpp(s) && !s.ends_with("test.cpp");
            plain.extend(sources.into_iter().filter(module));
        }
        // Each library with host code, its generated files alone, beside
        // the shared libraries it imports.
        let connected: Vec<(PathBuf, Vec<PathBuf>)> = (connected.iter())
            .map(|case| {
                let root = out.join("connected").join(&case.key);
                let host = |s: &PathBuf| {
                    let rest = s
                        .strip_prefix(root.join("src").join(&case.library))
                        .unwrap();
                    (case.host_files.iter()).any(|(p, _)| Path::new(p) == rest)
                };
                imported(case, &root.join("src"));
                let sources = write(&root.join("src"), generate(case));
                let sources = sources.into_iter().filter(|s| !host(s)).collect();
                (root, sources)
            })
            .collect();
        // The newest GCC, the last named, at `-O3` too.
        let newest = compilers.iter().rposition(|(_, v)| !v.contains("clang"));
        for (i, (cxx, version)) in compilers.iter().enumerate() {
            let clang = version.contains("clang");
            let warnings = if clang { CLANG_STRICT } else { STRICT };
            let bin = out.join(Path::new(cxx).file_name().unwrap());
            let mains = [main.clone().unwrap()];
            let mut modes = vec![
                (&STRICT_O2, &plain, &mains[..]),
                (&STRICT_O2_TESTS, &tested, &test_mains[..]),
            ];
            if Some(i) == newest {
                modes.push((&STRICT_O3, &plain, &mains[..]));
                modes.push((&STRICT_O3_TESTS, &tested, &test_mains[..]));
            }
            for (mode, sources, mains) in modes {
                let pch = runtime_pch_with(cxx, version, mode, warnings, None);
                let bin = bin.join(mode.name);
                compile_bulk_with(cxx, warnings, mode, &pch, &src, &bin, sources);
                compile_with(cxx, warnings, mode, &pch, &src, &bin.join("main"), mains);
            }
            let pch = runtime_pch_with(cxx, version, &STRICT_O2, warnings, None);
            for (root, sources) in &connected {
                let bin = root.join(Path::new(cxx).file_name().unwrap());
                compile_with(
                    cxx,
                    warnings,
                    &STRICT_O2,
                    &pch,
                    &root.join("src"),
                    &bin,
                    sources,
                );
            }
        }
    });
}

/// A file's lines, each with whether it's inside `#ifdef TEMPER_TESTS`.
fn under_tests(text: &str) -> Vec<(bool, &str)> {
    let mut depth = 0;
    let mut tests = None;
    let mut found = Vec::new();
    for line in text.lines() {
        if line.starts_with("#if") {
            depth += 1;
            if line == "#ifdef TEMPER_TESTS" && tests.is_none() {
                tests = Some(depth);
            }
        } else if line.starts_with("#endif") {
            if tests == Some(depth) {
                tests = None;
            }
            depth -= 1;
        }
        found.push((tests.is_some(), line));
    }
    found
}

/// `@keepTest` keeps a function that no Temper code calls for tests' host
/// code, as Kotlin's `ReachabilityTracer` marks it test-reachable: only
/// where `TEMPER_TESTS` is defined, not `static`, and declared in the
/// header there, as an exported function is for users; the private
/// function only it calls is test-only too. `@keep` on a class keeps it
/// as every class is kept, where host code may read it.
#[test]
fn kept_for_tests() {
    kit::with_stack(|| {
        let case = (cases().into_iter())
            .find(|c| c.key == "testing-asserts")
            .unwrap();
        let files = generate(&case);
        let file = |name: &str| {
            let file = files.iter().find(|f| f.path.ends_with(name));
            &file.unwrap_or_else(|| panic!("no {name}")).text
        };
        let (header, source) = (file("/init.hpp"), file("/init.cpp"));
        let lines = |text, needle: &str| -> Vec<bool> {
            (under_tests(text).into_iter())
                .filter(|(_, line)| line.contains(needle))
                .map(|(tests, _)| tests)
                .collect()
        };
        // Declared in the header, under `TEMPER_TESTS`.
        assert_eq!(lines(header, "int32_t keptForTests("), [true], "{header}");
        // Defined, not `static`, under `TEMPER_TESTS`; and its callee
        // too, `static` as private functions are.
        let defined = lines(source, "int32_t keptForTests(");
        assert!(
            !defined.is_empty() && defined.iter().all(|&t| t),
            "{source}"
        );
        assert!(!source.contains("static int32_t keptForTests("), "{source}");
        let callee = lines(source, "static int32_t sumOf(");
        assert!(!callee.is_empty() && callee.iter().all(|&t| t), "{source}");
        // The kept class, outside `TEMPER_TESTS`.
        assert_eq!(lines(header, "struct KeptForHost :"), [false], "{header}");
    });
}

/// The shared `reach` program's test parts, in its header and `.cpp`,
/// only where `TEMPER_TESTS` is defined, and what nothing reaches
/// nowhere, as tmpl's `reach::partition` splits the program; `runs` and
/// `strict` build it strictly with and without `TEMPER_TESTS`, and run
/// its test.
#[test]
fn test_parts_apart() {
    kit::with_stack(|| {
        let case = (cases().into_iter()).find(|c| c.key == "reach").unwrap();
        let files = generate(&case);
        let modules = (files.iter()).filter(|f| {
            (f.path.ends_with(".hpp") || f.path.ends_with(".cpp"))
                && !f.path.ends_with("/main.cpp")
                && !f.path.ends_with("/test.cpp")
        });
        let lines = modules.flat_map(|file| {
            (under_tests(&file.text).into_iter())
                .map(|(tests, line)| (file.path.as_str(), tests, line))
        });
        kit::check_test_parts_apart(lines, &kit::REACH_TESTS_ONLY, &kit::REACH_UNREACHED);
    });
}

/// Whether a case has host code and builds alone ([`runs`]): all but
/// those that run as tests.
fn connected_alone(case: &Case) -> bool {
    !case.host_files.is_empty() && case.tests.is_none()
}

/// Host code that a connected function needs, missing: `NotYet`, naming
/// the file, where Kotlin's fails in `g++`.
#[test]
fn missing_host_code() {
    kit::with_stack(|| {
        let mut case = (cases().into_iter())
            .find(|c| c.key == "functions-connected")
            .unwrap();
        case.host_files.retain(|(path, _)| path != "_connected.hpp");
        let err = translate(&kit::program_for(&case, &CPP.rules), &CPP).unwrap_err();
        assert!(err.what.contains("_connected.hpp"), "{err}");
    });
}

/// `co_await.cpp`, a C++ coroutine awaiting Temper promises, built with
/// `-std=c++20`, strictly and under the sanitizers, logs as they settle,
/// then loops over a generator with a range-for, and steps one again
/// after a failed step, which is done; then `tests/host/interop.cpp`
/// does the same with the `async-turns` program's generated library.
/// Skipped, with a message, where `g++` has no coroutines.
#[test]
fn co_await_interop() {
    let Some((gxx, _)) = find_gxx() else {
        kit::missing("no g++ (on PATH, or named by CXX)");
        return;
    };
    let out = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("be-cpp-co-await");
    fs::create_dir_all(&out).unwrap();
    let probe = out.join("probe.cpp");
    fs::write(
        &probe,
        "#include <coroutine>\n#ifndef __cpp_impl_coroutine\n#error no coroutines\n#endif\n",
    )
    .unwrap();
    let probed = Command::new(&gxx)
        .args(["-std=c++20", "-fsyntax-only"])
        .arg(&probe)
        .output()
        .unwrap();
    if !probed.status.success() {
        eprintln!("skipped: {gxx} has no C++20 coroutines");
        return;
    }
    let source = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/co_await.cpp");
    let exe = out.join("co_await");
    let mut command = Command::new(&gxx);
    command
        .args(STRICT)
        .arg("-std=c++20")
        .args(ASAN.flags())
        .arg("-isystem")
        .arg(runtime_dir())
        .arg(&source)
        .arg("-o")
        .arg(&exe);
    check("g++ (c++20), co_await.cpp", command);
    let mut failures = Vec::new();
    let expected: Vec<String> = [
        "got ready",
        "waiting",
        // An await's own `BrokenPromise`, caused by `breakpromise`'s.
        "broken promise",
        "caused by: broken promise",
        "done",
        "for 1",
        "for 2",
        "for 3",
        "failed step",
        "then done 1",
    ]
    .map(String::from)
    .into();
    run(
        &mut failures,
        "co_await (asan, ubsan)",
        &exe,
        &[],
        &expected,
    );
    // `tests/host/interop.cpp`, the same against generated code: the
    // `async-turns` program's library, its `init.cpp` built as C++20 too.
    kit::with_stack(move || {
        let case = cases()
            .into_iter()
            .find(|c| c.key == "async-turns")
            .unwrap();
        let src = out.join("src");
        let mut sources = Vec::new();
        for file in generate(&case) {
            let path = src.join(&file.path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, &file.text).unwrap();
            if file.path.ends_with(".cpp") && !file.path.ends_with("/main.cpp") {
                sources.push(path);
            }
        }
        sources.push(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/host/interop.cpp"));
        let exe = out.join("interop");
        let mut command = Command::new(&gxx);
        command
            .args(STRICT)
            .arg("-std=c++20")
            .args(ASAN.flags())
            .arg("-isystem")
            .arg(runtime_dir())
            .arg("-I")
            .arg(&src)
            .args(&sources)
            .arg("-o")
            .arg(&exe);
        check("g++ (c++20), host/interop.cpp", command);
        let expected: Vec<String> = (case.expected.iter().cloned())
            .chain(
                [
                    "co_await 2",
                    "range-for 0,1,2",
                    "passing 2",
                    "plain 7 6",
                    "failed step",
                    "then done 1",
                    "fibonacci 0,1,1,2,3,5,8,13",
                    "collatz 7,22,11,34,17,52,26,13,40,20,10,5,16,8,4,2,1",
                    "halve 4 caught",
                ]
                .map(String::from),
            )
            .collect();
        run(
            &mut failures,
            "host interop (asan, ubsan)",
            &exe,
            &[],
            &expected,
        );
        kit::assert_none(&failures);
    });
}

/// A static's accessor and an instance method of its name don't clash:
/// the method takes another name (`unit2()`), as the naming pass gives
/// it, so the class compiles. The frontend rejects such a class
/// (`StaticAndInstanceMember`), but the build goes on past that.
#[test]
fn static_accessor_and_method_of_its_name() {
    kit::with_stack(|| {
        let text = "    export class Rect {\n      public static unit = 1;\n      \
                    public unit(): Int { 2 }\n    }\n"
            .to_string();
        let case = Case {
            allowed_errors: vec!["StaticAndInstanceMember".into()],
            ..Case::inline("clash", "clash.temper.md", text, Vec::new())
        };
        let files = generate(&case);
        let header = (files.iter())
            .find(|f| f.path.ends_with("init.hpp"))
            .map(|f| f.text.as_str())
            .unwrap_or_default();
        assert!(
            header.contains("static int32_t const & unit();"),
            "{header}"
        );
        assert!(header.contains("int32_t unit2() const;"), "{header}");
    });
}

/// `tests/host/statics.cpp`, host code against the `classes` program's
/// headers, checks that a class's static storage, `temper_statics`, is
/// private, so host code reads static fields only through their
/// accessors (`Rect::unit()`) and can't reassign them.
#[test]
fn statics_private() {
    let Some((gxx, _)) = find_gxx() else {
        kit::missing("no g++ (on PATH, or named by CXX)");
        return;
    };
    kit::with_stack(move || {
        let case = cases().into_iter().find(|c| c.key == "classes").unwrap();
        let out = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("be-cpp-statics");
        let src = out.join("src");
        for file in generate(&case) {
            let path = src.join(&file.path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, &file.text).unwrap();
        }
        let mut command = Command::new(&gxx);
        command
            .args(STRICT)
            .arg("-fsyntax-only")
            .arg("-isystem")
            .arg(runtime_dir())
            .arg("-I")
            .arg(&src)
            .arg(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/host/statics.cpp"));
        check("g++, host/statics.cpp", command);
    });
}

/// `tests/host/list_builder.cpp`: the runtime's `addAll` and `splice`
/// of a list into itself, under libstdc++'s debug mode
/// (`-D_GLIBCXX_DEBUG`), which aborts on an insert from the vector's own
/// range, as the standard leaves that undefined.
#[test]
fn list_builder_self() {
    let Some((gxx, _)) = find_gxx() else {
        kit::missing("no g++ (on PATH, or named by CXX)");
        return;
    };
    let out = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("be-cpp-list-builder");
    fs::create_dir_all(&out).unwrap();
    let exe = out.join("list_builder");
    let mut command = Command::new(&gxx);
    command
        .args(STRICT)
        .args(["-O1", "-D_GLIBCXX_DEBUG"])
        .arg("-isystem")
        .arg(runtime_dir())
        .arg(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/host/list_builder.cpp"))
        .arg("-o")
        .arg(&exe);
    check("g++, host/list_builder.cpp", command);
    let mut failures = Vec::new();
    // [1, 2], then [1, 2, 1, 2], then [1, 1, 2, 1, 2, 2, 1, 2], then
    // its items 1 and 2 replaced by the whole list as it was.
    let expected = vec!["1 1 1 2 1 2 2 1 2 1 2 2 1 2 ".to_string()];
    run(&mut failures, "list builder (debug)", &exe, &[], &expected);
    kit::assert_none(&failures);
}

/// `tests/host/walks.cpp`: the runtime's map walks given a builder whose
/// callback adds keys, and its string walk given a variable that the
/// callback reassigns, which Temper code can't do but host code can,
/// under AddressSanitizer and UndefinedBehaviorSanitizer.
#[test]
fn host_walks() {
    let Some((gxx, _)) = find_gxx() else {
        kit::missing("no g++ (on PATH, or named by CXX)");
        return;
    };
    let out = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("be-cpp-walks");
    fs::create_dir_all(&out).unwrap();
    let exe = out.join("walks");
    let mut command = Command::new(&gxx);
    command
        .args(STRICT)
        .args(ASAN.flags())
        .arg("-isystem")
        .arg(runtime_dir())
        .arg(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/host/walks.cpp"))
        .arg("-o")
        .arg(&exe);
    check("g++, host/walks.cpp", command);
    let mut failures = Vec::new();
    // Keys 0 to 39 walked as added, their values' sum and the keys'
    // lengths', then 80 keys; and all 100 of the string's code points.
    let expected = vec!["map 1290 80 80".to_string(), "string 100 bb".to_string()];
    run(
        &mut failures,
        "host walks (asan, ubsan)",
        &exe,
        &[],
        &expected,
    );
    kit::assert_none(&failures);
}

/// `tests/host/nullable_value.cpp`: the runtime's `value_of` of a
/// temporary `Nullable`, kept by reference past its statement, under
/// AddressSanitizer, which reports a reference into the temporary; and of
/// a variable, read in place.
#[test]
fn nullable_value_of_temporary() {
    let Some((gxx, _)) = find_gxx() else {
        kit::missing("no g++ (on PATH, or named by CXX)");
        return;
    };
    let out = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("be-cpp-nullable-value");
    fs::create_dir_all(&out).unwrap();
    let exe = out.join("nullable_value");
    let mut command = Command::new(&gxx);
    command
        .args(STRICT)
        .args([
            "-O1",
            "-fsanitize=address,undefined",
            "-fno-sanitize-recover=all",
        ])
        .arg("-isystem")
        .arg(runtime_dir())
        .arg(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/host/nullable_value.cpp"))
        .arg("-o")
        .arg(&exe);
    check("g++, host/nullable_value.cpp", command);
    let mut failures = Vec::new();
    let expected = vec!["40 40 40 1".to_string()];
    run(&mut failures, "nullable value", &exe, &[], &expected);
    kit::assert_none(&failures);
}

/// `tests/host/net.cpp` plugs a client of its own into std `net` from
/// host code, answering as the test server does from threads of its own,
/// then runs the `netresponse` tests' generated libraries, with std's
/// `net`, which log what the tests expect, under AddressSanitizer and
/// UndefinedBehaviorSanitizer, then ThreadSanitizer, which checks the
/// handoff from the client's threads to Temper's.
#[test]
fn net_client_from_host() {
    let Some((gxx, _)) = find_gxx() else {
        kit::missing("no g++ (on PATH, or named by CXX)");
        return;
    };
    kit::with_stack(move || {
        let out = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("be-cpp-net");
        let _ = fs::remove_dir_all(&out);
        let src = out.join("src");
        let mut sources = Vec::new();
        let mut write = |files: Vec<OutFile>| {
            for file in files {
                let path = src.join(&file.path);
                fs::create_dir_all(path.parent().unwrap()).unwrap();
                fs::write(&path, &file.text).unwrap();
                // Of std, only `net`, which the tests import.
                let wanted = !file.path.starts_with("std/") || file.path == "std/net.cpp";
                if file.path.ends_with(".cpp") && !file.path.ends_with("/main.cpp") && wanted {
                    sources.push(path);
                }
            }
        };
        let cases: Vec<Case> = (kit::functional_cases("cpp", &kit::NET).into_iter())
            .filter(|c| kit::NET.iter().any(|t| c.key == t.replace('/', "-")))
            .collect();
        assert_eq!(cases.len(), 2);
        for case in &cases {
            write(generate(case));
        }
        write(translate(&kit::std_program(), &CPP).unwrap_or_else(|e| panic!("std: {e}")));
        sources.push(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/host/net.cpp"));
        let expected: Vec<String> = (cases.iter())
            .flat_map(|c| c.expected.iter().cloned())
            .chain(["requests 3".to_string()])
            .collect();
        let mut failures = Vec::new();
        for mode in [&ASAN, &TSAN] {
            let exe = out.join(format!("net-{}", mode.name));
            let mut command = Command::new(&gxx);
            command
                .args(STRICT)
                .args(mode.flags())
                .arg("-isystem")
                .arg(runtime_dir())
                .arg("-I")
                .arg(&src)
                .args(&sources)
                .arg("-o")
                .arg(&exe);
            if curl() {
                command.arg("-lcurl");
            }
            check(&format!("g++ ({}), host/net.cpp", mode.name), command);
            let name = format!("host net client ({})", mode.name);
            run(&mut failures, &name, &exe, &[], &expected);
        }
        kit::assert_none(&failures);
    });
}

/// The lines `tests/expected.cpp` prints, the same as with `std::expected`
/// (checked against it while the runtime still used it from C++23).
const EXPECTED_LINES: &[&str] = &[
    "value 1 1 1 1",
    "error 0 z 7",
    "value() threw for z",
    "wider 0 missing (key: q) 1",
    "arrow 2 hi",
    "void 1 0 check",
    "void assigned 0",
    "void value() threw for check",
    "live 2",
    "assigned an error 1 0",
    "assigned a value 2 1",
    "moved 1 1",
    "self 1",
    "all gone 0",
    "what missing (key: first)",
    "cause 1 missing (key: first)",
    "report missing (key: third)",
    "caused by: missing (key: second)",
    "caused by: missing (key: first)",
    "uncaught missing (key: third)",
    "caused by: missing (key: second)",
    "caused by: missing (key: first) 1",
    "cast 1",
    "try 62 3+1+2 6 16 13",
    "try failed 0 2",
    "try sort 00 0",
    "try map 1 50 22",
    "never 4",
];

/// The standards [`expected_shim`] and [`errors_interop`] build with:
/// C++14, and the newest that `cxx` has, if later, where `Expected` must
/// still be the runtime's own.
fn expected_standards(cxx: &str, out: &Path) -> Vec<&'static str> {
    let mut standards = vec!["c++14"];
    let newest = newest_standard(cxx, out);
    if newest != "c++14" {
        standards.push(newest);
    }
    standards
}

/// The newest of C++23, C++20, and C++17 that `cxx` takes, for host
/// code built at a later standard than the C++14 a library builds as.
fn newest_standard(cxx: &str, out: &Path) -> &'static str {
    let probe = out.join("standard-probe.cpp");
    fs::write(&probe, "int main() { return 0; }\n").unwrap();
    ["c++23", "c++20", "c++17"]
        .into_iter()
        .find(|std| {
            let mut command = Command::new(cxx);
            command
                .arg(format!("-std={std}"))
                .arg("-fsyntax-only")
                .arg(&probe);
            command.output().is_ok_and(|o| o.status.success())
        })
        .unwrap_or("c++14")
}

/// Whether `cxx` at `std` has `std::expected` (`__cpp_lib_expected`),
/// for the runtime's conversions to it, which exist only there.
fn has_std_expected(cxx: &str, std: &str, out: &Path) -> bool {
    let probe = out.join("std-expected-probe.cpp");
    let text = "#include <version>\n#ifndef __cpp_lib_expected\n#error\n#endif\n";
    fs::write(&probe, text).unwrap();
    let mut command = Command::new(cxx);
    command
        .arg(format!("-std={std}"))
        .arg("-fsyntax-only")
        .arg(&probe);
    command.output().is_ok_and(|o| o.status.success())
}

/// `tests/expected.cpp`, the runtime's `Expected` and `Failure` on their
/// own: strictly and under the sanitizers, at each of
/// [`expected_standards`], each printing [`EXPECTED_LINES`], so
/// `Expected` behaves as `std::expected` does for what it has.
#[test]
fn expected_shim() {
    let Some((gxx, _)) = find_gxx() else {
        kit::missing("no g++ (on PATH, or named by CXX)");
        return;
    };
    let out = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("be-cpp-expected");
    let _ = fs::remove_dir_all(&out);
    fs::create_dir_all(&out).unwrap();
    let source = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/expected.cpp");
    let expected: Vec<String> = EXPECTED_LINES.iter().map(|l| l.to_string()).collect();
    let mut failures = Vec::new();
    for name in expected_standards(&gxx, &out) {
        let exe = out.join(name);
        let mut command = Command::new(&gxx);
        command
            .args(STRICT)
            .arg(format!("-std={name}"))
            .args(ASAN.flags())
            .arg("-isystem")
            .arg(runtime_dir())
            .arg(&source)
            .arg("-o")
            .arg(&exe);
        check(&format!("g++ ({name}), expected.cpp"), command);
        run(
            &mut failures,
            &format!("expected ({name})"),
            &exe,
            &[],
            &expected,
        );
    }
    // And by clang++, strictly as it names the warnings, unsanitized.
    if let Some(clang) = find_clang() {
        for name in expected_standards(&clang, &out) {
            let exe = out.join(format!("clang-{name}"));
            let mut command = Command::new(&clang);
            command
                .args(CLANG_STRICT)
                .arg(format!("-std={name}"))
                .arg("-O1")
                .arg("-isystem")
                .arg(runtime_dir())
                .arg(&source)
                .arg("-o")
                .arg(&exe);
            check(&format!("clang++ ({name}), expected.cpp"), command);
            let label = format!("expected (clang++, {name})");
            run(&mut failures, &label, &exe, &[], &expected);
        }
    }
    kit::assert_none(&failures);
    let _ = fs::remove_dir_all(&out);
}

/// `tests/expected_mixed/`: a library built as C++14, as its generated
/// CMakeLists.txt builds it, linked with host code built at the newest
/// standard `g++` has. Return types aren't part of a function's mangled
/// name, so if the two saw different `Expected`s, the build would link
/// and then misread results; here they must agree, in values and in the
/// type's run-time name; and linked with `-flto`, so g++'s `-Wodr` checks
/// the two saw `Expected` defined the same, token for token.
#[test]
fn expected_mixed() {
    let Some((gxx, _)) = find_gxx() else {
        kit::missing("no g++ (on PATH, or named by CXX)");
        return;
    };
    let out = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("be-cpp-expected-mixed");
    let _ = fs::remove_dir_all(&out);
    fs::create_dir_all(&out).unwrap();
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/expected_mixed");
    let object = out.join("library.o");
    let mut command = Command::new(&gxx);
    command
        .args(STRICT)
        .args(ASAN.flags())
        .arg("-isystem")
        .arg(runtime_dir())
        .arg("-c")
        .arg(dir.join("library.cpp"))
        .arg("-o")
        .arg(&object);
    check("g++ (c++14), expected_mixed/library.cpp", command);
    let host_std = newest_standard(&gxx, &out);
    let exe = out.join("mixed");
    let mut command = Command::new(&gxx);
    command
        .args(STRICT)
        .arg(format!("-std={host_std}"))
        .args(ASAN.flags())
        .arg("-isystem")
        .arg(runtime_dir())
        .arg(dir.join("host.cpp"))
        .arg(&object)
        .arg("-o")
        .arg(&exe);
    check(
        &format!("g++ ({host_std}), expected_mixed/host.cpp"),
        command,
    );
    let expected = mixed_lines(&gxx, host_std, &out, true);
    let mut failures = Vec::new();
    let label = format!("expected mixed (c++14 library, {host_std} host)");
    run(&mut failures, &label, &exe, &[], &expected);
    // Linked again with link-time optimization, whose `-Wodr` compares
    // each class's definitions across the two standards: an `#if` in
    // `Expected` that changed its members or layout would fail here.
    let object = out.join("library-lto.o");
    let mut command = Command::new(&gxx);
    command
        .args(STRICT)
        .arg("-flto")
        .arg("-isystem")
        .arg(runtime_dir())
        .arg("-c")
        .arg(dir.join("library.cpp"))
        .arg("-o")
        .arg(&object);
    check("g++ (c++14, -flto), expected_mixed/library.cpp", command);
    let exe = out.join("mixed-lto");
    let mut command = Command::new(&gxx);
    command
        .args(STRICT)
        .arg(format!("-std={host_std}"))
        .args(["-flto", "-Wodr"])
        .arg("-isystem")
        .arg(runtime_dir())
        .arg(dir.join("host.cpp"))
        .arg(&object)
        .arg("-o")
        .arg(&exe);
    let built = check(
        &format!("g++ ({host_std}, -flto -Wodr), expected_mixed/host.cpp"),
        command,
    );
    let warned = String::from_utf8_lossy(&built.stderr);
    assert!(!warned.contains("-Wodr"), "{warned}");
    let label = format!("{label}, -flto");
    run(&mut failures, &label, &exe, &[], &expected);
    // And both halves by clang++, strictly as it names the warnings,
    // unsanitized, so its overload resolution sees the conversions too.
    if let Some(clang) = find_clang() {
        let object = out.join("library-clang.o");
        let mut command = Command::new(&clang);
        command
            .args(CLANG_STRICT)
            .arg("-O1")
            .arg("-isystem")
            .arg(runtime_dir())
            .arg("-c")
            .arg(dir.join("library.cpp"))
            .arg("-o")
            .arg(&object);
        check("clang++ (c++14), expected_mixed/library.cpp", command);
        let host_std = newest_standard(&clang, &out);
        let exe = out.join("mixed-clang");
        let mut command = Command::new(&clang);
        command
            .args(CLANG_STRICT)
            .arg(format!("-std={host_std}"))
            .arg("-O1")
            .arg("-isystem")
            .arg(runtime_dir())
            .arg(dir.join("host.cpp"))
            .arg(&object)
            .arg("-o")
            .arg(&exe);
        check(
            &format!("clang++ ({host_std}), expected_mixed/host.cpp"),
            command,
        );
        let expected = mixed_lines(&clang, host_std, &out, false);
        let label = format!("expected mixed (clang++, c++14 library, {host_std} host)");
        run(&mut failures, &label, &exe, &[], &expected);
    }
    kit::assert_none(&failures);
    let _ = fs::remove_dir_all(&out);
}

/// What [`expected_mixed`]'s host prints, built by `cxx` at `host_std`:
/// its conversions to `std::expected` and back only where it has one.
/// With `require`, for a compiler known to have it at C++23 (g++), one
/// missing there is [`kit::missing`]; else it's skipped, as for clang++
/// before 19 with libstdc++, whose `<expected>` needs C++20's concepts
/// in full (`__cpp_concepts >= 202002L`), which clang claims from 19 on.
fn mixed_lines(cxx: &str, host_std: &str, out: &Path, require: bool) -> Vec<String> {
    let mut expected: Vec<String> = [
        "half 4",
        "positive 1 3 0 -4",
        "named named unnamed",
        "same type 1",
        "shaped 3 -4",
    ]
    .map(String::from)
    .into();
    if has_std_expected(cxx, host_std, out) {
        expected.extend(
            [
                "to_std 3 -4 -4",
                "from_std -4 8 -4",
                "copied unnamed 2",
                "moved unnamed 1 2",
                "moved back unnamed 1 2",
                "moved value 5 1 1 1",
                "void 1 7 1 7",
                "never 4 4 1 1",
                "own 3 -1 -1",
                "to -5 -2 3 6 7 -8",
                "back -5 9 -2 -5",
                "bool 10 10 10 10",
                "member copied unnamed 2",
                "member moved unnamed 1 2",
                "member moved back unnamed 1 3",
                "member moved value 5 1 1 2",
                "member void 1 7 1 7",
                "member never 4 4 4 text 1 1",
            ]
            .map(String::from),
        );
    } else if require && host_std == "c++23" {
        kit::missing(&format!(
            "std::expected at c++23 in {cxx}, for conversions to it"
        ));
    } else {
        eprintln!("skipped: conversions to std::expected (none at {host_std} in {cxx})");
    }
    expected
}

/// `tests/stack_trace.cpp`: the runtime's traces of stacks as each
/// platform's unwinder names their frames keep only the program's code,
/// above `main` and the harness's lambda, whatever the C runtime or the
/// system has below them.
#[test]
fn stack_trace_frames() {
    let Some((gxx, _)) = find_gxx() else {
        kit::missing("no g++ (on PATH, or named by CXX)");
        return;
    };
    let out = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("be-cpp-stack-trace");
    let _ = fs::remove_dir_all(&out);
    fs::create_dir_all(&out).unwrap();
    let exe = out.join("stack-trace");
    let mut command = Command::new(&gxx);
    command
        .args(STRICT)
        .arg("-isystem")
        .arg(runtime_dir())
        .arg(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/stack_trace.cpp"))
        .arg("-o")
        .arg(&exe);
    check("g++, stack_trace.cpp", command);
    let expected = [
        "glibc:",
        "  at b::global_init_init()::{lambda()#1}::operator()() const (b-main+0x20)",
        "  at b::global_init_init() (b-main+0x30)",
        "macOS:",
        "  at b::global_init_init()::$_0::operator()() const (b-main+0xd9f7)",
        "  at b::global_init_init() (b-main+0xa6cf)",
        "test:",
        "  at a::boom() (a_test+0x10)",
        "  at a::panics() (a_test+0x20)",
        "MSVC:",
        "  at a_test!a::boom+0x15 (C:\\a\\a.temper.md:4)",
        "  at a_test!a::panics+0x42 (C:\\a\\a.temper.md:9)",
        "thread:",
        "  at a::work() (a-main+0x10)",
    ]
    .map(String::from);
    let mut failures = Vec::new();
    run(&mut failures, "stack traces", &exe, &[], &expected);
    kit::assert_none(&failures);
    let _ = fs::remove_dir_all(&out);
}

/// `tests/host/errors.cpp`, host code using the testkit's
/// `errors-interop` program's declared errors, built with its generated
/// library, all strictly, under the sanitizers, at each of
/// [`expected_standards`]: it logs what the library's top level does,
/// then a line per check.
#[test]
fn errors_interop() {
    let Some((gxx, _)) = find_gxx() else {
        kit::missing("no g++ (on PATH, or named by CXX)");
        return;
    };
    kit::with_stack(move || {
        let out = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("be-cpp-failures");
        let _ = fs::remove_dir_all(&out);
        let case = (cases().into_iter())
            .find(|c| c.key == "errors-interop")
            .unwrap();
        let src = out.join("src");
        let mut sources = Vec::new();
        for file in generate(&case) {
            let path = src.join(&file.path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, &file.text).unwrap();
            if file.path.ends_with(".cpp") && !file.path.ends_with("/main.cpp") {
                sources.push(path);
            }
        }
        sources.push(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/host/errors.cpp"));
        let expected: Vec<String> = (case.expected.iter().cloned())
            .chain(
                [
                    "NotFound z: not found (key: z)",
                    "found 1 -1",
                    "base NotFound y",
                    "base BadSign ?",
                    "both 0",
                    "sign BadSign x: bad sign (text: x)",
                    "BadSign message bad sign (text: x), toString BadSign(x)",
                    "sign EmptyText: no text",
                    "EmptyText message no text, toString EmptyText()",
                    "LookupFailed lookup failed (name: port), caused by not found (key: port), \
                     a NotFound cause 1, what lookup failed (name: port)",
                    "made before lookup failed (name: early)",
                    "thrown again lookup failed (name: first), caused by not found (key: first)",
                    "panic passes panic",
                    "known subtype bad sign",
                    "unknown subtype panics panic",
                ]
                .map(String::from),
            )
            .collect();
        let mut failures = Vec::new();
        for name in expected_standards(&gxx, &out) {
            let exe = out.join(name);
            let mut command = Command::new(&gxx);
            command
                .args(STRICT)
                .arg(format!("-std={name}"))
                .args(ASAN.flags())
                .arg("-isystem")
                .arg(runtime_dir())
                .arg("-I")
                .arg(&src)
                .args(&sources)
                .arg("-o")
                .arg(&exe);
            check(&format!("g++ ({name}), host/errors.cpp"), command);
            let label = format!("errors interop ({name}, asan, ubsan)");
            run(&mut failures, &label, &exe, &[], &expected);
        }
        kit::assert_none(&failures);
        let _ = fs::remove_dir_all(&out);
    });
}

/// Translating a template's chain of `String.cat`s takes work linear in
/// its parts, counted, not timed: passes that looked over each operand's
/// whole subtree at every level of the chain made it quadratic.
#[test]
fn template_work_is_linear() {
    kit::with_stack(|| {
        let growth = kit::template_work_growth(
            |case| kit::program_for(case, &CPP.rules),
            |program| drop(translate(program, &CPP).unwrap()),
        );
        assert!(growth < 3.0, "work grew {growth:.2} times per doubling");
    });
}

/// `kit::split_shape`'s program at [`shape_variant`]'s low limits,
/// matching its golden, `split-shape.cpp`, on every push, as `runs` runs
/// it; long strings' pieces are `tree`'s unit tests'. `huge_splits` and
/// `runs` take the huge program at the real limits, nightly
/// (`TEMPER_HUGE`).
#[test]
fn split_shape() {
    kit::with_stack(|| {
        let files = generate(&kit::split_shape());
        let source = files.iter().find(|f| f.path.ends_with(".cpp")).unwrap();
        for part in ["core::List::make_parts<", "[&]() -> void {"] {
            assert!(source.text.contains(part), "{part}");
        }
        let mut goldens = Goldens::new(env!("CARGO_MANIFEST_DIR"));
        goldens.check("split-shape.cpp", &source.text);
        goldens.finish();
    });
}

/// The huge program (`kit::huge`) in parts: its list literals' items in
/// lambdas (`tree::Limits::list_part`), its long string in pieces under
/// MSVC's limits, and its top level's long run of statements in groups
/// (`tree::group_runs`), so g++ takes seconds, not minutes, and MSVC
/// takes it at all; `runs` runs it. Nightly (`TEMPER_HUGE`).
#[test]
fn huge_splits() {
    kit::with_stack(|| {
        if !kit::huge_on() {
            eprintln!("skipped: the huge program, nightly (TEMPER_HUGE)");
            return;
        }
        let files = generate(&kit::huge());
        let text: String = files.iter().map(|f| f.text.as_str()).collect();
        for part in [
            "core::List::make_parts<",
            "[&]() -> void {",
            ".append(\"",
            "\" \"",
        ] {
            assert!(text.contains(part), "{part}");
        }
        // No literal longer than MSVC's 16,380 bytes, even as written.
        let (mut longest, mut at, mut quoted, mut escaped) = (0, 0, false, false);
        for (i, c) in text.char_indices() {
            match c {
                _ if escaped => escaped = false,
                '\\' if quoted => escaped = true,
                '"' if quoted => {
                    longest = longest.max(i - at);
                    quoted = false;
                }
                '"' => (at, quoted) = (i + 1, true),
                _ => {}
            }
        }
        assert!(longest <= 16_380, "a literal of {longest} bytes");
    });
}
