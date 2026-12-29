//! Tests of the translation into tmpl ([`temper_frontend::to_tmpl`]) on
//! Kotlin Temper's functional tests, in `temper-funtests`'s `cases/`.
//!
//! - `subset_a_goldens`: each test that subset A covers, and those with
//!   classes, nullable types, generics, function values, parameters'
//!   defaults, core's other types, and std's classes' members that
//!   subset B's steps cover,
//!   translates, the validator finds no problems, the text round trips
//!   (with its spans), and its text, viewed without ids or spans
//!   (`temper_tmpl::text::view`), matches the golden in
//!   `tests/to_tmpl/`, named for the test's path
//!   (`algos-fibonacci.tmpl`), with Temper's version as the sentinel
//!   `0.0.0-alpha.0.0` (`temper_tmpl::version::sentinel`;
//!   `std_library`'s `std.tmpl` names it as it is).
//!   To accept new or changed output, run with `UPDATE_SNAPSHOTS=1` and
//!   review the diff.
//! - `every_functional_test_translates_or_says_why`: no functional test
//!   panics the translation or gives tmpl the validator rejects; the rest
//!   say what isn't covered yet. None has errors its `allowedErrors`
//!   don't name, or names it doesn't need ([`unexpected_errors`]), as
//!   translation goes on past them. Each that translates, and std, is
//!   partitioned by reach, validly, so each part keeps what it uses
//!   ([`check_partition`]).
//! - `reach_as_kotlins_*`: Kotlin Temper's own reachability tests, nearly
//!   as written, reached as Kotlin marks them.
//! - `connected_class_without_temper_implementation`: a user's connected
//!   class of bodiless methods, taken from host code everywhere.

use std::{env, fs, path::PathBuf};
use temper_frontend::library::{Level, Library};
use temper_frontend::log::template;
use temper_frontend::project::load_imports;
use temper_frontend::settle::{Settled, settle};
use temper_frontend::sources::Sources;
use temper_frontend::to_tmpl::{NotYet, gaps, to_tmpl};
use temper_syntax::lex::SourceKind;
use temper_tmpl::analysis::copyable_classes;
use temper_tmpl::coroutines::{CoroutineStrategy, lower};
use temper_tmpl::reach::{Reach, partition, reach, reach_for};
use temper_tmpl::version::current_as_sentinel;
use temper_tmpl::{Facts, Node, NodeId, Profile, Program, difference, text, validate};

/// The functional tests subset A covers, by their paths.
const SUBSET_A: [&str; 7] = [
    "algos/fibonacci",
    "algos/hello-world",
    "control-flow/if-return",
    "control-flow/loop-reenterable",
    "names/nonascii",
    "types/int/basics",
    "types/string/is-empty",
];

/// The functional tests with classes and interfaces that translate
/// (subset B's first step), as the backends' testkit lists them.
const CLASSES: [&str; 14] = [
    "algos/hello-from-class-to-top",
    "algos/hello-world-object",
    "classes/call-override-from-subtype",
    "classes/direct-getter",
    "classes/inherited-getter",
    "classes/object-literals/extra-class",
    "classes/private-method",
    "classes/setters",
    "classes/static-properties",
    "classes/static-properties-scope",
    "classes/write-back-through-field",
    "imports/types",
    "interfaces/empty",
    "interfaces/pure-virtual",
];

/// The functional tests of names like core's, and `core` and `builtins`
/// as ordinary names, as the backends' testkit lists them.
const NAMES: [&str; 2] = ["names/core-named", "names/core-shadows"];

/// The functional tests with nullable types, `orelse`, `bubble()`, and
/// `panic()` that translate, as the backends' testkit lists them.
const NULLABLES: [&str; 4] = [
    "control-flow/bubble",
    "semantics/mutually-referencing-types",
    "types/float/basics",
    "types/int/limits",
];

/// The functional tests with generic types and core's lists that
/// translate, as the backends' testkit lists them.
const GENERICS: [&str; 4] = [
    "casts/specific",
    "imports/namespaces",
    "imports/values",
    "types/list/empty",
];

/// The functional tests with function values (literals, references,
/// calls of values, and core's members that take functions) that
/// translate, as the backends' testkit lists them.
const FUNCTIONS: [&str; 7] = [
    "control-flow/for-of-folded",
    "functions/as-values",
    "functions/constructor-callbacks",
    "functions/locals",
    "functions/simple-locals",
    "imports/functions",
    "types/list/sorting",
];

/// The functional tests with parameters' defaults that translate, as the
/// backends' testkit lists them.
const DEFAULTS: [&str; 1] = ["classes/property-order"];

/// The functional tests with core's other types and members (string
/// indices, `StringBuilder`, `Empty`, and more of `String`'s and
/// `Float64`'s members, and list and string indices out of bounds) that
/// translate, as the backends' testkit lists them.
const CORE_TYPES: [&str; 12] = [
    "functions/defaulting",
    "functions/named-args",
    "regression/minimal-repro",
    "types/float/ops",
    "types/list/builder-set-negative",
    "types/list/index-past-end",
    "types/list/reduce-empty",
    "types/list/remove-last-empty",
    "types/string/build",
    "types/string/index-at-end",
    "types/string/indices",
    "types/string/read",
];

/// The functional tests of a library's own connected functions and
/// classes, with host code, that translate, as the backends' testkit
/// lists them.
const CONNECTED: [&str; 2] = ["functions/connected", "types/connected"];

/// The functional tests that divide by a constant that can't fail them,
/// where nothing may bubble, that translate, as the backends' testkit
/// lists them.
const DIVISIONS: [&str; 3] = ["types/int/shifty", "types/list/reduce", "types/map"];

/// The functional tests with jumps out of labeled loops, classes declared
/// in functions, type aliases, explicit type arguments, and `as` casts to
/// a supertype, that translate, as the backends' testkit lists them.
const LOOPS_AND_CLASSES: [&str; 4] = [
    "algos/myers-diff",
    "classes/object-literals",
    "control-flow/loops",
    "interfaces/property-members",
];

/// The functional tests that typing needed more of, that translate, as
/// the backends' testkit lists them.
const TYPING: [&str; 1] = ["semantics/constness"];

/// The functional tests with builtin values as `AnyValue`s and `List.of`,
/// that translate, as the backends' testkit lists them.
const ANY_VALUES: [&str; 2] = ["casts/as-expr", "types/list/operations"];

/// The functional tests with `is` and `as` checks from `AnyValue` among
/// core's values, that translate, as the backends' testkit lists them.
const CORE_CHECKS: [&str; 1] = ["casts/core-classes"];

/// The functional tests of a library with errors, each a tmpl `Error`
/// that fails when run, that translate, as the backends' testkit lists
/// them.
const ERRORS: [&str; 2] = ["semantics/broken", "semantics/type-checked-locals"];

/// The functional tests with types as values, that translate, as the
/// backends' testkit lists them.
const TYPE_VALUES: [&str; 1] = ["classes/angle-call"];

/// The functional tests of std's `net`, that translate, as the backends'
/// testkit lists them.
const NET: [&str; 2] = ["types/netresponse", "types/netresponse-not-found"];

/// The functional tests with generators, `async`, `await`, and `yield`,
/// that translate, as the backends' testkit lists them.
const ASYNC: [&str; 5] = [
    "control-flow/actor-run",
    "control-flow/async",
    "control-flow/async-broken-early",
    "control-flow/async-waiters",
    "control-flow/await-in-loop",
];

/// The functional tests that use std's classes' members and
/// constructors, declared in tmpl as another library's, that translate;
/// the backends run them once std translates as a library of its own.
const STD_MEMBERS: [&str; 9] = [
    "regex/match",
    "regex/zero-advance",
    "testing/asserts",
    "types/bit-vector",
    "types/bit-vector-negative-false",
    "types/date",
    "types/json-syntax-tree",
    "types/queue",
    "types/queue-empty",
];

/// The functional tests new in the 2026-11-09 sync with Kotlin's `main`
/// (from its #644, #645, and #651), which translate; the backends don't
/// list them yet (each logs what Kotlin expects on C++, checked by hand).
const SYNCED: [&str; 5] = [
    "casts/generic-is",
    "classes/getter-constness",
    "interfaces/generic-default",
    "regex/code-sets",
    "types/list/long-literal",
];

/// A functional test, settled as `check_functional.py` builds it: its
/// directory's own files, the main one first, and std's that it imports.
/// Panics if it has errors its `allowedErrors` don't name.
fn settled(test: &str) -> Settled {
    let settled = settled_anyway(test);
    let unexpected = unexpected_errors(test, &settled);
    assert!(unexpected.is_empty(), "{}", unexpected.join("\n"));
    settled
}

/// A functional test's errors that its `allowedErrors` don't name, each
/// on a line with the test's path, its template, and its text.
fn unexpected_errors(test: &str, settled: &Settled) -> Vec<String> {
    let allowed = temper_funtests::test(test).unwrap().allowed_errors();
    let library = &settled.library;
    let errors = (library.diagnostics().iter())
        .filter(|d| d.level == Level::Error)
        .map(|d| (template(&d.message), d.message.text()));
    (temper_funtests::unexpected_errors(&allowed, errors).into_iter())
        .map(|e| format!("{test}: {e}"))
        .collect()
}

/// [`settled`], errors or not.
fn settled_anyway(test: &str) -> Settled {
    let test = temper_funtests::test(test).unwrap_or_else(|| panic!("no test {test}"));
    let mut library = Library::new();
    for source in test.sources() {
        let kind = if source.path.ends_with(".md") {
            SourceKind::Markdown
        } else {
            SourceKind::Standalone
        };
        library.add_file(&source.path, &source.text, kind);
    }
    // `testServerPort`, which std `net`'s tests read, at the testkit's
    // goldens' port; translating sends nothing.
    library.test_server_port = Some(28461);
    load_imports(&Sources::standard(), &mut library);
    settle(library)
}

/// A test's library, translated, under its directory's name.
fn translate(test: &str) -> Result<Program, NotYet> {
    let name = test.rsplit('/').next().unwrap();
    to_tmpl(&settled(test), name)
}

/// Runs a test on a thread with room for the settle loop's recursion.
fn with_stack(test: impl FnOnce() + Send + 'static) {
    std::thread::Builder::new()
        .stack_size(64 << 20)
        .spawn(test)
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn subset_a_goldens() {
    with_stack(|| {
        let update = env::var_os("UPDATE_SNAPSHOTS").is_some();
        let goldens = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/to_tmpl");
        let mut differ = Vec::new();
        for test in SUBSET_A
            .iter()
            .chain(&CLASSES)
            .chain(&NULLABLES)
            .chain(&GENERICS)
            .chain(&NAMES)
            .chain(&FUNCTIONS)
            .chain(&DEFAULTS)
            .chain(&CORE_TYPES)
            .chain(&CONNECTED)
            .chain(&DIVISIONS)
            .chain(&LOOPS_AND_CLASSES)
            .chain(&TYPING)
            .chain(&ANY_VALUES)
            .chain(&CORE_CHECKS)
            .chain(&ERRORS)
            .chain(&TYPE_VALUES)
            .chain(&NET)
            .chain(&ASYNC)
            .chain(&STD_MEMBERS)
            .chain(&SYNCED)
        {
            let program = translate(test).unwrap_or_else(|e| panic!("{test}: {e}"));
            let problems = validate(&program, &Profile::full());
            assert!(problems.is_empty(), "{test}: {problems:#?}");
            assert!(program.has_spans, "{test} has no spans");

            // With spans: read back to an equal program, and the same text.
            let full = text::write(&program);
            let back = text::read(&full).unwrap_or_else(|e| panic!("{test}: {e}\n{full}"));
            assert_eq!(difference(&program, &back), None, "{test}");
            assert_eq!(text::write(&back), full, "{test}");

            let mut plain = program.clone();
            plain.has_spans = false;
            let mut outputs = vec![(String::new(), text::view(&plain))];
            // Generators as state machines, as Rust, C++, and Java write
            // them: valid, and as the golden `….state-machine.tmpl` has it.
            if ASYNC.contains(test) {
                let lowered = lower(&program, CoroutineStrategy::TranslateToRegularFunction)
                    .unwrap_or_else(|e| panic!("{test}: {e}"))
                    .unwrap_or_else(|| panic!("{test}: no generators"));
                let problems = validate(&lowered, &Profile::full());
                let shown = text::write(&lowered);
                assert!(problems.is_empty(), "{test}: {problems:#?}\n{shown}");
                let back = text::read(&shown).unwrap_or_else(|e| panic!("{test}: {e}\n{shown}"));
                assert_eq!(difference(&lowered, &back), None, "{test}");
                let mut plain = lowered;
                plain.has_spans = false;
                outputs.push((".state-machine".into(), text::view(&plain)));
            }
            for (suffix, shown) in outputs {
                // Temper's version as the sentinel, so a release changes
                // only `std.tmpl` of these (`std_library`).
                let shown = current_as_sentinel(&shown);
                let name = format!("{}{suffix}.tmpl", test.replace('/', "-"));
                let path = goldens.join(name);
                let expected = fs::read_to_string(&path).unwrap_or_default();
                if shown != expected {
                    if update {
                        fs::create_dir_all(&goldens).unwrap();
                        fs::write(&path, &shown).unwrap();
                    } else {
                        differ.push(format!("{}:\n{shown}", path.display()));
                    }
                }
            }
        }
        assert!(
            differ.is_empty(),
            "goldens differ (UPDATE_SNAPSHOTS=1 accepts new output):\n{}",
            differ.join("\n")
        );
    });
}

#[test]
fn every_functional_test_translates_or_says_why() {
    with_stack(|| {
        let tests: Vec<String> = temper_funtests::tests()
            .into_iter()
            .map(|t| t.path)
            .collect();
        assert!(tests.len() >= 69, "{} functional tests", tests.len());
        let mut ok = Vec::new();
        let mut unexpected = Vec::new();
        for test in &tests {
            let settled = settled_anyway(test);
            unexpected.extend(unexpected_errors(test, &settled));
            let name = test.rsplit('/').next().unwrap();
            match to_tmpl(&settled, name) {
                Ok(program) => {
                    let problems = validate(&program, &Profile::full());
                    assert!(problems.is_empty(), "{test}: {problems:#?}");
                    check_partition(test, &program);
                    ok.push(test.as_str());
                }
                Err(e) => assert!(!e.what.is_empty(), "{test}"),
            }
        }
        let mut covered: Vec<&str> = (SUBSET_A
            .iter()
            .chain(&CLASSES)
            .chain(&NULLABLES)
            .chain(&GENERICS)
            .chain(&NAMES)
            .chain(&FUNCTIONS)
            .chain(&DEFAULTS)
            .chain(&CORE_TYPES)
            .chain(&CONNECTED)
            .chain(&DIVISIONS)
            .chain(&LOOPS_AND_CLASSES)
            .chain(&TYPING)
            .chain(&ANY_VALUES)
            .chain(&CORE_CHECKS)
            .chain(&ERRORS)
            .chain(&TYPE_VALUES)
            .chain(&NET)
            .chain(&ASYNC)
            .chain(&STD_MEMBERS)
            .chain(&SYNCED))
        .copied()
        .collect();
        covered.sort();
        assert!(
            unexpected.is_empty(),
            "errors their `allowedErrors` don't name:\n{}",
            unexpected.join("\n")
        );
        assert_eq!(ok, covered, "the functional tests that translate");
    });
}

/// std's modules that build as its own library
/// ([`temper_frontend::stdlib::program`]) translate, validate, round
/// trip, and match `tests/to_tmpl/std.tmpl`; their `@connected` members
/// keep their Temper bodies, for backends that don't connect them.
#[test]
fn std_library() {
    with_stack(|| {
        let program = temper_frontend::stdlib::program(&Sources::standard())
            .unwrap_or_else(|e| panic!("std: {e}"));
        let problems = validate(&program, &Profile::full());
        assert!(problems.is_empty(), "std: {problems:#?}");
        check_partition("std", &program);
        // As a backend that connects every std member it can.
        check_partition_for("std", &program, |_| true);
        let full = text::write(&program);
        let back = text::read(&full).unwrap_or_else(|e| panic!("std: {e}\n{full}"));
        assert_eq!(difference(&program, &back), None, "std");
        let mut plain = program.clone();
        plain.has_spans = false;
        let shown = text::view(&plain);
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/to_tmpl/std.tmpl");
        if env::var_os("UPDATE_SNAPSHOTS").is_some() {
            fs::write(&path, &shown).unwrap();
        } else {
            let expected = fs::read_to_string(&path).unwrap_or_default();
            assert!(
                shown == expected,
                "{} differs (UPDATE_SNAPSHOTS=1 accepts new output):\n{shown}",
                path.display()
            );
        }
    });
}

/// std, with core, settles without errors, as type parameters are
/// invariant: nothing in it relies on a `List<Sub>` being a
/// `List<Super>`.
#[test]
fn std_settles_without_errors() {
    with_stack(|| {
        // A cache of its own holds only core and std, so every
        // diagnostic in it is theirs.
        let mut cache = temper_frontend::library_cache::LibraryCache::new();
        let errors = cache.with_std(&Sources::standard(), &[], |settled| {
            (settled.library.diagnostics().iter())
                .filter(|d| d.level == temper_frontend::library::Level::Error)
                .map(|d| format!("{:?}: {}", d.span, d.message.text()))
                .collect::<Vec<String>>()
        });
        assert_eq!(errors, Ok(vec![]));
    });
}

/// Each state machine's step reads its state, then sets it to `-1`
/// before anything else runs, so a step that fails stays failed: stepped
/// again, it reads `-1` and says it's done, rather than running again.
/// No Temper program can show it, since a generator's body can't bubble
/// (tmpl's rule F4) and `panic()` ends the program on every backend;
/// host code stepping it again could.
#[test]
fn failed_steps_are_done() {
    with_stack(|| {
        for test in ASYNC {
            let program = translate(test).unwrap_or_else(|e| panic!("{test}: {e}"));
            let lowered = lower(&program, CoroutineStrategy::TranslateToRegularFunction)
                .unwrap_or_else(|e| panic!("{test}: {e}"))
                .unwrap_or_else(|| panic!("{test}: no generators"));
            let p = &lowered;
            let mut steps = 0;
            for m in &p.modules {
                for &root in m.items.iter().chain([&m.init]) {
                    temper_tmpl::analysis::walk(p, root, &mut |id| {
                        let Node::FunctionLiteral { decl, body, .. } = p.nodes.get(id) else {
                            return;
                        };
                        if !p.name(decl).starts_with("convertedCoroutine") {
                            return;
                        }
                        steps += 1;
                        // Its loop's body, or one state's, its own.
                        let Node::Block { stmts } = p.nodes.get(body) else {
                            panic!("{test}: a step's body isn't a block");
                        };
                        let stmts = match p.nodes.list(stmts).first().map(|&s| p.nodes.get(s)) {
                            Some(Node::While { body: each, .. }) => match p.nodes.get(each) {
                                Node::Block { stmts } => stmts,
                                _ => panic!("{test}: a step's loop body isn't a block"),
                            },
                            _ => stmts,
                        };
                        let first: Vec<Node> = p
                            .nodes
                            .list(stmts)
                            .iter()
                            .take(2)
                            .map(|&s| p.nodes.get(s))
                            .collect();
                        let [
                            Node::Let {
                                init: Some(read), ..
                            },
                            Node::Assign { local, value },
                        ] = first[..]
                        else {
                            panic!(
                                "{test}: a step doesn't start by reading its state, then setting it"
                            );
                        };
                        assert_eq!(p.nodes.get(read), Node::Local { local }, "{test}");
                        assert_eq!(p.nodes.get(value), Node::Int32Lit { value: -1 }, "{test}");
                    });
                }
            }
            assert!(steps > 0, "{test}: no steps");
        }
    });
}

/// A closure in a generator's loop that captures a loop `let` assigned
/// after it's set, which a state machine's one copy per closure can't
/// share with the pass: lowering fails, saying so, rather than giving
/// each closure a stale copy.
#[test]
fn reassigned_loop_captures_fail_clearly() {
    with_stack(|| {
        let source = "
    @fun interface Counter(): Int;
    let drive(body: Supplier<SafeGenerator<Empty>>): Void { body().nextSafe(); }
    drive { (): GeneratorResult<Empty> extends GeneratorFn =>
      let fs = new ListBuilder<Counter>();
      for (var i = 0; i < 2; i += 1) {
        var j = i;
        fs.add(fn (): Int { j });
        j += 10;
        yield();
      }
    }
";
        let mut library = Library::new();
        library.add_file("reassigned.temper.md", source, SourceKind::Markdown);
        load_imports(&Sources::standard(), &mut library);
        let program = to_tmpl(&settle(library), "reassigned").unwrap();
        assert!(validate(&program, &Profile::full()).is_empty());
        let error = lower(&program, CoroutineStrategy::TranslateToRegularFunction).unwrap_err();
        assert_eq!(
            error,
            "a closure in a generator's loop capturing j, which is assigned after its `let`"
        );
    });
}

#[test]
fn constant_divisors_fold_as_typing_does() {
    with_stack(|| {
        // As Hrefine's `s / (jamoVCount * jamoTCount)`: module `let`s and
        // arithmetic on them make a divisor that can't fail, which typing
        // lets a function that can't bubble use, so it's `divSafe`. One
        // that folds to 0 may fail, which typing reports.
        let source = "
    let jamoVCount = 21;
    let jamoTCount = 28;
    let none = jamoTCount - 28;
    export let split(s: Int): Int {
      s / (jamoVCount * jamoTCount) + s % (jamoTCount - 1) + s / -(1 + 1)
    }
    export let broken(s: Int): Int { s / none }
";
        let mut library = Library::new();
        library.add_file("divisors.temper.md", source, SourceKind::Markdown);
        load_imports(&Sources::standard(), &mut library);
        let settled = settle(library);
        let errors: Vec<String> = (settled.library.diagnostics().iter())
            .map(|d| d.message.text())
            .collect();
        assert_eq!(
            errors,
            ["Cannot bubble from a function without Bubble in its return type"]
        );
    });
    with_stack(|| {
        let source = "
    let jamoVCount = 21;
    let jamoTCount = 28;
    export let split(s: Int): Int {
      s / (jamoVCount * jamoTCount) + s % (jamoTCount - 1) + s / -(1 + 1)
    }
";
        let mut library = Library::new();
        library.add_file("divisors.temper.md", source, SourceKind::Markdown);
        load_imports(&Sources::standard(), &mut library);
        let program = to_tmpl(&settle(library), "divisors").unwrap();
        let written = text::write(&program);
        assert_eq!(written.matches("%Int32.divSafe(").count(), 2, "{written}");
        assert_eq!(written.matches("%Int32.modSafe(").count(), 1, "{written}");
        assert!(!written.contains("%Int32.div("), "{written}");
    });
}

/// `gaps` finds every gap, not only the first, going on past each
/// statement it can't translate, and none where `to_tmpl` succeeds.
#[test]
fn gaps_lists_every_gap() {
    with_stack(|| {
        // Two calls of a local function declared after a statement
        // between them, which tmpl has no form for yet, in two functions,
        // and a function between them that translates.
        let source = "
    export let a(): Int {
      let p(n: Int): Int { q(n) }
      console.log(\"x\");
      let q(n: Int): Int { n }
      p(1)
    }
    export let b(): Int { 1 }
    export let c(): Int {
      let p(n: Int): Int { q(n) }
      console.log(\"x\");
      let q(n: Int): Int { n }
      p(1)
    }
";
        let mut library = Library::new();
        library.add_file("gaps.temper.md", source, SourceKind::Markdown);
        load_imports(&Sources::standard(), &mut library);
        let settled = settle(library);
        let first = to_tmpl(&settled, "gaps").unwrap_err();
        let found = gaps(&settled, "gaps");
        assert!(found.len() >= 2, "{found:?}");
        assert_eq!(found[0], first);
        assert!(
            found
                .iter()
                .any(|g| g.at.as_deref().is_some_and(|at| at.contains(":10:"))),
            "{found:?}"
        );
        let mut library = Library::new();
        library.add_file(
            "fine.temper.md",
            "    export let b(): Int { 1 }\n",
            SourceKind::Markdown,
        );
        load_imports(&Sources::standard(), &mut library);
        assert!(gaps(&settle(library), "fine").is_empty());
    });
}

/// A class whose members can't all be declared, as one with a user's
/// `@connected` member, is a gap once: `gaps` leaves the class out and
/// goes on, rather than translating a class it only half declared.
#[test]
fn gaps_go_past_a_class_not_declared() {
    with_stack(|| {
        let source = "
    export class C {
      public x: Int;
      public constructor(x: Int) { this.x = x; }
      @connected public f(): Int;
    }
    export let a(): Int { new C(1).x }
    export let c(): Int {
      let p(n: Int): Int { q(n) }
      console.log(\"x\");
      let q(n: Int): Int { n }
      p(1)
    }
";
        let mut library = Library::new();
        library.add_file("half.temper.md", source, SourceKind::Markdown);
        load_imports(&Sources::standard(), &mut library);
        let settled = settle(library);
        let first = to_tmpl(&settled, "half").unwrap_err();
        assert_eq!(first.what, "a connected member", "{first}");
        let found = gaps(&settled, "half");
        assert_eq!(found[0], first);
        let lines: Vec<&str> = (found.iter()).filter_map(|g| g.at.as_deref()).collect();
        assert!(lines.iter().any(|at| at.contains(":9:")), "{found:?}");
    });
}

/// Local functions that call each other with a statement between them,
/// which tmpl doesn't group, say so, not that a member is called.
#[test]
fn local_functions_apart_say_so() {
    with_stack(|| {
        let source = "
    export let f(k: Int): Int {
      let a(n: Int): Int { if (n <= 0) { 0 } else { b(n - 1) + 1 } }
      console.log(\"between\");
      let b(n: Int): Int { a(n) }
      a(k)
    }
";
        let mut library = Library::new();
        library.add_file("apart.temper.md", source, SourceKind::Markdown);
        load_imports(&Sources::standard(), &mut library);
        let settled = settle(library);
        let error = to_tmpl(&settled, "apart").unwrap_err();
        assert_eq!(
            error.what, "a call of a local function declared after a statement between them",
            "{error}"
        );
    });
}

/// Translates one source file, with std, into tmpl, validated.
fn translate_source(name: &str, source: &str) -> Program {
    let (program, errors) = translate_with_errors(name, source);
    assert!(errors.is_empty(), "{errors:?}");
    program
}

/// Translates one source file, with std, into tmpl, validated, and the
/// errors reported.
fn translate_with_errors(name: &str, source: &str) -> (Program, Vec<String>) {
    let mut library = Library::new();
    library.add_file(&format!("{name}.temper.md"), source, SourceKind::Markdown);
    load_imports(&Sources::standard(), &mut library);
    let settled = settle(library);
    let errors: Vec<String> = (settled.library.diagnostics().iter())
        .filter(|d| d.level == temper_frontend::library::Level::Error)
        .map(|d| d.message.text())
        .collect();
    let program = to_tmpl(&settled, name).unwrap_or_else(|e| panic!("{e}"));
    let problems = validate(&program, &Profile::full());
    assert!(problems.is_empty(), "{problems:#?}");
    (program, errors)
}

/// What Kelpto needed of typing, as Kotlin Temper types it: a `when`
/// whose `is` checks cover a sealed interface's subtypes needs no `else`,
/// its value the join of its branches' and its missing `else` a panic; two
/// classes join to the interface both extend; a `[]` branch takes the
/// other branch's type; and `?.` on a bare member's name, `this`'s getter,
/// holds it in a temporary, so the call after it resolves.
#[test]
fn joins_and_sealed_whens() {
    with_stack(|| {
        let source = "
    export sealed interface E { public get n(): Int; }
    export class A(public n: Int) extends E {
      public get next(): A? { if (n > 0) { new A(n - 1) } else { null } }
      public get twice(): Int? { next?.times(2) }
      public times(k: Int): Int { n * k }
    }
    export class B(public n: Int) extends E {}
    export let name(e: E): String {
      let s = when (e) {
        is A -> \"a\";
        is B -> \"b\";
      };
      s
    }
    export let make(i: Int): E {
      let x = if (i > 0) { new A(i) } else { new B(i) };
      x
    }
    export let parts(e: E): List<Int> {
      let xs = when (e) {
        is A -> [e.n];
        else -> [];
      };
      xs
    }
";
        let program = translate_source("joins", source);
        let written = text::view(&program);
        // The `when`'s missing `else` panics; `s` is a `String`, `xs` a list.
        assert!(written.contains("panic"), "{written}");
        assert!(written.contains("let s: String"), "{written}");
        assert!(written.contains("let xs: List<Int32>"), "{written}");
        // `x` is an `E`.
        assert!(written.contains(": E"), "{written}");
        // `next` held first, then called.
        assert!(written.contains("let subject: "), "{written}");
    });
}

/// `@fun export interface` and `export @fun interface` mean the same, in
/// the short form and the long, as Kotlin Temper takes decorators and
/// `export` in either order: each an exported `@fun` interface whose
/// `apply` takes an `Int32` named `x`.
#[test]
fn fun_interface_export_either_order() {
    with_stack(|| {
        let source = "
    @fun export interface A(x: Int): Int;
    export @fun interface B(x: Int): Int;
    @fun export interface C {
      apply(x: Int): Int;
    }
    export @fun interface D {
      apply(x: Int): Int;
    }
";
        let program = translate_source("order", source);
        let written = text::write(&program);
        for name in ["A", "B", "C", "D"] {
            let head = format!("  export fun interface {name}#");
            let at = written
                .find(&head)
                .unwrap_or_else(|| panic!("{name}: {written}"));
            let body = &written[at..];
            let line = body.lines().nth(1).unwrap_or_default();
            assert!(
                line.starts_with("    abstract method apply#"),
                "{name}: {line}"
            );
            assert!(
                line.contains("(x#") && line.ends_with(": Int32): Int32;"),
                "{name}: {line}"
            );
        }
    });
}

/// Generic calls typing reports errors for still translate to tmpl the
/// validator accepts, as backends run what they can: null alone where a
/// bare `T` is wanted, which binds `T` to its bound, made nullable (but
/// for a bound other than `AnyValue`, which a nullable type doesn't fit); a
/// type parameter bound two ways inside a function type or a `List`,
/// which isn't joined; and list literals whose elements can't be told
/// apart once joined, or that are only null, which are `List<AnyValue>`
/// and `List<AnyValue?>`. And `[]` with nothing wanted is a
/// `List<AnyValue>`, with no error. Calls that bind a type parameter two
/// ways that can't be told apart, that have too many type arguments, or
/// whose type parameter can't be inferred fail where they run, in
/// functions that are still declared.
#[test]
fn generic_call_errors_still_translate() {
    with_stack(|| {
        let source = "
    export interface Animal {}
    export class Dog extends Animal {}
    export class Cat extends Animal {}
    export class Box<T>(public item: T) {}
    export let id<T>(x: T): T { x }
    export let fnj<T>(a: Supplier<T>, b: Supplier<T>): T { a() }
    export let lst<T>(a: List<T>, b: List<T>): T { a[0] }
    export let fd(): Dog { new Dog() }
    export let fc(): Cat { new Cat() }
    export let f(dogs: List<Dog>, cats: List<Cat>): Void {
      _ = id(null);
      let a = id(null);
      let c: Int? = id(null);
      let d = new Box(null);
      _ = fnj(fd, fc);
      _ = lst(dogs, cats);
      let e = [1, \"s\"];
      let g = new Box([\"a\", 3]);
      let h = [null];
      let i = [];
      let j: List = [];
    }
    export class Two<T>(public a: T, public b: T) {}
    export let pick<T>(a: T, b: T): T { a }
    export let none<T extends MapKey<T>>(): List<T> { [] }
    export let g1(i: Int, s: String): Int { let t = new Two(i, s); 1 }
    export let g2(i: Int, s: String): Int { let t = pick(i, s); 2 }
    export let g3(i: Int): Int { let t = id<Int, Int>(i); 3 }
    export let g4(i: Int): Int { let t = new Two<Int, Int>(i, i); 4 }
    export let g5(): Int { let t = none(); 5 }
    export let g6(): Int { let t = fnj(fn { 1 }, fn { \"s\" }); 6 }
";
        let (program, errors) = translate_with_errors("generic_errors", source);
        let expected = [
            "null where an AnyValue is wanted",
            "null where an AnyValue is wanted",
            "null where an Int32 is wanted",
            "null where an AnyValue is wanted",
            "Actual arguments do not match signature: <T extends AnyValue>(Supplier<T>, Supplier<T>) -> T expected [Supplier<Dog>, Supplier<Dog>], but got [Supplier<Dog>, () -> Cat]",
            "Actual arguments do not match signature: <T extends AnyValue>(List<T>, List<T>) -> T expected [List<Dog>, List<Dog>], but got [List<Dog>, List<Cat>]",
            "listT is bound to both Int32 and String, which can't be told apart once joined; give listT explicitly",
            "T is bound to both List<String> and List<Int32>, which can't be told apart once joined; give T explicitly",
            "null where an AnyValue is wanted",
            "T is bound to both Int32 and String, which can't be told apart once joined; give T explicitly",
            "T is bound to both Int32 and String, which can't be told apart once joined; give T explicitly",
            "id takes 1 type argument, as id<T>",
            "Two takes 1 type argument, as Two<T>",
            "Could not infer type actuals for <T extends MapKey<T>>() -> List<T> given [] in context unknown",
            "T is bound to both Int32 and String, which can't be told apart once joined; give T explicitly",
        ];
        assert_eq!(errors, expected);
        // Each function with a call error is declared, failing at it.
        let written = text::write(&program);
        for g in ["g1", "g2", "g3", "g4", "g5", "g6"] {
            assert!(written.contains(&format!("{g}#")), "{g}: {written}");
        }
    });
}

/// `Check(f)` converts a function value to the `@fun` interface
/// `Check`: a value of another interface with the same signature through
/// `fromFun` and `toFun`, a reference or literal by taking `Check` as its
/// type, and a generic interface's with its type arguments solved, core's
/// too, as `Predicate`. A literal wider than `apply` takes `apply`'s
/// types, and a reference or value whose signature only fits gets an
/// adapter literal.
#[test]
fn fun_interface_conversions() {
    with_stack(|| {
        let source = "
    @fun export interface Pred(x: Int): Boolean;
    @fun export interface Check(y: Int): Boolean;
    @fun export interface Mapper<A, B>(a: A): B;
    export let isPos(x: Int): Boolean { x > 0 }
    export let p: Pred = isPos;
    export let c1: Check = Check(p);
    export let c2: Check = Check(isPos);
    export let c3: Check = Check(fn (y) { y > 1 });
    export let m1: Mapper<Int, Boolean> = Mapper(p);
    export let m2 = Mapper<Int, Boolean>(c1);
    export let q1: Predicate<Int> = Predicate(p);
    export let q2 = Predicate(c1);
";
        let program = translate_source("conversions", source);
        let written = text::write(&program);
        assert!(written.contains("(toFun((fromFun(p#"), "{written}");
        assert!(!written.contains("new"), "{written}");
        assert_eq!(written.matches("toFun").count(), 5, "{written}");
        // A literal whose parameter is wider than `apply`'s takes
        // `apply`'s, so its body widens what it reads, with no adapter.
        let source = "
    @fun export interface Str1(x: String): Boolean;
    export let anyS(a: AnyValue): Boolean { true }
    export let take(s: Str1): Boolean { s(\"a\") }
    export let t = take(fn (a: AnyValue): Boolean { anyS(a) });
";
        let program = translate_source("wide_literal", source);
        let written = text::write(&program);
        assert!(written.contains("fn#"), "{written}");
        assert!(written.contains("(a#"), "{written}");
        assert!(written.contains(": String)"), "{written}");
        // A reference or another value whose signature only fits gets an
        // adapter: a literal of the wanted signature that calls the
        // function, or the value, kept in a local first, widening what it
        // passes (`Int32` to `Int32?`) and what it gives back.
        let source = "
    @fun export interface Pred(x: Int): Boolean;
    @fun export interface Wide(x: Int): AnyValue;
    @fun export interface Loose(x: Int?): Int;
    export let isPos(x: Int): Boolean { x > 0 }
    export let orZero(x: Int?): Int { x ?? 0 }
    export let p: Pred = isPos;
    export let w: Wide = Wide(p);
    export let r: Wide = isPos;
    export let o: Pred = isPos;
    export let l: Mapper<Int, Int> = orZero;
";
        let program = translate_source("adapters", source);
        let written = text::write(&program);
        // `w`: the value in a local, then a literal calling it.
        assert!(written.contains("init w#"), "{written}");
        let w = &written[written.find("init w#").unwrap()..];
        let w = &w[..w.find("init r#").unwrap()];
        assert!(
            w.contains("let ~f#") && w.contains("fn ~fn#") && w.contains("(~f#"),
            "{w}"
        );
        assert!(w.contains("upcast"), "{w}");
        // `r`: a literal calling `isPos` itself, no local.
        let r = &written[written.find("init r#").unwrap()..];
        let r = &r[..r.find("init o#").unwrap()];
        assert!(
            r.contains("fn ~fn#") && r.contains("isPos#") && !r.contains("let ~f#"),
            "{r}"
        );
        // `l`: its argument as an `Int32?`.
        let l = &written[written.find("init l#").unwrap()..];
        assert!(l.contains("orZero#") && l.contains("asNullable"), "{l}");
        assert!(!written.contains("toFun"), "{written}");
    });
}

/// A function literal where no function is wanted, typed or not, alone
/// or as a branch joined with a `@fun` interface's value, is a mismatch
/// error, and the build still translates and validates: no bare function
/// type reaches tmpl as a value of another type.
#[test]
fn function_literals_where_no_function_is_wanted() {
    with_stack(|| {
        let source = "
    export let f(v: Mapper<Int, Int>?, c: Boolean, g: Mapper<Int, Int>): Void {
      let u1: Int = v ?? fn (x) { x };
      let u2: Int = if (c) { g } else { fn (x) { x } };
      let u3: Int = fn (x) { x };
      let t1: Int = v ?? fn (x: Int): Int { x };
      let t2: Int = if (c) { g } else { fn (x: Int): Int { x } };
    }
";
        let (_, errors) = translate_with_errors("unwanted_literals", source);
        let fun = "a function of AnyValue returning AnyValue";
        let typed = "a function of Int32 returning Int32";
        let expected = [
            format!("Cannot assign to Int32 from {fun}"),
            "Cannot assign to Int32 from Mapper<Int32, Int32>".to_string(),
            "Cannot assign to Int32 from Mapper<Int32, Int32>".to_string(),
            format!("Cannot assign to Int32 from {fun}"),
            format!("Cannot assign to Int32 from {fun}"),
            format!("Cannot assign to Int32 from {typed}"),
            "Cannot assign to Int32 from Mapper<Int32, Int32>".to_string(),
            "Cannot assign to Int32 from Mapper<Int32, Int32>".to_string(),
            format!("Cannot assign to Int32 from {typed}"),
        ];
        assert_eq!(errors, expected);
        // With no type wanted, the literal is asked for an interface.
        let source = "
    export let h(c: Boolean, g: Mapper<Int, Int>): Void {
      let w = if (c) { g } else { fn (x) { x } };
    }
";
        let (_, errors) = translate_with_errors("unwanted_literal_join", source);
        let wanted = "A function literal needs a @fun interface type here: give it one, \
                      as in `let p: Predicate<Int> = …`";
        assert_eq!(errors, [wanted]);
    });
}

/// A body ending in a dropped value where its function, method, getter,
/// or function literal declares a non-`Void` result, `else` among a
/// `when` arm's alternatives, and an undeclared one, are each the
/// frontend's own errors, and the build still translates and validates:
/// no tmpl problem, as a `Void` returned as an `Int32` or an untyped
/// `Error` among alternatives joined as `||` joins, reaches the build's
/// output.
#[test]
fn dropped_results_and_else_alternatives_translate() {
    with_stack(|| {
        let source = "
    var t = 0;
    export let g(): Int { var x = 0; x = 1; }
    export let f(): Int { 1; }
    export let h(): List<Int> { [1, 2].map { (x): Int => t = x; } }
    export class C {
      public m(): Int { t = 1; }
      public get p(): Int { t = 2; }
    }
    export let k(x: Int): String { when (x) { 1, else -> \"a\"; else -> \"b\" } }
    export let n(x: Int): String { when (x) { 1, nope -> \"a\"; else -> \"b\" } }
";
        let (_, errors) = translate_with_errors("dropped_results", source);
        let void = "Void expressions cannot be used as values";
        let mut errors = errors;
        errors.sort();
        let mut expected = vec![
            void,
            "This value is unused",
            void,
            void,
            void,
            void,
            "`else` stands alone in a `when` arm",
            "nope has not been declared",
        ];
        expected.sort();
        assert_eq!(errors, expected);
    });
}

/// Which classes a spread may copy with a target's own copy form: the
/// `@data` ones without a `var` property, marked `data` in tmpl, so
/// `Plain`, a nullable property defaulting to null among its own,
/// `Two<T>`, generic, and `Open`, a nullable property without a default;
/// not `Mutable`, with a `var`, though it's `data` too, nor `Broken`,
/// which breaks a rule of `@data`'s, nor a class without `@data`. And a
/// spread's copies passed as they are are marked; those held first, as
/// values out of order are, aren't.
#[test]
fn copyable_classes_and_spread_copies() {
    with_stack(|| {
        let source = "
    @data class Plain(public a: Int, public b: Int, public c: Int? = null) {}
    @data class Mutable(public a: Int, public var b: Int) {}
    @data class Two<T>(public a: T, public b: T) {}
    @data class Open(public s: String?) {}
    @data class Counted(public a: Int) { public static var made: Int = 0; }
    @data class Broken(public a: Int) { public get twice(): Int { a * 2 } }
    class Undecorated(public a: Int) {}
    let p: Plain = { a: 1, b: 3 };
    let same(n: Int): Int { n }
    let q = { ...p, a: 2 };
    let r = { ...p, c: same(1), a: same(2) };
    let m = { ...new Mutable(1, 2), a: 3 };
    let t = { ...new Two(1, 2), b: 3 };
    let o = { ...new Open(null) };
    console.log(\"${q.b} ${r.b} ${m.b} ${t.a} ${o.s ?? \"-\"} ${new Broken(1).a}\");
";
        let (program, errors) = translate_with_errors("copyable", source);
        assert_eq!(
            errors,
            [
                "@data class Broken may declare only its constructor's properties, methods, and statics, not getter twice"
            ]
        );
        let mut names: Vec<&str> = (copyable_classes(&program).into_iter())
            .map(|d| program.name(d))
            .collect();
        names.sort();
        // A static `var` is the class's, which a copy doesn't touch.
        assert_eq!(names, ["Counted", "Open", "Plain", "Two"]);
        // Without ids, which other changes renumber.
        let written = without_ids(&text::write(&program));
        assert!(written.contains("data class Plain {"), "{written}");
        assert!(written.contains("data class Mutable {"), "{written}");
        assert!(written.contains("\n  class Broken {"), "{written}");
        assert!(written.contains("\n  class Undecorated {"), "{written}");
        // `p`, a name nothing reassigns, is read directly; a call is
        // held first.
        let marked = "init q = new constructor(2, copy(p.b), copy(p.c));";
        assert!(written.contains(marked), "{written}");
        assert!(written.contains("let arg: Int32 = p.b;"), "{written}");
        let held =
            "let spread: Mutable = new constructor(1, 2); new constructor(3, copy(spread.b))";
        assert!(written.contains(held), "{written}");
    });
}

/// tmpl text without its `#1` ids.
fn without_ids(text: &str) -> String {
    let mut out = String::new();
    let mut chars = text.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '#' && chars.peek().is_some_and(char::is_ascii_digit) {
            while chars.next_if(char::is_ascii_digit).is_some() {}
        } else {
            out.push(c);
        }
    }
    out
}

/// A user's connected class without a Temper implementation, as Kotlin's
/// `connecteds` test's `Bitset`, gets its bodiless methods from host code
/// (Kotlin's `TypeDeclChecker`): each is a connected `AbstractMethod`,
/// and every backend takes the class from host code, under
/// `--no-connected` too, having nothing else.
#[test]
fn connected_class_without_temper_implementation() {
    with_stack(|| {
        let source = "
    @connected
    export class Bitset {
      public add(i: Int): Void;
      public contains(i: Int): Boolean;
    }
    export let has(b: Bitset, i: Int): Boolean { b.add(i); b.contains(i) }
";
        let mut program = translate_source("bitset", source);
        let class = (program.decls.ids())
            .find(|&d| program.name(d) == "Bitset")
            .unwrap();
        let abstract_methods: Vec<&str> = (program.modules.iter())
            .flat_map(|m| m.all_items())
            .filter_map(|item| match program.nodes.get(item) {
                Node::Class { members, .. } => Some(members),
                _ => None,
            })
            .flat_map(|members| program.nodes.list(members).to_vec())
            .filter_map(|m| match program.nodes.get(m) {
                Node::AbstractMethod { decl, .. } => {
                    assert!(program.decls.get(decl).facts.contains(Facts::CONNECTED));
                    Some(program.name(decl))
                }
                _ => None,
            })
            .collect();
        assert_eq!(abstract_methods, ["add", "contains"]);
        assert!(!temper_tmpl::host::has_temper_implementation(
            &program, class
        ));
        program.host.no_connected = true;
        for backend in ["cpp", "csharp", "java", "js", "lua", "py", "rust"] {
            assert!(temper_tmpl::host::uses_host(&program, class, &[backend]));
        }
    });
}

/// A module imported as a namespace, `let s = import("./shapes")`,
/// translates exactly as it does imported by destructuring: each
/// `s.member` is the export itself, and the namespace reaches no tmpl.
/// So too std's modules, and in types, constructors, and statics.
#[test]
fn namespaces_translate_as_destructured_imports() {
    with_stack(|| {
        let shapes = "export let unit = 1;
export let twice(x: Int): Int { x * 2 }
export class Box<T>(public value: T) {}
export interface Shape { public area(): Int; }
export class Square(public side: Int) extends Shape {
  public area(): Int { side * side }
  public static sized(side: Int): Square { new Square(side) }
}
";
        let uses = |prefix: &str, ns: &str, rx: &str, t: &str| {
            format!(
                "{prefix}
export let f(n: Int): {ns}Box<Int> {{ new ({ns}Box<Int>)({ns}twice(n) + {ns}unit) }}
export let area(x: {ns}Shape): Int {{ x.area() }}
export let sq: {ns}Square = {ns}Square.sized(2);
export class Circle(public r: Int) extends {ns}Shape {{ public area(): Int {{ r }} }}
export let isSquare(x: {ns}Shape): Boolean {{ x is {ns}Square }}
export let r: {rx}Regex = new ({rx}Regex)({rx}oneOrMore(new ({rx}CodePoints)(\"ab\")));
export let day(): {t}Date throws Bubble {{ new ({t}Date)(2024, 2, 29) }}
"
            )
        };
        let namespaced = uses(
            "let s = import(\"./shapes\");
let rx = import(\"std/regex\");
let t = import(\"std/temporal\");",
            "s.",
            "rx.",
            "t.",
        );
        let destructured = uses(
            "let { unit, twice, Box, Shape, Square } = import(\"./shapes\");
let { Regex, oneOrMore, CodePoints } = import(\"std/regex\");
let { Date } = import(\"std/temporal\");",
            "",
            "",
            "",
        );
        let tmpl = |main: &str| {
            let mut library = Library::new();
            library.add_file("lib/main.temper", main, SourceKind::Standalone);
            library.add_file("lib/shapes/shapes.temper", shapes, SourceKind::Standalone);
            load_imports(&Sources::standard(), &mut library);
            let settled = settle(library);
            let errors: Vec<String> = (settled.library.diagnostics().iter())
                .filter(|d| d.level == temper_frontend::library::Level::Error)
                .map(|d| d.message.text())
                .collect();
            assert!(errors.is_empty(), "{errors:?}\n{main}");
            let program = to_tmpl(&settled, "lib").unwrap_or_else(|e| panic!("{e}"));
            let problems = validate(&program, &Profile::full());
            assert!(problems.is_empty(), "{problems:#?}");
            let written = text::write(&program);
            match written.find("\nspans {") {
                Some(at) => written[..at].to_string(),
                None => written,
            }
        };
        let (a, b) = (tmpl(&namespaced), tmpl(&destructured));
        assert!(a == b, "namespaced:\n{a}\ndestructured:\n{b}");
    });
}

/// A module whose only `console.log` is in a test declares its
/// `~console` too, which the test reads.
#[test]
fn console_first_used_in_a_test() {
    with_stack(|| {
        let source = "
    let report(): String { \"r\" }
    test(\"c\") { console.log(report()); }
";
        let program = translate_source("logged", source);
        let written = text::write(&program);
        assert!(written.contains("let ~console#"), "{written}");
        assert!(written.contains("getConsole"), "{written}");
    });
}

/// An assignment as a used `orelse`'s body is the assigned value, as
/// typing says (statement-position and assignment-values; t1535): only
/// a dropped `orelse`'s sides are statements, whose value is `Void`.
/// tmpl took every such body as a statement, so a function's result was
/// `void` ("T3: the returned value is Void"). A module's `var` assigned
/// as a value, as `return (g = 6)`, is read back after, as a local is.
#[test]
fn a_used_orelse_assignment_is_its_value() {
    with_stack(|| {
        let source = "
    var g = 0;
    export let f(): Int { (g = 3) orelse 0 }
    export let h(): Int {
      var n = 0;
      let m: Int = (n = 4) orelse 0;
      m + n
    }
    export let k(): Void { (g = 5) orelse void; }
    export let r(): Int { return (g = 6); }
";
        let program = translate_source("orelse_assign", source);
        let written = text::write(&program);
        let module = &written[..written.find("\nspans {").unwrap_or(written.len())];
        // The assigned value where used, `void` where dropped.
        let expected = "tmpl 1 model 1 library orelse_assign 0.0.0

module orelse_assign#0 {
  var g#1: Int32;

  export fn f#2(): Int32 {
    return (value { g#1 = 3; g#1 }): Int32;
  }

  export fn h#3(): Int32 {
    var n#6: Int32 = 0;
    let m#7: Int32 = (value { n#6 = 4; n#6 }): Int32;
    return %Int32.add(m#7, n#6);
  }

  export fn k#4(): Void {
    (value { g#1 = 5; void }): Void;
  }

  export fn r#5(): Int32 {
    return (value { g#1 = 6; g#1 }): Int32;
  }

  init {
    init g#1 = 0;
  }
}
";
        assert_eq!(module, expected);
    });
}

/// An empty block's value is `void` where `Void` is wanted, as a dropped
/// `orelse`'s fallback `do { }`, which once needed a `;` in it, now an
/// error (#698's `no-empty-statements`).
#[test]
fn an_empty_void_block_is_void() {
    with_stack(|| {
        let source = "
    var g = 0.0;
    export let k(s: String): Void {
      do { g = s.toFloat64(); } orelse do {
        // Keep g.
      }
    }
";
        let program = translate_source("empty_block", source);
        let written = text::write(&program);
        assert!(written.contains("orelse("), "{written}");
    });
}

/// A string's runs of text and escapes are one literal each, so a
/// template joins only its interpolations: the backends fold `String.cat`
/// chains a level at a time, and one link per escape made translating long
/// escaped literals quadratic. Counts what tmpl holds, not time, so it's
/// deterministic.
#[test]
fn escapes_join_into_one_literal() {
    with_stack(|| {
        let long = "ab\\n".repeat(4000);
        let source = format!(
            "
    export let plain(): String {{ \"{long}\" }}
    export let mixed(n: Int): String {{ \"\\t\\\"${{n}}\\\"\\r\\n${{n}}\\u{{7f}}end\" }}
    export let empty(): String {{ \"\" }}
"
        );
        let program = translate_source("escapes", &source);
        let written = text::write(&program);
        let literal = format!("\"{long}\"");
        assert!(written.contains(&literal), "{written}");
        // `mixed`'s two interpolations between three runs of text: four
        // joins, each run one literal.
        assert_eq!(written.matches("%String.cat(").count(), 4, "{written}");
        assert!(written.contains("\"\\t\\\"\""), "{written}");
        assert!(written.contains("\"\\\"\\r\\n\""), "{written}");
        assert!(written.contains("\"\\u{7f}end\""), "{written}");
    });
}

/// `@keep` and `@keepTest` mark every kind of top-level declaration,
/// classes and interfaces included, as Kotlin's `ReachabilityTracer`
/// reads both on any declaration: `KEEP` (kept for host code) and
/// `KEEP_TEST` (kept for tests' host code), each alone or both.
#[test]
fn keep_marks_every_top_level_kind() {
    with_stack(|| {
        let source = "
    @keep let forHost(): Int { 1 }
    @keepTest let forTests(): Int { 2 }
    @keep @keepTest let forBoth(): Int { 3 }
    @keep let hostValue = 4;
    @keepTest var testCount = 5;
    @keep class HostClass {}
    @keepTest class TestClass {}
    @keep interface HostInterface {}
    @keepTest interface TestInterface {}
    let neither(): Int { 6 }
    test(\"t\") { assert(forTests() + testCount == 7); }
";
        let program = translate_source("kept", source);
        let module = program.modules[0].decl;
        let facts = |name: &str| {
            let found = (program.decls.ids())
                .filter(|&d| program.decls.contains(d))
                .find(|&d| program.decls.get(d).owner == module && program.name(d) == name)
                .unwrap_or_else(|| panic!("no {name}"));
            let facts = program.decls.get(found).facts;
            (
                facts.contains(Facts::KEEP),
                facts.contains(Facts::KEEP_TEST),
            )
        };
        assert_eq!(facts("forHost"), (true, false));
        assert_eq!(facts("forTests"), (false, true));
        assert_eq!(facts("forBoth"), (true, true));
        assert_eq!(facts("hostValue"), (true, false));
        assert_eq!(facts("testCount"), (false, true));
        assert_eq!(facts("HostClass"), (true, false));
        assert_eq!(facts("TestClass"), (false, true));
        assert_eq!(facts("HostInterface"), (true, false));
        assert_eq!(facts("TestInterface"), (false, true));
        assert_eq!(facts("neither"), (false, false));
        // And text writes them.
        let written = text::write(&program);
        assert!(written.contains("keep keepTest fn forBoth#"), "{written}");
        assert!(written.contains("keepTest class TestClass#"), "{written}");
    });
}

/// Each of a program's own top-level declarations, by name, with its
/// reach, sorted by name.
fn reaches(program: &Program) -> Vec<(String, Reach)> {
    let reached = reach(program);
    let mut found: Vec<(String, Reach)> = (program.decls.ids())
        .filter_map(|d| Some((program.name(d).to_string(), reached.get(d)?)))
        .collect();
    found.sort_by(|a, b| a.0.cmp(&b.0));
    found
}

/// The names with a reach.
fn reached_as(found: &[(String, Reach)], reach: Reach) -> Vec<&str> {
    (found.iter())
        .filter(|(_, r)| *r == reach)
        .map(|(n, _)| n.as_str())
        .collect()
}

/// Kotlin Temper's `generate-code/export-some` stage test, its source as
/// it is but for its test, `test("testCase") { … }` where Kotlin's is
/// `@test("testCase") let testCase(): Void { … }`, a form tempest doesn't
/// read yet: what's reached as Kotlin's `ReachabilityTracer` marks it, the
/// library's unmarked, `@reach(\test)` the tests', and `@reach(\none)`
/// nothing's. Kotlin's `console` is tempest's `~console`, named `console`.
#[test]
fn reach_as_kotlins_export_some() {
    with_stack(|| {
        let source = "
    // Various reachability things.

    export let exportedInt = 1;
    let unreachableInt = 2;

    export let exportedFunction(b: Boolean): Void { if (b) { conditionallyExportReachable() } }

    let conditionallyExportReachable(): Void { console.log(\"\") }
    let transitivelyTestReachable(): Void { console.log(\"\") }
    let exportAndTestReachable(): Void { console.log(\"\") }
    let initReachable(): Void { transitivelyInitReachable(); console.log(\"\") }
    let transitivelyInitReachable(): Void { console.log(\"\") }
    let unreachableFunction(): Void { console.log(\"\") }

    export class ExportedClass(
      private let propertyOfExportedClass: UsedOnlyAsPropertyType
    ) {
      private let methodOfExportedClass(): Void { exportAndTestReachable() }
    }

    class TestReachableClass {
      private let methodOfTestReachable(): Void {
        transitivelyTestReachable();
        exportAndTestReachable();
      }
    }

    test(\"testCase\") {
      _ = new TestReachableClass();
      testKeptAndTestCalled();
    }

    class UsedOnlyAsPropertyType {}

    initReachable();

    // Now also try out decorations for keeping.

    let keepReachable(): Void { console.log(\"\"); }
    let testKeepReachable(): Void { console.log(\"\"); }

    @keep
    let kept(): Void { keepReachable(); }

    @keep
    class KeptClass {
      public keptClassMethod(): Void {}
    }

    @keepTest
    let testKept(): Void { testKeepReachable(); }

    // Double-checking this one doesn't get marked test-reachable twice.
    @keepTest
    let testKeptAndTestCalled(): Void { console.log(\"\"); }
";
        // Kotlin's error too.
        let (program, errors) = translate_with_errors("test", source);
        assert_eq!(
            errors,
            ["Export depends publicly on non-exported symbol UsedOnlyAsPropertyType"]
        );
        let found = reaches(&program);
        assert_eq!(
            reached_as(&found, Reach::Library),
            [
                "ExportedClass",
                "KeptClass",
                "UsedOnlyAsPropertyType",
                "conditionallyExportReachable",
                "console",
                "exportAndTestReachable",
                "exportedFunction",
                "exportedInt",
                "initReachable",
                "keepReachable",
                "kept",
                "transitivelyInitReachable",
            ]
        );
        assert_eq!(
            reached_as(&found, Reach::Test),
            [
                "TestReachableClass",
                "testKeepReachable",
                "testKept",
                "testKeptAndTestCalled",
                "transitivelyTestReachable",
            ]
        );
        assert_eq!(
            reached_as(&found, Reach::Unreached),
            ["unreachableFunction", "unreachableInt"]
        );
    });
}

/// Kotlin Temper's `generate-code/init-assignment-reachability` stage
/// test, its source as it is: a `var` assigned again in the init block is
/// kept, as Kotlin doesn't drop the assignments, and a `let` nothing reads
/// isn't.
#[test]
fn reach_as_kotlins_init_assignment_reachability() {
    with_stack(|| {
        let source = "
    // We don't eliminate var reassignments, so keep associated declarations.
    var hi = 0;
    hi = 1;
    // Non-var for contrast.
    let ha = 2;
";
        let program = translate_source("test", source);
        let found = reaches(&program);
        assert_eq!(reached_as(&found, Reach::Library), ["hi"]);
        assert_eq!(reached_as(&found, Reach::Unreached), ["ha"]);
    });
}

/// The program partitioned by reach ([`temper_tmpl::reach::partition`])
/// keeps every item and init statement in the part its split says, or
/// drops it where nothing reaches it; validates, so each part uses only
/// what it may (the library's parts nothing of the tests', rule M3, and
/// nothing what's dropped); round trips as text, with its spans; and
/// partitioned again, stays as it is.
fn check_partition(test: &str, p: &Program) {
    check_partition_for(test, p, |_| false);
}

/// [`check_partition`] for a backend that connects the std members
/// `connects` takes, by their keys.
fn check_partition_for(test: &str, p: &Program, connects: fn(&str) -> bool) {
    let parted = partition(p, connects);
    let reached = reach_for(p, connects);
    for (module, parted_module) in p.modules.iter().zip(&parted.modules) {
        let split = reached.split(p, module);
        let stmts = |block: Option<NodeId>| match block.map(|b| p.nodes.get(b)) {
            Some(Node::Block { stmts }) => p.nodes.list(stmts).len(),
            _ => 0,
        };
        let parted_stmts = |block: Option<NodeId>| match block.map(|b| parted.nodes.get(b)) {
            Some(Node::Block { stmts }) => parted.nodes.list(stmts).len(),
            _ => 0,
        };
        assert_eq!(parted_module.items.len(), split.items.len(), "{test}");
        assert_eq!(
            parted_stmts(Some(parted_module.init)),
            split.init.len(),
            "{test}"
        );
        assert_eq!(
            parted_module.test_items.len(),
            split.test_items.len(),
            "{test}"
        );
        assert_eq!(
            parted_stmts(parted_module.test_init),
            split.test_init.len(),
            "{test}"
        );
        let placed = [
            &split.items,
            &split.init,
            &split.test_items,
            &split.test_init,
        ]
        .iter()
        .map(|part| part.len())
        .sum::<usize>()
            + split.unreached.len();
        assert_eq!(
            placed,
            module.items.len() + stmts(Some(module.init)),
            "{test}"
        );
    }
    let problems = validate(&parted, &Profile::full());
    assert!(problems.is_empty(), "{test}: {problems:#?}");
    let full = text::write(&parted);
    let back = text::read(&full).unwrap_or_else(|e| panic!("{test}: {e}\n{full}"));
    assert_eq!(difference(&parted, &back), None, "{test}");
    assert_eq!(text::write(&back), full, "{test}");
    let again = partition(&parted, connects);
    assert_eq!(difference(&parted, &again), None, "{test}");
}
