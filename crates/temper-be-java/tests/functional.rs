//! The Java backend on Kotlin Temper's functional tests that tmpl's
//! translation covers so far, in `temper-funtests`'s
//! `cases/`, and on the shared programs
//! (`crates/temper-be-testkit/programs/`), which cover operators,
//! jumps, module state, several modules, imports, tests, classes, and
//! nullables beyond those tests; with the class tests
//! (`temper_be_testkit::CLASSES`), those of nullables, `orelse`, and
//! `bubble()` (`temper_be_testkit::NULLABLES`), those of generics
//! (`temper_be_testkit::GENERICS`), function values
//! (`temper_be_testkit::FUNCTIONS`), parameters' defaults
//! (`temper_be_testkit::DEFAULTS`), core's other types and members
//! (`temper_be_testkit::CORE_TYPES`), and a library's own connected
//! functions and classes, with host code in its own `.java` files
//! (`temper_be_testkit::CONNECTED`), each as is and under
//! `--no-connected`, and divisions that can't fail and maps
//! (`temper_be_testkit::DIVISIONS`), labeled loops' jumps and
//! classes declared in functions (`temper_be_testkit::LOOPS_AND_CLASSES`),
//! generators, `async`, and `await`, as state machines
//! (`temper_be_testkit::ASYNC`), and tests run as tests with std (`temper_be_testkit::TESTS`);
//! and on this crate's own programs, in `tests/programs/` ([`OWN`]).
//!
//! - `goldens`: each program's generated package, laid out as Kotlin's,
//!   with its root `NAMEGlobal.java` matching the golden in
//!   `tests/goldens/`, named for the test's path (`algos-fibonacci.java`),
//!   and each other generated Java file, if any, its own, named for the
//!   path and the file's place (`modules.helpers.HelpersGlobal.java`,
//!   `testing.TestingTest.java`, `classes.Rect.java`; copied host code
//!   too, as `functions-connected.WorkConnected.java`). To accept new or
//!   changed output,
//!   run with `UPDATE_SNAPSHOTS=1` and review the diff.
//! - `runs`: without Maven, `javac` (or `JAVAC`) compiles
//!   `temper-core` (`crates/temper-be-java/runtime/temper-core`) once, for Java 8
//!   as its `pom.xml` says, into `CARGO_TARGET_TMPDIR`, reused until its
//!   sources or the JDK change; then every generated package, a
//!   harness that runs `module-state` from 8 threads, and host code
//!   (`tests/host/`) using `async-turns`, `java-statics`, and `module-state`, in one more `javac`,
//!   for Java 17, with every lint as an error ([`LINTS`]), or one per
//!   batch where two libraries share a name; then `java` (or
//!   `JAVA`) runs each program's main class, which logs what the test
//!   expects of Kotlin's `java` backend. Libraries that import others
//!   compile with them, in the same `javac`. A test that runs as tests
//!   (`TESTS`, and the shared programs of `AS_TESTS`) compiles with std
//!   and JUnit 5.9.2's jars from Maven's cache, as strictly, its main
//!   sources and then its test sources against them, as Maven does, so
//!   the library builds without what only tests reach, and runs through
//!   JUnit's launcher
//!   ([`tools::RUN_TESTS`]), its failures compared with its
//!   `expectedFailures`. Skipped, with a message, without
//!   `javac` or `java`; with `TEMPER_REQUIRE_CHECKERS` set, as in CI,
//!   either missing fails it instead. Each javac, the runtime's too,
//!   also runs NullAway ([`tools::nullaway_options`]) where its jars are
//!   in Maven's cache and javac is 21.0.8 or later
//!   ([`tools::nullaway`]); without them, it's skipped, saying so, or
//!   fails under `TEMPER_REQUIRE_CHECKERS`. `TEMPER_JAVA_NULL_CHECKS=0`,
//!   or empty, turns it off.

use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::{env, fs};
use temper_be_java::{JAVA, OutFile, tools, translate};
use temper_be_testkit::{self as kit, Case, Goldens};

/// javac's options for generated code: Java 17, as Kotlin's `pom.xml`
/// has it, UTF-8, every lint (`-Xlint:all`) and every Javadoc check but
/// for missing comments (`-Xdoclint:all,-missing`, as Kotlin's `pom.xml`
/// leaves them out of `javadoc`'s), all as errors. No lint is allowed.
const LINTS: &[&str] = &[
    "--release",
    "17",
    "-encoding",
    "UTF-8",
    "-Xlint:all",
    "-Xdoclint:all,-missing",
    "-Werror",
];

/// javac's options for the runtime: Java 8, as its `pom.xml` has it,
/// without lints, since it isn't generated here, and without the warning
/// that Java 8 is obsolete.
const RUNTIME_OPTIONS: &[&str] = &[
    "--release",
    "8",
    "-encoding",
    "UTF-8",
    "-nowarn",
    "-Xlint:-options",
];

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
        &kit::CORE_CHECKS[..],
        &kit::ERRORS[..],
        &kit::TYPE_VALUES[..],
        &kit::ASYNC[..],
        &kit::TESTS[..],
        &kit::WITH_STD[..],
        &kit::NET[..],
    ]
    .concat();
    let mut cases = kit::cases_with("java", &kit::PROGRAMS, &tests);
    let programs = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/programs");
    for name in OWN {
        // By its path, so it may import a module beside it, as
        // `java-classes` imports `Fns`.
        let path = programs.join(format!("{name}.temper.md"));
        let text = fs::read_to_string(&path).unwrap();
        let expected = log_block(&text);
        cases.push(Case::inline(name, &path.to_string_lossy(), text, expected));
    }
    cases
}

/// This crate's own programs, in `tests/programs/`: Temper, with what
/// each logs in a log block.
const OWN: &[&str] = &[
    "java-classes",
    "java-nullables",
    "java-generics",
    "java-statics",
    "java-long-literals",
    "java-split",
];

/// The lines of a program's log block.
fn log_block(text: &str) -> Vec<String> {
    (text.lines())
        .skip_while(|l| *l != "```log")
        .skip(1)
        .take_while(|l| *l != "```")
        .map(str::to_string)
        .collect()
}

/// A case's generated files; `kit::split_shape`'s at [`low_limits`], so
/// `runs` runs split code on every push.
fn generate(case: &Case) -> Vec<OutFile> {
    let program = kit::program_for(case, &JAVA.rules);
    let files = match case.key == kit::split_shape().key {
        true => translate(&program, &low_limits()),
        false => translate(&program, &JAVA),
    };
    files.unwrap_or_else(|e| panic!("{}: {e}", case.key))
}

/// Java with limits low enough that small literals and static
/// initializers split (`temper_be_java::split`).
fn low_limits() -> temper_be_java::Variant {
    temper_be_java::Variant {
        name: JAVA.name,
        profile: JAVA.profile.clone(),
        rules: temper_be_java::names::RULES,
        java_release: JAVA.java_release,
        limits: temper_be_java::split::Limits {
            method: 40,
            constants: 1_000_000,
            list: 10,
            part: 30,
            string: 16,
        },
    }
}

/// `java-split`'s module class at [`low_limits`], where each of its
/// literals and its static initializer split, matching its golden,
/// `java-split.split.java`; with the JVM's own limits it's as written
/// (`goldens`). `runs` runs `kit::split_shape` at these limits.
#[test]
fn split_shape() {
    kit::with_stack(|| {
        let variant = low_limits();
        let case = cases().into_iter().find(|c| c.key == "java-split").unwrap();
        let files = translate(&kit::program_for(&case, &variant.rules), &variant).unwrap();
        let global = (files.iter())
            .find(|f| f.path.ends_with("JavaSplitGlobal.java"))
            .unwrap();
        let mut goldens = Goldens::new(env!("CARGO_MANIFEST_DIR"));
        goldens.check("java-split.split.java", &global.text);
        goldens.finish();
    });
}

/// A library's package and class names' start, as Kotlin makes them.
fn names(library: &str) -> (String, String) {
    let package = library.replace('-', "_");
    let class: String = package
        .split('_')
        .map(|w| {
            let mut c = w.chars();
            c.next()
                .map(|f| f.to_uppercase().chain(c).collect::<String>())
                .unwrap_or_default()
        })
        .collect();
    (package, class)
}

#[test]
fn goldens() {
    kit::with_stack(|| {
        let mut goldens = Goldens::new(env!("CARGO_MANIFEST_DIR"));
        for case in cases() {
            let files = generate(&case);
            let library = &case.library;
            let (package, class) = names(library);
            let dir = format!("{library}/src/main/java/{package}");
            let paths: Vec<&str> = files.iter().map(|f| f.path.as_str()).collect();
            let global = format!("{dir}/{class}Global.java");
            let main = format!("{dir}/{class}Main.java");
            assert_eq!(paths[0], format!("{library}/pom.xml"), "{}", case.key);
            let at = |path: &str| paths.iter().position(|p| *p == path);
            let (Some(g), Some(m)) = (at(&global), at(&main)) else {
                panic!("{}: no {global} or {main} in {paths:?}", case.key);
            };
            let pom = &files[0].text;
            for part in [
                format!("<groupId>{package}</groupId>\n  <artifactId>{library}</artifactId>"),
                format!(
                    "<artifactId>temper-core</artifactId>\n      <version>{}</version>",
                    temper_tmpl::version::current()
                ),
                "<release>17</release>".into(),
                format!("<mainClass>{package}.{class}Main</mainClass>"),
            ] {
                assert!(pom.contains(&part), "{}: {part} in {pom}", case.key);
            }
            assert!(
                files[m]
                    .text
                    .contains(&format!("Class.forName(\"{package}.{class}Global\");\n")),
                "{}",
                files[m].text
            );
            goldens.check(&format!("{}.java", case.key), &files[g].text);
            // A single module's entry point is as above; others' files
            // have goldens of their own.
            if files.len() > 3 {
                for (i, file) in files.iter().enumerate().skip(1) {
                    if i == g {
                        continue;
                    }
                    let rest = &file.path[library.len() + 1..];
                    let rest = (rest.strip_prefix("src/main/java/"))
                        .or_else(|| rest.strip_prefix("src/test/java/"))
                        .unwrap_or(rest);
                    let rest = rest.strip_prefix(&format!("{package}/")).unwrap_or(rest);
                    goldens.check(
                        &format!("{}.{}", case.key, rest.replace('/', ".")),
                        &file.text,
                    );
                }
                goldens.check(&format!("{}.pom.xml", case.key), &files[0].text);
            }
        }
        goldens.finish();
    });
}

fn runtime() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("runtime/temper-core/src/main/java")
}

fn javac(
    javac: &str,
    options: &[&str],
    classpath: Option<&Path>,
    out: &Path,
    files: &[PathBuf],
) -> Output {
    let mut command = Command::new(javac);
    // javac writes `javac.DATE.args` to its working directory when it
    // fails internally (as when out of memory); keep those out of the
    // crate.
    command.current_dir(env!("CARGO_TARGET_TMPDIR"));
    command.arg(tools::ARGFILE_ENCODING);
    command.args(options).arg("-d").arg(out);
    if let Some(cp) = classpath {
        command.arg("-cp").arg(cp);
    }
    // NullAway too, as `temper test -b java` runs it with
    // `TEMPER_JAVA_NULL_CHECKS=1`.
    if let Some(jars) = nullaway() {
        let cp = classpath.map_or(Default::default(), |cp| cp.as_os_str());
        let options = tools::nullaway_options(jars, cp, files);
        command.args(options.unwrap_or_else(|e| panic!("{e}")));
    }
    // The files in an argument file beside `out`, as `temper test -b
    // java` names them, since a command line naming them all can be
    // more than Windows takes.
    let list = out.with_extension("args");
    let sources =
        tools::argfile(&list, files).unwrap_or_else(|e| panic!("{}: {e}", list.display()));
    command
        .arg(sources)
        .output()
        .unwrap_or_else(|e| panic!("javac, {} files in {}: {e}", files.len(), list.display()))
}

/// NullAway's jars where it runs ([`tools::nullaway`]); else none,
/// saying why where it can't, once, which fails the test with
/// `TEMPER_REQUIRE_CHECKERS` set ([`kit::missing`]).
fn nullaway() -> Option<&'static [PathBuf]> {
    static SAID: std::sync::Once = std::sync::Once::new();
    match tools::nullaway() {
        tools::NullAway::On(jars) => Some(jars),
        tools::NullAway::Off => None,
        tools::NullAway::Unavailable(why) => {
            match kit::required() {
                true => kit::missing(why),
                false => SAID.call_once(|| kit::missing(why)),
            }
            None
        }
    }
}

/// The runtime's classes, compiled once and kept under
/// `CARGO_TARGET_TMPDIR` until its sources, the JDK, or NullAway's jars
/// change.
fn runtime_classes(javac_tool: &str, version: &str) -> PathBuf {
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("be-java-runtime");
    let classes = root.join("classes");
    let mut sources = Vec::new();
    kit::files_with(&runtime(), "java", &mut sources);
    kit::cached(
        &root,
        (version, RUNTIME_OPTIONS, nullaway()),
        &sources,
        &classes,
        || {
            fs::create_dir_all(&classes).unwrap();
            let build = javac(javac_tool, RUNTIME_OPTIONS, None, &classes, &sources);
            assert!(
                build.status.success(),
                "javac, the runtime:\n{}",
                String::from_utf8_lossy(&build.stderr)
            );
        },
    );
    classes
}

/// The harness that runs `module-state` from several threads.
const THREADS: &str = "package threads;

import module_state.ModuleStateGlobal;
import temper.core.Core;

public final class ModuleStateThreads {
    private ModuleStateThreads() {}

    public static void main(String[] args) throws InterruptedException {
        Core.initSimpleLogging();
        Thread[] threads = new Thread[8];
        for (int i = 0; i < threads.length; i++) {
            threads[i] = new Thread(() -> {
                for (int j = 0; j < 1000; j++) {
                    ModuleStateGlobal.tick();
                    ModuleStateGlobal.report();
                }
            });
            threads[i].start();
        }
        for (Thread thread : threads) {
            thread.join();
        }
        System.out.println(\"ticks \" + ModuleStateGlobal.ticks);
    }
}
";

/// Walks of lists host code passes in: an `ArrayList`, which is
/// `RandomAccess`, as every list Temper makes is, walks by index while
/// it's shorter than the index, so a callback sees its changes; a
/// `LinkedList` walks with its own iterator, so its own rules hold, and
/// a change throws its `ConcurrentModificationException`.
const FOREIGN_WALKS: &str = "import java.util.*;
import temper.core.Core;

public final class ForeignWalks {
    private ForeignWalks() {}

    public static void main(String[] args) {
        List<String> array = new ArrayList<>(Arrays.asList(\"a\", \"b\"));
        List<String> mapped = Core.listMapObjToObj(array, s -> {
            if (array.size() < 4) { array.add(\"c\"); }
            return s;
        });
        System.out.println(\"array \" + String.join(\",\", mapped));
        List<Integer> numbers = new ArrayList<>(Arrays.asList(1, 2, 3, 4));
        int sum = Core.listedReduceIntToInt(Core.listFrom(numbers, 1), 0, (n, x) -> {
            numbers.remove(numbers.size() - 1);
            return n * 10 + x;
        });
        System.out.println(\"from index \" + sum);
        List<String> linked = new LinkedList<>(Arrays.asList(\"x\", \"y\"));
        System.out.println(\"linked \" + String.join(\",\", Core.listMapObjToObj(linked, s -> s)));
        try {
            Core.listMapObjToObj(linked, s -> { linked.add(\"z\"); return s; });
            System.out.println(\"linked changed\");
        } catch (ConcurrentModificationException e) {
            System.out.println(\"linked ConcurrentModificationException\");
        }
    }
}
";

#[test]
fn foreign_list_walks() {
    let (Some((javac_tool, version)), Some((java, _))) = (
        kit::tool_with("JAVAC", "javac", "--version"),
        kit::tool_with("JAVA", "java", "--version"),
    ) else {
        kit::missing("no javac or java (on PATH, or named by JAVAC and JAVA)");
        return;
    };
    let runtime = runtime_classes(&javac_tool, &version);
    let out = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("be-java-foreign-walks");
    let _ = fs::remove_dir_all(&out);
    fs::create_dir_all(&out).unwrap();
    let source = out.join("ForeignWalks.java");
    fs::write(&source, FOREIGN_WALKS).unwrap();
    let build = javac(&javac_tool, LINTS, Some(&runtime), &out, &[source]);
    assert!(
        build.status.success(),
        "javac:\n{}",
        String::from_utf8_lossy(&build.stderr)
    );
    let classpath = env::join_paths([&out, &runtime]).unwrap();
    let run = Command::new(java)
        .args(["-XX:TieredStopAtLevel=1", "-XX:+UseSerialGC", "-cp"])
        .arg(&classpath)
        .arg("ForeignWalks")
        .output()
        .unwrap();
    assert_eq!(
        String::from_utf8_lossy(&run.stdout),
        "array a,b,c,c\nfrom index 23\nlinked x,y\nlinked ConcurrentModificationException\n",
        "{}",
        String::from_utf8_lossy(&run.stderr)
    );
}

/// A run as tests, as Kotlin's `RunJava`: std's package and the
/// library's main sources compiled with JUnit, then the library's test
/// sources against them, as Maven compiles them, its tests run
/// through JUnit's launcher ([`tools::RUN_TESTS`], as `temper test -b
/// java` runs them), and their failures compared
/// with its `expectedFailures`.
fn run_tests(
    failures: &mut Vec<String>,
    case: &Case,
    out: &Path,
    javac_tool: &str,
    java: &str,
    runtime: &Path,
) {
    let Ok(jars) = tools::junit_jars() else {
        kit::missing("JUnit 5.9.2's jars in ~/.m2 (as Kotlin's pom.xml names them)");
        return;
    };
    let root = out.join("tests").join(&case.key);
    // Main sources, std's and the library's, apart from the library's test
    // sources, which compile against them, as Maven compiles them: so the
    // library builds without what only its tests reach.
    let (mut main, mut tested) = (Vec::new(), Vec::new());
    let std = translate(&kit::std_program(), &JAVA).unwrap_or_else(|e| panic!("std: {e}"));
    let library = generate(case);
    for (file, own) in (std.iter().map(|f| (f, false))).chain(library.iter().map(|f| (f, true))) {
        let path = root.join(&file.path);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, &file.text).unwrap();
        match (
            file.path.ends_with(".java"),
            file.path.contains("/src/test/"),
        ) {
            (true, false) => main.push(path),
            (true, true) if own => tested.push(path),
            _ => {}
        }
    }
    let runner = root.join("temper/RunTests.java");
    fs::create_dir_all(runner.parent().unwrap()).unwrap();
    fs::write(&runner, tools::RUN_TESTS).unwrap();
    main.push(runner);
    let (classes, test_classes) = (root.join("classes"), root.join("test-classes"));
    let compile = |out: &Path, cp: &[PathBuf], sources: &[PathBuf]| {
        let classpath = env::join_paths(cp.iter().chain(&jars)).unwrap();
        javac(javac_tool, LINTS, Some(Path::new(&classpath)), out, sources)
    };
    let steps = [
        ("main", &classes, vec![runtime.to_path_buf()], &main),
        (
            "tests",
            &test_classes,
            vec![classes.clone(), runtime.to_path_buf()],
            &tested,
        ),
    ];
    for (what, out, cp, sources) in steps {
        let build = compile(out, &cp, sources);
        if !build.status.success() {
            failures.push(format!(
                "{}: javac {}, {what}:\n{}",
                case.key,
                LINTS.join(" "),
                String::from_utf8_lossy(&build.stderr)
            ));
            return;
        }
    }
    let classpath = env::join_paths(
        [test_classes.clone(), classes, runtime.to_path_buf()]
            .iter()
            .chain(&jars),
    )
    .unwrap();
    let run = Command::new(java)
        .current_dir(env!("CARGO_TARGET_TMPDIR"))
        .args(["-XX:TieredStopAtLevel=1", "-XX:+UseSerialGC", "-cp"])
        .arg(&classpath)
        .arg("temper.RunTests")
        .arg(&test_classes)
        .output()
        .unwrap();
    let results = tools::results(&String::from_utf8_lossy(&run.stdout));
    let actual = (!results.is_empty()).then(|| {
        (results.into_iter())
            .filter_map(|(name, cause)| {
                Some(kit::TestFailure {
                    name,
                    cause: cause?,
                })
            })
            .collect()
    });
    kit::check_tests(failures, case, actual, &run, kit::test_name_words);
}

#[test]
fn runs() {
    let (Some((javac_tool, version)), Some((java, _))) = (
        kit::tool_with("JAVAC", "javac", "--version"),
        kit::tool_with("JAVA", "java", "--version"),
    ) else {
        kit::missing("no javac or java (on PATH, or named by JAVAC and JAVA)");
        return;
    };
    kit::with_stack(move || {
        let runtime = runtime_classes(&javac_tool, &version);
        let out = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("be-java");
        let _ = fs::remove_dir_all(&out);
        let cases = kit::with_split_programs(cases());
        // Libraries of one name (`types/int/basics` and
        // `types/float/basics`) share a package, so each batch of
        // sources has each name once, with its own `javac`.
        let mut batches: Vec<(Vec<String>, Vec<PathBuf>)> = Vec::new();
        let mut mains = Vec::new();
        let mut interop = None;
        let mut statics = None;
        let mut copies = None;
        // std's main sources, for each batch with a case that imports
        // std's modules.
        let mut std_sources = Vec::new();
        for file in translate(&kit::std_program(), &JAVA).unwrap_or_else(|e| panic!("std: {e}")) {
            let path = out.join("src/std").join(&file.path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, &file.text).unwrap();
            if file.path.ends_with(".java") && !file.path.contains("/src/test/") {
                std_sources.push(path);
            }
        }
        for case in cases.iter().filter(|c| c.tests.is_none()) {
            let at = (batches.iter())
                .position(|(libs, _)| !libs.contains(&case.library))
                .unwrap_or_else(|| {
                    batches.push((Vec::new(), Vec::new()));
                    batches.len() - 1
                });
            batches[at].0.push(case.library.clone());
            if case.needs_std() && !batches[at].1.contains(&std_sources[0]) {
                batches[at].1.extend(std_sources.iter().cloned());
            }
            let root = out.join("src").join(&case.key);
            for file in generate(case) {
                let path = root.join(&file.path);
                fs::create_dir_all(path.parent().unwrap()).unwrap();
                fs::write(&path, &file.text).unwrap();
                if file.path.ends_with(".java") && !file.path.contains("/src/test/") {
                    batches[at].1.push(path);
                }
            }
            let (package, class) = names(&case.library);
            mains.push((case, at, format!("{package}.{class}Main")));
            // Host code that uses `async-turns`, compiled beside it.
            if case.key == "async-turns" {
                let host = out.join("src/interop/Interop.java");
                fs::create_dir_all(host.parent().unwrap()).unwrap();
                let source =
                    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/host/Interop.java");
                fs::copy(source, &host).unwrap();
                batches[at].1.push(host);
                interop = Some((case, at));
            }
            // Host code that uses `java-statics`' statics from outside,
            // and `module-state`'s, in the first batch with it.
            if case.key == "java-statics" {
                assert_eq!(at, 0, "java-statics must share module-state's batch");
                let host = out.join("src/statics/Statics.java");
                fs::create_dir_all(host.parent().unwrap()).unwrap();
                let source =
                    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/host/Statics.java");
                fs::copy(source, &host).unwrap();
                batches[at].1.push(host);
                statics = Some((case, at));
            }
            // Host code that copies `modules`' `@data` classes.
            if case.key == "modules" {
                let host = out.join("src/copies/Copies.java");
                fs::create_dir_all(host.parent().unwrap()).unwrap();
                let source =
                    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/host/Copies.java");
                fs::copy(source, &host).unwrap();
                batches[at].1.push(host);
                copies = Some(at);
            }
        }
        let threads = out.join("src/threads/ModuleStateThreads.java");
        fs::create_dir_all(threads.parent().unwrap()).unwrap();
        fs::write(&threads, THREADS).unwrap();
        batches[0].1.push(threads);
        let mut classpaths = Vec::new();
        for (i, (_, sources)) in batches.iter().enumerate() {
            let classes = out.join(format!("classes{i}"));
            let build = javac(&javac_tool, LINTS, Some(&runtime), &classes, sources);
            assert!(
                build.status.success(),
                "javac {}:\n{}",
                LINTS.join(" "),
                String::from_utf8_lossy(&build.stderr)
            );
            classpaths.push(env::join_paths([&classes, &runtime]).unwrap());
        }
        let mut failures = Vec::new();
        let java_run = |at: usize, main: &str| {
            // The JVM's crash logs (`hs_err_pid*.log`) go to its working
            // directory too.
            Command::new(&java)
                .current_dir(env!("CARGO_TARGET_TMPDIR"))
                .args(["-XX:TieredStopAtLevel=1", "-XX:+UseSerialGC", "-cp"])
                .arg(&classpaths[at])
                .arg(main)
                .output()
                .unwrap()
        };
        for (case, at, main) in &mains {
            kit::check_case(&mut failures, "java", &case.key, &java_run(*at, main), case);
        }
        let mut run = |name: &str, at: usize, main: &str, expected: &[String]| {
            let out = java_run(at, main);
            kit::check_log(&mut failures, name, &out, expected);
        };
        // `tests/host/Interop.java`, host code that uses `async-turns` the
        // standard way: it joins generated promises, also after
        // `thenApply`, blocks on one inside a turn, which fails clearly,
        // loops over a generated generator with for-each, passing a value
        // of the library's fun interface, passes a JDK `Predicate`, the
        // JDK's other shapes (a nullable `Predicate<Integer>`, null too, a
        // `Comparator`, a generic `Function`), calls a role Temper made,
        // shows that `orelse` catches a host callback's exception, and a
        // failed step leaves a generator done.
        if let Some((case, at)) = interop {
            let expected: Vec<String> = (case.expected.iter().cloned())
                .chain(
                    [
                        "join 2",
                        "thenApply 5",
                        "in a turn: true",
                        "for-each [0, 1, 2]",
                        "passing [2, 3] [2]",
                        "shapes [1, 3] [1, 2, 3] [3, 2, 1] [#1, #2] true false",
                        "guarded 6 -1",
                        "failed step",
                        "then done true",
                        "fibonacci 0,1,1,2,3,5,8,13",
                        "collatz 7,22,11,34,17,52,26,13,40,20,10,5,16,8,4,2,1",
                    ]
                    .map(String::from),
                )
                .collect();
            run("host interop", at, "interop.Interop", &expected);
        }
        // `tests/host/Statics.java`: loading `module-state`'s `Palette`
        // first, then `Policy`, runs each module's init, whose logs come
        // first; their statics read right through getters, and none is a
        // field it reaches.
        if let Some((case, at)) = statics {
            let state = cases.iter().find(|c| c.library == "module-state").unwrap();
            let expected: Vec<String> = (state.expected.iter().cloned())
                .chain(case.expected.iter().cloned())
                .chain(
                    [
                        "palette p-warm p-warm",
                        "standard a b",
                        "default [a b]",
                        "textOnly []",
                        "strict false",
                        "literals 3 policy true",
                        "public static fields []",
                    ]
                    .map(String::from),
                )
                .collect();
            run("host statics", at, "statics.Statics", &expected);
        }
        // `tests/host/Copies.java`: `Builder.from(old)` copies `modules`'
        // `@data` classes with some properties changed, or as they are,
        // leaving the originals: nullable, defaulted, and generic ones.
        if let Some(at) = copies {
            let expected = [
                "from 1 5 2 12".to_string(),
                "tag null 3 null 5 f 1 3".to_string(),
                "both null c".to_string(),
            ];
            run("host copies", at, "copies.Copies", &expected);
        }
        // Init logs as `module-state` does, then the threads tick.
        run(
            "module-state-threads",
            0,
            "threads.ModuleStateThreads",
            &kit::threads_expected(&cases),
        );
        for case in cases.iter().filter(|c| c.tests.is_some()) {
            run_tests(&mut failures, case, &out, &javac_tool, &java, &runtime);
        }
        kit::assert_none(&failures);
    });
}

/// Where NullAway runs, javac fails on a null where the type isn't the
/// runtime's `@Nullable`, and takes it where it is; on a field left
/// unset, unless it's `@LateInit`; and on a nullable type argument,
/// in JSpecify mode, unless the type parameter's bound is nullable, as
/// the translator writes them. `Core.cast` and `Core.castToNonNull`
/// take a maybe-null value, and the latter's result is non-null, even
/// for a nullable type argument. A check that NullAway runs, in
/// JSpecify mode, and reads the runtime's annotations, from its
/// classes as a library's javac reads them.
#[test]
fn nullaway_reads_our_annotations() {
    let (Some((javac_tool, version)), Some(_)) =
        (kit::tool_with("JAVAC", "javac", "--version"), nullaway())
    else {
        return;
    };
    let runtime = runtime_classes(&javac_tool, &version);
    let root = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("be-java-nullaway");
    let compile = |members: &str| {
        let source = root.join("src/checked/Checked.java");
        fs::create_dir_all(source.parent().unwrap()).unwrap();
        let text = format!(
            "package checked;\n\nimport temper.core.Core;\nimport temper.core.LateInit;\n\
             import temper.core.Nullable;\n\npublic final class Checked {{\n{members}\n}}\n"
        );
        fs::write(&source, text).unwrap();
        let classes = root.join("classes");
        let built = javac(&javac_tool, LINTS, Some(&runtime), &classes, &[source]);
        let stderr = String::from_utf8_lossy(&built.stderr).into_owned();
        (built.status.success(), stderr)
    };
    let slot = "    static final class Slot<T> {}\n";
    let nullable_slot = "    static final class Slot<T extends @Nullable Object> {}\n";
    for (members, ok) in [
        ("    public String name = null;", false),
        ("    public @Nullable String name = null;", true),
        ("    public String name;", false),
        ("    @LateInit public String name;", true),
        (
            &format!("{slot}    public @Nullable Slot<@Nullable String> slot;"),
            false,
        ),
        (
            &format!("{nullable_slot}    public @Nullable Slot<@Nullable String> slot;"),
            true,
        ),
        // A maybe-null value in; out, non-null from `castToNonNull`,
        // even where `T` is nullable, and maybe null from `cast`.
        (
            "    static int f(@Nullable Object o) {\n        \
             return Core.<@Nullable String>castToNonNull(String.class, o).length();\n    }",
            true,
        ),
        (
            "    static @Nullable String f(@Nullable Object o) {\n        \
             return Core.<@Nullable String>cast(String.class, o);\n    }",
            true,
        ),
        (
            "    static int f(@Nullable Object o) {\n        \
             return Core.<@Nullable String>cast(String.class, o).length();\n    }",
            false,
        ),
    ] {
        let (built, stderr) = compile(members);
        assert_eq!(built, ok, "{members}\n{stderr}");
        assert!(ok || stderr.contains("[NullAway]"), "{members}\n{stderr}");
    }
}

/// What only the `reach` program's tests reach is only under
/// `src/test/java`, and what nothing reaches nowhere, as tmpl's
/// `reach::partition` splits the program; `runs` builds the library
/// without its tests, and runs its test, which passes only if they're
/// set.
#[test]
fn test_parts_apart() {
    kit::with_stack(|| {
        let case = (cases().into_iter()).find(|c| c.key == "reach").unwrap();
        let files = generate(&case);
        let lines = (files.iter().filter(|f| f.path.ends_with(".java"))).flat_map(|f| {
            let tests = f.path.contains("/src/test/");
            (f.text.lines()).map(move |line| (f.path.as_str(), tests, line))
        });
        kit::check_test_parts_apart(lines, &kit::REACH_TESTS_ONLY, &kit::REACH_UNREACHED);
    });
}

/// Every generated Java file is in one of its library's modules'
/// packages, its main or test sources', beside the module's class
/// (`NAMEGlobal`): the functional interfaces a module synthesizes are
/// members of its holder class there, never public interfaces of a
/// package of their own. The holder, `Fns` or past a name taken, as
/// `java-classes`' class `Fns` and `java-statics`' module `Fns` take it, is
/// package-private, `final class Fns_ {`, and no public or protected
/// declaration names it, so nothing of it goes outside its package. It's
/// in the test sources where only tests use it (`testing`), else in the
/// main sources, with what only tests use too (`reach`). `goldens` has
/// the holder's shape, and `runs` compiles the `modules` program, whose
/// local functions are given to another module's function.
#[test]
fn synthesized_interfaces_stay_home() {
    kit::with_stack(|| {
        let mut holders = 0;
        let mut renamed = 0;
        for case in cases() {
            let files = generate(&case);
            let package_of = |path: &str| {
                let (_, rest) = path
                    .split_once("/src/main/java/")
                    .or_else(|| path.split_once("/src/test/java/"))?;
                Some(rest.rsplit_once('/').map_or("", |(dir, _)| dir).to_string())
            };
            let modules: Vec<String> = (files.iter())
                .filter(|f| f.path.ends_with("Global.java"))
                .filter_map(|f| package_of(&f.path))
                .collect();
            // Each holder's package, name, file, and whether it's a test
            // source's.
            let mut found = Vec::new();
            for file in files.iter().filter(|f| f.path.ends_with(".java")) {
                let Some(package) = package_of(&file.path) else {
                    continue;
                };
                assert!(
                    modules.contains(&package),
                    "{}: {} isn't in a module's package ({modules:?})",
                    case.key,
                    file.path
                );
                let stem = (file.path.rsplit('/').next())
                    .and_then(|n| n.strip_suffix(".java"))
                    .unwrap_or_default();
                if stem.trim_end_matches('_') == "Fns" && file.text.contains("\n    interface ") {
                    let declared = format!("\nfinal class {stem} {{\n");
                    assert!(file.text.contains(&declared), "{}: {}", case.key, file.path);
                    assert!(
                        !file.text.contains("public "),
                        "{}: {}",
                        case.key,
                        file.path
                    );
                    assert!(
                        !file.text.contains("protected "),
                        "{}: {}",
                        case.key,
                        file.path
                    );
                    let tests = file.path.contains("/src/test/java/");
                    found.push((package, stem.to_string(), file, tests));
                }
            }
            for (package, name, _, _) in &found {
                let in_package = (files.iter()).filter(|f| {
                    f.path.ends_with(".java") && package_of(&f.path).as_ref() == Some(package)
                });
                for file in in_package {
                    for line in file.text.lines() {
                        let declared = line.trim_start();
                        let public =
                            declared.starts_with("public ") || declared.starts_with("protected ");
                        assert!(
                            !public || !kit::mentions(line, name),
                            "{}: {} names {name} publicly: {line}",
                            case.key,
                            file.path
                        );
                    }
                }
            }
            let main = found.iter().filter(|h| !h.3).count();
            let tests = found.iter().filter(|h| h.3).count();
            match case.key.as_str() {
                "testing" => assert!(main == 0 && tests == 1, "testing: {main} {tests}"),
                "reach" => {
                    assert!(main == 1 && tests == 0, "reach: {main} {tests}");
                    let (_, _, file, _) = &found[0];
                    assert!(
                        file.text.contains("interface ObjIntObjPredicate"),
                        "{}",
                        file.text
                    );
                }
                // Its module `Fns`'s package takes the name.
                "java-statics" => assert!(
                    found.len() == 1 && found[0].1 == "Fns_",
                    "java-statics: {:?}",
                    found.iter().map(|h| &h.1).collect::<Vec<_>>()
                ),
                _ => {}
            }
            holders += found.len();
            renamed += found.iter().filter(|h| h.1 != "Fns").count();
        }
        assert!(
            holders > 0 && renamed > 0,
            "{holders} holders, {renamed} renamed"
        );
    });
}

/// Host code that's needed but missing is `NotYet`, naming the file,
/// where Kotlin's fails in `javac`: a connected function's module class
/// and a connected class's own file.
#[test]
fn missing_host_code() {
    kit::with_stack(|| {
        for (key, file) in [
            ("functions-connected", "WorkConnected.java"),
            ("types-connected", "Counter.java"),
        ] {
            let mut case = (cases().into_iter()).find(|c| c.key == key).unwrap();
            case.host_files.retain(|(path, _)| path != file);
            let error = translate(&kit::program_for(&case, &JAVA.rules), &JAVA).unwrap_err();
            assert!(error.what.contains(file), "{key}: {error}");
        }
    });
}

/// A static's getter named as a method that takes nothing is `NotYet`,
/// naming the getter, where it would be a duplicate method in `javac`:
/// a method `getLimit()` beside a static `limit`, `isStrict()` beside a
/// `Boolean` static `strict`, and an instance property's getter beside
/// a static of its name; and the same inherited from an interface,
/// where `javac` rejects a static method hiding an instance one. A
/// static and an instance property of one name the frontend rejects too
/// (`StaticAndInstanceMember`), but the build goes on past that.
#[test]
fn static_getters_named_as_methods() {
    kit::with_stack(|| {
        let class = |members: &str| format!("export class Policy {{\n  {members}\n}}");
        // Each with the errors its build may report.
        let cases = [
            (
                class("public static limit = 3;\n  public getLimit(): Int { 4 }"),
                "getLimit()",
                &[][..],
            ),
            (
                class("public static strict = true;\n  public isStrict(): Boolean { false }"),
                "isStrict()",
                &[],
            ),
            (
                class("public static standard = 1;\n  public get standard(): Int { 2 }"),
                "getStandard()",
                &["StaticAndInstanceMember"],
            ),
            (
                "export interface Limited {\n  public getLimit(): Int { 1 }\n}\n\
                 export class Policy extends Limited {\n  public static limit = 3;\n}"
                    .to_string(),
                "getLimit()",
                &[],
            ),
            (
                "export interface Sized {\n  public get size(): Int { 1 }\n}\n\
                 export interface Measured extends Sized {}\n\
                 export class Policy extends Measured {\n  public static size = 3;\n}"
                    .to_string(),
                "getSize()",
                &["StaticAndInstanceMember"],
            ),
        ];
        for (text, getter, errors) in cases {
            let text = format!("    {}\n", text.replace('\n', "\n    "));
            let case = Case {
                allowed_errors: errors.iter().map(|e| e.to_string()).collect(),
                ..Case::inline("clash", "clash.temper.md", text, Vec::new())
            };
            let program = kit::program_for(&case, &JAVA.rules);
            let said = match translate(&program, &JAVA) {
                Ok(_) => "translated".to_string(),
                Err(e) => e.to_string(),
            };
            assert!(
                said.contains(&format!(
                    "a static getter, {getter}, that a method's name takes"
                )),
                "{getter}: {said}"
            );
        }
    });
}

/// Translating a template's chain of `String.cat`s takes work linear in
/// its parts, counted, not timed: passes that looked over each operand's
/// whole subtree at every level of the chain made it quadratic.
#[test]
fn template_work_is_linear() {
    kit::with_stack(|| {
        let growth = kit::template_work_growth(
            |case| kit::program_for(case, &JAVA.rules),
            |program| drop(translate(program, &JAVA).unwrap()),
        );
        assert!(growth < 3.0, "work grew {growth:.2} times per doubling");
    });
}

/// The huge program (`kit::huge`) under the JVM's limits: its big list
/// in nested classes' parts, its long string in pieces, and its static
/// initializer in groups; `runs` compiles and runs it. Nightly
/// (`TEMPER_HUGE`); `split_shape` checks the shape on every push.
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
            "Core.<String>listOfParts(Part",
            "String.join(\"\", ",
            "Init1.run();",
        ] {
            assert!(text.contains(part), "{part}");
        }
    });
}
