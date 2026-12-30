//! Tests of running libraries' tests ([`temper_frontend::library_tests`])
//! on small libraries written to a temporary directory, with std built in
//! or from a directory.

use std::fs;
use temper_frontend::library::FileId;
use temper_frontend::library_cache::LibraryCache;
use temper_frontend::library_tests::{
    Reported, TestOptions, own_tests_only, parse_junit, run_settled_tests, test_dir, test_libraries,
};
use temper_frontend::log::LogFormat;
use temper_frontend::project::{Config, LibrarySources, find_libraries, load_library, work_root};
use temper_frontend::settle::{Settled, settle};
use temper_frontend::sources::Sources;
use temper_frontend::stdlib;
use temper_frontend::to_tmpl::to_tmpl;
use temper_syntax::lex::SourceKind;

/// A temporary directory, removed when dropped.
struct TempTree {
    root: String,
}

impl Drop for TempTree {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.root);
    }
}

/// A fresh directory for a test, with these files, by relative path.
fn write_tree(test: &str, files: &[(&str, &str)]) -> TempTree {
    let dir = std::env::temp_dir().join(format!(
        "tempest-library-tests-{}-{test}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    for (path, text) in files {
        let path = dir.join(path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    TempTree {
        root: dir.to_string_lossy().replace('\\', "/"),
    }
}

/// Tests the libraries under `dir`, with std built in, on a thread with
/// room for the interpreter's recursion, giving whether all passed, and
/// what was written to `out` and `err`, verbosely, listing every test.
fn test(dir: &str) -> (bool, String, String) {
    test_with(dir, None)
}

/// [`test`], with std from `std_dir`, if given.
fn test_with(dir: &str, std_dir: Option<String>) -> (bool, String, String) {
    test_in(dir, true, move || match std_dir {
        Some(std_dir) => Sources::with_std_dir(&std_dir),
        None => Sources::standard(),
    })
}

/// [`test`], in the sources that `sources` makes.
fn test_in(
    dir: &str,
    verbose: bool,
    sources: impl FnOnce() -> Sources + Send + 'static,
) -> (bool, String, String) {
    let dir = dir.to_string();
    std::thread::Builder::new()
        .stack_size(64 << 20)
        .spawn(move || {
            let (mut out, mut err) = (Vec::new(), Vec::new());
            let passed = test_dir(&sources(), &dir, verbose, &mut out, &mut err);
            let text = |b: Vec<u8>| String::from_utf8(b).unwrap();
            (passed, without_steps(&text(out)), text(err))
        })
        .unwrap()
        .join()
        .unwrap()
}

/// Output without each passing test's steps, ` (123 steps)`, which
/// [`runaway_tests_fail_alone`] checks, so the other tests needn't change
/// when the interpreter's steps do.
fn without_steps(out: &str) -> String {
    let mut lines = Vec::new();
    for line in out.split_inclusive('\n') {
        let trimmed = line.trim_end_matches('\n');
        let cut = (trimmed.strip_suffix(" steps)"))
            .and_then(|rest| rest.rsplit_once(" ("))
            .filter(|(_, n)| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()));
        match cut {
            Some((kept, _)) if trimmed.starts_with("  ok      ") => {
                lines.push(format!("{kept}{}", &line[trimmed.len()..]))
            }
            _ => lines.push(line.to_string()),
        }
    }
    lines.concat()
}

/// Tests the libraries under `dir` verbosely, with `fuel` steps for each
/// test, giving whether all passed and what was written to `out`.
fn test_with_fuel(dir: &str, fuel: u64) -> (bool, String) {
    let dir = dir.to_string();
    std::thread::Builder::new()
        .stack_size(64 << 20)
        .spawn(move || {
            let options = TestOptions {
                verbose: true,
                fuel: Some(fuel),
                ..TestOptions::default()
            };
            let (mut out, mut err) = (Vec::new(), Vec::new());
            let sources = Sources::standard();
            let (passed, tally) =
                test_libraries(&sources, &dir, &options, &mut out, &mut err).unwrap();
            let mut out = String::from_utf8(out).unwrap();
            out.push_str(&format!("{}\n", tally.summary()));
            (passed, out)
        })
        .unwrap()
        .join()
        .unwrap()
}

const CONFIG: &str = "# Lib\n\n    export let name = \"lib\";\n";

/// Another library's config, named for its first line.
const OTHER: &str = "# Other\n\nAnother library.\n";

#[test]
fn passing_and_failing_tests() {
    let tree = write_tree(
        "results",
        &[
            ("src/config.temper.md", CONFIG),
            (
                "src/a.temper",
                "export let double(x: Int): Int { x * 2 }\n\
                 test(\"doubles\") { assert(double(2) == 4) }\n\
                 test(\"<odd> & 'quoted'\") { assert(double(2) == 5) }\n",
            ),
        ],
    );
    let root = &tree.root;
    let (passed, out, err) = test(root);
    assert_eq!(err, "");
    assert_eq!(
        out,
        format!(
            "Testing {root}/src\n  \
             ok      doubles\n  \
             failed  <odd> & 'quoted' - expected double(2) == (5) not (4)\n\
             Tests passed: 1 of 2\n"
        )
    );
    assert!(!passed);
}

#[test]
fn quiet_by_default() {
    let tree = write_tree(
        "quiet",
        &[
            ("good/config.temper.md", CONFIG),
            ("good/a.temper", "test(\"fine\") { assert(true) }\n"),
            ("bad/config.temper.md", OTHER),
            (
                "bad/b.temper",
                "test(\"fine\") { assert(true) }\n\
                 test(\"broken\") { assert(1 == 2) }\n",
            ),
        ],
    );
    let root = &tree.root;
    let (passed, out, err) = test_in(root, false, Sources::standard);
    assert_eq!(err, "");
    // Like `temper test`: only failures, under their library, and the summary.
    assert_eq!(
        out,
        format!(
            "Testing {root}/bad\n  \
             failed  broken - expected 1 == (2) not (1)\n\
             Tests passed: 2 of 3\n"
        )
    );
    assert!(!passed);
}

#[test]
fn work_root_and_skipped_directories() {
    let tree = write_tree(
        "root",
        &[
            ("temper.out/x", ""),
            ("lib/config.temper.md", CONFIG),
            (
                "lib/a.temper.md",
                "# A\n\n    test(\"a\") { assert(true) }\n",
            ),
            ("lib/sub/b.temper", "let b = 1;\n"),
            ("lib/.hidden/c.temper", "this is not Temper (\n"),
            ("lib/temper.keep/d.temper", "nor this (\n"),
            ("other/config.temper.md", OTHER),
        ],
    );
    let root = &tree.root;
    // From a library's subdirectory, `temper.out` marks the work root.
    let disk = Sources::standard();
    assert_eq!(work_root(&disk, &format!("{root}/lib/sub")), *root);
    let sources = |dir: &str, files: &[&str], config: &str| LibrarySources {
        root: format!("{root}/{dir}"),
        files: files.iter().map(|f| format!("{root}/{f}")).collect(),
        host_files: Vec::new(),
        config: Config::read(config, dir),
        name_problems: Vec::new(),
    };
    assert_eq!(
        find_libraries(&disk, root, &Default::default()),
        [
            sources("lib", &["lib/a.temper.md", "lib/sub/b.temper"], CONFIG),
            sources("other", &[], OTHER),
        ]
    );
    let (passed, out, _) = test(&format!("{root}/lib/sub"));
    assert!(out.contains("/lib\n  ok      a\nTesting "), "{out}");
    assert!(out.ends_with("/other\nTests passed: 1 of 1\n"), "{out}");
    assert!(passed);
}

#[test]
fn gitignore_files_skip_what_they_list() {
    // As Hrefine's checkout: a build copied a library under
    // `bench/build/`, which the root's `.gitignore` lists, so its config
    // doesn't make a second library of the same name.
    const HREFINE: &str = "# Hrefine\n\n    export let name = \"hrefine\";\n";
    let test_file = "# A\n\n    test(\"a\") { assert(true) }\n";
    let tree = write_tree(
        "gitignore",
        &[
            (".git/HEAD", ""),
            (".gitignore", "# Outputs\nbuild/\n/scratch.temper\n"),
            ("repo/.gitignore", "/src/old/\n*.tmp.temper\n"),
            ("repo/config.temper.md", HREFINE),
            ("repo/src/a.temper.md", test_file),
            ("repo/src/x.tmp.temper", "not Temper (\n"),
            ("repo/src/old/b.temper", "nor this (\n"),
            ("repo/scratch.temper", "let s = 1;\n"),
            ("repo/bench/build/lib/src/config.temper.md", HREFINE),
            ("repo/bench/build/lib/src/a.temper.md", test_file),
            // A deeper file re-includes what a shallower one excludes.
            ("repo/gen/.gitignore", "!keep.tmp.temper\n"),
            ("repo/gen/keep.tmp.temper", "let k = 1;\n"),
        ],
    );
    let root = format!("{}/repo", tree.root);
    let disk = Sources::standard();
    let found = find_libraries(&disk, &root, &Default::default());
    assert_eq!(found.len(), 1, "{found:?}");
    let files: Vec<&str> = (found[0].files.iter())
        .map(|f| f.strip_prefix(&root).unwrap_or(f))
        .collect();
    // The repository's root's `/scratch.temper` is its own, not the work
    // root's.
    assert_eq!(
        files,
        [
            "/gen/keep.tmp.temper",
            "/scratch.temper",
            "/src/a.temper.md"
        ]
    );
    let (passed, out, _) = test(&root);
    assert!(out.ends_with("Tests passed: 1 of 1\n"), "{out}");
    assert!(passed);
}

#[test]
fn tests_not_run_and_errors() {
    let tree = write_tree(
        "not-run",
        &[
            ("config.temper.md", CONFIG),
            (
                "a.temper",
                "console.log(\"starting\");\nlet x = y;\ntest(\"a\") { assert(true) }\n",
            ),
        ],
    );
    let root = &tree.root;
    let (passed, out, err) = test(root);
    assert_eq!(
        err,
        format!("{root}/a.temper:2:9: error: y has not been declared\n")
    );
    assert_eq!(
        out,
        format!(
            "Testing {root}\nstarting\n  Failed: y has not been declared\nTests passed: 0 of 1 (1 not run)\n"
        )
    );
    assert!(!passed);
}

#[test]
fn no_libraries() {
    let tree = write_tree("empty", &[("a.temper", "let a = 1;\n")]);
    let root = &tree.root;
    let (passed, _, err) = test(root);
    assert_eq!(
        err,
        format!("No Temper library (config.temper.md) under {root}\n")
    );
    assert!(!passed);
}

#[test]
fn std_built_in_or_from_a_directory() {
    let testing = stdlib::FILES
        .iter()
        .find(|&&(path, _)| path == "testing/testing.temper.md")
        .unwrap()
        .1;
    let tree = write_tree(
        "std",
        &[
            ("lib/config.temper.md", CONFIG),
            (
                "lib/a.temper",
                "let { Date } = import(\"std/temporal\");\n\
                 test(\"date\") { assert((new Date(2024, 3, 5) orelse panic()).year == 2024) }\n",
            ),
            ("other/config.temper.md", CONFIG),
            (
                "other/b.temper",
                "let { m } = import(\"std/m\");\ntest(\"m\") { assert(m == 1) }\n",
            ),
            ("std/testing/testing.temper.md", testing),
            ("std/m/m.temper", "export let m = 1;\n"),
        ],
    );
    let root = &tree.root;
    // Built in: temporal and testing, but no `m`.
    let (passed, out, err) = test(&format!("{root}/lib"));
    assert_eq!(err, "");
    assert!(
        out.ends_with("  ok      date\nTests passed: 1 of 1\n"),
        "{out}"
    );
    assert!(passed);
    let (passed, _, err) = test(&format!("{root}/other"));
    assert!(err.contains("Import of std/m failed"), "{err}");
    assert!(!passed);
    // From a directory, which has `m` and testing.
    let std_dir = Some(format!("{root}/std"));
    let (passed, out, err) = test_with(&format!("{root}/other"), std_dir);
    assert_eq!(err, "");
    assert!(
        out.ends_with("  ok      m\nTests passed: 1 of 1\n"),
        "{out}"
    );
    assert!(passed);
}

#[test]
fn junit_reports() {
    let lines: Vec<String> = [
        "<testsuites>",
        "  <testsuite name='suite' tests='2' failures='1' time='0.0'>",
        "    <testcase name='a &amp; b' classname='a &amp; b' time='0.0' />",
        "    <testcase name='c' classname='c' time='0.0'>",
        "      <failure message='&lt;x&gt; &#39;y&#39; &#34;z&#34;' />",
        "    </testcase>",
        "  </testsuite>",
        "</testsuites>",
    ]
    .map(String::from)
    .into();
    assert_eq!(
        parse_junit(&lines),
        [
            ("a & b".to_string(), None),
            ("c".to_string(), Some("<x> 'y' \"z\"".to_string())),
        ]
    );
}

/// A library in memory, as the wasm build or an editor's unsaved
/// buffers would give it, with std built in.
#[test]
fn library_in_memory() {
    let files = [
        ("app/config.temper.md", CONFIG),
        (
            "app/a.temper",
            "let { Date } = import(\"std/temporal\");\nlet { b } = import(\"./b\");\n\
             test(\"date\") { assert((new Date(2024, 3, 5) orelse panic()).year == b) }\n",
        ),
        ("app/b/b.temper", "export let b = 2024;\n"),
    ];
    let sources = Sources::memory(&files);
    assert_eq!(work_root(&sources, "app/b"), "app");
    let (passed, out, err) = test_in("app/b", true, move || Sources::memory(&files));
    assert_eq!(err, "");
    assert_eq!(out, "Testing app\n  ok      date\nTests passed: 1 of 1\n");
    assert!(passed);
}

/// Libraries' names, as Kotlin's `libraryNameFor` gives them: what the
/// config exports, which may be computed, else its first line as a slug,
/// else the root's path.
#[test]
fn library_names() {
    let name = |text: &str, path: &str| Config::read(text, path).name;
    assert_eq!(name(CONFIG, "src"), "lib");
    assert_eq!(name("# Hi There!\n", "src"), "hi-there");
    assert_eq!(
        name("\n    export let version = \"1.2.0\";\n", "source/path"),
        "source-path"
    );
    assert_eq!(name("", ""), "unnamed");
    let computed = "# A\n\n    let base = \"geo\";\n    export let name = \"${base}-lib\";\n";
    assert_eq!(name(computed, ""), "geo-lib");
    let config = Config::read(
        "# A\n\n    export let name = \"a\";\n    export let version = \"1.2.0\";\n",
        "",
    );
    assert_eq!(config.get("version"), Some("1.2.0"));
    assert_eq!(config.version_or_default(), "1.2.0");
    assert_eq!(
        Config::read(CONFIG, "").version_or_default(),
        "0.0.0-unversioned"
    );
}

/// Config settling keeps where each export's initializer is, in the
/// config's text, as `temper bump` needs to rewrite a version.
#[test]
fn configs_keep_initializers_spans() {
    let text = "# A\n\n    export let name = \"a\";\n    export let version = \"1.2.0\";\n\
                \n    let v = \"3\";\n    export let computed = \"${v}.0.0\";\n";
    let config = Config::read(text, "");
    let value = |key: &str| {
        let (_, span) = config.values.iter().find(|(k, _)| k == key).unwrap();
        &text[span.start as usize..span.end as usize]
    };
    assert_eq!(value("name"), "\"a\"");
    assert_eq!(value("version"), "\"1.2.0\"");
    assert_eq!(value("computed"), "\"${v}.0.0\"");
}

/// A library imports another by its name, as `import("other-lib/sub")`,
/// and each runs only its own tests.
#[test]
fn libraries_import_each_other() {
    let tree = write_tree(
        "imports",
        &[
            ("config.temper.md", "# Root\n"),
            (
                "app/config.temper.md",
                "# App\n\n    export let name = \"app\";\n",
            ),
            (
                "app/a.temper",
                "let { twice } = import(\"util/math\");\n\
                 let { one } = import(\"util\");\n\
                 test(\"uses util\") { assert(twice(one) == 2) }\n",
            ),
            (
                "util/config.temper.md",
                "# Util\n\n    export let name = \"util\";\n",
            ),
            (
                "util/u.temper",
                "export let one = 1;\ntest(\"util's own\") { assert(one == 1) }\n",
            ),
            (
                "util/math/m.temper",
                "export let twice(x: Int): Int { x * 2 }\n",
            ),
        ],
    );
    let root = &tree.root;
    let (passed, out, err) = test(root);
    assert_eq!(err, "");
    assert!(out.contains("/app\n  ok      uses util\n"), "{out}");
    assert!(out.contains("/util\n  ok      util's own\n"), "{out}");
    assert!(out.ends_with("Tests passed: 2 of 2\n"), "{out}");
    assert!(passed);
}

/// A library's config is a module of its own, not part of its root
/// module, so an import of the library doesn't see what the config
/// declares, as its own modules don't, and as in Kotlin Temper.
#[test]
fn configs_are_not_imported() {
    let tree = write_tree(
        "configs",
        &[
            ("a/config.temper.md", "    export let name = \"a\";\n"),
            ("a/a.temper", "export let one = 1;\n"),
            ("b/config.temper.md", "    export let name = \"b\";\n"),
            (
                "b/b.temper",
                "let { one, name } = import(\"../a\");\n\
                 test(\"one\") { assert(one == 1) }\n",
            ),
        ],
    );
    let (passed, _, err) = test(&tree.root);
    assert!(!passed);
    let error = "/b/b.temper:1:12: error: ../a does not export symbol name\n";
    assert!(err.ends_with(error), "{err}");
    assert!(!err.contains("config.temper.md"), "{err}");
}

/// The library cache: `a` and `b` import `shared`, which has an error, a
/// test, and a module of its own, and `b` imports `a`; `alone` imports
/// nothing. Settled through one cache, in any order, each library's view
/// gives the tmpl, modules, diagnostics, and test results it gets settled
/// alone; without `alone`, each file is parsed (and so settled) once,
/// and `alone`, which shares nothing, starts a new arena.
#[test]
fn shared_libraries_settle_once() {
    let library = |name: &str| format!("    export let name = \"{name}\";\n");
    let tree = write_tree(
        "cache",
        &[
            ("a/config.temper.md", &library("a")),
            (
                "a/a.temper",
                "let { one } = import(\"shared\");\n\
                 let { JsonNull } = import(\"std/json\");\n\
                 export let two(): Int { one() + 1 }\n",
            ),
            ("alone/config.temper.md", &library("alone")),
            ("alone/alone.temper", "export let four = 4;\n"),
            ("b/config.temper.md", &library("b")),
            (
                "b/b.temper",
                "let { one } = import(\"shared\");\n\
                 let { two } = import(\"a\");\n\
                 export let three(): Int { one() + two() }\n\
                 test(\"three\") { assert(three() == 3) }\n",
            ),
            ("shared/config.temper.md", &library("shared")),
            (
                "shared/shared.temper",
                "let { half } = import(\"./more\");\n\
                 export let one(): Int { half(2) }\n\
                 let bad: String = 5;\n\
                 test(\"one\") { assert(one() == 1) }\n",
            ),
            (
                "shared/more/more.temper",
                "export let half(x: Int): Int { x / 2 }\n",
            ),
        ],
    );
    let sources = Sources::standard();
    let all = find_libraries(&sources, &tree.root, &Default::default());
    let names: Vec<&str> = all.iter().map(|l| l.config.name.as_str()).collect();
    assert_eq!(names, ["a", "alone", "b", "shared"]);
    let ours = |paths: &[String]| -> Vec<String> {
        (paths.iter())
            .filter_map(|p| p.strip_prefix(&tree.root).map(String::from))
            .collect()
    };
    let (a, alone, b, shared) = (&all[0], &all[1], &all[2], &all[3]);
    let (rounds, paths) = settle_in_order(&sources, &all, &[a, b, shared]);
    assert_eq!(
        ours(&paths),
        [
            "/a/a.temper",
            "/b/b.temper",
            "/shared/more/more.temper",
            "/shared/shared.temper",
        ]
    );
    // a's round loaded shared's two modules, and b's round a's, so
    // shared's had nothing left to add or settle.
    let added = |name: &str| added_by(&rounds, name);
    assert!(added("a").0 > 3, "{rounds:?}");
    assert_eq!(added("b").0, 1, "{rounds:?}");
    assert_eq!(added("shared"), (0, 0), "{rounds:?}");
    // The other way round, the views are still as alone, rebuilt from
    // the imports recorded as each file was loaded, `./more`'s among
    // them: shared's round loads its two files and std's testing, for
    // its test, and b's loads a, so a's has nothing left.
    let (rounds, _) = settle_in_order(&sources, &all, &[shared, b, a]);
    assert_eq!(added_by(&rounds, "shared").0, 3, "{rounds:?}");
    assert_eq!(added_by(&rounds, "a"), (0, 0), "{rounds:?}");
    // `alone` reuses nothing, so its arena holds only its own file; b,
    // whose own files import nothing that arena holds, starts another.
    let (rounds, paths) = settle_in_order(&sources, &all, &[a, alone, b]);
    assert_eq!(rounds[1].1, 1, "{rounds:?}");
    assert_eq!(
        ours(&paths),
        [
            "/a/a.temper",
            "/b/b.temper",
            "/shared/more/more.temper",
            "/shared/shared.temper",
        ]
    );
    settle_as_alone(&sources, &all);
}

/// A library's round as [`settle_in_order`] records it: its name, and
/// the files its view's arena holds and the steps its session has taken
/// once it's settled.
type Round = (String, usize, u64);

/// The files and steps a library's round added, where every library
/// shares the shared session.
fn added_by(rounds: &[Round], name: &str) -> (usize, u64) {
    let i = (rounds.iter()).position(|(n, _, _)| n == name).unwrap();
    let (_, files, steps) = rounds[i];
    match i.checked_sub(1) {
        Some(before) => (files - rounds[before].1, steps - rounds[before].2),
        None => (files, steps),
    }
}

/// Settles each of `all` through one cache, in order, checking its view
/// gives what settling it alone gives ([`summary`]); gives each one's
/// round, and the paths of the files the last one's arena holds
/// ([`arena_paths`]).
fn settle_as_alone(sources: &Sources, all: &[LibrarySources]) -> (Vec<Round>, Vec<String>) {
    let order: Vec<&LibrarySources> = all.iter().collect();
    settle_in_order(sources, all, &order)
}

/// [`settle_as_alone`], settling the libraries in `order`.
fn settle_in_order(
    sources: &Sources,
    all: &[LibrarySources],
    order: &[&LibrarySources],
) -> (Vec<Round>, Vec<String>) {
    let mut cache = LibraryCache::new();
    let mut rounds = Vec::new();
    let mut paths = Vec::new();
    for &library in order {
        let name = &library.config.name;
        let mut alone = settle(load_library(sources, library, all).unwrap());
        own_tests_only(&mut alone.modules, &alone.library, library, all);
        let (shared, steps, arena) = cache
            .with_settled(sources, library, all, |s| {
                (summary(s, name), s.steps, arena_paths(&s.library))
            })
            .unwrap();
        assert_eq!(shared, summary(&alone, name), "{name}");
        rounds.push((name.clone(), arena.len(), steps));
        paths = arena;
    }
    (rounds, paths)
}

/// The paths of the files an arena holds, each once, sorted.
fn arena_paths(lib: &temper_frontend::library::Library) -> Vec<String> {
    let mut paths: Vec<String> = lib.files.iter().map(|f| f.path.clone()).collect();
    let count = paths.len();
    paths.sort();
    paths.dedup();
    assert_eq!(paths.len(), count, "{paths:?}");
    paths
}

/// A library's diagnostics, as commands report them, unsorted: `b`,
/// with an expansion error and a type error in each of two files,
/// imports `a`, and gives the same text from the cache, after `a`'s
/// round, as settled alone, each through a fresh [`Reported`].
#[test]
fn shared_diagnostics_in_order() {
    let library = |name: &str| format!("    export let name = \"{name}\";\n");
    let tree = write_tree(
        "cache-diagnostics",
        &[
            ("a/config.temper.md", &library("a")),
            ("a/a.temper", "export let one(): Int { 1 }\n"),
            ("b/config.temper.md", &library("b")),
            (
                "b/b.temper",
                "let { one } = import(\"a\");\n\
                 let x: String = one();\n\
                 export let y = missing;\n",
            ),
            (
                "b/c.temper",
                "export let z: Boolean = 2;\nlet w = alsoMissing + 1;\n",
            ),
        ],
    );
    let sources = Sources::standard();
    let all = find_libraries(&sources, &tree.root, &Default::default());
    let b = &all[1];
    let text = |s: &Settled| Reported::new(false).new_diagnostics(s, b, &all, LogFormat::Text);
    let alone = text(&settle(load_library(&sources, b, &all).unwrap()));
    let mut cache = LibraryCache::new();
    cache.with_settled(&sources, &all[0], &all, |_| ()).unwrap();
    let shared = cache.with_settled(&sources, b, &all, text).unwrap();
    assert_eq!(alone.matches(": error: ").count(), 4, "{alone}");
    assert_eq!(shared, alone);
}

/// A library whose first files import nothing, but a later one imports a
/// library settled before, still shares its arena; one that imports only
/// std starts another.
#[test]
fn later_imports_share_the_arena() {
    let library = |name: &str| format!("    export let name = \"{name}\";\n");
    let tree = write_tree(
        "later-imports",
        &[
            ("a/config.temper.md", &library("a")),
            ("a/a.temper", "export let one = 1;\n"),
            ("b/config.temper.md", &library("b")),
            ("b/b1.temper", "export let two = 2;\n"),
            (
                "b/b2.temper",
                "let { one } = import(\"../a\");\nexport let three = one + two;\n",
            ),
            ("c/config.temper.md", &library("c")),
            (
                "c/c.temper",
                "let { JsonNull } = import(\"std/json\");\nexport let n = new JsonNull();\n",
            ),
        ],
    );
    let sources = Sources::standard();
    let all = find_libraries(&sources, &tree.root, &Default::default());
    let (rounds, _) = settle_in_order(&sources, &all, &[&all[0], &all[1]]);
    assert_eq!(added_by(&rounds, "b").0, 2, "{rounds:?}");
    let (_, paths) = settle_as_alone(&sources, &all);
    let ours: Vec<&str> = (paths.iter())
        .filter_map(|p| p.strip_prefix(&tree.root))
        .collect();
    assert_eq!(ours, ["/c/c.temper"]);
}

/// A library's view gives only its modules' diagnostics, not those of
/// another library settled before it in the same arena: `b` imports
/// nothing, and a fresh [`Reported`] finds nothing in its view after
/// `a`'s round found an error.
#[test]
fn views_give_their_own_diagnostics() {
    let library = |name: &str| format!("    export let name = \"{name}\";\n");
    let tree = write_tree(
        "view-diagnostics",
        &[
            ("a/config.temper.md", &library("a")),
            ("a/a.temper", "export let x: String = 1;\n"),
            ("b/config.temper.md", &library("b")),
            ("b/b.temper", "export let y = 2;\n"),
        ],
    );
    let sources = Sources::standard();
    let all = find_libraries(&sources, &tree.root, &Default::default());
    let mut cache = LibraryCache::new();
    let text = |s: &Settled, library| {
        Reported::new(false).new_diagnostics(s, library, &all, LogFormat::Text)
    };
    let a = cache.with_settled(&sources, &all[0], &all, |s| text(s, &all[0]));
    assert_eq!(a.unwrap().matches(": error: ").count(), 1);
    let b = cache.with_settled(&sources, &all[1], &all, |s| {
        (text(s, &all[1]), s.diagnostics().count())
    });
    assert_eq!(b.unwrap(), (String::new(), 0));
}

/// A module's tests run in source order, by file then position, however
/// its rounds go: `md`'s `a.temper` imports `core`, which waits on it
/// alone but not once `core`'s round settled it, while `b.temper` and
/// `c.temper` import nothing, and `c.temper`'s test needs `a.temper`'s
/// export. Settled after `core` or alone, `md` gives the same view.
#[test]
fn tests_in_source_order() {
    let library = |name: &str| format!("    export let name = \"{name}\";\n");
    let tree = write_tree(
        "test-order",
        &[
            ("core/config.temper.md", &library("core")),
            ("core/core.temper", "export let one(): Int { 1 }\n"),
            ("md/config.temper.md", &library("md")),
            (
                "md/a.temper",
                "let { one } = import(\"../core\");\n\
                 export let two(): Int { one() + 1 }\n\
                 test(\"a1\") { assert(two() == 2) }\n\
                 test(\"a2\") { assert(one() == 1) }\n",
            ),
            ("md/b.temper", "test(\"b\") { assert(true) }\n"),
            (
                "md/c.temper",
                "export let four(): Int { two() + two() }\n\
                 test(\"c\") { assert(four() == 4) }\n",
            ),
        ],
    );
    let sources = Sources::standard();
    let all = find_libraries(&sources, &tree.root, &Default::default());
    let names: Vec<&str> = all.iter().map(|l| l.config.name.as_str()).collect();
    assert_eq!(names, ["core", "md"]);
    settle_as_alone(&sources, &all);
    let mut cache = LibraryCache::new();
    let results = cache
        .with_settled(&sources, &all[1], &all, |s| run_settled_tests(s, None))
        .unwrap();
    let order: Vec<&str> = (results.results.iter()).map(|(n, _)| n.as_str()).collect();
    assert_eq!(order, ["a1", "a2", "b", "c"]);
}

/// On a thread with room for settling std's and core's sources.
fn with_room<R: Send + 'static>(f: impl FnOnce() -> R + Send + 'static) -> R {
    std::thread::Builder::new()
        .stack_size(64 << 20)
        .spawn(f)
        .unwrap()
        .join()
        .unwrap()
}

/// Core and std, as the libraries built (copies of the built-in ones, as
/// editors write), go through the cache as other libraries do, and
/// settle as they do alone; a library beside them still imports the
/// built-in std, not the copy.
#[test]
fn core_and_std_settle_as_alone() {
    with_room(|| {
        let mut files: Vec<(String, String)> = vec![
            ("w/core/config.temper.md".into(), CORE_CONFIG.into()),
            (
                "w/user/config.temper.md".into(),
                "    export let name = \"user\";\n".into(),
            ),
            (
                "w/user/user.temper".into(),
                "let { JsonNull } = import(\"std/json\");\n\
                 export let n: JsonNull = new JsonNull();\n\
                 test(\"n\") { assert(true) }\n"
                    .into(),
            ),
        ];
        for (path, text) in temper_frontend::corelib::SOURCES {
            files.push((format!("w/core/{path}"), text.to_string()));
        }
        for (path, text) in stdlib::FILES {
            files.push((format!("w/std/{path}"), text.to_string()));
        }
        let files: Vec<(&str, &str)> = (files.iter())
            .map(|(p, t)| (p.as_str(), t.as_str()))
            .collect();
        let sources = Sources::memory(&files);
        let all = find_libraries(&sources, "w", &Default::default());
        let names: Vec<&str> = all.iter().map(|l| l.config.name.as_str()).collect();
        assert_eq!(names, ["temper-core", "std", "user"]);
        let (_, paths) = settle_as_alone(&sources, &all);
        assert!(paths.iter().any(|p| p == "-std-/json/json.temper.md"));
        assert!(
            paths
                .iter()
                .all(|p| p.starts_with("-std-/") || p.starts_with("w/user/")),
            "{paths:?}"
        );
    });
}

/// A library whose directory has a file its ignore file leaves out
/// settles as it does alone, without that file, while a library that
/// imports it gets the whole directory, as an import loads it.
#[test]
fn ignored_files_settle_as_alone() {
    let library = |name: &str| format!("    export let name = \"{name}\";\n");
    let tree = write_tree(
        "ignored",
        &[
            (".git/HEAD", ""),
            (".gitignore", "/a/skip.temper\n"),
            ("a/config.temper.md", &library("a")),
            ("a/a.temper", "export let one = 1;\n"),
            ("a/skip.temper", "export let two = 2;\n"),
            ("user/config.temper.md", &library("user")),
            (
                "user/user.temper",
                "let { one, two } = import(\"a\");\n\
                 export let three = one + two;\n\
                 test(\"three\") { assert(three == 3) }\n",
            ),
        ],
    );
    let sources = Sources::standard();
    let all = find_libraries(&sources, &tree.root, &Default::default());
    let names: Vec<&str> = all.iter().map(|l| l.config.name.as_str()).collect();
    assert_eq!(names, ["a", "user"]);
    assert_eq!(all[0].files.len(), 1, "{:?}", all[0].files);
    settle_as_alone(&sources, &all);
    let (passed, out, err) = test(&tree.root);
    assert_eq!(err, "", "{out}");
    assert!(passed, "{out}");
}

/// std's own program, settled after a library's round loaded some of
/// its modules, is the one its modules settled alone give; so is
/// [`stdlib::program`]'s; and each std file is loaded once.
#[test]
fn std_program_shares_the_cache() {
    let library = |name: &str| format!("    export let name = \"{name}\";\n");
    let tree = write_tree(
        "std-program",
        &[
            ("a/config.temper.md", &library("a")),
            (
                "a/a.temper",
                "let { JsonNull } = import(\"std/json\");\nexport let n = new JsonNull();\n",
            ),
        ],
    );
    let root = tree.root.clone();
    with_room(move || {
        let sources = Sources::standard();
        // As std's program was settled before it shared the cache.
        let mut library = temper_frontend::library::Library::new();
        for module in stdlib::MODULES {
            let path = format!("{}/{module}/{module}.temper.md", stdlib::DIR);
            let text = sources.read(&path).unwrap();
            library.add_file(&path, &text, SourceKind::Markdown);
        }
        temper_frontend::project::load_imports(&sources, &mut library);
        let mut alone = to_tmpl(&settle(library), "std").unwrap();
        let all = find_libraries(&sources, &root, &Default::default());
        let mut cache = LibraryCache::new();
        cache.with_settled(&sources, &all[0], &all, |_| ()).unwrap();
        let shared = stdlib::program_in(&mut cache, &sources, &all).unwrap();
        alone.library.version = shared.library.version.clone();
        alone.metadata = shared.metadata.clone();
        let text = temper_tmpl::text::write;
        assert_eq!(text(&shared), text(&alone));
        assert_eq!(text(&stdlib::program(&sources).unwrap()), text(&alone));
        // In the session the library's round grew, as its view, which
        // adds nothing now, shows.
        let paths = cache.with_settled(&sources, &all[0], &all, |s| arena_paths(&s.library));
        let paths = paths.unwrap();
        assert!(
            paths.iter().any(|p| p.ends_with("/a/a.temper")),
            "{paths:?}"
        );
        let json = (paths.iter())
            .filter(|p| p.starts_with("-std-/json/"))
            .count();
        assert_eq!(json, 1, "{paths:?}");
    });
}

/// What a library's settled view gives: its tmpl, its modules in the
/// order they run, the diagnostics in its modules' files, sorted, and
/// its tests' results on the interpreter.
fn summary(s: &Settled, name: &str) -> (String, Vec<String>, Vec<String>, String) {
    let lib = &s.library;
    let program = match to_tmpl(s, name) {
        Ok(program) => temper_tmpl::text::write(&program),
        Err(e) => e.to_string(),
    };
    let dirs = (s.modules.iter())
        .map(|m| lib.modules[m.id.0 as usize].dir.clone())
        .collect();
    let files: Vec<FileId> = (s.modules.iter())
        .flat_map(|m| lib.modules[m.id.0 as usize].files.clone())
        .collect();
    let mut diagnostics: Vec<String> = (lib.diagnostics.iter())
        .filter_map(|d| {
            let (file, start) = lib.locate(d.span.start);
            files.contains(&file).then(|| {
                let path = &lib.files[file.0 as usize].path;
                format!("{path}:{start}: {}", d.message.text())
            })
        })
        .collect();
    diagnostics.sort();
    let tests = run_settled_tests(s, None);
    let results = format!("{:?} {:?}", tests.results, tests.failure);
    (program, dirs, diagnostics, results)
}

/// `import("..")` and `import(".")` are relative, as `../` and `./`
/// are, and a bare `import("…")` statement makes a module part of the
/// library without ordering it, so it may name a module that imports the
/// one naming it, as Kotlin allows.
#[test]
fn parent_and_bare_imports() {
    let tree = write_tree(
        "parent-imports",
        &[
            ("config.temper.md", CONFIG),
            ("top.temper", "export let top = 1;\nimport(\"./checks\");\n"),
            (
                "checks/checks.temper",
                "let { top } = import(\"..\");\nlet { inner } = import(\"./inner\");\n\
                 test(\"parent and child\") { assert(top + inner == 3) }\n",
            ),
            ("checks/inner/inner.temper", "export let inner = 2;\n"),
        ],
    );
    let root = &tree.root;
    let (passed, out, err) = test(root);
    assert_eq!(err, "", "{out}");
    assert!(
        out.ends_with("  ok      parent and child\nTests passed: 1 of 1\n"),
        "{out}"
    );
    assert!(passed);
    // A module importing itself, or one that isn't there, fails.
    let tree = write_tree(
        "bare-import-errors",
        &[
            ("config.temper.md", CONFIG),
            ("a.temper", "import(\".\");\nimport(\"./missing\");\n"),
        ],
    );
    let root = &tree.root;
    let (passed, _, err) = test(root);
    assert_eq!(
        err,
        format!(
            "{root}/a.temper:1:1: error: Import of . failed\n\
             {root}/a.temper:2:1: error: Import of ./missing failed\n"
        )
    );
    assert!(!passed);
}

/// Two libraries of one name are an error, as in Kotlin.
#[test]
fn duplicate_names() {
    let tree = write_tree(
        "duplicates",
        &[
            ("a/config.temper.md", CONFIG),
            ("b/config.temper.md", CONFIG),
            ("config.temper.md", "# Root\n"),
        ],
    );
    let root = &tree.root;
    let (passed, _, err) = test(root);
    assert_eq!(err, format!("Two libraries are named lib under {root}\n"));
    assert!(!passed);
}

/// Core's config, as `lib/core/config.temper.md` has it.
const CORE_CONFIG: &str = "# Core\n\n    export let name = \"temper-core\";\n";

/// `temper-core` is core's name: building another library of that name
/// is an error, and its files have none of core's powers, as
/// naming `_listify`. Only a Temper checkout's own `lib/core` is core,
/// whatever its text, as an editor may have changed it.
#[test]
fn temper_core_is_reserved() {
    let text = "export let xs: List<Int> = _listify(1);\n";
    let files = [
        ("user/config.temper.md", CORE_CONFIG),
        ("user/core.temper", text),
    ];
    let (passed, _, err) = test_in("user", true, move || Sources::memory(&files));
    assert!(
        err.contains("temper-core is reserved for Temper's core library"),
        "{err}"
    );
    assert!(!passed);
    // Loaded anyway, it's no more core than any library.
    let sources = Sources::memory(&files);
    let libraries = find_libraries(&sources, "user", &Default::default());
    let mut library = temper_frontend::library::Library::new();
    library.libraries = vec![("temper-core".into(), "user".into())];
    library.add_file("user/core.temper", text, SourceKind::Standalone);
    assert!(!library.in_core(library.files[0].base));
    assert!(load_library(&sources, &libraries[0], &libraries).is_err());
    // A copy of the built-in core, as editors write, is core, by its
    // files' texts, but not with another file or one missing.
    let copy = |extra: &[(&'static str, &'static str)], skip: usize| {
        let core = temper_frontend::corelib::SOURCES;
        let files: Vec<(String, &str)> = std::iter::once(("config.temper.md", CORE_CONFIG))
            .chain(core.iter().skip(skip).copied())
            .chain(extra.iter().copied())
            .map(|(path, text)| (format!("copy/{path}"), text))
            .collect();
        let files: Vec<(&str, &str)> = files.iter().map(|(p, t)| (p.as_str(), *t)).collect();
        let sources = Sources::memory(&files);
        let libraries = find_libraries(&sources, "copy", &Default::default());
        load_library(&sources, &libraries[0], &libraries).is_ok()
    };
    assert!(copy(&[], 0));
    assert!(!copy(&[("more.temper", "export let more = 1;\n")], 0));
    assert!(!copy(&[], 1));
    // A checkout's core at `root`, named `name`, its first file's text
    // `first_text`, with `more` files, and the layout of a Temper checkout
    // around it: a `Cargo.toml` and the compiler's `corelib.rs`.
    let (first, text) = temper_frontend::corelib::SOURCES[0];
    let edited = format!("{text}\nexport let edited = 1;\n");
    let checkout_with = |root: &str, name: &str, first_text: &str, more: &[(&str, &str)]| {
        let config = format!("# Core\n\n    export let name = \"{name}\";\n");
        let repo = format!("{root}/../..");
        let mut files: Vec<(String, String)> = vec![
            (format!("{repo}/Cargo.toml"), "[workspace]\n".into()),
            (
                format!("{repo}/crates/temper-frontend/src/corelib.rs"),
                "//! Core.\n".into(),
            ),
            (format!("{root}/config.temper.md"), config),
        ];
        for &(path, text) in temper_frontend::corelib::SOURCES {
            let text = if path == first { first_text } else { text };
            files.push((format!("{root}/{path}"), text.to_string()));
        }
        for &(path, text) in more {
            files.push((format!("{root}/{path}"), text.to_string()));
        }
        let files: Vec<(&str, &str)> = files
            .iter()
            .map(|(p, t)| (p.as_str(), t.as_str()))
            .collect();
        let sources = Sources::memory(&files);
        let libraries = find_libraries(&sources, root, &Default::default());
        load_library(&sources, &libraries[0], &libraries)
    };
    let checkout = |root: &str, name: &str| checkout_with(root, name, &edited, &[]);
    // Only this compiler's own checkout, by the path it was built from,
    // is core whatever its text, not another directory laid out as one.
    let own = own_checkout("core");
    let library = checkout(&own, "temper-core").unwrap();
    assert_eq!(library.files.len(), temper_frontend::corelib::SOURCES.len());
    for file in &library.files {
        assert!(library.in_core(file.base), "{}", file.path);
    }
    let reserved = "temper-core is reserved for Temper's core library";
    for root in ["repo/lib/core", "lib/core", "/tmp/fake/lib/core"] {
        let err = checkout(root, "temper-core").err();
        assert!(err.is_some_and(|e| e.contains(reserved)), "{root}");
    }
    // Core's own code may `new` its own classes past their private
    // constructors, but not another file's, even in its own checkout.
    // Indented, as code in a literate file.
    let uses = format!("{text}\n    let secret = new Secret();\n");
    let secret = [(
        "secret.temper",
        "export class Secret { private constructor() {} }\n",
    )];
    let library = checkout_with(&own, "temper-core", &uses, &secret).unwrap();
    let errors = settled_errors(library);
    let refused = "Secret is not a concrete type with a public constructor";
    assert!(errors.iter().any(|e| e.contains(refused)), "{errors:?}");
    // Another library there isn't core: its edited file has no powers.
    let library = checkout(&own, "other").unwrap();
    let edited_file = (library.files.iter())
        .find(|f| f.path.ends_with(first))
        .unwrap();
    assert!(!library.in_core(edited_file.base));
    // A file whose text is exactly one of core's is core's in any
    // library, as tests and editors settle core's files from other
    // paths: it can do only what core's own text does. The library's
    // other files have no powers.
    let mut library = temper_frontend::library::Library::new();
    library.add_file("other/copy.temper.md", text, SourceKind::Markdown);
    library.add_file(
        "other/mine.temper",
        "export let xs = 1;\n",
        SourceKind::Standalone,
    );
    assert!(library.in_core(library.files[0].base));
    assert!(!library.in_core(library.files[1].base));
}

/// This compiler's own checkout's `lib/DIR`, by the path it was built
/// from, as `project::load_library` recognizes it.
fn own_checkout(dir: &str) -> String {
    let lib = concat!(env!("CARGO_MANIFEST_DIR"), "/../../lib/");
    let path = std::path::absolute(format!("{lib}{dir}")).unwrap();
    let path = temper_os::path::slashed(&path.to_string_lossy());
    let mut parts: Vec<&str> = Vec::new();
    for part in path.split('/') {
        match part {
            ".." => {
                parts.pop();
            }
            "." => {}
            part => parts.push(part),
        }
    }
    parts.join("/")
}

/// The error messages from settling `library`, on a thread with room for
/// core's.
fn settled_errors(library: temper_frontend::library::Library) -> Vec<String> {
    std::thread::Builder::new()
        .stack_size(64 << 20)
        .spawn(move || {
            let settled = temper_frontend::settle::settle(library);
            (settled.library.diagnostics.iter())
                .filter(|d| d.level == temper_frontend::library::Level::Error)
                .map(|d| d.message.text())
                .collect()
        })
        .unwrap()
        .join()
        .unwrap()
}

/// `std` is std's name, as `temper-core` is core's: another library of
/// that name is an error. A Temper checkout's `lib/std`, edited or not,
/// and the copy of the built-in std that editors write, are std: they
/// settle and translate as std does, `@json` and `@connected` included,
/// not as a library with a second std beside it.
#[test]
fn std_is_reserved() {
    let config = "# Std\n\n    export let name = \"std\";\n";
    let files = [
        ("user/config.temper.md", config),
        ("user/a.temper", "export let a = 1;\n"),
    ];
    let (passed, _, err) = test_in("user", true, move || Sources::memory(&files));
    assert!(
        err.contains("user: std is reserved for Temper's std library"),
        "{err}"
    );
    assert!(!passed);
    // Std's files under `root`, `json`'s edited if `edit`, with more.
    let std_at = |root: &str, edit: bool, more: &[(&str, &'static str)]| {
        let mut files: Vec<(String, String)> = (more.iter())
            .map(|(p, t)| (p.to_string(), t.to_string()))
            .collect();
        for (path, text) in stdlib::FILES {
            let text = match edit && path.starts_with("json/") {
                true => format!("{text}\n    export let edited = 1;\n"),
                false => text.to_string(),
            };
            files.push((format!("{root}/{path}"), text));
        }
        files
    };
    // Loads std from `files` at `root`, checks it's std, and settles and
    // translates it without errors; or the error loading it.
    let load = |files: Vec<(String, String)>, root: &'static str| {
        std::thread::Builder::new()
            .stack_size(64 << 20)
            .spawn(move || {
                let files: Vec<(&str, &str)> = files
                    .iter()
                    .map(|(p, t)| (p.as_str(), t.as_str()))
                    .collect();
                let sources = Sources::memory(&files);
                let libraries = find_libraries(&sources, root, &Default::default());
                let library = load_library(&sources, &libraries[0], &libraries)?;
                for file in library.files.iter().filter(|f| f.path.starts_with(root)) {
                    assert!(library.in_std(file.base), "{}", file.path);
                }
                let settled = temper_frontend::settle::settle(library);
                let errors: Vec<String> = (settled.library.diagnostics.iter())
                    .filter(|d| d.level == temper_frontend::library::Level::Error)
                    .map(|d| d.message.text())
                    .collect();
                assert!(errors.is_empty(), "{errors:?}");
                temper_frontend::to_tmpl::to_tmpl(&settled, "std").unwrap();
                Ok::<(), String>(())
            })
            .unwrap()
            .join()
            .unwrap()
    };
    assert_eq!(load(std_at("copy", false, &[]), "copy"), Ok(()));
    let more = [("copy/more/more.temper", "export let more = 1;\n")];
    assert!(load(std_at("copy", false, &more), "copy").is_err());
    assert!(load(std_at("copy", true, &[]), "copy").is_err());
    // Only this compiler's own checkout is std whatever its text, not
    // another directory laid out as one.
    let repo = [
        ("repo/Cargo.toml", "[workspace]\n"),
        ("repo/crates/temper-frontend/src/stdlib.rs", "//! Std.\n"),
    ];
    let fake = std_at("repo/lib/std", true, &repo);
    let err = load(fake, "repo/lib/std").unwrap_err();
    assert!(
        err.contains("std is reserved for Temper's std library"),
        "{err}"
    );
    let own: &'static str = own_checkout("std").leak();
    assert_eq!(load(std_at(own, true, &[]), own), Ok(()));
}

/// A test that loops forever runs out of its steps and fails alone; the
/// tests before and after it run and pass, each with a budget of its own.
#[test]
fn runaway_tests_fail_alone() {
    let tree = write_tree(
        "runaway",
        &[
            ("src/config.temper.md", CONFIG),
            (
                "src/a.temper",
                "test(\"before\") { assert(1 + 1 == 2) }\n\
                 test(\"loops\") { var i = 0; while (i >= 0) { i = (i + 1) % 10 } }\n\
                 test(\"after\") {\n  var i = 0;\n  while (i < 1000) { i += 1; }\n  assert(i == 1000);\n}\n",
            ),
        ],
    );
    let root = &tree.root;
    let (passed, out) = test_with_fuel(root, 20_000);
    let lines: Vec<&str> = out.lines().collect();
    assert_eq!(lines[0], format!("Testing {root}/src"), "{out}");
    let steps = |line: &str, name: &str| -> u64 {
        let rest = line.strip_prefix(&format!("  ok      {name} ("));
        let n = rest.and_then(|r| r.strip_suffix(" steps)"));
        n.unwrap_or_else(|| panic!("{line}")).parse().unwrap()
    };
    assert!(steps(lines[1], "before") < 5_000, "{out}");
    assert_eq!(
        lines[2],
        "  failed  loops - Panicked: ran out of steps (each test may take 20000)"
    );
    // The loop alone takes several thousand steps, which a budget shared
    // with the test before wouldn't leave room for.
    assert!((5_000..20_000).contains(&steps(lines[3], "after")), "{out}");
    assert_eq!(lines[4..], ["Tests passed: 2 of 3"]);
    assert!(!passed);
}

/// The audit's probe, a `for` loop missing its `i++` (control-flow/loops),
/// at a library's top level: it logs until it runs out of steps, keeping
/// only the first 64 KiB of what it logged, then a note, and fails.
#[test]
fn runaway_top_level_is_cut_short() {
    let tree = write_tree(
        "runaway-top",
        &[
            ("src/config.temper.md", CONFIG),
            (
                "src/a.temper",
                "for (var i = 0; i < 5;) { console.log(i.toString()); }\n\
                 test(\"never runs\") { assert(true) }\n",
            ),
        ],
    );
    let root = &tree.root;
    let (passed, out) = test_with_fuel(root, 1_000_000);
    assert!(out.len() < (64 << 10) + 1_000, "{} bytes", out.len());
    let tail: Vec<&str> = out.lines().rev().take(3).collect();
    assert!(
        tail[2].starts_with("[output truncated: ")
            && tail[2].ends_with(" more lines past 65536 bytes]"),
        "{tail:?}"
    );
    assert_eq!(
        tail[1],
        "  Panicked: ran out of steps (the top-level code may take 1000000)"
    );
    assert_eq!(tail[0], "Tests passed: 0 of 1 (1 not run)");
    assert!(!passed);
}
