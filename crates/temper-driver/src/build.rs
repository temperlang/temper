//! `temper build`: every library under a work root, translated by each
//! backend asked for, written to `temper.out` as Kotlin Temper's `temper
//! build` lays it out.
//!
//! - **Libraries** are found as `temper build` finds them
//!   ([`temper_frontend::project`]): each directory with a
//!   `config.temper.md`, named by its config, and two of one name are an
//!   error. A library may import another by its name
//!   (`import("other-lib/sub")`); its modules then settle with the
//!   importer's, and what it uses of them becomes a `uses` section of its
//!   tmpl, with the other library's version, which its package files
//!   name as a dependency. So does what it uses of std, as `temper-std`,
//!   whose names come from std's own naming, as std's modules that build
//!   as a library ([`temper_frontend::stdlib::program`]) give them; std's
//!   output is written beside the libraries that use it, as Kotlin's.
//! - **Output:** `temper.out/BACKEND/LIBRARY/…` (or `DIR/BACKEND/…`
//!   with `-o DIR`, [`Options::out_dir`]), each backend's layout as
//!   Kotlin's, with the package files it writes (`pyproject.toml`,
//!   `Cargo.toml`, `package.json`, `pom.xml`, the `.csproj`s, and the
//!   rockspec), and the backend's runtime beside the libraries, as
//!   `temper.out/BACKEND/temper-core`, as Kotlin copies it. Only files
//!   whose text changed are written, and what Temper no longer
//!   generates is removed, by a manifest of what it wrote
//!   ([`crate::manifest`]); files it never wrote are left alone.
//!   C++ also gets a `CMakeLists.txt` per library, which Kotlin doesn't
//!   write.
//! - **Backends:** those `-b` names, or else Kotlin's defaults that
//!   tempest has ([`crate::Registry::defaults`]; Kotlin's `data` isn't
//!   one of tempest's, and `cpp`, as in Kotlin, is only built when asked
//!   for).
//! - **Host code:** a library's files that aren't Temper go with its
//!   program ([`temper_tmpl::host`]), for each backend to take those with
//!   its extensions; `--no-connected` ([`Options::no_connected`]) has
//!   every backend use Temper implementations instead, wherever there are
//!   any.
//! - **Errors** don't stop a library: as Kotlin's `temper build` does, it
//!   reports each, then translates and writes the library anyway, each
//!   error failing where it runs, as `bubble()` does (tmpl's `Error`), so
//!   its good parts work in every language. [`Built::errors`] counts
//!   them, and `temper build` exits with 1 when there are any.
//! - **What isn't covered yet** fails that library, with the first reason
//!   on a line of its own (`LIBRARY: BACKEND: why`), and the build goes on
//!   with the others. With `--verbose`, every gap in tmpl's translation
//!   comes first, one per line (`LIBRARY: not yet in tmpl: …`), from
//!   [`temper_frontend::to_tmpl::gaps`].
//! - **Reports** are text, or with `--logformat json`
//!   ([`Options::log`]), a JSON record per line ([`temper_frontend::log`]).

use crate::manifest::Writer;
use crate::{checked, interface, sources_prefix, translate, uses_std};
use std::io::Write;
use std::path::Path;
use temper_bundle::Files;
use temper_frontend::ignore::IgnoreFile;
use temper_frontend::library_cache::LibraryCache;
use temper_frontend::library_tests::{Reported, libraries_to_test, problem};
use temper_frontend::log::{LogFormat, record};
use temper_frontend::project::{LibrarySources, library_of};
use temper_frontend::settle::Settled;
use temper_frontend::sources::Sources;
use temper_frontend::stdlib::StdProgramError;
use temper_frontend::timings;
use temper_frontend::to_tmpl::gaps;
use temper_os::path::slashed_path;
use temper_tmpl::Tested;
use temper_tmpl::host::HostFile;
use temper_tmpl::naming::Interface;
use temper_tmpl::{Backend, Program};

/// How to build.
#[derive(Clone, Copy, Debug, Default)]
pub struct Options<'a> {
    /// Says what was written.
    pub verbose: bool,
    /// Uses connected functions' and classes' Temper implementations
    /// wherever there are any, rather than host code, as Kotlin's
    /// `--no-connected`.
    pub no_connected: bool,
    /// Where to write each backend's directory, in place of the work
    /// root's `temper.out` (`-o`).
    pub out_dir: Option<&'a Path>,
    /// An ignore file with the last word (`--ignorefile`).
    pub ignore: Option<&'a IgnoreFile>,
    /// Text, or JSON records (`--logformat`).
    pub log: LogFormat,
    /// Reports hints, not only warnings and errors (`-v`).
    pub hints: bool,
    /// For `temper test` and `temper run`: removes the backend's build
    /// directories ([`temper_tmpl::Tools::build_dirs`]) before writing
    /// any code, so everything builds afresh (`--clean`), not only what
    /// changed.
    pub clean: bool,
    /// Keeps what's written for every library, in [`Built::written`], as
    /// `temper bundle` needs it. (What's read is kept by the sources:
    /// [`Sources::keeping_reads`].)
    pub keep_written: bool,
}

impl Options<'_> {
    /// Where a build under `root` writes each backend's directory.
    pub fn out(&self, root: &str) -> std::path::PathBuf {
        match self.out_dir {
            Some(dir) => dir.to_path_buf(),
            None => Path::new(root).join("temper.out"),
        }
    }
}

/// What a build did: each library's result per backend.
pub struct Built {
    /// Each library, backend, and why it failed, if it did.
    pub results: Vec<(String, &'static str, Result<(), String>)>,
    /// Each library, with how many tests it has: those that didn't reach
    /// tmpl too, which count as not run, as long as it settled.
    pub tests: Vec<(String, usize)>,
    /// Each library with errors in its own files, and how many, whether
    /// or not it built.
    pub errors: Vec<(String, usize)>,
    /// What each library's config says, by its name.
    pub metadata: Vec<(String, temper_tmpl::Metadata)>,
    /// The libraries each library that reached tmpl uses, by its name.
    pub uses: Vec<(String, Vec<String>)>,
    /// Each library that reached tmpl, with its root and the files of its
    /// that were read, as read: its config, its sources, its host code,
    /// and its ignore files, by their paths from its root. Empty unless
    /// `sources` keeps what's read ([`Sources::keeping_reads`]).
    pub read: Vec<(String, String, Files)>,
    /// What was written for each library and backend, by paths from the
    /// library's directory in `temper.out/BACKEND`, as written; empty
    /// without [`Options::keep_written`].
    pub written: Vec<(String, &'static str, Files)>,
}

impl Built {
    /// A library that built, for a backend's tools, with what its config
    /// says.
    pub fn tested(&self, name: &str, tests: usize) -> Tested {
        let metadata = (self.metadata.iter())
            .find(|(n, _)| n == name)
            .map(|(_, m)| m.clone())
            .unwrap_or_default();
        let uses = (self.uses.iter())
            .find(|(n, _)| n == name)
            .map(|(_, u)| u.clone())
            .unwrap_or_default();
        Tested {
            name: name.to_string(),
            tests,
            metadata,
            uses,
        }
    }
}

impl Built {
    /// Whether every library built for every backend, without errors.
    pub fn ok(&self) -> bool {
        self.errors.is_empty() && self.results.iter().all(|(_, _, r)| r.is_ok())
    }
}

/// Builds the libraries under a work root for the backends given,
/// writing to `ROOT/temper.out` (or `options.out_dir`), and diagnostics
/// and failures to `err`, and with `verbose`, what was written to `out`.
/// `None` if there's no library, or two share a name.
pub fn build(
    sources: &Sources,
    root: &str,
    backends: &[&Backend],
    options: Options,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Option<Built> {
    // Configs may use every backend's config class, not only those of the
    // backends built for.
    let classes = crate::Registry::built_in().config_classes();
    let libraries = libraries_to_test(
        sources,
        root,
        options.ignore,
        None,
        &classes,
        options.log,
        err,
    )?;
    let temper_out = options.out(root);
    let mut results = Vec::new();
    let mut programs = Vec::new();
    let mut tests = Vec::new();
    let mut reported = Reported::new(options.hints);
    let mut cache = LibraryCache::new();
    for library in &libraries {
        let name = &library.config.name;
        let _name = timings::library(name);
        let built = cache.with_settled(sources, library, &libraries, |settled| {
            program(
                sources,
                settled,
                library,
                &libraries,
                options,
                &mut reported,
                err,
            )
        });
        match built.map_err(|e| (e, 0)).and_then(|built| built) {
            Ok(program) => {
                let count = program.modules.iter().map(|m| m.tests.len()).sum();
                tests.push((name.clone(), count));
                programs.push((library, program));
            }
            Err((why, count)) => {
                tests.push((name.clone(), count));
                for &backend in backends {
                    results.push((name.clone(), backend.name, Err(why.clone())));
                }
            }
        }
    }
    // Each library after those it uses, so each backend names it with
    // their interfaces (docs/internals/tmpl/names.md, "Across libraries and
    // backends").
    let order = dependency_order(&programs);
    // std, as a library of its own, named by each backend before the
    // libraries that use it.
    let std = match programs.iter().any(|(_, p)| uses_std(p)) {
        true => match temper_frontend::stdlib::program_in(&mut cache, sources, &libraries) {
            Ok(std) => Some(std),
            Err(StdProgramError::Unreadable(why)) => {
                problem(options.log, err, "LibraryUnreadable", &why, &[]);
                None
            }
            Err(StdProgramError::NotYet(why)) => {
                let text = format!("std: {why}");
                problem(
                    options.log,
                    err,
                    "StdFailed",
                    &text,
                    &[why.to_string().into()],
                );
                None
            }
        },
        false => None,
    };
    let mut written = Written::new(options.keep_written);
    // Translating needs only the programs.
    drop(cache);
    for &backend in backends {
        let dir = temper_out.join(backend.name);
        // Before any code's written, so no generated file goes with them.
        // Not in wasm, which runs no tools and so has no build dirs.
        #[cfg(any(unix, windows))]
        if let (true, Some(tools)) = (options.clean, backend.tools) {
            temper_tmpl::tools::remove_build_dirs(&dir, tools.build_dirs);
        }
        let mut writer = Writer::open(&dir);
        let mut interfaces: Vec<Interface> = Vec::new();
        // Timed as std's, but for each library's below ([`timings`]).
        let _std = timings::library("std");
        if let Some(std) = &std {
            interfaces.push(interface(std, backend));
        }
        // std's output beside the libraries, which their tests and
        // imports of std's modules need, as `temper.out/BACKEND/std`, as
        // Kotlin's.
        if let Some(std) = &std {
            let result = translate(std, backend, None).and_then(|files| {
                let files: Vec<(String, String)> = (files.into_iter())
                    .map(|(path, text)| {
                        let rest = path.split_once('/').map_or(path.as_str(), |(_, r)| r);
                        (format!("std/{rest}"), text)
                    })
                    .collect();
                writer.library("std", &files)
            });
            if let Err(why) = result {
                results.push(("std".into(), backend.name, Err(why)));
            }
        }
        for &i in &order {
            let (library, program) = &mut programs[i];
            let name = &library.config.name;
            let _name = timings::library(name);
            program.interfaces = interfaces.clone();
            interfaces.push(interface(program, backend));
            // Source maps lead back to the sources' directory.
            let maps = sources_prefix(
                &dir.join(&program.library.name),
                &format!("{}/x", library.root),
            );
            let result = translate(program, backend, Some(&maps)).and_then(|files| {
                writer.library(name, &files)?;
                written.add(name, backend.name, &files);
                Ok(())
            });
            if result.is_ok() && options.verbose {
                let _ = writeln!(out, "Wrote {}", slashed_path(&dir.join(name)));
            }
            results.push((name.clone(), backend.name, result));
        }
        if let Err(why) = write_runtime(&mut writer, backend) {
            results.push(("temper-core".into(), backend.name, Err(why)));
        }
        let edited = (writer.edited.iter()).map(|p| (p, "regenerated", "GeneratedFileEdited"));
        let kept = (writer.kept.iter())
            .map(|p| (p, "kept, though no longer generated", "GeneratedFileKept"));
        for (path, what, kind) in edited.chain(kept) {
            let path = slashed_path(path);
            let text = format!("{path} was edited; {what}");
            let _ = match options.log {
                LogFormat::Text => writeln!(err, "{text}"),
                LogFormat::Json => writeln!(
                    err,
                    "{}",
                    record("warning", kind, None, &[path.into()], &text)
                ),
            };
        }
        writer.finish();
    }
    for (library, backend, result) in &results {
        if let Err(why) = result {
            let text = format!("{library}: {backend}: {why}");
            let values = [
                library.as_str().into(),
                (*backend).into(),
                why.as_str().into(),
            ];
            problem(options.log, err, "NotBuilt", &text, &values);
        }
    }
    let errors = reported.errors;
    // Each error has a record of its own in JSON.
    if options.log == LogFormat::Text {
        for (library, count) in &errors {
            let _ = writeln!(err, "{library}: {}", error_count(*count));
        }
    }
    let uses = (programs.iter())
        .map(|(l, p)| {
            let names = p
                .dependencies()
                .iter()
                .map(|(n, _)| n.to_string())
                .collect();
            (l.config.name.clone(), names)
        })
        .collect();
    let metadata = (libraries.iter())
        .map(|l| (l.config.name.clone(), l.config.metadata()))
        .collect();
    let read = read_by_library(&sources.snapshot(), &libraries, &programs);
    Some(Built {
        results,
        tests,
        errors,
        metadata,
        uses,
        read,
        written: written.into_vec(),
    })
}

/// "1 error" or "N errors".
pub fn error_count(count: usize) -> String {
    match count {
        1 => "1 error".into(),
        n => format!("{n} errors"),
    }
}

/// The programs' indexes, each after those of the libraries it uses,
/// else in the order found.
fn dependency_order(programs: &[(&LibrarySources, Program)]) -> Vec<usize> {
    let mut order: Vec<usize> = Vec::new();
    while order.len() < programs.len() {
        let before = order.len();
        for (i, (_, program)) in programs.iter().enumerate() {
            if order.contains(&i) {
                continue;
            }
            let ready = program.dependencies().iter().all(|(name, _)| {
                (programs.iter().enumerate())
                    .all(|(j, (l, _))| l.config.name != *name || order.contains(&j))
            });
            if ready {
                order.push(i);
            }
        }
        if order.len() == before {
            // A cycle, which imports rule out: the rest as found.
            let rest: Vec<usize> = (0..programs.len()).filter(|i| !order.contains(i)).collect();
            order.extend(rest);
        }
    }
    order
}

/// A settled library's program in tmpl, with its config's version, or
/// why there isn't one: what tmpl doesn't cover yet. Its diagnostics go
/// to `err`, those not yet reported, as those of a library it imports
/// may have been, counted in `reported` under the library they're in;
/// its errors become tmpl's `Error`s, which fail where they run.
fn program(
    sources: &Sources,
    settled: &Settled,
    library: &LibrarySources,
    all: &[LibrarySources],
    options: Options,
    reported: &mut Reported,
    err: &mut dyn Write,
) -> Result<Program, (String, usize)> {
    // Its tests, which count where it fails, as not run.
    let count = settled.modules.iter().map(|m| m.test_cases.len()).sum();
    let diagnostics = reported.new_diagnostics(settled, library, all, options.log);
    let _ = err.write_all(diagnostics.as_bytes());
    // The libraries it imports, named when it fails, which may be why.
    let used: Vec<&str> = (settled.modules.iter())
        .filter_map(|m| library_of(all, &settled.library.modules[m.id.0 as usize].dir))
        .filter(|l| l.root != library.root)
        .map(|l| l.config.name.as_str())
        .collect();
    let translated = checked(settled, &library.config.name);
    // With `--verbose`, every gap, not only the first.
    if translated.is_err() && options.verbose {
        for gap in gaps(settled, &library.config.name) {
            let text = format!("{}: {gap}", library.config.name);
            let values = [library.config.name.as_str().into(), gap.to_string().into()];
            problem(options.log, err, "NotYetInTmpl", &text, &values);
        }
    }
    let mut program = translated.map_err(|e| {
        let why = if used.is_empty() {
            e
        } else {
            format!("{e} (it imports {})", used.join(", "))
        };
        (why, count)
    })?;
    if let Some(version) = library.config.get("version") {
        program.library.version = version.to_string();
    }
    // The libraries it uses take their configs' versions, for package
    // files' dependencies.
    // Their configs' metadata, and its own, for package files and each
    // backend's names for them.
    program.metadata = vec![(library.config.name.clone(), library.config.metadata())];
    for uses in &mut program.uses {
        let name = program.decls.get(uses.decl).name;
        let name = program.strings.get(name);
        let config = all.iter().find(|l| l.config.name == name);
        if let Some(version) = config.and_then(|l| l.config.get("version")) {
            uses.version = version.to_string();
        }
        if let Some(config) = config {
            program
                .metadata
                .push((name.to_string(), config.config.metadata()));
        }
    }
    // Its host code, by paths relative to its root.
    program.host.no_connected = options.no_connected;
    for path in &library.host_files {
        let text = (sources.read(path)).map_err(|e| (format!("{path}: {e}"), count))?;
        let rel = (path.strip_prefix(&library.root))
            .unwrap_or(path)
            .trim_start_matches('/');
        program.host.files.push(HostFile {
            path: rel.to_string(),
            text: text.into_owned(),
        });
    }
    Ok(program)
}

/// Where what's written is kept, for `temper bundle`, or nowhere: every
/// library's files for every backend are offered as written, and
/// offering where nothing's kept does nothing, so what's kept is all
/// that was written.
struct Written(Option<Vec<(String, &'static str, Files)>>);

impl Written {
    fn new(keep: bool) -> Written {
        Written(keep.then(Vec::new))
    }

    /// A library's files, by paths that start with its directory's
    /// name, as [`translate`] gives them; kept by paths from it.
    fn add(&mut self, library: &str, backend: &'static str, files: &[(String, String)]) {
        if let Some(kept) = &mut self.0 {
            let files: Files = (files.iter())
                .map(|(path, text)| {
                    let rest = path.split_once('/').map_or(path.as_str(), |(_, r)| r);
                    (rest.to_string(), text.as_bytes().to_vec())
                })
                .collect();
            kept.push((library.to_string(), backend, files));
        }
    }

    fn into_vec(self) -> Vec<(String, &'static str, Files)> {
        self.0.unwrap_or_default()
    }
}

/// The files read, from [`Sources::snapshot`], of each library that
/// reached tmpl, by its name and root: those whose directory it holds
/// and no library inside it does.
fn read_by_library(
    snapshot: &std::collections::BTreeMap<String, String>,
    libraries: &[LibrarySources],
    programs: &[(&LibrarySources, Program)],
) -> Vec<(String, String, Files)> {
    let mut read: Vec<(String, String, Files)> = (programs.iter())
        .map(|(l, _)| (l.config.name.clone(), l.root.clone(), Files::new()))
        .collect();
    for (path, text) in snapshot {
        let dir = path.rsplit_once('/').map_or("", |(dir, _)| dir);
        let Some(owner) = library_of(libraries, dir) else {
            continue;
        };
        if let Some((_, root, files)) = read.iter_mut().find(|(_, r, _)| *r == owner.root) {
            files.insert(under(root, path), text.as_bytes().to_vec());
        }
    }
    read.retain(|(_, _, files)| !files.is_empty());
    read
}

/// `path` from `root`, `/`-separated, without `.` components: by whole
/// components, so a root of `.` doesn't take the dot off `.temperignore`,
/// and `./a` and `a` are one file.
fn under(root: &str, path: &str) -> String {
    let rel = Path::new(path)
        .strip_prefix(root)
        .unwrap_or(Path::new(path));
    let parts: Vec<String> = (rel.components())
        .filter(|c| !matches!(c, std::path::Component::CurDir))
        .map(|c| c.as_os_str().to_string_lossy().into_owned())
        .collect();
    parts.join("/")
}

/// Writes a backend's runtime as `temper-core` in its directory, as
/// Kotlin does, naming the build's version.
fn write_runtime(writer: &mut Writer, backend: &temper_tmpl::Backend) -> Result<(), String> {
    let version = temper_tmpl::version::current();
    let files =
        temper_tmpl::version::fill_runtime(backend.runtime, backend.runtime_version, version);
    let pairs: Vec<(String, String)> = (files.into_iter())
        .map(|(p, t)| (format!("temper-core/{p}"), t))
        .collect();
    writer.library("temper-core", &pairs)
}

#[cfg(test)]
mod tests {
    use super::under;

    #[test]
    fn paths_from_the_root_by_whole_components() {
        assert_eq!(under(".", ".temperignore"), ".temperignore");
        assert_eq!(under(".", "./.temperignore"), ".temperignore");
        assert_eq!(under("src", "src/.temperignore"), ".temperignore");
        assert_eq!(under("src", "src/lib/a.temper.md"), "lib/a.temper.md");
        assert_eq!(under("/w/src", "/w/src/./a.temper.md"), "a.temper.md");
    }
}
