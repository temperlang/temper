//! Temper's std library, built in, so that the binaries and the wasm build
//! import `std/…` modules with nothing shipped beside them. The sources
//! are the repository's `lib/std/`; a test checks that
//! [`FILES`] lists every file there.
//!
//! Built-in std files' paths start with [`DIR`], as
//! `-std-/json/json.temper.md`, which no library's own files are likely
//! to share. [`Sources`](crate::sources::Sources) serves them there, or
//! mounts a directory there instead, for testing against another copy.

/// The directory that built-in std modules' paths start with.
pub const DIR: &str = "-std-";

/// Each std source, by path from std's root, with its text.
pub const FILES: &[(&str, &str)] = &[
    (
        "collections/collections.temper.md",
        include_str!("../../../lib/std/collections/collections.temper.md"),
    ),
    (
        "config.temper.md",
        include_str!("../../../lib/std/config.temper.md"),
    ),
    (
        "json/json.temper.md",
        include_str!("../../../lib/std/json/json.temper.md"),
    ),
    (
        "net/net.temper.md",
        include_str!("../../../lib/std/net/net.temper.md"),
    ),
    (
        "random/random.temper.md",
        include_str!("../../../lib/std/random/random.temper.md"),
    ),
    (
        "regex/regex.temper.md",
        include_str!("../../../lib/std/regex/regex.temper.md"),
    ),
    (
        "temporal/temporal.temper.md",
        include_str!("../../../lib/std/temporal/temporal.temper.md"),
    ),
    (
        "testing/testing.temper.md",
        include_str!("../../../lib/std/testing/testing.temper.md"),
    ),
];

/// std's modules that build as a library of its own, in the order they
/// run (notes/tmpl/modules.md, "std as a library"); `temporal`'s `Date` is
/// a connected class, which backends may connect to a type of their own,
/// as `collections`' `Queue` and `BitVector` are, and `net`'s
/// `NetResponse` is a connected interface; its `sendRequest`, a connected
/// function with no Temper body, is each backend's own.
pub const MODULES: [&str; 7] = [
    "testing",
    "regex",
    "json",
    "temporal",
    "net",
    "collections",
    "random",
];

/// Names that were core's and are std's now, or are std's and may be
/// written without their import: each with the name std exports and the
/// module that does, for an undeclared name's error to say the import
/// to add. Keyed on the undeclared name, so none is reserved: a library
/// may declare its own `Deque`. The old names (`Deque`, `DenseBitVector`)
/// are a migration aid: drop them after the release that follows the
/// switch from Kotlin Temper.
const MOVED: [(&str, &str, &str); 4] = [
    ("BitVector", "BitVector", "collections"),
    ("DenseBitVector", "BitVector", "collections"),
    ("Deque", "Queue", "collections"),
    ("Queue", "Queue", "collections"),
];

/// What to add for an undeclared name that std exports, or core did
/// before std did, as `Deque`: the hint after "has not been declared".
pub fn import_hint(name: &str) -> Option<String> {
    let &(_, export, module) = MOVED.iter().find(|&&(n, _, _)| n == name)?;
    let import = format!("add `let {{ {export} }} = import(\"std/{module}\");`");
    Some(if export == name {
        format!("it's in std: {import}")
    } else {
        format!("it's std's {export} now: {import}")
    })
}

/// What std's module at `path` exports now under a name it, or core,
/// once did, as `Queue` for `Deque` from `std/collections`.
pub fn renamed(path: &str, name: &str) -> Option<&'static str> {
    let module = path.strip_prefix("std/")?;
    let found = MOVED
        .iter()
        .find(|&&(n, export, m)| n == name && n != export && m == module);
    found.map(|&(_, export, _)| export)
}

/// std's [`MODULES`] as one tmpl program, the library `std`, at the
/// version its config gives; or why not, as text. Its `@connected`
/// members keep their Temper bodies: each backend connects those its own
/// table has and translates the rest (notes/tmpl/open-questions.md, 48).
pub fn program(sources: &crate::sources::Sources) -> Result<temper_tmpl::Program, String> {
    let cache = &mut crate::library_cache::LibraryCache::new();
    program_in(cache, sources, &[]).map_err(|e| e.to_string())
}

/// Why [`program_in`] gives no program.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum StdProgramError {
    /// A std file can't be read; the message names it.
    Unreadable(String),
    /// What tmpl's translation doesn't cover yet.
    NotYet(crate::to_tmpl::NotYet),
}

impl std::fmt::Display for StdProgramError {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            StdProgramError::Unreadable(why) => f.write_str(why),
            StdProgramError::NotYet(why) => why.fmt(f),
        }
    }
}

/// [`program`], settled in `cache`, which the libraries in `all` share,
/// so std's modules they import already settled aren't again
/// ([`LibraryCache::with_std`](crate::library_cache::LibraryCache::with_std)).
pub fn program_in(
    cache: &mut crate::library_cache::LibraryCache,
    sources: &crate::sources::Sources,
    all: &[crate::project::LibrarySources],
) -> Result<temper_tmpl::Program, StdProgramError> {
    let _std = crate::timings::library("std");
    let program = (cache.with_std(sources, all, |settled| {
        crate::to_tmpl::to_tmpl(settled, "std")
    }))
    .map_err(StdProgramError::Unreadable)?;
    let mut program = program.map_err(StdProgramError::NotYet)?;
    program.library.version = crate::to_tmpl::std_version();
    // Its config's metadata, for its package files, as Kotlin's.
    if let Ok(text) = sources.read(&format!("{DIR}/config.temper.md")) {
        let config = crate::project::Config::read(&text, DIR);
        let metadata = temper_tmpl::Metadata {
            exports: config.exports,
            ..Default::default()
        };
        program.metadata = vec![("std".to_string(), metadata)];
    }
    Ok(program)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    /// Every file under `std`, by path from there.
    fn files_under(dir: &Path, prefix: &str, paths: &mut Vec<String>) {
        for entry in std::fs::read_dir(dir).unwrap() {
            let entry = entry.unwrap();
            let name = entry.file_name().into_string().unwrap();
            if entry.file_type().unwrap().is_dir() {
                files_under(&entry.path(), &format!("{prefix}{name}/"), paths);
            } else {
                paths.push(format!("{prefix}{name}"));
            }
        }
    }

    #[test]
    fn lists_every_std_file() {
        let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../lib/std");
        let mut paths = Vec::new();
        files_under(&root, "", &mut paths);
        paths.sort();
        let listed: Vec<&str> = FILES.iter().map(|&(path, _)| path).collect();
        assert_eq!(paths, listed);
    }
}
