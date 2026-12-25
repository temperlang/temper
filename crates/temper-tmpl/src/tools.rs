//! What backends' [`Tools`](crate::Tools) share, and their tests too
//! (`temper-be-testkit`): finding a tool, running it, and reading the
//! results it writes as JUnit XML. Native only, as no tool runs in wasm.
//! What they start is kept from running forever or outliving tempest
//! (`children.rs`).

use crate::TestResults;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

/// A path as messages show it, `/`-separated on Windows too, as the CLI
/// and diagnostics show paths; here for backends, which work from tmpl
/// alone.
pub use temper_os::path::slashed_path;

/// A tool named by an environment variable, or else by its usual name,
/// which on Windows is found on `PATH` as [`find_on_path`] finds it:
/// there `Command` looks only for `NAME.exe`, and npm and Maven are
/// `npm.cmd` and `mvn.cmd`.
pub fn tool(var: &str, name: &str) -> String {
    if let Ok(named) = std::env::var(var) {
        return named;
    }
    if cfg!(windows) {
        let path = std::env::var_os("PATH").unwrap_or_default();
        let dirs: Vec<PathBuf> = std::env::split_paths(&path).collect();
        let pathext = std::env::var("PATHEXT").unwrap_or_default();
        if let Some(found) = find_on_path(name, &dirs, &pathext, |p| p.is_file()) {
            return found.to_string_lossy().into_owned();
        }
    }
    name.to_string()
}

/// Where Windows would find a program named `name` without its
/// extension: the first of `dirs` holding `NAME.exe`, `NAME.cmd`, or
/// `NAME.bat`, or else another of `pathext`'s extensions (`;`-separated,
/// as `PATHEXT` is), as `exists` says. A `name` with an extension or a
/// directory is left to `Command`.
pub fn find_on_path(
    name: &str,
    dirs: &[PathBuf],
    pathext: &str,
    exists: impl Fn(&Path) -> bool,
) -> Option<PathBuf> {
    if Path::new(name).extension().is_some() || name.contains(['/', '\\']) {
        return None;
    }
    let mut exts: Vec<String> = [".exe", ".cmd", ".bat"].map(String::from).into();
    for ext in pathext
        .split(';')
        .map(str::trim)
        .filter(|e| e.starts_with('.'))
    {
        if !exts.iter().any(|known| known.eq_ignore_ascii_case(ext)) {
            exts.push(ext.to_ascii_lowercase());
        }
    }
    dirs.iter().find_map(|dir| {
        exts.iter()
            .map(|ext| dir.join(format!("{name}{ext}")))
            .find(|candidate| exists(candidate))
    })
}

/// Whether compiler warnings on generated code fail a library's tests
/// (`TEMPER_STRICT_WARNINGS` set, as CI's runs of real libraries set
/// it), as the backends' own tests fail on them; else they're hidden, as
/// in Kotlin. The runtimes, Kotlin's, keep their own warnings quiet.
pub fn strict_warnings() -> bool {
    std::env::var_os("TEMPER_STRICT_WARNINGS").is_some()
}

pub use crate::children::{
    DEFAULT_MEMORY_LIMIT_MIB, DEFAULT_TIMEOUT, limit_memory, parse_mib, parse_seconds, set_timeout,
};

/// Runs a command, its output captured, or says why it couldn't start or
/// that it timed out; in a process group of its own, which is killed if
/// tempest is, or it times out (`children.rs`).
pub fn output(command: &mut Command, what: &str) -> Result<Output, String> {
    crate::children::output(command, what)
}

/// Runs a step that must succeed before a program can run, such as its
/// build, quietly, or says why it failed, with the end of what it printed.
pub fn step(command: &mut Command, what: &str) -> Result<(), String> {
    let run = output(command, what)?;
    match run.status.success() {
        true => Ok(()),
        false => Err(tool_failed(&format!("{what} failed"), &run)),
    }
}

/// Runs a program with this process's standard input, output, and error,
/// so what it prints streams, as [`crate::Tools::run`] does; whether it
/// succeeded. As [`output`], but with no time limit unless one is given.
pub fn program(command: &mut Command, what: &str) -> Result<bool, String> {
    crate::children::program(command, what)
}

/// Installs the packages that libraries' configs list (`dependencies`)
/// into `dir`, as `temper.out/py/.deps`, which no library's name can
/// be, with `install`, once for each list of them and tool: `manifest`
/// says what to install, as the language's tools spell it, and is
/// written as the file `manifest_name` there; `install` runs there,
/// saying so on stderr at a terminal, unless the last install was of the same manifest
/// by the same tool, as `tool` names it (its path and version, which
/// [`identity`] gives), recorded as `.installed` once it succeeds, so
/// another Python or Node, whose compiled packages differ, installs
/// again. Nothing is installed, and `dir` is removed, for an empty
/// manifest. Whether there are packages.
pub fn install_once(
    dir: &Path,
    manifest_name: &str,
    manifest: &str,
    tool: impl FnOnce() -> String,
    install: impl FnOnce(&Path) -> Result<(), String>,
) -> Result<bool, String> {
    let done = dir.join(".installed");
    if manifest.is_empty() {
        let _ = std::fs::remove_dir_all(dir);
        return Ok(false);
    }
    let record = format!("{}\n{manifest}", tool());
    if std::fs::read_to_string(&done).is_ok_and(|d| d == record) {
        return Ok(true);
    }
    let _ = std::fs::remove_dir_all(dir);
    let at = |e: std::io::Error| format!("{}: {e}", slashed_path(dir));
    std::fs::create_dir_all(dir).map_err(at)?;
    std::fs::write(dir.join(manifest_name), manifest).map_err(at)?;
    // For people waiting at a terminal; not in output that tools read.
    if std::io::IsTerminal::is_terminal(&std::io::stderr()) {
        eprintln!(
            "Installing the packages that configs list into {}",
            slashed_path(dir)
        );
    }
    install(dir)?;
    std::fs::write(&done, record).map_err(at)?;
    Ok(true)
}

/// A tool's identity for [`install_once`]: the program, and what it
/// prints, run with `args`, as its version; or why it didn't run.
pub fn identity(program: &str, args: &[&str]) -> String {
    let ran = output(Command::new(program).args(args), program);
    let said = match ran {
        Ok(out) => String::from_utf8_lossy(&[out.stdout, out.stderr].concat()).into_owned(),
        Err(why) => why,
    };
    format!("{program} {}", said.trim())
}

/// Removes `path`, a file, a link, or a directory and all it holds, if
/// it's there, but only where it's under `root` by plain names (no `..`,
/// no root of its own, which `Path::join` would take instead of `root`'s),
/// as names from configs make paths, and not through a link, which would
/// lead elsewhere; an error otherwise.
pub fn remove_within(root: &Path, path: &Path) -> Result<(), String> {
    use std::path::Component;
    let rest = path.strip_prefix(root).ok().filter(|rest| {
        rest.components().next().is_some()
            && rest.components().all(|c| matches!(c, Component::Normal(_)))
    });
    let Some(rest) = rest else {
        let (path, root) = (slashed_path(path), slashed_path(root));
        return Err(format!("{path} isn't in {root}"));
    };
    let mut at = root.to_path_buf();
    for part in rest.parent().into_iter().flat_map(Path::components) {
        at.push(part);
        if std::fs::symlink_metadata(&at).is_ok_and(|m| m.file_type().is_symlink()) {
            return Err(format!(
                "{} is a link, which may lead out of {}",
                slashed_path(&at),
                slashed_path(root)
            ));
        }
    }
    let _ = std::fs::remove_file(path);
    let _ = std::fs::remove_dir_all(path);
    Ok(())
}

/// How many lines, and bytes, of the end of a tool's output
/// [`tool_output`] quotes.
const TAIL_LINES: usize = 30;
const TAIL_BYTES: usize = 8192;

/// The end of what a tool printed, which says most, as a traceback's:
/// its standard output, then its error (each read whole, so not
/// interleaved), its last 30 lines, at most 8 KiB of them
/// (`TAIL_LINES`, `TAIL_BYTES`), after `[...]` where more came before;
/// each indented, so it reads as quoted under the message it follows;
/// without blank lines around it or trailing space; empty if it printed
/// nothing. Each line is as a terminal shows it ([`shown`]), so what a
/// tool printed can't garble a terminal or a log.
pub fn tool_output(run: &Output) -> String {
    let stdout = String::from_utf8_lossy(&run.stdout);
    let stderr = String::from_utf8_lossy(&run.stderr);
    let apart = match stdout.is_empty() || stdout.ends_with('\n') {
        true => "",
        false => "\n",
    };
    let text = format!("{stdout}{apart}{stderr}");
    // Carriage returns stay, as what comes after them may blank a line.
    let text = text.trim_end_matches(|c: char| c.is_whitespace() && c != '\r');
    let mut start = text.len().saturating_sub(TAIL_BYTES);
    while !text.is_char_boundary(start) {
        start += 1;
    }
    let mut lines: Vec<String> = text[start..].lines().map(shown).collect();
    while lines.last().is_some_and(String::is_empty) {
        lines.pop();
    }
    let skip = lines.len().saturating_sub(TAIL_LINES);
    let cut = start > 0 || skip > 0;
    let lines = lines.into_iter().skip(skip).skip_while(String::is_empty);
    let quoted = (cut.then(|| "[...]".to_string()).into_iter())
        .chain(lines)
        .map(|l| match l.is_empty() {
            true => l,
            false => format!("    {l}"),
        });
    quoted.collect::<Vec<_>>().join("\n")
}

/// A line as a terminal shows it, roughly: what came after its last
/// carriage return, as a progress bar's last update, without trailing
/// space; and every other control character but a tab, as escapes that
/// color text or set a window's title, as a replacement character.
fn shown(line: &str) -> String {
    let line = line.trim_end_matches('\r');
    let line = line.rsplit('\r').next().unwrap_or(line).trim_end();
    let control = |c: char| (c < ' ' && c != '\t') || c == '\x7f';
    line.replace(control, "\u{FFFD}")
}

/// That a tool failed, as `said`, how it ended (its exit status, or
/// code on Windows, or signal), and the end of what it printed ([`tool_output`]), if
/// anything, for where its output was captured, and would else be lost.
pub fn tool_failed(said: &str, run: &Output) -> String {
    let printed = tool_output(run);
    match printed.is_empty() {
        true => format!("{said} ({})", run.status),
        false => format!("{said} ({})\n{printed}", run.status),
    }
}

/// Whether a build directory was built as `key` says (its tool, flags,
/// and the like), by the stamp file `stamp` that [`write_stamp`] wrote
/// there; a missing or unreadable stamp isn't.
pub fn stamp_matches(stamp: &Path, key: &str) -> bool {
    std::fs::read_to_string(stamp).is_ok_and(|text| text == key)
}

/// Notes in `stamp` that a build directory was built as `key` says.
pub fn write_stamp(stamp: &Path, key: &str) {
    let _ = crate::files::write_if_changed(stamp, key.as_bytes());
}

/// Whether a build directory `dir` can be reused, as it was built as
/// `key` says ([`stamp_matches`]); where it can't, it's removed, with
/// `stamp`, so it's built afresh, and nothing of an old build stays.
pub fn reuse_or_clear(dir: &Path, stamp: &Path, key: &str) -> bool {
    if dir.is_dir() && stamp_matches(stamp, key) {
        return true;
    }
    let _ = std::fs::remove_dir_all(dir);
    let _ = std::fs::remove_file(stamp);
    false
}

/// A tool's file, as [`tool`] names it: itself where it's a path, else
/// the first of that name on `PATH`.
pub fn tool_file(name: &str) -> Option<PathBuf> {
    let given = Path::new(name);
    if given.components().count() > 1 {
        return given.is_file().then(|| given.to_path_buf());
    }
    let file = format!("{name}{}", std::env::consts::EXE_SUFFIX);
    let path = std::env::var_os("PATH")?;
    std::env::split_paths(&path)
        .map(|dir| dir.join(&file))
        .find(|f| f.is_file())
}

/// What tells one version of a tool from another without running it:
/// its file's path, size, and time, following links, as an upgrade
/// replaces the file; or its name alone where it isn't found.
pub fn tool_identity(name: &str) -> String {
    let Some(file) = tool_file(name) else {
        return name.to_string();
    };
    let meta = std::fs::metadata(&file).ok();
    let time = (meta.as_ref())
        .and_then(|m| m.modified().ok())
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map_or(0, |d| d.as_nanos());
    let size = meta.map_or(0, |m| m.len());
    format!("{} {size} {time}", file.display())
}

/// Removes the build directories under `dir` that `patterns` name, as
/// [`crate::Tools::build_dirs`] lists them: paths from `dir`, each `*`
/// any one name there. It follows no symbolic link: one named is
/// removed as a link, and one on the way leads nowhere.
pub fn remove_build_dirs(dir: &Path, patterns: &[&str]) {
    fn remove(dir: &Path, parts: &[&str]) {
        match parts {
            [] => {
                let _ = std::fs::remove_dir_all(dir);
            }
            // A directory, not a link to one, to look in.
            _ if !std::fs::symlink_metadata(dir).is_ok_and(|m| m.is_dir()) => {}
            ["*", rest @ ..] => {
                for entry in std::fs::read_dir(dir).into_iter().flatten().flatten() {
                    remove(&entry.path(), rest);
                }
            }
            [name, rest @ ..] => remove(&dir.join(name), rest),
        }
    }
    for pattern in patterns {
        let parts: Vec<&str> = pattern.split('/').collect();
        remove(dir, &parts);
    }
}

/// The tests in a JUnit XML file, each name through `name`, with why
/// each failed ([`Case::cause`]); or, where there's none, how the tool
/// ended and what it printed ([`tool_failed`]).
pub fn junit_file(path: &Path, run: &Output, name: impl Fn(&str) -> String) -> TestResults {
    match std::fs::read_to_string(path) {
        Ok(xml) if xml.contains("<testsuite") => Ok(junit(&xml)
            .into_iter()
            .map(|c| (name(&c.name), c.cause()))
            .collect()),
        _ => Err(tool_failed("no test results", run)),
    }
}

/// Every file with an extension under a directory, sorted; none if
/// there's no such directory.
pub fn files_with(dir: &Path, extension: &str, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return;
    };
    let mut paths: Vec<PathBuf> = entries.flatten().map(|e| e.path()).collect();
    paths.sort();
    for path in paths {
        if path.is_dir() {
            files_with(&path, extension, out);
        } else if path.extension().is_some_and(|e| e == extension) {
            out.push(path);
        }
    }
}

/// A test case in JUnit XML: its name, and its `<failure>` and `<error>`,
/// if it has them.
#[derive(Clone, Debug, PartialEq)]
pub struct Case {
    pub name: String,
    pub failure: Option<Failed>,
    pub error: Option<Failed>,
}

/// A `<failure>` or `<error>`: its `message` and `type`, and its text,
/// unescaped, or a CDATA section's as it is.
#[derive(Clone, Debug, PartialEq)]
pub struct Failed {
    pub message: Option<String>,
    pub kind: Option<String>,
    pub text: String,
}

impl Case {
    /// Why it failed, if it did, as `temper test -b` says it: its
    /// failure's (else its error's) message, or else its type, or else
    /// its text. LuaUnit's type says where it failed first
    /// (`a/tests/init-test.lua:19: expected …`), which is left out.
    pub fn cause(&self) -> Option<String> {
        let failed = self.failure.as_ref().or(self.error.as_ref())?;
        let nonempty = |s: &Option<String>| s.clone().filter(|s| !s.is_empty());
        let kind = nonempty(&failed.kind).map(|kind| {
            (kind.split_once(".lua:"))
                .and_then(|(_, rest)| rest.split_once(": "))
                .map_or(kind.clone(), |(_, said)| said.to_string())
        });
        Some((nonempty(&failed.message).or(kind)).unwrap_or_else(|| failed.text.trim().to_string()))
    }
}

/// Each test case in JUnit XML.
pub fn junit(xml: &str) -> Vec<Case> {
    let mut found = Vec::new();
    let mut rest = xml;
    while let Some(at) = rest.find("<testcase") {
        rest = &rest[at + "<testcase".len()..];
        let (attrs, closed) = tag_attrs(rest);
        let name = attr(attrs, "name").unwrap_or_default();
        let body = if closed {
            ""
        } else {
            &rest[..rest.find("</testcase>").unwrap_or(rest.len())]
        };
        found.push(Case {
            name,
            failure: element(body, "failure"),
            error: element(body, "error"),
        });
    }
    found
}

/// A start tag's attributes, from just past its name, and whether it
/// closes itself.
fn tag_attrs(after_name: &str) -> (&str, bool) {
    let mut quote = None;
    for (i, c) in after_name.char_indices() {
        match (quote, c) {
            (None, '\'' | '"') => quote = Some(c),
            (Some(q), _) if q == c => quote = None,
            (None, '>') => {
                let attrs = &after_name[..i];
                return match attrs.strip_suffix('/') {
                    Some(attrs) => (attrs, true),
                    None => (attrs, false),
                };
            }
            _ => {}
        }
    }
    (after_name, true)
}

/// An attribute's value, unescaped.
fn attr(attrs: &str, name: &str) -> Option<String> {
    let mut rest = attrs;
    loop {
        let at = rest.find(name)?;
        let before = rest[..at].chars().next_back();
        rest = &rest[at + name.len()..];
        let after = rest.trim_start();
        if before.is_some_and(char::is_whitespace) && after.starts_with('=') {
            let value = after[1..].trim_start();
            let q = value.chars().next()?;
            let value = &value[1..];
            let end = value.find(q)?;
            return Some(unescape_xml(&value[..end]));
        }
    }
}

/// An element in `body`, if it's there.
fn element(body: &str, tag: &str) -> Option<Failed> {
    let open = format!("<{tag}");
    let mut rest = body;
    loop {
        let at = rest.find(&open)?;
        rest = &rest[at + open.len()..];
        if rest.starts_with(|c: char| c.is_whitespace() || c == '>' || c == '/') {
            break;
        }
    }
    let (attrs, closed) = tag_attrs(rest);
    let text = if closed {
        String::new()
    } else {
        let text = &rest[attrs.len() + 1..];
        let text = &text[..text.find(&format!("</{tag}>")).unwrap_or(text.len())];
        match text.trim().strip_prefix("<![CDATA[") {
            Some(cdata) => cdata.strip_suffix("]]>").unwrap_or(cdata).to_string(),
            None => unescape_xml(text),
        }
    };
    Some(Failed {
        message: attr(attrs, "message"),
        kind: attr(attrs, "type"),
        text,
    })
}

/// Text with XML's entities, named and numeric, as their characters.
pub fn unescape_xml(s: &str) -> String {
    let mut out = String::new();
    let mut rest = s;
    while let Some(at) = rest.find('&') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let Some(end) = rest.find(';') else { break };
        let entity = &rest[1..end];
        let c = match entity {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" => Some('\''),
            _ => match entity
                .strip_prefix("#x")
                .or_else(|| entity.strip_prefix("#X"))
            {
                Some(hex) => u32::from_str_radix(hex, 16).ok().and_then(char::from_u32),
                None => (entity.strip_prefix('#'))
                    .and_then(|d| d.parse().ok())
                    .and_then(char::from_u32),
            },
        };
        match c {
            Some(c) => {
                out.push(c);
                rest = &rest[end + 1..];
            }
            None => {
                out.push('&');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::{
        TAIL_BYTES, find_on_path, install_once, junit, remove_build_dirs, remove_within,
        slashed_path, tool_failed, tool_identity, tool_output,
    };
    use std::cell::Cell;
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::process::{ExitStatus, Output};

    /// A fresh directory for a test.
    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!("temper-tools-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    /// A tool, by its path, is told apart by its size (and time), so
    /// another version of it builds afresh; a missing one is its name.
    #[test]
    fn tools_are_told_apart() {
        let dir = scratch("identity");
        let tool = dir.join("cxx");
        fs::write(&tool, "one").unwrap();
        let first = tool_identity(&tool.to_string_lossy());
        assert_eq!(tool_identity(&tool.to_string_lossy()), first);
        fs::write(&tool, "another").unwrap();
        assert_ne!(tool_identity(&tool.to_string_lossy()), first);
        let missing = dir.join("missing").to_string_lossy().into_owned();
        assert_eq!(tool_identity(&missing), missing);
        let _ = fs::remove_dir_all(dir);
    }

    /// Build directories by their patterns, each `*` any one directory,
    /// and nothing else.
    #[test]
    fn build_dirs_go() {
        let dir = scratch("build-dirs");
        for path in [
            ".build/x",
            "a/target/temper/x",
            "a/target/kept",
            "a/src/x",
            "b/target/temper",
        ] {
            fs::create_dir_all(dir.join(path)).unwrap();
        }
        fs::write(dir.join("c"), "a file, not a directory").unwrap();
        remove_build_dirs(&dir, &[".build", "*/target/temper"]);
        assert!(!dir.join(".build").exists());
        assert!(!dir.join("a/target/temper").exists());
        assert!(!dir.join("b/target/temper").exists());
        assert!(dir.join("a/target/kept").is_dir());
        assert!(dir.join("a/src/x").is_dir());
        assert!(dir.join("c").is_file());
        let _ = fs::remove_dir_all(dir);
    }

    /// A build directory that's a symbolic link is removed as a link,
    /// and none is followed on the way to one: what they point to stays.
    #[test]
    #[cfg(unix)]
    fn build_dirs_follow_no_links() {
        use std::os::unix::fs::symlink;
        let dir = scratch("build-dir-links");
        let outside = dir.join("outside");
        fs::create_dir_all(outside.join("temper")).unwrap();
        fs::write(outside.join("temper/keep"), "keep").unwrap();
        let out = dir.join("out");
        fs::create_dir_all(out.join("a")).unwrap();
        fs::create_dir_all(out.join("b")).unwrap();
        symlink(&outside, out.join(".build")).unwrap();
        symlink(&outside, out.join("a/target")).unwrap();
        symlink(&outside, out.join("linked")).unwrap();
        remove_build_dirs(&out, &[".build", "*/target/temper"]);
        assert!(fs::symlink_metadata(out.join(".build")).is_err());
        assert_eq!(
            fs::read_to_string(outside.join("temper/keep")).unwrap(),
            "keep"
        );
        let _ = fs::remove_dir_all(dir);
    }

    /// Finds a tool as Windows would: the first directory on the path
    /// with the name and `.exe`, `.cmd`, or `.bat`, in that order in each
    /// directory, or another of `PATHEXT`'s extensions; not a name with
    /// an extension or a directory.
    #[test]
    fn finds_tools_as_windows_does() {
        let dirs = [PathBuf::from("a"), PathBuf::from("b"), PathBuf::from("c")];
        let present = [
            "b/npm.cmd",
            "c/npm.exe",
            "b/mvn.bat",
            "b/mvn.cmd",
            "a/run.ps1",
        ];
        let exists = |p: &Path| present.iter().any(|f| Path::new(f) == p);
        let find = |name: &str, pathext: &str| find_on_path(name, &dirs, pathext, exists);
        assert_eq!(find("npm", ""), Some(PathBuf::from("b/npm.cmd")));
        assert_eq!(find("mvn", ".COM;.EXE"), Some(PathBuf::from("b/mvn.cmd")));
        assert_eq!(find("run", ""), None);
        assert_eq!(
            find("run", ".COM;.EXE;.PS1"),
            Some(PathBuf::from("a/run.ps1"))
        );
        assert_eq!(find("node", ".EXE;.CMD"), None);
        assert_eq!(find("npm.cmd", ""), None);
        assert_eq!(find("b/npm", ""), None);
    }

    /// Installs once per manifest and tool: not for an empty manifest,
    /// which removes the directory; again for a changed one, or another
    /// tool; and again after a failed install, which leaves no record
    /// that it succeeded.
    #[test]
    fn installs_once_per_manifest() {
        let root = scratch("install-once");
        let deps = root.join(".deps");
        let runs = Cell::new(0);
        let install = |ok: bool| {
            let runs = &runs;
            move |dir: &Path| {
                runs.set(runs.get() + 1);
                assert!(dir.join("m.txt").is_file());
                if ok {
                    Ok(())
                } else {
                    Err("failed".to_string())
                }
            }
        };
        let tool = || "tool 1".to_string();
        assert_eq!(
            install_once(&deps, "m.txt", "", tool, install(true)),
            Ok(false)
        );
        assert_eq!((runs.get(), deps.exists()), (0, false));
        assert_eq!(
            install_once(&deps, "m.txt", "a\n", tool, install(true)),
            Ok(true)
        );
        assert_eq!(runs.get(), 1);
        assert_eq!(std::fs::read_to_string(deps.join("m.txt")).unwrap(), "a\n");
        assert_eq!(
            install_once(&deps, "m.txt", "a\n", tool, install(true)),
            Ok(true)
        );
        assert_eq!(runs.get(), 1);
        assert_eq!(
            install_once(&deps, "m.txt", "b\n", tool, install(true)),
            Ok(true)
        );
        assert_eq!(runs.get(), 2);
        let failed = install_once(&deps, "m.txt", "c\n", tool, install(false));
        assert_eq!((failed, runs.get()), (Err("failed".to_string()), 3));
        assert!(!deps.join(".installed").exists());
        assert_eq!(
            install_once(&deps, "m.txt", "c\n", tool, install(true)),
            Ok(true)
        );
        assert_eq!(runs.get(), 4);
        // Another tool, as another Python, installs again.
        let other = || "tool 2".to_string();
        assert_eq!(
            install_once(&deps, "m.txt", "c\n", other, install(true)),
            Ok(true)
        );
        assert_eq!(runs.get(), 5);
        assert_eq!(
            install_once(&deps, "m.txt", "c\n", other, install(true)),
            Ok(true)
        );
        assert_eq!(runs.get(), 5);
        assert_eq!(
            install_once(&deps, "m.txt", "", tool, install(true)),
            Ok(false)
        );
        assert_eq!((runs.get(), deps.exists()), (5, false));
        // A directory that can't be made, under a file, named as the CLI
        // names paths (`/` on Windows too, which `display` wouldn't give).
        let file = root.join("file");
        std::fs::write(&file, "").unwrap();
        let under = file.join("deps");
        let failed = install_once(&under, "m.txt", "a\n", tool, install(true)).unwrap_err();
        assert!(
            failed.starts_with(&format!("{}: ", slashed_path(&under))),
            "{failed}"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    /// Removes only what's under its root by plain names.
    #[test]
    fn removes_only_within() {
        let root = scratch("remove-within");
        let modules = root.join("node_modules");
        let kept = root.join("kept");
        std::fs::create_dir_all(modules.join("@s/x/y")).unwrap();
        std::fs::create_dir_all(&kept).unwrap();
        assert_eq!(remove_within(&modules, &modules.join("@s/x")), Ok(()));
        assert!(!modules.join("@s/x").exists() && modules.join("@s").exists());
        assert_eq!(remove_within(&modules, &modules.join("absent")), Ok(()));
        // Not through a link, but a link itself.
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(&kept, modules.join("@l")).unwrap();
            std::fs::create_dir_all(kept.join("x")).unwrap();
            assert!(remove_within(&modules, &modules.join("@l/x")).is_err());
            assert!(kept.join("x").exists());
            assert_eq!(remove_within(&modules, &modules.join("@l")), Ok(()));
            assert!(kept.join("x").exists() && !modules.join("@l").exists());
        }
        for outside in [
            modules.join("../kept"),
            modules.join("@s/../../kept"),
            modules.join(&kept),
            modules.clone(),
            root.clone(),
            kept.clone(),
        ] {
            assert!(
                remove_within(&modules, &outside).is_err(),
                "{}",
                outside.display()
            );
        }
        assert!(kept.exists() && modules.exists());
        // Paths named as the CLI names them (`/` on Windows too).
        let said = remove_within(&modules, &kept).unwrap_err();
        let (kept, modules) = (slashed_path(&kept), slashed_path(&modules));
        assert_eq!(said, format!("{kept} isn't in {modules}"));
        let _ = std::fs::remove_dir_all(&root);
    }

    fn causes(xml: &str) -> Vec<(String, Option<String>)> {
        junit(xml)
            .into_iter()
            .map(|c| (c.name.clone(), c.cause()))
            .collect()
    }

    #[test]
    fn reads_junit() {
        let xml = r#"<testsuite tests="3">
  <testcase name="a &amp; b" time="0"/>
  <testcase name="c"><failure message="expected 1 == (2) not (1)">trace</failure></testcase>
  <testcase name="d"><error>Traceback &lt;here&gt; &#x27;x&#39;</error></testcase>
</testsuite>"#;
        assert_eq!(
            causes(xml),
            [
                ("a & b".to_string(), None),
                (
                    "c".to_string(),
                    Some("expected 1 == (2) not (1)".to_string())
                ),
                ("d".to_string(), Some("Traceback <here> 'x'".to_string())),
            ]
        );
    }

    /// LuaUnit's failure says why in its `type`, after where; another's
    /// text may be CDATA, taken as it is.
    #[test]
    fn reads_luaunit_and_cdata() {
        let xml = r#"<testsuite tests="2">
  <testcase name="Test_.test_b">
    <failure type="a/tests/init-test.lua:19: expected 1 + 1 == (3) not (2)">
      <![CDATA[stack traceback:
	a/tests/init-test.lua:19]]></failure>
  </testcase>
  <testcase name="e"><failure><![CDATA[x < y]]></failure></testcase>
</testsuite>"#;
        assert_eq!(
            causes(xml),
            [
                (
                    "Test_.test_b".to_string(),
                    Some("expected 1 + 1 == (3) not (2)".to_string())
                ),
                ("e".to_string(), Some("x < y".to_string())),
            ]
        );
    }

    /// A run that ended as `status` (success, which every platform
    /// has), having printed `stdout` and `stderr`.
    fn ran(stdout: &[u8], stderr: &[u8]) -> Output {
        Output {
            status: ExitStatus::default(),
            stdout: stdout.to_vec(),
            stderr: stderr.to_vec(),
        }
    }

    /// The end of what a tool printed is quoted, indented, standard
    /// output then error, without blank lines around it or trailing
    /// space; nothing printed, or only blank lines, is nothing.
    #[test]
    fn quotes_what_a_tool_printed() {
        assert_eq!(tool_output(&ran(b"", b"")), "");
        assert_eq!(tool_output(&ran(b"\n  \r\n", b"\n")), "");
        let run = ran(b"\nout 1  \r\n\nout 2\n", b"err 1\n\n");
        assert_eq!(tool_output(&run), "    out 1\n\n    out 2\n    err 1");
        // Bytes that aren't UTF-8 are shown as replacements.
        assert_eq!(
            tool_output(&ran(b"bad \xff byte", b"")),
            "    bad \u{FFFD} byte"
        );
        // Output that doesn't end its last line is kept apart from error.
        assert_eq!(tool_output(&ran(b"out", b"err\n")), "    out\n    err");
    }

    /// Each line is quoted as a terminal would show it after a carriage
    /// return, as a progress bar's: only what came after the last one.
    #[test]
    fn quotes_what_a_terminal_shows() {
        let run = ran(b"10%\r50%\r100%\ndone\r\nlast\r", b"\rerr\n");
        assert_eq!(tool_output(&run), "    100%\n    done\n    last\n    err");
        // A line overwritten with spaces is a blank one, and so not
        // quoted at the end.
        assert_eq!(tool_output(&ran(b"a\nworking\r       \r", b"")), "    a");
    }

    /// Other control characters, but tabs, are shown as replacements, so
    /// what a tool printed can't color, retitle, or clear a terminal.
    #[test]
    fn quotes_no_control_characters() {
        let run = ran(b"\x1b[31mred\x1b[0m\tx\x07\x08\x7f", b"\x1b]0;title\x07\n");
        assert_eq!(
            tool_output(&run),
            "    \u{FFFD}[31mred\u{FFFD}[0m\tx\u{FFFD}\u{FFFD}\u{FFFD}\n    \u{FFFD}]0;title\u{FFFD}"
        );
    }

    /// Only the end of a long output is quoted: its last lines, at most
    /// so many bytes of them, after a mark that more came before.
    #[test]
    fn quotes_only_the_end() {
        let lines: Vec<String> = (1..=100).map(|n| format!("line {n}")).collect();
        let quoted = tool_output(&ran(lines.join("\n").as_bytes(), b""));
        let expected: Vec<String> = std::iter::once("    [...]".to_string())
            .chain((71..=100).map(|n| format!("    line {n}")))
            .collect();
        assert_eq!(quoted, expected.join("\n"));
        // Thirty lines are quoted whole; one more, and the first goes.
        let lines: Vec<String> = (1..=31).map(|n| format!("line {n}")).collect();
        let quoted = tool_output(&ran(lines[..30].join("\n").as_bytes(), b""));
        assert_eq!(quoted.lines().next(), Some("    line 1"));
        assert_eq!(quoted.lines().count(), 30);
        let quoted = tool_output(&ran(lines.join("\n").as_bytes(), b""));
        let quoted: Vec<&str> = quoted.lines().collect();
        assert_eq!(quoted[..2], ["    [...]", "    line 2"]);
        assert_eq!(quoted.len(), 31);
        // Fewer, longer lines are cut by bytes, within a line: here the
        // last 184 bytes of the 12th, then the 13th to the 20th.
        let lines: Vec<String> = (1..=20)
            .map(|n| format!("{n:02}{}", "x".repeat(998)))
            .collect();
        let quoted = tool_output(&ran(lines.join("\n").as_bytes(), b""));
        let quoted: Vec<&str> = quoted.lines().collect();
        let partial = format!("    {}", "x".repeat(184));
        assert_eq!(quoted[..2], ["    [...]", &partial]);
        let whole: Vec<String> = lines[12..].iter().map(|l| format!("    {l}")).collect();
        assert_eq!(quoted[2..], whole);
        // One long line, of two-byte characters, is cut to its end, on a
        // character's boundary.
        let long = "é".repeat(10_000) + "end";
        let quoted = tool_output(&ran(b"", long.as_bytes()));
        let (mark, rest) = quoted.split_once('\n').unwrap();
        assert_eq!(mark, "    [...]");
        assert!(
            rest.starts_with("    é") && rest.ends_with("éend"),
            "{rest}"
        );
        assert!(rest.len() <= 4 + TAIL_BYTES, "{}", rest.len());
        assert!(rest.len() >= TAIL_BYTES - 1, "{}", rest.len());
    }

    /// That a tool failed says how it ended, then quotes what it printed,
    /// if anything.
    #[test]
    fn says_how_a_tool_failed() {
        let run = ran(b"", b"");
        let status = run.status;
        assert_eq!(
            tool_failed("x failed", &run),
            format!("x failed ({status})")
        );
        let run = ran(b"why\n", b"");
        assert_eq!(
            tool_failed("x failed", &run),
            format!("x failed ({status})\n    why")
        );
    }

    /// How a tool ended reads as std says it: an exit status, or the
    /// signal that ended it.
    #[cfg(unix)]
    #[test]
    fn says_how_a_tool_ended() {
        use std::os::unix::process::ExitStatusExt;
        let mut run = ran(b"", b"");
        run.status = ExitStatus::from_raw(3 << 8);
        assert_eq!(tool_failed("x failed", &run), "x failed (exit status: 3)");
        run.status = ExitStatus::from_raw(9);
        assert_eq!(
            tool_failed("x failed", &run),
            "x failed (signal: 9 (SIGKILL))"
        );
    }
}
