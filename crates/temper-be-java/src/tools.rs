//! How Java runs built libraries' tests, for `temper test -b java`:
//! `javac` on the runtime, std, and the libraries, then on the tested
//! libraries' tests, against JUnit 5's jars in Maven's local repository,
//! as Kotlin's `pom.xml` names them, and a small runner of JUnit's
//! launcher under `java`, as this crate's own tests do; Kotlin runs
//! Maven instead, which needs its network. Each compiles at most once
//! per run, into `temper.out/java/.build` ([`build`]), each library
//! apart ([`compile_main`]), not again for each library tested, nor
//! where nothing it depends on changed since the last run; then each
//! library's tests run in a JVM of their own. `temper run -b java`
//! compiles the runtime, std, and the library with those it uses the
//! same way, quietly, and runs the library's `…Main` class under `java`,
//! as Kotlin runs it by exec. Packages that libraries' configs list are
//! found first with Maven (`mvn`, or `MVN`), which fetches them, with
//! what they need, into its local repository, and their jars join the
//! libraries' class paths ([`resolve`]), so a changed list compiles
//! them again.
//!
//! javac's warnings are hidden, as in Kotlin, unless
//! `TEMPER_STRICT_WARNINGS` is set ([`strict_warnings`]): then the
//! tests compile std, the libraries, and their tests with every lint as
//! an error, as this crate's own tests do, and the runtime, Kotlin's, on
//! its own, quietly. With `TEMPER_JAVA_NULL_CHECKS=1`
//! ([`nullaway_jars`]), each javac also runs NullAway, the runtime's
//! too, failing where it can't.

use std::path::{Path, PathBuf};
use std::process::Command;
use temper_tmpl::files::{fnv64, write_if_changed};
use temper_tmpl::tools::{
    files_with, install_once, output, program, reuse_or_clear, slashed_path, step, strict_warnings,
    tool, tool_identity, tool_output, write_stamp,
};
use temper_tmpl::{TestResults, Tested, Tools};

pub const TOOLS: Tools = Tools {
    prepare: Some(prepare),
    build_dirs: &[".build", "*/target/temper"],
    note: None,
    test,
    run,
    dirs: &[".deps"],
};

/// The shared build's directory in `temper.out/java`, a name no
/// library's directory has: `classes`, a directory of classes for each
/// of the runtime (`temper-core`), std, and each library's main sources
/// ([`compile_main`]); `runner`, the test runner's; and `test-classes`,
/// every tested library's tests.
const BUILD: &str = ".build";

/// Readies `temper.out/java`: finds the packages that configs list
/// ([`resolve`]), then compiles what tests need ([`build`]).
fn prepare(dir: &Path, all: &[Tested]) -> Result<(), String> {
    resolve(dir, all)?;
    build(dir, all)
}

/// Compiles, for `temper test`, the runtime, std, every library's main
/// sources ([`compile_main`]), and the test runner, then every tested
/// library's tests at once into `.build/test-classes` ([`BUILD`]). Each
/// is kept from run to run, and compiled again, afresh, only where a
/// source, what it's compiled against, or how changed ([`stale`]), as
/// javac doesn't tell itself. A library whose main sources don't
/// compile, or that uses one that doesn't, is left out, failing alone
/// as its tests run ([`test`]). Where the tests don't compile together
/// (one doesn't compile, or two libraries' tests clash),
/// `test-classes` is removed, and each library's tests compile alone,
/// saying what's wrong. With nothing to test, as for `temper run`, it
/// does nothing.
fn build(dir: &Path, all: &[Tested]) -> Result<(), String> {
    let root = dir.join(BUILD);
    let tested: Vec<&Tested> = all.iter().filter(|l| l.tests > 0).collect();
    if tested.is_empty() {
        return Ok(());
    }
    let jars = junit()?;
    let strict = strict_warnings();
    let source = root.join("temper/RunTests.java");
    let written = write_if_changed(&source, RUN_TESTS.as_bytes());
    written.map_err(|e| format!("{}: {e}", slashed_path(&source)))?;
    let classpath = std::env::join_paths(&jars).map_err(|e| e.to_string())?;
    let runner = root.join("runner");
    let runner_key = compile_key(&classpath, std::slice::from_ref(&source), strict, &[]);
    if stale(&runner, &runner_key) {
        javac(&runner, &classpath, &[source], strict)?;
        write_stamp(&stamp(&runner), &runner_key);
    }
    let mut units = Vec::new();
    let mut sources = Vec::new();
    for library in all {
        let compiled = compile_main(dir, all, &library.name, strict, &mut units, 0);
        if compiled.is_ok() && library.tests > 0 {
            files_with(&test_sources(dir, library), "java", &mut sources);
        }
    }
    let with_main = with_main(dir, all, &jars)?;
    // Compiled again wherever the main classes were.
    let main_keys: Vec<&str> = units.iter().map(|u| u.key.as_str()).collect();
    let key = compile_key(&with_main, &sources, strict, &main_keys);
    let tests = root.join("test-classes");
    if stale(&tests, &key) {
        match javac(&tests, &with_main, &sources, strict) {
            Ok(()) => write_stamp(&stamp(&tests), &key),
            Err(_) => {
                let _ = std::fs::remove_dir_all(&tests);
            }
        }
    }
    Ok(())
}

/// What a javac build depends on, as a digest ([`fnv64`], in hex): javac
/// and `JAVA_HOME`, which shims such as macOS's `/usr/bin/javac` follow,
/// the class path, the lints, NullAway's jars if it runs (their paths
/// name their versions, so an upgrade checks again), each source's path
/// and text, and the keys of what it uses. Hashing the sources is quick
/// beside javac, and sees an edit that keeps a file's size and time. A
/// javac that changes behind a shim without `JAVA_HOME` changing isn't
/// seen, as asking it its version would take a second each run;
/// `--clean` builds afresh.
fn compile_key(
    classpath: &std::ffi::OsStr,
    files: &[PathBuf],
    strict: bool,
    uses: &[&str],
) -> String {
    let mut key = format!(
        "javac {}\nJAVA_HOME {}\nclasspath {}\nstrict {strict}\nnullaway {:?}\nuses {}\n",
        tool_identity(&tool("JAVAC", "javac")),
        std::env::var("JAVA_HOME").unwrap_or_default(),
        classpath.to_string_lossy(),
        nullaway_jars().ok().flatten(),
        uses.join(" "),
    );
    for file in files {
        let text = std::fs::read(file).unwrap_or_default();
        key.push_str(&format!("{:016x} {}\n", fnv64(&text), file.display()));
    }
    format!("{:016x}", fnv64(key.as_bytes()))
}

/// A directory of classes' stamp, the [`compile_key`] it was built by.
fn stamp(classes: &Path) -> PathBuf {
    classes.with_extension("stamp")
}

/// Whether a directory of classes wasn't built by `key`, in which case
/// it's removed, so no class of a source that's gone stays.
fn stale(classes: &Path, key: &str) -> bool {
    !reuse_or_clear(classes, &stamp(classes), key)
}

/// A library's test sources' directory.
fn test_sources(dir: &Path, library: &Tested) -> PathBuf {
    dir.join(&library.name).join("src/test/java")
}

/// JUnit's jars, or why they can't be had.
fn junit() -> Result<Vec<PathBuf>, String> {
    junit_jars().map_err(|missing| {
        format!(
            "no {} (JUnit, as the generated pom.xml names it)",
            slashed_path(&missing)
        )
    })
}

/// A class path of every directory of main classes ([`compile_main`]),
/// the packages' jars ([`dependency_jars`]), and JUnit's jars.
fn with_main(dir: &Path, all: &[Tested], jars: &[PathBuf]) -> Result<std::ffi::OsString, String> {
    let names = ["temper-core", "std"].map(String::from);
    let units = names.into_iter().chain(all.iter().map(|l| l.name.clone()));
    let main = units.map(|unit| classes(dir, &unit));
    let deps = dependency_jars(dir);
    std::env::join_paths(main.chain(deps).chain(jars.iter().cloned())).map_err(|e| e.to_string())
}

/// The directory of a unit's main classes: the runtime's
/// (`temper-core`), std's, or a library's.
fn classes(dir: &Path, unit: &str) -> PathBuf {
    dir.join(BUILD).join("classes").join(unit)
}

/// A compiled unit of main classes ([`compile_main`]): its name, the
/// key it was built by, with those of what it uses, its class path, its
/// own directory and theirs, and why it doesn't compile, if it doesn't.
struct Unit {
    name: String,
    key: String,
    path: Vec<PathBuf>,
    error: Option<String>,
}

/// Where a unit that didn't compile keeps javac's errors, in its
/// directory of classes, so a run that changes nothing says them again
/// without compiling again.
const ERRORS: &str = "temper-javac-errors.txt";

/// Compiles a unit's main sources with `javac` (`JAVAC`) into its own
/// directory ([`classes`]), after those it uses: the runtime alone, std
/// against it, and a library against those and the libraries it uses;
/// only where it's [`stale`], its key ([`compile_key`]) taking in
/// theirs, so a change in one library compiles it and those that use it
/// again, not std. The runtime compiles quietly; the rest with every
/// lint an error with `strict`. `done` holds the units compiled so far,
/// so each compiles once, or fails once; the unit's is last. `depth` is
/// how many units it's compiled for. The error is why the unit doesn't
/// compile: javac's, or that it uses a unit that doesn't.
fn compile_main(
    dir: &Path,
    all: &[Tested],
    unit: &str,
    strict: bool,
    done: &mut Vec<Unit>,
    depth: usize,
) -> Result<(), String> {
    if let Some(done) = done.iter().find(|u| u.name == unit) {
        return done.error.clone().map_or(Ok(()), Err);
    }
    // Deeper than every unit, only in a cycle, which imports rule out.
    if depth > all.len() + 2 {
        return Err(format!("{unit}: libraries that use each other in a cycle"));
    }
    let uses: Vec<String> = match unit {
        "temper-core" => Vec::new(),
        "std" => vec!["temper-core".into()],
        _ => {
            let library = all.iter().find(|l| l.name == unit);
            let others = library.map(|l| l.uses.clone()).unwrap_or_default();
            // Libraries in the build, but not the unit itself, nor a
            // cycle's, which imports rule out.
            let others = (others.into_iter()).filter(|u| {
                !matches!(u.as_str(), "std" | "temper-core")
                    && u != unit
                    && all.iter().any(|l| l.name == *u)
            });
            let base = ["temper-core", "std"].map(String::from);
            base.into_iter().chain(others).collect()
        }
    };
    let mut path: Vec<PathBuf> = Vec::new();
    let mut used_keys = Vec::new();
    let mut error = None;
    for used in &uses {
        let compiled = compile_main(dir, all, used, strict, done, depth + 1);
        if compiled.is_err() && error.is_none() {
            error = Some(format!("{unit} uses {used}, which doesn't compile"));
        }
        let Some(used) = done.iter().find(|u| u.name == *used) else {
            continue;
        };
        used_keys.push(used.key.clone());
        for p in &used.path {
            if !path.contains(p) {
                path.push(p.clone());
            }
        }
    }
    if let Some(done) = done.iter().find(|u| u.name == unit) {
        return done.error.clone().map_or(Ok(()), Err);
    }
    // A library's, with the packages that configs list, whose paths
    // name their versions, so the key changes with them.
    if !matches!(unit, "temper-core" | "std") {
        for jar in dependency_jars(dir) {
            if !path.contains(&jar) {
                path.push(jar);
            }
        }
    }
    let mut sources = Vec::new();
    files_with(&dir.join(unit).join("src/main/java"), "java", &mut sources);
    let classpath = std::env::join_paths(&path).map_err(|e| e.to_string())?;
    let strict = strict && unit != "temper-core";
    let used_keys: Vec<&str> = used_keys.iter().map(String::as_str).collect();
    let key = compile_key(&classpath, &sources, strict, &used_keys);
    let into = classes(dir, unit);
    if error.is_none() && !sources.is_empty() {
        error = match stale(&into, &key) {
            true => javac(&into, &classpath, &sources, strict)
                .err()
                .inspect(|e| {
                    // Kept with the stamp, so it's said again, not compiled again.
                    let _ = std::fs::create_dir_all(&into);
                    let _ = std::fs::write(into.join(ERRORS), e);
                }),
            false => std::fs::read_to_string(into.join(ERRORS)).ok(),
        };
        write_stamp(&stamp(&into), &key);
    }
    path.insert(0, into);
    done.push(Unit {
        name: unit.to_string(),
        key,
        path,
        error: error.clone(),
    });
    error.map_or(Ok(()), Err)
}

/// javac's options with `strict`: every lint and Javadoc check but for
/// missing comments, as errors, as this crate's tests compile generated
/// code; else no warnings.
fn lints(strict: bool) -> &'static [&'static str] {
    match strict {
        true => &["-Xlint:all", "-Xdoclint:all,-missing", "-Werror"],
        false => &["-nowarn"],
    }
}

/// `javac` on `files` into a directory, against a class path; the files
/// are named in an argument file beside the directory ([`argfile`]),
/// with NullAway where [`nullaway`] says.
fn javac(
    into: &Path,
    classpath: &std::ffi::OsStr,
    files: &[PathBuf],
    strict: bool,
) -> Result<(), String> {
    let list = into.with_extension("args");
    let sources = (list.parent())
        .map_or(Ok(()), std::fs::create_dir_all)
        .and_then(|()| argfile(&list, files))
        .map_err(|e| format!("{}: {e}", slashed_path(&list)))?;
    let checks = match nullaway_jars()? {
        Some(jars) => nullaway_options(jars, classpath, files)?,
        None => Vec::new(),
    };
    let built = output(
        Command::new(tool("JAVAC", "javac"))
            .arg(ARGFILE_ENCODING)
            .args(["-encoding", "UTF-8"])
            .args(lints(strict))
            .args(checks)
            .arg("-d")
            .arg(into)
            .arg("-cp")
            .arg(classpath)
            .arg(sources),
        "javac",
    )?;
    match built.status.success() {
        true => Ok(()),
        false => Err(format!("javac failed\n{}", tool_output(&built))),
    }
}

/// Writes `args` to `path` as a javac argument file, one to a line,
/// quoted, with `\` and `"` escaped as javac reads them, and gives
/// javac's argument naming it, `@path`. A library's sources, std's, and
/// the runtime's, named on the command line, can be more than Windows
/// takes (32K characters).
pub fn argfile(path: &Path, args: &[PathBuf]) -> std::io::Result<std::ffi::OsString> {
    let mut text = String::new();
    for arg in args {
        text.push('"');
        for c in arg.to_string_lossy().chars() {
            match c {
                '\\' => text.push_str("\\\\"),
                '"' => text.push_str("\\\""),
                '\n' => text.push_str("\\n"),
                '\r' => text.push_str("\\r"),
                c => text.push(c),
            }
        }
        text.push_str("\"\n");
    }
    std::fs::write(path, text)?;
    let mut at = std::ffi::OsString::from("@");
    at.push(path);
    Ok(at)
}

/// javac's option that has it read an argument file ([`argfile`]) as
/// UTF-8, as written; JDK 18 and later read it so by default, and
/// earlier ones by the system's code page.
pub const ARGFILE_ENCODING: &str = "-J-Dfile.encoding=UTF-8";

/// Finds the jars of the packages that libraries' configs list, and of
/// what they need, as Maven's dependency plugin resolves them from a POM
/// of just them in `temper.out/java/.deps`, into `classpath.txt` there,
/// once for each list of them and Maven ([`install_once`]);
/// [`dependency_jars`] reads it.
fn resolve(dir: &Path, all: &[Tested]) -> Result<(), String> {
    let mut packages: Vec<(&str, &str, &str)> = (all.iter())
        .flat_map(|l| crate::CONFIG.strings(&l.metadata, "dependencies"))
        .filter_map(|d| crate::maven_dependency(d))
        .collect();
    packages.sort();
    packages.dedup();
    let pom = deps_pom(&packages);
    let deps = dir.join(".deps");
    install_once(
        &deps,
        "pom.xml",
        &pom,
        || tool("MVN", "mvn"),
        |deps| {
            step(
                Command::new(tool("MVN", "mvn"))
                    .args(["-q", "-B", "-f", "pom.xml"])
                    .arg("org.apache.maven.plugins:maven-dependency-plugin:3.8.1:build-classpath")
                    .arg("-Dmdep.outputFile=classpath.txt")
                    .current_dir(deps),
                "mvn",
            )
        },
    )?;
    Ok(())
}

/// The jars that [`resolve`] found; none without packages to find.
fn dependency_jars(dir: &Path) -> Vec<PathBuf> {
    let listed = dir.join(".deps/classpath.txt");
    let text = std::fs::read_to_string(listed).unwrap_or_default();
    match text.trim() {
        "" => Vec::new(),
        paths => std::env::split_paths(paths).collect(),
    }
}

/// A POM of just the packages that configs list, for Maven's dependency
/// plugin, each value escaped; none without packages.
fn deps_pom(packages: &[(&str, &str, &str)]) -> String {
    if packages.is_empty() {
        return String::new();
    }
    let xml = temper_tmpl::xml_text;
    let dependencies = (packages.iter())
        .map(|(group, artifact, version)| {
            format!(
                "    <dependency><groupId>{}</groupId><artifactId>{}</artifactId>\
                 <version>{}</version></dependency>\n",
                xml(group),
                xml(artifact),
                xml(version)
            )
        })
        .collect::<Vec<_>>()
        .concat();
    format!(
        "<project xmlns=\"http://maven.apache.org/POM/4.0.0\">\n  \
         <modelVersion>4.0.0</modelVersion>\n  <groupId>temper</groupId>\n  \
         <artifactId>deps</artifactId>\n  <version>0</version>\n  \
         <dependencies>\n{dependencies}  </dependencies>\n</project>\n"
    )
}

/// Compiles the library and what it uses as [`build`] does, quietly, and
/// runs the library's main class, the one its `…Main.java` declares.
fn run(dir: &Path, library: &Tested, all: &[Tested]) -> Result<bool, String> {
    let here = dir.join(&library.name);
    let mut mains = Vec::new();
    files_with(&here.join("src/main/java"), "java", &mut mains);
    let main = (mains.iter())
        .filter(|f| {
            f.file_name()
                .is_some_and(|n| n.to_string_lossy().ends_with("Main.java"))
        })
        .find_map(|f| f.strip_prefix(here.join("src/main/java")).ok())
        .map(|f| {
            f.with_extension("")
                .to_string_lossy()
                .replace(['/', '\\'], ".")
        })
        .ok_or_else(|| format!("no main class in {}", slashed_path(&here)))?;
    let mut units = Vec::new();
    compile_main(dir, all, &library.name, false, &mut units, 0)?;
    let path = &units.last().unwrap().path;
    let classpath = std::env::join_paths(path).map_err(|e| e.to_string())?;
    program(
        Command::new(tool("JAVA", "java"))
            .args(["-XX:TieredStopAtLevel=1", "-XX:+UseSerialGC", "-cp"])
            .arg(classpath)
            .arg(main),
        "java",
    )
}

/// [`JUNIT`]'s jars in Maven's local repository (`~/.m2/repository`),
/// or the first that's missing.
pub fn junit_jars() -> Result<Vec<PathBuf>, PathBuf> {
    m2_jars(&JUNIT)
}

/// Jars in Maven's local repository (`~/.m2/repository`), or the first
/// that's missing.
fn m2_jars(paths: &[&str]) -> Result<Vec<PathBuf>, PathBuf> {
    let home = std::env::var_os("HOME");
    let repository = m2_repository(home.as_deref(), std::env::var_os("USERPROFILE").as_deref());
    let jars: Vec<PathBuf> = paths.iter().map(|j| repository.join(j)).collect();
    match jars.iter().find(|j| !j.exists()) {
        Some(missing) => Err(missing.clone()),
        None => Ok(jars),
    }
}

/// Maven's local repository, under `home`, or `profile` (Windows'
/// `USERPROFILE`) where that's unset or empty, as outside a Unix shell.
fn m2_repository(home: Option<&std::ffi::OsStr>, profile: Option<&std::ffi::OsStr>) -> PathBuf {
    let home = home.filter(|h| !h.is_empty()).or(profile);
    PathBuf::from(home.unwrap_or_default()).join(".m2/repository")
}

/// Whether NullAway, Error Prone's null checker, can run, so that a
/// type that's null where it isn't `@Nullable` fails javac
/// ([`nullaway_options`]): where its jars ([`NULLAWAY_JARS`]) are in
/// Maven's local repository and javac ([`jspecify_javac`]) can run its
/// JSpecify mode; `Off` with `TEMPER_JAVA_NULL_CHECKS=0`. Found once per
/// process. This crate's tests run it wherever it can, as pyright,
/// tsc, and LuaLS check other backends' output there; `temper test` and
/// `temper run` only when asked ([`nullaway_jars`]).
pub fn nullaway() -> &'static NullAway {
    static FOUND: std::sync::OnceLock<NullAway> = std::sync::OnceLock::new();
    FOUND.get_or_init(|| {
        if nullaway_setting(std::env::var_os("TEMPER_JAVA_NULL_CHECKS").as_deref()) == Some(false) {
            return NullAway::Off;
        }
        let jars = match m2_jars(&NULLAWAY_JARS) {
            Ok(jars) => jars,
            Err(missing) => {
                return NullAway::Unavailable(format!(
                    "no {} (NullAway's jars: mvn dependency:get -Dartifact=\
                     com.google.errorprone:error_prone_core:2.53.0:jar:with-dependencies, \
                     and com.uber.nullaway:nullaway:0.14.4)",
                    slashed_path(&missing)
                ));
            }
        };
        let javac = tool("JAVAC", "javac");
        // On stdout, or stderr before JDK 9.
        let version = (Command::new(&javac).arg("-version").output()).map(|o| {
            let out = [o.stdout, o.stderr].concat();
            String::from_utf8_lossy(&out).trim().to_string()
        });
        match version {
            Ok(v) if jspecify_javac(&v) => NullAway::On(jars),
            Ok(v) => NullAway::Unavailable(format!(
                "NullAway's JSpecify mode needs javac 21.0.8 or later, and {javac} is \"{v}\" \
                 (set JAVA_HOME and PATH, or JAVAC, to a newer JDK)"
            )),
            Err(e) => NullAway::Unavailable(format!("{javac}: {e}")),
        }
    })
}

/// Whether NullAway can run ([`nullaway`]).
#[derive(Debug)]
pub enum NullAway {
    /// It can, with these jars.
    On(Vec<PathBuf>),
    /// Turned off (`TEMPER_JAVA_NULL_CHECKS=0`, or empty).
    Off,
    /// It can't, for this reason: its jars are missing, or javac is too
    /// old.
    Unavailable(String),
}

/// Whether `temper test` and `temper run` are asked to run NullAway:
/// `TEMPER_JAVA_NULL_CHECKS` on ([`nullaway_setting`]). Users' builds
/// don't run it otherwise, as they run no other backend's checker.
pub fn nullaway_asked() -> bool {
    nullaway_setting(std::env::var_os("TEMPER_JAVA_NULL_CHECKS").as_deref()) == Some(true)
}

/// What a `TEMPER_JAVA_NULL_CHECKS` value says: off if empty or `0`, on
/// if anything else, nothing if unset.
fn nullaway_setting(value: Option<&std::ffi::OsStr>) -> Option<bool> {
    value.map(|v| !v.is_empty() && v != "0")
}

/// NullAway's jars where `temper test` and `temper run` are asked to run
/// it ([`nullaway_asked`]), or none; why it can't, where asked.
pub fn nullaway_jars() -> Result<Option<&'static [PathBuf]>, String> {
    match nullaway_asked() {
        true => asked_jars(nullaway()),
        false => Ok(None),
    }
}

/// The jars where NullAway, asked for, can run, or why it can't.
fn asked_jars(found: &NullAway) -> Result<Option<&[PathBuf]>, String> {
    match found {
        NullAway::On(jars) => Ok(Some(jars)),
        NullAway::Off => Ok(None),
        NullAway::Unavailable(why) => Err(format!("{why} (asked for by TEMPER_JAVA_NULL_CHECKS)")),
    }
}

/// Whether `javac -version`'s line names a javac that runs NullAway's
/// JSpecify mode: 21.0.8 or later, where javac keeps type annotations on
/// what it reads from class files (with `-XDaddTypeAnnotationsToSymbol`;
/// 22 and later always do).
pub fn jspecify_javac(version: &str) -> bool {
    let number = version.trim().trim_start_matches("javac").trim();
    let mut parts = (number.split(['.', '-', '+', '_'])).map(|p| p.parse::<u32>().ok());
    let feature = parts.next().flatten().unwrap_or(0);
    let interim = parts.next().flatten().unwrap_or(0);
    let update = parts.next().flatten().unwrap_or(0);
    (feature, interim, update) >= (21, 0, 8)
}

/// Error Prone's and NullAway's jars, with what they need on javac's
/// processor path, by their paths in Maven's local repository: Error
/// Prone with its dependencies, the dataflow library its pom names, and
/// NullAway's own (`.github/actions/java` fetches them; keep the two in
/// step).
pub const NULLAWAY_JARS: [&str; 5] = [
    "com/google/errorprone/error_prone_core/2.53.0/error_prone_core-2.53.0-with-dependencies.jar",
    "io/github/eisop/dataflow-errorprone/3.41.0-eisop1/dataflow-errorprone-3.41.0-eisop1.jar",
    "com/uber/nullaway/nullaway/0.14.4/nullaway-0.14.4.jar",
    "org/checkerframework/dataflow-nullaway/4.3.1/dataflow-nullaway-4.3.1.jar",
    "org/jspecify/jspecify/1.0.1/jspecify-1.0.1.jar",
];

/// javac's options that run NullAway ([`nullaway`]), alone of Error
/// Prone's checks, as errors, in JSpecify mode, which reads nullable
/// type arguments (`List<@Nullable String>`), on the packages of
/// `files`, those of the class path's directories, and the runtime's
/// ([`checked_packages`]); code in other packages, as the JDK's and
/// JUnit's, is trusted. NullAway reads `temper.core.Nullable` as any
/// annotation named `Nullable`; the rest is non-null. Fields that the
/// compiler sets after construction, before they're read, are
/// `temper.core.LateInit`, which NullAway's initialization checks leave
/// out. Error Prone needs javac's internals opened to it.
pub fn nullaway_options(
    jars: &[PathBuf],
    classpath: &std::ffi::OsStr,
    files: &[PathBuf],
) -> Result<Vec<std::ffi::OsString>, String> {
    let mut options: Vec<std::ffi::OsString> = ["api", "code", "comp", "file", "main"]
        .into_iter()
        .chain(["model", "parser", "processing", "tree", "util"])
        .map(|p| format!("-J--add-opens=jdk.compiler/com.sun.tools.javac.{p}=ALL-UNNAMED").into())
        .collect();
    options.extend(
        [
            "-XDcompilePolicy=simple",
            "--should-stop=ifError=FLOW",
            // JSpecify mode on JDK 21 (21.0.8 and later; 22 and later
            // need nothing).
            "-XDaddTypeAnnotationsToSymbol=true",
            "-processorpath",
        ]
        .map(Into::into),
    );
    options.push(std::env::join_paths(jars).map_err(|e| e.to_string())?);
    // NullAway models every `Deque`'s `addLast` as `ArrayDeque`'s, which
    // takes no null; a deque of a nullable type is a `LinkedList`
    // (`connected.rs`), and JSpecify mode checks the type argument.
    options.push(
        format!(
            "-Xplugin:ErrorProne -XepDisableAllChecks -Xep:NullAway:ERROR \
             -XepOpt:NullAway:JSpecifyMode=true \
             -XepOpt:NullAway:ExcludedFieldAnnotations=temper.core.LateInit \
             -XepOpt:NullAway:IgnoreLibraryModelsFor=java.util.Deque.addLast \
             -XepOpt:NullAway:AnnotatedPackages={}",
            checked_packages(classpath, files).join(",")
        )
        .into(),
    );
    Ok(options)
}

/// The packages NullAway checks: those `files` declare, those with
/// classes in the class path's directories, and the runtime's
/// (`temper`), each only under its outermost one, which covers those in
/// it.
fn checked_packages(classpath: &std::ffi::OsStr, files: &[PathBuf]) -> Vec<String> {
    let mut packages = vec!["temper".to_string()];
    for file in files {
        let text = std::fs::read_to_string(file).unwrap_or_default();
        let declared = (text.lines())
            .find_map(|line| line.trim().strip_prefix("package "))
            .and_then(|rest| rest.split(';').next());
        packages.extend(declared.map(|p| p.trim().to_string()));
    }
    for root in std::env::split_paths(classpath).filter(|p| p.is_dir()) {
        let mut classes = Vec::new();
        files_with(&root, "class", &mut classes);
        packages.extend(
            (classes.iter())
                .filter_map(|c| c.parent()?.strip_prefix(&root).ok())
                .filter(|p| !p.as_os_str().is_empty())
                .map(|p| p.to_string_lossy().replace(['/', '\\'], ".")),
        );
    }
    packages.sort();
    packages.dedup();
    let mut outermost: Vec<String> = Vec::new();
    for package in packages {
        let covered = outermost.last().is_some_and(|o| {
            package
                .strip_prefix(o.as_str())
                .is_some_and(|rest| rest.starts_with('.'))
        });
        if !covered {
            outermost.push(package);
        }
    }
    outermost
}

/// JUnit 5's jars, as Kotlin's `pom.xml` names them (`junit-jupiter`
/// 5.9.2), with what they need to compile tests and run them through
/// JUnit's launcher, by their paths in Maven's local repository.
pub const JUNIT: [&str; 7] = [
    "org/junit/jupiter/junit-jupiter-api/5.9.2/junit-jupiter-api-5.9.2.jar",
    "org/junit/jupiter/junit-jupiter-engine/5.9.2/junit-jupiter-engine-5.9.2.jar",
    "org/junit/platform/junit-platform-commons/1.9.2/junit-platform-commons-1.9.2.jar",
    "org/junit/platform/junit-platform-engine/1.9.2/junit-platform-engine-1.9.2.jar",
    "org/junit/platform/junit-platform-launcher/1.9.2/junit-platform-launcher-1.9.2.jar",
    "org/opentest4j/opentest4j/1.2.0/opentest4j-1.2.0.jar",
    "org/apiguardian/apiguardian-api/1.1.2/apiguardian-api-1.1.2.jar",
];

/// Runs the tests compiled into the directory it's given through JUnit's
/// launcher, or only those of the classes named after it, printing a
/// line per test: `ok`, or `failed` and its message, then its name, tab
/// separated, with newlines as `\n`.
pub const RUN_TESTS: &str = r#"package temper;

import java.nio.file.Paths;
import java.util.ArrayList;
import java.util.List;
import java.util.Set;
import org.junit.platform.engine.DiscoverySelector;
import org.junit.platform.engine.TestExecutionResult;
import org.junit.platform.launcher.Launcher;
import org.junit.platform.launcher.TestExecutionListener;
import org.junit.platform.launcher.TestIdentifier;
import org.junit.platform.launcher.core.LauncherFactory;

import static org.junit.platform.engine.discovery.DiscoverySelectors.selectClass;
import static org.junit.platform.engine.discovery.DiscoverySelectors.selectClasspathRoots;
import static org.junit.platform.launcher.core.LauncherDiscoveryRequestBuilder.request;

public final class RunTests {
    private RunTests() {}

    public static void main(String[] args) {
        Launcher launcher = LauncherFactory.create();
        TestExecutionListener listener = new TestExecutionListener() {
            @Override
            public void executionFinished(TestIdentifier id, TestExecutionResult result) {
                if (!id.isTest()) {
                    return;
                }
                String name = id.getDisplayName().replace("\t", " ");
                if (result.getStatus() == TestExecutionResult.Status.SUCCESSFUL) {
                    System.out.println("ok\t" + name);
                } else {
                    String message = result.getThrowable().map(t -> String.valueOf(t.getMessage())).orElse("failed");
                    System.out.println("failed\t" + name + "\t" + message.replace("\n", "\\n"));
                }
            }
        };
        List<DiscoverySelector> selectors = new ArrayList<>();
        for (int i = 1; i < args.length; i++) {
            selectors.add(selectClass(args[i]));
        }
        if (selectors.isEmpty()) {
            selectors.addAll(selectClasspathRoots(Set.of(Paths.get(args[0]))));
        }
        launcher.execute(request().selectors(selectors).build(), listener);
    }
}
"#;

/// Runs a library's tests with `java` (`JAVA`) through JUnit's launcher
/// ([`RUN_TESTS`]), unless its main classes don't compile, or those of a
/// library it uses: those [`build`] compiled with the others', selected
/// by their classes, or, where they didn't compile together, its own,
/// compiled alone into `temper.out/java/LIBRARY/target/temper`.
fn test(dir: &Path, library: &Tested, all: &[Tested]) -> TestResults {
    let jars = junit()?;
    // Its main classes, or why they don't compile, as [`build`] left them.
    compile_main(
        dir,
        all,
        &library.name,
        strict_warnings(),
        &mut Vec::new(),
        0,
    )?;
    let root = dir.join(BUILD);
    let main = with_main(dir, all, &jars)?;
    let shared = root.join("test-classes");
    let mut sources = Vec::new();
    let from = test_sources(dir, library);
    files_with(&from, "java", &mut sources);
    // Each source's class, by its path, as Java names them, but for
    // `package-info.java`'s, which isn't one.
    let classes: Vec<String> = (sources.iter())
        .filter_map(|f| f.strip_prefix(&from).ok())
        .filter(|f| !f.to_string_lossy().contains('-'))
        .map(|f| {
            f.with_extension("")
                .to_string_lossy()
                .replace(['/', '\\'], ".")
        })
        .collect();
    // With no classes named, the runner runs every test it finds.
    let (tests, classes) = match shared.is_dir() && !classes.is_empty() {
        true => (shared, classes),
        false => {
            let own = dir.join(&library.name).join("target/temper/test-classes");
            let _ = std::fs::remove_dir_all(&own);
            javac(&own, &main, &sources, strict_warnings())?;
            (own, Vec::new())
        }
    };
    let mut everything = vec![tests.clone(), root.join("runner")];
    everything.extend(std::env::split_paths(&main));
    let everything = std::env::join_paths(everything).map_err(|e| e.to_string())?;
    let run = output(
        Command::new(tool("JAVA", "java"))
            .args(["-XX:TieredStopAtLevel=1", "-XX:+UseSerialGC", "-cp"])
            .arg(everything)
            .arg("temper.RunTests")
            .arg(&tests)
            .args(classes),
        "java",
    )?;
    let results = results(&String::from_utf8_lossy(&run.stdout));
    if results.is_empty() {
        return Err(format!("no test results\n{}", tool_output(&run)));
    }
    Ok(results)
}

/// Each test's name and failure, as [`RUN_TESTS`] prints them.
pub fn results(stdout: &str) -> Vec<(String, Option<String>)> {
    (stdout.lines())
        .filter_map(|line| {
            let mut parts = line.splitn(3, '\t');
            // JUnit's display name of a method, `b()`, as the test `b`.
            let (status, name, cause) = (parts.next(), parts.next(), parts.next());
            let name = name.map(|n| n.strip_suffix("()").unwrap_or(n));
            match (status, name, cause) {
                (Some("ok"), Some(name), _) => Some((name.to_string(), None)),
                (Some("failed"), Some(name), cause) => {
                    let cause = cause.unwrap_or("failed").replace("\\n", "\n");
                    Some((name.to_string(), Some(cause)))
                }
                _ => None,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::{compile_key, deps_pom, with_main};
    use std::ffi::OsStr;
    use std::fs;
    use std::path::PathBuf;

    /// Classes compile again when a source changes, even keeping its
    /// size and time, or how they compile does: strict warnings, the
    /// classpath, or what they use (javac itself is `tool_identity`'s).
    /// A key is a short digest, however many sources and uses.
    #[test]
    fn keys_change_with_what_compiles() {
        let dir = std::env::temp_dir().join(format!("temper-java-key-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let source = dir.join("A.java");
        fs::write(&source, "class A {}").unwrap();
        let files = std::slice::from_ref(&source);
        let key = compile_key(OsStr::new("x.jar"), files, false, &[]);
        assert_eq!(key.len(), 16, "{key}");
        assert_eq!(compile_key(OsStr::new("x.jar"), files, false, &[]), key);
        assert_ne!(compile_key(OsStr::new("x.jar"), files, true, &[]), key);
        assert_ne!(compile_key(OsStr::new("y.jar"), files, false, &[]), key);
        let used = compile_key(OsStr::new("x.jar"), files, false, &[&key]);
        assert_eq!(used.len(), 16, "{used}");
        assert_ne!(used, key);
        let time = fs::metadata(&source).unwrap().modified().unwrap();
        fs::write(&source, "class B {}").unwrap();
        fs::File::options()
            .write(true)
            .open(&source)
            .unwrap()
            .set_modified(time)
            .unwrap();
        assert_ne!(compile_key(OsStr::new("x.jar"), files, false, &[]), key);
        let _ = fs::remove_dir_all(dir);
    }

    /// Maven's local repository is under `HOME`, or on Windows outside
    /// a Unix shell, where that's unset, `USERPROFILE`.
    #[test]
    fn m2_repository_in_home() {
        use super::m2_repository;
        let at = |home: Option<&str>, profile: Option<&str>| {
            m2_repository(home.map(OsStr::new), profile.map(OsStr::new))
        };
        let m2 = |home: &str| PathBuf::from(home).join(".m2/repository");
        assert_eq!(at(Some("/home/a"), Some("C:/b")), m2("/home/a"));
        assert_eq!(at(None, Some("C:/b")), m2("C:/b"));
        assert_eq!(at(Some(""), Some("C:/b")), m2("C:/b"));
        assert_eq!(at(None, None), m2(""));
    }

    /// Asked for, NullAway runs where it can, and where it can't, says
    /// why, as an error.
    #[test]
    fn nullaway_settings() {
        use super::nullaway_setting;
        assert_eq!(nullaway_setting(None), None);
        for off in ["", "0"] {
            assert_eq!(nullaway_setting(Some(off.as_ref())), Some(false), "{off:?}");
        }
        for on in ["1", "yes"] {
            assert_eq!(nullaway_setting(Some(on.as_ref())), Some(true), "{on:?}");
        }
    }

    #[test]
    fn asked_nullaway() {
        use super::{NullAway, asked_jars};
        let jars = vec![PathBuf::from("a.jar")];
        assert_eq!(asked_jars(&NullAway::On(jars.clone())), Ok(Some(&jars[..])));
        assert_eq!(asked_jars(&NullAway::Off), Ok(None));
        let old = NullAway::Unavailable("javac is 17".into());
        assert_eq!(
            asked_jars(&old),
            Err("javac is 17 (asked for by TEMPER_JAVA_NULL_CHECKS)".into())
        );
    }

    /// NullAway's JSpecify mode runs on javac 21.0.8 and later, as
    /// `javac -version` names them.
    #[test]
    fn jspecify_javacs() {
        for (version, ok) in [
            ("javac 21.0.8", true),
            ("javac 21.0.13.1", true),
            ("javac 22", true),
            ("javac 25-ea", true),
            ("javac 21.0.7", false),
            ("javac 21", false),
            ("javac 17.0.2", false),
            ("javac 1.8.0_402", false),
            ("", false),
        ] {
            assert_eq!(super::jspecify_javac(version), ok, "{version}");
        }
    }

    /// NullAway checks the packages that are compiled, those whose
    /// classes are in the class path's directories, and the runtime's,
    /// each named once, under its outermost package; not a jar's.
    #[test]
    fn nullaway_checks_our_packages() {
        let dir = std::env::temp_dir().join(format!("temper-java-null-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let source = |path: &str, text: &str| {
            let path = dir.join(path);
            fs::create_dir_all(path.parent().unwrap()).unwrap();
            fs::write(&path, text).unwrap();
            path
        };
        let files = [
            source(
                "src/a/b/C.java",
                "// Generated.\npackage a.b;\n\nclass C {}\n",
            ),
            source("src/a/D.java", "package a;\nclass D {}\n"),
            source("src/E.java", "class E {}\n"),
        ];
        source("classes/lib/x/Y.class", "");
        source("classes/lib/x/z/W.class", "");
        source("classes/lib/empty/README", "");
        let classpath =
            std::env::join_paths([dir.join("classes/lib"), dir.join("junit.jar")]).unwrap();
        assert_eq!(
            super::checked_packages(&classpath, &files),
            ["a", "temper", "x"]
        );
        let _ = fs::remove_dir_all(dir);
    }

    /// The dependencies' POM, for `temper test` and `temper run`, each
    /// value escaped, though configs' spellings allow no markup.
    #[test]
    fn deps_pom_lists_packages() {
        assert_eq!(deps_pom(&[]), "");
        let pom = deps_pom(&[("org.x", "y", "1.0"), ("a&b", "<c>", "\"1'")]);
        assert!(
            pom.contains(
                "    <dependency><groupId>org.x</groupId><artifactId>y</artifactId>\
             <version>1.0</version></dependency>\n    <dependency><groupId>a&amp;b</groupId>\
             <artifactId>&lt;c&gt;</artifactId><version>&quot;1&apos;</version></dependency>\n"
            ),
            "{pom}"
        );
    }

    /// The jars [`super::resolve`] found join the tests' class path, so
    /// a changed list of packages changes the tests' key, as the
    /// libraries' classes' (`compile_main`) join it too.
    #[test]
    fn dependency_jars_join_the_class_path() {
        let dir = std::env::temp_dir().join(format!("temper-java-deps-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let paths = |dir: &std::path::Path| with_main(dir, &[], &[]).unwrap();
        fs::create_dir_all(dir.join(".deps")).unwrap();
        let without = paths(&dir);
        let jar = dir.join("roaring-1.0.jar");
        let listed = std::env::join_paths([&jar]).unwrap();
        fs::write(dir.join(".deps/classpath.txt"), listed.as_encoded_bytes()).unwrap();
        let with = paths(&dir);
        assert!(std::env::split_paths(&with).any(|p| p == jar), "{with:?}");
        assert!(!std::env::split_paths(&without).any(|p| p == jar));
        let _ = fs::remove_dir_all(dir);
    }
}
