//! `temper bundle`: a library's published bundle (temperlang/rfcs,
//! `rfcs/719-library-bundles`; the format is [`temper_bundle`]'s).
//!
//! - **The build is the authority.**  The bundle is a `temper build` of
//!   the work root that keeps what it read and wrote: the snapshot is the
//!   files its scan read for the library and the libraries it uses, as it
//!   read them ([`build::Built::read`]), so what `.temperignore` skips
//!   isn't there; and the translations are the text it wrote
//!   ([`build::Built::kept`]), not files read back, so nothing that
//!   touches `temper.out` afterwards changes the bundle.
//! - **Tests aren't its business.**  A workflow runs `temper test` before
//!   bundling, as it should, but nothing here does: a test run reads the
//!   files apart from the build anyway, so it couldn't vouch for the
//!   bundled bytes.
//! - **READMEs** are given, not found: one about a whole project may be
//!   outside every library, and isn't the library's source.  Each goes in
//!   `readmes/` by its file name, so `README.md` and `README.ja.md` can
//!   sit side by side.
//! - **Git** names the commit checked out, and says which of the
//!   snapshot's files aren't as that commit has them
//!   ([`uncommitted`]): what the build read is what's bundled either way,
//!   but only a bundle whose every file is its commit's can be rebuilt
//!   from the commit, so only such a bundle is published.
//! - **`prod`** asks for a production build (RFC 685), which doesn't
//!   exist yet, so for now it changes nothing.

use crate::build::{self, error_count};
use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::Command;
use temper_bundle::{Bundle, Compiler, Files, UNVERSIONED, is_semver, sha256_hex};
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
    pub backends: &'a [&'static Backend],
    /// A production build, when there is one (RFC 685).
    pub prod: bool,
    /// READMEs to include, as given on the command line.
    pub readmes: &'a [PathBuf],
    /// Where the bundle goes.
    pub out_dir: &'a Path,
    pub log: LogFormat,
}

/// The SHA-256 of the executable at `path`, after any symbolic links,
/// as `tools.json` names the compiler; none if it can't be read.
pub fn executable_sha256(path: &Path) -> Option<String> {
    let real = path.canonicalize().ok()?;
    std::fs::read(real).ok().map(|bytes| sha256_hex(&bytes))
}

/// The bundle written, and its SHA-256.
pub struct Made {
    pub path: PathBuf,
    pub sha256: String,
}

/// Makes the bundle for a library under `root`, writing what the build
/// says to `out` and `err`; or why it couldn't.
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
    // Only the config's, which is in the snapshot, so the source's digest
    // covers it.
    let version = match library.config.get("version") {
        None => UNVERSIONED.to_string(),
        Some(v) if !is_semver(v) => {
            return Err(format!(
                "{config}: {name}'s version, {v}, isn't a semantic version"
            ));
        }
        Some(v) => v.to_string(),
    };
    let readmes = readmes(request.readmes)?;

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
    // Each file as read: its name in the snapshot, and where it is.
    let mut paths: Vec<(String, String)> = Vec::new();
    let work_root = absolute(root);
    for (_, at, files) in built.read.iter().filter(|(l, ..)| used.contains(l)) {
        let at = absolute(at);
        let under = (at.strip_prefix(&work_root))
            .map(|rest| rest.trim_start_matches('/'))
            .ok_or_else(|| format!("{at} isn't under the work root, {work_root}"))?;
        for (path, bytes) in files {
            let name = match under {
                "" => path.clone(),
                under => format!("{under}/{path}"),
            };
            paths.push((name.clone(), format!("{at}/{path}")));
            snapshot.insert(name, bytes.clone());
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
    let git_head = git_head(&library.root);
    let uncommitted = match &git_head {
        Some(head) => uncommitted(&library.root, head, &paths, &snapshot),
        None => Vec::new(),
    };
    if let (Some(head), [first, ..]) = (&git_head, &uncommitted[..]) {
        let commit = &head[..head.len().min(12)];
        let which = match uncommitted.len() {
            1 => format!("{first} isn't as commit {commit} has it"),
            n => format!(
                "{first} and {} more aren't as commit {commit} has them",
                n - 1
            ),
        };
        let _ = writeln!(
            err,
            "warning: {which}, so this bundle can't be published \
             (.tempermeta/source/uncommitted lists what differs)"
        );
    }
    let bundle = Bundle {
        version,
        snapshot,
        git_head,
        uncommitted,
        readmes,
        compiler: Compiler {
            version: crate::version::built().to_string(),
            commit: crate::version::git_head().map(str::to_string),
            sha256: (std::env::current_exe().ok()).and_then(|exe| executable_sha256(&exe)),
        },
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
    git(dir, &["rev-parse", "HEAD"])
}

/// The snapshot's files, by name, whose bytes aren't those of the
/// commit they come from: changed since, untracked, or in no repository
/// that commit reaches. The library's repository's files come from
/// `head`; a submodule's, from the commit `head` records for it, and so
/// on down, so `head` alone determines a bundle with none. Bytes are
/// compared as committed, so a checkout that changed them (line endings,
/// Git LFS) differs too. `paths` gives each file's snapshot name and
/// where it is; `snapshot`, the bytes read.
pub fn uncommitted(
    library_root: &str,
    head: &str,
    paths: &[(String, String)],
    snapshot: &Files,
) -> Vec<String> {
    let Some(main) = toplevel(library_root) else {
        return paths.iter().map(|(name, _)| name.clone()).collect();
    };
    let mut commits: BTreeMap<String, Option<String>> = BTreeMap::new();
    commits.insert(main.clone(), Some(head.to_string()));
    // By repository and commit: each file's path in the repository, and
    // its snapshot name.
    let mut groups: BTreeMap<(String, String), Vec<(String, String)>> = BTreeMap::new();
    let mut out = Vec::new();
    for (name, path) in paths {
        let dir = path.rsplit_once('/').map_or(path.as_str(), |(dir, _)| dir);
        let found = toplevel(dir).and_then(|repo| {
            let commit = commit_for(&repo, &main, &mut commits)?;
            let inside = path.strip_prefix(&format!("{repo}/"))?.to_string();
            Some((repo, commit, inside))
        });
        match found {
            Some((repo, commit, inside)) => {
                groups
                    .entry((repo, commit))
                    .or_default()
                    .push((inside, name.clone()));
            }
            None => out.push(name.clone()),
        }
    }
    for ((repo, commit), files) in groups {
        let wanted: Vec<String> = files.iter().map(|(p, _)| format!("{commit}:{p}")).collect();
        let blobs = cat_blobs(&repo, &wanted);
        for (i, (_, name)) in files.iter().enumerate() {
            let same = match (&blobs, snapshot.get(name)) {
                (Some(blobs), Some(read)) => blobs.get(i).is_some_and(|b| b.as_ref() == Some(read)),
                _ => false,
            };
            if !same {
                out.push(name.clone());
            }
        }
    }
    out.sort();
    out
}

/// The commit whose files `repo`'s should be: `head` for the library's
/// own repository, `main`; for one inside it, a submodule, the commit
/// its parent repository's commit records for it; and none for one
/// outside it.
fn commit_for(
    repo: &str,
    main: &str,
    commits: &mut BTreeMap<String, Option<String>>,
) -> Option<String> {
    if let Some(known) = commits.get(repo) {
        return known.clone();
    }
    let commit = (|| {
        repo.strip_prefix(&format!("{main}/"))?;
        let (above, _) = repo.rsplit_once('/')?;
        let parent = toplevel(above)?;
        let parent_commit = commit_for(&parent, main, commits)?;
        let inside = repo.strip_prefix(&format!("{parent}/"))?;
        // `160000 commit SHA\tPATH` for a submodule.
        let listed = git(&parent, &["ls-tree", &parent_commit, "--", inside])?;
        let mut fields = listed.split_whitespace();
        match (fields.next(), fields.next(), fields.next()) {
            (Some("160000"), Some("commit"), Some(sha)) => Some(sha.to_string()),
            _ => None,
        }
    })();
    commits.insert(repo.to_string(), commit.clone());
    commit
}

/// The top of the Git work tree holding `dir`, as [`absolute`] gives it.
fn toplevel(dir: &str) -> Option<String> {
    git(dir, &["rev-parse", "--show-toplevel"]).map(|top| absolute(&top))
}

/// Git's output, trimmed, where it succeeds.
fn git(dir: &str, args: &[&str]) -> Option<String> {
    let output = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .ok()?;
    let text = String::from_utf8(output.stdout).ok()?;
    output.status.success().then(|| text.trim().to_string())
}

/// Each object's bytes as `git cat-file --batch` gives them, in order:
/// a blob's, or none for one that's missing or not a blob; none at all
/// if Git couldn't be run.
fn cat_blobs(repo: &str, objects: &[String]) -> Option<Vec<Option<Vec<u8>>>> {
    use std::io::Read;
    use std::process::Stdio;
    let mut child = Command::new("git")
        .args(["-C", repo, "cat-file", "--batch"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .ok()?;
    let input: String = objects.iter().map(|o| format!("{o}\n")).collect();
    let mut stdin = child.stdin.take()?;
    // Written beside the reading, so neither pipe fills and stalls.
    let writer = std::thread::spawn(move || stdin.write_all(input.as_bytes()));
    let mut bytes = Vec::new();
    child.stdout.take()?.read_to_end(&mut bytes).ok()?;
    writer.join().ok()?.ok()?;
    child.wait().ok()?;
    let mut blobs = Vec::new();
    let mut rest = &bytes[..];
    for _ in objects {
        let end = rest.iter().position(|&b| b == b'\n')?;
        let header = std::str::from_utf8(&rest[..end]).ok()?;
        rest = &rest[end + 1..];
        // `NAME missing` or `NAME ambiguous`, where NAME may hold spaces,
        // or else `OID TYPE SIZE` and the object.
        let found = !(header.ends_with(" missing") || header.ends_with(" ambiguous"));
        let fields: Vec<&str> = header.split(' ').collect();
        let blob = match fields[..] {
            [_, kind, size] if found => {
                let size: usize = size.parse().ok()?;
                let content = rest.get(..size)?;
                rest = rest.get(size + 1..)?;
                (kind == "blob").then(|| content.to_vec())
            }
            _ => None,
        };
        blobs.push(blob);
    }
    Some(blobs)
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
