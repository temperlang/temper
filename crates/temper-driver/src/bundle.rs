//! `temper bundle`: each library's published bundle (temperlang/rfcs,
//! `rfcs/719-library-bundles`; the format is [`temper_bundle`]'s).
//!
//! - **The work root, as other commands take it.**  It's built once, and
//!   each library in it gets a bundle, or those chosen, or all but those
//!   excluded: a project publishes the libraries it means to, the others
//!   being, say, examples or tools.
//! - **All or nothing, and every problem said.**  A library that can't be
//!   bundled doesn't stop the others being tried, so one run says all
//!   that's wrong, but if any can't, none is written, so a run leaves
//!   no partial set to publish.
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
//! - **Extras** are what goes in a bundle that isn't source ([`Extras`]):
//!   legalese, for every bundle, and READMEs, by library.  They're given,
//!   not found, since one may be outside every library, as a license or
//!   a README about a whole project, and the scan can't tell them from
//!   what the build reads.  Paths to them are from the current directory,
//!   but each goes in `readmes/` or `legalese/` by its path from the
//!   extras' root ([`placed`]), the deepest directory that holds the work
//!   root and all of the bundle's extras, so a bundle is the same from
//!   whatever directory it's made, and names nothing above that root.
//!   Paths are simplified by their text, `..` and all, not by following
//!   symbolic links, so each is named as given; a link is followed only
//!   to read the file.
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
use temper_frontend::library_tests::problem;
use temper_frontend::log::LogFormat;
use temper_frontend::log::record;
use temper_frontend::project::{CONFIG_FILE, LibrarySources, find_libraries};
use temper_frontend::sources::Sources;
use temper_os::path::slashed;
use temper_tmpl::Backend;

/// What to bundle, and how.
pub struct Request<'a> {
    /// The libraries to bundle, by name; or, if none, all but those
    /// excluded.
    pub only: &'a [String],
    /// Libraries not to bundle, by name.
    pub exclude: &'a [String],
    /// What goes in bundles besides what's built.
    pub extras: &'a Extras,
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

/// What goes in bundles that isn't source, as `--bundle-extras` gives
/// it: a JSON object with `legalese`, a list of paths, for every bundle,
/// and `libraries`, an object keyed by library name, each value an
/// object of that library's extras, so far only `readmes`, a list of
/// paths.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Extras {
    /// License, notice, and copyright files, by relative path, for every
    /// bundle's `legalese/` directory.
    pub legalese: Vec<PathBuf>,
    /// Each library's own, by its name.
    pub libraries: BTreeMap<String, LibraryExtras>,
}

/// What goes in one library's bundle that isn't source.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LibraryExtras {
    /// READMEs, by path, for its `readmes/` directory.
    pub readmes: Vec<PathBuf>,
}

/// `--bundle-extras`' JSON; or why it isn't extras. A key it doesn't
/// know is an error, not ignored, so a misspelling doesn't quietly leave
/// something out.
pub fn parse_extras(json: &str) -> Result<Extras, String> {
    use serde_json::Value;
    let not = |why: String| Err(format!("--bundle-extras: {why}"));
    let paths = |what: &str, value: Value| -> Result<Vec<PathBuf>, String> {
        let Value::Array(items) = value else {
            return Err(format!("--bundle-extras: {what} isn't a list"));
        };
        (items.into_iter())
            .map(|item| match item {
                Value::String(path) => Ok(PathBuf::from(path)),
                _ => Err(format!("--bundle-extras: {what} aren't all paths")),
            })
            .collect()
    };
    let Ok(Value::Object(top)) = serde_json::from_str::<Value>(json) else {
        return not("not a JSON object".into());
    };
    let mut extras = Extras::default();
    for (key, value) in top {
        match key.as_str() {
            "legalese" => extras.legalese = paths("legalese", value)?,
            "libraries" => {
                let Value::Object(libraries) = value else {
                    return not("libraries isn't an object keyed by library name".into());
                };
                for (library, value) in libraries {
                    let Value::Object(fields) = value else {
                        return not(format!("{library}'s extras aren't an object"));
                    };
                    let mut own = LibraryExtras::default();
                    for (key, value) in fields {
                        match key.as_str() {
                            "readmes" => {
                                own.readmes = paths(&format!("{library}'s readmes"), value)?
                            }
                            key => {
                                return not(format!(
                                    "{library}: {key:?} isn't an extra (readmes is)"
                                ));
                            }
                        }
                    }
                    extras.libraries.insert(library, own);
                }
            }
            key => {
                return not(format!(
                    "{key:?} isn't an extra (legalese and libraries are)"
                ));
            }
        }
    }
    Ok(extras)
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

/// Why a bundle can't be made: a log record's template, and its text.
type Why = (&'static str, String);

/// Makes a bundle for each library under `root` that's chosen, writing
/// what the build says to `out` and `err`, and each problem to `err` as
/// [`Request::log`] says; or, if there were any, how many, having
/// written no bundle. `sources` should keep what's read
/// ([`Sources::keeping_reads`]), or no library has a snapshot.
pub fn bundle(
    sources: &Sources,
    root: &str,
    request: &Request,
    out: &mut dyn Write,
    err: &mut dyn Write,
) -> Result<Vec<Made>, usize> {
    let mut problems = 0;
    let say = |err: &mut dyn Write, (template, text): Why| {
        problem(request.log, err, template, &text, &[]);
        1
    };
    let classes = crate::Registry::built_in().config_classes();
    let libraries = find_libraries(sources, root, &classes);
    let chosen = match choose(&libraries, root, request) {
        Ok(chosen) => chosen,
        Err(whys) => {
            for why in whys {
                problems += say(err, why);
            }
            return Err(problems);
        }
    };
    // Legalese, and each library's version and READMEs, checked before
    // building. Paths are from the current directory, as the work root's.
    let cwd = std::env::current_dir().unwrap_or_default();
    let work_root = lexical(&cwd, Path::new(root));
    let legalese = match read_extras(&cwd, "legalese", &request.extras.legalese) {
        Ok(legalese) => legalese,
        Err(why) => {
            problems += say(err, ("ExtrasUnreadable", why));
            Vec::new()
        }
    };
    let mut given = Vec::new();
    for library in &chosen {
        let own = request.extras.libraries.get(&library.config.name);
        let extras = read_extras(&cwd, "README", own.map_or(&[][..], |e| &e.readmes))
            .map_err(|why| ("ExtrasUnreadable", why))
            .and_then(|readmes| {
                placed(&work_root, &legalese, &readmes).map_err(|why| ("ExtrasOutOfReach", why))
            });
        match (version(library), extras) {
            (Ok(version), Ok(extras)) => given.push((*library, version, extras)),
            (version, extras) => {
                for why in [version.err(), extras.err()].into_iter().flatten() {
                    problems += say(err, why);
                }
            }
        }
    }

    let options = build::Options {
        log: request.log,
        keep_written: true,
        ..build::Options::default()
    };
    let Some(built) = build::build(sources, root, request.backends, options, out, err) else {
        let why = ("NothingToBuild", format!("nothing under {root} to build"));
        return Err(problems + say(err, why));
    };
    let mut tarballs = Vec::new();
    for (library, version, extras) in given {
        let made = library_bundle(&built, root, library, version, extras, request, err)
            .map_err(|why| ("NotBundled", why))
            .and_then(|b| match b.tarball() {
                Ok(bytes) => Ok((b.top(), bytes)),
                Err(p) => Err(("NotBundled", format!("{}: {}", b.name, p.0))),
            });
        match made {
            Ok(tarball) => tarballs.push(tarball),
            Err(why) => problems += say(err, why),
        }
    }
    if problems > 0 {
        return Err(problems);
    }
    write_all(request.out_dir, tarballs).map_err(|why| say(err, why))
}

/// The libraries `request` chooses; or every reason it doesn't make
/// sense: a name no library has, extras for one not chosen, or none
/// chosen.
fn choose<'l>(
    libraries: &'l [LibrarySources],
    root: &str,
    request: &Request,
) -> Result<Vec<&'l LibrarySources>, Vec<Why>> {
    let named = |name: &str| libraries.iter().any(|l| l.config.name == name);
    let mut whys: Vec<Why> = Vec::new();
    if !request.only.is_empty() && !request.exclude.is_empty() {
        let why = "--library and --exclude-library don't go together";
        whys.push(("BundleChoice", why.into()));
    }
    let given = (request.only.iter())
        .chain(request.exclude)
        .chain(request.extras.libraries.keys());
    let mut unknown: Vec<&String> = given.filter(|n| !named(n)).collect();
    unknown.sort();
    unknown.dedup();
    for name in unknown {
        whys.push((
            "NoSuchLibrary",
            format!("no library named {name} under {root}"),
        ));
    }
    let wanted = |name: &String| match request.only {
        [] => !request.exclude.contains(name),
        only => only.contains(name),
    };
    for name in (request.extras.libraries.keys()).filter(|n| named(n) && !wanted(n)) {
        let why = format!("{name} has extras but isn't bundled");
        whys.push(("BundleChoice", why));
    }
    let chosen: Vec<&LibrarySources> = (libraries.iter())
        .filter(|l| wanted(&l.config.name))
        .collect();
    if chosen.is_empty() && whys.is_empty() {
        whys.push(("BundleChoice", format!("no library under {root} to bundle")));
    }
    match whys.is_empty() {
        true => Ok(chosen),
        false => Err(whys),
    }
}

/// Writes each bundle, by its top directory's name, in `dir`: each to a
/// name of its own first, then all renamed, so a failure leaves none
/// written, nor any bundle that was there before changed.
fn write_all(dir: &Path, tarballs: Vec<(String, Vec<u8>)>) -> Result<Vec<Made>, Why> {
    let unwritable =
        |path: &Path, e: std::io::Error| ("BundleUnwritable", format!("{}: {e}", path.display()));
    std::fs::create_dir_all(dir).map_err(|e| unwritable(dir, e))?;
    let mut written: Vec<(PathBuf, PathBuf, String)> = Vec::new();
    let mut failed = None;
    for (top, bytes) in &tarballs {
        let path = dir.join(format!("{top}.tar.gz"));
        let part = dir.join(format!(".{top}.tar.gz.part"));
        match std::fs::write(&part, bytes) {
            Ok(()) => written.push((part, path, sha256_hex(bytes))),
            Err(e) => {
                failed = Some(unwritable(&part, e));
                break;
            }
        }
    }
    if let Some(why) = failed {
        for (part, ..) in &written {
            let _ = std::fs::remove_file(part);
        }
        return Err(why);
    }
    let mut made = Vec::new();
    for (part, path, sha256) in written {
        std::fs::rename(&part, &path).map_err(|e| unwritable(&path, e))?;
        made.push(Made { path, sha256 });
    }
    Ok(made)
}

/// A library's version: only its config's, which is in the snapshot, so
/// the source's digest covers it; or [`UNVERSIONED`] where it gives none.
fn version(library: &LibrarySources) -> Result<String, Why> {
    let name = &library.config.name;
    match library.config.get("version") {
        None => Ok(UNVERSIONED.to_string()),
        Some(v) if !is_semver(v) => Err((
            "NotSemVer",
            format!(
                "{}/{CONFIG_FILE}: {name}'s version, {v}, isn't a semantic version",
                library.root
            ),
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
    extras: Placed,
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
        let text = format!(
            "warning: {name}: {which}, so its bundle can't be published \
             (.tempermeta/source/uncommitted lists what differs)"
        );
        let _ = match request.log {
            LogFormat::Text => writeln!(err, "{text}"),
            LogFormat::Json => {
                let values = [name.as_str().into(), commit.into(), first.as_str().into()];
                let text = text.trim_start_matches("warning: ");
                writeln!(
                    err,
                    "{}",
                    record("warning", "Uncommitted", None, &values, text)
                )
            }
        };
    }
    Ok(Bundle {
        version,
        snapshot,
        git_head,
        uncommitted,
        readmes: extras.readmes,
        legalese: extras.legalese,
        extras_parents: extras.parents,
        compiler: Compiler {
            version: crate::version::built().to_string(),
            commit: crate::version::commit_full().map(str::to_string),
            sha256: (std::env::current_exe().ok()).and_then(|exe| executable_sha256(&exe)),
        },
        outputs,
        name,
    })
}

/// An extras file: where it is, absolute and simplified ([`lexical`]),
/// and its bytes.
type Extra = (PathBuf, Vec<u8>);

/// Each extras file, from `paths`, which are from `cwd`; or why one
/// can't be read, `what` saying what it was to be.
fn read_extras(cwd: &Path, what: &str, paths: &[PathBuf]) -> Result<Vec<Extra>, String> {
    let read = |path: &PathBuf| {
        let shown = slashed(&path.to_string_lossy());
        // Read through any symbolic link, but named by the path given.
        let bytes = std::fs::read(path).map_err(|e| format!("{what} {shown}: {e}"))?;
        Ok((lexical(cwd, path), bytes))
    };
    paths.iter().map(read).collect()
}

/// `path`, absolute from `cwd`, with `.` and `..` simplified away by its
/// text, not by following symbolic links, so a path is named as given;
/// `..` at the top stays at the top.
fn lexical(cwd: &Path, path: &Path) -> PathBuf {
    use std::path::Component;
    let mut out = PathBuf::new();
    for component in cwd.join(path).components() {
        match component {
            Component::CurDir => {}
            Component::ParentDir => {
                if matches!(out.components().next_back(), Some(Component::Normal(_))) {
                    out.pop();
                }
            }
            other => out.push(other),
        }
    }
    out
}

/// A bundle's extras, named from their root: the deepest directory that
/// holds the work root and every one of them.
#[derive(Debug, Default, PartialEq, Eq)]
struct Placed {
    /// How many parents of the work root the extras' root is.
    parents: usize,
    readmes: Files,
    legalese: Files,
}

/// The legalese and READMEs, by their paths from their root, which is
/// the work root's `parents`th parent; or why they can't be: their root
/// would be the file system's, or they share none with the work root, as
/// on different drives, so their names would say where they are on the
/// machine; or one isn't UTF-8.
fn placed(work_root: &Path, legalese: &[Extra], readmes: &[Extra]) -> Result<Placed, String> {
    use std::path::Component;
    let dir = |path: &Path| path.parent().unwrap_or(path).to_path_buf();
    let all = legalese.iter().chain(readmes);
    let mut root: Vec<Component> = work_root.components().collect();
    for (path, _) in all.clone() {
        let parent = dir(path);
        let shared = (root.iter())
            .zip(parent.components())
            .take_while(|(a, b)| *a == b)
            .count();
        root.truncate(shared);
        if !root.iter().any(|c| matches!(c, Component::Normal(_))) {
            let shown = slashed(&path.to_string_lossy());
            return Err(format!(
                "{shown} and the work root share no directory but the file \
                 system's root, so its name would say where it is; put the \
                 extras and the work root in one directory"
            ));
        }
    }
    let root: PathBuf = root.iter().collect();
    let name = |path: &Path| -> Result<String, String> {
        let rest = path.strip_prefix(&root).unwrap_or(path);
        let parts: Option<Vec<&str>> = rest.components().map(|c| c.as_os_str().to_str()).collect();
        parts
            .map(|parts| parts.join("/"))
            .ok_or_else(|| format!("{} isn't UTF-8", path.display()))
    };
    let files = |extras: &[Extra]| -> Result<Files, String> {
        (extras.iter())
            .map(|(path, bytes)| Ok((name(path)?, bytes.clone())))
            .collect()
    };
    Ok(Placed {
        parents: work_root.components().count() - root.components().count(),
        readmes: files(readmes)?,
        legalese: files(legalese)?,
    })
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
    fn paths_simplify_by_their_text() {
        let cwd = Path::new("/w/project/src");
        assert_eq!(
            lexical(cwd, Path::new("../LICENSE")),
            Path::new("/w/project/LICENSE")
        );
        assert_eq!(
            lexical(cwd, Path::new("./a/./b/../c")),
            Path::new("/w/project/src/a/c")
        );
        assert_eq!(lexical(cwd, Path::new("/x/../../y")), Path::new("/y"));
    }

    #[test]
    fn extras_are_named_from_their_shared_root() {
        let extra = |p: &str| (PathBuf::from(p), p.as_bytes().to_vec());
        let work_root = Path::new("/w/project/src");
        let legalese = [extra("/w/project/LICENSE"), extra("/w/project/docs/NOTICE")];
        let readmes = [extra("/w/project/src/bar/README.md")];
        let got = placed(work_root, &legalese, &readmes).unwrap();
        assert_eq!(got.parents, 1);
        assert_eq!(
            got.legalese.keys().collect::<Vec<_>>(),
            ["LICENSE", "docs/NOTICE"]
        );
        assert_eq!(
            got.readmes.keys().collect::<Vec<_>>(),
            ["src/bar/README.md"]
        );
        // All within the work root: no climb.
        let inside = placed(work_root, &[], &[extra("/w/project/src/README.md")]).unwrap();
        assert_eq!(
            (
                inside.parents,
                inside.readmes.keys().next().unwrap().as_str()
            ),
            (0, "README.md")
        );
        // Nothing but the file system's root in common.
        let far = placed(work_root, &[extra("/etc/LICENSE")], &[]);
        assert!(far.unwrap_err().contains("share no directory"));
        assert_eq!(placed(work_root, &[], &[]).unwrap(), Placed::default());
    }
}
