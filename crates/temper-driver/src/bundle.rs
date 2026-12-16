//! `temper bundle`: a library's published bundle (temperlang/rfcs,
//! `rfcs/719-library-bundles`; the format is [`temper_bundle`]'s).
//!
//! - **Source** is what's committed at `HEAD`, read from git, not the
//!   checkout, so neither uncommitted edits nor a checkout's line-ending
//!   conversion get in; less what `.temperignore` files in it skip.
//!   Symbolic links and submodules inside a library are refused, as a
//!   bundle can't hold them.
//! - **The library and those it uses,** directly or not, are copied,
//!   each from its own commit, into a fresh work root; others in the work
//!   root aren't, so their problems don't stop it.  Only the bundled
//!   library goes in the bundle.  Its source is its git repository's
//!   files, where the repository is in the work root and holds no other
//!   library, so its README and licenses are there; or else its root's.
//! - **Tests, then a build:** unless told not to, the library's tests run
//!   on each backend in one fresh work root, and only if they pass is a
//!   second made and built, which is what's bundled, so nothing tests
//!   wrote can be.
//! - **`prod`** asks for a production build (RFC 685), which doesn't
//!   exist yet, so for now it changes nothing.

use crate::build;
use crate::test_run::test_backend;
use std::collections::BTreeMap;
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use temper_bundle::{Bundle, File, Files, sha256_hex};
use temper_frontend::ignore::{IgnoreFile, ignored};
use temper_frontend::interp::TEST_FUEL;
use temper_frontend::library_tests::TestOptions;
use temper_frontend::log::LogFormat;
use temper_frontend::project::{LibrarySources, find_libraries};
use temper_frontend::sources::Sources;
use temper_os::path::slashed;
use temper_tmpl::Backend;

/// What to bundle, and how.
pub struct Request<'a> {
    /// The library, by name; or else the one holding the current
    /// directory, or the only one.
    pub library: Option<&'a str>,
    /// Its version, in place of its config's.
    pub version: Option<&'a str>,
    pub backends: &'a [&'static Backend],
    /// Runs the tests first.
    pub test: bool,
    /// A production build, when there is one (RFC 685).
    pub prod: bool,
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
    let version = match request.version {
        Some(v) => v.to_string(),
        // `0.0.0` means none, as builds take it (temper_tmpl::version_or_default).
        None => match library.config.get("version") {
            None | Some("0.0.0") => temper_bundle::UNVERSIONED.to_string(),
            Some(v) => v.to_string(),
        },
    };
    if !temper_bundle::is_semver(&version) {
        return Err(format!("{version:?} isn't a semantic version"));
    }
    let root = slashed(root);
    // The libraries it uses, directly or not, learned from a build of the
    // checkout's libraries to a scratch directory, saying nothing, as
    // others' problems aren't the bundle's; only those are copied, so
    // that others don't change what's built or tested.
    let used = {
        let scan = Scratch::new("scan")?;
        let options = build::Options {
            out_dir: Some(&scan.path),
            ..build_options(request)
        };
        let backends = &request.backends[..request.backends.len().min(1)];
        let built = build::build(
            sources,
            &root,
            backends,
            options,
            &mut io::sink(),
            &mut io::sink(),
        );
        let uses = built.map(|b| b.uses).unwrap_or_default();
        let mut used = vec![name.clone()];
        let mut i = 0;
        while let Some(next) = used.get(i).cloned() {
            for (_, direct) in uses.iter().filter(|(l, _)| *l == next) {
                for u in direct {
                    if !used.contains(u) {
                        used.push(u.clone());
                    }
                }
            }
            i += 1;
        }
        used
    };
    // Each of those libraries' committed files, by its path under the
    // work root.
    let mut committed: Vec<(String, Files)> = Vec::new();
    let mut at = String::new();
    for l in libraries.iter().filter(|l| used.contains(&l.config.name)) {
        let dir = source_dir(l, &libraries, &root)?;
        let path = under(&root, &dir);
        if l.root == library.root {
            at = path.clone();
        }
        if !committed.iter().any(|(p, _)| *p == path) {
            committed.push((path, committed_files(Path::new(&dir))?));
        }
    }
    let commit = git_text(Path::new(&library.root), &["rev-parse", "HEAD"])?;
    let time = git_text(
        Path::new(&library.root),
        &["show", "-s", "--format=%ct", "HEAD"],
    )?;
    let time: u64 = time
        .parse()
        .map_err(|_| format!("git gave {time:?} as HEAD's time"))?;

    if request.test {
        let scratch = Scratch::new("test")?;
        scratch.fill(&committed)?;
        let root = scratch.root();
        let options = TestOptions {
            verbose: false,
            library: Some(&name),
            ignore: None,
            log: request.log,
            fuel: Some(TEST_FUEL),
            config_classes: classes.clone(),
        };
        for &backend in request.backends {
            let passed = test_backend(
                sources,
                &root,
                backend,
                &options,
                build_options(request),
                out,
                err,
            );
            match passed {
                Some((true, _)) => {}
                Some((false, tally)) => {
                    return Err(format!(
                        "{name}'s tests on {}: {}",
                        backend.name,
                        tally.summary()
                    ));
                }
                None => return Err(format!("{name}'s tests on {} didn't run", backend.name)),
            }
        }
    }

    let scratch = Scratch::new("build")?;
    scratch.fill(&committed)?;
    let root = scratch.root();
    let built = build::build(
        sources,
        &root,
        request.backends,
        build_options(request),
        out,
        err,
    )
    .ok_or_else(|| format!("nothing under {root} to build"))?;
    if let Some((_, n)) = built.errors.iter().find(|(l, _)| *l == name) {
        return Err(format!("{name} has {n} errors"));
    }
    let mut outputs = BTreeMap::new();
    for (l, backend, result) in &built.results {
        if *l != name {
            continue;
        }
        result
            .as_ref()
            .map_err(|why| format!("{name}: {backend}: {why}"))?;
        let dir = scratch.path.join("temper.out").join(backend).join(&name);
        outputs.insert(backend.to_string(), files_under(&dir)?);
    }
    if outputs.is_empty() {
        return Err(format!("no translation of {name} was built"));
    }
    let source = (committed.into_iter())
        .find(|(path, _)| *path == at)
        .map(|(_, files)| files)
        .unwrap_or_default();
    let bundle = Bundle {
        name,
        version,
        commit,
        time,
        source,
        outputs,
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

/// The build's options: plain, since a bundle is built afresh.
fn build_options(request: &Request) -> build::Options<'static> {
    build::Options {
        log: request.log,
        ..build::Options::default()
    }
}

/// The library asked for, the one holding the current directory, or the
/// only one.
fn chosen<'a>(
    libraries: &'a [LibrarySources],
    name: Option<&str>,
) -> Result<&'a LibrarySources, String> {
    if let Some(name) = name {
        return (libraries.iter())
            .find(|l| l.config.name == name)
            .ok_or_else(|| format!("no library named {name}"));
    }
    let here = std::env::current_dir().map(|d| absolute(&d.to_string_lossy()));
    if let Ok(here) = here {
        let holding = (libraries.iter())
            .map(|l| (absolute(&l.root), l))
            .filter(|(r, _)| {
                here == *r
                    || here
                        .strip_prefix(r.as_str())
                        .is_some_and(|s| s.starts_with('/'))
            })
            .max_by_key(|(r, _)| r.len());
        if let Some((_, l)) = holding {
            return Ok(l);
        }
        // Or the only one under it, as from a repository whose library
        // is in its `src`.
        let below: Vec<&LibrarySources> = (libraries.iter())
            .filter(|l| {
                (absolute(&l.root).strip_prefix(here.as_str())).is_some_and(|s| s.starts_with('/'))
            })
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

/// Where a library's source is: its git repository's top, where that's
/// in the work root and holds no other library, so the bundle has its
/// README and licenses; or else its own root.
fn source_dir(
    library: &LibrarySources,
    all: &[LibrarySources],
    root: &str,
) -> Result<String, String> {
    let top = git_text(Path::new(&library.root), &["rev-parse", "--show-toplevel"])?;
    let (top, root) = (slashed(&top), absolute(root));
    let inside =
        |dir: &str, of: &str| dir == of || dir.strip_prefix(of).is_some_and(|s| s.starts_with('/'));
    let alone = (all.iter())
        .filter(|l| l.root != library.root)
        .all(|l| !inside(&absolute(&l.root), &top));
    if inside(&top, &root) && top != root && alone {
        Ok(top)
    } else {
        Ok(library.root.clone())
    }
}

/// A library's root's path under the work root, `/`-separated, or `""`
/// for the work root itself.
fn under(root: &str, library: &str) -> String {
    let (root, library) = (absolute(root), absolute(library));
    match library.strip_prefix(root.trim_end_matches('/')) {
        Some(rest) => rest.trim_start_matches('/').to_string(),
        None => library.trim_start_matches('/').to_string(),
    }
}

/// A path made absolute, without `..` or symbolic links, `/`-separated,
/// so paths from git and from the work root compare.
fn absolute(path: &str) -> String {
    let path = std::fs::canonicalize(path).unwrap_or_else(|_| PathBuf::from(path));
    slashed(&path.to_string_lossy())
}

/// git's output, trimmed, run in `dir`.
fn git_text(dir: &Path, args: &[&str]) -> Result<String, String> {
    let bytes = git(dir, args, None)?;
    String::from_utf8(bytes)
        .map(|s| s.trim().to_string())
        .map_err(|_| format!("git {} gave non-UTF-8 output", args.join(" ")))
}

/// git's output, run in `dir`, with `input`.
fn git(dir: &Path, args: &[&str], input: Option<&[u8]>) -> Result<Vec<u8>, String> {
    let mut child = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .stdin(if input.is_some() {
            Stdio::piped()
        } else {
            Stdio::null()
        })
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("running git: {e}"))?;
    // Written from a thread, so a large output can't block it.
    let writer = input.zip(child.stdin.take()).map(|(input, mut stdin)| {
        let input = input.to_vec();
        std::thread::spawn(move || stdin.write_all(&input))
    });
    let output = child
        .wait_with_output()
        .map_err(|e| format!("running git: {e}"))?;
    if let Some(writer) = writer {
        let _ = writer.join();
    }
    if !output.status.success() {
        let why = String::from_utf8_lossy(&output.stderr);
        return Err(format!(
            "{}: git {}: {}",
            dir.display(),
            args.join(" "),
            why.trim()
        ));
    }
    Ok(output.stdout)
}

/// The files committed at `HEAD` under a library's root, by their paths
/// from it, less what its `.temperignore` files skip.
fn committed_files(library: &Path) -> Result<Files, String> {
    // `HEAD:./` names the tree of the directory git runs in.
    let listing = git(library, &["ls-tree", "-r", "-z", "HEAD:./"], None)?;
    let mut entries = Vec::new();
    for record in listing.split(|&b| b == 0).filter(|r| !r.is_empty()) {
        let text = std::str::from_utf8(record)
            .map_err(|_| format!("{}: a file's name isn't UTF-8", library.display()))?;
        let (meta, path) = text
            .split_once('\t')
            .ok_or_else(|| format!("git ls-tree gave {text:?}"))?;
        let mut meta = meta.split(' ');
        let (mode, kind, id) = (meta.next(), meta.next(), meta.next());
        let (Some(mode), Some(kind), Some(id)) = (mode, kind, id) else {
            return Err(format!("git ls-tree gave {text:?}"));
        };
        if mode == "120000" {
            return Err(format!(
                "{}: {path} is a symbolic link, which bundles can't hold",
                library.display()
            ));
        }
        if kind != "blob" {
            return Err(format!(
                "{}: {path} is a {kind}, such as a submodule, which bundles can't hold",
                library.display()
            ));
        }
        entries.push((path.to_string(), id.to_string(), mode == "100755"));
    }
    let mut input = String::new();
    for (_, id, _) in &entries {
        input.push_str(id);
        input.push('\n');
    }
    let blobs = git(library, &["cat-file", "--batch"], Some(input.as_bytes()))?;
    let mut rest = blobs.as_slice();
    let mut files = Files::new();
    for (path, id, executable) in entries {
        let newline = (rest.iter().position(|&b| b == b'\n'))
            .ok_or_else(|| "git cat-file's output ended early".to_string())?;
        let header = String::from_utf8_lossy(&rest[..newline]).into_owned();
        let size: usize = (header.strip_prefix(&format!("{id} blob ")))
            .and_then(|s| s.parse().ok())
            .ok_or_else(|| format!("git cat-file gave {header:?} for {path}"))?;
        let start = newline + 1;
        let bytes = rest
            .get(start..start + size)
            .ok_or_else(|| "git cat-file's output ended early".to_string())?;
        files.insert(
            path,
            File {
                bytes: bytes.to_vec(),
                executable,
            },
        );
        // Each blob is followed by a newline.
        rest = rest.get(start + size + 1..).unwrap_or_default();
    }
    Ok(without_ignored(files))
}

/// The files less what the `.temperignore` files among them skip, read
/// as `.gitignore`s are.  As in git, nothing under a skipped directory
/// is kept.
fn without_ignored(files: Files) -> Files {
    let mut rules = Vec::new();
    // Shallower files first, as their rules give way to deeper ones'.
    let mut ignore_files: Vec<&String> = (files.keys())
        .filter(|p| *p == ".temperignore" || p.ends_with("/.temperignore"))
        .collect();
    ignore_files.sort_by_key(|p| (p.matches('/').count(), p.as_str()));
    for path in ignore_files {
        let dir = path.rsplit_once('/').map_or("", |(d, _)| d);
        let text = String::from_utf8_lossy(&files[path].bytes);
        rules.push(IgnoreFile::parse(&text, dir, ""));
    }
    if rules.is_empty() {
        return files;
    }
    let skipped = |path: &str| {
        let mut dirs = path.match_indices('/').map(|(i, _)| &path[..i]);
        dirs.any(|d| ignored(&rules, d, true)) || ignored(&rules, path, false)
    };
    files.into_iter().filter(|(p, _)| !skipped(p)).collect()
}

/// Every file under `dir`, by its path from it; a symbolic link is an
/// error.
fn files_under(dir: &Path) -> Result<Files, String> {
    let mut files = Files::new();
    let mut pending = vec![(dir.to_path_buf(), String::new())];
    while let Some((at, prefix)) = pending.pop() {
        let entries = std::fs::read_dir(&at).map_err(|e| format!("{}: {e}", at.display()))?;
        for entry in entries {
            let entry = entry.map_err(|e| format!("{}: {e}", at.display()))?;
            let kind = entry
                .file_type()
                .map_err(|e| format!("{}: {e}", entry.path().display()))?;
            let name = entry
                .file_name()
                .into_string()
                .map_err(|n| format!("{}: {n:?} isn't UTF-8", at.display()))?;
            let path = format!("{prefix}{name}");
            if kind.is_symlink() {
                return Err(format!(
                    "{}: a symbolic link, which bundles can't hold",
                    entry.path().display()
                ));
            } else if kind.is_dir() {
                pending.push((entry.path(), format!("{path}/")));
            } else {
                let bytes = std::fs::read(entry.path())
                    .map_err(|e| format!("{}: {e}", entry.path().display()))?;
                files.insert(path, File::new(bytes));
            }
        }
    }
    Ok(files)
}

/// A fresh work root, removed when done with.
struct Scratch {
    path: PathBuf,
}

impl Scratch {
    fn new(what: &str) -> Result<Scratch, String> {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static COUNT: AtomicUsize = AtomicUsize::new(0);
        let n = COUNT.fetch_add(1, Ordering::Relaxed);
        let name = format!("temper-bundle-{}-{what}-{n}", std::process::id());
        let path = std::env::temp_dir().join(name);
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir_all(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Ok(Scratch { path })
    }

    fn root(&self) -> String {
        slashed(&self.path.to_string_lossy())
    }

    /// Writes each library's files at its path.
    fn fill(&self, libraries: &[(String, Files)]) -> Result<(), String> {
        for (at, files) in libraries {
            for (name, file) in files {
                let path = self.path.join(at).join(name);
                if let Some(parent) = path.parent() {
                    std::fs::create_dir_all(parent)
                        .map_err(|e| format!("{}: {e}", parent.display()))?;
                }
                std::fs::write(&path, &file.bytes)
                    .map_err(|e| format!("{}: {e}", path.display()))?;
            }
        }
        Ok(())
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn temperignore_skips_files_and_directories() {
        let mut files = Files::new();
        for p in [
            ".temperignore",
            "a.md",
            "notes/x.md",
            "src/b.temper.md",
            "src/scratch.tmp",
            "sub/.temperignore",
            "sub/keep.md",
            "sub/drop.md",
        ] {
            files.insert(p.into(), File::new(Vec::new()));
        }
        files.insert(
            ".temperignore".into(),
            File::new(b"notes/\n*.tmp\n".to_vec()),
        );
        files.insert("sub/.temperignore".into(), File::new(b"drop.md\n".to_vec()));
        let kept: Vec<String> = without_ignored(files).into_keys().collect();
        assert_eq!(
            kept,
            [
                ".temperignore",
                "a.md",
                "src/b.temper.md",
                "sub/.temperignore",
                "sub/keep.md"
            ]
        );
    }

    #[test]
    fn paths_under_the_root() {
        assert_eq!(under("/w", "/w/lib/a"), "lib/a");
        assert_eq!(under("/w/", "/w"), "");
    }
}
