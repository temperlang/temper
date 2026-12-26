//! `temper bump`: changes libraries' versions, in their
//! `config.temper.md` files, by bump specifiers (temperlang/rfcs,
//! `rfcs/719-library-bundles`, "Versions, and `temper bump`";
//! [`temper_semver::bump`]).
//!
//! - **It edits the version's text, and nothing else.**  Config settling
//!   keeps where each export's initializer is ([`Config::values`]).  Only
//!   an initializer that is a plain string literal is changed: its text
//!   must be exactly the version settling read, in double quotes.  A
//!   computed version, or one with escapes or interpolation, is refused,
//!   saying where it is, since splicing text into it could change what it
//!   computes.  The rest of the file, Markdown and all, stays byte for
//!   byte the same.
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
//!   problem said; if any can't be bumped, no file is written.
//! - **It says what it changed,** as `path:line:` lines that editors link:
//!   the version's line as it was, then as it is.

use crate::bundle::Problems;
use temper_frontend::log::{Pos, Value, record};
use temper_frontend::project::{CONFIG_FILE, Config, LibrarySources, find_libraries};
use temper_frontend::sources::Sources;
use temper_semver::SemVer;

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
    /// Where the new version's literal is in it, quotes and all, in
    /// UTF-16 units, as records' positions count; for an unchanged
    /// version, its initializer.
    pub left: usize,
    pub right: usize,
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
            ..
        } = self;
        let pos = Pos {
            loc: path.clone(),
            left: self.left,
            right: self.right,
        };
        let message = self.message(dry_run);
        let values: [Value; 5] = [
            library.as_str().into(),
            old_version.to_string().into(),
            new_version.to_string().into(),
            path.as_str().into(),
            (*line).into(),
        ];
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
        problems.say(
            "BumpNothing",
            "temper bump: no library to bump; give NAME@SPEC, as my-lib@patch",
            &[],
        );
        return None;
    }
    let classes = crate::Registry::built_in().config_classes();
    let libraries = find_libraries(sources, root, &classes);
    let mut edits = Vec::new();
    let mut seen: Vec<&str> = Vec::new();
    for arg in args {
        let Some((name, spec)) = arg.split_once('@') else {
            let text =
                format!("temper bump: {arg}: give a library and a bump specifier, as {arg}@patch");
            problems.say("BumpArgument", &text, &[arg.as_str().into()]);
            continue;
        };
        if seen.contains(&name) {
            let text = format!("temper bump: {name} is named more than once");
            problems.say("BumpTwice", &text, &[name.into()]);
            continue;
        }
        seen.push(name);
        let Some(library) = libraries.iter().find(|l| l.config.name == name) else {
            no_such_library(name, &libraries, problems);
            continue;
        };
        if let Some(edit) = edit(library, spec, problems) {
            edits.push(edit);
        }
    }
    (problems.count == before).then_some(edits)
}

/// Says that no library under the work root is named `name`, listing
/// those that are.
fn no_such_library(name: &str, libraries: &[LibrarySources], problems: &mut Problems) {
    let mut names: Vec<&str> = libraries.iter().map(|l| l.config.name.as_str()).collect();
    names.sort();
    let known = match names.is_empty() {
        true => "there are none".to_string(),
        false => format!("there are {}", names.join(", ")),
    };
    let text = format!("temper bump: no library named {name} under the work root; {known}");
    problems.say(
        "NoSuchLibrary",
        &text,
        &[name.into(), names.join(", ").into()],
    );
}

/// One library's edit, by a bump specifier; or none, having said why.
fn edit(library: &LibrarySources, spec: &str, problems: &mut Problems) -> Option<Edit> {
    let config = &library.config;
    let name = &config.name;
    let path = format!("{}/{CONFIG_FILE}", library.root);
    // TODO: insert `export let version = "…";` after the `name` export
    // when a config has none, as the RFC says, rather than refusing.
    let Some((start, end)) = place(config, "version") else {
        // Declared without an initializer.
        if let Some((_, key)) = config.keys.iter().find(|(k, _)| k == "version") {
            let line = line_of(&config.text, key.start as usize);
            not_literal(&path, line, name, problems);
            return None;
        }
        let text = format!(
            "{path}: {name} has no version for temper bump to change; \
             add `export let version = \"0.0.0\";` after its name, then bump"
        );
        problems.say(
            "NoVersion",
            &text,
            &[path.as_str().into(), name.as_str().into()],
        );
        return None;
    };
    let line = line_of(&config.text, start);
    let given = config.get("version");
    // An empty specifier reads the version, which settling worked out,
    // however it's written.
    let reading = spec.trim().is_empty();
    // Else a plain string literal: its text, exactly the version settling
    // read, quoted. A version is SemVer's ASCII, which needs no escapes.
    let literal = config.text.get(start..end).unwrap_or("");
    let old = given.filter(|v| reading || literal == format!("\"{v}\""));
    let Some(old) = old else {
        not_literal(&path, line, name, problems);
        return None;
    };
    let old_version: SemVer = match old.parse() {
        Ok(v) => v,
        // Settling checks a version is SemVer, so this is a safeguard.
        Err(e) => {
            let text = format!("{path}:{line}: {name}'s version: {e}");
            problems.say(
                "NotSemVer",
                &text,
                &[path.as_str().into(), e.to_string().into()],
            );
            return None;
        }
    };
    let units = |s: &str| s.encode_utf16().count();
    if reading {
        let left = units(&config.text[..start]);
        let before = line_text(&config.text, start);
        return Some(Edit {
            library: name.clone(),
            path,
            line,
            after: before.clone(),
            before,
            new_version: old_version.clone(),
            old_version,
            text: config.text.clone(),
            left,
            right: left + units(&config.text[start..end]),
            changed: false,
        });
    }
    let new_version = match temper_semver::bump(&old_version, spec) {
        Ok(v) => v,
        Err(e) => {
            let text = format!("temper bump: {name}@{spec}: {e}");
            let values: [Value; 3] = [name.as_str().into(), spec.into(), e.to_string().into()];
            problems.say("BumpSpecifier", &text, &values);
            return None;
        }
    };
    let literal = format!("\"{new_version}\"");
    let text = format!("{}{literal}{}", &config.text[..start], &config.text[end..]);
    let left = units(&text[..start]);
    let right = left + units(&literal);
    Some(Edit {
        library: name.clone(),
        path,
        line,
        before: line_text(&config.text, start),
        after: line_text(&text, start),
        old_version,
        new_version,
        text,
        left,
        right,
        changed: true,
    })
}

/// The line that a byte offset is on, without its indentation.
fn line_text(text: &str, offset: usize) -> String {
    let from = text[..offset].rfind('\n').map_or(0, |i| i + 1);
    let to = text[offset..].find('\n').map_or(text.len(), |i| offset + i);
    text[from..to].trim().to_string()
}

/// Says that a library's version, on `line`, isn't one temper bump can
/// change.
fn not_literal(path: &str, line: usize, name: &str, problems: &mut Problems) {
    let text = format!(
        "{path}:{line}: {name}'s version isn't a string literal holding a \
         semantic version, as `export let version = \"1.2.3\";`, so temper \
         bump can't change it"
    );
    let values = [path.into(), line.into(), name.into()];
    problems.say("VersionNotLiteral", &text, &values);
}

/// Where an export's initializer is, as byte offsets in the config's
/// text, if the config exports `key` with one.
fn place(config: &Config, key: &str) -> Option<(usize, usize)> {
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

/// Writes each changed edit's file: each to a temporary file beside it,
/// then renamed over it, so a file is never left half written.  Stops at
/// the first failure, giving the path and why.
pub fn write(edits: &[Edit]) -> Result<(), (String, std::io::Error)> {
    for edit in edits.iter().filter(|e| e.changed) {
        let temporary = format!("{}.bump-{}", edit.path, std::process::id());
        let written = std::fs::write(&temporary, &edit.text)
            .and_then(|()| std::fs::rename(&temporary, &edit.path));
        if let Err(e) = written {
            let _ = std::fs::remove_file(&temporary);
            return Err((edit.path.clone(), e));
        }
    }
    Ok(())
}
