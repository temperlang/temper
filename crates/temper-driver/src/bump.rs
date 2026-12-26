//! `temper bump`: changes libraries' versions, in their
//! `config.temper.md` files, by bump specifiers (temperlang/rfcs,
//! `rfcs/719-library-bundles`, "Versions, and `temper bump`";
//! [`temper_semver::bump`]).
//!
//! - **It edits the version's text, and nothing else.**  Config settling
//!   keeps where each export's initializer is ([`Config::values`]).  The
//!   initializer is changed only if it's a string literal whose decoded
//!   text is exactly the version settling read ([`is_literal_of`]); it's
//!   then replaced whole, by the new version encoded as a Temper string
//!   literal ([`string_literal`]).  A computed version, or one that
//!   interpolates, is refused, saying where it is, since changing its text
//!   could change what it computes.  The rest of the file, Markdown and
//!   all, stays byte for byte the same.
//! - **An empty specifier, as `my-lib@`, reads the version** and changes
//!   nothing, so the version needn't be a string literal: any version
//!   settling works out is said.  With `--dry-run`, any specifier reads
//!   what the version would be, so a workflow can learn versions without
//!   changing files.
//! - **A config with no `version` is refused, for now.**  The RFC has
//!   `temper bump` insert `export let version = "…";` after the `name`
//!   export; until it does, the message says what to add.
//! - **With `--logformat json`,** each library's version is a record,
//!   `VersionAfterBump`, on stdout in place of the lines: the library,
//!   the versions, and where the version is ([`Edit::record`]).
//! - **All or nothing.**  Every library named is checked first, and every
//!   problem said ([`BumpProblem`]); if any can't be bumped, no file is
//!   written.
//! - **It says what it changed,** as `path:line:` lines that editors link:
//!   the version's line as it was, then as it is.

use crate::bundle::{Problem, Problems};
use std::fmt;
use temper_frontend::interp::string_literal;
use temper_frontend::log::{Pos, Value, record};
use temper_frontend::project::{CONFIG_FILE, Config, LibrarySources, find_libraries};
use temper_frontend::sources::Sources;
use temper_semver::SemVer;
use temper_syntax::unpack::unpack_string;

/// What keeps `temper bump` from bumping, each saying itself
/// ([`Problem`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum BumpProblem {
    /// No `NAME@SPEC` was given.
    Nothing,
    /// An argument without `@`.
    Argument { arg: String },
    /// A library named in more than one argument.
    Twice { name: String },
    /// No library under the work root has the name; `known` are those
    /// that do, sorted.
    NoSuchLibrary { name: String, known: Vec<String> },
    /// The library's config exports no `version`.
    NoVersion { path: String, name: String },
    /// The version, on `line`, isn't a string literal holding it.
    NotLiteral {
        path: String,
        line: usize,
        name: String,
    },
    /// The version isn't a semantic version.  Settling checks it is, so
    /// this is a safeguard.
    NotSemVer {
        path: String,
        line: usize,
        name: String,
        why: String,
    },
    /// The bump specifier doesn't parse, or its result isn't a version.
    Specifier {
        name: String,
        spec: String,
        why: String,
    },
    /// The config couldn't be written.
    Write { path: String, why: String },
}

impl fmt::Display for BumpProblem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            BumpProblem::Nothing => write!(
                f,
                "temper bump: no library to bump; give NAME@SPEC, as my-lib@patch"
            ),
            BumpProblem::Argument { arg } => write!(
                f,
                "temper bump: {arg}: give a library and a bump specifier, as {arg}@patch"
            ),
            BumpProblem::Twice { name } => {
                write!(f, "temper bump: {name} is named more than once")
            }
            BumpProblem::NoSuchLibrary { name, known } => {
                write!(
                    f,
                    "temper bump: no library named {name} under the work root; "
                )?;
                match known.is_empty() {
                    true => write!(f, "there are none"),
                    false => write!(f, "there are {}", known.join(", ")),
                }
            }
            BumpProblem::NoVersion { path, name } => write!(
                f,
                "{path}: {name} has no version for temper bump to change; \
                 add `export let version = \"0.0.0\";` after its name, then bump"
            ),
            BumpProblem::NotLiteral { path, line, name } => write!(
                f,
                "{path}:{line}: {name}'s version isn't a string literal holding a \
                 semantic version, as `export let version = \"1.2.3\";`, so temper \
                 bump can't change it"
            ),
            BumpProblem::NotSemVer {
                path,
                line,
                name,
                why,
            } => write!(f, "{path}:{line}: {name}'s version: {why}"),
            BumpProblem::Specifier { name, spec, why } => {
                write!(f, "temper bump: {name}@{spec}: {why}")
            }
            BumpProblem::Write { path, why } => write!(f, "{path}: couldn't write it: {why}"),
        }
    }
}

impl Problem for BumpProblem {
    fn template(&self) -> &'static str {
        match self {
            BumpProblem::Nothing => "BumpNothing",
            BumpProblem::Argument { .. } => "BumpArgument",
            BumpProblem::Twice { .. } => "BumpTwice",
            BumpProblem::NoSuchLibrary { .. } => "NoSuchLibrary",
            BumpProblem::NoVersion { .. } => "NoVersion",
            BumpProblem::NotLiteral { .. } => "VersionNotLiteral",
            BumpProblem::NotSemVer { .. } => "NotSemVer",
            BumpProblem::Specifier { .. } => "BumpSpecifier",
            BumpProblem::Write { .. } => "BumpWrite",
        }
    }

    fn values(&self) -> Vec<Value> {
        match self {
            BumpProblem::Nothing => Vec::new(),
            BumpProblem::Argument { arg } => vec![arg.as_str().into()],
            BumpProblem::Twice { name } => vec![name.as_str().into()],
            BumpProblem::NoSuchLibrary { name, known } => {
                vec![name.as_str().into(), known.join(", ").into()]
            }
            BumpProblem::NoVersion { path, name } => {
                vec![path.as_str().into(), name.as_str().into()]
            }
            BumpProblem::NotLiteral { path, line, name } => {
                vec![path.as_str().into(), (*line).into(), name.as_str().into()]
            }
            BumpProblem::NotSemVer { path, why, .. } => {
                vec![path.as_str().into(), why.as_str().into()]
            }
            BumpProblem::Specifier { name, spec, why } => vec![
                name.as_str().into(),
                spec.as_str().into(),
                why.as_str().into(),
            ],
            BumpProblem::Write { path, why } => {
                vec![path.as_str().into(), why.as_str().into()]
            }
        }
    }
}

/// One library's version, and the change to its config file, if any:
/// where it is, the version's line before and after, and the file's whole
/// new text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Edit {
    /// The library, by name.
    pub library: String,
    /// The config file, as `src/config.temper.md`.
    pub path: String,
    /// The version's line, from 1.
    pub line: usize,
    /// That line's text, before and after.
    pub before: String,
    pub after: String,
    pub old_version: SemVer,
    pub new_version: SemVer,
    /// The file's text after the change.
    pub text: String,
    /// Where the new version's literal is in it, as byte offsets; for an
    /// unchanged version, its initializer.
    pub span: (usize, usize),
    /// Whether the file changes: false for an empty specifier, which only
    /// reads the version.
    pub changed: bool,
}

impl Edit {
    /// What `temper bump` prints for it: the line as it was, then as it
    /// is, each after `path:line:`; or, for an unchanged version, what it
    /// is.
    pub fn lines(&self, dry_run: bool) -> String {
        let Edit {
            path,
            line,
            before,
            after,
            ..
        } = self;
        match self.changed {
            true => format!("{path}:{line}: {before}\n{path}:{line}: {after}\n"),
            false => format!("{}\n", self.message(dry_run)),
        }
    }

    /// What its record says: `path:line: my-lib's version is now 1.0.2,
    /// from 1.0.1`, or `would be`, or for an unchanged version, `is 1.0.1`.
    fn message(&self, dry_run: bool) -> String {
        let Edit {
            library,
            path,
            line,
            old_version,
            new_version,
            ..
        } = self;
        let at = format!("{path}:{line}: {library}'s version");
        match (self.changed, dry_run) {
            (false, _) => format!("{at} is {new_version}"),
            (true, true) => format!("{at} would be {new_version}, from {old_version}"),
            (true, false) => format!("{at} is now {new_version}, from {old_version}"),
        }
    }

    /// Its JSON record, for `--logformat json`: `VersionAfterBump`, at the
    /// new version's literal, with the library, the old and new versions,
    /// the config's path, and the line.  A dry run says the same, but as
    /// what the version would be; an unchanged version has the same old
    /// and new.
    pub fn record(&self, dry_run: bool) -> String {
        let Edit {
            library,
            path,
            line,
            old_version,
            new_version,
            text,
            span: (start, end),
            ..
        } = self;
        let pos = Pos::of_bytes(path, text, *start, *end);
        let values: [Value; 5] = [
            library.as_str().into(),
            old_version.to_string().into(),
            new_version.to_string().into(),
            path.as_str().into(),
            (*line).into(),
        ];
        let message = self.message(dry_run);
        record("info", "VersionAfterBump", Some(&pos), &values, &message)
    }
}

/// The edits that `NAME@SPEC` arguments ask for, for libraries under the
/// work root `root`; or none, having said every problem.  Nothing is
/// written.
pub fn plan(
    sources: &Sources,
    root: &str,
    args: &[String],
    problems: &mut Problems,
) -> Option<Vec<Edit>> {
    let before = problems.count;
    if args.is_empty() {
        problems.report(&BumpProblem::Nothing);
        return None;
    }
    let classes = crate::Registry::built_in().config_classes();
    let libraries = find_libraries(sources, root, &classes);
    let mut edits = Vec::new();
    let mut seen: Vec<&str> = Vec::new();
    for arg in args {
        let Some((name, spec)) = arg.split_once('@') else {
            problems.report(&BumpProblem::Argument { arg: arg.clone() });
            continue;
        };
        if seen.contains(&name) {
            problems.report(&BumpProblem::Twice { name: name.into() });
            continue;
        }
        seen.push(name);
        let Some(library) = libraries.iter().find(|l| l.config.name == name) else {
            let mut known: Vec<String> = libraries.iter().map(|l| l.config.name.clone()).collect();
            known.sort();
            let name = name.into();
            problems.report(&BumpProblem::NoSuchLibrary { name, known });
            continue;
        };
        match edit(library, spec) {
            Ok(edit) => edits.push(edit),
            Err(problem) => problems.report(&problem),
        }
    }
    (problems.count == before).then_some(edits)
}

/// One library's edit, by a bump specifier; or what keeps it from one.
fn edit(library: &LibrarySources, spec: &str) -> Result<Edit, BumpProblem> {
    let config = &library.config;
    let name = config.name.clone();
    let path = format!("{}/{CONFIG_FILE}", library.root);
    // TODO: insert `export let version = "…";` after the `name` export
    // when a config has none, as the RFC says, rather than refusing.
    let Some((start, end)) = initializer(config, "version") else {
        // Declared without an initializer.
        if let Some((_, key)) = config.keys.iter().find(|(k, _)| k == "version") {
            let line = line_of(&config.text, key.start as usize);
            return Err(BumpProblem::NotLiteral { path, line, name });
        }
        return Err(BumpProblem::NoVersion { path, name });
    };
    let line = line_of(&config.text, start);
    // An empty specifier reads the version, which settling worked out,
    // however it's written.  Else it's changed only where it's a string
    // literal meaning exactly that version.
    let reading = spec.trim().is_empty();
    let written = &config.text[start..end];
    let given = config.get("version");
    let Some(old) = given.filter(|v| reading || is_literal_of(written, v)) else {
        return Err(BumpProblem::NotLiteral { path, line, name });
    };
    let old_version: SemVer = match old.parse() {
        Ok(version) => version,
        Err(why) => {
            let why = format!("{why}");
            return Err(BumpProblem::NotSemVer {
                path,
                line,
                name,
                why,
            });
        }
    };
    if reading {
        let before = line_text(&config.text, start);
        return Ok(Edit {
            library: name,
            path,
            line,
            after: before.clone(),
            before,
            new_version: old_version.clone(),
            old_version,
            text: config.text.clone(),
            span: (start, end),
            changed: false,
        });
    }
    let new_version = match temper_semver::bump(&old_version, spec) {
        Ok(version) => version,
        Err(why) => {
            let spec = spec.to_string();
            let why = why.to_string();
            return Err(BumpProblem::Specifier { name, spec, why });
        }
    };
    // The literal is replaced whole, so how the old one was escaped
    // doesn't matter; the new one is encoded as Temper writes strings.
    let literal = string_literal(&new_version.to_string());
    let text = format!("{}{literal}{}", &config.text[..start], &config.text[end..]);
    Ok(Edit {
        library: name,
        path,
        line,
        before: line_text(&config.text, start),
        after: line_text(&text, start),
        old_version,
        new_version,
        span: (start, start + literal.len()),
        text,
        changed: true,
    })
}

/// Whether `written`, an initializer's text, is a string literal that
/// means `version`: quoted, and decoding to exactly it.  Anything else is
/// refused, and needn't be told apart: decoding takes the text between
/// the outer quotes as one string's content, and a version holds no `"`,
/// `$`, or line break, so text that interpolates, holds more than one
/// string, or is a multi-line string never decodes to one.
fn is_literal_of(written: &str, version: &str) -> bool {
    written.len() >= 2
        && written.starts_with('"')
        && written.ends_with('"')
        && unpack_string(written, true).as_deref() == Some(version)
}

/// Where an export's initializer is, as byte offsets in the config's
/// text, if the config exports `key` with one.
fn initializer(config: &Config, key: &str) -> Option<(usize, usize)> {
    (config.values.iter())
        .find(|(k, _)| k == key)
        .map(|(_, span)| (span.start as usize, span.end as usize))
}

/// The line, from 1, that a byte offset is on.
fn line_of(text: &str, offset: usize) -> usize {
    text.as_bytes()[..offset.min(text.len())]
        .iter()
        .filter(|&&b| b == b'\n')
        .count()
        + 1
}

/// The line that a byte offset is on, without its indentation.
fn line_text(text: &str, offset: usize) -> String {
    let from = text[..offset].rfind('\n').map_or(0, |i| i + 1);
    let to = text[offset..].find('\n').map_or(text.len(), |i| offset + i);
    text[from..to].trim().to_string()
}

/// Writes each changed edit's file: each to a temporary file beside it,
/// then renamed over it, so a file is never left half written.  Stops at
/// the first failure, saying which file and why.
pub fn write(edits: &[Edit]) -> Result<(), BumpProblem> {
    for edit in edits.iter().filter(|e| e.changed) {
        let temporary = format!("{}.bump-{}", edit.path, std::process::id());
        let written = std::fs::write(&temporary, &edit.text)
            .and_then(|()| std::fs::rename(&temporary, &edit.path));
        if let Err(why) = written {
            let _ = std::fs::remove_file(&temporary);
            let path = edit.path.clone();
            let why = why.to_string();
            return Err(BumpProblem::Write { path, why });
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A literal means a version only by its decoded text.
    #[test]
    fn literals_compare_by_decoded_text() {
        assert!(is_literal_of("\"1.2.0\"", "1.2.0"));
        // Escapes decode first.
        assert!(is_literal_of("\"1.\\u{32}.0\"", "1.2.0"));
        assert!(is_literal_of("\"1.\\x32.0\"", "1.2.0"));
        // Interpolation, other strings, and other text never match.
        assert!(!is_literal_of("\"${major}.0.0\"", "3.0.0"));
        assert!(!is_literal_of("\"1.2\" + \".0\"", "1.2.0"));
        assert!(!is_literal_of("\"\"\"\n1.2.0\n\"\"\"", "1.2.0"));
        assert!(!is_literal_of("version()", "1.2.0"));
        assert!(!is_literal_of("\"", ""));
        assert!(!is_literal_of("\"1.2.1\"", "1.2.0"));
    }
}
