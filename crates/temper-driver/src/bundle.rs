//! `temper bundle`: a library's published bundle (temperlang/rfcs,
//! `rfcs/719-library-bundles`; the format is [`temper_bundle`]'s).
//!
//! - **The build is the authority.**  The bundle is a `temper build` of
//!   the work root that keeps what it read and wrote: the snapshot is the
//!   files its scan read for the library and the libraries it uses, as it
//!   read them ([`build::Built::read`]), so what `.temperignore` skips
//!   isn't there; and the translations are the text it wrote
//!   ([`build::Built::kept`]), not files read back, so nothing that
//!   touches `temper.out` afterwards, the tests included, changes the
//!   bundle.
//! - **Tests first:** unless told not to, the library's tests run on each
//!   backend before the build.  Only its own results count, and those of
//!   the libraries it uses, so another library's problems in the work
//!   root don't stop it.
//! - **READMEs** are given, not found: one about a whole project may be
//!   outside every library, and isn't the library's source.  Each goes in
//!   `readmes/` by its file name, so `README.md` and `README.ja.md` can
//!   sit side by side.
//! - **Git** only names the commit checked out; the snapshot's digest
//!   says what was built either way.
//! - **`prod`** asks for a production build (RFC 685), which doesn't
//!   exist yet, so for now it changes nothing.

use crate::build::{self, error_count};
use crate::test_run::test_backend;
use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use temper_bundle::{Bundle, Files, UNVERSIONED, is_semver, sha256_hex};
use temper_frontend::interp::TEST_FUEL;
use temper_frontend::library_tests::TestOptions;
use temper_frontend::log::LogFormat;
use temper_frontend::project::{CONFIG_FILE, LibrarySources, find_libraries};
use temper_frontend::sources::Sources;
use temper_os::path::slashed;
use temper_tmpl::Backend;

/// What to bundle, and how.
pub struct Request<'a> {
    /// The library, by name; or else the one holding the current
    /// directory, or the only one under it.
    pub library: Option<&'a str>,
    /// Its version, in place of its config's.
    pub version: Option<&'a str>,
    pub backends: &'a [&'static Backend],
    /// Runs the tests first.
    pub test: bool,
    /// A production build, when there is one (RFC 685).
    pub prod: bool,
    /// READMEs to include, as given on the command line.
    pub readmes: &'a [PathBuf],
    /// Where the bundle goes.
    pub out_dir: &'a Path,
    pub log: LogFormat,
}

/// The bundle written, and its SHA-256.
pub struct Made {
    pub path: PathBuf,
    pub sha256: String,
}

/// Makes the bundle for a library under `root`, writing what tests and
/// builds say to `out` and `err`; or why it couldn't.
pub fn bundle(
    sources: &Sources,
    root: &str,
    request: &Request,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<Made, String> {
    let classes = crate::Registry::built_in().config_classes();
    let libraries = find_libraries(sources, root, &classes);
    let library = chosen(&libraries, request.library)?;
    let name = library.config.name.clone();
    let config = format!("{}/{CONFIG_FILE}", library.root);
    let version = match (request.version, library.config.get("version")) {
        (Some(v), _) if !is_semver(v) => {
            return Err(format!("--version {v} isn't a semantic version"));
        }
        (Some(v), _) => v.to_string(),
        (None, None) => UNVERSIONED.to_string(),
        (None, Some(v)) if !is_semver(v) => {
            return Err(format!(
                "{config}: {name}'s version, {v}, isn't a semantic version"
            ));
        }
        (None, Some(v)) => v.to_string(),
    };
    let readmes = readmes(request.readmes)?;

    if request.test {
        let options = TestOptions {
            verbose: false,
            library: Some(&name),
            ignore: None,
            log: request.log,
            fuel: Some(TEST_FUEL),
            config_classes: classes.clone(),
        };
        for &backend in request.backends {
            let for_build = build_options(request, None);
            let tested = test_backend(sources, root, backend, &options, for_build, out, err);
            let Some((_, tally)) = tested else {
                return Err(format!("{name}'s tests on {} didn't run", backend.name));
            };
            // Its own tests' results, whatever other libraries' problems.
            if tally.failed > 0 || tally.not_run > 0 {
                return Err(format!(
                    "{name}'s tests on {}: {}",
                    backend.name,
                    tally.summary()
                ));
            }
        }
    }

    let options = build_options(request, Some(&name));
    let built = build::build(sources, root, request.backends, options, out, err)
        .ok_or_else(|| format!("nothing under {root} to build"))?;
    // It, and the libraries it uses, built without errors.
    for used in uses(&built.uses, &name) {
        if let Some((_, n)) = built.errors.iter().find(|(l, _)| *l == used) {
            return Err(format!("{used} has {}", error_count(*n)));
        }
    }
    for (_, backend, result) in built.results.iter().filter(|(l, ..)| *l == name) {
        result
            .as_ref()
            .map_err(|why| format!("{name}: {backend}: {why}"))?;
    }
    // What it and the libraries it uses were built from, by their paths
    // under the work root.
    let used = uses(&built.uses, &name);
    let mut snapshot = Files::new();
    let work_root = absolute(root);
    for (_, at, files) in built.read.iter().filter(|(l, ..)| used.contains(l)) {
        let at = absolute(at);
        let under = (at.strip_prefix(&work_root))
            .map(|rest| rest.trim_start_matches('/'))
            .ok_or_else(|| format!("{at} isn't under the work root, {work_root}"))?;
        for (path, bytes) in files {
            let path = match under {
                "" => path.clone(),
                under => format!("{under}/{path}"),
            };
            snapshot.insert(path, bytes.clone());
        }
    }
    if !built.read.iter().any(|(l, ..)| *l == name) {
        return Err(format!("{name} wasn't built"));
    }
    let outputs: BTreeMap<String, Files> = (built.kept.into_iter())
        .map(|(backend, files)| (backend.to_string(), files))
        .collect();
    if outputs.is_empty() {
        return Err(format!("no translation of {name} was built"));
    }
    let bundle = Bundle {
        version,
        snapshot,
        git_head: git_head(&library.root),
        readmes,
        outputs,
        name,
    };
    let bytes = bundle.tarball().map_err(|p| p.0)?;
    std::fs::create_dir_all(request.out_dir)
        .map_err(|e| format!("{}: {e}", request.out_dir.display()))?;
    let path = request.out_dir.join(format!("{}.tar.gz", bundle.top()));
    std::fs::write(&path, &bytes).map_err(|e| format!("{}: {e}", path.display()))?;
    Ok(Made {
        path,
        sha256: sha256_hex(&bytes),
    })
}

/// The READMEs' texts by their file names; or why they can't be read, or
/// two share a name.
fn readmes(paths: &[PathBuf]) -> Result<Files, String> {
    let mut readmes = Files::new();
    let mut from: BTreeMap<String, &Path> = BTreeMap::new();
    for path in paths {
        let shown = slashed(&path.to_string_lossy());
        let name = (path.file_name())
            .and_then(|n| n.to_str())
            .ok_or_else(|| format!("--readme {shown} has no file name"))?
            .to_string();
        let bytes = std::fs::read(path).map_err(|e| format!("--readme {shown}: {e}"))?;
        if let Some(other) = from.insert(name.clone(), path) {
            let other = slashed(&other.to_string_lossy());
            return Err(format!(
                "--readme {other} and {shown} are both named {name}"
            ));
        }
        readmes.insert(name, bytes);
    }
    Ok(readmes)
}

/// The build's options: plain, keeping `keep`'s output.
fn build_options<'a>(request: &Request, keep: Option<&'a str>) -> build::Options<'a> {
    build::Options {
        log: request.log,
        keep,
        ..build::Options::default()
    }
}

/// The library and those it uses, directly or not, by name.
fn uses(uses: &[(String, Vec<String>)], name: &str) -> Vec<String> {
    let mut all = vec![name.to_string()];
    let mut i = 0;
    while let Some(next) = all.get(i).cloned() {
        for (_, direct) in uses.iter().filter(|(l, _)| *l == next) {
            for used in direct {
                if !all.contains(used) {
                    all.push(used.clone());
                }
            }
        }
        i += 1;
    }
    all
}

/// The library asked for; or the one holding the current directory, or
/// else the only one under it, as from a repository whose library is in
/// its `src`; or the only one.
fn chosen<'a>(
    libraries: &'a [LibrarySources],
    name: Option<&str>,
) -> Result<&'a LibrarySources, String> {
    if let Some(name) = name {
        return (libraries.iter())
            .find(|l| l.config.name == name)
            .ok_or_else(|| format!("no library named {name}"));
    }
    let inside =
        |dir: &str, of: &str| dir == of || dir.strip_prefix(of).is_some_and(|s| s.starts_with('/'));
    if let Ok(here) = std::env::current_dir() {
        let here = absolute(&here.to_string_lossy());
        let roots: Vec<(String, &LibrarySources)> =
            libraries.iter().map(|l| (absolute(&l.root), l)).collect();
        let holding = (roots.iter())
            .filter(|(r, _)| inside(&here, r))
            .max_by_key(|(r, _)| r.len());
        if let Some((_, l)) = holding {
            return Ok(l);
        }
        let below: Vec<&LibrarySources> = (roots.iter())
            .filter(|(r, _)| inside(r, &here))
            .map(|(_, l)| *l)
            .collect();
        if let [only] = below[..] {
            return Ok(only);
        }
    }
    match libraries {
        [only] => Ok(only),
        [] => Err("no library here".into()),
        _ => Err("which library? give --library NAME, or run it in the library's directory".into()),
    }
}

/// A path made absolute, without `..` or symbolic links, `/`-separated.
fn absolute(path: &str) -> String {
    let path = std::fs::canonicalize(path).unwrap_or_else(|_| PathBuf::from(path));
    slashed(&path.to_string_lossy())
}

/// The Git commit checked out where the library is, if it's in a Git
/// repository.
fn git_head(dir: &str) -> Option<String> {
    let output = Command::new("git")
        .args(["-C", dir, "rev-parse", "HEAD"])
        .output()
        .ok()?;
    let text = String::from_utf8(output.stdout).ok()?;
    output.status.success().then(|| text.trim().to_string())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn uses_directly_or_not() {
        let direct = [
            ("a".to_string(), vec!["b".to_string()]),
            ("b".to_string(), vec!["c".to_string()]),
            ("d".to_string(), vec!["a".to_string()]),
        ];
        assert_eq!(uses(&direct, "a"), ["a", "b", "c"]);
    }

    #[test]
    fn readmes_by_file_name() {
        let dir = std::env::temp_dir().join(format!("readmes-{}", std::process::id()));
        std::fs::create_dir_all(dir.join("docs")).unwrap();
        std::fs::write(dir.join("README.md"), "en").unwrap();
        std::fs::write(dir.join("docs/README.ja.md"), "ja").unwrap();
        std::fs::write(dir.join("docs/README.md"), "again").unwrap();
        let got = readmes(&[dir.join("README.md"), dir.join("docs/README.ja.md")]).unwrap();
        assert_eq!(
            got.keys().collect::<Vec<_>>(),
            ["README.ja.md", "README.md"]
        );
        let twice = readmes(&[dir.join("README.md"), dir.join("docs/README.md")]);
        assert!(twice.unwrap_err().contains("are both named README.md"));
        assert!(readmes(&[dir.join("missing.md")]).is_err());
        std::fs::remove_dir_all(dir).unwrap();
    }
}
