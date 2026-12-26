//! The `temper` command, a thin layer over the other crates, which do
//! the work as libraries: argument parsing and output. Its commands and
//! flags are Kotlin Temper's `temper`'s, where tempest has them
//! (docs/tools/cli.md):
//!
//!     temper build [-w DIR] [-ign FILE] [-o DIR] [-b BACKEND]... [--no-connected]
//!                   [-v] [--logformat text|json] [--std DIR] [--timings]
//!     temper test [-w DIR | DIR] [-ign FILE] [--library NAME] [-b interp|BACKEND]...
//!                  [--fuel N|none] [--timeout S|none] [--no-connected] [--clean] [-v]
//!                  [--logformat text|json] [--std DIR] [--timings]
//!     temper run --library NAME -b interp|BACKEND [-w DIR] [-ign FILE] [-o DIR]
//!                 [--timeout S|none] [--no-connected] [--clean] [-v] [--logformat text|json]
//!                 [--std DIR] [--timings]
//!     temper repl [-w DIR] [-ign FILE] [-e CODE]... [--separator newline|semisemi|eof]
//!                  [--prompt normal|hide] [--fuel N|none] [-v] [--std DIR]
//!     temper init [-o DIR]
//!     temper fmt [--check] [-ign FILE] [PATH]...
//!     temper serve|lsp [--std DIR]
//!     temper version | license | licenses | help [COMMAND]
//!
//! - `build` translates every library under the work root for each
//!   backend `-b` names, or Kotlin's defaults that tempest has (`csharp`,
//!   `java`, `js`, `lua`, `py`, and `rust`), writing
//!   `temper.out/BACKEND/LIBRARY/…` (or under `-o DIR`) as Kotlin's
//!   `temper build` does ([`temper_driver::build`]).
//! - `test` runs the libraries' tests on each backend `-b` names, in
//!   turn, or on the interpreter, by default or as `-b interp`
//!   ([`temper_frontend::library_tests`], [`temper_driver::test_run`]),
//!   printing failures (or with `-v`, every result) and Kotlin's summary,
//!   and with several backends, each one's summary and then the total.
//!   DIR is where the work root's search starts, as `-w`'s default
//!   starts from the current directory. On the interpreter, each test
//!   may take `--fuel` steps, [`temper_frontend::interp::TEST_FUEL`] by
//!   default, so a runaway test fails alone ("ran out of steps"). On a
//!   backend, each command its tools start may take `--timeout` seconds
//!   (or `TEMPER_TIMEOUT`'s), 600 by default, and dies with tempest
//!   ([`temper_tmpl::tools::output`]).
//! - `run` builds the work root for one backend, then runs a library's
//!   top level with that language's tools, or on the interpreter
//!   ([`temper_driver::run`]).
//! - `repl` reads Temper a line at a time and runs each input on the
//!   interpreter, against what earlier inputs declared, printing each
//!   result as Kotlin's does, `interactive#N: value` ([`repl`],
//!   [`temper_frontend::repl`]).
//! - `init` writes a new project's skeleton, as Kotlin's
//!   ([`temper_driver::init`]).
//! - `fmt` lays out `.temper` and `.temper.md` files in the standard
//!   style, in place, or with `--check` lists those that need it
//!   ([`temper_syntax::fmt`]).
//! - `serve`, or `lsp`, serves an editor over stdio as a language server
//!   ([`temper_lsp`]); Kotlin's `--port` says that it's stdio only.
//! - `--timings`, for `build`, `test`, and `run`, prints each phase's
//!   time per library to stderr at the end ([`temper_frontend::timings`]).
//! - `version`, `license`, and `licenses` are about tempest itself; the
//!   last lists the crates built into it, from a file that a test keeps
//!   current (`tests/licenses.rs`).
//! - `watch` and `doc`, `repl -b`, and Kotlin's backends `cppv`, `data`,
//!   `java8`, and `mypyc`, say they aren't in tempest yet.
//!
//! **Errors** don't stop any command, as in Kotlin Temper: every error is
//! reported, and each fails only where it runs (tmpl's `Error`), so
//! `build` still writes every backend's code, and `test` and `run` still
//! run, on the interpreter and on each backend, where the code with
//! errors fails only what reaches it. Each exits with 1 when there were
//! errors, as Kotlin's `temper build` and `temper test` do.
//!
//! Each backend is a cargo feature, all on by default ([`temper_driver`]);
//! one left out says so and fails.
//!
//! **Exit codes:** 0 on success, 1 on failure, 2 on a usage error, 3
//! for what isn't in tempest yet (a command, a backend, or `--port`), and
//! 101 for a bug in tempest, a panic, as Rust's own panics exit.

mod help;
mod repl;

use std::io::{self, Write};
use std::path::Path;
use std::process::ExitCode;
use std::sync::OnceLock;
use temper_driver::{NOT_YET, Registry, build, bump, bundle, init, run, test_run};
use temper_frontend::ignore::IgnoreFile;
use temper_frontend::interp::TEST_FUEL;
use temper_frontend::library_tests::{Tally, TestOptions, test_libraries};
use temper_frontend::log::{LogFormat, task};
use temper_frontend::project::{self, ignore_file, work_root};
use temper_frontend::sources::{Entry, Sources};
use temper_os::path::{slashed, slashed_path};
use temper_tmpl::Backend;
use temper_tmpl::tools;

// docs: if-change(docs/tools/cli.md#exit-code-table)
/// Exit codes.
const FAILED: u8 = 1;
const USAGE: u8 = 2;
const NOT_YET_CODE: u8 = 3;
/// A panic, a bug in tempest, as Rust's own panics exit.
const PANICKED: u8 = 101;
// docs: end

fn main() -> ExitCode {
    // Runtimes, std, and core name this build's version, from git.
    temper_driver::version::init();
    // Calls and lowering recurse; give them room (see `interp`).
    let thread = std::thread::Builder::new().stack_size(64 << 20).spawn(|| {
        let args: Vec<String> = std::env::args().skip(1).collect();
        ExitCode::from(run_command(&args))
    });
    // Native builds unwind (the workspace's Cargo.toml), so a panic ends
    // the command's thread, its message printed by the panic hook, and
    // ends here, rather than aborting the process.
    match thread.map(|t| t.join()) {
        Ok(Ok(code)) => code,
        Ok(Err(_)) => {
            eprintln!(
                "temper: internal error (a bug in Temper, not in your code): the panic \
                 above stopped the command; please report it with what you ran."
            );
            ExitCode::from(PANICKED)
        }
        Err(why) => {
            eprintln!("temper: couldn't start: {why}");
            ExitCode::FAILURE
        }
    }
}

/// Runs a command, `args` not including the program's name, and returns
/// the exit code.
fn run_command(args: &[String]) -> u8 {
    let Some(name) = args.first() else {
        eprint!("{}", help::overview());
        return USAGE;
    };
    let rest = &args[1..];
    // `--help` or `-h` anywhere after a command asks for its help.
    if rest.iter().any(|a| a == "--help" || a == "-h") && help::command(name).is_some() {
        print!("{}", help::command(name).unwrap_or_default());
        return 0;
    }
    // docs: if-change(docs/tools/cli.md#command-table)
    let code = match name.as_str() {
        "build" => build_command(rest),
        "bump" => bump_command(rest),
        "bundle" => bundle_command(rest),
        "test" => test_command(rest),
        "run" => run_library(rest),
        "init" => init_command(rest),
        "fmt" => fmt_command(rest),
        "lsp" | "serve" => serve(name, rest),
        "version" | "--version" => version(rest),
        "license" => about(name, rest, &license_text()),
        "licenses" => about(name, rest, LICENSES),
        "help" | "--help" | "-h" => help_command(rest),
        "repl" => repl::repl_command(rest),
        "watch" | "doc" => {
            eprintln!("{}", not_yet_command(name));
            NOT_YET_CODE
        }
        _ if temper_driver::KNOWN.contains(&name.as_str()) => {
            eprintln!(
                "temper: no command {name}; `temper build -b {name}` writes {name}'s code, \
                 and `-o DIR` puts it in DIR"
            );
            USAGE
        }
        _ => {
            eprintln!("temper: no command {name}");
            eprint!("{}", help::overview());
            USAGE
        }
    };
    // docs: end
    // `--timings`' table, once the command's done.
    if let Some(table) = temper_frontend::timings::report() {
        eprint!("{table}");
    }
    code
}

/// What a command that isn't in tempest yet says, with what to do
/// meanwhile.
pub fn not_yet_command(name: &str) -> String {
    let meanwhile = match name {
        "watch" => "meanwhile, run `temper build` or `temper test` after each change",
        _ => "meanwhile, a library's .temper.md files are its documentation",
    };
    format!("temper: {name} isn't available yet; {meanwhile} (docs/tools/cli.md).")
}

/// A command's options, as parsed: Kotlin's names, short forms, and the
/// values they take.
#[derive(Default)]
struct Flags {
    std_dir: Option<String>,
    workroot: Option<String>,
    ignorefile: Option<String>,
    output: Option<String>,
    backends: Vec<String>,
    library: Option<String>,
    no_connected: bool,
    prod: bool,
    exclude_libraries: Vec<String>,
    /// `bundle`'s `--library`s.
    libraries: Vec<String>,
    bundle_extras: Option<String>,
    strict_rev: bool,
    dry_run: bool,
    clean: bool,
    verbose: bool,
    log: LogFormat,
    port: Option<String>,
    tokens: Option<String>,
    fuel: Option<String>,
    timeout: Option<String>,
    exec: Vec<String>,
    separator: Option<String>,
    prompt: Option<String>,
    color: Option<String>,
    no_history: bool,
    no_workroot: bool,
    check: bool,
    positional: Vec<String>,
}

/// Each option: its long name, its short one if any, and whether it
/// takes a value; the REPL's own last.
const OPTIONS: &[(&str, Option<&str>, bool)] = &[
    // docs: if-change(docs/tools/cli.md#option-table)
    ("std", None, true),
    ("workroot", Some("w"), true),
    ("ignorefile", Some("ign"), true),
    ("output-directory", Some("o"), true),
    ("backend", Some("b"), true),
    ("library", None, true),
    ("no-connected", None, false),
    ("prod", None, false),
    ("exclude-library", None, true),
    ("bundle-extras", None, true),
    ("strict-rev", None, false),
    ("dry-run", None, false),
    ("clean", None, false),
    ("verbose", Some("v"), false),
    ("logformat", None, true),
    ("port", None, true),
    ("tokens", None, true),
    ("fuel", None, true),
    ("timeout", None, true),
    ("check", None, false),
    ("timings", None, false),
    // docs: next-if-change(docs/tools/repl.md#repl-options)
    ("no-workroot", None, false),
    ("exec-before", Some("e"), true),
    ("separator", None, true),
    ("prompt", None, true),
    ("color", None, true),
    ("no-history", None, false),
    // docs: end
];

/// Parses a command's arguments, allowing the options in `allowed` (by
/// long name) and up to `positional` other arguments; or says what's
/// wrong and gives the usage error's exit code. Values follow their
/// options, or join them after `=` (`--workroot=DIR`).
fn parse(command: &str, args: &[String], allowed: &[&str], positional: usize) -> Result<Flags, u8> {
    let mut flags = Flags::default();
    let mut args = args.iter();
    let wrong = |what: String| {
        eprintln!("temper {command}: {what}");
        eprintln!("`temper help {command}` shows its options.");
        USAGE
    };
    while let Some(arg) = args.next() {
        let Some(flag) = arg.strip_prefix('-').filter(|f| !f.is_empty()) else {
            if flags.positional.len() == positional {
                return Err(wrong(format!("unexpected argument {arg}")));
            }
            flags.positional.push(arg.clone());
            continue;
        };
        let flag = flag.strip_prefix('-').unwrap_or(flag);
        let (flag, joined) = match flag.split_once('=') {
            Some((f, v)) => (f, Some(v.to_string())),
            None => (flag, None),
        };
        let option = OPTIONS
            .iter()
            .find(|(long, short, _)| *long == flag || *short == Some(flag))
            .filter(|(long, _, _)| allowed.contains(long));
        let Some(&(long, _, takes)) = option else {
            return Err(wrong(format!("unknown option {arg}")));
        };
        let value = match (takes, joined) {
            (true, Some(v)) => Some(v),
            (true, None) => match args.next() {
                Some(v) => Some(v.clone()),
                None => return Err(wrong(format!("--{long} needs a value"))),
            },
            (false, Some(_)) => return Err(wrong(format!("--{long} takes no value"))),
            (false, None) => None,
        };
        let value = value.unwrap_or_default();
        let once = |slot: &mut Option<String>| match slot.replace(value.clone()) {
            Some(_) => Err(wrong(format!("--{long} given twice"))),
            None => Ok(()),
        };
        match long {
            "std" => once(&mut flags.std_dir)?,
            "workroot" => once(&mut flags.workroot)?,
            "ignorefile" => once(&mut flags.ignorefile)?,
            "output-directory" => once(&mut flags.output)?,
            // `bundle` takes any number; the others, one.
            "library" if command == "bundle" => flags.libraries.push(value),
            "library" => once(&mut flags.library)?,
            "port" => once(&mut flags.port)?,
            "tokens" => once(&mut flags.tokens)?,
            "fuel" => once(&mut flags.fuel)?,
            "timeout" => once(&mut flags.timeout)?,
            "separator" => once(&mut flags.separator)?,
            "prompt" => once(&mut flags.prompt)?,
            "color" => once(&mut flags.color)?,
            "exec-before" => flags.exec.push(value),
            "exclude-library" => flags.exclude_libraries.push(value),
            "bundle-extras" => once(&mut flags.bundle_extras)?,
            "strict-rev" => flags.strict_rev = true,
            "dry-run" => flags.dry_run = true,
            "backend" => {
                if !flags.backends.contains(&value) {
                    flags.backends.push(value);
                }
            }
            "no-connected" => flags.no_connected = true,
            "prod" => flags.prod = true,
            "clean" => flags.clean = true,
            "no-history" => flags.no_history = true,
            "no-workroot" => flags.no_workroot = true,
            // Phases are timed from here on, on this thread, and the
            // table printed when the command's done (`run_command`).
            "timings" => temper_frontend::timings::enable(),
            "check" => flags.check = true,
            "verbose" => flags.verbose = true,
            "logformat" => match LogFormat::named(&value) {
                Some(format) => flags.log = format,
                None => return Err(wrong(format!("--logformat is text or json, not {value}"))),
            },
            _ => unreachable!("every option is matched"),
        }
    }
    Ok(flags)
}

impl Flags {
    fn sources(&self) -> Sources {
        match &self.std_dir {
            Some(std_dir) => Sources::with_std_dir(std_dir),
            None => Sources::standard(),
        }
    }

    /// The work root: `-w`'s, or else found from `from`, as Kotlin's
    /// default is from the current directory; `/`-separated either way,
    /// as messages name it.
    fn root(&self, sources: &Sources, from: &str) -> String {
        match &self.workroot {
            Some(root) => slashed(root),
            None => work_root(sources, from),
        }
    }

    /// `--ignorefile`'s file, read, if given; or why it can't be.
    fn ignore(&self, sources: &Sources, root: &str) -> Result<Option<IgnoreFile>, u8> {
        let Some(path) = &self.ignorefile else {
            return Ok(None);
        };
        ignore_file(sources, root, path).map(Some).map_err(|why| {
            eprintln!("temper: --ignorefile {why}");
            FAILED
        })
    }
}

/// The backends this run has, built in.
fn registry() -> &'static Registry {
    static REGISTRY: OnceLock<Registry> = OnceLock::new();
    REGISTRY.get_or_init(Registry::built_in)
}

/// A backend by name: `None` for the interpreter, where `interp` is
/// allowed; or else the exit code, saying why: 1 for one this build was
/// built without, 3 for one of Kotlin's that tempest doesn't have yet,
/// and 2 for a name that isn't one.
fn backend(name: &str, interp: bool) -> Result<Option<&'static Backend>, u8> {
    match registry().get(name) {
        Some(backend) => Ok(Some(backend)),
        None if interp && name == "interp" => Ok(None),
        None if registry().lacks(name) => {
            eprintln!("temper: built without the {name} backend");
            Err(FAILED)
        }
        None if NOT_YET.contains(&name) => {
            eprintln!("temper: the {name} backend isn't available yet (docs/tools/cli.md).");
            Err(NOT_YET_CODE)
        }
        None => {
            let names: Vec<&str> = temper_driver::KNOWN.to_vec();
            let interp = if interp { ", or interp" } else { "" };
            eprintln!(
                "temper: no backend {name}; backends are {}{interp}",
                names.join(", ")
            );
            Err(USAGE)
        }
    }
}

/// Every backend named, in order, or the exit code.
fn backends(names: &[String], interp: bool) -> Result<Vec<Option<&'static Backend>>, u8> {
    names.iter().map(|n| backend(n, interp)).collect()
}

/// Ends a command, as Kotlin does in JSON with its task's record.
fn finish(log: LogFormat, label: &str, ok: bool) -> u8 {
    if log == LogFormat::Json {
        eprintln!("{}", task(label, ok));
    }
    if ok { 0 } else { FAILED }
}

/// `temper build`.
fn build_command(args: &[String]) -> u8 {
    let allowed = [
        "std",
        "workroot",
        "ignorefile",
        "output-directory",
        "backend",
        "no-connected",
        "prod",
        "timings",
        "verbose",
        "logformat",
    ];
    let flags = match parse("build", args, &allowed, 0) {
        Ok(flags) => flags,
        Err(code) => return code,
    };
    let chosen: Vec<&Backend> = match backends(&flags.backends, false) {
        Ok(chosen) => chosen.into_iter().flatten().collect(),
        Err(code) => return code,
    };
    let chosen = match chosen.is_empty() {
        true => registry().defaults(),
        false => chosen,
    };
    let sources = flags.sources();
    let root = flags.root(&sources, ".");
    let ignore = match flags.ignore(&sources, &root) {
        Ok(ignore) => ignore,
        Err(code) => return code,
    };
    let options = build::Options {
        verbose: flags.verbose,
        no_connected: flags.no_connected,
        out_dir: flags.output.as_deref().map(Path::new),
        ignore: ignore.as_ref(),
        log: flags.log,
        hints: flags.verbose,
        clean: flags.clean,
        keep_written: false,
    };
    let mut out = io::BufWriter::new(io::stdout().lock());
    let built = build::build(
        &sources,
        &root,
        &chosen,
        options,
        &mut out,
        &mut io::stderr(),
    );
    let _ = out.flush();
    finish(flags.log, "Build", built.is_some_and(|b| b.ok()))
}

/// `temper test`: each backend in turn, or the interpreter.
fn test_command(args: &[String]) -> u8 {
    let allowed = [
        "std",
        "workroot",
        "ignorefile",
        "library",
        "backend",
        "no-connected",
        "timings",
        "clean",
        "verbose",
        "logformat",
        "fuel",
        "timeout",
    ];
    let flags = match parse("test", args, &allowed, 1) {
        Ok(flags) => flags,
        Err(code) => return code,
    };
    if let Err(code) = set_limits("test", &flags) {
        return code;
    }
    let fuel = match flags.fuel.as_deref().map(parse_fuel) {
        None => Some(TEST_FUEL),
        Some(Ok(fuel)) => fuel,
        Some(Err(())) => {
            let value = flags.fuel.as_deref().unwrap_or_default();
            eprintln!("temper test: --fuel is a number of steps above 0, or none, not {value}");
            return USAGE;
        }
    };
    if flags.workroot.is_some() && !flags.positional.is_empty() {
        eprintln!("temper test: give -w or DIR, not both");
        return USAGE;
    }
    let chosen = match backends(&flags.backends, true) {
        Ok(chosen) if chosen.is_empty() => vec![None],
        Ok(chosen) => chosen,
        Err(code) => return code,
    };
    let sources = flags.sources();
    let from = flags.positional.first().map_or(".", String::as_str);
    let root = flags.root(&sources, from);
    let ignore = match flags.ignore(&sources, &root) {
        Ok(ignore) => ignore,
        Err(code) => return code,
    };
    let options = TestOptions {
        verbose: flags.verbose,
        library: flags.library.as_deref(),
        ignore: ignore.as_ref(),
        log: flags.log,
        fuel,
        config_classes: registry().config_classes(),
    };
    let build_options = build::Options {
        verbose: false,
        no_connected: flags.no_connected,
        out_dir: None,
        ignore: ignore.as_ref(),
        log: flags.log,
        hints: flags.verbose,
        clean: flags.clean,
        keep_written: false,
    };
    let json = flags.log == LogFormat::Json;
    let several = chosen.len() > 1;
    let (mut all_ok, mut total, mut stopped) = (true, Tally::default(), false);
    let mut out = io::BufWriter::new(io::stdout().lock());
    let mut err = io::stderr();
    for backend in chosen {
        let tested = match backend {
            None => test_libraries(&sources, &root, &options, &mut out, &mut err),
            Some(backend) => test_run::test_backend(
                &sources,
                &root,
                backend,
                &options,
                build_options,
                &mut out,
                &mut err,
            ),
        };
        // Nothing to test, the same for every backend, as said.
        let Some((ok, tally)) = tested else {
            (all_ok, stopped) = (false, true);
            break;
        };
        if !json {
            let name = backend.map_or("interp", |b| b.name);
            let _ = match several {
                true => writeln!(out, "{name}: {}", tally.summary()),
                false => writeln!(out, "{}", tally.summary()),
            };
        }
        let _ = out.flush();
        all_ok &= ok;
        total.sum(&tally);
    }
    match (json, several) {
        _ if stopped => {}
        (true, _) => eprintln!("{}", total.summary_record()),
        (false, true) => {
            let _ = writeln!(out, "{}", total.summary());
        }
        (false, false) => {}
    }
    let _ = out.flush();
    finish(flags.log, "Test", all_ok)
}

/// `temper bump`: changes libraries' versions in their configs, each
/// `NAME@SPEC` by a bump specifier (temper_driver::bump). With
/// `--dry-run`, it says what it would change, and writes nothing.
fn bump_command(args: &[String]) -> u8 {
    let allowed = ["std", "workroot", "dry-run", "logformat", "timings"];
    let flags = match parse("bump", args, &allowed, usize::MAX) {
        Ok(flags) => flags,
        Err(code) => return code,
    };
    let sources = flags.sources();
    let root = flags.root(&sources, ".");
    let mut err = io::stderr();
    let mut problems = bundle::Problems::new(flags.log, &mut err);
    let Some(edits) = bump::plan(&sources, &root, &flags.positional, &mut problems) else {
        if flags.log == LogFormat::Text && problems.count > 1 {
            eprintln!(
                "temper bump: {} problems, so no version was changed",
                problems.count
            );
        }
        return finish(flags.log, "Bump", false);
    };
    if !flags.dry_run
        && let Err((path, why)) = bump::write(&edits)
    {
        let text = format!("{path}: couldn't write it: {why}");
        let values = [path.as_str().into(), why.to_string().into()];
        problems.say("BumpWrite", &text, &values);
        return finish(flags.log, "Bump", false);
    }
    // Each library's version: with JSON, its record, on stdout in place
    // of the lines, for workflows to read.
    for edit in &edits {
        match flags.log {
            LogFormat::Json => println!("{}", edit.record(flags.dry_run)),
            LogFormat::Text => print!("{}", edit.lines(flags.dry_run)),
        }
    }
    finish(flags.log, "Bump", true)
}

/// `temper bundle`: a library's published bundle (temper_driver::bundle).
fn bundle_command(args: &[String]) -> u8 {
    let allowed = [
        "std",
        "workroot",
        "library",
        "exclude-library",
        "bundle-extras",
        "strict-rev",
        "backend",
        "output-directory",
        "prod",
        "timings",
        "logformat",
    ];
    let flags = match parse("bundle", args, &allowed, 0) {
        Ok(flags) => flags,
        Err(code) => return code,
    };
    if let Err(code) = set_limits("bundle", &flags) {
        return code;
    }
    // No default: the current directory is often the work root, where the
    // next run would scan the bundles, so the caller chooses.
    let Some(out_dir) = flags.output.as_deref() else {
        eprintln!("temper bundle: -o DIR is required: where to write the bundles");
        eprintln!("`temper help bundle` shows its options.");
        return USAGE;
    };
    let chosen: Vec<&Backend> = match backends(&flags.backends, false) {
        Ok(chosen) => chosen.into_iter().flatten().collect(),
        Err(code) => return code,
    };
    let chosen = match chosen.is_empty() {
        true => registry().defaults(),
        false => chosen,
    };
    // Every file the build reads, kept as read, for the snapshot.
    let sources = flags.sources().keeping_reads();
    let root = flags.root(&sources, ".");
    let mut err = io::stderr();
    let mut problems = bundle::Problems::new(flags.log, &mut err);
    let extras = match flags.bundle_extras.as_deref() {
        None => Some(bundle::Extras::default()),
        Some(json) => bundle::parse_extras(json, &mut problems),
    };
    let made = extras.and_then(|extras| {
        let request = bundle::Request {
            only: &flags.libraries,
            exclude: &flags.exclude_libraries,
            extras: &extras,
            backends: &chosen,
            prod: flags.prod,
            strict_rev: flags.strict_rev,
            out_dir: Path::new(out_dir),
            git: &temper_driver::git::Git,
        };
        // What the build says goes to stderr, so stdout has only the
        // bundles' lines.
        bundle::bundle(&sources, &root, &request, &mut io::stderr(), &mut problems)
    });
    match made {
        Some(made) => {
            for made in made {
                println!("{}  {}", made.sha256, slashed_path(&made.path));
            }
            finish(flags.log, "Bundle", true)
        }
        None => {
            if flags.log == LogFormat::Text {
                let some = match problems.count {
                    1 => "a problem".to_string(),
                    n => format!("{n} problems"),
                };
                eprintln!("temper bundle: {some}, so no bundle was written");
            }
            finish(flags.log, "Bundle", false)
        }
    }
}

/// `--fuel`'s value: a number of steps above 0, with `_` or `,` between
/// digits allowed, or `none` for no limit.
fn parse_fuel(value: &str) -> Result<Option<u64>, ()> {
    if value == "none" {
        return Ok(None);
    }
    let digits: String = value.chars().filter(|c| !matches!(c, '_' | ',')).collect();
    match digits.parse::<u64>() {
        Ok(steps) if steps > 0 && value.starts_with(|c: char| c.is_ascii_digit()) => {
            Ok(Some(steps))
        }
        _ => Err(()),
    }
}

/// Sets the time limit of what backends' tools start, `--timeout`'s,
/// else `TEMPER_TIMEOUT`'s, and checks `TEMPER_MEMORY_LIMIT`; or says
/// what's wrong and gives the usage error's exit code.
fn set_limits(command: &str, flags: &Flags) -> Result<(), u8> {
    let wrong = |what: &str, why: String| {
        eprintln!("temper {command}: {what} is {why}");
        USAGE
    };
    match flags.timeout.as_deref() {
        Some(value) => {
            let limit = tools::parse_seconds(value).map_err(|why| wrong("--timeout", why))?;
            tools::set_timeout(limit);
        }
        None => {
            if let Ok(value) = std::env::var("TEMPER_TIMEOUT") {
                tools::parse_seconds(&value).map_err(|why| wrong("TEMPER_TIMEOUT", why))?;
            }
        }
    }
    if let Ok(value) = std::env::var("TEMPER_MEMORY_LIMIT") {
        tools::parse_mib(&value).map_err(|why| wrong("TEMPER_MEMORY_LIMIT", why))?;
    }
    Ok(())
}

/// `temper run --library NAME -b BACKEND`.
fn run_library(args: &[String]) -> u8 {
    let allowed = [
        "std",
        "library",
        "backend",
        "workroot",
        "ignorefile",
        "output-directory",
        "no-connected",
        "timings",
        "clean",
        "verbose",
        "logformat",
        "timeout",
    ];
    let flags = match parse("run", args, &allowed, 0) {
        Ok(flags) => flags,
        Err(code) => return code,
    };
    if let Err(code) = set_limits("run", &flags) {
        return code;
    }
    let Some(library) = flags.library.as_deref() else {
        eprintln!("temper run: --library NAME is required");
        return USAGE;
    };
    let backend = match flags.backends.as_slice() {
        [name] => match backend(name, true) {
            Ok(backend) => backend,
            Err(code) => return code,
        },
        [] => {
            eprintln!("temper run: -b BACKEND is required (interp for the interpreter)");
            return USAGE;
        }
        _ => {
            eprintln!("temper run: one -b BACKEND only");
            return USAGE;
        }
    };
    let sources = flags.sources();
    let root = flags.root(&sources, ".");
    let ignore = match flags.ignore(&sources, &root) {
        Ok(ignore) => ignore,
        Err(code) => return code,
    };
    let options = build::Options {
        verbose: flags.verbose,
        no_connected: flags.no_connected,
        out_dir: flags.output.as_deref().map(Path::new),
        ignore: ignore.as_ref(),
        log: flags.log,
        hints: flags.verbose,
        clean: flags.clean,
        keep_written: false,
    };
    let mut out = io::stdout();
    let ok = run::run(
        &sources,
        &root,
        library,
        backend,
        options,
        &mut out,
        &mut io::stderr(),
    );
    finish(flags.log, "Run", ok)
}

/// `temper init [-o DIR]`.
fn init_command(args: &[String]) -> u8 {
    let flags = match parse("init", args, &["output-directory"], 0) {
        Ok(flags) => flags,
        Err(code) => return code,
    };
    let dir = flags.output.as_deref().unwrap_or(".");
    match init::init(Path::new(dir)) {
        Ok(made) => {
            println!(
                "Initialized new Temper project \"{}\" in {}",
                made.name,
                slashed_path(&made.dir)
            );
            0
        }
        Err(why) => {
            eprintln!("{why}");
            eprintln!("Init failed");
            FAILED
        }
    }
}

/// `temper fmt [--check] [--ignorefile FILE] [PATH]...`: formats each
/// `.temper` and `.temper.md` file named or under a directory named (the
/// current one by default), in place (writing only those that change,
/// each whole or not at all, [`replace_file`]), or with `--check` lists
/// the ones that would change, then says how many it checked. Under a
/// directory, what `--ignorefile`'s file lists is skipped too, with the
/// last word, as for `build`, and so is a directory named that it lists.
/// Each file counts once, however often it's named. Exits with 1 when a
/// file couldn't be read (or its name, not UTF-8), parsed, formatted (a
/// bug, which costs only that file) or written, or with `--check`, when
/// one needs formatting (or the list's reader stopped reading).
fn fmt_command(args: &[String]) -> u8 {
    let flags = match parse("fmt", args, &["check", "ignorefile"], usize::MAX) {
        Ok(flags) => flags,
        Err(code) => return code,
    };
    let sources = Sources::standard();
    // An ignore file that can't be read is an error, whatever's named.
    if let Err(code) = flags.ignore(&sources, ".") {
        return code;
    }
    let paths = if flags.positional.is_empty() {
        vec![".".to_string()]
    } else {
        flags.positional.clone()
    };
    let mut files = Vec::new();
    let mut failed = false;
    for path in &paths {
        let path = Path::new(path);
        if path.is_dir() {
            let root = path.to_string_lossy();
            if let Some(file) = &flags.ignorefile {
                match project::ignore_file_lists(&sources, file, &root) {
                    Ok(true) => continue,
                    Ok(false) => {}
                    Err(why) => {
                        eprintln!("temper: --ignorefile {why}");
                        return FAILED;
                    }
                }
            }
            let extra = match flags.ignore(&sources, &root) {
                Ok(extra) => extra,
                Err(code) => return code,
            };
            let mut walk = Walk {
                sources: &sources,
                ignores: project::ignores_above(&sources, &root),
                extra: extra.as_ref(),
                files: &mut files,
            };
            failed |= !walk.temper_files(path, &project::scan_start(&root));
        } else if file_kind(path).is_some() || !path.exists() {
            files.push(path.to_path_buf());
        } else {
            eprintln!(
                "temper fmt: {} isn't a .temper or .temper.md file",
                slashed_path(path)
            );
            return USAGE;
        }
    }
    // Each file once, however often it's named.
    let mut seen = std::collections::HashSet::new();
    files.retain(|f| seen.insert(std::fs::canonicalize(f).unwrap_or_else(|_| f.clone())));
    let mut stdout = std::io::stdout().lock();
    let mut unformatted = 0;
    for file in &files {
        let kind = file_kind(file).unwrap_or(temper_syntax::lex::SourceKind::Standalone);
        let text = match std::fs::read_to_string(file) {
            Ok(text) => text,
            Err(why) => {
                let why = match why.kind() {
                    std::io::ErrorKind::InvalidData => "isn't UTF-8 text".to_string(),
                    _ => why.to_string(),
                };
                eprintln!("temper fmt: {}: {why}", slashed_path(file));
                failed = true;
                continue;
            }
        };
        // A panic, a bug in the formatter, costs only this file, reported
        // below, not also by the default hook.
        let hook = std::panic::take_hook();
        std::panic::set_hook(Box::new(|_| {}));
        let formatted = std::panic::catch_unwind(|| {
            #[cfg(debug_assertions)]
            if let Ok(marker) = std::env::var("TEMPER_TEST_FMT_PANIC_ON")
                && !marker.is_empty()
                && text.contains(&marker)
            {
                panic!("test hook: {marker}");
            }
            temper_syntax::fmt::format(&text, kind)
        });
        std::panic::set_hook(hook);
        let formatted = match formatted {
            Ok(formatted) => formatted,
            Err(payload) => {
                let why = (payload.downcast_ref::<&str>().map(|s| s.to_string()))
                    .or_else(|| payload.downcast_ref::<String>().cloned())
                    .unwrap_or_default();
                eprintln!(
                    "temper fmt: {}: internal error (a bug in temper fmt, not in your code): \
                     {why}; left as written",
                    slashed_path(file)
                );
                failed = true;
                continue;
            }
        };
        match formatted {
            Ok(formatted) if formatted == text => {}
            Ok(_) if flags.check => {
                unformatted += 1;
                // A reader that stopped, as `head` does, needs no more.
                if writeln!(stdout, "{}", slashed_path(file)).is_err() {
                    return FAILED;
                }
                failed = true;
            }
            Ok(formatted) => {
                if let Err(why) = replace_file(file, &formatted) {
                    eprintln!("temper fmt: {}: {why}", slashed_path(file));
                    failed = true;
                }
            }
            Err(why) => {
                eprintln!("temper fmt: {}: {why}", slashed_path(file));
                failed = true;
            }
        }
    }
    if flags.check {
        let s = if files.len() == 1 { "" } else { "s" };
        eprintln!(
            "temper fmt: {} file{s} checked, {unformatted} need formatting",
            files.len()
        );
    }
    if failed { FAILED } else { 0 }
}

/// A Temper source file's kind, by its name ([`project::file_kind`]).
fn file_kind(path: &Path) -> Option<temper_syntax::lex::SourceKind> {
    project::file_kind(&path.file_name()?.to_string_lossy())
}

/// Replaces a file's text whole or not at all: writes a new file beside
/// it (hidden, so no walk takes it for a source, and named by process and
/// time, so one left behind doesn't block the next run), with its
/// permissions, set before anything's written (and on Unix, made private
/// to start with), syncs it, and renames it over the file, removing it if
/// any step fails. The original stays intact if the disk fills up or the
/// process is killed (which may leave the new file behind). A read-only
/// file is an error, as writing it would be. A link names the file it
/// links to, which is replaced, the link kept. A file with other hard
/// links, or another owner or group than a new file gets (Unix), or in a
/// directory where no file can be added, is written in place, as a new
/// file would split the links, take the file over, or can't be made. On
/// Windows, the file's own access control lists aren't kept (best
/// effort), and `rename` fails if another program has it open without
/// sharing deletes.
fn replace_file(path: &Path, text: &str) -> io::Result<()> {
    use std::fs;
    let target = if fs::symlink_metadata(path)?.file_type().is_symlink() {
        fs::canonicalize(path)?
    } else {
        path.to_path_buf()
    };
    let metadata = fs::metadata(&target)?;
    if metadata.permissions().readonly() {
        return Err(io::Error::new(
            io::ErrorKind::PermissionDenied,
            "read-only file",
        ));
    }
    #[cfg(unix)]
    use std::os::unix::fs::MetadataExt;
    #[cfg(unix)]
    if metadata.nlink() > 1 {
        return fs::write(&target, text);
    }
    let dir = (target.parent())
        .filter(|d| !d.as_os_str().is_empty())
        .unwrap_or(Path::new("."));
    let name = target.file_name().unwrap_or_default().to_string_lossy();
    let time = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap_or_default()
        .as_nanos();
    let temp = dir.join(format!(".{name}.{}.{time}.fmt-new", std::process::id()));
    let mut options = fs::File::options();
    options.write(true).create_new(true);
    #[cfg(unix)]
    std::os::unix::fs::OpenOptionsExt::mode(&mut options, 0o600);
    let mut file = match options.open(&temp) {
        Ok(file) => file,
        Err(why) if why.kind() == io::ErrorKind::PermissionDenied => {
            return fs::write(&target, text);
        }
        Err(why) => return Err(why),
    };
    #[cfg(unix)]
    if !(file.metadata()).is_ok_and(|m| (m.uid(), m.gid()) == (metadata.uid(), metadata.gid())) {
        drop(file);
        let _ = fs::remove_file(&temp);
        return fs::write(&target, text);
    }
    let written = file
        .set_permissions(metadata.permissions())
        .and_then(|()| file.write_all(text.as_bytes()))
        .and_then(|()| file.sync_all());
    drop(file);
    let replaced = written.and_then(|()| fs::rename(&temp, &target));
    if replaced.is_err() {
        let _ = fs::remove_file(&temp);
    }
    // The rename itself, durable too (best effort).
    #[cfg(unix)]
    if replaced.is_ok() {
        let _ = fs::File::open(dir).and_then(|d| d.sync_all());
    }
    replaced
}

/// A walk for `temper fmt`'s files: the ignore files that apply where it
/// is, outermost first (those above where it started, up to its git
/// repository's root, as for `build`), then `extra`, `--ignorefile`'s,
/// which has the last word; and the files found.
struct Walk<'a> {
    sources: &'a Sources,
    ignores: Vec<IgnoreFile>,
    extra: Option<&'a IgnoreFile>,
    files: &'a mut Vec<std::path::PathBuf>,
}

impl Walk<'_> {
    /// Adds the Temper source files under `dir`, in order, skipping
    /// `temper.out`, `temper.keep`, hidden directories, and what the
    /// ignore files list, as finding libraries does, symbolic links, to
    /// files and directories alike, so it never writes outside the
    /// directory named, and other entries that aren't regular files (a
    /// named pipe would block its read); false if a directory couldn't be
    /// read. `scanned` names `dir` as the ignore files see it
    /// ([`project::scan_start`]).
    fn temper_files(&mut self, dir: &Path, scanned: &str) -> bool {
        let read = match std::fs::read_dir(dir) {
            Ok(entries) => entries,
            Err(why) => {
                eprintln!("temper fmt: {}: {why}", slashed_path(dir));
                return false;
            }
        };
        // Its regular files and directories (not links, pipes or
        // devices), with whether each is a directory; a source or
        // directory whose name isn't UTF-8 is an error.
        let mut ok = true;
        let mut entries: Vec<Entry> = (read.filter_map(Result::ok))
            .filter_map(|e| {
                let kind = (e.file_type().ok()).filter(|t| t.is_file() || t.is_dir())?;
                let is_dir = kind.is_dir();
                match e.file_name().into_string() {
                    Ok(name) => Some(Entry { name, is_dir }),
                    Err(name) => {
                        let lossy = name.to_string_lossy();
                        let wanted = match is_dir {
                            true => project::scanned_dir(&lossy),
                            false => project::is_source(&lossy),
                        };
                        if wanted {
                            let path = dir.join(&name);
                            eprintln!(
                                "temper fmt: {}: a name that isn't UTF-8",
                                slashed_path(&path)
                            );
                            ok = false;
                        }
                        None
                    }
                }
            })
            .collect();
        entries.sort_by(|a, b| a.name.cmp(&b.name));
        let own = self.ignores.len();
        let dir_text = dir.to_string_lossy();
        (self.ignores).extend(project::dir_ignores(
            self.sources,
            &dir_text,
            scanned,
            &entries,
        ));
        for Entry { name, is_dir } in entries {
            let relative = match scanned {
                "" => name.clone(),
                _ => format!("{scanned}/{name}"),
            };
            if project::skipped(&self.ignores, self.extra, &relative, is_dir) {
                continue;
            }
            let path = dir.join(&name);
            if is_dir {
                if project::scanned_dir(&name) {
                    ok &= self.temper_files(&path, &relative);
                }
            } else if project::is_source(&name) {
                self.files.push(path);
            }
        }
        self.ignores.truncate(own);
        ok
    }
}

/// `temper serve` or `temper lsp`: a language server on stdin and
/// stdout.
fn serve(name: &str, args: &[String]) -> u8 {
    let flags = match parse(name, args, &["std", "port", "tokens"], 0) {
        Ok(flags) => flags,
        Err(code) => return code,
    };
    if let Some(tokens) = &flags.tokens
        && !["add", "full", "none"].contains(&tokens.as_str())
    {
        eprintln!("temper {name}: --tokens is add, full, or none, not {tokens}");
        return USAGE;
    }
    if let Some(port) = &flags.port {
        eprintln!(
            "temper {name}: temper serves the language server over standard input and \
             output, not a TCP port; run `temper {name}` without --port {port}, with the \
             client talking over stdio."
        );
        return NOT_YET_CODE;
    }
    // Configs may use every backend's config class, as `temper build`'s.
    temper_lsp::serve(
        io::stdin(),
        io::stdout().lock(),
        flags.std_dir,
        registry().config_classes(),
    )
}

/// `temper version`: its version and the commit it was built from, with
/// a mark where the tree had changes: `temper 0.7.0-alpha.0.123
/// (3f2b063, modified)`.
fn version(args: &[String]) -> u8 {
    if let Err(code) = parse("version", args, &[], 0) {
        return code;
    }
    println!("temper {}", temper_driver::version::describe());
    0
}

/// `temper license` and `licenses`, which print a text.
fn about(name: &str, args: &[String], text: &str) -> u8 {
    if let Err(code) = parse(name, args, &[], 0) {
        return code;
    }
    print!("{text}");
    0
}

/// `temper help [COMMAND]`.
fn help_command(args: &[String]) -> u8 {
    match args {
        [] => {
            print!("{}", help::overview());
            0
        }
        [name] => match help::command(name) {
            Some(text) => {
                print!("{text}");
                0
            }
            None => {
                eprintln!("temper help: no command {name}");
                eprint!("{}", help::overview());
                USAGE
            }
        },
        _ => {
            eprintln!("temper help: one command at a time");
            USAGE
        }
    }
}

/// The third-party crates built into tempest and their licenses, which
/// `tests/licenses.rs` keeps current from Cargo's metadata.
const LICENSES: &str = include_str!("licenses.txt");

/// Tempest's copyright and licenses, as Kotlin's `temper license` prints
/// Temper's: each of the repository's legal files under a heading, with
/// NOTICE, which lists the third-party material in tempest's sources.
fn license_text() -> String {
    let files = [
        ("COPYRIGHT", include_str!("../../../COPYRIGHT")),
        ("NOTICE", include_str!("../../../NOTICE")),
        ("LICENSE-APACHE", include_str!("../../../LICENSE-APACHE")),
        ("LICENSE-MIT", include_str!("../../../LICENSE-MIT")),
        (
            "LICENSE-CC-BY-SA-4.0",
            include_str!("../../../LICENSE-CC-BY-SA-4.0"),
        ),
    ];
    let mut out = String::new();
    for (name, text) in files {
        if !out.is_empty() {
            out.push_str("\n\n");
        }
        out.push_str(&heading(name));
        out.push_str(text);
    }
    out
}

/// A name in a box of dashes, as Kotlin's license files head each part.
pub fn heading(name: &str) -> String {
    let text = format!("--- {name} ---");
    let line = "-".repeat(text.chars().count());
    format!("{line}\n{text}\n{line}\n")
}
