//! Temper libraries on disk, found as Kotlin Temper's `temper test` finds
//! them, and loaded into a [`Library`] with the modules they import.
//!
//! - The work root, from a starting directory: the nearest directory, it
//!   or an ancestor, holding a `temper.out` directory, or else the highest
//!   holding a `config.temper.md`, or else the starting directory
//!   ([`work_root`]).
//! - Under it, each directory with a `config.temper.md` is a library's
//!   root, and its `.temper` and `.temper.md` files, in it and below it
//!   but not under another library's root, are the library's sources
//!   ([`find_libraries`]). Each directory is a module. The config file
//!   itself configures the library and isn't one of its modules.
//! - A library's name is what its config exports as `name` (`export let
//!   name = "chromarite";`), or else its config's first line as a slug
//!   (`# Hi There!` gives `hi-there`), or else its root's path under the
//!   work root, with `-` between directories, or else `unnamed`, as
//!   Kotlin's `libraryNameFor` decides ([`Config`]). Configs are settled
//!   as Temper, all of a work root's at once, as libraries are found
//!   ([`settle_configs`]); a configured name that isn't a dashed
//!   identifier is a config error there, since it names directories, and
//!   the library keeps the name it would have without one. Two libraries
//!   of one name are an error, as in Kotlin, and so is a library named
//!   `temper-core`, core's name, or `std`, std's, but for that library in
//!   the compiler's own Temper checkout ([`is_checkout`]), or the copy of
//!   the built-in one that editors write, which they open.
//! - An import's path may start with a library's name, as
//!   `import("other-lib/sub")`, naming that library's `sub` directory,
//!   as Kotlin resolves it; the library's modules then build with the
//!   importer's ([`Library::libraries`]).
//! - Directories named `temper.out` or `temper.keep`, or starting with
//!   `.`, are skipped, and files named `.git`, a submodule's or a
//!   worktree's pointer to its repository, which is Git's, not the
//!   library's, as is what `.gitignore` and `.temperignore` files
//!   list ([`ignore`]): the work root's, those below it, and those above
//!   it in its git repository, where Kotlin reads only the nearest one
//!   at or above where it starts. A directory's `.temperignore` comes
//!   after its `.gitignore`, so it has the last word there. An ignore
//!   file named on the command line (`--ignorefile`, [`ignore_file`]),
//!   as Kotlin takes one, has the last word everywhere
//!   ([`find_libraries_ignoring`]). Kotlin also builds files outside any
//!   library as one more, which we leave out.
//! - Links to directories are followed, so a library linked into the work
//!   root, from wherever it is, is one of its libraries. Each directory
//!   is scanned once, however many links lead to it, and a link to the
//!   work root, or to a directory it's in, such as `..`, `~`, or `/`,
//!   isn't followed, so a link can't loop or pull in everything around
//!   the work root. A link to anywhere else is, so a checkout's links
//!   decide what else on disk a build reads.
//!
//! Paths are kept as given, joined with `/`, which every platform reads,
//! so diagnostics show them relative to where the search started. Files
//! and directories are read through [`Sources`], which also says where
//! std's modules come from.

use crate::ignore::{self, IgnoreFile};
use crate::library::{FileId, Library, normalize};
use crate::sources::{Entry, Sources};
use std::path::Path;
use temper_os::path::slashed;
use temper_syntax::lex::SourceKind;

/// The file whose directory is a library's root.
pub const CONFIG_FILE: &str = "config.temper.md";

/// A library's root directory and its source files, sorted, without its
/// config file, and what its config says.
#[derive(Debug, PartialEq)]
pub struct LibrarySources {
    pub root: String,
    pub files: Vec<String>,
    /// Its other files, sorted, which may be host code for its connected
    /// functions and classes (`_connected.rs`, `Counter.java`, …), each
    /// backend taking those with its extensions, as Kotlin's raw backend
    /// files.
    pub host_files: Vec<String>,
    pub config: Config,
    /// Its files, or directories, whose names a bundle can't hold
    /// ([`temper_file_names`]), each with why: errors, as parse errors
    /// are, whatever the command.
    pub name_problems: Vec<(String, String)>,
}

/// What a library's config file says, settled as Temper with a build's
/// config classes ([`settle_configs`], [`crate::config`]): the string
/// values it exports, in order; its values for each config class, by
/// key; its problems; where each export's name and initializer are; and
/// the library's name.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Config {
    /// The library's name (see the module docs).
    pub name: String,
    pub exports: Vec<(String, String)>,
    pub configs: Vec<(String, Vec<(String, temper_tmpl::ConfigValue)>)>,
    pub problems: Vec<crate::config::Problem>,
    pub keys: Vec<(String, temper_syntax::tree::Span)>,
    /// Where each export's initializer is, for those with one.
    pub values: Vec<(String, temper_syntax::tree::Span)>,
    /// Its text, which spans are in.
    pub text: String,
}

impl Config {
    /// A config file's text, not yet settled, for a library whose root is
    /// `path` under the work root (as `a/b`, or empty for the work root),
    /// named as if it exported no `name`.
    pub fn new(text: &str, path: &str) -> Config {
        let from_path = || {
            let joined = (path.split('/'))
                .filter(|p| !p.is_empty() && *p != ".")
                .collect::<Vec<_>>()
                .join("-");
            dashed(&joined)
        };
        let name = (text.lines().next().and_then(|l| dashed(&slug(l))))
            .or_else(from_path)
            .unwrap_or_else(|| "unnamed".to_string());
        Config {
            name,
            text: text.to_string(),
            ..Config::default()
        }
    }

    /// A config file's text settled alone, without config classes, as
    /// std's is.
    pub fn read(text: &str, path: &str) -> Config {
        let mut config = Config::new(text, path);
        settle_configs([&mut config], &crate::config::Classes::default());
        config
    }

    /// What it says, for package files: its string exports, and its
    /// values for each backend's config class.
    pub fn metadata(&self) -> temper_tmpl::Metadata {
        temper_tmpl::Metadata {
            exports: self.exports.clone(),
            configs: self.configs.clone(),
        }
    }

    /// Where a problem with what it sets for a config class goes: at its
    /// export of that class, or else of its name, or else at the start.
    fn span_for(&self, key: &str) -> temper_syntax::tree::Span {
        let at = |key: &str| {
            self.keys
                .iter()
                .find(|(k, _)| k == key)
                .map(|&(_, span)| span)
        };
        (at(key).or_else(|| at("name"))).unwrap_or_default()
    }

    /// A string the config exports, if it does.
    pub fn get(&self, key: &str) -> Option<&str> {
        (self.exports.iter())
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    }

    /// The library's version, or [`temper_semver::UNVERSIONED`] where it
    /// gives none.
    pub fn version_or_default(&self) -> &str {
        self.get("version").unwrap_or(temper_semver::UNVERSIONED)
    }
}

/// Settles the configs of a build's libraries with its config classes,
/// all at once ([`crate::config::settle_configs`]), keeping what each
/// says, and its name, if it exports one; then checks them against each
/// other, as their packages meet in one place (`PYTHONPATH`,
/// `node_modules`, a Cargo workspace). Two libraries taking one name for
/// a backend ([`temper_tmpl::ConfigType::names`], case folded), or a
/// `dependencies` item naming a library's package, std's, or the
/// runtime's (`temper-core`), is a problem in each config concerned. A
/// library named `std` or `temper-core` takes theirs, as only std and
/// core may have those names ([`load_library`]).
pub fn settle_configs<'a>(
    configs: impl IntoIterator<Item = &'a mut Config>,
    classes: &crate::config::Classes,
) {
    use temper_tmpl::{ConfigKind, ConfigValue};
    let mut configs: Vec<&mut Config> = configs.into_iter().collect();
    let texts: Vec<&str> = configs.iter().map(|c| c.text.as_str()).collect();
    let said = crate::config::settle_configs(&texts, classes);
    for (config, said) in configs.iter_mut().zip(said) {
        if let Some((_, name)) =
            (said.exports.iter()).find(|(k, v)| k == "name" && !v.trim().is_empty())
        {
            config.name = name.clone();
        }
        config.exports = said.exports;
        config.configs = said.configs;
        config.problems = said.problems;
        config.keys = said.keys;
        config.values = said.values;
    }
    let metadata: Vec<temper_tmpl::Metadata> = configs.iter().map(|c| c.metadata()).collect();
    for t in &classes.types {
        let library = |name: &str| format!("library `{name}`");
        // Each name with what takes it: the runtime, std, then each
        // library, by its place.
        let mut taken: Vec<(String, String, Option<usize>)> = (t.runtime.iter())
            .map(|n| (n.to_string(), "the runtime, `temper-core`".into(), None))
            .collect();
        let std = (t.names)("std", &temper_tmpl::Metadata::default());
        taken.extend(std.into_iter().map(|n| (n, "std".into(), None)));
        for (i, config) in configs.iter().enumerate() {
            // A library named std's or core's is that library, as
            // `load_library` holds it to be, so takes their names.
            if [STD_NAME, crate::corelib::NAME].contains(&config.name.as_str()) {
                continue;
            }
            let names = (t.names)(&config.name, &metadata[i]);
            taken.extend(
                names
                    .into_iter()
                    .map(|n| (n, library(&config.name), Some(i))),
            );
        }
        let mut found: Vec<(usize, String)> = Vec::new();
        for (name, _, at) in &taken {
            let Some(i) = *at else { continue };
            let other = taken
                .iter()
                .find(|(n, _, there)| n == name && *there != Some(i));
            if let Some((_, who, _)) = other {
                let message = format!("{} names this library `{name}`, as it names {who}", t.class);
                found.push((i, message));
            }
        }
        for (i, config) in configs.iter().enumerate() {
            let lists = (config.configs.iter())
                .filter(|(key, _)| key == t.key)
                .flat_map(|(_, values)| values);
            for (property, value) in lists {
                let Some(ConfigKind::Strings { package, .. }) = (t.properties.iter())
                    .find(|p| p.name == property)
                    .map(|p| p.kind)
                else {
                    continue;
                };
                let ConfigValue::Strings(items) = value else {
                    continue;
                };
                for p in items.iter().filter_map(|item| package(item)) {
                    if let Some((_, whose, _)) = taken.iter().find(|(n, _, _)| *n == p) {
                        let message = format!(
                            "{}'s `{property}` lists `{p}`, which names {whose}",
                            t.class
                        );
                        found.push((i, message));
                    }
                }
            }
        }
        for (i, message) in found {
            let span = configs[i].span_for(t.key);
            let problem = crate::config::Problem::new(span, &message);
            configs[i].problems.push(problem);
        }
    }
}

/// A heading's text as GitHub slugs it: lowercase, without punctuation,
/// spaces as `-` (`# Hi There!` gives `hi-there`).
fn slug(line: &str) -> String {
    let text = line.trim_start_matches('#').trim();
    let mut out = String::new();
    for c in text.chars().flat_map(char::to_lowercase) {
        if c.is_alphanumeric() || c == '-' || c == '_' {
            out.push(c);
        } else if c == ' ' {
            out.push('-');
        }
    }
    out
}

/// Text made a dashed identifier as Kotlin's `DashedIdentifier.from`
/// makes one, as `temper init` names a library: ASCII letters lowercased;
/// what can't start an identifier dropped at the start, but a digit,
/// which gets `x-` before it; and any run of other characters a `-`,
/// as GitHub's heading anchors make them, with none at the end. `None`
/// if nothing is left.
pub fn dashed_from(text: &str) -> Option<String> {
    use temper_syntax::id_parts::{CONTINUE, MEDIAL, START, contains};
    #[derive(PartialEq)]
    enum State {
        Start,
        Continue,
        AfterMedial,
    }
    let mut out = String::new();
    let mut state = State::Start;
    for c in text.chars().map(|c| c.to_ascii_lowercase()) {
        match state {
            State::Start if contains(START, c) => {
                out.push(c);
                state = State::Continue;
            }
            State::Start if contains(CONTINUE, c) => {
                out.push_str("x-");
                out.push(c);
                state = State::Continue;
            }
            State::Start => {}
            State::Continue if contains(CONTINUE, c) => out.push(c),
            State::Continue if contains(MEDIAL, c) => {
                out.push(c);
                state = State::AfterMedial;
            }
            State::Continue => {
                out.push('-');
                state = State::AfterMedial;
            }
            State::AfterMedial if contains(CONTINUE, c) => {
                out.push(c);
                state = State::Continue;
            }
            State::AfterMedial => {}
        }
    }
    if state == State::AfterMedial && out.ends_with('-') {
        out.pop();
    }
    // Valid only ending after an identifier character.
    let valid = out.chars().last().is_some_and(|c| contains(CONTINUE, c))
        && out.chars().next().is_some_and(|c| contains(START, c));
    valid.then_some(out)
}

/// A name, if it's a dashed identifier as Kotlin's `DashedIdentifier`
/// allows: ASCII letters, digits, and `-` or `_` between them, starting
/// with a letter.
pub(crate) fn dashed(name: &str) -> Option<String> {
    let name = name.to_ascii_lowercase();
    let ok = name.starts_with(|c: char| c.is_ascii_lowercase())
        && !name.ends_with(['-', '_'])
        && !name.contains("--")
        && name
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-' || c == '_');
    ok.then_some(name)
}

/// The work root for a starting directory (see the module docs), as a
/// path relative to `dir` when `dir` is relative.
pub fn work_root(sources: &Sources, dir: &str) -> String {
    let dir = slashed(dir);
    let Ok(absolute) = std::path::absolute(&dir) else {
        return dir;
    };
    // `absolute` keeps `..`, which `ancestors` would count as a level.
    let absolute = normalize(&slashed(&absolute.to_string_lossy()));
    // Each ancestor, `up` levels up, as a path from `dir`, with its entries.
    let ancestor = |up: usize| normalize(&format!("{dir}{}", "/..".repeat(up)));
    let levels: Vec<Vec<Entry>> = (0..Path::new(&absolute).ancestors().count())
        .map(|up| sources.list(&ancestor(up)).unwrap_or_default())
        .collect();
    let up = (levels.iter())
        .position(|entries| entries.iter().any(|e| e.name == "temper.out" && e.is_dir))
        .or_else(|| {
            (levels.iter()).rposition(|entries| entries.iter().any(|e| e.name == CONFIG_FILE))
        });
    ancestor(up.unwrap_or(0))
}

/// The libraries under a work root, in path order, with their configs
/// settled with a build's config classes ([`settle_configs`]).
pub fn find_libraries(
    sources: &Sources,
    root: &str,
    classes: &crate::config::Classes,
) -> Vec<LibrarySources> {
    find_libraries_ignoring(sources, root, None, classes)
}

/// The libraries under a work root, as [`find_libraries`] finds them,
/// skipping also what `extra` lists, which has the last word on any
/// path, as Kotlin's `--ignorefile` ([`ignore_file`]).
pub fn find_libraries_ignoring(
    sources: &Sources,
    root: &str,
    extra: Option<&IgnoreFile>,
    classes: &crate::config::Classes,
) -> Vec<LibrarySources> {
    let root = normalize(&slashed(root));
    let mut libraries = Vec::new();
    let mut ignores = ignores_above(sources, &root);
    let mut scanning = Scan {
        sources,
        libraries: &mut libraries,
        ignores: &mut ignores,
        extra,
    };
    scanning.scan(&root, None);
    for library in &mut libraries {
        let config = format!("{}/{CONFIG_FILE}", library.root);
        let text = sources.read(&config).map(|t| t.into_owned());
        let path = (library.root.strip_prefix(&root))
            .unwrap_or(&library.root)
            .trim_start_matches('/');
        library.config = Config::new(&text.unwrap_or_default(), path);
        library.name_problems = name_problems(&root, library);
    }
    settle_configs(libraries.iter_mut().map(|l| &mut l.config), classes);
    libraries
}

/// Where `library`'s files, by their paths under the work root `root`,
/// have names a bundle can't hold: the first such component of each
/// path, once, and names that differ only in case or Unicode spelling,
/// which macOS and Windows would make one ([`temper_file_names`]).
fn name_problems(root: &str, library: &LibrarySources) -> Vec<(String, String)> {
    use temper_file_names::{Rules, collisions, component_problem};
    let config = format!("{}/{CONFIG_FILE}", library.root);
    let all = (library.files.iter().chain(&library.host_files)).chain([&config]);
    let under = |path: &'_ str| -> String {
        let rest = match root {
            "." => path,
            _ => path.strip_prefix(root).unwrap_or(path),
        };
        rest.trim_start_matches("./")
            .trim_start_matches('/')
            .to_string()
    };
    let paths: Vec<(String, &String)> = all.map(|p| (under(p), p)).collect();
    let mut problems: Vec<(String, String)> = Vec::new();
    for (path, _) in &paths {
        let ends = (path.match_indices('/').map(|(i, _)| i)).chain([path.len()]);
        let mut start = 0;
        for end in ends {
            let component = &path[start..end];
            start = end + 1;
            let Some(why) = component_problem(component, Rules::Source) else {
                continue;
            };
            let at = &path[..end];
            if !problems.iter().any(|(p, _)| p == at) {
                let message = format!("{component:?} {why}, so no bundle can hold it");
                problems.push((at.to_string(), message));
            }
            break;
        }
    }
    for (first, second) in collisions(paths.iter().map(|(p, _)| p.as_str())) {
        let message = format!(
            "{second:?} and {first:?} differ only in case or Unicode spelling, \
             which macOS and Windows make one name"
        );
        problems.push((second.to_string(), message));
    }
    // By their paths as the scan named them, as other diagnostics are.
    for (path, _) in &mut problems {
        let prefix = match root {
            "." => String::new(),
            _ => format!("{}/", root.trim_end_matches('/')),
        };
        *path = format!("{prefix}{path}");
    }
    problems
}

/// The library a directory belongs to, of those in `libraries`: the one
/// with the deepest root that holds it.
pub fn library_of<'a>(libraries: &'a [LibrarySources], dir: &str) -> Option<&'a LibrarySources> {
    let holds = |root: &str| {
        root == "." && !dir.starts_with("..") && !dir.starts_with('/')
            || dir == root
            || dir.strip_prefix(root).is_some_and(|r| r.starts_with('/'))
    };
    (libraries.iter())
        .filter(|l| holds(&l.root))
        .max_by_key(|l| l.root.len())
}

/// The names that more than one library has, each once, in path order.
pub fn duplicate_names(libraries: &[LibrarySources]) -> Vec<&str> {
    let mut duplicates = Vec::new();
    for (i, library) in libraries.iter().enumerate() {
        let name = library.config.name.as_str();
        if libraries[..i].iter().any(|l| l.config.name == name) && !duplicates.contains(&name) {
            duplicates.push(name);
        }
    }
    duplicates
}

/// The ignore files' names, in the order a directory's are read, so a
/// `.temperignore` has the last word over a `.gitignore` beside it.
pub const IGNORE_FILES: &[&str] = &[".gitignore", ".temperignore"];

/// An ignore file named on the command line, as Kotlin's `--ignorefile`
/// takes one: its patterns apply relative to its own directory, as in
/// Kotlin, to a work root at or below it, and match nothing under a work
/// root elsewhere. The error says why it can't be read.
pub fn ignore_file(sources: &Sources, root: &str, path: &str) -> Result<IgnoreFile, String> {
    let path = slashed(path);
    let text = sources.read(&path).map_err(|e| format!("{path}: {e}"))?;
    let absolute = |p: &str| {
        std::path::absolute(p)
            .map(|a| normalize(&slashed(&a.to_string_lossy())))
            .unwrap_or_else(|_| normalize(p))
    };
    let root = normalize(&slashed(root));
    let (root_abs, file_abs) = (absolute(&root), absolute(&path));
    let dir = file_abs.rsplit_once('/').map_or("", |(d, _)| d);
    let dir = if dir.is_empty() { "/" } else { dir };
    let under = |inner: &str, outer: &str| -> Option<String> {
        if inner == outer {
            return Some(String::new());
        }
        let outer = outer.trim_end_matches('/');
        (inner.strip_prefix(outer)?.strip_prefix('/')).map(str::to_string)
    };
    if let Some(prefix) = under(&root_abs, dir) {
        // At or above the work root.
        return Ok(IgnoreFile::parse(&text, scanned(&root), &prefix));
    }
    if let Some(rest) = under(dir, &root_abs) {
        // Below it, where the scan's paths reach it.
        let inside = match scanned(&root) {
            "" => rest,
            root => format!("{root}/{rest}"),
        };
        return Ok(IgnoreFile::parse(&text, &inside, ""));
    }
    Ok(IgnoreFile::parse("", scanned(&root), ""))
}

/// Whether the ignore file at `path` (`--ignorefile`'s) lists the
/// directory `dir` itself, as a scan of its parent would see it. The
/// ignore file's own directory is never listed, as its patterns start
/// there. The error says why the file can't be read.
pub fn ignore_file_lists(sources: &Sources, path: &str, dir: &str) -> Result<bool, String> {
    let Ok(absolute) = std::path::absolute(slashed(dir)) else {
        return Ok(false);
    };
    let absolute = normalize(&slashed(&absolute.to_string_lossy()));
    let absolute = absolute.trim_end_matches('/');
    let Some((parent, _)) = absolute.rsplit_once('/').filter(|(p, _)| !p.is_empty()) else {
        return Ok(false);
    };
    let file = ignore_file(sources, parent, path)?;
    Ok(file.decides(absolute, true) == Some(true))
}

/// Whether ignore files say to skip `path`, as a scan names it: `extra`
/// (`--ignorefile`'s) has the last word, then `ignores`, outermost first.
pub fn skipped(
    ignores: &[IgnoreFile],
    extra: Option<&IgnoreFile>,
    path: &str,
    is_dir: bool,
) -> bool {
    (extra.and_then(|f| f.decides(path, is_dir)))
        .unwrap_or_else(|| ignore::ignored(ignores, path, is_dir))
}

/// Whether a scan goes into a directory by its name: not hidden ones,
/// `temper.out` or `temper.keep`.
pub fn scanned_dir(name: &str) -> bool {
    !(name.starts_with('.') || name == "temper.out" || name == "temper.keep")
}

/// The ignore files of a directory with these entries, as a scan from
/// `start` names it ([`scan_start`]), in [`IGNORE_FILES`]' order.
pub fn dir_ignores(
    sources: &Sources,
    dir: &str,
    start: &str,
    entries: &[Entry],
) -> Vec<IgnoreFile> {
    (IGNORE_FILES.iter())
        .filter(|&&name| entries.iter().any(|e| e.name == name && !e.is_dir))
        .filter_map(|name| sources.read(&format!("{dir}/{name}")).ok())
        .map(|text| IgnoreFile::parse(&text, start, ""))
        .collect()
}

/// The ignore files above the work root, outermost first, up to its git
/// repository's root, the nearest directory holding `.git`: none outside
/// one, or for a work root that is one.
pub fn ignores_above(sources: &Sources, root: &str) -> Vec<IgnoreFile> {
    let root = &normalize(&slashed(root));
    let has = |dir: &str, name: &str| {
        (sources.list(dir).unwrap_or_default().iter()).any(|e| e.name == name)
    };
    let Ok(absolute) = std::path::absolute(root) else {
        return Vec::new();
    };
    let absolute = normalize(&slashed(&absolute.to_string_lossy()));
    let names: Vec<&str> = absolute.split('/').filter(|s| !s.is_empty()).collect();
    let mut found = Vec::new();
    let mut dir = root.to_string();
    for up in 1..=names.len() {
        if has(&dir, ".git") {
            found.reverse();
            return found;
        }
        dir = normalize(&format!("{dir}/.."));
        // Found innermost first, and reversed at the end, so each
        // directory's last file goes first here.
        for name in IGNORE_FILES.iter().rev() {
            if has(&dir, name) {
                let prefix = names[names.len() - up..].join("/");
                if let Ok(text) = sources.read(&format!("{dir}/{name}")) {
                    found.push(IgnoreFile::parse(&text, scanned(root), &prefix));
                }
            }
        }
    }
    if has(&dir, ".git") {
        found.reverse();
        return found;
    }
    Vec::new()
}

/// A directory as a scan from it names what's under it, and as
/// [`ignore_file`] sees it: `a/./b/` is `a/b`, and `.` is nothing.
pub fn scan_start(dir: &str) -> String {
    scanned(&normalize(&slashed(dir))).to_string()
}

/// A directory as the scan's paths start with it: nothing for `.`.
fn scanned(dir: &str) -> &str {
    if dir == "." { "" } else { dir }
}

/// A scan for libraries under a work root: what it has found, and the
/// ignore files that apply where it is, outermost first, then `extra`,
/// which has the last word.
struct Scan<'a> {
    sources: &'a Sources,
    libraries: &'a mut Vec<LibrarySources>,
    ignores: &'a mut Vec<IgnoreFile>,
    extra: Option<&'a IgnoreFile>,
}

impl Scan<'_> {
    /// Adds the sources under `dir` to the library whose root is the
    /// index `library` in `libraries`, or to a new one if `dir` has a
    /// config file, skipping what the ignore files, and `dir`'s own,
    /// list.
    fn scan(&mut self, dir: &str, library: Option<usize>) {
        let sources = self.sources;
        let mut entries = sources.list(dir).unwrap_or_default();
        let found = dir_ignores(sources, dir, scanned(dir), &entries);
        let own = found.len();
        self.ignores.extend(found);
        let path_of = |name: &str| match dir {
            "." => name.to_string(),
            _ => format!("{dir}/{name}"),
        };
        let (ignores, extra) = (&*self.ignores, self.extra);
        entries.retain(|e| !skipped(ignores, extra, &path_of(&e.name), e.is_dir));
        let library = if (entries.iter()).any(|e| e.name == CONFIG_FILE && !e.is_dir) {
            self.libraries.push(LibrarySources {
                root: dir.to_string(),
                files: Vec::new(),
                host_files: Vec::new(),
                config: Config::default(),
                name_problems: Vec::new(),
            });
            Some(self.libraries.len() - 1)
        } else {
            library
        };
        for Entry { name, is_dir } in entries {
            let path = path_of(&name);
            if is_dir {
                if scanned_dir(&name) {
                    self.scan(&path, library);
                }
            } else if name == ".git" {
                // Git's pointer to a submodule's or worktree's repository,
                // standing in for a link to it: Git's, not a source, so
                // never read or bundled, and skipped here before the
                // file-name rules, which refuse `.git`, could flag it.
            } else if let Some(i) = library {
                let library = &mut self.libraries[i];
                let config = name == CONFIG_FILE && library.root == dir;
                if is_source(&name) && !config {
                    library.files.push(path);
                } else if !config {
                    library.host_files.push(path);
                }
            }
        }
        let kept = self.ignores.len() - own;
        self.ignores.truncate(kept);
    }
}

/// Reads a library's sources and the modules they import, from std, and
/// from the libraries in `all` (those of its work root), which imports
/// name by their names. The error names a file that can't be read, or a
/// library that takes core's name, [`crate::corelib::NAME`], or std's,
/// `std`, but isn't that library in the compiler's own Temper checkout
/// ([`is_checkout`]) or a copy of the built-in one, as editors write. Std from either is
/// std: its root is [`Library::std_root`].
pub fn load_library(
    sources: &Sources,
    library: &LibrarySources,
    all: &[LibrarySources],
) -> Result<Library, String> {
    let mut loaded = arena_for(sources, library, all)?;
    for path in &library.files {
        let text = sources.read(path).map_err(|e| format!("{path}: {e}"))?;
        loaded.add_file(path, &text, source_kind(path));
    }
    load_imports(sources, &mut loaded);
    Ok(loaded)
}

/// An empty arena for loading a library, as [`load_library`] makes:
/// naming the libraries in `all`, and core's or std's root when it's
/// that library, which changes how core's and std's files are read. The
/// error is [`load_library`]'s for a library that takes core's or std's
/// name.
pub fn arena_for(
    sources: &Sources,
    library: &LibrarySources,
    all: &[LibrarySources],
) -> Result<Library, String> {
    let mut loaded = arena_naming(all);
    let root = &library.root;
    let reserved =
        |name: &str, what: &str| format!("{root}: {name} is reserved for Temper's {what}");
    if library.config.name == crate::corelib::NAME {
        if is_checkout(root, "core") {
            loaded.core_root = Some(root.clone());
        } else if !is_copy(sources, library, crate::corelib::SOURCES) {
            return Err(reserved(crate::corelib::NAME, "core library"));
        }
    }
    if library.config.name == STD_NAME {
        let std_sources: Vec<(&str, &str)> = (crate::stdlib::FILES.iter().copied())
            .filter(|&(path, _)| path != "config.temper.md")
            .collect();
        if !is_checkout(root, "std") && !is_copy(sources, library, &std_sources) {
            return Err(reserved(STD_NAME, "std library"));
        }
        loaded.std_dir = Some(root.clone());
    }
    Ok(loaded)
}

/// An empty arena naming the libraries in `all`, which imports can name.
pub fn arena_naming(all: &[LibrarySources]) -> Library {
    let mut arena = Library::new();
    arena.libraries = (all.iter())
        .map(|l| (l.config.name.clone(), l.root.clone()))
        .collect();
    arena
}

/// std's name, which only std may take ([`load_library`]).
const STD_NAME: &str = "std";

/// Whether a library's root is `lib/DIR` in this compiler's own Temper
/// checkout, the one it was built from (by `CARGO_MANIFEST_DIR`): core's
/// sources there are core's whatever their text ([`Library::in_core`]),
/// as std's are std's. Only the build's own path counts, so no library
/// gains core's powers by copying a checkout's layout; a compiler built
/// from another checkout, or a release, sees none, and its editors use
/// the copy of the built-in one they write.
pub fn is_checkout(root: &str, dir: &str) -> bool {
    let own = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../lib")
        .join(dir);
    let root = Path::new(root);
    // As written, `..` and all, or else through links, as on disk.
    let lexical = |path: &Path| {
        let path = std::path::absolute(path).ok()?;
        Some(normalize(&slashed(&path.to_string_lossy())))
    };
    let canonical = |path: &Path| std::fs::canonicalize(path).ok();
    let lexical_root = lexical(root);
    let canonical_root = canonical(root);
    (lexical_root.is_some() && lexical_root == lexical(&own))
        || (canonical_root.is_some() && canonical_root == canonical(&own))
}

/// Whether a library is a copy of built-in core's or std's `files`, as
/// editors write for going to their definitions: its source files are
/// those, by path from its root, each with the built-in text.
fn is_copy(sources: &Sources, library: &LibrarySources, files: &[(&str, &str)]) -> bool {
    library.files.len() == files.len()
        && (library.files.iter()).all(|file| {
            let rest = match library.root.as_str() {
                "." => Some(Path::new(file)),
                root => Path::new(file).strip_prefix(root).ok(),
            };
            let built_in = rest.and_then(|rest| {
                let rest = slashed(&rest.to_string_lossy());
                files.iter().find(|(path, _)| *path == rest)
            });
            built_in.is_some_and(|(_, text)| sources.read(file).is_ok_and(|read| read == *text))
        })
}

/// Adds the files of each module that an `import` names, and of those
/// they import in turn. A directory that can't be read is left out, so
/// the import fails when settled.
pub fn load_imports(sources: &Sources, library: &mut Library) {
    load_imports_from(sources, library, 0);
}

/// [`load_imports`] for the imports among the nodes from `first` on, and
/// those of the files it adds, giving each directory those imports name
/// with the file naming it ([`Library::import_dirs`]).
pub fn load_imports_from(
    sources: &Sources,
    library: &mut Library,
    first: u32,
) -> Vec<(FileId, String)> {
    let mut scanned = first;
    let mut tried: Vec<String> = Vec::new();
    let mut found = Vec::new();
    loop {
        let end = library.tree.len() as u32;
        let dirs = library.import_dirs(scanned..end);
        scanned = end;
        let mut missing: Vec<String> = Vec::new();
        for (_, dir) in &dirs {
            if library.module_at(dir).is_none() && !tried.contains(dir) && !missing.contains(dir) {
                missing.push(dir.clone());
            }
        }
        found.extend(dirs);
        if missing.is_empty() {
            return found;
        }
        for dir in missing {
            if through_link(sources, library, &dir) {
                library.linked_imports.push(dir.clone());
                tried.push(dir);
                continue;
            }
            // Leaving out files that can't be read.
            for path in module_files(sources, &dir) {
                if let Ok(text) = sources.read(&path) {
                    library.add_file(&path, &text, source_kind(&path));
                }
            }
            tried.push(dir);
        }
    }
}

/// Whether an import's directory is reached through a symbolic link,
/// which the compiler doesn't follow ([`Sources::list`]'s disk layers
/// leave links out). Directories already loaded, and libraries' roots,
/// were found without following any, so only the parts of `dir` below
/// the deepest of them that it shares are checked: `../lib/x` from
/// `app/src` checks `app/lib` and `app/lib/x`, whatever is above `app`.
fn through_link(sources: &Sources, library: &Library, dir: &str) -> bool {
    let parts: Vec<&str> = dir.split('/').collect();
    let shared = |known: &str| {
        (known.split('/').zip(&parts))
            .take_while(|(a, b)| a == *b)
            .count()
    };
    let known = (library.modules.iter().map(|m| m.dir.as_str()))
        .chain(library.libraries.iter().map(|(_, root)| root.as_str()));
    let from = known.map(shared).max().unwrap_or(0);
    (from.max(1)..=parts.len()).any(|n| {
        let path = parts[..n].join("/");
        !path.is_empty() && sources.is_link(&path)
    })
}

/// The source files of a module's directory, as an import loads them:
/// sorted, as listed, without a config, which is a module of its own, as
/// a library's own files leave it out ([`find_libraries`]); none if it
/// can't be listed.
pub fn module_files(sources: &Sources, dir: &str) -> Vec<String> {
    let entries = sources.list(dir).unwrap_or_default();
    (entries.iter())
        .filter(|e| !e.is_dir && is_source(&e.name) && e.name != CONFIG_FILE)
        .map(|e| format!("{dir}/{}", e.name))
        .collect()
}

/// Whether a file name is a Temper source's.
pub fn is_source(name: &str) -> bool {
    name.ends_with(".temper") || name.ends_with(".temper.md")
}

/// A file's kind by its name if it's a Temper source, as `temper fmt` and
/// the language server's formatting decide, else `None`.
pub fn file_kind(path: &str) -> Option<SourceKind> {
    is_source(path).then(|| source_kind(path))
}

/// How to read a source: literate markdown, or plain Temper.
pub fn source_kind(path: &str) -> SourceKind {
    if path.ends_with(".md") {
        SourceKind::Markdown
    } else {
        SourceKind::Standalone
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The compiler doesn't follow symbolic links: a link to a library,
    /// to a source file, to the work root, or to a directory the root is
    /// in, isn't scanned, so only the libraries really under the root are
    /// found, with only their own files.
    #[test]
    #[cfg(unix)]
    fn does_not_follow_links() {
        use std::os::unix::fs::symlink;
        let dir = std::env::temp_dir().join(format!("tempest-links-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let (app, shared) = (dir.join("app"), dir.join("shared/src"));
        std::fs::create_dir_all(app.join("src")).unwrap();
        std::fs::create_dir_all(app.join("lib")).unwrap();
        std::fs::create_dir_all(&shared).unwrap();
        let config = |name: &str| format!("    export let name = \"{name}\";\n");
        std::fs::write(app.join("src/config.temper.md"), config("app")).unwrap();
        std::fs::write(app.join("src/app.temper"), "export let y = 2;").unwrap();
        std::fs::write(shared.join("config.temper.md"), config("shared")).unwrap();
        std::fs::write(shared.join("shared.temper"), "export let x = 1;").unwrap();
        symlink(&shared, app.join("lib/shared")).unwrap();
        symlink(shared.join("shared.temper"), app.join("src/linked.temper")).unwrap();
        symlink(&app, app.join("src/loop")).unwrap();
        symlink(&dir, app.join("src/up")).unwrap();
        let root = app.to_string_lossy().into_owned();
        let found = find_libraries(&Sources::standard(), &root, &Default::default());
        let roots: Vec<&str> = found.iter().map(|l| l.root.as_str()).collect();
        assert_eq!(roots, [format!("{root}/src")]);
        assert_eq!(found[0].files, [format!("{root}/src/app.temper")]);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// A `.git` file, as a submodule or worktree has where a repository
    /// has its `.git` directory, isn't the library's; other files
    /// starting with `.` are.
    #[test]
    fn skips_git_files() {
        let dir = std::env::temp_dir().join(format!("tempest-git-file-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        std::fs::write(
            dir.join("config.temper.md"),
            "    export let name = \"a\";\n",
        )
        .unwrap();
        std::fs::write(dir.join(".git"), "gitdir: ../.git/modules/a\n").unwrap();
        std::fs::write(dir.join(".temperignore"), "LICENSE\n").unwrap();
        let root = dir.to_string_lossy().into_owned();
        let found = find_libraries(&Sources::standard(), &root, &Default::default());
        assert_eq!(found[0].host_files, [format!("{root}/.temperignore")]);
        let _ = std::fs::remove_dir_all(&dir);
    }
}
