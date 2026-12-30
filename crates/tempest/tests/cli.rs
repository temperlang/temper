//! Tests of the `temper` binary's command line. What `test` reports is
//! tested in temper-frontend's `tests/library_tests.rs`.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// Runs `temper`, giving its exit code, stdout and stderr.
fn tempest(args: &[&str]) -> (i32, String, String) {
    tempest_with(args, &[])
}

/// [`tempest`] with more environment variables.
fn tempest_with(args: &[&str], vars: &[(&str, &str)]) -> (i32, String, String) {
    run_temper(
        Command::new(env!("CARGO_BIN_EXE_temper"))
            .args(args)
            .envs(vars.iter().copied()),
    )
}

/// [`tempest_with`] run from `dir`.
#[cfg(feature = "js")]
fn tempest_in(dir: &str, args: &[&str], vars: &[(&str, &str)]) -> (i32, String, String) {
    let mut command = Command::new(env!("CARGO_BIN_EXE_temper"));
    run_temper(
        command
            .args(args)
            .envs(vars.iter().copied())
            .current_dir(dir),
    )
}

/// The exit code, stdout, and stderr of a `temper` command.
fn run_temper(command: &mut Command) -> (i32, String, String) {
    let output = command.output().unwrap();
    let text = |b: Vec<u8>| String::from_utf8(b).unwrap();
    (
        output.status.code().unwrap(),
        text(output.stdout),
        text(output.stderr),
    )
}

#[test]
fn usage() {
    // Usage errors are 2, as before; Kotlin's are 127, kotlinx-cli's.
    assert_eq!(tempest(&["build", "-b"]).0, 2);
    assert_eq!(tempest(&["build", "-b", "cobol"]).0, 2);
    assert_eq!(tempest(&["build", "-b", "interp"]).0, 2);
    assert_eq!(tempest(&["build", "dir"]).0, 2);
    assert_eq!(tempest(&["build", "--bogus"]).0, 2);
    assert_eq!(tempest(&["build", "--logformat", "xml"]).0, 2);
    assert_eq!(tempest(&["build", "-w", "a", "-w", "b"]).0, 2);
    assert_eq!(tempest(&["build", "--no-connected=yes"]).0, 2);
    assert_eq!(tempest(&["test", "-b", "cobol"]).0, 2);
    assert_eq!(tempest(&["frobnicate"]).0, 2);
    assert_eq!(tempest(&[]).0, 2);
    assert_eq!(tempest(&["test", "a", "b"]).0, 2);
    assert_eq!(tempest(&["test", "-w", "a", "b"]).0, 2);
    assert_eq!(tempest(&["test", "--std"]).0, 2);
    assert_eq!(tempest(&["test", "--bench"]).0, 2);
    assert_eq!(tempest(&["run", "-b", "py"]).0, 2);
    assert_eq!(tempest(&["run", "--library", "a"]).0, 2);
    assert_eq!(
        tempest(&["run", "--library", "a", "-b", "py", "-b", "js"]).0,
        2
    );
    assert_eq!(tempest(&["init", "dir"]).0, 2);
    assert_eq!(tempest(&["lsp", "--stdio-ish"]).0, 2);
    assert_eq!(tempest(&["serve", "--tokens", "some"]).0, 2);
    assert_eq!(tempest(&["version", "now"]).0, 2);
    assert_eq!(tempest(&["help", "frobnicate"]).0, 2);
    // The one-backend commands are gone, and say what does their work.
    for backend in temper_driver::KNOWN {
        let (code, _, err) = tempest(&[backend, "a.temper"]);
        assert_eq!(code, 2);
        let expected = format!("`temper build -b {backend}`");
        assert!(err.contains(&expected), "{err}");
    }
}

/// `help`, `--help`, and each command's `--help` print to stdout and
/// succeed, as Kotlin's.
#[test]
fn help() {
    for args in [&["help"][..], &["--help"], &["-h"]] {
        let (code, out, _) = tempest(args);
        assert_eq!(code, 0);
        assert!(
            out.starts_with("temper, Temper's command line tool"),
            "{out}"
        );
        for command in [
            "build", "bump", "bundle", "doc", "fmt", "help", "init", "license", "licenses", "lsp",
            "repl", "run", "serve", "test", "version", "watch",
        ] {
            assert!(
                out.contains(&format!("\n    {command} - ")),
                "{command}: {out}"
            );
        }
    }
    let (code, out, _) = tempest(&["help", "build"]);
    assert_eq!(code, 0);
    assert!(
        out.starts_with("usage: temper build [OPTION]...\n"),
        "{out}"
    );
    for flag in [
        "-w, --workroot DIR",
        "-ign, --ignorefile FILE",
        "-o, --output-directory DIR",
        "-b, --backend BACKEND",
        "--no-connected",
        "-v, --verbose",
        "--logformat text|json",
        "--std DIR",
    ] {
        assert!(out.contains(flag), "{flag}: {out}");
    }
    // The work root as Kotlin's code finds it, which its help text
    // words the other way around (notes/kotlin-differences.md).
    let rule = "for the nearest\n            directory holding a temper.out directory, or else the\n            farthest holding a config.temper.md.";
    assert!(out.contains(rule), "{out}");
    assert_eq!(
        tempest(&["build", "--help"]),
        (0, out.clone(), String::new())
    );
    assert_eq!(tempest(&["build", "-h", "-b", "cobol"]).1, out);
    for command in [
        "test", "run", "repl", "init", "serve", "lsp", "version", "license", "licenses", "help",
        "fmt",
    ] {
        let (code, out, _) = tempest(&["help", command]);
        assert_eq!(code, 0, "{command}");
        assert!(
            out.starts_with(&format!("usage: temper {command}")),
            "{out}"
        );
    }
}

/// `version` names the build's version, and the commit where git says,
/// marked where the tree had changes: `temper 0.7.0-alpha.0.123
/// (3f2b063, modified)`.
#[test]
fn version() {
    let expected = format!("temper {}\n", temper_driver::version::describe());
    let workspace = temper_tmpl::version::workspace();
    assert!(
        temper_driver::version::built().base >= workspace,
        "{expected}"
    );
    if let Some(commit) = temper_driver::version::commit_short() {
        assert!(expected.contains(&format!(" ({commit}")), "{expected}");
    }
    for flag in ["version", "--version"] {
        let (code, out, err) = tempest(&[flag]);
        assert_eq!((code, err.as_str()), (0, ""));
        assert_eq!(out, expected);
    }
}

/// `license` prints the repository's legal files, each under a heading,
/// as Kotlin's `temper license` does; `licenses`, the crates built in
/// (kept current by tests/licenses.rs).
#[test]
fn license_and_licenses() {
    let (code, out, _) = tempest(&["license"]);
    assert_eq!(code, 0);
    let root = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    for file in [
        "COPYRIGHT",
        "NOTICE",
        "LICENSE-APACHE",
        "LICENSE-MIT",
        "LICENSE-CC-BY-SA-4.0",
    ] {
        let dashes = "-".repeat(file.len() + 8);
        let heading = format!("{dashes}\n--- {file} ---\n{dashes}\n");
        assert!(out.contains(&heading), "{file}");
        let text = fs::read_to_string(root.join(file)).unwrap();
        assert!(out.contains(&text), "{file}");
    }
    let (code, out, _) = tempest(&["licenses"]);
    assert_eq!(code, 0);
    let file =
        fs::read_to_string(PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("src/licenses.txt"));
    assert_eq!(out, file.unwrap());
    assert!(out.contains("\n--- serde_json "), "{out}");
}

/// What isn't available yet says so, with a pointer, and exits with 3:
/// `watch` and `doc`, `repl -b`, its backends `cppv`, `data`,
/// `java8`, and `mypyc`, and its language server's `--port`.
#[test]
fn not_yet() {
    for command in ["watch", "doc"] {
        let (code, out, err) = tempest(&[command, "-w", "."]);
        assert_eq!((code, out.as_str()), (3, ""), "{command}");
        let expected = format!("temper: {command} isn't available yet; ");
        assert!(err.starts_with(&expected), "{err}");
        assert!(err.ends_with(" (docs/tools/cli.md).\n"), "{err}");
        // Its help says the same.
        let (code, out, _) = tempest(&["help", command]);
        assert_eq!(code, 0);
        assert!(out.starts_with(&expected), "{out}");
    }
    for backend in temper_driver::NOT_YET {
        for args in [&["build", "-b", backend][..], &["test", "-b", backend]] {
            let (code, _, err) = tempest(args);
            let expected = format!("temper: the {backend} backend isn't available yet ");
            assert_eq!(code, 3, "{args:?}");
            assert!(err.starts_with(&expected), "{err}");
        }
    }
    let (code, _, err) = tempest(&["repl", "-b", "py"]);
    assert_eq!(code, 3);
    assert!(
        err.starts_with("temper repl: -b py isn't available yet"),
        "{err}"
    );
    let (code, _, err) = tempest(&["serve", "--port", "4000"]);
    assert_eq!(code, 3);
    assert!(
        err.contains("over standard input and output, not a TCP port"),
        "{err}"
    );
}

/// Whether this build of `temper` has a backend (a cargo feature).
fn built_in(backend: &str) -> bool {
    temper_driver::Registry::built_in().get(backend).is_some()
}

#[test]
fn backends_left_out() {
    for backend in temper_driver::KNOWN.into_iter().filter(|b| !built_in(b)) {
        let (code, _, err) = tempest(&["build", "-b", backend]);
        let expected = format!("temper: built without the {backend} backend\n");
        assert_eq!((code, err.as_str()), (1, expected.as_str()));
    }
}

/// Tests of a class's `==`, its method marked `@operator("==")`, in
/// `assert`: with a nullable side, either way round, and a failing one,
/// whose message can't show the class's values, which have no
/// `toString()`, so it's the plain one; and a nullable list's, which
/// has none either.
const CLASS_ASSERTS: (&str, &str) = (
    "c.temper",
    "class P(public n: Int) {\n\
     \x20 @operator(\"==\")\n\
     \x20 public eq(other: P): Boolean { n == other.n }\n\
     }\n\
     let maybeP(n: Int): P? { if (n > 0) { new P(n) } else { null } }\n\
     let names(n: Int): List<String>? { if (n > 0) { [\"a\"] } else { null } }\n\
     test(\"c\") {\n\
     \x20 let p = new P(1);\n\
     \x20 assert(p == new P(1));\n\
     \x20 assert(maybeP(1) == p);\n\
     \x20 assert(p == maybeP(1));\n\
     \x20 assert(maybeP(0) == null);\n\
     \x20 assert(names(0) == null);\n\
     }\n\
     test(\"d\") { assert(new P(1) == maybeP(2)) }\n",
);

/// What a failing test of [`CLASS_ASSERTS`] says, lowercased.
const CLASS_ASSERT_FAILED: &str = "  failed  d - expected new p(1) == maybep(2)\n";

/// A fresh directory for a test, with a library of these files beside its
/// config file, removed when the test is done.
fn with_library(test: &str, files: &[(&str, &str)], f: impl FnOnce(&str)) {
    let dir = std::env::temp_dir().join(format!("tempest-cli-{}-{test}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::write(
        dir.join("config.temper.md"),
        "    export let name = \"a\";\n",
    )
    .unwrap();
    for (name, text) in files {
        let path = dir.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    // Removed even if the test fails.
    struct Removed(PathBuf);
    impl Drop for Removed {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    let dir = Removed(dir);
    f(&dir.0.to_string_lossy());
}

/// `name`, `/`-separated, under `dir`, as the CLI shows it, in
/// diagnostics, `temper fmt`'s lists and build messages alike: with `/`
/// between all its parts, on Windows too.
fn slashed_path(dir: impl AsRef<Path>, name: &str) -> String {
    format!("{}/{name}", slashed(dir))
}

/// `dir` as the CLI shows it, with `/` between its parts: by the CLI's
/// own function, so the two can't differ.
fn slashed(dir: impl AsRef<Path>) -> String {
    temper_os::path::slashed_path(dir.as_ref())
}

#[test]
fn test_a_library() {
    let files = [("a.temper", "test(\"a\") { assert(1 + 1 == 2) }\n")];
    with_library("plain", &files, |dir| {
        let std_dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../lib/std");
        let std_dir = std_dir.to_string_lossy();
        // Only the summary, as `temper test` prints when all pass.
        let (code, out, err) = tempest(&["test", "--std", &std_dir, dir]);
        assert_eq!(err, "");
        assert_eq!(out, "Tests passed: 1 of 1\n");
        assert_eq!(code, 0);
        // With --verbose, every test's result too.
        // `-b interp`, as Kotlin's `temper test` takes it, is the same.
        let (code, out, _) = tempest(&["test", "-b", "interp", "--std", &std_dir, dir]);
        assert_eq!(out, "Tests passed: 1 of 1\n");
        assert_eq!(code, 0);
        // On a backend, it builds for it and runs the tests with the
        // language's own tools, here Python's, if there's a `python3`.
        let (code, out, err) = tempest(&["test", "-b", "py", dir]);
        if !cfg!(feature = "py") {
            assert!(
                err.contains("temper: built without the py backend"),
                "{err}"
            );
            assert_eq!(code, 1);
        } else if Command::new("python3").arg("--version").output().is_ok() {
            assert_eq!((code, out.as_str()), (0, "Tests passed: 1 of 1\n"), "{err}");
            assert!(Path::new(dir).join("temper.out/py/std").is_dir());
        }
        // A failing test fails the run, saying why.
        fs::write(
            Path::new(dir).join("b.temper"),
            "test(\"b\") { assert(1 + 1 == 3) }\n",
        )
        .unwrap();
        fs::write(Path::new(dir).join(CLASS_ASSERTS.0), CLASS_ASSERTS.1).unwrap();
        let mut runs = vec![tempest(&["test", "--std", &std_dir, dir])];
        if cfg!(feature = "py") && Command::new("python3").arg("--version").output().is_ok() {
            runs.push(tempest(&["test", "-b", "py", dir]));
        }
        for (code, out, err) in runs {
            assert!(
                out.contains("  failed  b - expected 1 + 1 == (3) not (2)"),
                "{out}{err}"
            );
            assert!(out.to_lowercase().contains(CLASS_ASSERT_FAILED), "{out}");
            assert!(out.ends_with("Tests passed: 2 of 4\n"), "{out}");
            assert_eq!(code, 1);
        }
        fs::remove_file(Path::new(dir).join("b.temper")).unwrap();
        fs::remove_file(Path::new(dir).join(CLASS_ASSERTS.0)).unwrap();
        // Each with the steps it took on the interpreter.
        let (code, out, _) = tempest(&["test", "-v", "--std", &std_dir, dir]);
        assert!(out.contains("  ok      a ("), "{out}");
        assert!(out.ends_with(" steps)\nTests passed: 1 of 1\n"), "{out}");
        assert_eq!(code, 0);
    });
}

/// The rows `--timings` printed to stderr, after its heading, as each
/// row's library, phase, and what follows the milliseconds; columns are
/// two or more spaces apart.
#[cfg(feature = "js")]
fn timings_rows(err: &str) -> Vec<(String, String, String)> {
    let Some((_, table)) = err.split_once("timings, in milliseconds:\n") else {
        return Vec::new();
    };
    (table.lines())
        .take_while(|line| line.starts_with("  "))
        .map(|line| {
            let cells: Vec<&str> = (line.trim().split("  "))
                .map(str::trim)
                .filter(|c| !c.is_empty())
                .collect();
            assert!(cells.len() >= 3, "{line}");
            assert!(cells[2].parse::<f64>().is_ok(), "{line}");
            let rest = cells[3..].join(" ");
            (cells[0].to_string(), cells[1].to_string(), rest)
        })
        .collect()
}

/// `--timings` prints, to stderr, the time each phase took, per library,
/// with the settle loop's steps; without it, nothing. The shape, not the
/// times, is tested. It builds for JS, so it needs that backend.
#[test]
#[cfg(feature = "js")]
fn timings() {
    let files = [(
        "a.temper",
        "let { Date } = import(\"std/temporal\");\n\
         export let f(): Int { (new Date(2024, 3, 5) orelse panic()).year }\n\
         test(\"a\") { assert(f() == 2024) }\n",
    )];
    with_library("timings", &files, |dir| {
        let out = format!("{dir}/out");
        let (code, _, err) = tempest(&["build", "-b", "js", "-o", &out, "-w", dir]);
        assert_eq!((code, err.as_str()), (0, ""));
        let (code, _, err) = tempest(&["build", "--timings", "-b", "js", "-o", &out, "-w", dir]);
        assert_eq!(code, 0, "{err}");
        let rows = timings_rows(&err);
        let phases = |library: &str| -> Vec<&str> {
            (rows.iter())
                .filter(|(l, _, _)| l == library)
                .map(|(_, p, _)| p.as_str())
                .collect()
        };
        let settling = [
            "load",
            "expand",
            "between rounds",
            "type",
            "check",
            "later checks",
            "record types",
            "order",
        ];
        for phase in settling
            .iter()
            .chain(&["tmpl", "validate", "translate js", "total"])
        {
            assert!(phases("a").contains(phase), "a {phase}: {err}");
        }
        // std, which the library imports, built for js too; configs only
        // settle.
        for phase in ["load", "expand", "tmpl", "translate js", "total"] {
            assert!(phases("std").contains(&phase), "std {phase}: {err}");
        }
        assert!(phases("configs").contains(&"expand"), "{err}");
        // std's modules that `a` imports load in `a`'s round, timed
        // there; std's own build loads once, the rest.
        let std_load = rows.iter().find(|(l, p, _)| l == "std" && p == "load");
        assert!(
            std_load.is_some_and(|(_, _, rest)| rest.is_empty()),
            "{err}"
        );
        assert_eq!(phases("a").last(), Some(&"total"), "{err}");
        // Each settle round's steps and items forced.
        for (library, phase, rest) in &rows {
            if ["expand", "type"].contains(&phase.as_str()) {
                // With `(N runs)` after, where it settled more than once.
                let words: Vec<&str> = rest.split(' ').collect();
                assert!(
                    matches!(words[..], [s, "steps,", f, "forced", ..]
                        if s.parse::<u64>().is_ok() && f.parse::<u64>().is_ok()),
                    "{library} {phase}: {rest}"
                );
            }
        }
        // `test` on the interpreter, and `run`, take it too.
        let (code, _, err) = tempest(&["test", "--timings", dir]);
        assert_eq!(code, 0, "{err}");
        assert!(
            timings_rows(&err)
                .iter()
                .any(|(l, p, _)| l == "a" && p == "check"),
            "{err}"
        );
        let (code, _, err) = tempest(&[
            "run",
            "--timings",
            "--library",
            "a",
            "-b",
            "interp",
            "-w",
            dir,
        ]);
        assert_eq!(code, 0, "{err}");
        assert!(
            timings_rows(&err)
                .iter()
                .any(|(l, p, _)| l == "a" && p == "type"),
            "{err}"
        );
        // `help` lists it.
        let (_, help, _) = tempest(&["help", "build"]);
        assert!(help.contains("--timings"), "{help}");
    });
    // `b` imports `a`, which a run's one cache settled in `a`'s round,
    // so `b`'s round settles only `b`, in fewer steps than `a`'s.
    let dir = std::env::temp_dir().join(format!("tempest-cli-{}-timings-b", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let files = [
        ("a/config.temper.md", "    export let name = \"a\";\n"),
        ("a/a.temper", files[0].1),
        ("b/config.temper.md", "    export let name = \"b\";\n"),
        (
            "b/b.temper",
            "let { f } = import(\"a\");\n\
             test(\"b\") { assert(f() == 2024) }\n",
        ),
    ];
    for (name, text) in files {
        let path = dir.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    let root = dir.to_string_lossy().to_string();
    let out = format!("{root}-out");
    let build = ["build", "--timings", "-b", "js", "-o", &out, "-w", &root];
    for args in [&build[..], &["test", "--timings", "-w", &root]] {
        let (code, _, err) = tempest(args);
        assert_eq!(code, 0, "{args:?} {err}");
        let rows = timings_rows(&err);
        let steps = |library: &str| -> u64 {
            let (_, _, rest) = (rows.iter())
                .find(|(l, p, _)| l == library && p == "expand")
                .unwrap_or_else(|| panic!("{library}: {err}"));
            rest.split(' ').next().unwrap().parse().unwrap()
        };
        assert!(steps("b") < steps("a"), "{args:?} {err}");
    }
    let _ = fs::remove_dir_all(&out);
    let _ = fs::remove_dir_all(&dir);
}

/// Hints, advice about correct code, are said only with `-v`; editors
/// show them anyway. A warning is always said.
#[test]
fn hints_only_with_verbose() {
    let source = "let z: Int = 1;\nlet b = 2147483648;\ntest(\"a\") { assert(z is Int) }\n";
    with_library("hints", &[("a.temper", source)], |dir| {
        let hint = "a.temper:3:20: hint: Unnecessary type check to Int32";
        let warn = "a.temper:2:9: warn: Int32 value, 2147483648, out of representable bounds; \
                    add i64 at the end for an Int64\n";
        let (code, _, err) = tempest(&["test", dir]);
        assert!(!err.contains("hint:"), "{err}");
        assert!(err.contains(warn), "{err}");
        assert_eq!(code, 0);
        let (code, _, err) = tempest(&["test", "-v", dir]);
        assert!(err.contains(hint), "{err}");
        assert_eq!(code, 0);
        let (_, _, err) = tempest(&["build", "-b", "js", "-o", &format!("{dir}/out"), dir]);
        assert!(!err.contains("hint:"), "{err}");
    });
}

/// A function literal and a function reference where another library's
/// `@fun` interface is wanted: `b`'s code gets the interface's `apply`,
/// so both translate and run.
#[test]
fn another_librarys_fun_interface() {
    if !built_in("py") {
        return;
    }
    let dir = std::env::temp_dir().join(format!("tempest-cli-{}-fun", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let files = [
        ("a/config.temper.md", "    export let name = \"a\";\n"),
        (
            "a/a.temper",
            "export @fun interface Pred(x: Int): Boolean;\n\
             export let countIf(xs: List<Int>, p: Pred): Int {\n\
             var n = 0;\n\
             for (let x of xs) { if (p(x)) { n += 1; } }\n\
             n\n\
             }\n",
        ),
        ("b/config.temper.md", "    export let name = \"b\";\n"),
        (
            "b/b.temper",
            "let { Pred, countIf } = import(\"a\");\n\
             let isOdd(x: Int): Boolean { x % 2 != 0 }\n\
             export let one(): Int { countIf([1, 2, 3], fn (x: Int): Boolean { x > 1 }) }\n\
             export let two(): Int { let p: Pred = isOdd; countIf([1, 2, 3], p) }\n\
             test(\"counts\") { assert(one() == 2); assert(two() == 2) }\n",
        ),
    ];
    for (name, text) in files {
        let path = dir.join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    let root = dir.to_string_lossy().to_string();
    let out = format!("{root}-out");
    let (code, _, err) = tempest(&["build", "-w", &root, "-b", "py", "-o", &out]);
    assert_eq!((code, err.as_str()), (0, ""));
    let _ = fs::remove_dir_all(&out);
    if Command::new("python3").arg("--version").output().is_ok() {
        let (code, out, err) = tempest(&["test", "-w", &root, "-b", "py"]);
        assert!(out.ends_with("Tests passed: 1 of 1\n"), "{out}{err}");
        assert_eq!(code, 0, "{err}");
    }
    let _ = fs::remove_dir_all(&dir);
}

/// The audit's probe (scratch/deps): `b` and `c` import `a`, which has an
/// error. Each command reports it once, under `a`, the library it's in,
/// which is settled once and shared (temper-frontend's `library_cache`);
/// and still fails. Named `z`, it's settled after its importers, in
/// their rounds, and still reported once, under `z`.
#[test]
fn imported_errors_are_reported_once() {
    for name in ["a", "z"] {
        imported_error_reported_once(name);
    }
}

/// [`imported_errors_are_reported_once`], with the library that has the
/// error named `name`.
fn imported_error_reported_once(name: &str) {
    let dir = std::env::temp_dir().join(format!("tempest-cli-{}-deps-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    let config = format!("    export let name = \"{name}\";\n");
    let import = format!("let {{ one }} = import(\"{name}\");\n");
    let files = [
        (format!("{name}/config.temper.md"), config),
        (
            format!("{name}/{name}.temper"),
            "export let one(): Int { 1 }\nlet bad: String = 5;\n".to_string(),
        ),
        (
            "b/config.temper.md".to_string(),
            "    export let name = \"b\";\n".to_string(),
        ),
        (
            "b/b.temper".to_string(),
            format!("{import}export let two(): Int {{ one() + 1 }}\n"),
        ),
        (
            "c/config.temper.md".to_string(),
            "    export let name = \"c\";\n".to_string(),
        ),
        (
            "c/c.temper".to_string(),
            format!("{import}export let three(): Int {{ one() + 2 }}\n"),
        ),
    ];
    for (file, text) in files {
        let path = dir.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    let root = dir.to_string_lossy().to_string();
    // Diagnostics name files with `/`, on Windows too.
    let shown = slashed(&root);
    let error =
        format!("{shown}/{name}/{name}.temper:2:19: error: Cannot assign to String from Int32\n");
    let error = error.as_str();
    let summary = format!("{error}{name}: 1 error\n");
    for args in [
        &["test", "-w", &root][..],
        &["test", "-w", &root, "--library", "b"],
    ] {
        let (code, out, err) = tempest(args);
        assert_eq!((code, err.as_str()), (1, error), "{args:?}");
        assert_eq!(out, "Tests passed: 0 of 0\n");
    }
    let (code, _, err) = tempest(&["run", "-w", &root, "--library", "b", "-b", "interp"]);
    assert_eq!((code, err), (1, summary.clone()));
    if built_in("js") {
        let out = format!("{root}-out");
        let (code, _, err) = tempest(&["build", "-w", &root, "-b", "js", "-o", &out]);
        assert_eq!((code, err), (1, summary));
        let json = [
            "build",
            "-w",
            &root,
            "-b",
            "js",
            "-o",
            &out,
            "--logformat",
            "json",
        ];
        let (_, _, err) = tempest(&json);
        assert_eq!(
            err.matches("Cannot assign to String from Int32").count(),
            1,
            "{err}"
        );
        let _ = fs::remove_dir_all(&out);
    }
    let _ = fs::remove_dir_all(&dir);
}

/// `--fuel`: each test's steps on the interpreter. The audit's probe, a
/// loop missing its `i++` at the top level, used to log until memory ran
/// out; now it stops at its budget, its output cut short, and fails.
#[test]
fn test_fuel() {
    let files = [(
        "a.temper",
        "for (var i = 0; i < 5;) { console.log(i.toString()); }\n\
             test(\"a\") { assert(true) }\n",
    )];
    with_library("fuel", &files, |dir| {
        let started = std::time::Instant::now();
        let (code, out, err) = tempest(&["test", "--fuel", "1_000_000", dir]);
        assert!(started.elapsed().as_secs() < 30);
        assert_eq!(err, "");
        assert!(out.len() < 70_000, "{} bytes", out.len());
        assert!(
            out.ends_with(
                " more lines past 65536 bytes]\n  \
                 Panicked: ran out of steps (the top-level code may take 1000000)\n\
                 Tests passed: 0 of 1 (1 not run)\n"
            ),
            "{}",
            &out[out.len().saturating_sub(300)..]
        );
        assert_eq!(code, 1);
        fs::write(
            Path::new(dir).join("a.temper"),
            "test(\"a\") {\n  var n = 0;\n  for (var i = 0; i < 100; i++) { n += i; }\n  assert(n == 4950);\n}\n",
        )
        .unwrap();
        // A test that needs more steps than given fails; none lifts the
        // limit.
        let (code, out, _) = tempest(&["test", "--fuel", "100", dir]);
        assert!(
            out.contains("  failed  a - Panicked: ran out of steps (each test may take 100)\n"),
            "{out}"
        );
        assert_eq!(code, 1);
        for fuel in ["none", "1,000,000"] {
            let (code, out, _) = tempest(&["test", "--fuel", fuel, dir]);
            assert_eq!((code, out.as_str()), (0, "Tests passed: 1 of 1\n"));
        }
        for fuel in ["0", "-5", "lots", ""] {
            let (code, _, err) = tempest(&["test", &format!("--fuel={fuel}"), dir]);
            assert_eq!(code, 2, "{fuel}");
            assert!(
                err.starts_with(&format!(
                    "temper test: --fuel is a number of steps above 0, or none, not {fuel}\n"
                )),
                "{err}"
            );
        }
    });
}

/// Std is built in, and `--std` replaces it.
#[test]
fn built_in_std() {
    let files = [(
        "a.temper",
        "let { Date } = import(\"std/temporal\");\n\
         test(\"a\") { assert((new Date(2024, 3, 5) orelse panic()).year == 2024) }\n",
    )];
    with_library("std", &files, |dir| {
        let (code, out, err) = tempest(&["test", dir]);
        assert_eq!(err, "");
        assert_eq!(out, "Tests passed: 1 of 1\n");
        assert_eq!(code, 0);
        let (code, _, err) = tempest(&["test", "--std", dir, dir]);
        assert!(err.contains("Import of std/temporal failed"), "{err}");
        assert_eq!(code, 1);
    });
}

/// The checkout's `lib/std` builds as std, as a work root of its own,
/// with every gap listed (`-v`), rather than beside the built-in std.
#[cfg(feature = "py")]
#[test]
fn checkout_std_builds_as_std() {
    let std = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../lib/std");
    let out = std::env::temp_dir().join(format!("tempest-cli-{}-checkout-std", std::process::id()));
    let _ = fs::remove_dir_all(&out);
    let (std, out_dir) = (std.to_string_lossy(), out.to_string_lossy());
    let (code, stdout, err) = tempest(&["build", "-w", &std, "-b", "py", "-v", "-o", &out_dir]);
    let _ = fs::remove_dir_all(&out);
    assert_eq!(err, "");
    assert!(stdout.contains("Wrote"), "{stdout}");
    assert_eq!(code, 0);
}

/// Fibonacci, from Kotlin's functional tests, as a library of its name.
fn with_fibonacci(test: &str, f: impl FnOnce(&str)) {
    let fib = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../temper-funtests/cases/algos/fibonacci/fibonacci.temper.md");
    let fib = fs::read_to_string(fib).unwrap();
    let files = [
        ("config.temper.md", "    export let name = \"fibonacci\";\n"),
        ("fibonacci.temper.md", fib.as_str()),
    ];
    with_library(test, &files, f);
}

/// `build -b BACKEND -o DIR`, which replaced `tempest BACKEND --out DIR`,
/// writes each backend's files under DIR, as Kotlin lays them out under
/// `temper.out`, and nothing in the work root.
#[test]
fn build_writes_each_backend_to_a_directory() {
    // Each backend, files it writes, and a line one of them has.
    let expected: [(&str, &[&str], &str, &str); 7] = [
        (
            "py",
            &["pyproject.toml", "fibonacci/fibonacci.py"],
            "fibonacci/fibonacci.py",
            "def _fib(i: int, /) -> int:\n",
        ),
        (
            "rust",
            &[
                "Cargo.toml",
                "src/lib.rs",
                "src/main.rs",
                "src/mod.rs",
                "src/support/mod.rs",
            ],
            "src/mod.rs",
            "pub(crate) fn fib(mut i: i32) -> i32 {\n",
        ),
        (
            "js",
            &[
                "package.json",
                "index.js",
                "fibonacci.js",
                "fibonacci.internal.js",
                "fibonacci.internal.js.map",
            ],
            "fibonacci.internal.js",
            "function fib(i) {\n",
        ),
        (
            "java",
            &[
                "pom.xml",
                "src/main/java/fibonacci/FibonacciGlobal.java",
                "src/main/java/fibonacci/FibonacciMain.java",
            ],
            "src/main/java/fibonacci/FibonacciGlobal.java",
            "    static int fib(int i) {\n",
        ),
        (
            "csharp",
            &[
                "src/Fibonacci.csproj",
                "src/FibonacciGlobal.cs",
                "src/Logging.cs",
                "program/FibonacciProgram.csproj",
                "program/Program.cs",
            ],
            "src/FibonacciGlobal.cs",
            "    internal static int Fib(int i)\n",
        ),
        (
            "cpp",
            &["init.hpp", "init.cpp", "main.cpp"],
            "init.cpp",
            "static int32_t fib(int32_t i) {\n",
        ),
        (
            "lua",
            &["init.lua", "fibonacci-0.0.0.pre.0.unversioned-1.rockspec"],
            "init.lua",
            "local function fib(i)\n",
        ),
    ];
    with_fibonacci("out-dir", |dir| {
        let out = std::env::temp_dir().join(format!("tempest-cli-{}-out", std::process::id()));
        let _ = fs::remove_dir_all(&out);
        for (backend, files, file, line) in expected {
            if !built_in(backend) {
                continue;
            }
            let out_dir = out.to_string_lossy();
            let (code, stdout, err) = tempest(&["build", "-w", dir, "-b", backend, "-o", &out_dir]);
            assert_eq!((code, stdout.as_str()), (0, ""), "{backend}: {err}");
            let package = out.join(backend).join("fibonacci");
            for file in files {
                assert!(package.join(file).is_file(), "{backend}: {file}");
            }
            let text = fs::read_to_string(package.join(file)).unwrap();
            assert!(text.contains(line), "{backend}: {text}");
            assert!(out.join(backend).join("temper-core").is_dir(), "{backend}");
        }
        assert!(!Path::new(dir).join("temper.out").exists());
        // JS's source map names the source by a path that leads to it.
        if built_in("js") {
            let package = out.join("js/fibonacci");
            let module = fs::read_to_string(package.join("fibonacci.internal.js")).unwrap();
            assert!(module.ends_with("\n//# sourceMappingURL=fibonacci.internal.js.map\n"));
            let map = fs::read_to_string(package.join("fibonacci.internal.js.map")).unwrap();
            let source = map.split("\"sources\":[\"").nth(1).unwrap();
            let source = &source[..source.find('"').unwrap()];
            assert!(source.ends_with("/fibonacci.temper.md"), "{map}");
            assert_eq!(
                fs::canonicalize(package.join(source)).unwrap(),
                fs::canonicalize(Path::new(dir).join("fibonacci.temper.md")).unwrap()
            );
        }
        let _ = fs::remove_dir_all(&out);
    });
}

/// `temper build` writes each library under `temper.out`, laid out as
/// Kotlin's, with the runtime beside it, and says what it can't build.
#[test]
#[cfg(all(feature = "py", feature = "lua", feature = "cpp"))]
fn build_writes_temper_out() {
    let fib = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../temper-funtests/cases/algos/fibonacci/fibonacci.temper.md");
    let files = [
        ("fib.temper.md", fs::read_to_string(fib).unwrap()),
        (
            "other/config.temper.md",
            "# Other\n\n    export let name = \"other\";\n    export let version = \"1.2.0\";\n"
                .into(),
        ),
        ("other/o.temper", "export let o = 1;\n".into()),
        (
            "user/config.temper.md",
            "# User\n\n    export let name = \"user\";\n".into(),
        ),
        (
            "user/u.temper",
            "let { o } = import(\"other\");\nconsole.log(o.toString());\n".into(),
        ),
        (
            "bad/config.temper.md",
            "# Bad\n\n    export let name = \"bad\";\n".into(),
        ),
        (
            "bad/b.temper",
            "export let f(var x: Int = 1): Int { x }\n".into(),
        ),
    ];
    let files: Vec<(&str, &str)> = files.iter().map(|(p, t)| (*p, t.as_str())).collect();
    with_library("build", &files, |dir| {
        let (code, out, err) = tempest(&[
            "build", "-w", dir, "-b", "py", "-b", "lua", "-b", "cpp", "-v",
        ]);
        // `a`, the root library, holds `fib`; `other` builds; `user`
        // imports `other`, naming it as a dependency; `bad` has a `var`
        // parameter's default, which tmpl can't translate yet.
        // With `-v`, every gap in tmpl first, then each backend's line.
        assert_eq!(code, 1, "{out}{err}");
        let lines: Vec<&str> = err.lines().collect();
        assert_eq!(lines.len(), 4, "{err}");
        assert!(
            lines[0].starts_with("bad: not yet in tmpl: a var parameter's default at "),
            "{err}"
        );
        for (line, backend) in lines[1..].iter().zip(["py", "lua", "cpp"]) {
            let start = format!("bad: {backend}: not yet in tmpl: a var parameter's default at ");
            assert!(line.starts_with(&start), "{err}");
        }
        let out_dir = Path::new(dir).join("temper.out");
        for file in [
            "py/a/pyproject.toml",
            "py/a/a/a.py",
            "py/other/pyproject.toml",
            "py/temper-core/temper_core/__init__.py",
            "lua/a/init.lua",
            "lua/other/other-1.2.0-1.rockspec",
            "cpp/a/CMakeLists.txt",
            "cpp/temper-core/core.hpp",
        ] {
            assert!(out_dir.join(file).is_file(), "{file}");
        }
        // The runtime's rockspec, named for the build's version.
        let rock = temper_driver::version::built().spell(temper_tmpl::version::Spelling::Rockspec);
        let rockspec = out_dir.join(format!("lua/temper-core/temper-core-{rock}.rockspec"));
        let text = fs::read_to_string(&rockspec).unwrap();
        assert!(text.contains(&format!("version = \"{rock}\"")), "{text}");
        let pyproject = fs::read_to_string(out_dir.join("py/other/pyproject.toml")).unwrap();
        assert!(pyproject.contains("version = \"1.2.0\"\n"), "{pyproject}");
        let pyproject = fs::read_to_string(out_dir.join("py/a/pyproject.toml")).unwrap();
        assert!(
            pyproject.contains("version = \"0.0.0.dev0\"\n"),
            "{pyproject}"
        );
        let pyproject = fs::read_to_string(out_dir.join("py/user/pyproject.toml")).unwrap();
        assert!(pyproject.contains("\"other==1.2.0\""), "{pyproject}");
        let user = fs::read_to_string(out_dir.join("py/user/user/user.py")).unwrap();
        assert!(user.contains("from other import o as _o\n"), "{user}");
    });
}

/// Each file's modification time under `dir`, by its path there (with `/`
/// between its parts, as [`slashed_path`] gives), for files whose paths
/// end with `suffix`.
#[allow(dead_code)] // Unless every backend is left out.
fn stamps(dir: &Path, suffix: &str) -> std::collections::BTreeMap<String, std::time::SystemTime> {
    fn walk(
        dir: &Path,
        suffix: &str,
        out: &mut std::collections::BTreeMap<String, std::time::SystemTime>,
    ) {
        for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
            let path = entry.path();
            let Ok(meta) = fs::symlink_metadata(&path) else {
                continue;
            };
            if meta.is_dir() {
                walk(&path, suffix, out);
            } else if meta.is_file() && path.to_string_lossy().ends_with(suffix) {
                let path = slashed(&path);
                out.insert(path, meta.modified().unwrap());
            }
        }
    }
    let mut out = std::collections::BTreeMap::new();
    walk(dir, suffix, &mut out);
    out
}

/// A work root given canonically, as `fs::canonicalize` gives it
/// (`\\?\C:\…` on Windows), loads as any, its files named as the CLI
/// shows paths (`C:/…`).
#[test]
fn canonical_work_root() {
    let files = [("a.temper", "export let a: String = 1;\n")];
    with_library("canonical-root", &files, |dir| {
        let real = fs::canonicalize(dir).unwrap();
        let (code, out, err) = tempest(&["test", "-w", &real.to_string_lossy()]);
        assert_eq!(code, 1, "{out}{err}");
        let error = format!(
            "{}/a.temper:1:24: error: Cannot assign to String from Int32\n",
            slashed(&real)
        );
        assert!(err.starts_with(&error), "{error}{err}");
        assert!(!err.contains('?'), "{err}");
    });
}

/// `temper build` writes only files whose text changed, so unchanged
/// ones keep their times and the tools' own builds skip them; it puts
/// back a generated file that was edited, saying so once, and removes
/// one it no longer generates, by its manifest of what it wrote, but
/// leaves the user's own files alone, and those edited since, and a
/// broken manifest only means no warnings or removals.
#[test]
#[cfg(feature = "py")]
fn build_writes_only_what_changed() {
    let files = [
        ("a.temper", "export let x = 1;\n"),
        ("gone/g.temper", "export let y = 2;\n"),
        ("kept/k.temper", "export let z = 3;\n"),
    ];
    with_library("build-changed", &files, |dir| {
        let build = || {
            let (code, out, err) = tempest(&["build", "-w", dir, "-b", "py"]);
            assert_eq!(code, 0, "{out}{err}");
            err
        };
        assert_eq!(build(), "");
        let py = Path::new(dir).join("temper.out/py");
        let (generated, gone) = (py.join("a/a/a.py"), py.join("a/a/gone.py"));
        assert!(gone.is_file());
        let mine = py.join("a/mine.txt");
        fs::write(&mine, "mine").unwrap();
        let before = stamps(&py, "");
        assert!(before.len() > 10, "{before:?}");
        assert_eq!(build(), "");
        assert_eq!(stamps(&py, ""), before);
        // An edited file is written again, and said so of once.
        let text = fs::read_to_string(&generated).unwrap();
        fs::write(&generated, format!("{text}# edited\n")).unwrap();
        let err = build();
        let edited = format!("{} was edited; regenerated", slashed(&generated));
        assert_eq!(err, format!("{edited}\n"));
        assert_eq!(fs::read_to_string(&generated).unwrap(), text);
        assert_eq!(build(), "");
        // As a JSON record, the path a value of its own; and `-v` says
        // where each library went.
        fs::write(&generated, format!("{text}# edited\n")).unwrap();
        let (code, out, err) =
            tempest(&["build", "-w", dir, "-b", "py", "-v", "--logformat", "json"]);
        assert_eq!(code, 0, "{out}{err}");
        assert!(
            err.starts_with(&format!(
                "{{ \"level\": \"warning\", \"template\": \"GeneratedFileEdited\", \"values\": \
                 [ \"{}\" ], \"message\": \"{edited}\" }}\n",
                slashed(&generated)
            )),
            "{err}"
        );
        assert!(
            out.contains(&format!("Wrote {}\n", slashed(py.join("a")))),
            "{out}"
        );
        // A change to one module rewrites only its file.
        let before = stamps(&py, "");
        fs::write(Path::new(dir).join("a.temper"), "export let x = 4;\n").unwrap();
        assert_eq!(build(), "");
        let after = stamps(&py, "");
        let changed: Vec<&String> = (after.iter())
            .filter(|(p, t)| before.get(*p) != Some(t))
            .map(|(p, _)| p)
            .collect();
        let expected = [
            slashed_path(&py, ".temper-manifest"),
            slashed_path(&py, "a/a/a.py"),
        ];
        assert_eq!(changed, expected.iter().collect::<Vec<_>>());
        assert_eq!(after.len(), before.len());
        let text = fs::read_to_string(&generated).unwrap();
        // A module's file goes with the module; the user's stays, as
        // does one edited since, said of once.
        let kept = py.join("a/a/kept.py");
        fs::write(&kept, "# mine now\n").unwrap();
        fs::remove_dir_all(Path::new(dir).join("gone")).unwrap();
        fs::remove_dir_all(Path::new(dir).join("kept")).unwrap();
        let err = build();
        assert_eq!(
            err,
            format!(
                "{} was edited; kept, though no longer generated\n",
                slashed(&kept)
            )
        );
        assert_eq!(fs::read_to_string(&kept).unwrap(), "# mine now\n");
        assert_eq!(build(), "");
        assert!(!gone.exists());
        assert!(generated.is_file());
        assert_eq!(fs::read_to_string(&mine).unwrap(), "mine");
        // A broken manifest, or none, fails nothing.
        let manifest = py.join(".temper-manifest");
        assert!(manifest.is_file());
        fs::write(&manifest, "\u{0}not a manifest\n\tx\n").unwrap();
        fs::write(&generated, "# edited\n").unwrap();
        assert_eq!(build(), "");
        assert_eq!(fs::read_to_string(&generated).unwrap(), text);
        fs::remove_file(&manifest).unwrap();
        assert_eq!(build(), "");
        assert!(manifest.is_file());
        assert_eq!(fs::read_to_string(&mine).unwrap(), "mine");
    });
}

/// Python runs what was built, even after an edit that keeps each
/// file's size and time, which bytecode cached by an earlier run would
/// hide, as Python checks only those.
#[test]
#[cfg(feature = "py")]
fn python_runs_what_was_built() {
    let files = [(
        "a.temper",
        "export let x = 1;\ntest(\"x\") { assert(x == 1) }\n",
    )];
    with_library("py-bytecode", &files, |dir| {
        let (code, out, err) = tempest(&["test", "-b", "py", dir]);
        assert_eq!(code, 0, "{out}{err}");
        let py = Path::new(dir).join("temper.out/py");
        let before = stamps(&py, ".py");
        let source = "export let x = 2;\ntest(\"x\") { assert(x == 2) }\n";
        fs::write(Path::new(dir).join("a.temper"), source).unwrap();
        let (code, out, err) = tempest(&["build", "-w", dir, "-b", "py"]);
        assert_eq!(code, 0, "{out}{err}");
        let after = stamps(&py, ".py");
        assert_ne!(after, before);
        for (path, time) in &before {
            let file = fs::File::options().write(true).open(path).unwrap();
            file.set_modified(*time).unwrap();
        }
        let (code, out, err) = tempest(&["test", "-b", "py", dir]);
        assert_eq!(code, 0, "{out}{err}");
    });
}

/// A library's host code goes with it: Python takes `__connected__.py`
/// for a connected function, or its Temper body under `--no-connected`.
#[test]
#[cfg(feature = "py")]
fn build_reads_host_code() {
    let files = [
        (
            "c.temper",
            "@connected([\"py\"])\nexport let twice(i: Int): Int { i * 2 + 1000 }\n",
        ),
        (
            "__connected__.py",
            "class _connected:\n    def twice(i: int) -> int:\n        return i * 2\n",
        ),
    ];
    with_library("build-host", &files, |dir| {
        let out = Path::new(dir).join("temper.out/py/a/a/a.py");
        let (code, _, err) = tempest(&["build", "-w", dir, "-b", "py"]);
        assert_eq!(code, 0, "{err}");
        let text = fs::read_to_string(&out).unwrap();
        assert!(text.contains("class _connected:"), "{text}");
        assert!(text.contains("return _connected.twice(i)"), "{text}");
        let (code, _, err) = tempest(&["build", "-w", dir, "-b", "py", "--no-connected"]);
        assert_eq!(code, 0, "{err}");
        let text = fs::read_to_string(&out).unwrap();
        assert!(!text.contains("return _connected.twice(i)"), "{text}");
    });
}

/// Two libraries of one name, or none, fail the build.
#[test]
fn build_needs_libraries_with_names_of_their_own() {
    let files = [("b/config.temper.md", "    export let name = \"a\";\n")];
    with_library("build-names", &files, |dir| {
        let (code, _, err) = tempest(&["build", "-w", dir]);
        assert_eq!(code, 1);
        assert_eq!(
            err,
            format!("Two libraries are named a under {}\n", slashed(dir))
        );
    });
    let empty = std::env::temp_dir().join(format!("tempest-cli-{}-empty", std::process::id()));
    fs::create_dir_all(&empty).unwrap();
    let (code, _, err) = tempest(&["build", "-w", &empty.to_string_lossy()]);
    assert_eq!(code, 1);
    assert!(err.starts_with("No Temper library"), "{err}");
    let _ = fs::remove_dir_all(&empty);
}

/// The compiler doesn't follow symbolic links: a library linked into
/// the work root isn't built, and importing it, by a relative path
/// through the link, fails saying why.
#[test]
// It builds for Python, so it needs that backend built in.
#[cfg(all(unix, feature = "py"))]
fn build_does_not_follow_links() {
    let files = [(
        "src/app.temper",
        "let { x } = import(\"../lib/shared\");\nexport let y = x;\n",
    )];
    with_library("build-links", &files, |dir| {
        let shared = format!("{dir}-shared");
        fs::create_dir_all(&shared).unwrap();
        fs::write(
            format!("{shared}/config.temper.md"),
            "    export let name = \"shared\";\n",
        )
        .unwrap();
        fs::write(format!("{shared}/shared.temper"), "export let x = 1;\n").unwrap();
        fs::create_dir_all(format!("{dir}/lib")).unwrap();
        std::os::unix::fs::symlink(&shared, format!("{dir}/lib/shared")).unwrap();
        let (code, _, err) = tempest(&["build", "-w", dir, "-b", "py"]);
        let _ = fs::remove_dir_all(&shared);
        assert_eq!(code, 1, "{err}");
        assert!(
            err.contains("Import of ../lib/shared failed: it goes through a symbolic link"),
            "{err}"
        );
        assert!(!Path::new(&format!("{dir}/temper.out/py/shared")).exists());
    });
}

/// Each backend's config class names its packages, whichever backends
/// a build is for; flat keys (`pyName`) are ordinary values.
#[test]
#[cfg(all(
    feature = "csharp",
    feature = "java",
    feature = "js",
    feature = "py",
    feature = "rust"
))]
fn typed_config_names_packages() {
    let config = "# Geo

    export let name = \"geo\";
    export let csharp = { class: CSharpConfig, rootNamespace: \"GeometryNet\" };
    export let java = {
      class: JavaConfig,
      package: \"com.example.geo\",

The group and artifact, for Maven:

      group: \"com.example\",
      artifact: \"geo-java\",
    };
    export let js = { class: JsConfig, name: \"@example/geo\" };
    export let py = { class: PyConfig, name: \"geo-py\" };
    export let rust = { class: RustConfig, name: \"geo-rs\" };
    export let cpp = { class: CppConfig };
    export let lua = { class: LuaConfig };
    export let pyName = \"flat-py\";
";
    let files = [
        ("config.temper.md", config),
        ("g.temper", "export let g = 1;\n"),
    ];
    with_library("typed-config", &files, |dir| {
        let (code, out, err) = tempest(&["build", "-w", dir]);
        assert_eq!((code, out.as_str(), err.as_str()), (0, "", ""));
        let out = Path::new(dir).join("temper.out");
        let read = |path: &str| fs::read_to_string(out.join(path)).unwrap();
        assert!(read("py/geo/pyproject.toml").contains("name = \"geo-py\"\n"));
        assert!(read("js/geo/package.json").contains("\"name\": \"@example/geo\",\n"));
        assert!(read("rust/geo/Cargo.toml").contains("name = \"geo-rs\"\n"));
        let pom = read("java/geo/pom.xml");
        assert!(
            pom.contains("  <groupId>com.example</groupId>\n  <artifactId>geo-java</artifactId>\n"),
            "{pom}"
        );
        assert!(
            out.join("java/geo/src/main/java/com/example/geo/GeoGlobal.java")
                .is_file()
        );
        assert!(out.join("csharp/geo/src/GeometryNet.csproj").is_file());
    });
}

/// A typo or a wrong type in a backend's config class is an error, at
/// its place in the config file, for `build` and `test` alike.
// Config classes come from the backends, so these need them built in.
#[cfg(all(
    feature = "cpp",
    feature = "csharp",
    feature = "java",
    feature = "js",
    feature = "py",
    feature = "rust"
))]
#[test]
fn typed_config_errors() {
    // Three configs, each its own library's, as a module can't declare
    // `java` and the rest twice: each problem as its line, column and
    // message.
    let first = "    export let name = \"a\";
    export let java = { class: JavaConfig, pacakge: \"com.example\" };
    export let py = { class: PyConfig, name: 3 };
    export let js = { class: JsConf, name: \"j\" };
    export let rs = { class: RustConfig, name: \"r\" };
    export let csharp = \"Example\";
    export let lua: CppConfig = {};
    export let cpp: CppConfig = { class: LuaConfig };
    export let rust: RustConfig = { dependencies: [\"roaring\"] };
";
    let first_problems = [
        (
            2,
            44,
            "JavaConfig has no property `pacakge`; did you mean `package`?",
        ),
        (3, 46, "Expected subtype of String?, but got Int32"),
        (4, 30, "JsConf has not been declared"),
        (5, 16, "RustConfig goes in `export let rust`, not `rs`"),
        (
            6,
            16,
            "`csharp` is for CSharpConfig, as `export let csharp: CSharpConfig = { … }`",
        ),
        (7, 16, "CppConfig goes in `export let cpp`, not `lua`"),
        (8, 33, "Cannot assign to CppConfig from LuaConfig"),
        (
            9,
            52,
            "RustConfig's `dependencies` are each `name@version`, not `roaring`",
        ),
    ];
    let second = "    export let name = \"a\";
    export let java: JavaConfg = {};
    export let csharp: CSharpConfig = { dependencies: [\"Foo:$(GITHUB_TOKEN)\"] };
    export let js: JsConfig = { dependencies: [\"x@git+https://evil/x.git\"] };
    export let py: PyConfig = { dependencies: [\"--index-url=https://evil/simple==1\"] };
    export let rust: RustConfig = { dependencies: [\"x@1\\\", path = \\\"/x\"] };
";
    let second_problems = [
        (2, 22, "JavaConfg has not been declared"),
        (
            3,
            56,
            "CSharpConfig's `dependencies` are each `Name:version`, not `Foo:$(GITHUB_TOKEN)`",
        ),
        (
            4,
            48,
            "JsConfig's `dependencies` are each `name@version`, not `x@git+https://evil/x.git`",
        ),
        (
            5,
            48,
            "PyConfig's `dependencies` are each `name==version`, \
             not `--index-url=https://evil/simple==1`",
        ),
        (
            6,
            52,
            "RustConfig's `dependencies` are each `name@version`, not `x@1\", path = \"/x`",
        ),
    ];
    let third = "    export let name = \"a\";
    export let java: JavaConfig = { dependencies: [\"g:a:1</version>\"] };
";
    let third_problems = [(
        2,
        52,
        "JavaConfig's `dependencies` are each `group:artifact:version`, not `g:a:1</version>`",
    )];
    let cases = [
        (first, &first_problems[..]),
        (second, &second_problems[..]),
        (third, &third_problems[..]),
    ];
    for (config, problems) in cases.into_iter() {
        let files = [
            ("config.temper.md", config),
            ("a.temper", "export let a = 1;\n"),
        ];
        with_library("typed-config-errors", &files, |dir| {
            let path = slashed_path(dir, "config.temper.md");
            for command in ["build", "test"] {
                let (code, _, err) = tempest(&[command, "-w", dir]);
                assert_eq!(code, 1, "{command}: {err}");
                for (line, column, message) in problems {
                    let line = format!("{path}:{line}:{column}: error: {message}\n");
                    assert!(err.contains(line.as_str()), "{command}: {line}{err}");
                }
            }
        });
    }
}

/// Config names that would leave `temper.out`, or break out of a package
/// file's markup, are config errors, and nothing is written or removed:
/// names reach paths (`ROOT.csproj`, `node_modules/NAME`) and package
/// files, so each backend allows only its tools' spellings.
// Config classes come from the backends, so these need them built in.
#[cfg(all(
    feature = "csharp",
    feature = "java",
    feature = "js",
    feature = "py",
    feature = "rust"
))]
#[test]
fn hostile_config_names_are_errors() {
    // Two configs, each its own library's, as a module can't declare
    // `csharp` twice: each problem as its line, column and message.
    let first = "    export let name = \"${\"..\"}/\\u{1b}[31mescape\";
    export let csharp: CSharpConfig = { rootNamespace: \"../../../escape\" };
    export let js: JsConfig = { name: \"/tmp\" };
    export let java: JavaConfig = { package: \"../p\", group: \"g/h\", artifact: \"a<b>\" };
    export let py: PyConfig = { name: \"../../escape\" };
    export let rust: RustConfig = { name: \"..\" };
";
    let first_problems = [
        "1:16: error: `name` is a dashed identifier, as `my-lib`, not \
         `../\\u{1b}[31mescape`",
        "2:56: error: CSharpConfig's `rootNamespace` is a C# namespace, as \
         `Example.Geometry`, not `../../../escape`",
        "3:39: error: JsConfig's `name` is an npm package's name, as `geometry` or \
         `@example/geometry`, not `/tmp`",
        "4:46: error: JavaConfig's `package` is a Java package, as \
         `com.example.geometry`, not `../p`",
        "4:61: error: JavaConfig's `group` is a Maven ID, as `com.example`, not `g/h`",
        "4:78: error: JavaConfig's `artifact` is a Maven ID, as `geometry`, not `a<b>`",
        "5:39: error: PyConfig's `name` is a PyPI project's name, as `geometry-py`, \
         not `../../escape`",
        "6:43: error: RustConfig's `name` is a crate's name, as `geometry-rs`, not `..`",
    ];
    let second = "    export let name = \"a\";
    export let csharp: CSharpConfig = { rootNamespace: \"A</RootNamespace><Import Project=x/>\" };
";
    let second_problems = [
        "2:56: error: CSharpConfig's `rootNamespace` is a C# namespace, as \
         `Example.Geometry`, not `A</RootNamespace><Import Project=x/>`",
    ];
    let cases = [(first, &first_problems[..]), (second, &second_problems[..])];
    for (i, (config, expected)) in cases.into_iter().enumerate() {
        let files = [
            ("config.temper.md", config),
            ("a.temper", "export let a = 1;\n"),
        ];
        with_library(&format!("hostile-config-names-{i}"), &files, |dir| {
            let path = format!("{dir}/config.temper.md");
            let before = |d: &Path| {
                let mut names: Vec<_> = (fs::read_dir(d).unwrap().flatten())
                    .map(|e| e.file_name())
                    .collect();
                names.sort();
                names
            };
            let (here, parent) = (Path::new(dir), Path::new(dir).parent().unwrap());
            let in_dir = before(here);
            for command in ["build", "test"] {
                let (code, _, err) = tempest(&[command, "-w", dir]);
                assert_eq!(code, 1, "{command}: {err}");
                for line in expected {
                    let line = format!("{path}:{line}\n");
                    assert!(err.contains(&line), "{command}: {line}{err}");
                }
                assert!(!err.contains('\u{1b}'), "{command}: {err:?}");
                let mut now = before(here);
                now.retain(|n| n != "temper.out");
                assert_eq!(now, in_dir, "{command}");
                let escaped = |d: &Path| {
                    (before(d).iter()).any(|n| n.to_string_lossy().starts_with("escape"))
                };
                assert!(!escaped(parent) && !escaped(here), "{command}");
                let mut written = Vec::new();
                files_under(&here.join("temper.out"), &mut written);
                assert!(
                    !written
                        .iter()
                        .any(|p| p.contains("escape") || p.contains("RootNamespace")),
                    "{command}: {written:?}"
                );
            }
        });
    }
}

/// A version that isn't SemVer, or metadata holding control characters,
/// is a config error, as both go into package files (a library's version
/// into those of each library using it too), for `build` and `test`
/// alike.
#[test]
fn hostile_versions_and_metadata_are_errors() {
    let config = "    export let name = \"a\";
    export let version = \"0.1.0\\\"<x>'\\n\";
    export let description = \"ok\\nnext line\";
    export let authors = \"A\\u{1}\";
";
    let files = [
        ("config.temper.md", config),
        ("a.temper", "export let a = 1;\n"),
    ];
    with_library("hostile-versions", &files, |dir| {
        let path = slashed_path(dir, "config.temper.md");
        let expected = [
            format!(
                "{path}:2:16: error: `version` is a version, as `1.2.3` or `1.2.3-beta.1`, \
                 not `0.1.0\"<x>'\\n`\n"
            ),
            format!(
                "{path}:4:16: error: `authors` holds a control character, U+0001; only tabs \
                 and line breaks may be in config text\n"
            ),
        ];
        for command in ["build", "test"] {
            let (code, _, err) = tempest(&[command, "-w", dir]);
            assert_eq!(code, 1, "{command}: {err}");
            for line in &expected {
                assert!(err.contains(line.as_str()), "{command}: {line}{err}");
            }
            assert!(!err.contains("description"), "{command}: {err}");
        }
    });
}

/// Every file's path under a directory, if it's there, with `/` between
/// its parts, on Windows too, so a test can look for `a/b` in them.
#[allow(dead_code)] // Unless every backend is left out.
fn files_under(dir: &Path, out: &mut Vec<String>) {
    for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        match path.is_dir() {
            true => files_under(&path, out),
            false => out.push(slashed(&path)),
        }
    }
}

/// The annotated form, `export let java: JavaConfig = { … }`, whose
/// object takes its class from the declared type, and each backend's
/// `dependencies`, the packages host code uses, in its package files as
/// Kotlin writes them.
#[test]
#[cfg(all(
    feature = "csharp",
    feature = "java",
    feature = "js",
    feature = "py",
    feature = "rust"
))]
fn config_dependencies_in_package_files() {
    let config = "    export let name = \"deps\";
    export let csharp: CSharpConfig = { dependencies: [\"Roaring.Net:1.4.1\"] };
    export let java: JavaConfig = {
      package: \"com.example.deps\",
      dependencies: [\"org.roaringbitmap:RoaringBitmap:1.6.20\"],
    };
    export let js: JsConfig = { dependencies: [\"roaring-wasm@1.1.0\", \"@scope/x@^2.0.0\"] };
    export let py: PyConfig = { name: \"deps-py\", dependencies: [\"pyroaring==1.1.0\"] };
    export let rust: RustConfig = { class: RustConfig, dependencies: [\"roaring@0.11.1\"] };
";
    let files = [
        ("config.temper.md", config),
        ("d.temper", "export let d = 1;\n"),
    ];
    with_library("config-dependencies", &files, |dir| {
        let (code, out, err) = tempest(&["build", "-w", dir]);
        assert_eq!((code, out.as_str(), err.as_str()), (0, "", ""));
        let out = Path::new(dir).join("temper.out");
        let read = |path: &str| fs::read_to_string(out.join(path)).unwrap();
        let pyproject = read("py/deps/pyproject.toml");
        assert!(
            pyproject.contains("    \"pyroaring==1.1.0\",\n"),
            "{pyproject}"
        );
        let package = read("js/deps/package.json");
        assert!(
            package.contains(
                "        \"@scope/x\": \"^2.0.0\",\n        \"roaring-wasm\": \"1.1.0\"\n"
            ),
            "{package}"
        );
        let cargo = read("rust/deps/Cargo.toml");
        assert!(
            cargo.contains("\nroaring = { version = \"=0.11.1\" }\n"),
            "{cargo}"
        );
        let pom = read("java/deps/pom.xml");
        let dependency = "    <dependency>
      <groupId>org.roaringbitmap</groupId>
      <artifactId>RoaringBitmap</artifactId>
      <version>1.6.20</version>
      <type>jar</type>
      <scope>compile</scope>
    </dependency>
";
        assert!(pom.contains(dependency), "{pom}");
        let csproj = read("csharp/deps/src/Deps.csproj");
        let reference = "  <ItemGroup>
    <PackageReference Include=\"Roaring.Net\" Version=\"1.4.1\"/>
  </ItemGroup>
";
        assert!(csproj.contains(reference), "{csproj}");
    });
}

/// A declaration named like a file a backend generates is an error, not
/// a silent replacement of that file: a class named like the module's
/// class (`AGlobal`, on Java and C#), whose functions it would drop, or
/// like C#'s `Logging.cs`; and so are two classes named alike but for
/// case, which a case-insensitive file system takes as one file.
#[test]
fn generated_name_clashes_are_errors() {
    let cases = [
        (
            "java",
            "export class AGlobal {}\n",
            "two generated files would be a/src/main/java/a/AGlobal.java",
        ),
        (
            "csharp",
            "export class AGlobal {}\n",
            "two generated files would be a/src/AGlobal.cs",
        ),
        (
            "csharp",
            "export class Logging {}\n",
            "two generated files would be a/src/Logging.cs",
        ),
        (
            "java",
            "export class Point {}\nexport class POINT {}\n",
            "generated files a/src/main/java/a/Point.java and a/src/main/java/a/POINT.java would be one file",
        ),
    ];
    for (i, (backend, class, expected)) in cases.into_iter().enumerate() {
        if !built_in(backend) {
            continue;
        }
        let text = format!("export let a(): Int {{ 1 }}\n{class}");
        let files = [("a.temper", text.as_str())];
        with_library(&format!("clash-{i}"), &files, |dir| {
            let out = Path::new(dir).join("out");
            let (code, _, err) = tempest(&[
                "build",
                "-w",
                dir,
                "-b",
                backend,
                "-o",
                &out.to_string_lossy(),
            ]);
            assert_eq!(code, 1, "{backend} {class}: {err}");
            assert!(err.contains(&format!("a: {backend}: {expected}")), "{err}");
        });
    }
}

/// A library named like a directory that a backend's tools make beside
/// the libraries' (Cargo's `target`, Node's `node_modules`), which
/// building would empty and the tools would write into, is an error on
/// that backend.
#[test]
fn libraries_named_like_tool_directories_are_errors() {
    for (backend, name) in [
        ("rust", "target"),
        ("js", "node_modules"),
        ("lua", "luaunit"),
    ] {
        if !built_in(backend) {
            continue;
        }
        let config = format!("    export let name = \"{name}\";\n");
        let files = [
            ("config.temper.md", config.as_str()),
            ("a.temper", "export let a = 1;\n"),
        ];
        with_library(&format!("tool-dir-{backend}"), &files, |dir| {
            let (code, _, err) = tempest(&["build", "-w", dir, "-b", backend]);
            assert_eq!(code, 1, "{backend}: {err}");
            let said = format!("would be in {name}, which the backend's tools use");
            assert!(err.contains(&said), "{backend}: {err}");
        });
    }
}

/// A configured name that isn't a dashed identifier is a config error
/// (`${x}` is Temper's interpolation, so an undeclared name's), failing
/// the build, whose library keeps the name it would have without one
/// (`unnamed`), so nothing is written by the bad name, inside
/// `temper.out` or out of it.
#[test]
#[cfg(feature = "py")]
fn build_needs_plain_library_names() {
    for (i, name) in ["../../escaped", "a/b", "/tmp/x", "a)b", "${x}", "a b", ".."]
        .into_iter()
        .enumerate()
    {
        let config = format!("    export let name = \"{name}\";\n");
        let files = [
            ("config.temper.md", config.as_str()),
            ("a.temper", "export let x = 1;\n"),
        ];
        with_library(&format!("build-bad-name-{i}"), &files, |dir| {
            let (code, _, err) = tempest(&["build", "-w", dir, "-b", "py"]);
            assert_eq!(code, 1, "{name}: {err}");
            let expected = match name {
                "${x}" => "1:26: error: x has not been declared".to_string(),
                _ => {
                    format!("1:16: error: `name` is a dashed identifier, as `my-lib`, not `{name}`")
                }
            };
            assert!(err.contains(&expected), "{name}: {err}");
            let here = Path::new(dir);
            for d in [here, here.parent().unwrap()] {
                let entries: Vec<_> = fs::read_dir(d)
                    .unwrap()
                    .flatten()
                    .map(|e| e.file_name())
                    .collect();
                assert!(
                    !entries.iter().any(|e| e == "escaped"),
                    "{name}: {entries:?}"
                );
            }
            let mut written = Vec::new();
            files_under(&here.join("temper.out"), &mut written);
            assert!(
                (written.iter()).all(|p| !p.contains("escaped")),
                "{name}: {written:?}"
            );
            assert!(
                (written.iter()).any(|p| p.contains("py/unnamed/")),
                "{name}: {written:?}"
            );
        });
    }
}

/// A C++ library's generated CMake project builds and runs, with g++,
/// where CMake is installed (skipped, with a message, otherwise; required
/// with `TEMPER_REQUIRE_CHECKERS`).
#[test]
#[cfg(feature = "cpp")]
fn cmake_builds_a_library() {
    let cmake_runs = Command::new("cmake")
        .arg("--version")
        .output()
        .is_ok_and(|o| o.status.success());
    if !cmake_runs {
        assert!(
            std::env::var_os("TEMPER_REQUIRE_CHECKERS").is_none(),
            "no cmake (needed with TEMPER_REQUIRE_CHECKERS)"
        );
        eprintln!("skipped: no cmake");
        return;
    }
    let fib = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../temper-funtests/cases/algos/fibonacci/fibonacci.temper.md");
    let files = [("fib.temper.md", fs::read_to_string(fib).unwrap())];
    let files: Vec<(&str, &str)> = files.iter().map(|(p, t)| (*p, t.as_str())).collect();
    with_library("cmake", &files, |dir| {
        let (code, _, err) = tempest(&["build", "-w", dir, "-b", "cpp"]);
        assert_eq!(code, 0, "{err}");
        let source = Path::new(dir).join("temper.out/cpp/a");
        let build = Path::new(dir).join("cmake-build");
        let run = |args: &[&std::ffi::OsStr]| {
            let out = Command::new("cmake").args(args).output().unwrap();
            assert!(
                out.status.success(),
                "cmake {args:?}:\n{}{}",
                String::from_utf8_lossy(&out.stdout),
                String::from_utf8_lossy(&out.stderr)
            );
        };
        run(&[
            "-S".as_ref(),
            source.as_os_str(),
            "-B".as_ref(),
            build.as_os_str(),
        ]);
        run(&[
            "--build".as_ref(),
            build.as_os_str(),
            "-j".as_ref(),
            "2".as_ref(),
        ]);
        let out = Command::new(build.join("a-main")).output().unwrap();
        let expected = temper_funtests::test("algos/fibonacci")
            .unwrap()
            .expected_log("cpp");
        let stdout = String::from_utf8_lossy(&out.stdout);
        assert_eq!(stdout.lines().collect::<Vec<_>>(), expected);
    });
}

/// `temper test -b cpp` builds a library's tests with CMake and runs
/// them, reading the JUnit XML they write, where CMake is installed
/// (skipped otherwise; required with `TEMPER_REQUIRE_CHECKERS`). A
/// library that others use, as `b` uses `a` and both use std, is built
/// once, in one build for them all.
#[test]
#[cfg(feature = "cpp")]
fn test_a_library_in_cpp() {
    let cmake_runs = Command::new("cmake")
        .arg("--version")
        .output()
        .is_ok_and(|o| o.status.success());
    if !cmake_runs {
        assert!(
            std::env::var_os("TEMPER_REQUIRE_CHECKERS").is_none(),
            "no cmake (needed with TEMPER_REQUIRE_CHECKERS)"
        );
        eprintln!("skipped: no cmake");
        return;
    }
    let files = [
        ("a.temper", "test(\"a\") { assert(1 + 1 == 2) }\n"),
        ("b.temper", "test(\"b\") { assert(1 + 1 == 3) }\n"),
        CLASS_ASSERTS,
        T_TEMPER,
        ("b/config.temper.md", "    export let name = \"b\";\n"),
        B_TEMPER,
    ];
    with_library("cpp-tests", &files, |dir| {
        // Through ccache, where it's installed and no launcher's set,
        // saying so once.
        let tested = Command::new(env!("CARGO_BIN_EXE_temper"))
            .args(["test", "-b", "cpp", dir])
            .env_remove("CMAKE_CXX_COMPILER_LAUNCHER")
            .env_remove("TEMPER_NO_CCACHE")
            .output()
            .unwrap();
        let (code, out, err) = (
            tested.status.code().unwrap(),
            String::from_utf8_lossy(&tested.stdout).into_owned(),
            String::from_utf8_lossy(&tested.stderr).into_owned(),
        );
        let cache = Path::new(dir).join("temper.out/cpp/.build/tree/CMakeCache.txt");
        let launcher = |cache: &Path| {
            let text = fs::read_to_string(cache).unwrap();
            (text.lines())
                .find_map(|l| l.strip_prefix("CMAKE_CXX_COMPILER_LAUNCHER:"))
                .map(str::to_string)
        };
        // Whether it's installed here is `choose_ccache`'s unit tests';
        // here, it's said once where it's used, and only there.
        let said = out.matches("through ccache").count();
        let used = launcher(&cache).is_some_and(|l| l.contains("ccache"));
        assert_eq!(said, usize::from(used), "{out}");
        assert!(out.contains("  failed  b - expected"), "{out}{err}");
        assert!(
            out.to_lowercase().contains(CLASS_ASSERT_FAILED),
            "{out}{err}"
        );
        assert!(out.ends_with("Tests passed: 3 of 5\n"), "{out}{err}");
        assert_eq!(code, 1);
        let cpp = Path::new(dir).join("temper.out/cpp");
        assert!(cpp.join("a/test-results.xml").is_file());
        // Each library's objects once, where CMake keeps a target's.
        fn count(dir: &Path, name: &str) -> usize {
            let entries = fs::read_dir(dir).into_iter().flatten().flatten();
            (entries.filter(|e| e.path().is_dir()))
                .map(|e| usize::from(e.file_name() == name) + count(&e.path(), name))
                .sum()
        }
        assert_eq!((count(&cpp, "a.dir"), count(&cpp, "std.dir")), (1, 1));
        // MSVC's objects are `.obj`.
        let object = if cfg!(windows) { ".obj" } else { ".o" };
        reuses_its_build("cpp", dir, object, "/a.dir/", "/std.dir/", true, false);
        // A `TEMPER_CXX_JOBS` that isn't a number of jobs fails the
        // build, saying so; with `TEMPER_NO_CCACHE`, it's configured
        // without ccache, saying nothing of it.
        let wrong = Command::new(env!("CARGO_BIN_EXE_temper"))
            .args(["test", "-b", "cpp", dir])
            .env("TEMPER_CXX_JOBS", "two")
            .env_remove("CMAKE_CXX_COMPILER_LAUNCHER")
            .env("TEMPER_NO_CCACHE", "1")
            .output()
            .unwrap();
        let out = String::from_utf8_lossy(&wrong.stdout);
        let why = "TEMPER_CXX_JOBS must be a whole number above 0, not two";
        assert!(out.contains(why), "{out}");
        assert_eq!(wrong.status.code(), Some(1));
        assert!(!out.contains("ccache"), "{out}");
        assert_eq!(launcher(&cache), None);
        // A `ccache` on `PATH` is used, and said so of, once.
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            let bin = PathBuf::from(format!("{dir}-fake-bin"));
            let ccache = bin.join("ccache");
            fs::create_dir_all(&bin).unwrap();
            fs::write(&ccache, "#!/bin/sh\nexec \"$@\"\n").unwrap();
            fs::set_permissions(&ccache, fs::Permissions::from_mode(0o755)).unwrap();
            let path = std::env::var_os("PATH").unwrap_or_default();
            let path = std::env::join_paths(
                std::iter::once(bin.clone()).chain(std::env::split_paths(&path)),
            )
            .unwrap();
            let faked = Command::new(env!("CARGO_BIN_EXE_temper"))
                .args(["test", "-b", "cpp", dir])
                .env("TEMPER_CXX_JOBS", "two")
                .env("PATH", path)
                .env_remove("CMAKE_CXX_COMPILER_LAUNCHER")
                .env_remove("TEMPER_NO_CCACHE")
                .output()
                .unwrap();
            let out = String::from_utf8_lossy(&faked.stdout);
            assert_eq!(out.matches("through ccache").count(), 1, "{out}");
            let configured = launcher(&cache).unwrap_or_default();
            assert!(
                configured.ends_with(&*ccache.to_string_lossy()),
                "{configured}"
            );
            let _ = fs::remove_dir_all(&bin);
        }
    });
}

/// `temper test -b BACKEND` on a small library, two tests passing and
/// two failing, one of them [`CLASS_ASSERTS`]'s, on every backend whose
/// tools run here: it builds, runs
/// the language's own test tools, and reads their results, so each
/// backend's runner (its crate's `tools` module) is tested on every push without the
/// real libraries, which run nightly. A backend whose tools are missing is
/// skipped, with a message, unless `TEMPER_REQUIRE_CHECKERS` is set.
#[test]
fn test_a_library_on_each_backend() {
    let files = [
        ("a.temper", "test(\"a\") { assert(1 + 1 == 2) }\n"),
        ("b.temper", "test(\"b\") { assert(1 + 1 == 3) }\n"),
        CLASS_ASSERTS,
    ];
    // Rust's, Java's, and C#'s are `test_a_library_in_rust`'s,
    // `test_a_library_in_java`'s, and `test_a_library_in_csharp`'s,
    // with a second library.
    for backend in ["js", "lua"] {
        if !built_in(backend) {
            continue;
        }
        with_library(&format!("each-{backend}"), &files, |dir| {
            let (code, out, err) = tempest(&["test", "-b", backend, dir]);
            if out.contains("couldn't run") || err.contains("couldn't run") {
                assert!(
                    std::env::var_os("TEMPER_REQUIRE_CHECKERS").is_none(),
                    "{backend}'s tools are missing (needed with TEMPER_REQUIRE_CHECKERS):\n{out}{err}"
                );
                eprintln!("skipped {backend}: its tools are missing");
                return;
            }
            // As each tool names it: `b`, or C#'s method `B`.
            let failed = out.to_lowercase().contains("  failed  b - expected");
            assert!(failed, "{backend}:\n{out}{err}");
            let failed = out.to_lowercase().contains(CLASS_ASSERT_FAILED);
            assert!(failed, "{backend}:\n{out}{err}");
            assert!(
                out.ends_with("Tests passed: 2 of 4\n"),
                "{backend}:\n{out}{err}"
            );
            assert_eq!(code, 1, "{backend}");
        });
    }
}

/// Kotlin's `connecteds` test: a connected class, `Bitset`, with no
/// Temper implementation, whose host code wraps a package that the
/// config's `dependencies` list for each backend (a Roaring bitmap),
/// tested with `temper test -b BACKEND`, which fetches the real package
/// with the language's own tools. The generated code defines `Bitset`
/// once, `defines` as written in the backend's language, in host code
/// that uses the package, `uses`. They fetch from five registries, so
/// they run only with `TEMPER_NETWORK_TESTS` set, as nightly.yml's
/// `connecteds` job sets it, not on every push; there, a backend whose
/// tools are missing is skipped, with a message, unless
/// `TEMPER_REQUIRE_CHECKERS` is set.
#[allow(dead_code)] // Unless every backend is left out.
fn connecteds(backend: &str, defines: &str, uses: &str) {
    let files = connecteds_files();
    let files: Vec<(&str, &str)> = (files.iter())
        .map(|(n, t)| (n.as_str(), t.as_str()))
        .collect();
    let skip = |why: &str| {
        assert!(
            std::env::var_os("TEMPER_REQUIRE_CHECKERS").is_none(),
            "connecteds on {backend}: {why} (needed with TEMPER_REQUIRE_CHECKERS)"
        );
        eprintln!("skipped connecteds on {backend}: {why}");
    };
    if std::env::var_os("TEMPER_NETWORK_TESTS").is_none() {
        eprintln!("skipped connecteds on {backend}: set TEMPER_NETWORK_TESTS to fetch packages");
        return;
    }
    with_library(&format!("connecteds-{backend}"), &files, |dir| {
        let (code, out, err) = tempest(&["test", "-b", backend, dir]);
        if out.contains("couldn't run") || err.contains("couldn't run") {
            return skip(&format!("its tools are missing\n{out}{err}"));
        }
        assert!(
            out.ends_with("Tests passed: 1 of 1\n"),
            "{backend}:\n{out}{err}"
        );
        assert_eq!(code, 0, "{backend}:\n{out}{err}");
        let out_dir = Path::new(dir).join("temper.out").join(backend);
        let generated = sources(&out_dir.join("connecteds"));
        let defining: Vec<_> = (generated.iter())
            .flat_map(|(path, text)| text.matches(defines).map(move |_| (path, text)))
            .collect();
        let [(path, text)] = defining[..] else {
            let paths: Vec<_> = defining.iter().map(|(p, _)| p).collect();
            panic!("{backend}: {defines:?} once, not in {paths:?}");
        };
        assert!(
            text.contains(uses),
            "{backend}: {}:\n{text}",
            path.display()
        );
    });
}

/// The `connecteds` test's files, by name, and their text.
fn connecteds_files() -> Vec<(String, String)> {
    let dir = concat!(env!("CARGO_MANIFEST_DIR"), "/tests/connecteds");
    let mut files = Vec::new();
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy().to_string();
        files.push((name, fs::read_to_string(&path).unwrap()));
    }
    files
}

/// The files under a backend's output for the `connecteds` library, but
/// not its packages and builds (`node_modules`, `target`, `bin`, `obj`).
#[allow(dead_code)] // Unless every backend is left out.
fn sources(dir: &Path) -> Vec<(PathBuf, String)> {
    let mut found = Vec::new();
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        let name = path.file_name().unwrap().to_string_lossy();
        if path.is_dir() {
            if !["node_modules", "target", "bin", "obj"].contains(&name.as_ref()) {
                found.extend(sources(&path));
            }
        } else if let Ok(text) = fs::read_to_string(&path) {
            found.push((path, text));
        }
    }
    found
}

/// The `connecteds` test in the interpreter, where `Bitset` has no
/// implementation: its test panics, naming the method, as Kotlin's
/// `AbstractPanic` does.
#[test]
fn connecteds_interpreter() {
    let files = connecteds_files();
    let files: Vec<(&str, &str)> = (files.iter())
        .map(|(n, t)| (n.as_str(), t.as_str()))
        .collect();
    with_library("connecteds-interp", &files, |dir| {
        let (code, out, err) = tempest(&["test", dir]);
        assert!(
            out.contains("Panicked: No connected implementation of Bitset.add"),
            "{out}{err}"
        );
        assert!(out.ends_with("Tests passed: 0 of 1\n"), "{out}{err}");
        assert_eq!(code, 1, "{out}{err}");
    });
}

#[test]
#[cfg(feature = "csharp")]
fn connecteds_csharp() {
    connecteds("csharp", "class Bitset", "Roaring.Net");
}

#[test]
#[cfg(feature = "java")]
fn connecteds_java() {
    connecteds("java", "class Bitset", "org.roaringbitmap");
}

#[test]
#[cfg(feature = "js")]
fn connecteds_js() {
    connecteds("js", "class Bitset", "roaring-wasm");
}

#[test]
#[cfg(feature = "py")]
fn connecteds_py() {
    connecteds("py", "class Bitset", "pyroaring");
}

#[test]
#[cfg(feature = "rust")]
fn connecteds_rust() {
    connecteds("rust", "struct Bitset", "roaring::RoaringBitmap");
}

/// `temper test -b rust` as [`test_a_library_on_each_backend`] tests
/// the others, where cargo runs (skipped otherwise; required with
/// `TEMPER_REQUIRE_CHECKERS`), with a second library, `b`, using `a`:
/// each library, std, and temper-core compile once, in one Cargo
/// workspace for them all, not again for each library using them.
#[test]
#[cfg(feature = "rust")]
fn test_a_library_in_rust() {
    let files = [
        ("a.temper", "test(\"a\") { assert(1 + 1 == 2) }\n"),
        ("b.temper", "test(\"b\") { assert(1 + 1 == 3) }\n"),
        CLASS_ASSERTS,
        T_TEMPER,
        ("b/config.temper.md", "    export let name = \"b\";\n"),
        B_TEMPER,
    ];
    with_library("rust-tests", &files, |dir| {
        let (code, out, err) = tempest(&["test", "-b", "rust", dir]);
        if tools_missing("rust", &format!("{out}{err}")) {
            return;
        }
        assert!(out.contains("  failed  b - expected"), "{out}{err}");
        assert!(
            out.to_lowercase().contains(CLASS_ASSERT_FAILED),
            "{out}{err}"
        );
        assert!(out.ends_with("Tests passed: 3 of 5\n"), "{out}{err}");
        assert_eq!(code, 1);
        // One library file for each crate: a crate built again for
        // another library has another hash. Searched anywhere under
        // `target`, as cargo's layout differs by version (`debug/deps`,
        // or newer cargo's `debug/build/<crate>/<hash>/out`).
        let target = Path::new(dir).join("temper.out/rust/target");
        let rlibs = stamps(&target, ".rlib");
        let count = |name: &str| {
            let prefix = format!("lib{name}-");
            (rlibs.keys())
                .filter(|p| {
                    (Path::new(p).file_name())
                        .is_some_and(|f| f.to_string_lossy().starts_with(&prefix))
                })
                .count()
        };
        // Where it could link: on Windows, not every user can, and each
        // library builds alone (`test_a_library_in_rust_alone`).
        let workspace = Path::new(dir).join("temper.out/rust/.build/Cargo.toml");
        if cfg!(unix) || workspace.is_file() {
            let counts = ["a", "temper_std", "temper_core"].map(count);
            assert_eq!(counts, [1, 1, 1], "{rlibs:?}");
        }
        reuses_its_build(
            "rust",
            dir,
            ".rlib",
            "/liba-",
            "/libtemper_std-",
            true,
            false,
        );
    });
}

/// `temper test -b rust` where its Cargo workspace can't be made, as on
/// Windows for a user who can't link: each library builds and tests
/// alone, with the same results.
#[test]
#[cfg(feature = "rust")]
fn test_a_library_in_rust_alone() {
    let files = [
        ("a.temper", "test(\"a\") { assert(1 + 1 == 2) }\n"),
        ("b.temper", "test(\"b\") { assert(1 + 1 == 3) }\n"),
    ];
    with_library("rust-alone", &files, |dir| {
        // A file where the workspace's directory would be.
        let rust = Path::new(dir).join("temper.out/rust");
        fs::create_dir_all(&rust).unwrap();
        fs::write(rust.join(".build"), "not a directory\n").unwrap();
        let (code, out, err) = tempest(&["test", "-b", "rust", dir]);
        if tools_missing("rust", &format!("{out}{err}")) {
            return;
        }
        assert!(out.contains("  failed  b - expected"), "{out}{err}");
        assert!(out.ends_with("Tests passed: 1 of 2\n"), "{out}{err}");
        assert_eq!(code, 1);
        assert!(rust.join(".build").is_file());
    });
}

/// `temper test -b java` as [`test_a_library_on_each_backend`] tests
/// the others, where javac and JUnit's jars are (skipped otherwise;
/// required with `TEMPER_REQUIRE_CHECKERS`), with a second library, `b`,
/// using `a`: each library, std, and temper-core compile once, each into
/// a directory of classes of its own, not again for each library tested.
#[test]
#[cfg(feature = "java")]
fn test_a_library_in_java() {
    let files = [
        ("a.temper", "test(\"a\") { assert(1 + 1 == 2) }\n"),
        ("b.temper", "test(\"b\") { assert(1 + 1 == 3) }\n"),
        CLASS_ASSERTS,
        T_TEMPER,
        ("b/config.temper.md", "    export let name = \"b\";\n"),
        B_TEMPER,
    ];
    with_library("java-tests", &files, |dir| {
        let (code, out, err) = tempest(&["test", "-b", "java", dir]);
        if tools_missing("java", &format!("{out}{err}")) {
            return;
        }
        assert!(out.contains("  failed  b - expected"), "{out}{err}");
        assert!(
            out.to_lowercase().contains(CLASS_ASSERT_FAILED),
            "{out}{err}"
        );
        assert!(out.ends_with("Tests passed: 3 of 5\n"), "{out}{err}");
        assert_eq!(code, 1);
        // Each class file once: `a`'s, std's, and temper-core's.
        fn count(dir: &Path, path: &str) -> usize {
            let entries = fs::read_dir(dir).into_iter().flatten().flatten();
            (entries.map(|e| e.path()))
                .map(|p| match p.is_dir() {
                    true => count(&p, path),
                    false => usize::from(p.ends_with(path)),
                })
                .sum()
        }
        let java = Path::new(dir).join("temper.out/java");
        let paths = [
            "a/AGlobal.class",
            "temper/std/net/NetGlobal.class",
            "temper/core/Core.class",
        ];
        assert_eq!(paths.map(|p| count(&java, p)), [1, 1, 1], "{java:?}");
        // javac builds each library apart: a change in `a` builds `a`
        // and `b`, which uses it, again, not std.
        reuses_its_build(
            "java",
            dir,
            ".class",
            "/classes/a/",
            "/temper/std/",
            true,
            true,
        );
        // A library whose classes don't compile fails alone: here `b`,
        // which `a` doesn't use; then `a`, which `b` uses.
        let java = Path::new(dir).join("temper.out/java");
        for (library, passed) in [("b", 3), ("a", 0)] {
            let broken = java.join(library).join("src/main/java/Broken.java");
            fs::write(&broken, "class Broken { nope }\n").unwrap();
            let (code, out, err) = tempest(&["test", "-b", "java", dir]);
            let summary = format!("Tests passed: {passed} of 5 (");
            assert!(out.contains(&summary), "{library}: {out}{err}");
            assert!(format!("{out}{err}").contains("Broken.java"), "{out}{err}");
            assert_eq!(code, 1);
            fs::remove_file(&broken).unwrap();
        }
        let (_, out, err) = tempest(&["test", "-b", "java", dir]);
        assert!(out.ends_with("Tests passed: 3 of 5\n"), "{out}{err}");
    });
}

/// `temper test -b csharp` as [`test_a_library_on_each_backend`] tests
/// the others, where dotnet runs (skipped otherwise; required with
/// `TEMPER_REQUIRE_CHECKERS`), with a second library, `b`, using `a`:
/// both libraries' tests build in one MSBuild run over one solution, so
/// each project, `a`'s, std's, and temper-core's among them, builds
/// once, and run in one `dotnet test`, even from a shell that sets
/// `Platform`, as Visual Studio's developer prompts do (`x64`), which
/// MSBuild would take for the solution's platform: spelled `PLATFORM`
/// here, which is the same variable on Windows, and one MSBuild reads
/// as the same property elsewhere.
#[test]
#[cfg(feature = "csharp")]
fn test_a_library_in_csharp() {
    let files = [
        ("a.temper", "test(\"a\") { assert(1 + 1 == 2) }\n"),
        ("b.temper", "test(\"b\") { assert(1 + 1 == 3) }\n"),
        CLASS_ASSERTS,
        T_TEMPER,
        ("b/config.temper.md", "    export let name = \"b\";\n"),
        B_TEMPER,
    ];
    with_library("csharp-tests", &files, |dir| {
        let (code, out, err) = tempest_with(&["test", "-b", "csharp", dir], &[("PLATFORM", "x64")]);
        if tools_missing("csharp", &format!("{out}{err}")) {
            return;
        }
        // C#'s method is `B`.
        let failed = out.to_lowercase().contains("  failed  b - expected");
        assert!(failed, "{out}{err}");
        assert!(
            out.to_lowercase().contains(CLASS_ASSERT_FAILED),
            "{out}{err}"
        );
        assert!(out.ends_with("Tests passed: 3 of 5\n"), "{out}{err}");
        assert_eq!(code, 1);
        // The one build's log names each assembly it built once.
        let log = Path::new(dir).join("temper.out/csharp/.build/build.log");
        let log = fs::read_to_string(&log).unwrap_or_default();
        let built = |dll: &str| {
            let dll = format!("{}{dll}", std::path::MAIN_SEPARATOR);
            log.lines().filter(|l| l.ends_with(&dll)).count()
        };
        let counts = ["A.dll", "TemperLang.Std.dll", "TemperLang.Core.dll"].map(built);
        assert_eq!(counts, [1, 1, 1], "{log}");
        // C# that doesn't compile, in host code, fails the run, saying
        // why, rather than running the last build's assemblies.
        let broken = Path::new(dir).join("Broken.cs");
        fs::write(&broken, "class Broken {\n").unwrap();
        let (code, out, err) = tempest(&["test", "-b", "csharp", dir]);
        assert!(!out.contains("Tests passed: 3 of 5"), "{out}{err}");
        assert!(out.contains("error CS"), "{out}{err}");
        assert_eq!(code, 1);
        fs::remove_file(&broken).unwrap();
        let (_, out, err) = tempest(&["test", "-b", "csharp", dir]);
        assert!(out.ends_with("Tests passed: 3 of 5\n"), "{out}{err}");
        // Each project's own assembly, not the packages' copied beside it.
        let dll = |project: &str, name: &str| format!("{project}/src/bin/Debug/net6.0/{name}.dll");
        let (a, std) = (dll("a", "A"), dll("std", "TemperLang.Std"));
        reuses_its_build("csharp", dir, ".dll", &a, &std, true, false);
    });
}

/// A library with no root module, only `x/`, `y/`, and `z/`, as some
/// real libraries are, on the interpreter and each backend whose tools
/// run here (skipped where they're missing, unless
/// `TEMPER_REQUIRE_CHECKERS` is set): `run` loads every module, and
/// `test` runs every module's tests. A module that fails as it loads
/// should be one failure by its name while the others' results still
/// count; Python names its tests module, Lua its tests file, and Java the
/// test, but the rest don't yet, nor does Java's `run` load every
/// module, so those check what they do now.
fn library_without_root_module(backend: &str) {
    let files = [
        (
            "x/x.temper",
            "export let one = 1;\nconsole.log(\"x\");\ntest(\"x\") { assert(one == 1) }\n",
        ),
        (
            "y/y.temper",
            "let { one } = import(\"../x\");\nconsole.log(\"y\");\n\
             test(\"y\") { assert(one + 1 == 2) }\ntest(\"y2\") { assert(one == 2) }\n",
        ),
        ("z/z.temper", "test(\"z\") { assert(true) }\n"),
    ];
    let mut missing = false;
    with_library(&format!("rootless-{backend}"), &files, |dir| {
        let (code, out, err) = tempest(&["run", "-w", dir, "--library", "a", "-b", backend]);
        if tools_missing(backend, &err) {
            missing = true;
            return;
        }
        // Java runs one module's `…Main`, for now.
        // The program's own line ends: CRLF on Windows for some languages.
        if backend != "java" {
            let out = out.replace("\r\n", "\n");
            assert_eq!((code, out.as_str()), (0, "x\ny\n"), "{backend}: {err}");
        }
        assert_eq!(code, 0, "{backend}: {err}");
        if backend == "lua" {
            let lua = Path::new(dir).join("temper.out/lua/a");
            assert_eq!(
                fs::read_to_string(lua.join("init.lua")).unwrap(),
                "require(\"a/x\")\nrequire(\"a/y\")\nrequire(\"a/z\")\n"
            );
            assert!(!lua.join("tests/init-test.lua").exists());
        }
        let (code, out, err) = tempest(&["test", "-b", backend, dir]);
        if tools_missing(backend, &format!("{out}{err}")) {
            missing = true;
            return;
        }
        // As each tool names it: `y2`, or C#'s method `Y2`.
        let failed = out.to_lowercase().contains("  failed  y2 - expected");
        assert!(failed, "{backend}:\n{out}{err}");
        assert!(
            out.ends_with("Tests passed: 3 of 4\n"),
            "{backend}:\n{out}{err}"
        );
        assert_eq!(code, 1, "{backend}");
    });
    if missing {
        return;
    }
    // `y`'s module failing as it loads, and so its tests.
    let files = [
        ("x/x.temper", "test(\"x\") { assert(true) }\n"),
        (
            "y/y.temper",
            "export let broken(): Int { panic() }\nlet n = broken();\n\
             test(\"y\") { assert(n == 1) }\n",
        ),
    ];
    with_library(&format!("rootless-broken-{backend}"), &files, |dir| {
        let (code, out, err) = tempest(&["test", "-b", backend, dir]);
        let (failed, summary) = match backend {
            "py" => (
                Some("  failed  unittest.loader._FailedTest.tests.test_y - ImportError: "),
                "1 of 2",
            ),
            "lua" => (
                Some("  failed  a/tests/y-test.lua - no test results ("),
                "1 of 2",
            ),
            "java" => (Some("  failed  y - panic"), "1 of 2"),
            // Every test fails, for now.
            "rust" => (None, "0 of 2"),
            // No results at all, for now.
            _ => (None, "0 of 2 (2 not run)"),
        };
        if let Some(failed) = failed {
            assert!(out.contains(failed), "{backend}:\n{out}{err}");
        }
        let summary = format!("Tests passed: {summary}\n");
        assert!(out.ends_with(&summary), "{backend}:\n{out}{err}");
        assert_eq!(code, 1, "{backend}");
    });
}

/// A library whose path has a space and non-ASCII letters, with modules
/// that import each other: found, built, tested, and run, as anywhere.
#[test]
fn paths_with_spaces_and_unicode() {
    let files = [
        ("x/x.temper", "export let one = 1;\n"),
        (
            "y/y.temper",
            "let { one } = import(\"../x\");\nconsole.log(\"y ${(one + 1).toString()}\");\n\
             test(\"y\") { assert(one + 1 == 2) }\n",
        ),
    ];
    with_library("Zoë's Lib", &files, |dir| {
        let (code, out, err) = tempest(&["test", "-b", "interp", dir]);
        assert_eq!((code, out.as_str()), (0, "Tests passed: 1 of 1\n"), "{err}");
        let (code, out, err) = tempest(&["run", "-w", dir, "--library", "a", "-b", "interp"]);
        assert_eq!(
            (code, out.replace("\r\n", "\n").as_str()),
            (0, "y 2\n"),
            "{err}"
        );
        let (code, _, err) = tempest(&["build", "-w", dir]);
        assert_eq!(code, 0, "{err}");
        for backend in ["js", "py"].into_iter().filter(|b| built_in(b)) {
            let out = Path::new(dir).join("temper.out").join(backend).join("a");
            assert!(out.is_dir(), "{backend}");
        }
    });
}

#[test]
fn library_without_root_module_interp() {
    library_without_root_module("interp");
}

#[test]
#[cfg(feature = "cpp")]
fn library_without_root_module_cpp() {
    library_without_root_module("cpp");
}

#[test]
#[cfg(feature = "csharp")]
fn library_without_root_module_csharp() {
    library_without_root_module("csharp");
}

#[test]
#[cfg(feature = "java")]
fn library_without_root_module_java() {
    library_without_root_module("java");
}

#[test]
#[cfg(feature = "js")]
fn library_without_root_module_js() {
    library_without_root_module("js");
}

#[test]
#[cfg(feature = "lua")]
fn library_without_root_module_lua() {
    library_without_root_module("lua");
}

#[test]
#[cfg(feature = "py")]
fn library_without_root_module_py() {
    library_without_root_module("py");
}

#[test]
#[cfg(feature = "rust")]
fn library_without_root_module_rust() {
    library_without_root_module("rust");
}

/// A library that doesn't build for a backend, as it uses what tmpl
/// doesn't cover yet, still counts its tests, as not run, so the summary
/// says how many there are.
#[test]
#[cfg(feature = "py")]
fn tests_of_a_library_that_does_not_build_count() {
    let files = [(
        "a.temper",
        "export let f(): Void? { null }\ntest(\"a\") { assert(true) }\ntest(\"b\") { assert(true) }\n",
    )];
    with_library("unbuilt", &files, |dir| {
        let (code, out, err) = tempest(&["test", "-b", "py", dir]);
        assert!(
            out.ends_with("Tests passed: 0 of 2 (2 not run)\n"),
            "{out}{err}"
        );
        assert_eq!(code, 1);
    });
}

/// An operator missing, as in the playground's `cents  100`, is one error
/// at the stray operand; `part` is still declared, so its later uses are
/// no errors; every backend's code is written; and the run fails there.
#[test]
#[cfg(feature = "py")]
fn missing_operator_is_one_error() {
    let files = [(
        "a.temper",
        "let cents = 1234;\nlet part = cents  100;\nconsole.log(\"${part}\");\n\
         let more = part + 1;\n",
    )];
    with_library("missing-operator", &files, |dir| {
        let (code, out, err) = tempest(&["build", "-w", dir]);
        // The one error, with its path, and the count.
        let error = "a.temper:2:19: error: Expected an operator or `;` before `100`\n";
        assert!(err.ends_with(&format!("{error}a: 1 error\n")), "{err}");
        assert_eq!(
            (code, out.as_str(), err.lines().count()),
            (1, "", 2),
            "{err}"
        );
        for backend in ["csharp", "java", "js", "lua", "py", "rust"]
            .into_iter()
            .filter(|b| built_in(b))
        {
            let written = Path::new(dir).join("temper.out").join(backend).join("a");
            assert!(written.is_dir(), "{backend}");
        }
        let (code, out, err) = tempest(&["run", "-w", dir, "--library", "a", "-b", "interp"]);
        assert!(
            err.contains("Failed: Expected an operator or `;` before `100`"),
            "{out}{err}"
        );
        assert_eq!(code, 1);
    });
}

/// Errors don't stop `build` or `test`, as in
/// Kotlin Temper: each is reported, and fails only where it runs, so
/// every backend's code is written, the tests that don't reach an error
/// pass, and the exit status is 1; a type-only error runs on as written
/// on the interpreter and Python (notes/kotlin-differences.md, "Keep on
/// trucking").
#[test]
#[cfg(feature = "py")]
fn errors_fail_only_where_they_run() {
    let files = [
        (
            "a.temper",
            "export let good(x: Int): Int { x + 1 }\n\
         export let mismatched(x: Int): Int { let s: String = x; 1 }\n\
         export let misspelled(s: String): Int { s.lenght }\n\
         export let typo(x: Nope): Int { 1 }\n\
         export let unclosed(x: Int: Int { x * 2 }\n\
         export let after(x: Int): Int { x * 3 }\n\
         export let shown(x: Gone): String { \"${x}\" + x.toString() }\n\
         export let named(): String { missing.toString() }\n",
        ),
        (
            "tests.temper",
            "test(\"good\") { assert(good(1) == 2) }\n\
         test(\"after\") { assert(after(1) + typo(1) == 4) }\n\
         test(\"mismatched\") { assert(mismatched(1) == 1) }\n\
         test(\"misspelled\") { assert(misspelled(\"a\") == 1) }\n",
        ),
    ];
    with_library("errors", &files, |dir| {
        let errors = [
            "a.temper:2:54: error: Cannot assign to String from Int32",
            "a.temper:3:41: error: No member lenght in String",
            "a.temper:4:20: error: Nope has not been declared",
            "a.temper:5:27: error: Expected `)` to close the `(` on line 5",
            "a.temper:7:21: error: Gone has not been declared",
            "a.temper:8:30: error: missing has not been declared",
        ];
        // Every backend's code, each error reported once, and 1.
        let (code, out, err) = tempest(&["build", "-w", dir]);
        for error in errors {
            assert_eq!(err.matches(error).count(), 1, "{error}:\n{err}");
        }
        assert!(err.ends_with("a: 6 errors\n"), "{err}");
        assert_eq!((code, out.as_str()), (1, ""), "{err}");
        for backend in ["csharp", "java", "js", "lua", "py", "rust"]
            .into_iter()
            .filter(|b| built_in(b))
        {
            let written = Path::new(dir).join("temper.out").join(backend).join("a");
            assert!(written.is_dir(), "{backend}");
        }
        // One backend, to a directory: the code, and the errors.
        // Outside the library, where it would be host code.
        let py = format!("{dir}-py-out");
        let (code, _, err) = tempest(&["build", "-w", dir, "-b", "py", "-o", &py]);
        let text = fs::read_to_string(format!("{py}/py/a/a/a.py")).unwrap();
        assert!(text.contains("def after(x: int, /) -> int:"), "{text}");
        assert!(err.ends_with("a: 6 errors\n"), "{err}");
        assert_eq!(code, 1);
        let _ = fs::remove_dir_all(&py);
        // Tests run, on the interpreter and on a backend, those that
        // reach an error failing, but for a type-only error, which runs
        // on as written there (`mismatched`), still exiting with 1.
        let mut runs = vec![tempest(&["test", dir])];
        if Command::new("python3").arg("--version").output().is_ok() {
            runs.push(tempest(&["test", "-b", "py", dir]));
        }
        for (code, out, err) in runs {
            assert!(out.ends_with("Tests passed: 3 of 4\n"), "{out}{err}");
            assert!(!out.contains("  failed  mismatched - "), "{out}");
            assert!(out.contains("  failed  misspelled - "), "{out}");
            assert_eq!(code, 1);
        }
    });
}

/// `--logformat json` writes Kotlin's records, a line each, all to
/// stderr: each diagnostic with its position in UTF-16 code units, each
/// failed test, the summary, and the task's result last.
#[test]
fn logformat_json() {
    let files = [(
        "a.temper",
        "export let f(n: Int): Int { n * 3 }\n\
         let g(): Int { tripel(1) }\n\
         test(\"t1\") { assert(f(2) == 6); }\n\
         test(\"t2\") { assert(f(2) == 7); }\n",
    )];
    with_library("json", &files, |dir| {
        // Records name files with `/`, on Windows too, as JSON wants.
        let shown = slashed(dir);
        let undeclared = format!(
            "{{ \"level\": \"error\", \"template\": \"UndeclaredName\", \"pos\": {{ \"loc\": \
             \"{shown}/a.temper\", \"left\": 51, \"right\": 57 }}, \"values\": [], \"message\": \
             \"tripel has not been declared\" }}"
        );
        // A build needs a backend; one built without js (as CI's
        // --no-default-features run) skips this part.
        if built_in("js") {
            let (code, out, err) =
                tempest(&["build", "-w", dir, "-b", "js", "--logformat", "json"]);
            assert_eq!((code, out.as_str()), (1, ""), "{err}");
            assert_eq!(
                err,
                format!("{undeclared}\n{{ \"task\": \"Build\", \"ok\": false }}\n")
            );
        }
        let (code, out, err) = tempest(&["test", "-w", dir, "--logformat", "json"]);
        assert_eq!((code, out.as_str()), (1, ""), "{err}");
        let expected = [
            undeclared.as_str(),
            "{ \"level\": \"error\", \"template\": \"TestFailed\", \"values\": [ \"interp\", \
             \"t2\", \"expected f(2) == (7) not (6)\" ], \"message\": \"Test failed (interp): t2 \
             - expected f(2) == (7) not (6)\" }",
            "{ \"level\": \"summary\", \"template\": \"TestSummaryAllRun\", \"values\": [ 1, 2 ], \
             \"message\": \"Tests passed: 1 of 2\" }",
            "{ \"task\": \"Test\", \"ok\": false }",
        ];
        assert_eq!(err.lines().collect::<Vec<_>>(), expected);
        // Python's results, as Kotlin's records name the backend.
        if built_in("py") && Command::new("python3").arg("--version").output().is_ok() {
            let (code, _, err) = tempest(&["test", "-w", dir, "-b", "py", "--logformat", "json"]);
            assert_eq!(code, 1);
            assert!(err.contains("\"values\": [ \"py\", \"t2\", "), "{err}");
            assert!(
                err.ends_with("{ \"task\": \"Test\", \"ok\": false }\n"),
                "{err}"
            );
        }
        // Nothing to test is a record too.
        let (code, _, err) = tempest(&["test", "-w", dir, "--library", "b", "--logformat", "json"]);
        assert_eq!(code, 1);
        assert!(
            err.starts_with("{ \"level\": \"error\", \"template\": \"NoSuchLibrary\", "),
            "{err}"
        );
    });
}

/// `init` writes Kotlin's skeleton, byte for byte, named after its
/// directory, and won't write over a project.
#[test]
fn init_writes_kotlins_skeleton() {
    let base = std::env::temp_dir().join(format!("tempest-cli-{}-init", std::process::id()));
    let _ = fs::remove_dir_all(&base);
    fs::create_dir_all(&base).unwrap();
    let dir = base.join("my-Proj");
    let (code, out, err) = tempest(&["init", "-o", &dir.to_string_lossy()]);
    assert_eq!((code, err.as_str()), (0, ""));
    // Canonical, so on Windows `\\?\C:\…`, which it shows as `C:/…`.
    let real = fs::canonicalize(&dir).unwrap();
    assert_eq!(
        out,
        format!(
            "Initialized new Temper project \"my-proj\" in {}\n",
            temper_os::path::slashed_path(&real)
        )
    );
    // As Kotlin's `temper init -o my-Proj` writes them (2026-11-09), but
    // for the line on modules, as configs can't import yet.
    let config = "# My Proj\n\
                  \n\
                  This file is used for library configuration.\n\
                  \n\
                  The `name` export defines the library name:\n\
                  \n\
                  \x20   export let name = \"my-proj\";\n\
                  \n\
                  Every module under this directory is part of the library. See Temper\n\
                  documentation for additional config options.\n";
    let module = "# Implementation for My Proj\n\
                  \n\
                  Library discussion goes here.\n\
                  \n\
                  \x20   // Library implementation code goes here.\n\
                  \n\
                  Additional documentation and code blocks may follow.\n";
    assert_eq!(
        fs::read_to_string(dir.join("src/config.temper.md")).unwrap(),
        config
    );
    assert_eq!(
        fs::read_to_string(dir.join("src/my-proj.temper.md")).unwrap(),
        module
    );
    assert_eq!(fs::read_dir(dir.join("src")).unwrap().count(), 2);
    // It builds and tests as a library.
    let (code, out, err) = tempest(&["test", "-w", &dir.to_string_lossy()]);
    assert_eq!((code, out.as_str()), (0, "Tests passed: 0 of 0\n"), "{err}");
    // Not over a project.
    let (code, out, err) = tempest(&["init", "-o", &dir.to_string_lossy()]);
    assert_eq!(
        (code, out.as_str(), err.as_str()),
        (1, "", "Directory src already exists\nInit failed\n")
    );
    let other = base.join("other");
    fs::create_dir_all(&other).unwrap();
    fs::write(other.join("config.temper.md"), "").unwrap();
    let (code, _, err) = tempest(&["init", "-o", &other.to_string_lossy()]);
    assert_eq!(
        (code, err.as_str()),
        (1, "Temper config already exists\nInit failed\n")
    );
    assert!(!other.join("src").exists());
    // `config` is `config-lib`, so it isn't the config file.
    let (code, out, _) = tempest(&["init", "-o", &base.join("config").to_string_lossy()]);
    assert_eq!(code, 0);
    assert!(
        out.starts_with("Initialized new Temper project \"config-lib\" in "),
        "{out}"
    );
    assert!(base.join("config/src/config-lib.temper.md").is_file());
    let _ = fs::remove_dir_all(&base);
}

/// `run` builds the work root and runs a library's top level on the
/// interpreter and each backend whose tools are here (skipped where
/// they're missing, unless `TEMPER_REQUIRE_CHECKERS` is set), what it
/// logs on stdout; a library that imports another runs with it.
#[test]
fn run_a_library() {
    let files = [
        ("a.temper", "export let triple(n: Int): Int { n * 3 }\n"),
        ("b/config.temper.md", "    export let name = \"b\";\n"),
        (
            "b/b.temper",
            "let { triple } = import(\"a\");\nconsole.log(\"hello ${triple(14).toString()}\");\n",
        ),
    ];
    with_library("run", &files, |dir| {
        let (code, out, err) = tempest(&["run", "-w", dir, "--library", "b", "-b", "interp"]);
        assert_eq!((code, out.as_str()), (0, "hello 42\n"), "{err}");
        assert!(!Path::new(dir).join("temper.out").exists());
        for backend in ["py", "js", "lua", "rust", "java", "cpp", "csharp"] {
            if !built_in(backend) {
                continue;
            }
            // C#'s, from a shell that sets `Platform`, as for its tests.
            let vars: &[_] = match backend {
                "csharp" => &[("PLATFORM", "x64")],
                _ => &[],
            };
            let args = ["run", "-w", dir, "--library", "b", "-b", backend];
            let (code, out, err) = tempest_with(&args, vars);
            if err.contains("couldn't run") {
                assert!(
                    std::env::var_os("TEMPER_REQUIRE_CHECKERS").is_none(),
                    "{backend}'s tools are missing (needed with TEMPER_REQUIRE_CHECKERS):\n{err}"
                );
                eprintln!("skipped {backend}: its tools are missing");
                continue;
            }
            assert_eq!((code, out.trim_end()), (0, "hello 42"), "{backend}: {err}");
            assert!(
                Path::new(dir)
                    .join("temper.out")
                    .join(backend)
                    .join("b")
                    .is_dir()
            );
        }
        // A library that isn't there.
        let (code, _, err) = tempest(&["run", "-w", dir, "--library", "c", "-b", "interp"]);
        assert_eq!(code, 1);
        assert!(err.contains("No library named c under "), "{err}");
    });
    // Errors don't stop it, but fail it.
    let files = [(
        "a.temper",
        "console.log(\"before\");\nlet x: Int = nope;\nconsole.log(\"after\");\n",
    )];
    with_library("run-errors", &files, |dir| {
        let (code, out, err) = tempest(&["run", "-w", dir, "--library", "a", "-b", "interp"]);
        assert!(out.starts_with("before\n"), "{out}");
        assert!(err.contains("nope has not been declared"), "{err}");
        assert_eq!(code, 1);
    });
}

/// Where a backend's tool fails, its output captured, as a build's, what
/// tempest says quotes the end of what it printed, after how it ended,
/// so a CI log shows why. Every tool here is a fake one, named by its
/// variable (`CARGO`, `DOTNET`, ...), that prints a line on each stream
/// and exits 3; a run's program, whose output streams, isn't quoted.
#[cfg(unix)]
#[test]
fn failing_tools_say_why() {
    use std::os::unix::fs::PermissionsExt;
    let files = [(
        "a.temper",
        "test(\"a\") { assert(true) }\nconsole.log(\"hi\");\n",
    )];
    with_library("failing-tools", &files, |dir| {
        let fake = Path::new(dir).join("fake-tool");
        fs::write(
            &fake,
            "#!/bin/sh\necho out tail\necho err tail >&2\nexit 3\n",
        )
        .unwrap();
        fs::set_permissions(&fake, fs::Permissions::from_mode(0o755)).unwrap();
        let tools = [
            "CARGO", "CMAKE", "DOTNET", "JAVA", "JAVAC", "LUA", "MOCHA", "MVN", "NODE", "NPM",
            "PYTHON",
        ];
        let quoted = "(exit status: 3)\n    out tail\n    err tail\n";
        let temper = |args: &[&str]| {
            let mut command = Command::new(env!("CARGO_BIN_EXE_temper"));
            command.args(args).env_remove("TEMPER_STRICT_WARNINGS");
            for var in tools {
                command.env(var, &fake);
            }
            let output = command.output().unwrap();
            let text = |b: &[u8]| String::from_utf8_lossy(b).into_owned();
            (
                output.status.code(),
                text(&output.stdout) + &text(&output.stderr),
            )
        };
        for backend in ["py", "js", "lua", "rust", "java", "cpp", "csharp"] {
            if !built_in(backend) {
                continue;
            }
            let (code, said) = temper(&["test", "-b", backend, dir]);
            assert_eq!(code, Some(1), "{backend}: {said}");
            // Lua's says what it first printed first, for reports that
            // show only a failure's first line.
            let quoted = match backend {
                "lua" => format!("(exit status: 3): out tail\n{}", &quoted[17..]),
                _ => quoted.to_string(),
            };
            assert!(said.contains(&quoted), "{backend} test:\n{said}");
            let (code, said) = temper(&["run", "-w", dir, "--library", "a", "-b", backend]);
            assert_eq!(code, Some(1), "{backend}: {said}");
            match backend {
                // Those that build before running the program.
                "rust" | "java" | "cpp" | "csharp" => {
                    assert!(said.contains(&quoted), "{backend} run:\n{said}");
                }
                // The program, here the interpreter, whose output streams
                // as it runs, and isn't repeated.
                _ => {
                    assert_eq!(
                        said.matches("out tail").count(),
                        1,
                        "{backend} run:\n{said}"
                    );
                    assert_eq!(
                        said.matches("err tail").count(),
                        1,
                        "{backend} run:\n{said}"
                    );
                }
            }
        }
    });
}

/// `test`'s flags: `-w`, `--library`, several `-b` (each backend's
/// summary, then the total, as Kotlin's), and `--ignorefile` and
/// `.temperignore` beside `.gitignore`.
#[test]
fn test_flags() {
    let files = [
        ("a.temper", "test(\"a\") { assert(true) }\n"),
        ("b/config.temper.md", "    export let name = \"b\";\n"),
        ("b/b.temper", "test(\"b\") { assert(false) }\n"),
    ];
    with_library("test-flags", &files, |dir| {
        let (code, out, _) = tempest(&["test", "-w", dir]);
        assert!(out.ends_with("Tests passed: 1 of 2\n"), "{out}");
        assert_eq!(code, 1);
        let (code, out, _) = tempest(&["test", "-w", dir, "--library", "a"]);
        assert_eq!((code, out.as_str()), (0, "Tests passed: 1 of 1\n"));
        let (code, _, err) = tempest(&["test", "-w", dir, "--library", "c"]);
        assert_eq!(code, 1);
        assert_eq!(err, format!("No library named c under {}\n", slashed(dir)));
        // Each backend in turn, then the total.
        if built_in("py") && Command::new("python3").arg("--version").output().is_ok() {
            let (code, out, err) = tempest(&[
                "test",
                "-w",
                dir,
                "--library",
                "a",
                "-b",
                "interp",
                "-b",
                "py",
            ]);
            assert_eq!(
                (code, out.as_str()),
                (
                    0,
                    "interp: Tests passed: 1 of 1\npy: Tests passed: 1 of 1\nTests passed: 2 of 2\n"
                ),
                "{err}"
            );
        }
        // An ignore file, from anywhere, relative to its own directory.
        let list = format!("{dir}-ignore");
        fs::write(&list, "b/\n").unwrap();
        let (code, out, _) = tempest(&["test", "-w", dir, "-ign", &list]);
        assert_eq!((code, out.as_str()), (0, "Tests passed: 1 of 1\n"));
        // An empty one ignores nothing. (Not /dev/null, which Windows lacks.)
        let empty = Path::new(dir).join("empty-ignore");
        fs::write(&empty, "").unwrap();
        let empty = empty.to_string_lossy();
        let (code, out, err) = tempest(&["test", "-w", dir, "--ignorefile", &empty]);
        assert!(out.ends_with("Tests passed: 1 of 2\n"), "{out}{err}");
        assert_eq!(code, 1);
        let (code, _, err) = tempest(&["test", "-w", dir, "-ign", &format!("{list}-not")]);
        assert_eq!(code, 1);
        assert!(err.starts_with("temper: --ignorefile "), "{err}");
        // A .temperignore is read as a .gitignore is, after it.
        fs::write(Path::new(dir).join(".temperignore"), "b/\n").unwrap();
        let (code, out, _) = tempest(&["test", "-w", dir]);
        assert_eq!((code, out.as_str()), (0, "Tests passed: 1 of 1\n"));
        fs::write(Path::new(dir).join(".gitignore"), "b/\n").unwrap();
        fs::write(Path::new(dir).join(".temperignore"), "!b/\n").unwrap();
        let (_, out, _) = tempest(&["test", "-w", dir]);
        assert!(out.ends_with("Tests passed: 1 of 2\n"), "{out}");
        // And --ignorefile has the last word over both.
        let (_, out, _) = tempest(&["test", "-w", dir, "-ign", &list]);
        assert_eq!(out, "Tests passed: 1 of 1\n");
        fs::write(&list, "!b/\n").unwrap();
        fs::remove_file(Path::new(dir).join(".temperignore")).unwrap();
        let (_, out, _) = tempest(&["test", "-w", dir, "-ign", &list]);
        assert!(out.ends_with("Tests passed: 1 of 2\n"), "{out}");
        // `run` and `build` take it too, where Kotlin's `run` reads no
        // ignore file at all.
        fs::write(&list, "b/\n").unwrap();
        let (code, _, err) = tempest(&[
            "run",
            "-w",
            dir,
            "--library",
            "b",
            "-b",
            "interp",
            "-ign",
            &list,
        ]);
        assert_eq!(code, 1);
        assert!(err.contains("No library named b under "), "{err}");
        if built_in("js") {
            let (code, _, err) = tempest(&["build", "-w", dir, "-b", "js", "-ign", &list]);
            assert_eq!(code, 0, "{err}");
            assert!(!Path::new(dir).join("temper.out/js/b").exists());
        }
        let _ = fs::remove_file(&list);
    });
}

/// A library with a test that never ends, in `x/`, and one that passes,
/// in `y/`.
#[cfg(all(target_os = "linux", feature = "lua", feature = "py"))]
const HANGING: [(&str, &str); 2] = [
    (
        "x/x.temper",
        "test(\"hang\") { for (var i = 0; i < 5;) {} }\n",
    ),
    ("y/y.temper", "test(\"y\") { assert(true) }\n"),
];

/// The processes whose working directory is under `dir`, which are what
/// tempest started there, by their ids.
#[cfg(all(target_os = "linux", feature = "lua", feature = "py"))]
fn processes_in(dir: &Path) -> Vec<u32> {
    let dir = fs::canonicalize(dir).unwrap();
    let mut found = Vec::new();
    for entry in fs::read_dir("/proc").unwrap().flatten() {
        let Ok(id) = entry.file_name().to_string_lossy().parse::<u32>() else {
            continue;
        };
        if fs::read_link(entry.path().join("cwd")).is_ok_and(|cwd| cwd.starts_with(&dir)) {
            found.push(id);
        }
    }
    found
}

/// Whether a process is running: there, and not a zombie.
#[cfg(all(target_os = "linux", feature = "lua", feature = "py"))]
fn alive(id: u32) -> bool {
    let stat = fs::read_to_string(format!("/proc/{id}/stat")).unwrap_or_default();
    // `ID (NAME) STATE …`, the name possibly holding spaces.
    let state = stat.rsplit_once(") ").map(|(_, rest)| &rest[..1]);
    state.is_some_and(|s| s != "Z" && s != "X")
}

/// Waits up to `secs` for none of `ids` to be running.
#[cfg(all(target_os = "linux", feature = "lua", feature = "py"))]
fn all_gone(ids: &[u32], secs: u64) -> bool {
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(secs);
    while ids.iter().any(|&id| alive(id)) {
        if std::time::Instant::now() > deadline {
            return false;
        }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
    true
}

/// `a`'s module that `b` uses in the backends' two-library tests: a
/// function and a constant, which [`reuses_its_build`] changes.
#[cfg(any(
    feature = "cpp",
    feature = "rust",
    feature = "java",
    feature = "csharp"
))]
const T_TEMPER: (&str, &str) = (
    "t.temper",
    "export let factor = 3;\nexport let triple(n: Int): Int { n * factor }\n",
);

/// `b`'s test, of [`T_TEMPER`]'s function and constant.
#[cfg(any(
    feature = "cpp",
    feature = "rust",
    feature = "java",
    feature = "csharp"
))]
const B_TEMPER: (&str, &str) = (
    "b/b.temper",
    "let { triple, factor } = import(\"a\");\ntest(\"t\") { assert(triple(2) == 6 && factor == 3) }\n",
);

/// Whether a backend's tools are missing, by what tempest said; which
/// fails the test with `TEMPER_REQUIRE_CHECKERS`.
fn tools_missing(backend: &str, err: &str) -> bool {
    if !err.contains("couldn't run") {
        return false;
    }
    assert!(
        std::env::var_os("TEMPER_REQUIRE_CHECKERS").is_none(),
        "{backend}'s tools are missing (needed with TEMPER_REQUIRE_CHECKERS):\n{err}"
    );
    eprintln!("skipped {backend}: its tools are missing");
    true
}

/// After a first `temper test -b BACKEND` of the two-library project
/// the backends' tests share (3 of 5 passing), a second run reuses its
/// build: the build's files ending with `suffix` keep their times. Then
/// `b.temper`'s failing test is fixed, with a function of `a`'s, and a
/// run sees it pass (4 of 5),
/// rebuilding `a`'s files (those whose paths hold `a_part`), and, where
/// `std_kept`, not std's (`std_part`). Then a constant of `a`'s that
/// `b`'s test checks changes, keeping its file's size, which `b`'s
/// result must see (3 of 5), as a build going by sizes, or one that
/// copied the constant into `b` (as javac does), might not. Where
/// `clean`, `--clean` builds std again: that's a full build, so one
/// backend's test checks it.
#[cfg(any(
    feature = "cpp",
    feature = "rust",
    feature = "java",
    feature = "csharp"
))]
fn reuses_its_build(
    backend: &str,
    dir: &str,
    suffix: &str,
    a_part: &str,
    std_part: &str,
    std_kept: bool,
    clean: bool,
) {
    let test = |extra: &[&str]| {
        let tested = Command::new(env!("CARGO_BIN_EXE_temper"))
            .args(["test", "-b", backend, dir])
            .args(extra)
            .env_remove("CMAKE_CXX_COMPILER_LAUNCHER")
            .env_remove("TEMPER_NO_CCACHE")
            .output()
            .unwrap();
        String::from_utf8_lossy(&tested.stdout).into_owned()
            + &String::from_utf8_lossy(&tested.stderr)
    };
    let out_dir = Path::new(dir).join("temper.out").join(backend);
    let pick = |all: &std::collections::BTreeMap<String, std::time::SystemTime>, part: &str| {
        let picked: Vec<_> = (all.iter())
            .filter(|(p, _)| p.contains(part))
            .map(|(p, t)| (p.clone(), *t))
            .collect();
        assert!(
            !picked.is_empty(),
            "{backend}: no {part} files ending {suffix}: {all:?}"
        );
        picked
    };
    let before = stamps(&out_dir, suffix);
    let out = test(&[]);
    assert!(out.ends_with("Tests passed: 3 of 5\n"), "{backend}: {out}");
    assert_eq!(
        stamps(&out_dir, suffix),
        before,
        "{backend}: rebuilt with no change\n{out}"
    );
    let source = Path::new(dir).join("b.temper");
    let fixed = "export let three(): Int { 3 }\ntest(\"b\") { assert(1 + 2 == three()) }\n";
    fs::write(&source, fixed).unwrap();
    let out = test(&[]);
    assert!(out.ends_with("Tests passed: 4 of 5\n"), "{backend}: {out}");
    let after = stamps(&out_dir, suffix);
    assert_ne!(
        pick(&after, a_part),
        pick(&before, a_part),
        "{backend}: a not rebuilt"
    );
    let std_before = pick(&before, std_part);
    assert_eq!(
        pick(&after, std_part) == std_before,
        std_kept,
        "{backend}: std"
    );
    let source = Path::new(dir).join("t.temper");
    let text = fs::read_to_string(&source).unwrap();
    fs::write(&source, text.replace("factor = 3", "factor = 4")).unwrap();
    let out = test(&[]);
    // C#'s method is `T`.
    let failed = out.to_lowercase().contains("  failed  t - ");
    assert!(failed, "{backend}: {out}");
    assert!(out.ends_with("Tests passed: 3 of 5\n"), "{backend}: {out}");
    if !clean {
        return;
    }
    let out = test(&["--clean"]);
    assert!(out.ends_with("Tests passed: 3 of 5\n"), "{backend}: {out}");
    let cleaned = pick(&stamps(&out_dir, suffix), std_part);
    assert!(
        cleaned.iter().all(|f| !std_before.contains(f)),
        "{backend}: --clean kept std's"
    );
}

/// Runs tempest in the background, noting the processes it starts in
/// `dir`'s `temper.out` while it runs; once it's started one, `signal`,
/// if given, is sent to tempest. Its status, stdout, stderr, and what it
/// started.
#[cfg(all(target_os = "linux", feature = "lua", feature = "py"))]
fn watch_tempest(
    args: &[&str],
    dir: &str,
    signal: Option<&str>,
) -> (std::process::ExitStatus, String, String, Vec<u32>) {
    let logs = std::env::temp_dir().join(format!(
        "tempest-cli-{}-{}",
        std::process::id(),
        Path::new(dir).file_name().unwrap().to_string_lossy()
    ));
    let (out_log, err_log) = (logs.with_extension("out"), logs.with_extension("err"));
    let mut tempest = Command::new(env!("CARGO_BIN_EXE_temper"))
        .args(args)
        .stdout(fs::File::create(&out_log).unwrap())
        .stderr(fs::File::create(&err_log).unwrap())
        .spawn()
        .unwrap();
    let out_dir = Path::new(dir).join("temper.out");
    let mut started: Vec<u32> = Vec::new();
    let mut signalled = false;
    let watch = std::time::Instant::now();
    let status = loop {
        if let Some(status) = tempest.try_wait().unwrap() {
            break status;
        }
        if out_dir.is_dir() {
            for id in processes_in(&out_dir) {
                if !started.contains(&id) {
                    started.push(id);
                }
            }
        }
        if let (Some(signal), false) = (signal, started.is_empty() || signalled) {
            // Once tempest has registered it, as it does right after
            // starting it.
            std::thread::sleep(std::time::Duration::from_millis(200));
            let id = tempest.id().to_string();
            let sent = Command::new("kill").args([signal, &id]).status().unwrap();
            assert!(sent.success());
            signalled = true;
        }
        if watch.elapsed().as_secs() > 180 {
            let _ = tempest.kill();
            panic!("{args:?}: temper still running after 180 s");
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    };
    let read = |path: &Path| {
        let text = fs::read_to_string(path).unwrap_or_default();
        let _ = fs::remove_file(path);
        text
    };
    (status, read(&out_log), read(&err_log), started)
}

/// `--timeout`: a test that never ends is killed, with nothing it
/// started left running, and fails, its run's other results kept: on
/// Lua, each tests file is its own run, and on Python, a library's tests
/// are one.
#[test]
#[cfg(all(target_os = "linux", feature = "lua", feature = "py"))]
fn test_timeout() {
    with_library("timeout", &HANGING, |dir| {
        for backend in ["lua", "py"] {
            let args = ["test", "-b", backend, "--timeout", "3", dir];
            let (status, out, err, started) = watch_tempest(&args, dir, None);
            if tools_missing(backend, &format!("{out}{err}")) {
                continue;
            }
            assert!(!started.is_empty(), "{backend}: nothing seen running");
            assert!(all_gone(&started, 0), "{backend}: left running");
            match backend {
                "lua" => {
                    let failed = "  failed  a/tests/x-test.lua - timed out after 3 s\n";
                    assert!(out.contains(failed), "{out}{err}");
                    assert!(out.ends_with("Tests passed: 1 of 2\n"), "{out}{err}");
                }
                _ => {
                    assert!(out.contains("a: py: timed out after 3 s\n"), "{out}{err}");
                    let tally = "Tests passed: 0 of 2 (2 not run)\n";
                    assert!(out.ends_with(tally), "{out}{err}");
                }
            }
            assert_eq!(status.code(), Some(1), "{out}{err}");
        }
        // TEMPER_TIMEOUT is the same; a wrong one is a usage error.
        let (code, _, err) = tempest(&["test", "--timeout", "0", dir]);
        assert_eq!(code, 2);
        assert!(
            err.starts_with("temper test: --timeout is whole seconds above 0, or none, not 0\n"),
            "{err}"
        );
        let output = Command::new(env!("CARGO_BIN_EXE_temper"))
            .args(["run", "-w", dir, "--library", "a", "-b", "interp"])
            .env("TEMPER_TIMEOUT", "soon")
            .output()
            .unwrap();
        let err = String::from_utf8_lossy(&output.stderr);
        assert_eq!(output.status.code(), Some(2));
        assert!(
            err.starts_with(
                "temper run: TEMPER_TIMEOUT is whole seconds above 0, or none, not soon\n"
            ),
            "{err}"
        );
    });
}

/// Killing tempest kills what it started: by SIGTERM (or SIGINT, which
/// a test run may ignore), its handler kills each process group it
/// started; by SIGKILL, which no
/// handler sees, the parent-death signal kills each process it started.
#[test]
#[cfg(all(target_os = "linux", feature = "lua", feature = "py"))]
fn killing_tempest_kills_its_children() {
    with_library("killed", &HANGING, |dir| {
        for backend in ["lua", "py"] {
            for (signal, number) in [("-TERM", 15), ("-KILL", 9)] {
                let args = ["test", "-b", backend, "--timeout", "none", dir];
                let (status, out, err, started) = watch_tempest(&args, dir, Some(signal));
                if tools_missing(backend, &format!("{out}{err}")) {
                    break;
                }
                use std::os::unix::process::ExitStatusExt;
                assert_eq!(
                    status.signal(),
                    Some(number),
                    "{backend} {signal}: {out}{err}"
                );
                assert!(
                    !started.is_empty(),
                    "{backend} {signal}: nothing seen running"
                );
                // Orphans now, once tempest's gone, for init to reap.
                assert!(all_gone(&started, 5), "{backend} {signal}: left running");
            }
        }
    });
}

/// `temper fmt` rewrites files that need it, and `--check` lists them and
/// fails, changing nothing; code that doesn't parse is left alone, with an
/// error; and what ignore files list is skipped. Formatting itself is tested in temper-syntax's `tests/fmt.rs`.
#[test]
fn fmt() {
    let dir = std::env::temp_dir().join(format!("tempest-cli-{}-fmt", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("sub")).unwrap();
    fs::create_dir_all(dir.join("temper.out")).unwrap();
    let messy = "let x=1;\n    let y = 2;\n";
    let tidy = "let x = 1;\nlet y = 2;\n";
    let literate = "# Doc\n\nIt's  *one*.   \n\n    let a=1;\n";
    let literate_tidy = "# Doc\n\nIt's  *one*.   \n\n    let a = 1;\n";
    let broken = "let f(x: Int {\n";
    fs::write(dir.join("a.temper"), messy).unwrap();
    fs::write(dir.join("b.temper.md"), literate).unwrap();
    fs::write(dir.join("c.temper"), broken).unwrap();
    fs::write(dir.join("sub/d.temper"), messy).unwrap();
    fs::write(dir.join("temper.out/e.temper"), messy).unwrap();
    fs::create_dir_all(dir.join("sub/build")).unwrap();
    fs::write(dir.join("sub/.gitignore"), "build/\n").unwrap();
    fs::write(dir.join("sub/build/f.temper"), messy).unwrap();
    fs::write(dir.join("notes.txt"), messy).unwrap();
    let path = |name: &str| slashed_path(&dir, name);
    let read = |name: &str| fs::read_to_string(dir.join(name)).unwrap();

    let (code, out, err) = tempest(&["fmt", "--check", &path("")]);
    assert_eq!(code, 1, "{out}{err}");
    let listed: Vec<&str> = out.lines().collect();
    assert_eq!(
        listed,
        [path("a.temper"), path("b.temper.md"), path("sub/d.temper")],
        "{out}"
    );
    assert!(err.contains("c.temper: doesn't parse (line 1"), "{err}");
    // How many it checked, so a walk that finds nothing shows.
    assert!(
        err.ends_with("temper fmt: 4 files checked, 3 need formatting\n"),
        "{err}"
    );
    assert_eq!(read("a.temper"), messy);

    let (code, out, err) = tempest(&["fmt", &path("")]);
    assert_eq!(code, 1, "{out}{err}");
    assert!(err.contains("c.temper: doesn't parse"), "{err}");
    assert_eq!(read("a.temper"), tidy);
    assert_eq!(read("sub/d.temper"), tidy);
    assert_eq!(read("b.temper.md"), literate_tidy);
    assert_eq!(read("c.temper"), broken);
    assert_eq!(read("temper.out/e.temper"), messy);
    assert_eq!(read("sub/build/f.temper"), messy);
    assert_eq!(read("notes.txt"), messy);

    assert_eq!(
        tempest(&["fmt", "--check", &path("a.temper"), &path("sub")]),
        (
            0,
            String::new(),
            "temper fmt: 2 files checked, 0 need formatting\n".to_string()
        )
    );
    let (code, _, err) = tempest(&["fmt", &path("missing.temper")]);
    assert_eq!(code, 1);
    assert!(err.contains("missing.temper"), "{err}");
    let (code, _, err) = tempest(&["fmt", &path("notes.txt")]);
    assert_eq!(code, 2, "{err}");
    assert_eq!(tempest(&["fmt", "--bogus", &path("")]).0, 2);

    // A refusal alone fails `--check`, though nothing needs formatting:
    // code that doesn't parse, and a lone `\r` in either mode, the file
    // kept byte for byte.
    let lone_cr = "let a = 1;\rlet b = 2;\n";
    for (sub, name, text) in [
        ("refused", "c.temper", broken),
        ("lone-cr", "r.temper", lone_cr),
    ] {
        fs::create_dir_all(dir.join(sub)).unwrap();
        fs::write(dir.join(sub).join("ok.temper"), tidy).unwrap();
        fs::write(dir.join(sub).join(name), text).unwrap();
        let modes: &[&[&str]] = match sub {
            "refused" => &[&["--check"]],
            _ => &[&["--check"], &[]],
        };
        let sub_path = path(sub);
        for mode in modes {
            let args = [&["fmt"], *mode, &[sub_path.as_str()]].concat();
            let (code, out, err) = tempest(&args);
            assert_eq!(code, 1, "{sub} {mode:?}: {out}{err}");
            assert_eq!(out, "", "{sub} {mode:?}");
            let summary = "temper fmt: 2 files checked, 0 need formatting\n";
            assert!(
                mode.is_empty() || err.ends_with(summary),
                "{sub} {mode:?}: {err}"
            );
            assert!(err.contains(&format!("{name}: ")), "{sub} {mode:?}: {err}");
            assert_eq!(fs::read(dir.join(sub).join(name)).unwrap(), text.as_bytes());
        }
    }
    let _ = fs::remove_dir_all(&dir);
}

/// What `temper fmt` walks: the current directory by default; not hidden
/// directories, `temper.keep`, or what `.gitignore` and `.temperignore`
/// list (`.temperignore` having the last word); and not into symbolic
/// links to directories, as `build` doesn't, so a link to a directory
/// above can't make a loop.
#[test]
fn fmt_walk() {
    let dir = std::env::temp_dir().join(format!("tempest-cli-{}-fmt-walk", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    for sub in [".hidden", "temper.keep", "ign", "a"] {
        fs::create_dir_all(dir.join(sub)).unwrap();
    }
    let messy = "let x=1;\n";
    for name in [
        "top.temper",
        ".hidden/h.temper",
        "temper.keep/k.temper",
        "ign/skip.temper",
        "ign/keep.temper",
        "a/x.temper",
    ] {
        fs::write(dir.join(name), messy).unwrap();
    }
    fs::write(dir.join("ign/.gitignore"), "*.temper\n").unwrap();
    fs::write(dir.join("ign/.temperignore"), "!keep.temper\n").unwrap();
    #[cfg(unix)]
    std::os::unix::fs::symlink("..", dir.join("a/loop")).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_temper"))
        .args(["fmt", "--check"])
        .current_dir(&dir)
        .output()
        .unwrap();
    let (out, err) = (
        String::from_utf8(output.stdout).unwrap(),
        String::from_utf8(output.stderr).unwrap(),
    );
    assert_eq!(output.status.code(), Some(1), "{out}{err}");
    let sep = std::path::MAIN_SEPARATOR;
    let listed: Vec<String> = out.lines().map(|l| l.replace(sep, "/")).collect();
    assert_eq!(
        listed,
        ["./a/x.temper", "./ign/keep.temper", "./top.temper"],
        "{out}"
    );
    assert_eq!(err, "temper fmt: 3 files checked, 3 need formatting\n");
    // A file named twice, or also under a directory named, counts once.
    let output = Command::new(env!("CARGO_BIN_EXE_temper"))
        .args(["fmt", "--check", ".", "top.temper", "./a/x.temper", "a"])
        .current_dir(&dir)
        .output()
        .unwrap();
    let (out, err) = (
        String::from_utf8(output.stdout).unwrap(),
        String::from_utf8(output.stderr).unwrap(),
    );
    let listed: Vec<String> = out.lines().map(|l| l.replace(sep, "/")).collect();
    assert_eq!(
        listed,
        ["./a/x.temper", "./ign/keep.temper", "./top.temper"],
        "{out}"
    );
    assert_eq!(err, "temper fmt: 3 files checked, 3 need formatting\n");
    let _ = fs::remove_dir_all(&dir);
}

/// A name that isn't UTF-8, of a Temper source file or a directory the
/// walk would enter, is reported, failing the run, not skipped silently.
#[cfg(target_os = "linux")]
#[test]
fn fmt_reports_names_not_utf8() {
    use std::os::unix::ffi::OsStrExt;
    let dir = std::env::temp_dir().join(format!("tempest-cli-{}-fmt-names", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let bad = std::ffi::OsStr::from_bytes(b"bad\xff.temper");
    fs::write(dir.join(bad), "let x = 1;\n").unwrap();
    fs::write(dir.join(std::ffi::OsStr::from_bytes(b"other\xff.txt")), "").unwrap();
    fs::write(dir.join("ok.temper"), "let x = 1;\n").unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_temper"))
        .args(["fmt", "--check", "."])
        .current_dir(&dir)
        .output()
        .unwrap();
    let err = String::from_utf8(output.stderr).unwrap();
    assert_eq!(output.status.code(), Some(1), "{err}");
    assert!(
        err.contains("bad\u{fffd}.temper: a name that isn't UTF-8"),
        "{err}"
    );
    assert!(!err.contains("other"), "{err}");
    assert!(err.contains("1 file checked"), "{err}");
    let _ = fs::remove_dir_all(&dir);
}

/// `temper fmt` keeps a file's line breaks, CRLF too; leaves a file
/// alone if it's formatted already (not even writing it); and reports
/// files it can't read as text or can't write, going on with the rest.
#[test]
fn fmt_files() {
    let dir = std::env::temp_dir().join(format!("tempest-cli-{}-fmt-files", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let path = |name: &str| slashed_path(&dir, name);
    let read = |name: &str| fs::read(dir.join(name)).unwrap();
    fs::write(dir.join("crlf.temper"), "let x=1;\r\nf(a,b,);").unwrap();
    fs::write(dir.join("binary.temper"), b"let x = \"\xff\";\n").unwrap();
    fs::write(dir.join("tidy.temper"), "let x = 1;\n").unwrap();
    fs::write(dir.join("locked.temper"), "let x=1;\n").unwrap();
    fs::write(dir.join("bom.temper"), "\u{feff}let x=1;\n").unwrap();
    // An old time, which a write would change.
    let old = std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000_000);
    let tidy = fs::File::options()
        .write(true)
        .open(dir.join("tidy.temper"))
        .unwrap();
    tidy.set_modified(old).unwrap();
    drop(tidy);
    let mut locked = fs::metadata(dir.join("locked.temper"))
        .unwrap()
        .permissions();
    locked.set_readonly(true);
    fs::set_permissions(dir.join("locked.temper"), locked).unwrap();
    // Root may write read-only files anyway.
    let can_lock = fs::write(dir.join("locked.temper"), "let x=1;\n").is_err();

    let (code, out, err) = tempest(&["fmt", &path("")]);
    assert_eq!(code, 1, "{out}{err}");
    assert_eq!(
        read("crlf.temper"),
        b"let x = 1;\r\nf(\r\n  a,\r\n  b,\r\n);\r\n"
    );
    assert!(
        err.contains(&format!("{}: isn't UTF-8 text", path("binary.temper"))),
        "{err}"
    );
    assert!(
        err.contains(&format!(
            "{}: the file starts with a byte-order mark",
            path("bom.temper")
        )),
        "{err}"
    );
    let modified = fs::metadata(dir.join("tidy.temper"))
        .unwrap()
        .modified()
        .unwrap();
    assert_eq!(modified, old);
    if can_lock {
        assert!(err.contains(&path("locked.temper")), "{err}");
        assert_eq!(read("locked.temper"), b"let x=1;\n");
    }
    let mut unlocked = fs::metadata(dir.join("locked.temper"))
        .unwrap()
        .permissions();
    #[allow(clippy::permissions_set_readonly_false)]
    unlocked.set_readonly(false);
    fs::set_permissions(dir.join("locked.temper"), unlocked).unwrap();
    // A file named that isn't Temper's, by its path as given (`\` on
    // Windows), shown with `/`.
    fs::write(dir.join("notes.txt"), "notes\n").unwrap();
    let (code, _, err) = tempest(&["fmt", &dir.join("notes.txt").to_string_lossy()]);
    let expected = format!(
        "temper fmt: {} isn't a .temper or .temper.md file\n",
        path("notes.txt")
    );
    assert_eq!((code, err), (2, expected));
    let _ = fs::remove_dir_all(&dir);
}

/// `temper fmt --check` piped to a reader that stops early, as `head`
/// does, ends quietly rather than panicking.
#[cfg(unix)]
#[test]
fn fmt_check_to_a_closed_pipe() {
    let dir = std::env::temp_dir().join(format!("tempest-cli-{}-fmt-pipe", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    for i in 0..50 {
        fs::write(dir.join(format!("f{i}.temper")), "let x=1;\n").unwrap();
    }
    let mut child = Command::new(env!("CARGO_BIN_EXE_temper"))
        .args(["fmt", "--check"])
        .arg(&dir)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    drop(child.stdout.take());
    let output = child.wait_with_output().unwrap();
    let err = String::from_utf8(output.stderr).unwrap();
    assert_eq!(output.status.code(), Some(1), "{err}");
    assert!(!err.contains("panicked"), "{err}");
    let _ = fs::remove_dir_all(&dir);
}

/// `temper fmt --ignorefile FILE` skips what FILE lists, gitignore-style,
/// under the directories named, files that don't parse included; paths
/// named are formatted regardless, and a file whose directory isn't at or
/// above the one named matches nothing there.
#[test]
fn fmt_ignorefile() {
    let dir = std::env::temp_dir().join(format!("tempest-cli-{}-fmt-ignore", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    for sub in ["golden/deep", "sub", "conf"] {
        fs::create_dir_all(dir.join(sub)).unwrap();
    }
    let messy = "let x=1;\n";
    let broken = "let f(x: Int {\n";
    let ignore = "# Golden inputs, kept as written\n\
                  golden/\n\
                  \n\
                  # Don't parse, by design\n\
                  /broken.temper\n\
                  *.odd.temper\n\
                  !keep.odd.temper\n";
    fs::write(dir.join(".fmtignore"), ignore).unwrap();
    fs::write(dir.join("conf/fmtignore"), "a.temper\n").unwrap();
    for (name, text) in [
        ("a.temper", messy),
        ("golden/g.temper", messy),
        ("golden/deep/h.temper", broken),
        ("broken.temper", broken),
        ("sub/broken.temper", broken),
        ("sub/x.odd.temper", messy),
        ("sub/keep.odd.temper", messy),
    ] {
        fs::write(dir.join(name), text).unwrap();
    }
    let path = |name: &str| slashed_path(&dir, name);
    let ignorefile = path(".fmtignore");

    let (code, out, err) = tempest(&["fmt", "--check", "--ignorefile", &ignorefile, &path("")]);
    assert_eq!(code, 1, "{out}{err}");
    let listed: Vec<&str> = out.lines().collect();
    assert_eq!(
        listed,
        [path("a.temper"), path("sub/keep.odd.temper")],
        "{out}"
    );
    // Only the file that doesn't parse and isn't listed is reported, then
    // how many were checked.
    assert_eq!(err.lines().count(), 2, "{err}");
    assert!(err.contains("sub/broken.temper: doesn't parse"), "{err}");

    // A directory below the ignore file's: its patterns apply from the
    // ignore file's directory.
    let (code, out, err) = tempest(&["fmt", "--check", "--ignorefile", &ignorefile, &path("sub")]);
    assert_eq!(code, 1);
    let listed: Vec<&str> = out.lines().collect();
    assert_eq!(listed, [path("sub/keep.odd.temper")], "{out}");
    assert_eq!(err.lines().count(), 2, "{err}");

    // An ignore file in a directory below the one named matches nothing.
    let (code, out, _) = tempest(&[
        "fmt",
        "--check",
        "--ignorefile",
        &path("conf/fmtignore"),
        &path(""),
    ]);
    assert_eq!(code, 1);
    assert!(out.lines().any(|l| l == path("a.temper")), "{out}");

    // A file named is formatted even if listed.
    let (code, out, _) = tempest(&[
        "fmt",
        "--check",
        "--ignorefile",
        &ignorefile,
        &path("sub/x.odd.temper"),
    ]);
    assert_eq!((code, out.trim()), (1, path("sub/x.odd.temper").as_str()));

    // An ignore file that can't be read is an error.
    let (code, _, err) = tempest(&[
        "fmt",
        "--check",
        "--ignorefile",
        &path("missing"),
        &path(""),
    ]);
    assert_eq!(code, 1);
    assert!(err.contains("missing"), "{err}");
    let _ = fs::remove_dir_all(&dir);
}

/// A bug in the formatter (a panic) costs only its file: `temper fmt`
/// reports it, goes on with the rest, and fails at the end. The panic
/// comes from a hook in debug builds (`TEMPER_TEST_FMT_PANIC_ON`). A
/// comment indented with an ideographic space, which once panicked, is
/// formatted.
#[test]
fn fmt_survives_a_panic() {
    if !cfg!(debug_assertions) {
        return;
    }
    let dir = std::env::temp_dir().join(format!("tempest-cli-{}-fmt-panic", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let messy = "let x=1;\n";
    fs::write(dir.join("a.temper"), messy).unwrap();
    fs::write(dir.join("b.temper"), "let x=1; // BOOM\n").unwrap();
    fs::write(dir.join("c.temper"), messy).unwrap();
    fs::write(dir.join("u.temper"), "x;\n/*\n\u{3000}a\n b */\ny ;\n").unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_temper"))
        .arg("fmt")
        .arg(&dir)
        .env("TEMPER_TEST_FMT_PANIC_ON", "BOOM")
        .output()
        .unwrap();
    let err = String::from_utf8(output.stderr).unwrap();
    assert_eq!(output.status.code(), Some(1), "{err}");
    let read = |name: &str| fs::read_to_string(dir.join(name)).unwrap();
    assert_eq!(read("a.temper"), "let x = 1;\n");
    assert_eq!(read("b.temper"), "let x=1; // BOOM\n");
    assert_eq!(read("c.temper"), "let x = 1;\n");
    assert_eq!(read("u.temper"), "x;\n/*\n\u{3000}a\n b */\ny;\n");
    let b = slashed_path(&dir, "b.temper");
    assert!(
        err.contains(&format!("temper fmt: {b}: internal error")),
        "{err}"
    );
    // Once, not also by the default panic hook.
    assert_eq!(err.matches("BOOM").count(), 1, "{err}");
    let _ = fs::remove_dir_all(&dir);
}

/// `temper fmt` writes a file whole or not at all: the formatted text goes
/// to a new file beside it, with its permissions, which then replaces it
/// (a new inode), leaving no temporary file. A file with other hard links
/// is written in place, so every name sees the change; a link named on the
/// command line formats the file it links to, staying a link.
#[cfg(unix)]
#[test]
fn fmt_writes_atomically() {
    use std::os::unix::fs::{MetadataExt, PermissionsExt};
    let dir = std::env::temp_dir().join(format!("tempest-cli-{}-fmt-atomic", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("in")).unwrap();
    let messy = "let x=1;\n";
    let tidy = "let x = 1;\n";
    let path = |name: &str| dir.join(name);
    for name in ["in/plain.temper", "in/hard.temper", "target.temper"] {
        fs::write(path(name), messy).unwrap();
    }
    fs::set_permissions(path("in/plain.temper"), fs::Permissions::from_mode(0o751)).unwrap();
    fs::hard_link(path("in/hard.temper"), path("hard-too.temper")).unwrap();
    std::os::unix::fs::symlink("../target.temper", path("in/link.temper")).unwrap();
    let inode = |name: &str| fs::metadata(path(name)).unwrap().ino();
    let (plain, hard) = (inode("in/plain.temper"), inode("in/hard.temper"));

    let args = |names: &[&str]| -> Vec<String> {
        let mut args = vec!["fmt".to_string()];
        args.extend(names.iter().map(|n| path(n).to_string_lossy().to_string()));
        args
    };
    let named = args(&["in/plain.temper", "in/hard.temper", "in/link.temper"]);
    let named: Vec<&str> = named.iter().map(String::as_str).collect();
    let (code, out, err) = tempest(&named);
    assert_eq!(code, 0, "{out}{err}");
    let read = |name: &str| fs::read_to_string(path(name)).unwrap();
    assert_eq!(read("in/plain.temper"), tidy);
    assert_ne!(inode("in/plain.temper"), plain, "replaced, not rewritten");
    let mode = fs::metadata(path("in/plain.temper")).unwrap().mode();
    assert_eq!(mode & 0o777, 0o751);
    assert_eq!(
        (read("in/hard.temper"), read("hard-too.temper")),
        (tidy.into(), tidy.into())
    );
    assert_eq!(inode("in/hard.temper"), hard);
    assert_eq!(read("target.temper"), tidy);
    let link = fs::symlink_metadata(path("in/link.temper")).unwrap();
    assert!(link.file_type().is_symlink());
    let mut names: Vec<String> = fs::read_dir(path("in"))
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().to_string())
        .collect();
    names.sort();
    assert_eq!(names, ["hard.temper", "link.temper", "plain.temper"]);
    let _ = fs::remove_dir_all(&dir);
}

/// A file whose group isn't the one a new file beside it would get is
/// written in place, so it keeps its group (as one with another owner
/// does). Needs a second group to give the file; skipped without one.
#[cfg(unix)]
#[test]
fn fmt_keeps_the_group() {
    use std::os::unix::fs::{MetadataExt, chown};
    let groups = Command::new("id").arg("-G").output().unwrap();
    let groups = String::from_utf8(groups.stdout).unwrap();
    let dir = std::env::temp_dir().join(format!("tempest-cli-{}-fmt-group", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    let path = dir.join("shared.temper");
    fs::write(&path, "let x=1;\n").unwrap();
    let own = fs::metadata(&path).unwrap().gid();
    let Some(other) = (groups.split_whitespace())
        .filter_map(|g| g.parse::<u32>().ok())
        .find(|&g| g != own)
    else {
        eprintln!("skipped: no second group to give the file");
        let _ = fs::remove_dir_all(&dir);
        return;
    };
    chown(&path, None, Some(other)).unwrap();
    let inode = fs::metadata(&path).unwrap().ino();
    let (code, out, err) = tempest(&["fmt", path.to_str().unwrap()]);
    assert_eq!(code, 0, "{out}{err}");
    assert_eq!(fs::read_to_string(&path).unwrap(), "let x = 1;\n");
    let metadata = fs::metadata(&path).unwrap();
    assert_eq!((metadata.gid(), metadata.ino()), (other, inode));
    let _ = fs::remove_dir_all(&dir);
}

/// The walk takes only regular files: a named pipe named like a source
/// would block `--check` forever in its read.
#[cfg(unix)]
#[test]
fn fmt_walk_skips_pipes() {
    let dir = std::env::temp_dir().join(format!("tempest-cli-{}-fmt-pipe", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    fs::write(dir.join("own.temper"), "let x=1;\n").unwrap();
    let made = Command::new("mkfifo")
        .arg(dir.join("pipe.temper"))
        .status()
        .unwrap();
    assert!(made.success());
    let mut child = Command::new(env!("CARGO_BIN_EXE_temper"))
        .args(["fmt", "--check"])
        .current_dir(&dir)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    let start = std::time::Instant::now();
    while child.try_wait().unwrap().is_none() {
        if start.elapsed() > std::time::Duration::from_secs(20) {
            let _ = child.kill();
            panic!("temper fmt --check hung on a named pipe");
        }
        std::thread::sleep(std::time::Duration::from_millis(20));
    }
    let output = child.wait_with_output().unwrap();
    let out = String::from_utf8(output.stdout).unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(
        out.contains("own.temper") && !out.contains("pipe.temper"),
        "{out}"
    );
    let _ = fs::remove_dir_all(&dir);
}

/// The walk skips symbolic links, to files as to directories, so a link
/// in a checkout can't make `temper fmt` write outside it; a link named on
/// the command line is formatted (`fmt_writes_atomically`).
#[cfg(unix)]
#[test]
fn fmt_walk_skips_links_to_files() {
    let dir = std::env::temp_dir().join(format!("tempest-cli-{}-fmt-links", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("root")).unwrap();
    fs::create_dir_all(dir.join("outside")).unwrap();
    let messy = "let x=1;\n";
    fs::write(dir.join("outside/secret.temper"), messy).unwrap();
    fs::write(dir.join("root/own.temper"), messy).unwrap();
    std::os::unix::fs::symlink("../outside/secret.temper", dir.join("root/link.temper")).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_temper"))
        .arg("fmt")
        .current_dir(dir.join("root"))
        .output()
        .unwrap();
    let err = String::from_utf8(output.stderr).unwrap();
    assert_eq!(output.status.code(), Some(0), "{err}");
    let read = |name: &str| fs::read_to_string(dir.join(name)).unwrap();
    assert_eq!(read("root/own.temper"), "let x = 1;\n");
    assert_eq!(read("outside/secret.temper"), messy);
    let _ = fs::remove_dir_all(&dir);
}

/// Ignore files and the directories named: a directory named is skipped
/// if `--ignorefile` lists it, but not by the ignore file's own directory;
/// `.gitignore`s above a directory named, up to its git repository's
/// root, apply as `build`'s do; and a missing `--ignorefile` is an error
/// with files named too.
#[test]
fn fmt_ignores_and_named_directories() {
    let dir = std::env::temp_dir().join(format!("tempest-cli-{}-fmt-named", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    for sub in ["proj/.git", "proj/a", "proj/src/gen"] {
        fs::create_dir_all(dir.join(sub)).unwrap();
    }
    let messy = "let x=1;\n";
    for name in [
        "proj/a/x.temper",
        "proj/src/s.temper",
        "proj/src/gen/g.temper",
    ] {
        fs::write(dir.join(name), messy).unwrap();
    }
    fs::write(dir.join("proj/.fmtignore"), "/a/\n").unwrap();
    fs::write(dir.join("proj/.gitignore"), "src/gen/\n").unwrap();
    let path = |name: &str| slashed_path(&dir, name);
    let ignorefile = path("proj/.fmtignore");

    let (code, out, err) = tempest(&[
        "fmt",
        "--check",
        "--ignorefile",
        &ignorefile,
        &path("proj/a"),
    ]);
    assert_eq!((code, out.as_str()), (0, ""), "{err}");
    assert_eq!(err, "temper fmt: 0 files checked, 0 need formatting\n");
    // The ignore file's own directory is the root its patterns are from.
    let (code, out, err) = tempest(&["fmt", "--check", "--ignorefile", &ignorefile, &path("proj")]);
    assert_eq!(code, 1, "{err}");
    assert_eq!(out.lines().collect::<Vec<_>>(), [path("proj/src/s.temper")]);
    // The repository's .gitignore, above `src`.
    let (code, out, err) = tempest(&["fmt", "--check", &path("proj/src")]);
    assert_eq!(code, 1, "{err}");
    assert_eq!(out.lines().collect::<Vec<_>>(), [path("proj/src/s.temper")]);
    // A missing ignore file, with only a file named.
    let (code, _, err) = tempest(&[
        "fmt",
        "--check",
        "--ignorefile",
        &path("nope"),
        &path("proj/src/s.temper"),
    ]);
    assert_eq!(code, 1, "{err}");
    assert!(err.contains("nope"), "{err}");
    let _ = fs::remove_dir_all(&dir);
}

/// `git` in `dir`, as a test's fixed author, ignoring the user's and the
/// system's Git config, so their signing, hooks, templates, and the like
/// don't touch the test's commits.  The global config is an empty file,
/// not `/dev/null`, which Windows lacks.
#[cfg(feature = "js")]
fn git(dir: &str, args: &[&str]) {
    let empty = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("empty.gitconfig");
    fs::write(&empty, "").unwrap();
    let status = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .env("GIT_CONFIG_GLOBAL", &empty)
        .env("GIT_CONFIG_NOSYSTEM", "1")
        .envs([
            ("GIT_AUTHOR_NAME", "Test"),
            ("GIT_AUTHOR_EMAIL", "test@example.com"),
            ("GIT_AUTHOR_DATE", "2026-01-02T03:04:05Z"),
            ("GIT_COMMITTER_NAME", "Test"),
            ("GIT_COMMITTER_EMAIL", "test@example.com"),
            ("GIT_COMMITTER_DATE", "2026-01-02T03:04:05Z"),
        ])
        .output()
        .unwrap()
        .status;
    assert!(status.success(), "git {args:?}");
}

/// A file name no bundle can hold is an error wherever the library's
/// files are found, as a parse error is, whatever the command.
#[test]
fn unbundleable_names_are_errors() {
    let files = [("aux.temper.md", "    export let x = 1;\n")];
    with_library("names", &files, |dir| {
        let out = format!("{dir}/out");
        for args in [
            // No backend, so it runs in builds with none.
            vec!["build", "-w", dir, "-o", &out],
            vec!["test", "-w", dir],
        ] {
            let (code, _, stderr) = tempest(&args);
            assert_eq!(code, 1, "{args:?}: {stderr}");
            assert!(
                stderr.contains("aux.temper.md: error: \"aux.temper.md\" is a Windows device name"),
                "{args:?}: {stderr}"
            );
        }
    });
}

#[cfg(feature = "js")]
/// `temper bump` changes only each version's string literal, says what
/// it changed, writes nothing with `--dry-run`, and changes nothing if
/// any library named can't be bumped.  An empty specifier reads a
/// version, even a computed one, and with JSON, versions are records on
/// stdout.
#[test]
fn bump_changes_versions_in_configs() {
    let config = "# A\n\nProse.\n\n    export let name = \"a\";\n    export let version = \"1.0.1\";\n\nMore.\n";
    let files = [
        ("config.temper.md", config),
        ("a.temper.md", "    export let x = 1;\n"),
        (
            "b/config.temper.md",
            "    export let name = \"b\";\n    export let version = \"2.0.0-rc.1\";\n",
        ),
        ("b/b.temper.md", "    export let y = 2;\n"),
        (
            "computed/config.temper.md",
            "    export let name = \"computed\";\n    let major = \"3\";\n    \
             export let version = \"${major}.0.0\";\n",
        ),
        ("computed/c.temper.md", "    export let z = 3;\n"),
        ("none/config.temper.md", "    export let name = \"none\";\n"),
        ("none/n.temper.md", "    export let w = 4;\n"),
    ];
    with_library("bump", &files, |dir| {
        let a = slashed_path(dir, "config.temper.md");
        let b = slashed_path(dir, "b/config.temper.md");
        let read = |path: &str| fs::read_to_string(path).unwrap();
        let said = format!(
            "{a}:6: export let version = \"1.0.1\";\n\
             {a}:6: export let version = \"1.0.2-wip\";\n\
             {b}:2: export let version = \"2.0.0-rc.1\";\n\
             {b}:2: export let version = \"2.0.0-rc.2\";\n"
        );
        let args = ["bump", "-w", dir, "a@patch, pre+=wip", "b@pre=rc.2"];
        // A dry run says the same, and writes nothing.
        let mut dry = args.to_vec();
        dry.insert(1, "--dry-run");
        let (code, stdout, stderr) = tempest(&dry);
        assert_eq!((code, stdout.as_str()), (0, said.as_str()), "{stderr}");
        assert_eq!(read(&a), config);
        let (code, stdout, stderr) = tempest(&args);
        assert_eq!((code, stdout.as_str()), (0, said.as_str()), "{stderr}");
        assert_eq!(read(&a), config.replace("\"1.0.1\"", "\"1.0.2-wip\""));
        assert!(read(&b).contains("version = \"2.0.0-rc.2\";"));
        // With JSON, each new version is a record, on stdout in place of
        // the lines, at its literal.
        let (code, stdout, stderr) = tempest(&["bump", "-w", dir, "--logformat", "json", "a@pre="]);
        assert_eq!(code, 0, "{stderr}");
        let left = config.find("\"1.0.1\"").unwrap();
        let record = format!(
            "{{ \"level\": \"info\", \"template\": \"VersionAfterBump\", \
             \"pos\": {{ \"loc\": {a:?}, \"left\": {left}, \"right\": {} }}, \
             \"values\": [ \"a\", \"1.0.2-wip\", \"1.0.2\", {a:?}, 6 ], \
             \"message\": \"{a}:6: a's version is now 1.0.2, from 1.0.2-wip\" }}\n",
            left + 7
        );
        assert_eq!(stdout, record);
        assert_eq!(stderr, "{ \"task\": \"Bump\", \"ok\": true }\n");
        // An empty specifier reads the version and writes nothing, so a
        // computed version is fine; with JSON, its record is at its
        // initializer, with the same old and new versions.
        let computed = slashed_path(dir, "computed/config.temper.md");
        let computed_config = read(&computed);
        let (code, stdout, stderr) = tempest(&["bump", "-w", dir, "a@", "computed@"]);
        assert_eq!(code, 0, "{stderr}");
        assert_eq!(
            stdout,
            format!("{a}:6: a's version is 1.0.2\n{computed}:3: computed's version is 3.0.0\n")
        );
        assert_eq!(read(&computed), computed_config);
        let (code, stdout, stderr) =
            tempest(&["bump", "-w", dir, "--logformat", "json", "computed@"]);
        assert_eq!(code, 0, "{stderr}");
        let left = computed_config.find("\"${major}").unwrap();
        let right = left + "\"${major}.0.0\"".len();
        let record = format!(
            "{{ \"level\": \"info\", \"template\": \"VersionAfterBump\", \
             \"pos\": {{ \"loc\": {computed:?}, \"left\": {left}, \"right\": {right} }}, \
             \"values\": [ \"computed\", \"3.0.0\", \"3.0.0\", {computed:?}, 3 ], \
             \"message\": \"{computed}:3: computed's version is 3.0.0\" }}\n"
        );
        assert_eq!(stdout, record);
        // Any problem changes nothing, and each is said.
        let (code, stdout, stderr) = tempest(&[
            "bump",
            "-w",
            dir,
            "a@minor",
            "computed@patch",
            "none@patch",
            "nosuch@patch",
            "b@nonsense",
        ]);
        assert_eq!((code, stdout.as_str()), (1, ""), "{stderr}");
        for expected in [
            format!("{computed}:3: computed's version isn't a string literal"),
            "none has no version for temper bump to change".to_string(),
            "no library named nosuch under the work root; there are a, b, computed, none"
                .to_string(),
            "b@nonsense: `nonsense` isn't a change".to_string(),
            "4 problems, so no version was changed".to_string(),
        ] {
            assert!(stderr.contains(&expected), "{expected}: {stderr}");
        }
        assert!(read(&a).contains("version = \"1.0.2\";"));
        // Naming nothing is a mistake too.
        let (code, _, stderr) = tempest(&["bump", "-w", dir]);
        assert_eq!(code, 1, "{stderr}");
    });
}

#[cfg(feature = "js")]
#[test]
fn bundle_each_library_but_those_excluded() {
    let files = [
        ("a.temper.md", "    export let x = 1;\n"),
        (
            "tools/config.temper.md",
            "    export let name = \"tools\";\n",
        ),
        ("tools/t.temper.md", "    export let t = 2;\n"),
    ];
    with_library("bundle-each", &files, |dir| {
        let out = format!("{dir}/out");
        let bundles = |extra: &[&str]| {
            let _ = fs::remove_dir_all(&out);
            let mut args = vec!["bundle", "-w", dir, "-b", "js", "-o", &out];
            args.extend(extra);
            let (code, stdout, stderr) = tempest(&args);
            let mut names: Vec<String> = (fs::read_dir(&out).into_iter().flatten())
                .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
                .collect();
            names.sort();
            (code, stdout.lines().count(), names, stderr)
        };
        let (code, lines, names, stderr) = bundles(&[]);
        assert_eq!(code, 0, "{stderr}");
        assert_eq!(
            (lines, names),
            (
                2,
                vec![
                    "a-0.0.0-unversioned.tar.gz".to_string(),
                    "tools-0.0.0-unversioned.tar.gz".into()
                ]
            )
        );
        let (code, _, names, stderr) = bundles(&["--exclude-library", "tools"]);
        assert_eq!(code, 0, "{stderr}");
        assert_eq!(names, ["a-0.0.0-unversioned.tar.gz"]);
        // Or those chosen.
        let (code, _, names, stderr) = bundles(&["--library", "tools"]);
        assert_eq!(code, 0, "{stderr}");
        assert_eq!(names, ["tools-0.0.0-unversioned.tar.gz"]);
        let (code, _, names, stderr) = bundles(&["--library", "tools", "--library", "a"]);
        assert_eq!((code, names.len()), (0, 2), "{stderr}");
        // Every problem is said, each library's too, and none is bundled.
        let missing =
            r#"{"libraries": {"a": {"readmes": ["no-a.md"]}, "tools": {"readmes": ["no-t.md"]}}}"#;
        let (code, _, names, stderr) = bundles(&["--bundle-extras", missing]);
        assert_eq!((code, names.len()), (1, 0), "{stderr}");
        for why in [
            "README no-a.md",
            "README no-t.md",
            "2 problems, so no bundle",
        ] {
            assert!(stderr.contains(why), "{stderr}");
        }
        // As JSON records, one a line, under --logformat json.
        let (code, _, _, stderr) = bundles(&["--bundle-extras", missing, "--logformat", "json"]);
        assert_eq!(code, 1, "{stderr}");
        let records: Vec<serde_json::Value> = (stderr.lines())
            .map(|line| serde_json::from_str(line).unwrap_or_else(|_| panic!("{line}")))
            .collect();
        let unreadable = (records.iter())
            .filter(|r| r["template"] == "ExtrasUnreadable")
            .count();
        assert_eq!(unreadable, 2, "{stderr}");
        // Mistakes make no bundles.
        for (extra, code, why) in [
            (
                &["--exclude-library", "tool"][..],
                1,
                "no library named tool",
            ),
            (
                &[
                    "--exclude-library",
                    "tools",
                    "--bundle-extras",
                    r#"{"libraries": {"tools": {}}}"#,
                ],
                1,
                "tools has extras but isn't bundled",
            ),
            (
                &[
                    "--library",
                    "a",
                    "--bundle-extras",
                    r#"{"libraries": {"tools": {}}}"#,
                ],
                1,
                "tools has extras but isn't bundled",
            ),
            (
                &["--library", "a", "--exclude-library", "tools"],
                1,
                "don't go together",
            ),
            (
                &["--library", "x", "--library", "y"],
                1,
                "no library named y",
            ),
            (
                &["--bundle-extras", r#"{"libraries": {"a": {"readme": []}}}"#],
                1,
                "$.libraries[\"a\"]: \"readme\" isn't an extra (readmes is)",
            ),
            (
                &["--bundle-extras", r#"{"a": {}}"#],
                1,
                "$: \"a\" isn't an extra (legalese and libraries are)",
            ),
            (&["--bundle-extras", "[]"], 1, "$ should be an object"),
            (&["--bundle-extras", "{"], 1, "isn't JSON"),
        ] {
            let (got, _, names, stderr) = bundles(extra);
            assert_eq!((got, names.len()), (code, 0), "{extra:?}: {stderr}");
            assert!(stderr.contains(why), "{extra:?}: {stderr}");
        }
    });
}

/// A bundle's entries, by their names under its top directory, with
/// their text.
#[cfg(feature = "js")]
fn bundle_entries(path: &str) -> std::collections::BTreeMap<String, String> {
    let bytes = fs::read(path).unwrap();
    let mut archive = tar::Archive::new(flate2::read::GzDecoder::new(bytes.as_slice()));
    let mut out = std::collections::BTreeMap::new();
    for entry in archive.entries().unwrap() {
        let mut entry = entry.unwrap();
        let name = entry.path().unwrap().to_string_lossy().into_owned();
        let name = name.split_once('/').unwrap().1.to_string();
        let mut text = String::new();
        std::io::Read::read_to_string(&mut entry, &mut text).unwrap();
        out.insert(name, text);
    }
    out
}

#[cfg(feature = "js")]
#[test]
fn bundle_what_was_built() {
    if Command::new("git").arg("--version").output().is_err() {
        return;
    }
    // The library's in `src`, beside a README and a license, one of which
    // `.temperignore` skips.  The project's READMEs are outside it.
    let files = [
        ("README.md", "# Project\n"),
        ("README.ja.md", "# プロジェクト\n"),
        ("src/a.temper.md", "    export let x = 1;\n"),
        ("src/README.md", "# A\n"),
        ("src/LICENSE", "Skipped.\n"),
        ("src/.temperignore", "LICENSE\n"),
        (".gitignore", "temper.out/\nout/\n"),
    ];
    with_library("bundle", &files, |dir| {
        fs::rename(
            format!("{dir}/config.temper.md"),
            format!("{dir}/src/config.temper.md"),
        )
        .unwrap();
        git(dir, &["init", "-q", "--object-format=sha1"]);
        git(dir, &["add", "."]);
        git(dir, &["commit", "-q", "-m", "A"]);
        let config = format!("{dir}/src/config.temper.md");
        let unversioned = fs::read_to_string(&config).unwrap();
        let versioned = format!("{unversioned}    export let version = \"1.0.0\";\n");
        fs::write(&config, &versioned).unwrap();
        git(dir, &["commit", "-q", "-a", "-m", "1.0.0"]);
        let out = format!("{dir}/out");
        let path = format!("{out}/a-1.0.0.tar.gz");
        let readme = format!("{dir}/README.md");
        let readme_ja = format!("{dir}/README.ja.md");
        // Legalese by paths from where temper runs, which outside a
        // library it doesn't build from.
        fs::write(format!("{dir}/LICENSE-MIT"), "MIT\n").unwrap();
        fs::create_dir_all(format!("{dir}/docs")).unwrap();
        fs::write(format!("{dir}/docs/NOTICE"), "Notice\n").unwrap();
        let extras = serde_json::json!({
            "legalese": ["LICENSE-MIT", "./docs/NOTICE"],
            "libraries": { "a": { "readmes": [&readme, &readme_ja] } },
        })
        .to_string();
        let args = [
            "bundle",
            "-w",
            dir,
            "-b",
            "js",
            "--prod",
            "--bundle-extras",
            &extras,
            "-o",
            &out,
        ];
        let (code, stdout, stderr) = tempest_in(dir, &args, &[]);
        assert_eq!(code, 0, "{stderr}");
        assert!(!stderr.contains("warning"), "as committed: {stderr}");
        let (hash, named) = stdout.trim_end().split_once("  ").unwrap();
        assert_eq!((hash.len(), named), (64, slashed(&path).as_str()));
        let first = fs::read(&path).unwrap();
        let entries = bundle_entries(&path);
        let snapshot: Vec<&str> = (entries.keys())
            .filter_map(|n| n.strip_prefix("workroot-snapshot/"))
            .collect();
        assert_eq!(
            snapshot,
            [
                "src/.temperignore",
                "src/README.md",
                "src/a.temper.md",
                "src/config.temper.md"
            ],
            "what the build read, under the work root, less what it skips"
        );
        let readmes: Vec<(&str, &str)> = (entries.iter())
            .filter_map(|(n, t)| Some((n.strip_prefix("readmes/")?, t.as_str())))
            .collect();
        assert_eq!(
            readmes,
            [
                ("README.ja.md", "# プロジェクト\n"),
                ("README.md", "# Project\n")
            ],
            "the READMEs given, apart from the snapshot"
        );
        let legalese: Vec<(&str, &str)> = (entries.iter())
            .filter_map(|(n, t)| Some((n.strip_prefix("legalese/")?, t.as_str())))
            .collect();
        assert_eq!(
            legalese,
            [("LICENSE-MIT", "MIT\n"), ("docs/NOTICE", "Notice\n")],
            "legalese by the paths given"
        );
        assert!(
            entries.contains_key("temper.out/js/index.js"),
            "{entries:?}"
        );
        // Each part's digest, and the commit, as in-toto digest sets.
        let meta = |entries: &std::collections::BTreeMap<String, String>| {
            serde_json::from_str::<serde_json::Value>(&entries[".tempermeta/bundle.json"]).unwrap()
        };
        let json = meta(&entries);
        let parts = json["parts"].as_object().unwrap();
        let names: Vec<&str> = parts.keys().map(String::as_str).collect();
        assert_eq!(
            names,
            ["legalese", "readmes", "temper.out/js", "workroot-snapshot"]
        );
        assert_eq!(
            parts["workroot-snapshot"]["dirHash"]
                .as_str()
                .unwrap()
                .len(),
            64
        );
        assert_eq!(json["source"]["gitCommit"].as_str().unwrap().len(), 40);
        assert!(!entries.contains_key(".tempermeta/source/uncommitted"));
        // The compiler, as this build of it names itself.
        let tools = &entries[".tempermeta/tools.json"];
        let version = temper_driver::version::built().to_string();
        assert!(
            tools.contains(&format!("\"version\": \"{version}\"")),
            "{tools}"
        );
        if let Some(head) = temper_driver::version::commit_full() {
            assert!(
                tools.contains(&format!("\"commit\": \"{head}\"")),
                "{tools}"
            );
        }
        // The compiler by its executable's digest, which a release's
        // attestations would vouch for.
        let exe = Path::new(env!("CARGO_BIN_EXE_temper"));
        let sha256 = temper_driver::bundle::executable_sha256(exe).unwrap();
        assert!(
            tools.contains(&format!("\"sha256\": \"{sha256}\"")),
            "{tools}"
        );
        assert!(!tools.contains("modified"), "{tools}");
        // The same again, byte for byte.
        let (code, again, stderr) = tempest_in(dir, &args, &[]);
        assert_eq!(code, 0, "{stderr}");
        assert_eq!(
            (again.as_str(), fs::read(&path).unwrap()),
            (stdout.as_str(), first.clone())
        );
        // Without Git, as where it isn't installed, the same bundle but
        // for the commit it can't name: Git only adds to it.
        let no_git = format!("{dir}/no-git-on-path");
        fs::create_dir_all(&no_git).unwrap();
        let (code, _, stderr) = tempest_in(dir, &args, &[("PATH", &no_git)]);
        assert_eq!(code, 0, "{stderr}");
        let without = bundle_entries(&path);
        let differ: Vec<&str> = (entries.keys().chain(without.keys()))
            .filter(|n| entries.get(*n) != without.get(*n))
            .map(String::as_str)
            .collect();
        assert_eq!(
            differ,
            [".tempermeta/bundle.json", ".tempermeta/bundle.json"]
        );
        let mut expected = json.clone();
        expected.as_object_mut().unwrap().remove("source");
        assert_eq!(meta(&without), expected);
        // --strict-rev needs Git to vouch for the files, as it does here
        // with it, but can't without.
        let mut strict = args.to_vec();
        strict.extend(["--strict-rev", "--logformat", "json"]);
        let (code, _, stderr) = tempest_in(dir, &strict, &[]);
        assert_eq!(code, 0, "{stderr}");
        let (code, _, stderr) = tempest_in(dir, &strict, &[("PATH", &no_git)]);
        assert_eq!(code, 1, "{stderr}");
        assert!(stderr.contains("\"StrictRevNoGit\""), "{stderr}");
        fs::remove_dir(&no_git).unwrap();
        // An edit, not committed, is what's built from, and the bundle
        // says what isn't as committed: the edit, and a file not added.
        fs::write(format!("{dir}/src/a.temper.md"), "    export let x = 2;\n").unwrap();
        fs::write(format!("{dir}/src/b temper.md"), "    export let y = 3;\n").unwrap();
        // Under --strict-rev, that's an error, and no bundle is written.
        let before = fs::read(&path).unwrap();
        let (code, _, stderr) = tempest_in(dir, &strict, &[]);
        assert_eq!(code, 1, "{stderr}");
        let said: Vec<serde_json::Value> = (stderr.lines())
            .map(|line| serde_json::from_str(line).unwrap_or_else(|_| panic!("{line}")))
            .filter(|r: &serde_json::Value| r["template"] == "Uncommitted")
            .collect();
        assert_eq!(said.len(), 1, "{stderr}");
        assert_eq!(said[0]["level"], "error");
        assert_eq!(said[0]["values"][0], "a");
        assert_eq!(said[0]["values"][2], "src/a.temper.md");
        assert_eq!(said[0]["values"][3], 2);
        assert_eq!(fs::read(&path).unwrap(), before);
        // Otherwise it's bundled, and listed in the bundle, but not said.
        let (code, _, stderr) = tempest_in(dir, &args, &[]);
        assert_eq!(code, 0, "{stderr}");
        assert!(!stderr.contains("src/a.temper.md"), "{stderr}");
        let edited = bundle_entries(&path);
        assert_eq!(
            edited["workroot-snapshot/src/a.temper.md"],
            "    export let x = 2;\n"
        );
        assert_eq!(
            edited[".tempermeta/source/uncommitted"],
            "src/a.temper.md\nsrc/b temper.md\n"
        );
        assert_ne!(
            meta(&edited)["parts"]["workroot-snapshot"],
            json["parts"]["workroot-snapshot"]
        );
        // Build identifiers are the config's, in bundle.json, but don't
        // name the bundle.
        let with_build = format!("{unversioned}    export let version = \"1.0.0-rc.1+b.5\";\n");
        fs::write(&config, &with_build).unwrap();
        let (code, stdout, stderr) = tempest(&["bundle", "-w", dir, "-b", "js", "-o", &out]);
        assert_eq!(code, 0, "{stderr}");
        assert!(
            stdout.trim_end().ends_with("/a-1.0.0-rc.1.tar.gz"),
            "{stdout}"
        );
        let built = bundle_entries(&format!("{out}/a-1.0.0-rc.1.tar.gz"));
        assert_eq!(meta(&built)["version"], "1.0.0-rc.1+b.5");
        // A config without a version is 0.0.0-unversioned.
        fs::write(&config, &unversioned).unwrap();
        let (code, stdout, stderr) = tempest(&["bundle", "-w", dir, "-b", "js", "-o", &out]);
        assert_eq!(code, 0, "{stderr}");
        assert!(
            stdout.trim_end().ends_with("/a-0.0.0-unversioned.tar.gz"),
            "{stdout}"
        );
        // READMEs are named by their paths from the extras' root, so two
        // of one name can both go in.
        let src_readme = format!("{dir}/src/README.md");
        let same_name =
            serde_json::json!({ "libraries": { "a": { "readmes": [&readme, &src_readme] } } });
        let same_name = same_name.to_string();
        let (code, _, stderr) = tempest(&[
            "bundle",
            "-w",
            dir,
            "-b",
            "js",
            "--bundle-extras",
            &same_name,
            "-o",
            &out,
        ]);
        assert_eq!(code, 0, "{stderr}");
        let both: Vec<String> = (bundle_entries(&format!("{out}/a-0.0.0-unversioned.tar.gz")))
            .into_keys()
            .filter(|n| n.starts_with("readmes/"))
            .collect();
        assert_eq!(both, ["readmes/README.md", "readmes/src/README.md"]);
        // Extras above the work root: their root is its parent, which
        // bundle.json counts, and the bundle is the same wherever temper
        // runs from, the paths being from there.
        let from = |cwd: &str, work_root: &str, license: &str, out: &str| {
            let extras = serde_json::json!({ "legalese": [license] }).to_string();
            let args = [
                "bundle",
                "-w",
                work_root,
                "-b",
                "js",
                "--bundle-extras",
                &extras,
                "-o",
                out,
            ];
            let (code, stdout, stderr) = tempest_in(cwd, &args, &[]);
            assert_eq!(code, 0, "{stderr}");
            fs::read(stdout.trim_end().split_once("  ").unwrap().1).unwrap()
        };
        let src = format!("{dir}/src");
        let above = from(dir, "src", "LICENSE-MIT", &format!("{dir}/out-above"));
        let within = from(&src, ".", "../LICENSE-MIT", &format!("{dir}/out-within"));
        assert!(above == within, "the same bundle from either directory");
        let path = format!("{dir}/out-above/a-0.0.0-unversioned.tar.gz");
        let entries = bundle_entries(&path);
        assert_eq!(entries["legalese/LICENSE-MIT"], "MIT\n");
        assert_eq!(meta(&entries)["extras"]["parentsOfWorkRoot"], 1);
        // The version is only ever the config's.
        let (code, _, stderr) = tempest(&["bundle", "-w", dir, "--version", "1.0.1", "-o", &out]);
        assert_eq!(code, 2, "{stderr}");
        // There's no default output directory: the current one is often
        // the work root, as here, where the next run would scan bundles.
        let before = fs::read_dir(dir).unwrap().count();
        let (code, _, stderr) = tempest_in(dir, &["bundle", "-b", "js"], &[]);
        assert_eq!(code, 2, "{stderr}");
        assert!(stderr.contains("-o DIR is required"), "{stderr}");
        assert_eq!(fs::read_dir(dir).unwrap().count(), before);
    });
}
