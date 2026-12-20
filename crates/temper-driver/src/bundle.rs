//! `temper bundle`: each library's published bundle (temperlang/rfcs,
//! `rfcs/719-library-bundles`; the format is [`temper_bundle`]'s).
//!
//! - **The work root, as other commands take it.**  It's built once, and
//!   each library in it gets a bundle, but those excluded: a project
//!   publishes the libraries it means to, the others being, say,
//!   examples or tools.
//! - **The build is the authority.**  A library's snapshot is the files
//!   the build read for it and the libraries it uses, as it read them:
//!   the sources keep every file read ([`Sources::keeping_reads`]), so
//!   what `.temperignore` skips isn't there and nothing read is missed;
//!   and its translations are the text the build wrote
//!   ([`build::Built::written`]), not files read back, so nothing that
//!   touches `temper.out` afterwards changes a bundle.
//! - **Tests aren't its business.**  A workflow runs `temper test` before
//!   bundling, as it should, but nothing here does: a test run reads the
//!   files apart from the build anyway, so it couldn't vouch for the
//!   bundled bytes.
//! - **Extras** are what goes in a bundle that isn't source: READMEs, so
//!   far ([`Extras`]).  They're given, by library, not found, since one
//!   may be outside every library, as a README about a whole project,
//!   and the scan can't tell them from what the build reads.  Each README
//!   goes in `readmes/` by its file name, so `README.md` and
//!   `README.ja.md` can sit side by side.
//! - **Git** is optional ([`crate::git`]): it names the commit checked
//!   out, and says which of a snapshot's files aren't as that commit has
//!   them ([`uncommitted`]).  What the build read is what's bundled
//!   either way, but only a bundle whose every file is its commit's can
//!   be rebuilt from the commit, so only such a bundle is published.
//! - **`prod`** asks for a production build (RFC 685), which doesn't
//!   exist yet, so for now it changes nothing.

use crate::build::{self, error_count};
use crate::git::GitTool;
use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use temper_bundle::{Bundle, Compiler, Files, UNVERSIONED, is_semver, sha256_hex};
use temper_frontend::log::LogFormat;
use temper_frontend::project::{CONFIG_FILE, LibrarySources, find_libraries};
use temper_frontend::sources::Sources;
use temper_os::path::slashed;
use temper_tmpl::Backend;

/// What to bundle, and how.
pub struct Request<'a> {
    /// Libraries not to bundle, by name.
    pub exclude: &'a [String],
    /// What goes in libraries' bundles besides what's built, by library.
    pub extras: &'a BTreeMap<String, Extras>,
    pub backends: &'a [&'static Backend],
    /// A production build, when there is one (RFC 685).
    pub prod: bool,
    /// Where the bundles go.
    pub out_dir: &'a Path,
    pub log: LogFormat,
    /// What's asked of Git ([`crate::git`]): [`crate::git::Git`], or
    /// [`crate::git::NoGit`] for bundles made without it.
    pub git: &'a dyn GitTool,
}

/// What goes in a library's bundle that isn't source, as
/// `--bundle-extras` gives it: a JSON object keyed by library name, each
/// value an object of extras, so far only `readmes`, a list of paths.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Extras {
    /// READMEs, by path, for its `readmes/` directory.
    pub readmes: Vec<PathBuf>,
}

/// `--bundle-extras`' JSON, by library name; or why it isn't extras.
/// A key an extras object doesn't know is an error, not ignored, so a
/// misspelling doesn't quietly leave something out.
pub fn parse_extras(json: &str) -> Result<BTreeMap<String, Extras>, String> {
    use serde_json::Value;
    let not = |why: String| Err(format!("--bundle-extras: {why}"));
    let Ok(Value::Object(libraries)) = serde_json::from_str::<Value>(json) else {
        return not("not a JSON object keyed by library name".into());
    };
    let mut out = BTreeMap::new();
    for (library, value) in libraries {
        let Value::Object(fields) = value else {
            return not(format!("{library}'s extras aren't an object"));
        };
        let mut extras = Extras::default();
        for (key, value) in fields {
            match (key.as_str(), value) {
                ("readmes", Value::Array(paths)) => {
                    for path in paths {
                        let Value::String(path) = path else {
                            return not(format!("{library}'s readmes aren't all paths"));
                        };
                        extras.readmes.push(PathBuf::from(path));
                    }
                }
                ("readmes", _) => return not(format!("{library}'s readmes aren't a list")),
                (key, _) => return not(format!("{library}: {key:?} isn't an extra (readmes is)")),
            }
        }
        out.insert(library, extras);
    }
    Ok(out)
}

/// The SHA-256 of the executable at `path`, after any symbolic links,
/// as `tools.json` names the compiler; none if it can't be read.
pub fn executable_sha256(path: &Path) -> Option<String> {
    let real = path.canonicalize().ok()?;
    std::fs::read(real).ok().map(|bytes| sha256_hex(&bytes))
}

/// A bundle written, and its SHA-256.
pub struct Made {
    pub path: PathBuf,
    pub sha256: String,
}

/// Makes a bundle for each library under `root` but those excluded,
/// writing what the build says to `out` and `err`; or why it couldn't,
/// having written none. `sources` should keep what's read
/// ([`Sources::keeping_reads`]), or no library has a snapshot.
pub fn bundle(
    sources: &Sources,
    root: &str,
    request: &Request,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<Vec<Made>, String> {
    let classes = crate::Registry::built_in().config_classes();
    let libraries = find_libraries(sources, root, &classes);
    let named = |name: &str| libraries.iter().any(|l| l.config.name == name);
    for name in request.exclude.iter().chain(request.extras.keys()) {
        if !named(name) {
            return Err(format!("no library named {name} under {root}"));
        }
    }
    if let Some(name) = request.extras.keys().find(|n| request.exclude.contains(n)) {
        return Err(format!("{name} has extras but is excluded"));
    }
    let chosen: Vec<&LibrarySources> = (libraries.iter())
        .filter(|l| !request.exclude.contains(&l.config.name))
        .collect();
    if chosen.is_empty() {
        return Err(format!("no library under {root} to bundle"));
    }
    // Each library's version and READMEs, checked before building.
    let mut given = Vec::new();
    for library in &chosen {
        let extras = request.extras.get(&library.config.name);
        let readmes = readmes(extras.map_or(&[][..], |e| &e.readmes))?;
        given.push((*library, version(library)?, readmes));
    }

    let options = build::Options {
        log: request.log,
        keep_written: true,
        ..build::Options::default()
    };
    let built = build::build(sources, root, request.backends, options, out, err)
        .ok_or_else(|| format!("nothing under {root} to build"))?;
    let mut bundles = Vec::new();
    for (library, version, readmes) in given {
        bundles.push(library_bundle(
            &built, root, library, version, readmes, request, err,
        )?);
    }
    std::fs::create_dir_all(request.out_dir)
        .map_err(|e| format!("{}: {e}", request.out_dir.display()))?;
    let mut made = Vec::new();
    for bundle in bundles {
        let bytes = bundle.tarball().map_err(|p| p.0)?;
        let path = request.out_dir.join(format!("{}.tar.gz", bundle.top()));
        std::fs::write(&path, &bytes).map_err(|e| format!("{}: {e}", path.display()))?;
        made.push(Made {
            path,
            sha256: sha256_hex(&bytes),
        });
    }
    Ok(made)
}

/// A library's version: only its config's, which is in the snapshot, so
/// the source's digest covers it; or [`UNVERSIONED`] where it gives none.
fn version(library: &LibrarySources) -> Result<String, String> {
    let name = &library.config.name;
    match library.config.get("version") {
        None => Ok(UNVERSIONED.to_string()),
        Some(v) if !is_semver(v) => Err(format!(
            "{}/{CONFIG_FILE}: {name}'s version, {v}, isn't a semantic version",
            library.root
        )),
        Some(v) => Ok(v.to_string()),
    }
}

/// One library's bundle, from the build; or why it can't have one: it,
/// or a library it uses, had errors, or a backend failed it.
fn library_bundle(
    built: &build::Built,
    root: &str,
    library: &LibrarySources,
    version: String,
    readmes: Files,
    request: &Request,
    err: &mut dyn Write,
) -> Result<Bundle, String> {
    let name = library.config.name.clone();
    let used = uses(&built.uses, &name);
    for used in &used {
        if let Some((_, n)) = built.errors.iter().find(|(l, _)| l == used) {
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
    let mut snapshot = Files::new();
    // Each file as read: its name in the snapshot, and where it is.
    let mut paths: Vec<(String, String)> = Vec::new();
    let work_root = absolute(root)?;
    for (_, at, files) in built.read.iter().filter(|(l, ..)| used.contains(l)) {
        let at = absolute(at)?;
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
    let outputs: BTreeMap<String, Files> = (built.written.iter())
        .filter(|(l, ..)| *l == name)
        .map(|(_, backend, files)| (backend.to_string(), files.clone()))
        .collect();
    if outputs.is_empty() {
        return Err(format!("no translation of {name} was built"));
    }
    let git_head = request.git.head(&library.root);
    let uncommitted = match &git_head {
        Some(head) => uncommitted(request.git, &library.root, head, &paths, &snapshot),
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
            "warning: {name}: {which}, so its bundle can't be published \
             (.tempermeta/source/uncommitted lists what differs)"
        );
    }
    Ok(Bundle {
        version,
        snapshot,
        git_head,
        uncommitted,
        readmes,
        compiler: Compiler {
            version: crate::version::built().to_string(),
            commit: crate::version::commit_full().map(str::to_string),
            sha256: (std::env::current_exe().ok()).and_then(|exe| executable_sha256(&exe)),
        },
        outputs,
        name,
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
            .ok_or_else(|| format!("README {shown} has no file name"))?
            .to_string();
        let bytes = std::fs::read(path).map_err(|e| format!("README {shown}: {e}"))?;
        if let Some(other) = from.insert(name.clone(), path) {
            let other = slashed(&other.to_string_lossy());
            return Err(format!("READMEs {other} and {shown} are both named {name}"));
        }
        readmes.insert(name, bytes);
    }
    Ok(readmes)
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

/// A path made absolute, without `..` or symbolic links, `/`-separated;
/// an error for one that isn't UTF-8, which no name in a bundle can be,
/// rather than one with replacement characters naming another file.
fn absolute(path: &str) -> Result<String, String> {
    let real = std::fs::canonicalize(path).unwrap_or_else(|_| PathBuf::from(path));
    match real.to_str() {
        Some(text) => Ok(slashed(text)),
        None => Err(format!("{path}: {} isn't UTF-8", real.display())),
    }
}

/// The snapshot's files, by name, whose bytes aren't those of the
/// commit they come from: changed since, untracked, or in no repository
/// that commit reaches. The library's repository's files come from
/// `head`; a submodule's, from the commit `head` records for it, and so
/// on down, so `head` alone determines a bundle with none. Bytes are
/// compared as committed, so a checkout that changed them (line endings,
/// Git LFS) differs too. `paths` gives each file's snapshot name and
/// where it is, as [`absolute`] gives it; `snapshot`, the bytes read.
/// Git is asked only for ids, never for a file's text ([`crate::git`]).
pub fn uncommitted(
    git: &dyn GitTool,
    library_root: &str,
    head: &str,
    paths: &[(String, String)],
    snapshot: &Files,
) -> Vec<String> {
    let mut repos = Repos::new(git);
    let Some(main) = repos.toplevel(library_root) else {
        return paths.iter().map(|(name, _)| name.clone()).collect();
    };
    repos.commits.insert(main.clone(), Some(head.to_string()));
    let mut out: Vec<String> = (paths.iter())
        .filter(|(name, path)| !repos.committed(&main, path, snapshot.get(name)))
        .map(|(name, _)| name.clone())
        .collect();
    out.sort();
    out
}

/// A commit's tree: each path's kind and id ([`crate::git::TreeEntry`]).
type Tree = BTreeMap<String, (String, String)>;

/// What Git says of the repositories a snapshot's files are in, each
/// asked once.
struct Repos<'g> {
    git: &'g dyn GitTool,
    /// The work tree holding each directory, by the directory.
    tops: BTreeMap<String, Option<String>>,
    /// The commit each repository's files should be as, by its top.
    commits: BTreeMap<String, Option<String>>,
    /// Each repository's object format.
    formats: BTreeMap<String, Option<String>>,
    /// The blob or submodule ids of a commit's tree, by repository and
    /// commit, then by path.
    trees: BTreeMap<(String, String), Option<Tree>>,
}

impl<'g> Repos<'g> {
    fn new(git: &'g dyn GitTool) -> Repos<'g> {
        Repos {
            git,
            tops: BTreeMap::new(),
            commits: BTreeMap::new(),
            formats: BTreeMap::new(),
            trees: BTreeMap::new(),
        }
    }

    fn toplevel(&mut self, dir: &str) -> Option<String> {
        let git = self.git;
        (self.tops.entry(dir.to_string()))
            .or_insert_with(|| git.toplevel(dir).and_then(|top| absolute(&top).ok()))
            .clone()
    }

    /// Whether the file at `path`, under the library's repository `main`,
    /// was `read` as the commit its repository should be at has it.
    fn committed(&mut self, main: &str, path: &str, read: Option<&Vec<u8>>) -> bool {
        (|| {
            let dir = path.rsplit_once('/').map_or(path, |(dir, _)| dir);
            let repo = self.toplevel(dir)?;
            let commit = self.commit_for(&repo, main)?;
            let inside = path.strip_prefix(&format!("{repo}/"))?;
            let format = self.format(&repo)?;
            let (kind, id) = self.tree(&repo, &commit)?.get(inside)?.clone();
            Some(kind == "blob" && crate::git::blob_id(&format, read?)? == id)
        })()
        .unwrap_or(false)
    }

    /// The commit whose files `repo`'s should be: `head` for the
    /// library's own repository, set beforehand; for one inside it, a
    /// submodule, the commit its parent repository's commit records for
    /// it; and none for one outside it.
    fn commit_for(&mut self, repo: &str, main: &str) -> Option<String> {
        if let Some(known) = self.commits.get(repo) {
            return known.clone();
        }
        let commit = (|| {
            repo.strip_prefix(&format!("{main}/"))?;
            let (above, _) = repo.rsplit_once('/')?;
            let parent = self.toplevel(above)?;
            let parent_commit = self.commit_for(&parent, main)?;
            let inside = repo.strip_prefix(&format!("{parent}/"))?;
            match self.tree(&parent, &parent_commit)?.get(inside)? {
                (kind, id) if kind == "commit" => Some(id.clone()),
                _ => None,
            }
        })();
        self.commits.insert(repo.to_string(), commit.clone());
        commit
    }

    fn format(&mut self, repo: &str) -> Option<String> {
        let git = self.git;
        (self.formats.entry(repo.to_string()))
            .or_insert_with(|| git.object_format(repo))
            .clone()
    }

    fn tree(&mut self, repo: &str, commit: &str) -> Option<&Tree> {
        let git = self.git;
        (self.trees.entry((repo.to_string(), commit.to_string())))
            .or_insert_with(|| {
                let entries = git.tree(repo, commit)?;
                Some(
                    entries
                        .into_iter()
                        .map(|e| (e.path, (e.kind, e.id)))
                        .collect(),
                )
            })
            .as_ref()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::git::{TreeEntry, blob_id};

    /// Repositories by their tops, each with its commits' trees: as Git
    /// would answer, without Git.
    struct FakeGit(Vec<(&'static str, &'static str, Vec<TreeEntry>)>);

    fn blob(path: &str, text: &str) -> TreeEntry {
        let id = blob_id("sha1", text.as_bytes()).unwrap();
        TreeEntry {
            kind: "blob".into(),
            id,
            path: path.into(),
        }
    }

    impl GitTool for FakeGit {
        fn head(&self, _: &str) -> Option<String> {
            None
        }
        fn toplevel(&self, dir: &str) -> Option<String> {
            (self.0.iter())
                .map(|(top, ..)| *top)
                .filter(|top| dir == *top || dir.starts_with(&format!("{top}/")))
                .max_by_key(|top| top.len())
                .map(str::to_string)
        }
        fn object_format(&self, _: &str) -> Option<String> {
            Some("sha1".into())
        }
        fn tree(&self, repo: &str, commit: &str) -> Option<Vec<TreeEntry>> {
            (self.0.iter())
                .find(|(top, c, _)| *top == repo && *c == commit)
                .map(|(.., tree)| tree.clone())
        }
    }

    #[test]
    fn uncommitted_by_ids_down_through_submodules() {
        let git = FakeGit(vec![
            (
                "/w",
                "c1",
                vec![
                    blob("lib/a.temper", "a"),
                    TreeEntry {
                        kind: "commit".into(),
                        id: "c2".into(),
                        path: "lib/sub".into(),
                    },
                ],
            ),
            (
                "/w/lib/sub",
                "c2",
                vec![blob("s.temper", "s"), blob("t.temper", "t")],
            ),
            // Not the commit the parent records, so not what's compared.
            ("/w/lib/sub", "c3", vec![blob("t.temper", "t edited")]),
        ]);
        let read = [
            ("lib/a.temper", "/w/lib/a.temper", "a"),
            ("lib/b.temper", "/w/lib/b.temper", "untracked"),
            ("lib/sub/s.temper", "/w/lib/sub/s.temper", "s"),
            ("lib/sub/t.temper", "/w/lib/sub/t.temper", "t edited"),
            (
                "elsewhere.temper",
                "/elsewhere/e.temper",
                "in no repository",
            ),
        ];
        let paths: Vec<(String, String)> = read
            .iter()
            .map(|(n, p, _)| (n.to_string(), p.to_string()))
            .collect();
        let snapshot: Files = (read.iter())
            .map(|(n, _, t)| (n.to_string(), t.as_bytes().to_vec()))
            .collect();
        assert_eq!(
            uncommitted(&git, "/w/lib", "c1", &paths, &snapshot),
            ["elsewhere.temper", "lib/b.temper", "lib/sub/t.temper"]
        );
        // Without Git, nothing can be shown to be committed.
        let all = uncommitted(&crate::git::NoGit, "/w/lib", "c1", &paths, &snapshot);
        assert_eq!(all.len(), read.len());
    }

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
