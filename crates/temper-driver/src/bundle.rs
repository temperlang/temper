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
//!   That's listed in the bundle, not said, unless
//!   [`Request::strict_rev`] asks for it, and then it's an error, as is
//!   Git being unable to say.
//! - **`prod`** asks for a production build (Temper RFC 685), which doesn't
//!   exist yet, so for now it changes nothing.

use crate::build::{self, error_count};
use crate::git::GitTool;
use std::collections::BTreeMap;
use std::io::Write;
use std::path::{Path, PathBuf};
use temper_bundle::{Bundle, Compiler, Files, SemVer, sha256_hex, unversioned};
use temper_frontend::library_tests::problem;
use temper_frontend::log::{LogFormat, Value, quoted};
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
    /// A production build, when there is one (Temper RFC 685).
    pub prod: bool,
    /// Whether a library is bundled only if Git shows every file the
    /// build read for it is as the commit checked out has it: none
    /// untracked or unstaged ([`uncommitted`]).  Without it, what isn't
    /// is listed in the bundle but not said.
    pub strict_rev: bool,
    /// Where the bundles go.
    pub out_dir: &'a Path,
    /// What's asked of Git ([`crate::git`]): [`crate::git::Git`], or
    /// [`crate::git::NoGit`] for bundles made without it.
    pub git: &'a dyn GitTool,
}

/// Where `temper bundle` says what's wrong: each problem written to
/// `err` as `log` says, a line, or a JSON record with its template and
/// the values its text is made from ([`temper_frontend::log`]), and
/// counted, so a run can say how many there were.  A helper that finds
/// problems says each here, and gives back what it made, or none, rather
/// than handing its caller a message to say.
pub struct Problems<'w> {
    pub log: LogFormat,
    pub err: &'w mut dyn Write,
    /// How many have been said.
    pub count: usize,
}

impl<'w> Problems<'w> {
    pub fn new(log: LogFormat, err: &'w mut dyn Write) -> Problems<'w> {
        Problems { log, err, count: 0 }
    }

    /// Says one: its template, its text, and what the text is made from.
    pub fn say(&mut self, template: &str, text: &str, values: &[Value]) {
        problem(self.log, self.err, template, text, values);
        self.count += 1;
    }

    /// Says one that knows how to say itself: its text, or its record.
    pub fn report(&mut self, problem: &dyn Problem) {
        self.say(problem.template(), &problem.to_string(), &problem.values());
    }
}

/// A problem a command reports, which knows how to say itself: what it
/// displays is its text, for people, and its template and values, its
/// kind and what the text is made from, are for `--logformat json`'s
/// records.  The code that finds a problem picks one; it doesn't word it.
pub trait Problem: std::fmt::Display {
    /// Its kind, as records name it, as `NoSuchLibrary`.
    fn template(&self) -> &'static str;
    /// What its text is made from, in order.
    fn values(&self) -> Vec<Value>;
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

/// `--bundle-extras`' JSON, as extras; or none, having said every way it
/// isn't, each where it is in the JSON, as a JSONPath
/// (`$.libraries["a"].readmes[0]`).  A key it doesn't know is a problem,
/// not ignored, so a misspelling doesn't quietly leave something out.
pub fn parse_extras(json: &str, problems: &mut Problems) -> Option<Extras> {
    use serde_json::Value as Json;
    fn wrong(problems: &mut Problems, at: &str, should: &str) {
        let text = format!("--bundle-extras: {at} should be {should}");
        problems.say("ExtrasMistyped", &text, &[at.into(), should.into()]);
    }
    fn unknown(problems: &mut Problems, at: &str, key: &str, known: &str) {
        let text = format!(
            "--bundle-extras: {at}: {} isn't an extra ({known})",
            quoted(key)
        );
        problems.say("ExtrasUnknown", &text, &[at.into(), key.into()]);
    }
    fn paths(problems: &mut Problems, at: &str, value: Json) -> Vec<PathBuf> {
        let Json::Array(items) = value else {
            wrong(problems, at, "a list of paths");
            return Vec::new();
        };
        let mut paths = Vec::new();
        for (i, item) in items.into_iter().enumerate() {
            match item {
                Json::String(path) => paths.push(PathBuf::from(path)),
                _ => wrong(problems, &format!("{at}[{i}]"), "a path"),
            }
        }
        paths
    }
    let before = problems.count;
    let top = match serde_json::from_str::<Json>(json) {
        Ok(Json::Object(top)) => top,
        Ok(_) => {
            wrong(problems, "$", "an object");
            return None;
        }
        Err(e) => {
            let (line, column) = (e.line(), e.column());
            let text = format!("--bundle-extras isn't JSON: see line {line}, column {column}");
            problems.say("ExtrasNotJson", &text, &[line.into(), column.into()]);
            return None;
        }
    };
    let mut extras = Extras::default();
    for (key, value) in top {
        match key.as_str() {
            "legalese" => extras.legalese = paths(problems, "$.legalese", value),
            "libraries" => {
                let Json::Object(libraries) = value else {
                    wrong(problems, "$.libraries", "an object keyed by library name");
                    continue;
                };
                for (library, value) in libraries {
                    let at = format!("$.libraries[{}]", quoted(&library));
                    let Json::Object(fields) = value else {
                        wrong(problems, &at, "an object");
                        continue;
                    };
                    let mut own = LibraryExtras::default();
                    for (key, value) in fields {
                        match key.as_str() {
                            "readmes" => {
                                own.readmes = paths(problems, &format!("{at}.readmes"), value)
                            }
                            key => unknown(problems, &at, key, "readmes is"),
                        }
                    }
                    extras.libraries.insert(library, own);
                }
            }
            key => unknown(problems, "$", key, "legalese and libraries are"),
        }
    }
    (problems.count == before).then_some(extras)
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

/// Makes a bundle for each library under `root` that's chosen, writing
/// what the build says to `out` and `problems.err`; or none, having said
/// every problem to `problems` and written no bundle. `sources` should
/// keep what's read ([`Sources::keeping_reads`]), or no library has a
/// snapshot.
pub fn bundle(
    sources: &Sources,
    root: &str,
    request: &Request,
    out: &mut dyn Write,
    problems: &mut Problems,
) -> Option<Vec<Made>> {
    let before = problems.count;
    let classes = crate::Registry::built_in().config_classes();
    let libraries = find_libraries(sources, root, &classes);
    let chosen = choose(&libraries, root, request, problems)?;
    // Legalese, and each library's version and READMEs, checked before
    // building. Paths are from the current directory, as the work root's.
    let cwd = std::env::current_dir().unwrap_or_default();
    let work_root = lexical(&cwd, Path::new(root));
    // Legalese out of reach is said once, not for every bundle.
    let legalese = read_extras(&cwd, "legalese", &request.extras.legalese, problems)
        .filter(|legalese| placed(&work_root, legalese, &[], problems).is_some());
    let mut given = Vec::new();
    for library in &chosen {
        let version = version(library, problems);
        let own = request.extras.libraries.get(&library.config.name);
        let readmes = read_extras(&cwd, "README", own.map_or(&[], |e| &e.readmes), problems);
        // READMEs are checked even if legalese failed, so all is said.
        let extras = readmes.and_then(|readmes| {
            placed(
                &work_root,
                legalese.as_deref().unwrap_or(&[]),
                &readmes,
                problems,
            )
        });
        if let (Some(version), Some(extras), Some(_)) = (version, extras, &legalese) {
            given.push((*library, version, extras));
        }
    }

    let options = build::Options {
        log: problems.log,
        keep_written: true,
        ..build::Options::default()
    };
    let Some(built) = build::build(sources, root, request.backends, options, out, problems.err)
    else {
        let text = format!("nothing under {root} to build");
        problems.say("NothingToBuild", &text, &[root.into()]);
        return None;
    };
    let mut tarballs = Vec::new();
    for (library, version, extras) in given {
        let Some(b) = library_bundle(&built, root, library, version, extras, request, problems)
        else {
            continue;
        };
        match b.tarball() {
            Ok(bytes) => tarballs.push((b.top(), bytes)),
            Err(found) => {
                for p in found {
                    let values: Vec<Value> = (std::iter::once(b.name.as_str()))
                        .chain(p.values())
                        .map(Value::from)
                        .collect();
                    problems.say(p.template(), &format!("{}: {p}", b.name), &values);
                }
            }
        }
    }
    if problems.count > before {
        return None;
    }
    write_all(request.out_dir, tarballs, problems)
}

/// The libraries `request` chooses; or none, having said every reason it
/// doesn't make sense: a name no library has, extras for one not chosen,
/// or none chosen.
fn choose<'l>(
    libraries: &'l [LibrarySources],
    root: &str,
    request: &Request,
    problems: &mut Problems,
) -> Option<Vec<&'l LibrarySources>> {
    let before = problems.count;
    let named = |name: &str| libraries.iter().any(|l| l.config.name == name);
    if !request.only.is_empty() && !request.exclude.is_empty() {
        let text = "--library and --exclude-library don't go together";
        problems.say("LibraryFlagsClash", text, &[]);
    }
    let given = (request.only.iter())
        .chain(request.exclude)
        .chain(request.extras.libraries.keys());
    let mut unknown: Vec<&String> = given.filter(|n| !named(n)).collect();
    unknown.sort();
    unknown.dedup();
    for name in unknown {
        let text = format!("no library named {name} under {root}");
        problems.say("NoSuchLibrary", &text, &[name.as_str().into(), root.into()]);
    }
    let wanted = |name: &String| match request.only {
        [] => !request.exclude.contains(name),
        only => only.contains(name),
    };
    for name in (request.extras.libraries.keys()).filter(|n| named(n) && !wanted(n)) {
        let text = format!("{name} has extras but isn't bundled");
        problems.say("ExtrasNotBundled", &text, &[name.as_str().into()]);
    }
    let chosen: Vec<&LibrarySources> = (libraries.iter())
        .filter(|l| wanted(&l.config.name))
        .collect();
    if chosen.is_empty() && problems.count == before {
        let text = format!("no library under {root} to bundle");
        problems.say("NothingToBundle", &text, &[root.into()]);
    }
    (problems.count == before).then_some(chosen)
}

/// Writes each bundle, by its top directory's name, in `dir`: each to a
/// name of its own first, then all renamed, so a failure to write one
/// leaves none written, nor any bundle that was there before changed;
/// or none, having said what couldn't be written.
fn write_all(
    dir: &Path,
    tarballs: Vec<(String, Vec<u8>)>,
    problems: &mut Problems,
) -> Option<Vec<Made>> {
    let unwritable = |problems: &mut Problems, path: &Path, e: std::io::Error| {
        let shown = slashed(&path.to_string_lossy());
        let why = e.to_string();
        let text = format!("can't write {shown}: {why}");
        problems.say("BundleUnwritable", &text, &[shown.into(), why.into()]);
    };
    if let Err(e) = std::fs::create_dir_all(dir) {
        unwritable(problems, dir, e);
        return None;
    }
    let mut written: Vec<(PathBuf, PathBuf, String)> = Vec::new();
    for (top, bytes) in &tarballs {
        let path = dir.join(format!("{top}.tar.gz"));
        let part = dir.join(format!(".{top}.tar.gz.part"));
        match std::fs::write(&part, bytes) {
            Ok(()) => written.push((part, path, sha256_hex(bytes))),
            Err(e) => {
                unwritable(problems, &part, e);
                for (part, ..) in &written {
                    let _ = std::fs::remove_file(part);
                }
                return None;
            }
        }
    }
    let mut made = Vec::new();
    let mut parts = written.into_iter();
    while let Some((part, path, sha256)) = parts.next() {
        if let Err(e) = std::fs::rename(&part, &path) {
            unwritable(problems, &path, e);
            for (part, ..) in parts {
                let _ = std::fs::remove_file(part);
            }
            let _ = std::fs::remove_file(&part);
            return None;
        }
        made.push(Made { path, sha256 });
    }
    Some(made)
}

/// A library's version: only its config's, which is in the snapshot, so
/// the source's digest covers it; or [`temper_bundle::UNVERSIONED`] where
/// it gives none; or none, having said it isn't a semantic version.
fn version(library: &LibrarySources, problems: &mut Problems) -> Option<SemVer> {
    let name = &library.config.name;
    let Some(given) = library.config.get("version") else {
        return Some(unversioned());
    };
    match given.parse::<SemVer>() {
        Ok(version) => Some(version),
        Err(e) => {
            // temper-semver says why, naming the text.
            let why = e.to_string();
            let config = format!("{}/{CONFIG_FILE}", library.root);
            let text = format!("{config}: {name}'s version: {why}");
            let values = [
                config.into(),
                name.as_str().into(),
                given.into(),
                why.into(),
            ];
            problems.say("NotSemVer", &text, &values);
            None
        }
    }
}

/// One library's bundle, from the build; or none, having said every
/// reason it can't have one: it, or a library it uses, had errors, or a
/// backend failed it.
fn library_bundle(
    built: &build::Built,
    root: &str,
    library: &LibrarySources,
    version: SemVer,
    extras: Placed,
    request: &Request,
    problems: &mut Problems,
) -> Option<Bundle> {
    let before = problems.count;
    let name = library.config.name.clone();
    let used = uses(&built.uses, &name);
    for used in &used {
        if let Some((_, n)) = built.errors.iter().find(|(l, _)| l == used) {
            let text = format!("{name} isn't bundled: {used} has {}", error_count(*n));
            let values = [name.as_str().into(), used.as_str().into(), (*n).into()];
            problems.say("UsesErrors", &text, &values);
        }
    }
    for (_, backend, result) in built.results.iter().filter(|(l, ..)| *l == name) {
        // The build has said why (`NotBuilt`).
        if result.is_err() {
            let text = format!("{name} isn't bundled: its {backend} translation failed");
            problems.say(
                "NotTranslated",
                &text,
                &[name.as_str().into(), (*backend).into()],
            );
        }
    }
    if !built.read.iter().any(|(l, ..)| *l == name) {
        let text = format!("{name} isn't bundled: it wasn't built");
        problems.say("LibraryNotBuilt", &text, &[name.as_str().into()]);
    }
    if problems.count > before {
        return None;
    }
    // What it and the libraries it uses were built from, by their paths
    // under the work root.
    let mut snapshot = Files::new();
    // Each file as read: its name in the snapshot, and where it is.
    let mut paths: Vec<(String, String)> = Vec::new();
    let work_root = absolute_or_say(root, problems)?;
    for (_, at, files) in built.read.iter().filter(|(l, ..)| used.contains(l)) {
        let Some(at) = absolute_or_say(at, problems) else {
            continue;
        };
        // Under it by whole names: `/w/rootx` isn't under `/w/root`.
        let under = (at.strip_prefix(&work_root))
            .filter(|rest| rest.is_empty() || rest.starts_with('/'))
            .map(|rest| rest.trim_start_matches('/'));
        let Some(under) = under else {
            let text = format!("{at} isn't under the work root, {work_root}");
            let values = [at.as_str().into(), work_root.as_str().into()];
            problems.say("OutsideWorkRoot", &text, &values);
            continue;
        };
        for (path, bytes) in files {
            let name = match under {
                "" => path.clone(),
                under => format!("{under}/{path}"),
            };
            paths.push((name.clone(), format!("{at}/{path}")));
            snapshot.insert(name, bytes.clone());
        }
    }
    let outputs: BTreeMap<String, Files> = (built.written.iter())
        .filter(|(l, ..)| *l == name)
        .map(|(_, backend, files)| (backend.to_string(), files.clone()))
        .collect();
    if outputs.is_empty() {
        let text = format!("{name} isn't bundled: no translation of it was built");
        problems.say("NotTranslated", &text, &[name.as_str().into()]);
    }
    if problems.count > before {
        return None;
    }
    let git_head = request.git.head(&library.root);
    let uncommitted = match &git_head {
        Some(head) => uncommitted(request.git, &library.root, head, &paths, &snapshot),
        None => Vec::new(),
    };
    if request.strict_rev {
        match (&git_head, &uncommitted[..]) {
            (None, _) => {
                let text = format!(
                    "{name} isn't bundled: --strict-rev needs Git to show its \
                     files are as the commit checked out has them, and Git \
                     can't say"
                );
                problems.say("StrictRevNoGit", &text, &[name.as_str().into()]);
            }
            (Some(head), [first, ..]) => {
                let commit = &head[..head.len().min(12)];
                let n = uncommitted.len();
                let which = match n {
                    1 => format!("{first} isn't as commit {commit} has it"),
                    n => format!(
                        "{first} and {} more aren't as commit {commit} has them",
                        n - 1
                    ),
                };
                let text = format!("{name} isn't bundled under --strict-rev: {which}");
                let values = [
                    name.as_str().into(),
                    commit.into(),
                    first.as_str().into(),
                    n.into(),
                ];
                problems.say("Uncommitted", &text, &values);
            }
            (Some(_), []) => {}
        }
        if problems.count > before {
            return None;
        }
    }
    Some(Bundle {
        version,
        snapshot,
        git_head,
        uncommitted,
        readmes: extras.readmes,
        legalese: extras.legalese,
        extras_parents: extras.parents,
        compiler: Compiler {
            version: compiler_version(),
            commit: crate::version::commit_full().map(str::to_string),
            sha256: (std::env::current_exe().ok()).and_then(|exe| executable_sha256(&exe)),
        },
        outputs,
        name,
    })
}

/// This compiler's version, as `temper --version` spells it, which is
/// always a semantic version.
fn compiler_version() -> SemVer {
    let text = crate::version::built().to_string();
    (text.parse()).unwrap_or_else(|_| panic!("the compiler's version, {text}, isn't SemVer"))
}

/// An extras file: where it is, absolute and simplified ([`lexical`]),
/// and its bytes.
type Extra = (PathBuf, Vec<u8>);

/// Each extras file, from `paths`, which are from `cwd`; or none, having
/// said each that can't be read, `what` saying what it was to be.
fn read_extras(
    cwd: &Path,
    what: &str,
    paths: &[PathBuf],
    problems: &mut Problems,
) -> Option<Vec<Extra>> {
    let before = problems.count;
    let mut read = Vec::new();
    for path in paths {
        // Read through any symbolic link, but named by the path given.
        match std::fs::read(path) {
            Ok(bytes) => read.push((lexical(cwd, path), bytes)),
            Err(e) => {
                let shown = slashed(&path.to_string_lossy());
                let why = e.to_string();
                let text = format!("{what} {shown}: {why}");
                let values = [what.into(), shown.into(), why.into()];
                problems.say("ExtrasUnreadable", &text, &values);
            }
        }
    }
    (problems.count == before).then_some(read)
}

/// `path`, absolute from `cwd`, with `.` and `..` simplified away by its
/// text, not by following symbolic links, so a path is named as given;
/// `..` at the top stays at the top.  The standard library's
/// `Path::normalize_lexically` will do this once it's stable
/// (rust-lang/rust#134694); `std::path::absolute` keeps `..` on Unix.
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
/// the work root's `parents`th parent; or none, having said why they
/// can't be: their root would be the file system's, or they share none
/// with the work root, as on different drives, so their names would say
/// where they are on the machine; or a name isn't UTF-8.
fn placed(
    work_root: &Path,
    legalese: &[Extra],
    readmes: &[Extra],
    problems: &mut Problems,
) -> Option<Placed> {
    use std::path::Component;
    let dir = |path: &Path| path.parent().unwrap_or(path).to_path_buf();
    let mut root: Vec<Component> = work_root.components().collect();
    for (path, _) in legalese.iter().chain(readmes) {
        let parent = dir(path);
        let shared = (root.iter())
            .zip(parent.components())
            .take_while(|(a, b)| *a == b)
            .count();
        root.truncate(shared);
        if !root.iter().any(|c| matches!(c, Component::Normal(_))) {
            let shown = slashed(&path.to_string_lossy());
            let text = format!(
                "{shown} and the work root share no directory but the file \
                 system's root, so its name would say where it is; put the \
                 extras and the work root in one directory"
            );
            problems.say("ExtrasOutOfReach", &text, &[shown.into()]);
            return None;
        }
    }
    let root: PathBuf = root.iter().collect();
    let before = problems.count;
    let mut files = |extras: &[Extra]| -> Files {
        let mut files = Files::new();
        for (path, bytes) in extras {
            let rest = path.strip_prefix(&root).unwrap_or(path);
            let parts: Option<Vec<&str>> =
                rest.components().map(|c| c.as_os_str().to_str()).collect();
            match parts {
                Some(parts) => {
                    files.insert(parts.join("/"), bytes.clone());
                }
                None => {
                    let shown = slashed(&path.to_string_lossy());
                    let text = format!("{shown} isn't UTF-8, as a name in a bundle must be");
                    problems.say("PathNotUtf8", &text, &[shown.into()]);
                }
            }
        }
        files
    };
    let readmes = files(readmes);
    let legalese = files(legalese);
    (problems.count == before).then(|| Placed {
        parents: work_root.components().count() - root.components().count(),
        readmes,
        legalese,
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
/// none for one that isn't UTF-8, which no name in a bundle can be,
/// rather than one with replacement characters naming another file.
fn absolute(path: &str) -> Option<String> {
    let real = std::fs::canonicalize(path).unwrap_or_else(|_| PathBuf::from(path));
    real.to_str().map(slashed)
}

/// [`absolute`], or none, having said the path it leads to isn't UTF-8.
fn absolute_or_say(path: &str, problems: &mut Problems) -> Option<String> {
    let found = absolute(path);
    if found.is_none() {
        let text =
            format!("{path} leads to a path that isn't UTF-8, as a name in a bundle must be");
        problems.say("PathNotUtf8", &text, &[path.into()]);
    }
    found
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
            .or_insert_with(|| git.toplevel(dir).and_then(|top| absolute(&top)))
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

    /// What `f` says to a [`Problems`], as JSON records, and what it
    /// gives back.
    fn said<T>(f: impl FnOnce(&mut Problems) -> T) -> (T, Vec<serde_json::Value>) {
        let mut err = Vec::new();
        let mut problems = Problems::new(LogFormat::Json, &mut err);
        let got = f(&mut problems);
        let count = problems.count;
        let records: Vec<serde_json::Value> = (String::from_utf8(err).unwrap().lines())
            .map(|line| serde_json::from_str(line).unwrap())
            .collect();
        assert_eq!(count, records.len(), "{records:?}");
        (got, records)
    }

    #[test]
    fn extras_are_named_from_their_shared_root() {
        let extra = |p: &str| (PathBuf::from(p), p.as_bytes().to_vec());
        let work_root = Path::new("/w/project/src");
        let legalese = [extra("/w/project/LICENSE"), extra("/w/project/docs/NOTICE")];
        let readmes = [extra("/w/project/src/bar/README.md")];
        let (got, _) = said(|p| placed(work_root, &legalese, &readmes, p));
        let got = got.unwrap();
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
        let readme = [extra("/w/project/src/README.md")];
        let (inside, _) = said(|p| placed(work_root, &[], &readme, p));
        let inside = inside.unwrap();
        assert_eq!(
            (
                inside.parents,
                inside.readmes.keys().next().unwrap().as_str()
            ),
            (0, "README.md")
        );
        // Nothing but the file system's root in common.
        let (far, records) = said(|p| placed(work_root, &[extra("/etc/LICENSE")], &[], p));
        assert!(far.is_none());
        assert_eq!(records[0]["template"], "ExtrasOutOfReach");
        assert_eq!(records[0]["values"][0], "/etc/LICENSE");
        let (none, _) = said(|p| placed(work_root, &[], &[], p));
        assert_eq!(none, Some(Placed::default()));
    }

    #[test]
    fn every_problem_with_extras_is_said_as_data() {
        let json = r#"{
            "legalese": "LICENSE",
            "libraries": {"a": {"readme": [], "readmes": ["ok.md", 1]}, "b": []},
            "x": 0
        }"#;
        let (got, records) = said(|p| parse_extras(json, p));
        assert_eq!(got, None);
        let found: Vec<(&str, Vec<&str>)> = (records.iter())
            .map(|r| {
                let values = r["values"].as_array().unwrap();
                let values = values.iter().map(|v| v.as_str().unwrap()).collect();
                (r["template"].as_str().unwrap(), values)
            })
            .collect();
        assert_eq!(
            found,
            [
                ("ExtrasMistyped", vec!["$.legalese", "a list of paths"]),
                ("ExtrasUnknown", vec!["$.libraries[\"a\"]", "readme"]),
                (
                    "ExtrasMistyped",
                    vec!["$.libraries[\"a\"].readmes[1]", "a path"]
                ),
                ("ExtrasMistyped", vec!["$.libraries[\"b\"]", "an object"]),
                ("ExtrasUnknown", vec!["$", "x"]),
            ]
        );
        let (_, records) = said(|p| parse_extras("{", p));
        assert_eq!(records[0]["template"], "ExtrasNotJson");
        let (got, records) = said(|p| parse_extras(r#"{"legalese": ["L"]}"#, p));
        assert_eq!(
            (got.unwrap().legalese, records.len()),
            (vec![PathBuf::from("L")], 0)
        );
    }
}
