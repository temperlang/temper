//! Settle loop tests over the cases in `tests/settle/*.cases`.
//!
//! The cases have the format described in temper-syntax's
//! `tests/common/mod.rs`, with a `--- settled` line before the expected
//! output: the settled tree and diagnostics as `print::write_settled`
//! writes them, then what running it logs, as `log` lines, and how it
//! failed, if it did.
//!
//! - `cases_settle_as_expected` checks each case. To accept new or
//!   changed output, run with `UPDATE_SNAPSHOTS=1` and review the diff.
//! - `cases_with_std_settle_as_expected` checks the cases in
//!   `tests/settle-std/`, with std loaded, by their diagnostics and runs
//!   only.
//! - `mutated_inputs_settle` settles randomly edited copies of these cases
//!   and of temper-syntax's grammar cases, and checks that settling never
//!   panics (nor fails the debug check that no step read a node rewritten
//!   later), finishes within its step budget, gives the same result twice,
//!   and that running the result never panics. Set `SETTLE_FUZZ_SEED` and
//!   `SETTLE_FUZZ_ROUNDS` (edits per case) to vary it, and
//!   `SETTLE_FUZZ_DIR` to add the Temper files under a directory, such as
//!   Kotlin Temper's functional tests.

#[path = "../../temper-syntax/tests/common/mod.rs"]
mod common;

use common::{Rng, case_files, check_cases, env_number, mutate};
use temper_frontend::interp::{run, run_tests};
use temper_frontend::library::{Level, Library, Message};
use temper_frontend::print::write_settled;
use temper_frontend::project::{load_imports, source_kind};
use temper_frontend::settle::settle;
use temper_frontend::sources::{Source, Sources};
use temper_frontend::to_tmpl::to_tmpl;
use temper_frontend::typing::{Resolved, coverage};
use temper_syntax::lex::SourceKind;
use temper_syntax::tree::{NodeId, NodeKind};
use temper_tmpl::{Profile, validate};

/// The settled tree, diagnostics and run of a source.
fn settled(input: &str, kind: SourceKind, fuel: u64) -> (String, bool) {
    let mut library = Library::new();
    library.add_file("test.temper", input, kind);
    let settled = settle(library);
    let out_of_steps = settled
        .library
        .diagnostics
        .iter()
        .any(|d| matches!(d.message, Message::OutOfSteps(_)));
    let mut text = String::new();
    write_settled(&settled, 80, &mut text);
    let run = run(&settled, Some(fuel));
    for line in run.output {
        text.push_str(&format!("log {line}\n"));
    }
    if let Some(failure) = run.failure {
        text.push_str(&format!("{failure}\n"));
    }
    (text, out_of_steps)
}

/// Runs a test on a thread with room for the interpreter's recursion.
fn with_stack(test: impl FnOnce() + Send + 'static) {
    std::thread::Builder::new()
        .stack_size(64 << 20)
        .spawn(test)
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn cases_settle_as_expected() {
    with_stack(|| {
        check_cases("tests/settle", "settled", |case| {
            settled(&case.input, case.kind, 1_000_000).0
        })
    });
}

/// The diagnostics and run of a source with std loaded, as `@json` needs
/// `std/json`: not the settled trees, which would show all of std's.
fn settled_with_std(input: &str, kind: SourceKind) -> String {
    let mut library = Library::new();
    library.add_file("test.temper", input, kind);
    load_imports(&Sources::standard(), &mut library);
    let settled = settle(library);
    let mut text = String::new();
    temper_frontend::print::write_quoted_diagnostics(&settled, &mut text);
    let run = run(&settled, Some(1_000_000));
    for line in run.output {
        text.push_str(&format!("log {line}\n"));
    }
    if let Some(failure) = run.failure {
        text.push_str(&format!("{failure}\n"));
    }
    text
}

/// The cases in `tests/settle-std/*.cases`, as [`settled_with_std`]
/// gives them.
#[test]
fn cases_with_std_settle_as_expected() {
    with_stack(|| {
        check_cases("tests/settle-std", "settled", |case| {
            settled_with_std(&case.input, case.kind)
        })
    });
}

/// Cases that settle without errors but whose tmpl the validator rejects,
/// each a gap still open: a local assigned on every path but not a `var`
/// in tmpl (R6), a bodiless `@connected` function's optional parameter
/// (T1), and an `await` in an async block whose function can't bubble
/// (F4).
const KNOWN_TMPL_PROBLEMS: [&str; 3] = [
    "locals assigned on every path, as Kotlin Temper's UseBeforeInit accepts them",
    "a bodiless connected function runs only if the interpreter has it",
    "async blocks run after the top level, in order",
];

/// What tmpl's translation stops at where typing left a type or a call
/// unknown.
const UNTYPED: [&str; 2] = [
    "an expression of unknown type",
    "a call typing didn't resolve",
];

/// A backstop for checks that give up: each case in `tests/settle/` that
/// settles without errors and translates gives tmpl the validator
/// accepts, so a type error the frontend misses, which tmpl's checks
/// find, fails here, not in a backend; and none stops translation where
/// typing left something unknown.
#[test]
fn accepted_cases_validate_in_tmpl() {
    with_stack(|| {
        let (mut checked, mut failures) = (0, Vec::new());
        for (_, cases) in case_files("tests/settle", "settled") {
            for case in cases {
                let mut library = Library::new();
                library.add_file("test.temper", &case.input, case.kind);
                let settled = settle(library);
                let diagnostics = &settled.library.diagnostics;
                if diagnostics.iter().any(|d| d.level == Level::Error) {
                    continue;
                }
                let program = match to_tmpl(&settled, "test") {
                    Ok(program) => program,
                    // What typing left unknown, which the frontend reports
                    // in an error-free library (t1679), never stops it.
                    Err(e) if UNTYPED.contains(&e.what.as_str()) => {
                        failures.push(format!("{}: {}: {e:?}", case.file, case.name));
                        continue;
                    }
                    Err(_) => continue,
                };
                checked += 1;
                let problems = validate(&program, &Profile::full());
                if !problems.is_empty() && !KNOWN_TMPL_PROBLEMS.contains(&case.name.as_str()) {
                    failures.push(format!("{}: {}: {problems:?}", case.file, case.name));
                }
            }
        }
        assert!(checked >= 50, "only {checked} cases checked");
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    });
}

/// Core holds to the rules it sets for every library: an interface's
/// methods, which implementations may override, aren't generic ("Illegal
/// type parameter"). Kotlin Temper exempts core; tempest doesn't, so
/// core's generic list and map helpers (`map<O>`, `reduceFrom<O>`,
/// `toListWith<T>` and their kin) are `@extension` functions. And its
/// fields are set, but for the `content` fields that backends' own code
/// sets, which only core may leave unset. Settled as a library, as an
/// editor reads core's file, core reports nothing at all. Its bodiless
/// `@connected` declarations of builtins, as `if` or `panic`, declare
/// nothing, so its own code names the builtins; only those with Temper
/// bodies of their own are core's names.
#[test]
fn core_keeps_the_rules_it_sets() {
    with_stack(|| {
        let mut library = Library::new();
        for (path, text) in temper_frontend::corelib::SOURCES {
            library.add_file(&format!("core/{path}"), text, source_kind(path));
        }
        let settled = settle(library);
        let found: Vec<String> = (settled.library.diagnostics.iter())
            .map(|d| {
                let (file, at) = settled.library.locate(d.span.start);
                let file = &settled.library.files[file.0 as usize];
                let line = file.parsed.source()[..at as usize].lines().count();
                format!("{} line {line}: {}", file.path, d.message.text())
            })
            .collect();
        assert_eq!(found, Vec::<String>::new());
        let builtins = temper_frontend::builtins::BUILTINS;
        let scope = settled.modules[0].scope;
        let mut declared: Vec<&str> = (settled.scopes.get(scope).names.iter())
            .map(|&(name, _)| settled.library.names.get(name))
            .filter(|name| builtins.iter().any(|(n, _)| n == name))
            .collect();
        declared.sort();
        assert_eq!(
            declared,
            ["console", "doneResult", "empty", "getConsole", "ignore"]
        );
    });
}

/// In core, a bodiless `@connected` declaration documents a builtin the
/// frontend supplies, so one whose name is no builtin's is a mistake, as
/// a misspelling, not a declaration of a value core never sets.
#[test]
fn core_connects_only_builtins() {
    with_stack(|| {
        let mut library = Library::new();
        library.core_root = Some("lib/core".into());
        let sources = temper_frontend::corelib::SOURCES;
        for (i, (path, text)) in sources.iter().enumerate() {
            let mut text = text.to_string();
            if i + 1 == sources.len() {
                text.push_str("\n    /** A typo. */\n    @connected\n    export let pancik;\n");
            }
            library.add_file(&format!("lib/core/{path}"), &text, source_kind(path));
        }
        let settled = settle(library);
        let found: Vec<String> = (settled.library.diagnostics.iter())
            .map(|d| d.message.text())
            .collect();
        assert_eq!(
            found,
            ["Core's @connected pancik has no body, but no builtin is named pancik"]
        );
    });
}

/// An imported function passed where a `@fun` interface is wanted, as
/// `filter`'s `Predicate<Int>`, is a reference like a local one (F5
/// `target-typed-values`), so it takes that interface; held untyped,
/// it's an import's binding.
#[test]
fn imported_function_passed_to_filter() {
    with_stack(|| {
        let mut library = Library::new();
        let main = "let { isPos } = import(\"./lib/\");\n\
                    let kept = [1, -2, 3].filter(isPos);\n\
                    let p: Predicate<Int> = isPos;\n\
                    console.log(\"${kept.length} ${p(-1)}\");";
        library.add_file("app/main.temper", main, SourceKind::Standalone);
        let lib = "export let isPos(x: Int): Boolean { x > 0 }";
        library.add_file("app/lib/lib.temper", lib, SourceKind::Standalone);
        let settled = settle(library);
        let messages: Vec<String> = (settled.library.diagnostics.iter())
            .map(|d| d.message.text())
            .collect();
        assert_eq!(messages, Vec::<String>::new());
        let run = run(&settled, Some(1_000_000));
        assert_eq!(
            (run.output, run.failure),
            (vec!["2 false".to_string()], None)
        );
    });
}

/// Imports between modules, which the cases' single files can't show.
#[test]
fn imports_across_modules() {
    with_stack(|| {
        let mut library = Library::new();
        let main = "let { twice, C as D } = import(\"./lib/\");\nlet n = 1;\n\
                    console.log(\"${twice(n)} ${new D(3).n}\");\nlet { hidden } = import(\"./lib\");\nlet { z } = import(\"./nope\");";
        library.add_file("app/main.temper", main, SourceKind::Standalone);
        assert_eq!(library.missing_imports(), ["app/lib", "app/nope"]);
        // `n` here is its own; the importer's is another.
        let lib = "export let twice(x: Int): Int { x * n }\nlet n = 2;\nlet hidden = 0;\n\
                   export class C(public n: Int) {}\nconsole.log(\"lib\");";
        library.add_file("app/lib/lib.temper", lib, SourceKind::Standalone);
        assert!(library.missing_imports() == ["app/nope"]);
        let settled = settle(library);
        let messages: Vec<String> = settled
            .library
            .diagnostics
            .iter()
            .map(|d| d.message.text())
            .collect();
        assert_eq!(
            messages,
            [
                "./lib does not export symbol hidden",
                "Import of ./nope failed"
            ]
        );
        let run = run(&settled, Some(1_000_000));
        assert_eq!(
            (run.output, run.failure.as_deref()),
            (
                vec!["lib".to_string(), "2 3".into()],
                Some("Failed: ./lib does not export symbol hidden")
            )
        );
    });
}

/// Namespaces of user modules: a module's top level that it doesn't
/// export isn't a member, and two modules can't each be the other's
/// namespace: a cycle of imports fails, as one of destructurings does
/// (`imports.rs`).
#[test]
fn namespaces_across_modules() {
    with_stack(|| {
        let mut library = Library::new();
        let a = "let b = import(\"../b\");\nlet hidden = 3;\n\
                 export let fa(): Int { 1 }\nexport let ga(): Int { b.fb() + hidden }";
        library.add_file("app/a/a.temper", a, SourceKind::Standalone);
        let b = "let a = import(\"../a\");\nexport let fb(): Int { a.fa() + 10 }";
        library.add_file("app/b/b.temper", b, SourceKind::Standalone);
        let main = "let a = import(\"./a\");\nlet h = a.hidden;\nlet g = a.fa();";
        library.add_file("app/main.temper", main, SourceKind::Standalone);
        let settled = settle(library);
        let messages: Vec<String> = (settled.library.diagnostics.iter())
            .filter(|d| d.level == temper_frontend::library::Level::Error)
            .map(|d| d.message.text())
            .collect();
        assert_eq!(
            messages,
            [
                "Import of ../b failed",
                "b has not been declared",
                "./a does not export symbol hidden"
            ]
        );
    });
}

/// An `@extension("isPal")` imported from another module, under its own
/// name or another, answers to `s.isPal()` there, which becomes a call of
/// the import; a module that doesn't import it gets "No member" (the
/// audit's probe: once, any file's text mentioning `@extension` turned
/// the check off for the whole library).
#[test]
fn imported_extensions_called_where_imported() {
    with_stack(|| {
        let mut library = Library::new();
        let lib =
            "@extension(\"isPal\")\nexport let stringIsPal(s: String): Boolean { s == \"aba\" }";
        library.add_file("app/lib/lib.temper", lib, SourceKind::Standalone);
        let main = "let { stringIsPal } = import(\"./lib/\");\n\
                    let f(s: String): Boolean { s.isPal() }\n\
                    console.log(f(\"aba\").toString());";
        library.add_file("app/main.temper", main, SourceKind::Standalone);
        let renamed = "let { stringIsPal as pal } = import(\"../lib/\");\n\
                       export let h(s: String): Boolean { s.isPal() }";
        library.add_file(
            "app/renamed/renamed.temper",
            renamed,
            SourceKind::Standalone,
        );
        let other = "let g(s: String): Boolean { s.isPal() }";
        library.add_file("app/other/other.temper", other, SourceKind::Standalone);
        let settled = settle(library);
        let errors: Vec<(String, String)> = (settled.library.diagnostics.iter())
            .filter(|d| d.level == Level::Error)
            .map(|d| {
                let file = settled.library.locate(d.span.start).0;
                let path = &settled.library.files[file.0 as usize].path;
                (path.clone(), d.message.text())
            })
            .collect();
        assert_eq!(
            errors,
            [(
                "app/other/other.temper".to_string(),
                "No member isPal in String".to_string()
            )]
        );
        let mut text = String::new();
        write_settled(&settled, 80, &mut text);
        // Main's import is a second `stringIsPal`, after lib's export.
        assert!(text.contains("(Call stringIsPal~2 "), "{text}");
        assert!(text.contains("(Call pal "), "{text}");
        let run = run(&settled, Some(1_000_000));
        assert!(run.output.contains(&"true".to_string()), "{:?}", run.output);
    });
}

/// A generic function without a body, as host code implements a
/// `@connected` one, declares its type parameters as a bodied one does,
/// in std or another library module alike: they're usable in its
/// parameters, result, and bounds, and a call from another module is
/// solved from its arguments, reporting just what the bodied twin does.
#[test]
fn bodiless_generic_functions_across_modules() {
    with_stack(|| {
        let errors = |body: &str| {
            let mut library = Library::new();
            let main = "let { firstOf } = import(\"std/gen\");\n\
                        let { mapAll, pick, Dog } = import(\"./lib/\");\n\
                        export let f(xs: List<Int>): Void {\n\
                        \x20 let a: Int = firstOf(xs);\n\
                        \x20 let b: String = firstOf(xs);\n\
                        \x20 let c: List<String> = mapAll(xs) { (x): String => x.toString() };\n\
                        \x20 let d: Dog = pick(new Dog());\n\
                        \x20 pick(1);\n\
                        }";
            library.add_file("app/main.temper", main, SourceKind::Standalone);
            let std = format!("@connected\nexport let firstOf<T>(xs: List<T>): T{body}");
            let lib = format!(
                "export interface Animal {{}}\nexport class Dog extends Animal {{}}\n\
                 @connected\nexport let mapAll<T, O>(xs: List<T>, transform: Mapper<T, O>): List<O>{body}\n\
                 @connected\nexport let pick<T extends Animal>(x: T): T{body}"
            );
            let std = [("gen/gen.temper", std.as_str())];
            let app = [("app/lib/lib.temper", lib.as_str())];
            let sources = Sources::new()
                .mount("-std-", Source::memory(&std))
                .mount("", Source::memory(&app));
            load_imports(&sources, &mut library);
            let settled = settle(library);
            (settled.library.diagnostics.iter())
                .map(|d| {
                    let file = settled.library.locate(d.span.start).0;
                    let path = &settled.library.files[file.0 as usize].path;
                    format!("{path}: {}", d.message.text())
                })
                .collect::<Vec<_>>()
        };
        let expected = [
            "app/main.temper: Cannot assign to String from Int32",
            "app/main.temper: Type formal <T extends Animal> cannot bind to Int32 which does not fit upper bounds [Animal]",
        ];
        assert_eq!(errors(" { panic() }"), expected, "with bodies");
        assert_eq!(errors(";"), expected, "without bodies");
    });
}

/// `std/…` imports, under `-std-`, and `...`, which imports every export
/// not named otherwise.
#[test]
fn std_imports_and_spread() {
    with_stack(|| {
        let mut library = Library::new();
        let main = "let { ... } = import(\"std/m\");\nlet { a as b, ... } = import(\"./n\");\n\
                    console.log(\"${a} ${c2} ${b} ${d}\");";
        library.add_file("app/main.temper", main, SourceKind::Standalone);
        assert_eq!(library.missing_imports(), ["-std-/m", "app/n"]);
        // Std modules import each other relatively.
        let std = [
            (
                "m/m.temper",
                "export let a = 1;\nlet { c } = import(\"../o\");\nexport let c2 = c;",
            ),
            ("o/o.temper", "export let c = 3;"),
        ];
        let app = [(
            "app/n/n.temper",
            "export let a = 2;\nexport let d = 4;\nlet hidden = 5;",
        )];
        let sources = Sources::new()
            .mount("-std-", Source::memory(&std))
            .mount("", Source::memory(&app));
        load_imports(&sources, &mut library);
        assert!(library.missing_imports().is_empty());
        let settled = settle(library);
        assert!(settled.library.diagnostics.is_empty());
        // `a` is std/m's, as n's is named and renamed.
        let run = run(&settled, Some(1_000_000));
        assert_eq!(
            (run.output, run.failure),
            (vec!["1 3 2 4".to_string()], None)
        );
        // Std built in has no `m` module.
        let mut library = Library::new();
        library.add_file(
            "main.temper",
            "let { a } = import(\"std/m\");",
            SourceKind::Standalone,
        );
        assert_eq!(library.missing_imports(), ["-std-/m"]);
        load_imports(&Sources::memory(&[]), &mut library);
        let messages: Vec<String> = settle(library)
            .library
            .diagnostics
            .iter()
            .map(|d| d.message.text())
            .collect();
        assert_eq!(messages, ["Import of std/m failed"]);
    });
}

/// The errors a library settles with, each with the source text it
/// points at.
fn errors_at(library: Library) -> Vec<(String, String)> {
    let settled = settle(library);
    let library = &settled.library;
    (library.diagnostics.iter())
        .filter(|d| d.level == Level::Error)
        .map(|d| (d.message.text(), library.source_text(d.span).to_string()))
        .collect()
}

/// A module's top level is one scope, but not ordered like a block:
/// declarations are reordered, and merged across the module's files, so
/// unlike a block's `let x = f(x)`, there's no rule a reader could follow
/// for which `x` a use means. So a second declaration of a name there is
/// an error. (In a block or function body, a redeclaration is fine, and
/// visible after its initializer: `names.cases`. In the REPL, each input
/// may mask an earlier one's: `repl/basics.cases`.)
#[test]
fn top_level_names_declared_twice_are_errors() {
    with_stack(|| {
        let mut library = Library::new();
        let main = "let x = 1;\nlet f(): Int { x }\nlet x = 2;\nconsole.log(f().toString());";
        library.add_file("main.temper", main, SourceKind::Standalone);
        let errors = errors_at(library);
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert_eq!(errors[0].1, "x", "{errors:?}");
    });
}

/// [`top_level_names_declared_twice_are_errors`], across a directory
/// module's files, `.temper` and `.temper.md`, as when a test file
/// declares a helper with the name of one in the code it tests.
#[test]
fn top_level_names_declared_twice_across_files_are_errors() {
    with_stack(|| {
        let mut library = Library::new();
        let code = "export let greeting = \"hi\";\nexport let greet(): String { greeting }";
        library.add_file("app/lib/greet.temper", code, SourceKind::Standalone);
        let doc = "# Greeting\n\nA friendlier greeting.\n\n    let greeting = \"hello\";\n";
        library.add_file("app/lib/friendly.temper.md", doc, SourceKind::Markdown);
        let errors = errors_at(library);
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert_eq!(errors[0].1, "greeting", "{errors:?}");
    });
}

/// [`top_level_names_declared_twice_are_errors`], where one of the two
/// is an import: an imported name is declared in the module's scope too.
#[test]
fn top_level_names_that_redeclare_imports_are_errors() {
    with_stack(|| {
        let mut library = Library::new();
        let main = "let { twice } = import(\"./lib\");\nlet twice(x: Int): Int { x + x }\n\
                    console.log(twice(2).toString());";
        library.add_file("app/main.temper", main, SourceKind::Standalone);
        let lib = "export let twice(x: Int): Int { x * 2 }";
        library.add_file("app/lib/lib.temper", lib, SourceKind::Standalone);
        let errors = errors_at(library);
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert_eq!(errors[0].1, "twice", "{errors:?}");
    });
}

/// Two files of a module may each import the same export under the same
/// name, each saying what it needs: both mean the same thing. Importing
/// two different exports under one name is still an error.
#[test]
fn files_may_import_the_same_export() {
    with_stack(|| {
        let mut library = Library::new();
        let lib =
            "export let twice(x: Int): Int { x * 2 }\nexport let thrice(x: Int): Int { x * 3 }";
        library.add_file("app/lib/lib.temper", lib, SourceKind::Standalone);
        let a = "let { twice } = import(\"../lib\");\nexport let a = twice(1);";
        library.add_file("app/main/a.temper", a, SourceKind::Standalone);
        let b = "let { twice } = import(\"../lib\");\nexport let b = twice(2);\n\
                 console.log(\"${a} ${b}\");";
        library.add_file("app/main/b.temper", b, SourceKind::Standalone);
        let settled = settle(library);
        let errors: Vec<String> = (settled.library.diagnostics.iter())
            .filter(|d| d.level == Level::Error)
            .map(|d| d.message.text())
            .collect();
        assert_eq!(errors, Vec::<String>::new());
        let run = run(&settled, Some(1_000_000));
        assert_eq!((run.output, run.failure), (vec!["2 4".to_string()], None));

        let mut library = Library::new();
        library.add_file("app/lib/lib.temper", lib, SourceKind::Standalone);
        let a = "let { twice as f } = import(\"../lib\");";
        library.add_file("app/main/a.temper", a, SourceKind::Standalone);
        let b = "let { thrice as f } = import(\"../lib\");";
        library.add_file("app/main/b.temper", b, SourceKind::Standalone);
        let errors = errors_at(library);
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert_eq!(errors[0].1, "f", "{errors:?}");
    });
}

/// A module namespace, `let a = import("../a")`, is a top-level name
/// too: another namespace of another module, or a top-level declaration,
/// of the same name is an error, either way round. Two files naming the
/// same module under the same name mean the same thing.
#[test]
fn namespaces_conflict_with_other_top_levels() {
    with_stack(|| {
        let errors = |files: &[(&str, &str)]| {
            let mut library = Library::new();
            library.add_file(
                "app/a/a.temper",
                "export let x = 1;",
                SourceKind::Standalone,
            );
            library.add_file(
                "app/b/b.temper",
                "export let y = 2;",
                SourceKind::Standalone,
            );
            for (path, text) in files {
                library.add_file(path, text, SourceKind::Standalone);
            }
            errors_at(library)
        };
        let two_modules = errors(&[
            ("app/main/one.temper", "let ns = import(\"../a\");"),
            ("app/main/two.temper", "let ns = import(\"../b\");"),
        ]);
        assert_eq!(two_modules.len(), 1, "{two_modules:?}");
        assert_eq!(two_modules[0].1, "ns", "{two_modules:?}");
        for main in [
            "let ns = 1;\nlet ns = import(\"../a\");",
            "let ns = import(\"../a\");\nlet ns = 1;",
        ] {
            let found = errors(&[("app/main/main.temper", main)]);
            assert_eq!(found.len(), 1, "{main}: {found:?}");
            assert_eq!(found[0].1, "ns", "{main}: {found:?}");
        }
        let same_module = errors(&[
            (
                "app/main/one.temper",
                "let ns = import(\"../a\");\nexport let p = ns.x;",
            ),
            (
                "app/main/two.temper",
                "let ns = import(\"../a\");\nexport let q = ns.x;",
            ),
        ]);
        assert_eq!(same_module, Vec::<(String, String)>::new());
    });
}

/// A library of `app/m`, exporting a sealed interface `Foo` and a
/// function `other`, `app/m2`, exporting a class `Foo`, `app/m3`,
/// exporting a class `Foo` and a function `other`, and the files given,
/// in their order, for the wildcard import tests: its errors, each with
/// the text it points at, what running it logs, and the kinds of the
/// top-level declarations of `Foo` in its settled `app/n` module: a
/// `Let` for an import, a `Class` for an interface or class.
fn wildcard_case(files: &[(&str, &str)]) -> (Vec<(String, String)>, Vec<String>, Vec<NodeKind>) {
    wildcard_case_of(files, "Foo")
}

/// [`wildcard_case`], with the declarations of `name`.
fn wildcard_case_of(
    files: &[(&str, &str)],
    name: &str,
) -> (Vec<(String, String)>, Vec<String>, Vec<NodeKind>) {
    let mut library = Library::new();
    let m = "export sealed interface Foo {}\nexport class FooA() extends Foo {}\n\
             export let other(): String { \"m\" }";
    library.add_file("app/m/m.temper", m, SourceKind::Standalone);
    let m2 = "export class Foo(public y: Int) {}";
    library.add_file("app/m2/m2.temper", m2, SourceKind::Standalone);
    let m3 = "export class Foo() {}\nexport let other(): String { \"m3\" }";
    library.add_file("app/m3/m3.temper", m3, SourceKind::Standalone);
    for (path, text) in files {
        library.add_file(path, text, source_kind(path));
    }
    let settled = settle(library);
    let lib = &settled.library;
    let errors = (lib.diagnostics.iter())
        .filter(|d| d.level == Level::Error)
        .map(|d| (d.message.text(), lib.source_text(d.span).to_string()))
        .collect();
    let named_foo = lib.names.find(name);
    let declared = (lib.files.iter())
        .filter(|f| f.path.starts_with("app/n/"))
        .flat_map(|f| lib.tree.children(f.root).to_vec())
        .filter(|&s| matches!(lib.tree.kind(s), NodeKind::Let | NodeKind::Class))
        .filter(|&s| lib.name(lib.tree.children(s)[0]) == named_foo)
        .map(|s| lib.tree.kind(s))
        .collect();
    let output = run(&settled, Some(1_000_000)).output;
    (errors, output, declared)
}

/// Any explicit declaration of a name at a module's top level, in any of
/// its files, beats a wildcard import's, `let { ... } = import(…)`,
/// without an error, whichever file or statement comes first: the
/// module's own declaration, a named import, or a namespace. The
/// wildcard's declaration is dropped, so backends see one `Foo` (t2106:
/// the module's own sealed `Foo` lost to `../m`'s, which `Bar` then
/// couldn't extend).
#[test]
fn explicit_names_beat_wildcard_imports() {
    with_stack(|| {
        let own = "export sealed interface Foo {}\nexport class Bar(public x: Int) extends Foo {}";
        let wild = "let { ... } = import(\"../m\");\nexport let make(): Foo { new Bar(1) }\n\
                    console.log(other());";
        let clean = |files: &[(&str, &str)], kind: NodeKind| {
            let (errors, output, declared) = wildcard_case(files);
            assert_eq!(errors, Vec::<(String, String)>::new(), "{files:?}");
            assert_eq!(declared, [kind], "{files:?}");
            output
        };
        // The module's own declaration, in another file, either order.
        let m = vec!["m".to_string()];
        assert_eq!(
            clean(
                &[("app/n/a.temper", own), ("app/n/b.temper", wild)],
                NodeKind::Class
            ),
            m
        );
        assert_eq!(
            clean(
                &[("app/n/b.temper", wild), ("app/n/a.temper", own)],
                NodeKind::Class
            ),
            m
        );
        // In a Markdown file.
        let md = format!("# Own\n\n    {}\n", own.replace('\n', "\n    "));
        assert_eq!(
            clean(
                &[("app/n/a.temper.md", &md), ("app/n/b.temper", wild)],
                NodeKind::Class
            ),
            m
        );
        // And in the same file, before or after the import.
        let after = format!("{wild}\n{own}");
        let before = format!("{own}\n{wild}");
        assert_eq!(clean(&[("app/n/n.temper", &after)], NodeKind::Class), m);
        assert_eq!(clean(&[("app/n/n.temper", &before)], NodeKind::Class), m);
        // A named import, in another file or the same one.
        let named = "let { Foo } = import(\"../m2\");";
        let use_it = "let { ... } = import(\"../m\");\n\
                      console.log(\"${new Foo(5).y} ${other()}\");";
        let five = vec!["5 m".to_string()];
        assert_eq!(
            clean(
                &[("app/n/a.temper", named), ("app/n/b.temper", use_it)],
                NodeKind::Let
            ),
            five
        );
        assert_eq!(
            clean(
                &[("app/n/b.temper", use_it), ("app/n/a.temper", named)],
                NodeKind::Let
            ),
            five
        );
        assert_eq!(
            clean(
                &[("app/n/n.temper", &format!("{use_it}\n{named}"))],
                NodeKind::Let
            ),
            five
        );
        // A named import renamed to the wildcard's name: one `other`,
        // the named import's.
        let renamed = "let { FooA as other } = import(\"../m\");\n\
                       let { ... } = import(\"../m\");\nlet f: Foo = new other();\n\
                       console.log(\"renamed\");";
        let (errors, output, declared) = wildcard_case_of(&[("app/n/n.temper", renamed)], "other");
        assert_eq!(errors, Vec::<(String, String)>::new());
        assert_eq!(output, ["renamed"]);
        assert_eq!(declared, [NodeKind::Let]);
        // A namespace, which leaves no `other` declared, in either order,
        // in one file or two.
        let wild = "let { ... } = import(\"../m\");";
        let ns = "let other = import(\"../m2\");\nconsole.log(\"${new other.Foo(2).y}\");";
        let one = |a: &str, b: &str| vec![("app/n/n.temper".to_string(), format!("{a}\n{b}"))];
        let two = |a: &str, b: &str| {
            vec![
                ("app/n/a.temper".to_string(), a.to_string()),
                ("app/n/b.temper".to_string(), b.to_string()),
            ]
        };
        for files in [one(wild, ns), one(ns, wild), two(wild, ns), two(ns, wild)] {
            let files: Vec<(&str, &str)> = (files.iter())
                .map(|(p, t)| (p.as_str(), t.as_str()))
                .collect();
            let (errors, output, declared) = wildcard_case_of(&files, "other");
            assert_eq!(errors, Vec::<(String, String)>::new(), "{files:?}");
            assert_eq!(output, ["2"], "{files:?}");
            assert_eq!(declared, Vec::<NodeKind>::new(), "{files:?}");
        }
    });
}

/// A module's own class beats a wildcard import's of the same name for
/// an object literal without a class, too, which finds its class by the
/// names its constructor takes.
#[test]
fn own_classes_beat_wildcard_imports_for_object_literals() {
    with_stack(|| {
        let own = "class Foo(public y: Int) { public get tag(): String { \"own\" } }";
        let wild = "let { ... } = import(\"../m2\");";
        let uses = "let p = { y: 4 };\nconsole.log(\"${p.y} ${p.tag}\");";
        for text in [
            format!("{own}\n{wild}\n{uses}"),
            format!("{wild}\n{own}\n{uses}"),
        ] {
            let (errors, output, declared) = wildcard_case(&[("app/n/n.temper", &text)]);
            assert_eq!(errors, Vec::<(String, String)>::new(), "{text}");
            assert_eq!(output, ["4 own"], "{text}");
            assert_eq!(declared, [NodeKind::Class], "{text}");
        }
    });
}

/// Every order of three files, a wildcard import, uses, and the module's
/// own declaration, means the module's own `Foo`, in a top-level
/// initializer, a function body, a type annotation, `extends`, and `is`.
#[test]
fn own_names_beat_wildcards_in_any_file_order() {
    with_stack(|| {
        let wild = "let { ... } = import(\"../m\");";
        let uses = "export class Bar() extends Foo {}\nlet b: Foo = new Bar();\n\
                    let isFoo(x: AnyValue): Boolean { x is Foo }\n\
                    let made(): Foo { new Bar() }\n\
                    console.log(\"${isFoo(b)} ${made() is Bar} ${other()}\");";
        let own = "export sealed interface Foo {}";
        let texts = [wild, uses, own];
        for order in [
            [0, 1, 2],
            [0, 2, 1],
            [1, 0, 2],
            [1, 2, 0],
            [2, 0, 1],
            [2, 1, 0],
        ] {
            let paths = ["app/n/a.temper", "app/n/b.temper", "app/n/c.temper"];
            let files: Vec<(&str, &str)> = paths.into_iter().zip(order.map(|i| texts[i])).collect();
            let (errors, output, declared) = wildcard_case(&files);
            assert_eq!(errors, Vec::<(String, String)>::new(), "{files:?}");
            assert_eq!(output, ["true true m"], "{files:?}");
            assert_eq!(declared, [NodeKind::Class], "{files:?}");
        }
    });
}

/// Two wildcard imports that bring different exports under one name are
/// an error only where the name is used, naming both modules; unused,
/// the name is harmless. Two that bring the same export, as when two
/// files each import a module whole, mean the same thing.
#[test]
fn wildcard_imports_of_one_name_clash_where_used() {
    with_stack(|| {
        let both = "let { ... } = import(\"../m\");\nlet { ... } = import(\"../m2\");";
        let used = format!("{both}\nexport let f(x: Foo): String {{ other() }}");
        let (errors, _, _) = wildcard_case(&[("app/n/n.temper", &used)]);
        let message = "Foo is imported by `let { ... }` from both ../m and ../m2; \
                       import it by name, or declare it, to say which";
        assert_eq!(errors, [(message.to_string(), "Foo".to_string())]);
        // In two files, the use in a third.
        let (errors, _, _) = wildcard_case(&[
            ("app/n/a.temper", "let { ... } = import(\"../m\");"),
            ("app/n/b.temper", "let { ... } = import(\"../m2\");"),
            ("app/n/c.temper", "export let g(): Foo? { null }"),
        ]);
        assert_eq!(errors, [(message.to_string(), "Foo".to_string())]);
        // Unused, only `other`, which just ../m brings.
        let unused = format!("{both}\nconsole.log(other());");
        let (errors, output, declared) = wildcard_case(&[("app/n/n.temper", &unused)]);
        assert_eq!(errors, Vec::<(String, String)>::new());
        assert_eq!(
            (output, declared),
            (vec!["m".to_string()], vec![NodeKind::Let])
        );
        // The same module whole in two files.
        let (errors, output, declared) = wildcard_case(&[
            ("app/n/a.temper", "let { ... } = import(\"../m2\");"),
            (
                "app/n/b.temper",
                "let { ... } = import(\"../m2\");\nconsole.log(new Foo(3).y.toString());",
            ),
        ]);
        assert_eq!(errors, Vec::<(String, String)>::new());
        assert_eq!(
            (output, declared),
            (vec!["3".to_string()], vec![NodeKind::Let])
        );
    });
}

/// More on two wildcard imports of different exports under one name:
/// an explicit name settles it, wherever it is; uses anywhere else are
/// errors, each, in any position, whichever file they're in; a local or
/// parameter of the name shadows it; one module under two spellings, or
/// a module whose own name beats its wildcard, brings one export.
#[test]
fn wildcard_ambiguity_where_used() {
    with_stack(|| {
        let none = Vec::<(String, String)>::new;
        let both = "let { ... } = import(\"../m\");\nlet { ... } = import(\"../m2\");";
        let message = |paths: &str, name: &str| {
            format!(
                "{name} is imported by `let {{ ... }}` from {paths}; \
                 import it by name, or declare it, to say which"
            )
        };
        let m_m2 = message("both ../m and ../m2", "Foo");
        // Settled by an own declaration, or a named import, in another
        // file, before or after.
        let use_it = "console.log(new Foo(7).y.toString());";
        for explicit in [
            "class Foo(public y: Int) {}",
            "let { Foo } = import(\"../m2\");",
        ] {
            for files in [
                [("app/n/a.temper", explicit), ("app/n/b.temper", both)],
                [("app/n/a.temper", both), ("app/n/b.temper", explicit)],
            ] {
                let mut files = files.to_vec();
                files.push(("app/n/c.temper", use_it));
                let (errors, output, _) = wildcard_case(&files);
                assert_eq!(errors, none(), "{files:?}");
                assert_eq!(output, ["7"], "{files:?}");
            }
        }
        // A use before the second wildcard in file order, and a use only
        // in a body, in a file before both.
        let early = "let { ... } = import(\"../m\");\nlet g: Foo? = null;\n\
                     let { ... } = import(\"../m2\");";
        let (errors, _, _) = wildcard_case(&[("app/n/n.temper", early)]);
        assert_eq!(errors, [(m_m2.clone(), "Foo".to_string())]);
        let (errors, _, _) = wildcard_case(&[
            ("app/n/a.temper", "let g(): Void { let f: Foo? = null; }"),
            ("app/n/b.temper", "let { ... } = import(\"../m\");"),
            ("app/n/c.temper", "let { ... } = import(\"../m2\");"),
        ]);
        assert_eq!(errors, [(m_m2.clone(), "Foo".to_string())]);
        // In value position, each use: a call and `new`.
        let m_m3 = |name: &str| message("both ../m3 and ../m", name);
        let values = "let { ... } = import(\"../m3\");\nlet { ... } = import(\"../m\");\n\
                      let a = other();\nlet g(): String { other() }\n\
                      let { ... } = import(\"../m2\");\nlet f(): Void { new Foo(); }";
        let (errors, _, _) = wildcard_case(&[("app/n/n.temper", values)]);
        let other = (m_m3("other"), "other".to_string());
        let foo = message("../m3, ../m, and ../m2", "Foo");
        assert_eq!(
            errors,
            [other.clone(), other, (foo, "Foo".to_string())],
            "{values}"
        );
        // `extends` and `is`, with nothing following from either `Foo`,
        // which is then no type at all, rather than the first module's.
        let (errors, _, _) = wildcard_case(&[(
            "app/n/n.temper",
            &format!(
                "{both}\nclass Z() extends Foo {{}}\nlet t(x: AnyValue): Boolean {{ x is Foo }}"
            ),
        )]);
        let foo = (m_m2.clone(), "Foo".to_string());
        assert_eq!(errors, [foo.clone(), foo]);
        // Locals and parameters of the name shadow it.
        let shadowed = "let { ... } = import(\"../m\");\nlet { ... } = import(\"../m3\");\n\
                        let f(other: Int): Int { other + 1 }\n\
                        let g(): Int { let other = 2; other }\n\
                        console.log(\"${f(1)} ${g()}\");";
        let (errors, output, _) = wildcard_case(&[("app/n/n.temper", shadowed)]);
        assert_eq!((errors, output), (none(), vec!["2 2".to_string()]));
        // One module under two spellings.
        let spelled = "let { ... } = import(\"../m\");\nlet { ... } = import(\"../../app/m\");\n\
                       console.log(other());";
        let (errors, output, declared) = wildcard_case_of(&[("app/n/n.temper", spelled)], "other");
        assert_eq!(errors, none());
        assert_eq!(
            (output, declared),
            (vec!["m".to_string()], vec![NodeKind::Let])
        );
        // Named once each in the error, under its first spelling.
        let spelled = "let { ... } = import(\"../m2\");\nlet { ... } = import(\"../m\");\n\
                       let { ... } = import(\"../../app/m\");\nlet g: Foo? = null;";
        let (errors, _, _) = wildcard_case(&[("app/n/n.temper", spelled)]);
        let m2_m = message("both ../m2 and ../m", "Foo");
        assert_eq!(errors, [(m2_m, "Foo".to_string())]);
        // A module whose own `other` beats its wildcard of `m`'s: `n`
        // whole gets `r`'s, but `m` whole too is ambiguous.
        let r = (
            "app/r/r.temper",
            "let { ... } = import(\"../m\");\nexport let other(): String { \"r\" }",
        );
        let chained = "let { ... } = import(\"../r\");\nconsole.log(other());";
        let (errors, output, _) = wildcard_case(&[r, ("app/n/n.temper", chained)]);
        assert_eq!((errors, output), (none(), vec!["r".to_string()]));
        let chained = format!("let {{ ... }} = import(\"../m\");\n{chained}");
        let (errors, _, _) = wildcard_case(&[r, ("app/n/n.temper", &chained)]);
        let message = message("both ../m and ../r", "other");
        assert_eq!(errors, [(message, "other".to_string())]);
    });
}

/// Two wildcard imports of different exports under one name are
/// ambiguous where the name is used indirectly too: an instance
/// extension's call, `x.name()`, and an object literal without a class
/// whose names only that class's constructor takes. An explicit name
/// still settles each.
#[test]
fn wildcard_ambiguity_without_the_name_written() {
    with_stack(|| {
        let none = Vec::<(String, String)>::new;
        let message = |paths: &str, name: &str| {
            format!(
                "{name} is imported by `let {{ ... }}` from {paths}; \
                 import it by name, or declare it, to say which"
            )
        };
        let shout = |tag: &str| {
            format!(
                "@extension(\"shout\")\nexport let shout(s: String): String {{ \"{tag} ${{s}}\" }}"
            )
        };
        let (e1, e2) = (shout("e1"), shout("e2"));
        let extensions = [("app/e1/e1.temper", &e1[..]), ("app/e2/e2.temper", &e2[..])];
        let both = "let { ... } = import(\"../e1\");\nlet { ... } = import(\"../e2\");";
        let called = format!("{both}\nconsole.log(\"x\".shout());");
        let (errors, _, _) =
            wildcard_case(&[extensions[0], extensions[1], ("app/n/n.temper", &called)]);
        let e1_e2 = message("both ../e1 and ../e2", "shout");
        assert_eq!(errors, [(e1_e2, "shout".to_string())]);
        let named = format!("let {{ shout }} = import(\"../e2\");\n{called}");
        let (errors, output, _) =
            wildcard_case(&[extensions[0], extensions[1], ("app/n/n.temper", &named)]);
        assert_eq!((errors, output), (none(), vec!["e2 x".to_string()]));
        // An object literal, `m2`'s `Foo` and `q`'s each taking `y`.
        let q = ("app/q/q.temper", "export class Foo(public y: Int) {}");
        let literal = "let o = { y: 1 };\nconsole.log(o.y.toString());";
        for (first, second) in [("m2", "q"), ("q", "m2")] {
            let text = format!(
                "let {{ ... }} = import(\"../{first}\");\n\
                 let {{ ... }} = import(\"../{second}\");\n{literal}"
            );
            let (errors, _, _) = wildcard_case(&[q, ("app/n/n.temper", &text)]);
            let paths = format!("both ../{first} and ../{second}");
            assert_eq!(
                errors,
                [(message(&paths, "Foo"), "{ y: 1 }".to_string())],
                "{text}"
            );
        }
        // With the type written, the error is the type's alone.
        let typed = "let { ... } = import(\"../m2\");\nlet { ... } = import(\"../q\");\n\
                     let o: Foo = { y: 1 };";
        let (errors, _, _) = wildcard_case(&[q, ("app/n/n.temper", typed)]);
        let m2_q = message("both ../m2 and ../q", "Foo");
        assert_eq!(errors, [(m2_q, "Foo".to_string())]);
        let settled =
            format!("let {{ Foo }} = import(\"../q\");\n{typed}\nconsole.log(o.y.toString());");
        let (errors, output, _) = wildcard_case(&[q, ("app/n/n.temper", &settled)]);
        assert_eq!((errors, output), (none(), vec!["1".to_string()]));
    });
}

/// Explicit names that clash stay errors, as
/// [`top_level_names_declared_twice_are_errors`] has them, with a
/// wildcard import beside them or not: two named imports of different
/// exports, and a declaration and a named import, across files.
#[test]
fn explicit_names_still_clash_beside_wildcards() {
    with_stack(|| {
        for files in [
            [
                ("app/n/a.temper", "let { Foo } = import(\"../m\");"),
                ("app/n/b.temper", "let { Foo } = import(\"../m2\");"),
            ],
            [
                ("app/n/a.temper", "let { Foo } = import(\"../m\");"),
                ("app/n/b.temper", "export class Foo {}"),
            ],
        ] {
            for wild in [false, true] {
                let mut files = files.to_vec();
                if wild {
                    files.push(("app/n/c.temper", "let { ... } = import(\"../m2\");"));
                }
                let (errors, _, _) = wildcard_case(&files);
                let message = "Foo is already declared in this module".to_string();
                assert_eq!(errors, [(message, "Foo".to_string())], "{files:?}");
            }
        }
    });
}

/// `test` and `assert`, over a small stand-in for std's `testing`, and
/// running the tests after the program.
#[test]
fn tests_and_asserts() {
    with_stack(|| {
        let mut library = Library::new();
        let main = "test(\"one ${n}\") { assert(n == 2); assert(n > 2) }\nlet n = 1;\n\
                    test(\"two\") { t => helper(t); assert(false) { \"no\" } }\n\
                    let helper(test: Test): Void { assert(n != 1) }\nlet f(x: Int): Void { assert(true) }\nconsole.log(\"ran\");";
        library.add_file("main.temper", main, SourceKind::Standalone);
        assert_eq!(library.missing_imports(), ["-std-/testing"]);
        let testing = "export class Test {\n\
                         public assert(ok: Boolean, message: Supplier<String>): Void { if (!ok) { messages.add(message()) } }\n\
                         public messages: ListBuilder<String> = new ListBuilder<String>();\n}\n\
                       @fun export interface TestFun(test: Test): Void throws Bubble;\n\
                       export let runTestCases(cases: List<Pair<String, TestFun>>): String {\n\
                         cases.map { (c): String => let t = new Test(); let f = c.value; f(t) orelse void; \"${c.key}: ${t.messages.join(\", \") { it => it }}\" }\n\
                           .join(\"\\n\") { it => it }\n}";
        library.add_file(
            "-std-/testing/testing.temper",
            testing,
            SourceKind::Standalone,
        );
        let settled = settle(library);
        let messages: Vec<String> = settled
            .library
            .diagnostics
            .iter()
            .map(|d| d.message.text())
            .collect();
        assert_eq!(messages, ["Invalid block content"]);
        let run = run(&settled, Some(1_000_000));
        assert_eq!((run.output, run.failure), (vec!["ran".to_string()], None));
        let run = run_tests(&settled, Some(1_000_000));
        let expected = [
            "ran",
            "one 1: expected n == (2) not (1), expected n > 2",
            "two: expected n != 1, no",
        ];
        assert_eq!(
            (run.output, run.failure),
            (expected.map(String::from).to_vec(), None)
        );
    });
}

/// Regex literals, which build std's regex objects, over a small stand-in
/// for std's `regex` whose objects describe themselves.
#[test]
fn regex_literals() {
    with_stack(|| {
        let mut library = Library::new();
        let main = "let x = \"-\";\nconsole.log(rgx\"a${x}b+^(?n=c)\");\nlet bad = /a{2,1}/;";
        library.add_file("main.temper", main, SourceKind::Standalone);
        assert_eq!(library.missing_imports(), ["-std-/regex"]);
        let regex = "export interface RegexNode { public compiled(): String { this.toString() } }\n\
                     export class CodePoints(public value: String) extends RegexNode { public toString(): String { \"'${value}'\" } }\n\
                     export class Sequence(public items: List<RegexNode>) extends RegexNode {\n\
                       public toString(): String { \"seq(${items.join(\", \") { it => it.toString() }})\" }\n}\n\
                     export class Repeat(public item: RegexNode, public min: Int, public max: Int?, public reluctant: Boolean) extends RegexNode {\n\
                       public toString(): String { \"rep(${item}, ${min}, ${max ?? -1}, ${reluctant})\" }\n}\n\
                     export class Capture(public name: String, public item: RegexNode) extends RegexNode {\n\
                       public toString(): String { \"cap(${name}, ${item})\" }\n}\n\
                     class B extends RegexNode { public toString(): String { \"^\" } }\nexport let Begin: RegexNode = new B();";
        library.add_file("-std-/regex/regex.temper", regex, SourceKind::Standalone);
        let settled = settle(library);
        let messages: Vec<String> = settled
            .library
            .diagnostics
            .iter()
            .map(|d| d.message.text())
            .collect();
        assert_eq!(
            messages,
            ["Invalid regex: at position 6: quantifier has min greater than max"]
        );
        let run = run(&settled, Some(1_000_000));
        let expected = "seq('a-', rep('b', 1, -1, false), ^, cap(n, 'c'))";
        let failure = Some(
            "Failed: Invalid regex: at position 6: quantifier has min greater than max".to_string(),
        );
        assert_eq!(
            (run.output, run.failure),
            (vec![expected.to_string()], failure)
        );
    });
}

/// A function literal, and a reference to a declared function or method,
/// takes the `@fun` interface its place wants as its type, where it fits,
/// as tmpl will need; a declared function keeps its function type
/// (docs/internals/detail/03-typing-rules.md, "Fun interfaces").
#[test]
fn fun_values_take_their_interface() {
    with_stack(|| {
        let mut library = Library::new();
        let main = "@fun interface Pred(x: Int): Boolean;\n\
                    let isPos(x: Int): Boolean { x > 0 }\n\
                    let keep(p: Pred): Boolean { p(1) }\n\
                    class K {\n  public big(x: Int): Boolean { x > 9 }\n  public pick(): Pred { big }\n}\n\
                    let p: Pred = isPos;\n\
                    let q: Pred? = fn (x) { x > 1 };\n\
                    let r = keep(isPos) && keep { x => x > 2 };\n\
                    let s: Pred = new K().big;";
        library.add_file("main.temper", main, SourceKind::Standalone);
        let settled = settle(library);
        let messages: Vec<String> = (settled.library.diagnostics.iter())
            .map(|d| d.message.text())
            .collect();
        assert_eq!(messages, Vec::<String>::new());
        let (lib, typing) = (&settled.library, &settled.typing);
        let class_name = |b| lib.names.get(settled.scopes.symbol(b).name).to_string();
        let mut found = Vec::new();
        for i in 0..lib.tree.len() as u32 {
            let node = NodeId(i);
            let kind = lib.tree.kind(node);
            let is_fn_value = kind == NodeKind::Fn
                || (kind == NodeKind::RightName
                    && matches!(lib.source_text(lib.tree.span(node)), "isPos" | "big"));
            if let Some(t) = typing.expr(node).filter(|_| is_fn_value) {
                let text = lib.source_text(lib.tree.span(node));
                let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
                found.push(format!("{text}: {}", typing.types.display(t, &class_name)));
            }
        }
        found.sort();
        assert_eq!(
            found,
            [
                // Members' functions are typed too, for tmpl.
                "@fun interface Pred(x: Int): Boolean: fn (Int32): Boolean",
                "big(x: Int): Boolean { x > 9 }: fn (Int32): Boolean",
                "big: Pred",
                "fn (x) { x > 1 }: Pred",
                "isPos: Pred",
                "isPos: Pred",
                "let isPos(x: Int): Boolean { x > 0 }: fn (Int32): Boolean",
                "let keep(p: Pred): Boolean { p(1) }: fn (Pred): Boolean",
                "pick(): Pred { big }: fn: Pred",
                "{ x => x > 2 }: Pred",
            ]
        );
    });
}

/// Typing records what each call, operator, and member read resolves to,
/// for tmpl's translation (docs/internals/detail/03-typing-rules.md,
/// "Resolutions"): a declaration, the `eq` that `@auto("==")` makes, a builtin
/// by its key, a null check, or a call of a function value; and notes an `==`
/// with nothing to call but identity.
#[test]
fn calls_resolve_to_what_they_call() {
    with_stack(|| {
        let mut library = Library::new();
        let main = "class Loose(public n: Int) {\n\
                    \x20 @operator(\"==\") public eq(other: Loose): Boolean { n == other.n }\n\
                    \x20 @operator(\"<=>\") public compareTo(other: Loose): Int { n <=> other.n }\n\
                    \x20 public twice(): Int { n * 2 }\n\
                    }\n\
                    interface Named {\n\
                    \x20 public name: String;\n\
                    \x20 @operator(\"==\") public same(other: Named): Boolean { name == other.name }\n\
                    }\n\
                    class Dog(public name: String) extends Named {}\n\
                    @auto(\"==\") class P(public x: Int) {}\n\
                    let same<T>(a: T, b: T): Boolean { a == b }\n\
                    let apply(f: Mapper<Int, Int>): Int { f(1) }\n\
                    let a = new Loose(1);\n\
                    let s: String? = \"s\";\n\
                    let ls = [1, 2];\n\
                    console.log(\"${a == a} ${a < a} ${new Dog(\"r\") == new Dog(\"r\")} ${new P(1) != new P(2)}\");\n\
                    console.log(\"${s == null} ${s == \"t\"} ${1.5 < 2.0} ${-a.twice()} ${a.n}\");\n\
                    console.log(\"${ls[0]} ${ls.length} ${\"x\".toInt32() orelse 0} ${apply { x => x }}\");";
        library.add_file("main.temper", main, SourceKind::Standalone);
        let settled = settle(library);
        let messages: Vec<String> = (settled.library.diagnostics.iter())
            .map(|d| d.message.text())
            .collect();
        assert_eq!(messages, Vec::<String>::new());
        let (lib, typing) = (&settled.library, &settled.typing);
        let decl_name = |d: NodeId| {
            let name = lib.tree.children(d)[0];
            lib.source_text(lib.tree.span(name)).to_string()
        };
        let mut found = Vec::new();
        for i in 0..lib.tree.len() as u32 {
            let node = NodeId(i);
            let text = lib.source_text(lib.tree.span(node));
            let what = match (typing.resolved(node), typing.identity_eq(node)) {
                (Some(Resolved::Decl(d)), _) => format!("decl {}", decl_name(*d)),
                (Some(Resolved::Builtin(key)), _) => key.clone(),
                (Some(Resolved::NullCheck), _) => "null check".into(),
                (Some(Resolved::Value), _) => "value".into(),
                (None, Some(why)) => format!("identity: {why}"),
                (None, None) => continue,
            };
            let text = match text.find('(') {
                _ if what == "String.cat" => "a template",
                Some(i) if text.starts_with("console.log") => &text[..i],
                _ => text,
            };
            found.push(format!("{text}: {what}"));
        }
        found.sort();
        found.dedup();
        assert_eq!(
            found,
            [
                "\"x\".toInt32(): String.toInt32",
                "-a.twice(): Int32.neg",
                "1.5 < 2.0: Float64.lt",
                "[1, 2]: list",
                "a < a: decl compareTo",
                "a == a: decl eq",
                "a == b: identity: type parameter",
                "a template: String.cat",
                "a.n: decl n",
                "a.twice(): decl twice",
                "apply { x => x }: decl apply",
                "auto(\"==\"): Int32.eq",
                "auto(\"==\"): decl x",
                "console.log: console.log",
                "f(1): value",
                "ls.length: List.length",
                "ls[0]: List.get",
                "n * 2: Int32.mul",
                "n <=> other.n: Int32.cmp",
                "n == other.n: Int32.eq",
                "name == other.name: String.eq",
                "new Dog(\"r\") == new Dog(\"r\"): decl same",
                "new Dog(\"r\"): decl Dog",
                "new Loose(1): decl Loose",
                "new P(1) != new P(2): decl auto(\"==\")",
                "new P(1): decl P",
                "new P(2): decl P",
                "other.n: decl n",
                "other.name: decl name",
                "s == \"t\": String.eq",
                "s == null: null check",
            ]
        );
    });
}

/// Every expression gets a type, and every call a resolution, in code
/// like the functional tests' (docs/internals/detail/03-typing-rules.md, "Every
/// expression typed"): `console.log`, tags, builtin types' constructors, solved
/// from arguments, type arguments, or the type wanted, through an alias too,
/// fields typed by their initializers, `for … of` variables, a type parameter's
/// members, `i++`, `doPure`, a block that returns, `empty()`, string indices, a
/// generic function, one called with only type arguments, and tests, one
/// asserting a nullable list is null with its own message (the message `assert`
/// makes would show the list, which has no `toString`).
#[test]
fn every_expression_is_typed() {
    with_stack(|| {
        let mut library = Library::new();
        let main = "interface I { public x: Int; }\n\
                    class P(public x: Int) extends I {\n  public static origin = new P(0);\n}\n\
                    let leastX<T extends I>(a: T, b: T): T { if (a.x < b.x) { a } else { b } }\n\
                    let Names = ListBuilder<String>;\n\
                    let digit(c: Int): Int {\n\
                    \x20 let d = if (c >= char'0') { c - char'0' } else { return -1; };\n\
                    \x20 d\n}\n\
                    let b = new ListBuilder<Int>();\n\
                    let c: ListBuilder<String> = new ListBuilder();\n\
                    let n = new Names();\n\
                    let p = new Pair(1, \"a\");\n\
                    var i = 0;\n\
                    for (let x of [1, 2]) { b.add(x); i++; }\n\
                    let pure = doPure { b.toList() };\n\
                    let e = empty();\n\
                    let s = \"ab\";\n\
                    let j = s.next(String.begin);\n\
                    console.log(\"${leastX(P.origin, new P(1)).x} ${digit(char'7')} ${raw\"\\d\"} ${p.key}\");\n\
                    console.log(\"${c.length} ${n.length} ${pure.length} ${e == e} ${j < s.end}\");\n\
                    let none: List<Int>? = null;\n\
                    let mk<T>(): ListBuilder<T> { new ListBuilder<T>() }\n\
                    let made = mk<String>();\n\
                    test(\"adds\") { assert(i == 2) }\n\
                    test(\"none\") { assert(none == null) { \"none isn't null\" } }";
        library.add_file("main.temper", main, SourceKind::Standalone);
        load_imports(&Sources::standard(), &mut library);
        let settled = settle(library);
        let messages: Vec<String> = (settled.library.diagnostics.iter())
            .map(|d| d.message.text())
            .collect();
        assert_eq!(messages, Vec::<String>::new());
        let lib = &settled.library;
        let text = |node: NodeId| lib.source_text(lib.tree.span(node)).to_string();
        let file = coverage(&settled)
            .into_iter()
            .find(|f| f.path == "main.temper")
            .unwrap();
        let untyped: Vec<String> = file.untyped.iter().map(|&(n, _)| text(n)).collect();
        let unresolved: Vec<String> = file.unresolved.iter().map(|&(n, _)| text(n)).collect();
        assert_eq!((untyped, unresolved), (Vec::new(), Vec::new()));
        assert!(file.exprs > 100, "{} expressions", file.exprs);
        let run = run_tests(&settled, Some(10_000_000));
        assert_eq!(run.failure, None);
        assert_eq!(run.output[0], "0 7 \\d 1");
        assert_eq!(run.output[1], "0 0 2 true true");
    });
}

/// std `net`'s `sendRequest`, over a small stand-in for std's `net`,
/// against a local server that answers one request, echoing it. Without
/// the `net` feature, the promise breaks, saying why.
#[test]
fn net_requests() {
    with_stack(|| {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        let port = listener.local_addr().unwrap().port();
        let mut library = Library::new();
        library.test_server_port = Some(port.into());
        let main = "let { send, NetResponse } = import(\"std/net\");\n\
                    let p = send(\"http://127.0.0.1:${testServerPort}/echo\");\n\
                    console.log(\"sent\");\n\
                    async { (): GeneratorResult<Empty> extends GeneratorFn =>\n\
                      let r = await p;\n\
                      let body = (await r.bodyContent) ?? \"none\";\n\
                      console.log(\"${r.status} ${r.contentType ?? \"none\"} ${r is NetResponse}: ${body}\");\n\
                    }";
        library.add_file("main.temper", main, SourceKind::Standalone);
        let net = "@connected\n\
                   let sendRequest(url: String, method: String, bodyContent: String?, bodyMimeType: String?): Promise<NetResponse>;\n\
                   export let send(url: String): Promise<NetResponse> { sendRequest(url, \"POST\", \"[]\", \"application/json\") }\n\
                   @connected export interface NetResponse {\n\
                     @connected get status(): Int;\n\
                     @connected get contentType(): String?;\n\
                     @connected get bodyContent(): Promise<String?>;\n\
                   }";
        library.add_file("-std-/net/net.temper", net, SourceKind::Standalone);
        let settled = settle(library);
        // Typing knows what `await p` gives, so `r is NetResponse` is
        // only informed of, as Kotlin Temper does.
        let messages: Vec<&Message> = (settled.library.diagnostics.iter())
            .map(|d| &d.message)
            .collect();
        assert_eq!(
            messages,
            [&Message::UnnecessaryRttiCheck(
                "NetResponse".into(),
                "NetResponse".into()
            )]
        );
        let server = cfg!(feature = "net").then(|| std::thread::spawn(move || echo_once(listener)));
        let run = run(&settled, Some(1_000_000));
        let (output, failure) = if cfg!(feature = "net") {
            let echo = "201 text/plain true: POST /echo HTTP/1.1, application/json, []";
            (vec!["sent", echo], None)
        } else {
            (vec!["sent"], Some("Failed: web client not supported here"))
        };
        let output: Vec<String> = output.into_iter().map(String::from).collect();
        assert_eq!((run.output, run.failure.as_deref()), (output, failure));
        if let Some(server) = server {
            server.join().unwrap();
        }
    });
}

/// Answers one HTTP request with 201 and, as text, its request line,
/// content type and body.
fn echo_once(listener: std::net::TcpListener) {
    use std::io::{BufRead, BufReader, Read, Write};
    let (stream, _) = listener.accept().unwrap();
    let mut reader = BufReader::new(stream);
    let mut lines = Vec::new();
    loop {
        let mut line = String::new();
        reader.read_line(&mut line).unwrap();
        match line.trim_end() {
            "" => break,
            line => lines.push(line.to_string()),
        }
    }
    let header = |name: &str| {
        lines.iter().find_map(|l| {
            let (key, value) = l.split_once(':')?;
            key.eq_ignore_ascii_case(name)
                .then(|| value.trim().to_string())
        })
    };
    let length = header("content-length").map_or(0, |n| n.parse().unwrap());
    let mut body = vec![0; length];
    reader.read_exact(&mut body).unwrap();
    let kind = header("content-type").unwrap_or_default();
    let echo = format!("{}, {kind}, {}", lines[0], String::from_utf8_lossy(&body));
    let response = format!(
        "HTTP/1.1 201 Created\r\nContent-Type: text/plain\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{echo}",
        echo.len()
    );
    reader.get_mut().write_all(response.as_bytes()).unwrap();
}

/// Pieces that matter to the settle loop, on top of the lexer's.
#[rustfmt::skip]
const SETTLE_PIECES: &[&str] = &[
    "let ", "var ", "let f(x: Int): Int { x }\n", "if (x) {", "} else {", "} else if (y) {", "while (",
    "for (var i = 0; i < 3; ++i) {", "break;", "continue;", "break outer;", "outer: ", "return ",
    "x", "f(", "=", "+=", "++", "--", "fn (", "=>", "do {", "} orelse ", "bubble()", "${",
    "console.log(", "@var ", "&&", "||", ";", "{", "}", "(", ")", "\n", "yield ", " extends GeneratorFn",
    ".next()", "await ", "async { (): GeneratorResult<Empty> extends GeneratorFn => ", "new PromiseBuilder<Int>()", ".promise",
    ".complete(1)", ".breakPromise()", "@connected ",
];

/// One missing or extra bracket is one local error: every diagnostic is
/// on the broken lines, and the later `h`, whose body has the wrong type,
/// is still typed. Each case is the source, the broken lines (from 1), and
/// the bracket error's text.
#[test]
fn bracket_recovery_stays_local() {
    const LATER: &str = "let h(): Int { \"s\" }\n";
    let cases: &[(&str, (usize, usize), &str)] = &[
        // The playground's case: one `)` deleted from a method.
        (
            "export class Stack<T> {\n  private items: ListBuilder<T> = new ListBuilder<T>();\n  \
             public push(item: T: Void { items.add(item); }\n  \
             public get size(): Int { items.length }\n}\n",
            (3, 3),
            "Expected `)` to close the `(` on line 3",
        ),
        // Parameter lists.
        (
            "class C {\n  public f(a: Int,\n    b: Int: Int {\n    a + b\n  }\n  \
             public g(): Int { 1 }\n}\n",
            (2, 3),
            "Expected `)` to close the `(` on line 2",
        ),
        (
            "class C {\n  public pop(: Int {\n    1\n  }\n}\n",
            (2, 2),
            "Expected `)` to close the `(` on line 2",
        ),
        (
            "let f(a: Int)): Int { a }\n",
            (1, 1),
            "Close bracket matches no open bracket",
        ),
        // Calls.
        (
            "let f(): Int {\n  let x = g(1, 2;\n  x\n}\nlet g(a: Int, b: Int): Int { a }\n",
            (2, 2),
            "Expected `)` to close the `(` on line 2",
        ),
        (
            "let f(): Int {\n  let x = g(1, 2));\n  x\n}\nlet g(a: Int, b: Int): Int { a }\n",
            (2, 2),
            "Close bracket matches no open bracket",
        ),
        (
            "let f(): Int {\n  var t = 0;\n  for (var i = 0; i < 3; ++i {\n    t += i;\n  }\n  t\n}\n",
            (3, 3),
            "Expected `)` to close the `(` on line 3",
        ),
        // Blocks.
        (
            "class C {\n  public f(): Int {\n    1\n  public g(): Int { 2 }\n}\n",
            (2, 3),
            "Expected `}` to close the `{` on line 2",
        ),
        (
            "let f(): Int {\n  if (true) {\n    1\n  } else {\n    2\n}\n",
            (4, 5),
            "Expected `}` to close the `{` on line 4",
        ),
        (
            "class C {\n  public f(): Int { 1 }\n",
            (1, 2),
            "Expected `}` to close the `{` on line 1",
        ),
        (
            "let f(): Int {\n  1\n}}\n",
            (3, 3),
            "Close bracket matches no open bracket",
        ),
        // List literals.
        (
            "let f(): List<Int> {\n  let x = [1, 2;\n  x\n}\n",
            (2, 2),
            "Expected `]` to close the `[` on line 2",
        ),
        (
            "let f(): List<Int> { [1, 2]] }\n",
            (1, 1),
            "Close bracket matches no open bracket",
        ),
        // Strings with interpolation.
        (
            "let f(x: Int): String { \"a${x.toString(}b\" }\n",
            (1, 1),
            "Expected `)` to close the `(` on line 1",
        ),
        (
            "let f(x: Int): String { \"a${x.toString())}b\" }\n",
            (1, 1),
            "Close bracket matches no open bracket",
        ),
        // Type arguments, and `<` as less-than without spaces: still an
        // error, as Kotlin rejects it, with a hint.
        (
            "let f(xs: List<Int): Int { 1 }\n",
            (1, 1),
            "`<` isn't closed: add `>`",
        ),
        (
            "let f(a: Int, b: Int): Boolean { a<b }\n",
            (1, 1),
            "`<` isn't closed: add `>`, or write `a < b` with spaces for less-than",
        ),
        (
            "let f(a: Int, b: Int): Int { if (a<b) { 1 } else { 2 } }\n",
            (1, 1),
            "`<` isn't closed: add `>`, or write `a < b` with spaces for less-than",
        ),
        (
            "let a = 1; let b = 2;\nlet x = a<b;\nlet y = a > b;\n",
            (2, 2),
            "`<` isn't closed: add `>`, or write `a < b` with spaces for less-than",
        ),
    ];
    for &(broken, (first, last), expected) in cases {
        let source = format!("{broken}{LATER}");
        let later = source.lines().count();
        let mut library = Library::new();
        library.add_file("test.temper", &source, SourceKind::Standalone);
        let settled = settle(library);
        let found: Vec<(usize, String)> = (settled.library.diagnostics.iter())
            .map(|d| {
                let line = 1 + source[..d.span.start as usize].matches('\n').count();
                (line, d.message.text())
            })
            .collect();
        let context = format!("{source}\n{found:#?}");
        assert!(
            found.iter().any(|(_, m)| m == expected),
            "missing {expected:?}: {context}"
        );
        for (line, message) in &found {
            let local = (first..=last).contains(line);
            let typed = *line == later && message == "Cannot assign to Int32 from String";
            assert!(local || typed, "not local: {line}: {message}: {context}");
        }
        assert!(
            found.iter().any(|(line, _)| *line == later),
            "later declaration not typed: {context}"
        );
        assert!(
            (settled.library.diagnostics.iter()).all(|d| d.level == Level::Error),
            "{context}"
        );
    }
}

/// Operands side by side with no operator between them, as in `cents 100`
/// for `cents % 100`, are one error, at the stray operand, and the
/// statement is kept: a declaration is still declared, with the first
/// operand's type, so later uses of it are no errors. Each case is the
/// source, the stray's text, and the error's text.
#[test]
fn missing_operator_keeps_the_statement() {
    let cases: &[(&str, &str, &str)] = &[
        // The playground's case.
        (
            "let cents = 1234;\nlet part = cents  100;\nlet more = part + 1;\n\
             console.log(\"${part} ${more}\");\n",
            "100",
            "Expected an operator or `;` before `100`",
        ),
        (
            "let a = 1; let b = 2;\nlet c = a b;\nlet d = c * 2;\n",
            "b",
            "Expected an operator or `;` before `b`",
        ),
        (
            "let f(): Int { 1 }\nlet g(): Int { 2 }\nlet c = f() g();\n\
             let d = c.toString();\n",
            "g()",
            "Expected an operator or `;` before `g`",
        ),
        // An assignment.
        (
            "var x = 0;\nlet a = 1;\nx = a 1;\nlet y = x + 1;\n",
            "1",
            "Expected an operator or `;` before `1`",
        ),
        // An argument.
        (
            "let a = 1;\nlet f(n: Int): Int { n }\nlet c = f(a 1);\nlet d = c + 1;\n",
            "1",
            "Expected an operator or `,` before `1`",
        ),
        // A return.
        (
            "let a = 1;\nlet f(): Int { return a 1; }\nlet c = f() + 1;\n",
            "1",
            "Expected an operator or `;` before `1`",
        ),
        // A condition.
        (
            "let a = true; let b = false;\nvar z = 0;\nif (a b) { z = 1; }\nlet w = z + 1;\n",
            "b",
            "Expected an operator or `,` before `b`",
        ),
        // The first operand's type is the declaration's.
        (
            "let cents = 1234;\nlet part = cents 100;\nlet s: Int = part;\nlet more = part + 1;\n",
            "100",
            "Expected an operator or `;` before `100`",
        ),
    ];
    for &(source, stray, expected) in cases {
        let mut library = Library::new();
        library.add_file("test.temper", source, SourceKind::Standalone);
        let settled = settle(library);
        let found: Vec<(&str, String)> = (settled.library.diagnostics.iter())
            .map(|d| {
                let span = d.span.start as usize..d.span.end as usize;
                (&source[span], d.message.text())
            })
            .collect();
        assert_eq!(found, [(stray, expected.to_string())], "{source}");
    }
    // Typed as the first operand: an `Int` that doesn't fit a `String`.
    let source = "let cents = 1234;\nlet part = cents 100;\nlet s: String = part;\n";
    let mut library = Library::new();
    library.add_file("test.temper", source, SourceKind::Standalone);
    let settled = settle(library);
    let found: Vec<String> = (settled.library.diagnostics.iter())
        .map(|d| d.message.text())
        .collect();
    assert_eq!(
        found,
        [
            "Expected an operator or `;` before `100`",
            "Cannot assign to String from Int32"
        ],
        "{source}"
    );
}

#[test]
fn mutated_inputs_settle() {
    with_stack(|| {
        let seed = env_number("SETTLE_FUZZ_SEED", 1);
        let rounds = env_number("SETTLE_FUZZ_ROUNDS", 20);
        let mut rng = Rng(seed.max(1));
        let pieces: Vec<&str> = common::PIECES
            .iter()
            .chain(SETTLE_PIECES)
            .copied()
            .collect();
        let mut inputs = Vec::new();
        for (dir, separator) in [
            ("tests/settle", "settled"),
            ("../temper-syntax/tests/ast", "ast"),
        ] {
            for (path, cases) in case_files(dir, separator) {
                for case in cases {
                    inputs.push((
                        format!("{} case {:?}", path.display(), case.name),
                        case.input,
                        case.kind,
                    ));
                }
            }
        }
        if let Ok(dir) = std::env::var("SETTLE_FUZZ_DIR") {
            add_files(std::path::Path::new(&dir), &mut inputs);
        }
        for (context, input, kind) in inputs {
            check(&input, kind, &context);
            for round in 0..rounds {
                let text = mutate(&input, &pieces, &mut rng);
                check(
                    &text,
                    kind,
                    &format!("{context}, seed {seed} round {round}"),
                );
            }
        }
    });
}

fn add_files(dir: &std::path::Path, inputs: &mut Vec<(String, String, SourceKind)>) {
    let mut entries: Vec<_> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .collect();
    entries.sort();
    for path in entries {
        let name = path.to_string_lossy().to_string();
        if path.is_dir() {
            add_files(&path, inputs);
        } else if name.ends_with(".temper") || name.ends_with(".temper.md") {
            let kind = if name.ends_with(".md") {
                SourceKind::Markdown
            } else {
                SourceKind::Standalone
            };
            inputs.push((name, std::fs::read_to_string(&path).unwrap(), kind));
        }
    }
}

fn check(text: &str, kind: SourceKind, context: &str) {
    let result = std::panic::catch_unwind(|| settled(text, kind, 20_000));
    let Ok((once, out_of_steps)) = result else {
        panic!("{context}: panicked\ninput: {text:?}");
    };
    assert!(
        !out_of_steps,
        "{context}: ran out of steps\ninput: {text:?}"
    );
    let (again, _) = settled(text, kind, 20_000);
    assert_eq!(
        once, again,
        "{context}: settled differently twice\ninput: {text:?}"
    );
}

/// The toy content tag of `settle/autoescape.cases`, whose propagation
/// first calls `hook(known)`, which each test declares.
fn toy_tag() -> String {
    let cases = include_str!("settle/autoescape.cases");
    let start = cases.find("=== content tags\n").unwrap() + "=== content tags\n".len();
    let end = cases.find("let q = Quoting;").unwrap();
    let null_check = "  if (known == null) { return new After([], before); }";
    let lib = cases[start..end].replace(null_check, &format!("  hook(known);\n{null_check}"));
    assert!(lib.contains("hook(known)"));
    format!("{lib}let q = Quoting;\nlet greet(x: String): String {{ q\"a '${{x}}' b\" }}\n")
}

/// Settles a library of the toy tag and `hook`, with the fake std
/// modules given, returning whether the tag's use folded, and the
/// settled library.
fn toy_settled(hook: &str, files: &[(&str, &str)]) -> (bool, temper_frontend::settle::Settled) {
    let mut library = Library::new();
    let main = format!("{hook}\n{}", toy_tag());
    library.add_file("main.temper", &main, SourceKind::Standalone);
    for &(path, text) in files {
        library.add_file(path, text, source_kind(path));
    }
    let settled = settle(library);
    let mut tree = String::new();
    write_settled(&settled, 100, &mut tree);
    (tree.contains("collector#"), settled)
}

/// What a use's propagation reaches, its `hook`, and the fake std files.
type ReachCase = (&'static str, String, Vec<(&'static str, &'static str)>);

/// Nothing reaches outside the interpreter at compile time: a use whose
/// propagation would send a request, read the clock, call a library's
/// own `@connected` function, use a std module not on the allowlist, or
/// start an `async` block is left to run time, and no request is made,
/// even from the module's top level.
#[test]
fn content_tags_reach_nothing_at_compile_time() {
    with_stack(|| {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        listener.set_nonblocking(true).unwrap();
        let port = listener.local_addr().unwrap().port();
        let url = format!("http://127.0.0.1:{port}/compile-time");
        let net = "@connected\n\
                   let sendRequest(url: String, method: String, bodyContent: String?, bodyMimeType: String?): Promise<String>;\n\
                   export let send(url: String): Promise<String> { sendRequest(url, \"GET\", null, null) }";
        let temporal = "export class Date(public year: Int) {\n\
                          @connected public static today(): Date;\n\
                        }";
        let other = "export let pure(s: String): String { s }";
        let net_file = ("-std-/net/net.temper", net);
        // Control: a pure hook folds.
        let (folded, _) = toy_settled("let hook(k: String?): Void {}", &[]);
        assert!(folded, "the control should fold");
        // So does one using std's collections, on the allowlist, whose
        // `@connected` classes the interpreter runs as their Temper bodies.
        let collections = std::fs::read_to_string(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .join("../../lib/std/collections/collections.temper.md"),
        )
        .unwrap();
        let hook = "let { Queue, BitVector } = import(\"std/collections\");\n\
                    let hook(k: String?): Void {\n\
                      let q = new Queue<String>(); q.add(k ?? \"\"); q.removeFirst();\n\
                      let v = new BitVector(1); v[40] = true; if (!v[40]) { panic(); }\n\
                    }";
        let file = (
            "-std-/collections/collections.temper.md",
            collections.as_str(),
        );
        let (folded, settled) = toy_settled(hook, &[file]);
        let errors: Vec<String> = (settled.library.diagnostics.iter())
            .filter(|d| d.level == Level::Error)
            .map(|d| d.message.text())
            .collect();
        assert!(folded && errors.is_empty(), "collections: {errors:?}");
        let cases: Vec<ReachCase> = vec![
            (
                "a request in the propagation",
                format!("let {{ send }} = import(\"std/net\");\nlet hook(k: String?): Void {{ send(\"{url}\"); }}"),
                vec![net_file],
            ),
            (
                "a request at the top level",
                format!("let {{ send }} = import(\"std/net\");\nlet hook(k: String?): Void {{}}\nsend(\"{url}\");"),
                vec![net_file],
            ),
            (
                "the clock",
                "let { Date } = import(\"std/temporal\");\nlet hook(k: String?): Void { Date.today(); }".into(),
                vec![("-std-/temporal/temporal.temper", temporal)],
            ),
            (
                "a std module not on the allowlist",
                "let { pure } = import(\"std/other\");\nlet hook(k: String?): Void { pure(\"x\"); }".into(),
                vec![("-std-/other/other.temper", other)],
            ),
            (
                "a library's own @connected function",
                "@connected\nlet effect(): Void;\nlet hook(k: String?): Void { effect(); }".into(),
                vec![],
            ),
            (
                "an async block",
                "let hook(k: String?): Void {\n  async { (): GeneratorResult<Empty> extends GeneratorFn => void; }\n}".into(),
                vec![],
            ),
        ];
        for (what, hook, files) in cases {
            let (folded, settled) = toy_settled(&hook, &files);
            assert!(!folded, "{what}: folded");
            // Left to run time for what it reaches, not for an error.
            let errors: Vec<String> = (settled.library.diagnostics.iter())
                .filter(|d| d.level == Level::Error)
                .map(|d| d.message.text())
                .collect();
            assert!(errors.is_empty(), "{what}: {errors:?}");
        }
        assert!(
            matches!(listener.accept(), Err(e) if e.kind() == std::io::ErrorKind::WouldBlock),
            "a request was made at compile time"
        );
    });
}

/// A use whose propagation runs out of steps at compile time is left to
/// run time, and the session that ran out isn't used again: the next use
/// folds, and both give what the tag's own methods do.
#[test]
fn content_tags_out_of_steps() {
    with_stack(|| {
        let hook = "let hook(k: String?): Void {\n\
                      if (k == \"slow\") { var i = 0; while (i < 2000000) { i += 1; } }\n\
                    }\n\
                    let slow(x: String): String { q\"slow${x}\" }";
        let (_, settled) = toy_settled(hook, &[]);
        let mut tree = String::new();
        write_settled(&settled, 100, &mut tree);
        let slow = &tree[tree.find("^slow").unwrap()..];
        let slow = &slow[..slow.find("\n  (Let").unwrap_or(slow.len())];
        assert!(slow.contains("accumulator#"), "slow folded:\n{slow}");
        let greet = &tree[tree.find("^greet").unwrap()..];
        let greet = &greet[..greet.find("\n  (Let").unwrap_or(greet.len())];
        assert!(greet.contains("collector#"), "greet didn't fold:\n{greet}");
    });
}

/// A use whose propagation fails partway, after changing module state,
/// is left to run time, and the session starts again before the next use,
/// whose propagation would fail on that state: so it folds.
#[test]
fn content_tags_renew_after_failure() {
    with_stack(|| {
        let hook = "var poisoned = false;\n\
                    let hook(k: String?): Void {\n\
                      if (k == \"poison\") { poisoned = true; panic(); }\n\
                      if (poisoned) { panic(); }\n\
                    }\n\
                    let bad(x: String): String { q\"poison${x}\" }";
        let (_, settled) = toy_settled(hook, &[]);
        let mut tree = String::new();
        write_settled(&settled, 100, &mut tree);
        let bad = &tree[tree.find("^bad").unwrap()..];
        let bad = &bad[..bad.find("\n  (Let").unwrap_or(bad.len())];
        assert!(bad.contains("accumulator#"), "bad folded:\n{bad}");
        let greet = &tree[tree.find("^greet").unwrap()..];
        let greet = &greet[..greet.find("\n  (Let").unwrap_or(greet.len())];
        assert!(greet.contains("collector#"), "greet didn't fold:\n{greet}");
    });
}

/// What compile-time runs may use is listed in one place, so additions
/// are deliberate: printed here, and checked against what's expected.
#[test]
fn compile_time_allowlist() {
    use temper_frontend::builtins::{Builtin, Function};
    use temper_frontend::interp::compile_time::{
        ALLOWED_STD_MODULES, DENIED_MEMBERS, builtin_allowed,
    };
    println!("std modules allowed: {ALLOWED_STD_MODULES:?}");
    println!("members denied: {DENIED_MEMBERS:?}");
    assert_eq!(
        ALLOWED_STD_MODULES,
        ["regex", "json", "temporal", "collections"]
    );
    assert_eq!(DENIED_MEMBERS, [("temporal", "Date", "today")]);
    let builtins: Vec<&str> = temper_frontend::builtins::BUILTINS
        .iter()
        .filter_map(|&(name, b)| match b {
            Builtin::Function(f) if builtin_allowed(f) => Some(name),
            _ => None,
        })
        .collect();
    println!("builtin functions allowed: {builtins:?}");
    assert!(!builtin_allowed(Function::Async), "async runs code later");
    assert!(builtin_allowed(Function::Cat));
}

/// What documents each declaration, as backends will read it: a doc
/// comment, or in a `.temper.md` file, the paragraphs from the one that
/// starts with its name, as Kotlin Temper's `@docString` metadata.
#[test]
fn doc_strings_from_comments_and_prose() {
    let source = "# Points

Some introduction.

`Point` is a place on a plane.

It has two coordinates.

```temper
export class Point(public x: Int, public y: Int) {
```

Distance is how far a point is from the origin.

```temper
  public distance(): Int { x + y }
  /** Moves it. */
  public moved(by: Int): Point { new Point(x + by, y + by) }
}
let origin = new Point(0, 0);
```

This paragraph doesn't start with `unnamed`.

```temper
let unnamed = 1;
let scale(/** How much bigger. */ factor: Int): Int { factor }
```
";
    let mut library = Library::new();
    library.add_file("test.temper.md", source, SourceKind::Markdown);
    let settled = settle(library);
    let lib = &settled.library;
    let decl = |name: &str| {
        (0..lib.tree.len() as u32)
            .map(NodeId)
            .find(|&n| {
                matches!(lib.tree.kind(n), NodeKind::Let | NodeKind::Class)
                    && lib
                        .name(lib.tree.children(n)[0])
                        .map(|id| lib.names.get(id))
                        == Some(name)
            })
            .unwrap_or_else(|| panic!("{name}"))
    };
    let point = lib.doc_string(decl("Point")).unwrap();
    assert_eq!(point.brief, "`Point` is a place on a plane.");
    assert_eq!(
        point.long,
        "`Point` is a place on a plane.\n\nIt has two coordinates."
    );
    assert!(point.prose);
    let (start, end) = (point.span.start as usize, point.span.end as usize);
    assert!(source[start..].starts_with("`Point` is"), "{point:?}");
    assert!(
        source[..end].trim_end().ends_with("coordinates."),
        "{point:?}"
    );
    let distance = lib.doc_string(decl("distance")).unwrap();
    assert_eq!(
        distance.long,
        "Distance is how far a point is from the origin."
    );
    assert_eq!(distance.brief, distance.long);
    let moved = lib.doc_string(decl("moved")).unwrap();
    assert_eq!((moved.long.as_str(), moved.prose), ("Moves it.", false));
    assert_eq!(lib.doc_string(decl("unnamed")), None);
    assert_eq!(lib.doc_string(decl("origin")), None);
    assert_eq!(lib.doc_string(decl("x")), None);
    // A parameter's doc comment.
    let factor = lib.doc_string(decl("factor")).unwrap();
    assert_eq!(factor.long, "How much bigger.");
}

/// Docs found by where a declaration's name is, without settling, as
/// core's are for hover: by the same rules as [`Library::doc_string`].
#[test]
fn doc_strings_by_place() {
    use temper_frontend::docs::DocsByPlace;
    let first = "let skipped = 1;\n";
    let source = "# Points

Some introduction.

`Point` is a place on a plane.

It has two coordinates.

    @connected
    export class Point(public x: Int, public y: Int) {

Distance is how far a point is from the origin.

      public distance(): Int { x + y }
      /** Moves it. */
      public moved(by: Int): Point { new Point(x + by, y + by) }
    }
    let origin = new Point(0, 0);
";
    let docs = DocsByPlace::parse(&[("a.temper", first), ("b.temper.md", source)]);
    // Offsets are library-wide: past the first file and a newline.
    let base = first.len() + 1;
    let at = |needle: &str| (base + source.find(needle).unwrap()) as u32;
    let point = docs.doc_string(at("Point("), "Point").unwrap();
    assert_eq!(
        (point.long.as_str(), point.prose),
        (
            "`Point` is a place on a plane.\n\nIt has two coordinates.",
            true
        )
    );
    let distance = docs.doc_string(at("distance("), "distance").unwrap();
    assert_eq!(
        distance.long,
        "Distance is how far a point is from the origin."
    );
    let moved = docs.doc_string(at("moved("), "moved").unwrap();
    assert_eq!((moved.long.as_str(), moved.prose), ("Moves it.", false));
    // A member without docs doesn't take its class's, nor a declaration
    // the docs before another's.
    assert_eq!(docs.doc_string(at("x: Int"), "x"), None);
    assert_eq!(docs.doc_string(at("origin"), "origin"), None);
    let skipped = first.find("skipped").unwrap() as u32;
    assert_eq!(docs.doc_string(skipped, "skipped"), None);
}

/// Docs from prose with more than paragraphs are the same settled as by
/// place: examples, lists, and link definitions as written, HTML left
/// out, and nothing past a heading.
#[test]
fn rich_prose_docs_by_place_and_settled() {
    use temper_frontend::docs::DocsByPlace;
    let source = "# Shapes

`Shape` is one of:

- a square
- a circle

<div>Left out.</div>

See [more].

[more]: https://example.com

```temper inert
new Shape(); // ✅
```

```temper
export class Shape() {
```

`area` is old.

## Measures

**Area** is [how big][more] it is.

```temper
  public area(): Int { 1 }
}
```
";
    let mut library = Library::new();
    library.add_file("test.temper.md", source, SourceKind::Markdown);
    let settled = settle(library);
    let lib = &settled.library;
    let docs = DocsByPlace::parse(&[("test.temper.md", source)]);
    let shape = "`Shape` is one of:\n\n- a square\n- a circle\n\nSee [more].\n\n\
        [more]: https://example.com\n\n```temper inert\nnew Shape(); // ✅\n```";
    let cases = [
        ("Shape", "class ", shape),
        ("area", "public ", "**Area** is [how big][more] it is."),
    ];
    for (name, before, long) in cases {
        let decl = (0..lib.tree.len() as u32)
            .map(NodeId)
            .find(|&n| {
                matches!(lib.tree.kind(n), NodeKind::Let | NodeKind::Class)
                    && lib
                        .name(lib.tree.children(n)[0])
                        .map(|id| lib.names.get(id))
                        == Some(name)
            })
            .unwrap_or_else(|| panic!("{name}"));
        let settled_doc = lib.doc_string(decl).unwrap();
        assert_eq!(settled_doc.long, long);
        let at = (source.find(&format!("{before}{name}(")).unwrap() + before.len()) as u32;
        assert_eq!(docs.doc_string(at, name), Some(settled_doc));
    }
    // A thematic break ends a doc as a heading does, settled too.
    let source = "`f` is old.\n\n---\n\n`f` is new.\n\n    export let f(): Int { 1 }\n";
    let mut library = Library::new();
    library.add_file("test.temper.md", source, SourceKind::Markdown);
    let settled = settle(library);
    let lib = &settled.library;
    let decl = (0..lib.tree.len() as u32)
        .map(NodeId)
        .find(|&n| {
            lib.tree.kind(n) == NodeKind::Let
                && lib
                    .name(lib.tree.children(n)[0])
                    .map(|id| lib.names.get(id))
                    == Some("f")
        })
        .unwrap();
    let settled_doc = lib.doc_string(decl).unwrap();
    assert_eq!(settled_doc.long, "`f` is new.");
    let docs = DocsByPlace::parse(&[("test.temper.md", source)]);
    let at = source.find("f(").unwrap() as u32;
    assert_eq!(docs.doc_string(at, "f"), Some(settled_doc));
}
