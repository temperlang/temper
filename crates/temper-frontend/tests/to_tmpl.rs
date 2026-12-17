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
use temper_frontend::interp::run;
use temper_frontend::library::{Level, Library};
use temper_frontend::log::template;
use temper_frontend::project::load_imports;
use temper_frontend::settle::{Settled, settle};
use temper_frontend::sources::Sources;
use temper_frontend::to_tmpl::{NotYet, gaps, to_tmpl};
use temper_frontend::typing::coverage;
use temper_syntax::lex::SourceKind;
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

/// The functional tests with nullable types, `orelse`, `throw`, and
/// `panic()` that translate, as the backends' testkit lists them.
const NULLABLES: [&str; 4] = [
    "control-flow/errors",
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
/// which skip the zero check, that translate, as the backends' testkit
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
/// that panics when run, that translate, as the backends' testkit lists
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
    let errors = (library.diagnostics.iter())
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
            if ASYNC.contains(test) || NET.contains(test) {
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
        let library = temper_frontend::stdlib::library(
            &Sources::standard(),
            &temper_frontend::stdlib::MODULES,
        );
        let settled = settle(library);
        let errors: Vec<String> = (settled.library.diagnostics.iter())
            .filter(|d| d.level == temper_frontend::library::Level::Error)
            .map(|d| format!("{:?}: {}", d.span, d.message.text()))
            .collect();
        assert!(errors.is_empty(), "{errors:#?}");
    });
}

/// Each state machine's step reads its state, then sets it to `-1`
/// before anything else runs, so a step that fails stays failed: stepped
/// again, it reads `-1` and says it's done, rather than running again.
/// No Temper program can show it, since a generator's body can't throw
/// (rule F4) and `panic()` ends the program on every backend; host code
/// stepping it again could.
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
        // arithmetic on them make a divisor that can't be zero, so it's
        // `divSafe`. One that folds to 0 panics where it runs; dividing
        // never fails, so typing reports neither.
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
        let errors: Vec<String> = (settled.library.diagnostics.iter())
            .map(|d| d.message.text())
            .collect();
        assert!(errors.is_empty(), "{errors:?}");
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

/// An `await` that may throw `BrokenPromise` where nothing handles it is
/// the frontend's "Cannot throw" error, and the rest translates and
/// validates: the `await` becomes an `Error` that fails where it's
/// reached, as other code that may throw where it can't does, and one in
/// an `orelse` stays.
#[test]
fn unhandled_awaits_fail_where_reached() {
    with_stack(|| {
        let source = "
    let b = new PromiseBuilder<String>();
    async { (): GeneratorResult<Empty> extends GeneratorFn =>
      console.log(await b.promise);
    }
    async { (): GeneratorResult<Empty> extends GeneratorFn =>
      console.log(await b.promise orelse \"broken\");
    }
    b.breakPromise();
";
        let (program, errors) = translate_with_errors("awaits", source);
        assert_eq!(
            errors,
            [
                "This await may fail with BrokenPromise, but this function can't; handle it with orelse or catch, or declare `throws BrokenPromise`"
            ]
        );
        let written = text::write(&program);
        let failing = "(error(\"This await may fail with BrokenPromise";
        assert_eq!(written.matches(failing).count(), 1, "{written}");
        assert_eq!(written.matches("(await(").count(), 1, "{written}");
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

/// A value in a function's result position is typed as any other value
/// is, so it translates however it's nested (t1060): a `when`, an `if`,
/// or a block after a statement, as a `catch (e)` handler's value, a
/// `let`'s, or a statement; in an `orelse`'s fallback; over a parameter;
/// in a result `if`'s branch, a function literal's result, a block's
/// passed to a function, a `for … of`
/// body, and a nested handler; and a `Void` function's last handler.
#[test]
fn result_values_are_typed_however_nested() {
    with_stack(|| {
        let source = r#"
    export sealed interface AppError extends Error {}
    export class NotFound(public key: String) extends AppError {}
    export class Bad(public why: String) extends AppError {}
    let find(k: String): Int throws AppError {
      if (k == "n") { throw new NotFound(k) }
      if (k == "b") { throw new Bad(k) }
      0
    }
    export let catchWhenIs(k: String): Int {
      find(k) catch (e) { when (e) { is NotFound -> 1; else -> 2; } }
    }
    export let catchWhenSealed(k: String): Int {
      find(k) catch (e) { when (e) { is NotFound -> 1; is Bad -> 2; } }
    }
    export let catchWhenValue(k: String): Int {
      find(k) catch (e) { when (k) { "n" -> 1; else -> 2; } }
    }
    export let catchIf(k: String): Int {
      find(k) catch (e) { if (e is NotFound) { 1 } else { 2 } }
    }
    export let catchDo(k: String): Int {
      find(k) catch (e) { do { let t = 1; t } }
    }
    export let catchLet(k: String): Int {
      find(k) catch (e) {
        let r = when (e) { is NotFound -> 1; else -> 2; };
        r
      }
    }
    export let catchStatement(k: String): Int {
      find(k) catch (e) {
        when (e) { is NotFound -> console.log("n"); else -> console.log("o"); }
        3
      }
    }
    export let orelseWhen(k: String): Int {
      find(k) orelse when (k) { "n" -> 1; else -> 2; }
    }
    export let orelseDo(k: String): Int {
      find(k) orelse do { let t = 1; when (k) { "n" -> t; else -> 2; } }
    }
    export let paramWhen(e: AppError): Int {
      when (e) { is NotFound -> 1; else -> 2; }
    }
    export let paramAfterStatement(e: AppError): Int {
      let t = 1;
      when (e) { is NotFound -> t; else -> 2; }
    }
    export let inBranch(k: String, c: Boolean): Int {
      if (c) {
        find(k) catch (e) { when (e) { is NotFound -> 1; else -> 2; } }
      } else {
        0
      }
    }
    export let inLiteral(k: String): Int {
      let f: Supplier<Int> = fn (): Int { find(k) catch (e) { when (e) { is NotFound -> 1; else -> 2; } } };
      f() + apply { find(k) catch (e) { when (e) { is NotFound -> 10; else -> 20; } } }
    }
    export let inForOf(ks: List<String>): Int {
      var n = 0;
      for (let k of ks) {
        let v = find(k) catch (e) { when (e) { is NotFound -> 1; else -> 2; } };
        n = n * 10 + v;
      }
      n
    }
    export let nested(k: String): Int {
      find(k) catch (e) {
        find("b") catch (f) {
          when (f) { is Bad -> when (e) { is NotFound -> 1; else -> 2; }; else -> 3; }
        }
      }
    }
    let apply(f: Supplier<Int>): Int { f() }
    let check(k: String): Void throws AppError { try find(k); }
    export let voidCatch(k: String): Void {
      check(k) catch (e) { when (e) { is NotFound -> console.log("vn"); else -> console.log("vo"); } }
    }
    console.log("${catchWhenIs("n")} ${catchWhenIs("b")} ${catchWhenSealed("b")} ${catchWhenValue("n")} ${catchIf("b")} ${catchDo("n")}");
    console.log("${catchLet("n")} ${catchStatement("b")} ${orelseWhen("n")} ${orelseDo("n")} ${orelseDo("x")}");
    console.log("${paramWhen(new Bad("x"))} ${paramAfterStatement(new NotFound("x"))} ${inBranch("n", true)} ${inLiteral("b")}");
    console.log("${inForOf(["n", "b", "x"])} ${nested("n")} ${nested("b")}");
    voidCatch("n");
"#;
        let mut library = Library::new();
        library.add_file("results.temper.md", source, SourceKind::Markdown);
        load_imports(&Sources::standard(), &mut library);
        let settled = settle(library);
        let errors: Vec<String> = (settled.library.diagnostics.iter())
            .map(|d| d.message.text())
            .collect();
        assert_eq!(errors, Vec::<String>::new());
        let lib = &settled.library;
        let text = |node| lib.source_text(lib.tree.span(node)).to_string();
        let file = coverage(&settled)
            .into_iter()
            .find(|f| f.path == "results.temper.md")
            .unwrap();
        let untyped: Vec<String> = file.untyped.iter().map(|&(n, _)| text(n)).collect();
        assert_eq!(untyped, Vec::<String>::new());
        assert_eq!(gaps(&settled, "results"), Vec::new());
        let program = to_tmpl(&settled, "results").unwrap_or_else(|e| panic!("{e}"));
        let problems = validate(&program, &Profile::full());
        assert!(problems.is_empty(), "{problems:#?}");
        let ran = run(&settled, Some(1_000_000));
        assert_eq!(ran.failure, None);
        assert_eq!(
            ran.output,
            ["1 2 2 1 2 1", "o", "1 3 1 1 0", "2 1 1 22", "120 1 2", "vn",]
        );
    });
}

/// `catch` is an expression wherever `orelse` is: a callee, a receiver,
/// an argument, an operand, and in a string template; and a function
/// reference in a branch of either, or of an `if`, takes the other
/// branch's `@fun` interface, as it would where one is wanted. Each is typed, translates,
/// and runs as the same `orelse` does.
#[test]
fn catch_is_an_expression_like_orelse() {
    with_stack(|| {
        let source = r#"
    sealed interface AppError extends Error {}
    class Oops extends AppError {}
    @fun interface Mapper(x: Int): Int;
    @fun interface Runner(f: Mapper): Int;
    class Box(public n: Int) { public twice(): Int { n * 2 } }
    let pick(): Runner throws Oops { throw new Oops() }
    let fallback(f: Mapper): Int { f(1) }
    let box(): Box throws Oops { throw new Oops() }
    let num(): Int throws Oops { throw new Oops() }
    let text(): String throws Oops { throw new Oops() }
    let id(x: Int): Int { x }
    export let callee(): Int { (pick() catch (e) { fallback }) { x => x + 1 } }
    export let calleeOrelse(): Int { (pick() orelse fallback) { x => x + 1 } }
    export let receiver(): Int { (box() catch (e) { new Box(3) }).twice() }
    export let receiverOrelse(): Int { (box() orelse new Box(4)).n }
    export let getter(): Boolean { (text() catch (e) { "" }).isEmpty }
    export let argument(): Int { id(num() catch (e) { 3 }) }
    export let operand(): Int { (num() catch (e) { 4 }) + 1 }
    export let template(): String { "<${text() catch (e) { "t" }}>" }
    export let held(): Int { let r = pick() catch (e) { fallback }; r { x => x * 5 } }
    export let heldOrelse(): Int { let s = pick() orelse fallback; s { x => x * 6 } }
    let runner(): Runner { fn (f: Mapper): Int { f(2) } }
    export let first(k: Boolean): Int { let t = if (k) { fallback } else { runner() }; t { x => x * 7 } }
    console.log("${callee()} ${calleeOrelse()} ${receiver()} ${receiverOrelse()} ${getter()}");
    console.log("${argument()} ${operand()} ${template()} ${held()} ${heldOrelse()} ${first(true)} ${first(false)}");
"#;
        let mut library = Library::new();
        library.add_file("catches.temper.md", source, SourceKind::Markdown);
        load_imports(&Sources::standard(), &mut library);
        let settled = settle(library);
        let errors: Vec<String> = (settled.library.diagnostics.iter())
            .map(|d| d.message.text())
            .collect();
        assert_eq!(errors, Vec::<String>::new());
        let lib = &settled.library;
        let text = |node| lib.source_text(lib.tree.span(node)).to_string();
        let file = coverage(&settled)
            .into_iter()
            .find(|f| f.path == "catches.temper.md")
            .unwrap();
        let untyped: Vec<String> = file.untyped.iter().map(|&(n, _)| text(n)).collect();
        assert_eq!(untyped, Vec::<String>::new());
        assert_eq!(gaps(&settled, "catches"), Vec::new());
        let program = to_tmpl(&settled, "catches").unwrap_or_else(|e| panic!("{e}"));
        let problems = validate(&program, &Profile::full());
        assert!(problems.is_empty(), "{problems:#?}");
        let ran = run(&settled, Some(1_000_000));
        assert_eq!(ran.failure, None);
        assert_eq!(ran.output, ["2 2 6 4 true", "3 5 <t> 5 6 7 14"]);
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
    let errors: Vec<String> = (settled.library.diagnostics.iter())
        .filter(|d| d.level == temper_frontend::library::Level::Error)
        .map(|d| d.message.text())
        .collect();
    let program = to_tmpl(&settled, name).unwrap_or_else(|e| panic!("{e}"));
    let problems = validate(&program, &Profile::full());
    assert!(problems.is_empty(), "{problems:#?}");
    (program, errors)
}

/// A `throws` of what isn't an error type, as an undeclared `Bubble` in
/// code from before RFC 164, is typing's error to report; translation
/// goes on past it, with tmpl the validator accepts, so no backend
/// reports an internal error too (Argmas from before its migration had
/// 24 "fails with AnyValue, not an error type").
#[test]
fn undeclared_error_types_translate_past_their_errors() {
    with_stack(|| {
        let source = "
    export let parse(s: String): Int throws Bubble { s.toInt32() orelse bubble() }
    export let shown(s: String): String throws Int { \"${parse(s) orelse 0}\" }
    export let safe(s: String): Int { parse(s) orelse -1 }
";
        let (_, errors) = translate_with_errors("undeclared", source);
        assert!(
            errors
                .iter()
                .any(|e| e.starts_with("Bubble has not been declared"))
        );
        assert!(
            errors.iter().any(|e| e.contains("isn't an error type")),
            "{errors:?}"
        );
    });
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
      id(null);
      let a = id(null);
      let c: Int? = id(null);
      let d = new Box(null);
      fnj(fd, fc);
      lst(dogs, cats);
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

/// A `continue` in a `for` loop with a step (statement or value, as `x
/// ?? continue`) runs a copy of the step first ([`temper_tmpl::exits`]),
/// with its own locals (the step's `??`'s): the step appears once per
/// `continue` plus once at the body's end, also for an inner loop's, so
/// the output grows linearly with the `continue`s. A `continue` in the
/// step itself, which runs the step again on the interpreter and is the
/// one way copies could hold copies, isn't translated.
#[test]
fn continue_copies_the_step_once_per_site() {
    with_stack(|| {
        let program_for = |n: usize, step: &str| {
            let mut body = String::new();
            for k in 0..n {
                body.push_str(&format!("        let v{k} = ys[i] ?? continue;\n"));
                body.push_str(&format!("        if (v{k} < 0) {{ continue; }}\n"));
                body.push_str(&format!("        sum += v{k};\n"));
            }
            format!(
                "
    let outer(i: Int): Int? {{ if (i < 9) {{ i + 1 }} else {{ null }} }}
    let inner(j: Int): Int? {{ if (j < 9) {{ j + 1 }} else {{ null }} }}
    export let f(ys: List<Int?>): Int {{
      var sum = 0;
      for (var i = 0; i < ys.length; i = outer(i) ?? {step}) {{
{body}        for (var j = 0; j < i; j = inner(j) ?? 99) {{
          let w = ys[j] ?? continue;
          sum += w;
        }}
      }}
      sum
    }}
"
            )
        };
        let mut sizes = Vec::new();
        for n in [2, 4, 8] {
            let written = text::write(&translate_source("steps", &program_for(n, "99")));
            let calls = |f: &str| written.matches(&format!("{f}#")).count() - 1;
            assert_eq!(calls("outer"), 2 * n + 1, "{written}");
            assert_eq!(calls("inner"), 2, "{written}");
            sizes.push(written.len());
        }
        // Each doubling of the `continue`s adds about twice as much.
        let (a, b) = (sizes[1] - sizes[0], sizes[2] - sizes[1]);
        assert!(b <= 2 * a + a / 4, "{sizes:?}");
        // A `continue` in the step says it isn't covered.
        let mut library = Library::new();
        library.add_file(
            "steps.temper.md",
            &program_for(2, "continue"),
            SourceKind::Markdown,
        );
        load_imports(&Sources::standard(), &mut library);
        let why = to_tmpl(&settle(library), "steps").unwrap_err();
        assert_eq!(why.what, "continue in a for loop's step");
    });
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
export let day(): {t}Date throws {t}TemporalError {{ try new ({t}Date)(2024, 2, 29) }}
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
let { Date, TemporalError } = import(\"std/temporal\");",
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
            let errors: Vec<String> = (settled.library.diagnostics.iter())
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
      new TestReachableClass();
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

/// `x is T` and `x as T` share one rule (t1071), the frontend's
/// (`check_rtti`) and tmpl's (C3): over a grid of what's checked, from
/// `AnyValue`, a user interface, a sealed one, core's sealed
/// `StringIndexOption`, and nullable ones, for a user interface above
/// some of them, a user class, a user interface, a sealed subtype, core's classes (`StringBuilder`, and
/// `StringIndex`, checkable only from `StringIndexOption`), a generic
/// type, and `String`, each `is` is accepted exactly where its `as` is,
/// with the same errors, translating and validating.
#[test]
fn is_and_as_share_one_rule() {
    with_stack(|| {
        let decls = "
    export interface Thing {}
    export interface Named extends Thing {}
    export class Plain extends Thing {}
    export sealed interface Apple extends Thing {}
    export class Gala extends Apple {}
    export class Box<T>(public t: T) extends Thing {}
    export let box(): Box<Int> { new Box<Int>(1) }
    export let up(): Boolean { new Plain() is Thing }
";
        // What each check gives: "ok", or the start of its error.
        const ACTUALS: &str = "Type arguments cannot be introduced";
        const MAY_DOWNCAST: &str = "Types marked @mayDowncastTo(false)";
        const UNRELATED: &str = "Unrelated types cannot be targeted";
        const CORE: &str = "Connected types cannot be targeted";
        let targets = [
            "Thing",
            "Plain",
            "Named",
            "Gala",
            "StringBuilder",
            "StringIndex",
            "Box<Int>",
            "String",
        ];
        const OK: &str = "ok";
        let from_any = [OK, OK, OK, OK, CORE, CORE, ACTUALS, MAY_DOWNCAST];
        let from_thing = [OK, OK, OK, OK, UNRELATED, UNRELATED, ACTUALS, UNRELATED];
        let from_apple = [
            OK, UNRELATED, UNRELATED, OK, UNRELATED, UNRELATED, UNRELATED, UNRELATED,
        ];
        let from_option = [
            UNRELATED, UNRELATED, UNRELATED, UNRELATED, UNRELATED, OK, UNRELATED, UNRELATED,
        ];
        let sources = [
            ("AnyValue", from_any),
            ("AnyValue?", from_any),
            ("Thing", from_thing),
            ("Thing?", from_thing),
            ("Apple", from_apple),
            ("StringIndexOption", from_option),
            ("StringIndexOption?", from_option),
        ];
        let outcome = |name: &str, source: String| -> String {
            let mut library = Library::new();
            library.add_file(&format!("{name}.temper.md"), &source, SourceKind::Markdown);
            load_imports(&Sources::standard(), &mut library);
            let settled = settle(library);
            let errors: Vec<String> = (settled.library.diagnostics.iter())
                .filter(|d| d.level == temper_frontend::library::Level::Error)
                .map(|d| d.message.text())
                .collect();
            if !errors.is_empty() {
                return errors.join("; ");
            }
            let program = match to_tmpl(&settled, name) {
                Ok(program) => program,
                Err(e) => return format!("not yet: {}", e.what),
            };
            let problems = validate(&program, &Profile::full());
            // Without node numbers, which differ between `is` and `as`.
            let problems: Vec<String> = (problems.iter())
                .map(|p| format!("{:?} {}", p.rule, p.message))
                .collect();
            if problems.is_empty() {
                "ok".into()
            } else {
                problems.join("; ")
            }
        };
        let mut wrong = Vec::new();
        for (from, expected) in sources {
            for (to, want) in targets.iter().zip(expected) {
                let is = format!("{decls}    export let f(x: {from}): Boolean {{ x is {to} }}\n");
                let is = outcome("checks", is);
                let as_ = format!("{decls}    export let f(x: {from}): {to} {{ x as {to} }}\n");
                let as_ = outcome("checks", as_);
                if is != as_ || !is.starts_with(want) {
                    wrong.push(format!("{from} to {to}:\n  is {is}\n  as {as_}"));
                }
            }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    });
}

/// Settles a source with std, checks it has no errors and leaves nothing
/// untyped, and gives its tmpl, validated, and what running it logs.
fn translate_and_run(name: &str, source: &str) -> (String, Vec<String>) {
    let mut library = Library::new();
    library.add_file(&format!("{name}.temper.md"), source, SourceKind::Markdown);
    load_imports(&Sources::standard(), &mut library);
    let settled = settle(library);
    let errors: Vec<String> = (settled.library.diagnostics.iter())
        .map(|d| d.message.text())
        .collect();
    assert_eq!(errors, Vec::<String>::new());
    let lib = &settled.library;
    let file = (coverage(&settled).into_iter())
        .find(|f| f.path == format!("{name}.temper.md"))
        .unwrap();
    let untyped: Vec<&str> = (file.untyped.iter())
        .map(|&(n, _)| lib.source_text(lib.tree.span(n)))
        .collect();
    assert_eq!(untyped, Vec::<&str>::new());
    let program = to_tmpl(&settled, name).unwrap_or_else(|e| panic!("{e}"));
    let problems = validate(&program, &Profile::full());
    assert!(problems.is_empty(), "{problems:#?}");
    let ran = run(&settled, Some(1_000_000));
    assert_eq!(ran.failure, None);
    (text::write(&program), ran.output)
}

/// A module's typed `let` of a `@fun` interface, initialized by a
/// function literal, holds the interface's value, as a local one does;
/// it doesn't declare a function. An untyped one does.
#[test]
fn module_lets_of_fun_interfaces_hold_values() {
    with_stack(|| {
        let source = "
    @fun interface Mapper<T, R>(x: T): R;
    sealed interface MapError extends Error {}
    class Odd(public n: Int) extends MapError {}
    @fun interface Failing<T, E extends Error>(x: T): T throws E;
    let inc: Mapper<Int, Int> = fn (n: Int): Int { n + 1 };
    let safe: Failing<Int, Never<Error>> = fn (n: Int): Int { n * 2 };
    let even: Failing<Int, Odd> = fn (n: Int): Int throws Odd {
      if (n % 2 == 1) { throw new Odd(n) }
      n
    };
    let plain = fn (n: Int): Int { n - 1 };
    let local(): Int { let m: Mapper<Int, Int> = fn (n: Int): Int { n * 10 }; m(1) }
    console.log(\"${inc(1)} ${safe(2)} ${even(3) orelse -1} ${plain(4)} ${local()}\");
";
        let (written, output) = translate_and_run("funlets", source);
        assert_eq!(output, ["2 4 -1 3 10"]);
        // `inc` is a module `let` of `Mapper`; untyped `plain` a function.
        assert!(written.contains("let inc#"), "{written}");
        assert!(written.contains("fn plain#"), "{written}");
    });
}

/// A `[]` that an `orelse` or `catch` falls back to takes the list type
/// of the operand, as an `if`'s `[]` branch takes the other branch's,
/// wherever nothing else gives it one: a module's `let`, a local `let`,
/// and an `if`'s branch.
#[test]
fn empty_list_fallbacks_take_the_operands_type() {
    with_stack(|| {
        let source = "
    sealed interface FindError extends Error {}
    class Missing(public key: String) extends FindError {}
    let find(key: String): List<Int> throws Missing {
      if (key == \"one\") { return [1]; }
      throw new Missing(key);
    }
    let named = find(\"x\") orelse [];
    let caught = find(\"one\") orelse [];
    let fallen = [] orelse find(\"one\");
    let local(): Int { let found = find(\"y\") orelse []; found.length }
    let branch(c: Boolean): Int {
      let found = if (c) { find(\"z\") orelse [] } else { [2, 3] };
      found.length
    }
    console.log(\"${named.length} ${caught.length} ${fallen.length} ${local()} ${branch(true)} ${branch(false)}\");
";
        let (written, output) = translate_and_run("fallbacks", source);
        assert_eq!(output, ["0 1 0 0 0 2"]);
        assert!(written.contains("let named#"), "{written}");
    });
}

/// Error parameters (RFC 164) in tmpl: a function generic on its
/// callback's error keeps `throws E`, and its calls, of core's (`map`)
/// or the library's, give `E` as a type argument, what the callback may
/// fail with, or `Never<Error>` where it can't, as the validator checks.
#[test]
fn error_parameters_in_tmpl() {
    with_stack(|| {
        let outcome = |body: &str| -> String {
            let source = format!(
                "
    sealed interface AppError extends Error {{}}
    class Missing(public key: String) extends AppError {{}}
    let find(key: String): Int throws Missing {{ throw new Missing(key) }}
    let apply<E>(f: Supplier<Int, E>): Int throws E {{ try f() }}
    {body}
"
            );
            let mut library = Library::new();
            library.add_file("params.temper.md", &source, SourceKind::Markdown);
            load_imports(&Sources::standard(), &mut library);
            let settled = settle(library);
            let errors: Vec<String> = (settled.library.diagnostics.iter())
                .map(|d| d.message.text())
                .collect();
            assert_eq!(errors, Vec::<String>::new(), "{body}");
            match to_tmpl(&settled, "params") {
                Ok(program) => {
                    let problems = validate(&program, &Profile::full());
                    assert!(
                        problems.is_empty(),
                        "{problems:#?}\n{}",
                        text::write(&program)
                    );
                    let written = text::write(&program);
                    assert!(written.contains(": Int32 throws E#"), "{written}");
                    "ok".to_string()
                }
                Err(e) => e.what,
            }
        };
        let cases = [
            ("let xs = [\"a\"].map { k => try find(k) } orelse [];", "ok"),
            (
                "let n = [\"a\"].filter { k => try find(k) > 0 }.length orelse 0;",
                "ok",
            ),
            ("let n = apply { try find(\"a\") } orelse 0;", "ok"),
            ("let n = apply { 1 };", "ok"),
            ("let xs = [\"a\"].map { k => k.end };", "ok"),
            (
                "let s = [1, 2].filter { n => n > 1 }.join(\",\") { n => n.toString() };",
                "ok",
            ),
            (
                "console.log(\"${[1].join(\",\") { n => n.toString() }}\");",
                "ok",
            ),
        ];
        for (body, expected) in cases {
            assert_eq!(outcome(body), expected, "{body}");
        }
    });
}

/// A generator whose body may throw makes a `Generator<Y>`, its body in
/// a `catch` of what it declares, which throws core's `BrokenGenerator`
/// with that as its cause (RFC 164's `boundary-wrapping`), so its
/// `next()` wraps only those and a host's exception passes, on every
/// target; as a state machine, its step fails with that
/// `BrokenGenerator`, adapted by `adaptGeneratorFn`. One that can't
/// fail stays as it is.
#[test]
fn failing_generators_in_tmpl() {
    with_stack(|| {
        let source = "
    sealed interface AppError extends Error {}
    class TooBig(public n: Int) extends AppError {}
    let make(body: Supplier<Generator<Int>>): Generator<Int> { body() }
    let safe(body: Supplier<SafeGenerator<Int>>): SafeGenerator<Int> { body() }
    let g = make { (): GeneratorResult<Int> throws TooBig extends GeneratorFn =>
      yield 1;
      throw new TooBig(2);
    };
    let s = safe { (): GeneratorResult<Int> extends GeneratorFn => yield 3; };
    let ok = g.next() is ValueResult<Int> catch (e) { e.message.isEmpty };
    console.log(\"${ok} ${s.nextSafe() is ValueResult<Int>}\");
";
        let program = translate_source("generators", source);
        let written = text::write(&program);
        assert!(
            written.contains("(fn generator ~fn#") && written.contains("): Generator#"),
            "{written}"
        );
        assert!(written.contains("method next#"), "{written}");
        // The failing body's `catch` and the `next()` call's.
        assert_eq!(written.matches("(catch(").count(), 2, "{written}");
        assert!(written.contains("~caught#"), "{written}");
        assert!(written.contains(": TooBig#"), "{written}");
        assert!(written.contains("throw(new constructor#"), "{written}");
        let lowered = lower(&program, CoroutineStrategy::TranslateToRegularFunction)
            .unwrap()
            .unwrap();
        let problems = validate(&lowered, &Profile::full());
        assert!(problems.is_empty(), "{problems:#?}");
        let written = text::write(&lowered);
        assert!(written.contains("adaptGeneratorFn#"), "{written}");
        assert!(written.contains("): GeneratorResult#"), "{written}");
        assert!(written.contains("throws BrokenGenerator#"), "{written}");
    });
}

/// A type parameter's value has its bound's members, core's too: a
/// list's type parameter has `length` (t1139). (An error parameter's
/// value would too, but nothing binds one: handlers of one are errors
/// for now.)
#[test]
fn members_through_type_parameters_bounds() {
    with_stack(|| {
        let source = "
    let size<T extends Listed<Int>>(xs: T): Int { xs.length }
    console.log(\"${size([1, 2])}\");
";
        let (_, output) = translate_and_run("bounds", source);
        assert_eq!(output, ["2"]);
    });
}

/// A generic call whose callbacks throw errors of several libraries
/// solves its error parameter to their join, the set of their roots,
/// so its handler catches each root's class, never any error: here a
/// library's `Missing` and core's `ParseError`, through `map`, `orelse`
/// and `catch` alike, and a join thrown again in a handler keeps its
/// roots for the handler around it.
#[test]
fn joined_errors_keep_their_roots() {
    use temper_tmpl::{TypeId, declared_errors::handled};
    with_stack(|| {
        let source = "
    export sealed interface AppError extends Error {}
    export class Missing(public key: String) extends AppError {}
    let find(key: String): Int throws Missing { throw new Missing(key) }
    export let mapped(ks: List<String>): List<Int> {
      ks.map { k => try find(k) + try k.toInt32() } orelse []
    }
    export let caught(ks: List<String>): Int {
      ks.map { k => try find(k) + try k.toInt32() }.length catch (e) { if (e.message.isEmpty) { 0 } else { 1 } }
    }
    export let rethrown(ks: List<String>): Int {
      do { ks.map { k => try find(k) + try k.toInt32() }.length catch (e) { throw e } } orelse -1
    }
";
        let mut library = Library::new();
        library.add_file("joined.temper.md", source, SourceKind::Markdown);
        load_imports(&Sources::standard(), &mut library);
        let settled = settle(library);
        let errors: Vec<String> = (settled.library.diagnostics.iter())
            .map(|d| d.message.text())
            .collect();
        assert!(errors.is_empty(), "{errors:?}");
        let program = to_tmpl(&settled, "joined").unwrap();
        assert!(validate(&program, &Profile::full()).is_empty());
        let named = |name: &str| {
            (program.decls.ids())
                .find(|&d| program.name(d) == name)
                .map(|d| program.decls.get(d).ty)
                .unwrap()
        };
        let roots = vec![named("AppError"), named("CoreError")];
        let handlers: Vec<Vec<TypeId>> = (0..program.nodes.len() as u32)
            .map(NodeId)
            .filter_map(|n| match program.nodes.get(n) {
                Node::OrElse { body, .. } | Node::Catch { body, .. } => {
                    Some(handled(&program, body))
                }
                _ => None,
            })
            .collect();
        assert_eq!(handlers, vec![roots; 4]);
    });
}
