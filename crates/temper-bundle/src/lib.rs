//! A published Temper library's *bundle*, as temperlang/rfcs'
//! `rfcs/719-library-bundles` describes it: a tarball of the library's
//! translations and the sources they were built from, with `.tempermeta/`
//! saying what's in it.
//!
//! ```text
//! NAME-VERSION/
//!   .tempermeta/bundle.json       the format, name, version, and each
//!                                 translation's digest
//!   .tempermeta/files.txt         each other file's SHA-256 and name, as
//!                                 sha256sum
//!   .tempermeta/source/dirhash    workroot-snapshot's digest
//!   .tempermeta/source/git-head   the Git commit checked out, if any
//!   readmes/                      READMEs given for the bundle, by their
//!                                 own names, as `README.ja.md`
//!   workroot-snapshot/            the files the build read, by their
//!                                 paths under the work root
//!   temper.out/BACKEND/           each backend's translation
//! ```
//!
//! `NAME-VERSION` splits one way only: a name has no `.`, and a version
//! does.
//!
//! The snapshot is what the build read, as it read it, so what its scan
//! skips (`.temperignore`, `.gitignore`) isn't there, and no file is
//! singled out by its name.  READMEs aren't sources, and one about a whole
//! project may sit outside every library, so they're given explicitly
//! and kept apart, in `readmes/`, where a reader may choose among them,
//! as by a locale in their names.  Every digest is in-toto's `dirHash`
//! ([`dir_hash`]), which depends only on files' names and contents, not
//! on how the tarball is encoded or compressed.  The tarball itself is
//! reproducible ([`Bundle::tarball`]): the same files give the same
//! bytes.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};

/// The bundle format's version, `bundle.json`'s `format`.
pub const FORMAT: u32 = 1;
/// The version of a library whose config gives none: a pre-release of
/// `0.0.0`, so before every version a library gives itself.
pub const UNVERSIONED: &str = "0.0.0-unversioned";

/// `.tempermeta/bundle.json`.
pub const BUNDLE_JSON: &str = ".tempermeta/bundle.json";
/// `.tempermeta/files.txt`.
pub const FILES_TXT: &str = ".tempermeta/files.txt";
/// The directory holding what the build read.
pub const SNAPSHOT: &str = "workroot-snapshot";
/// The directory holding the READMEs.
pub const READMES: &str = "readmes";
/// `.tempermeta/source/dirhash`: the snapshot's `dirHash`.
pub const SOURCE_DIRHASH: &str = ".tempermeta/source/dirhash";
/// `.tempermeta/source/git-head`: the Git commit checked out.
pub const SOURCE_GIT_HEAD: &str = ".tempermeta/source/git-head";

/// Files' bytes by their names, `/`-separated, relative to their part.
/// Sorted by the names' UTF-8 bytes, as Go sorts strings, since that's
/// how `String` orders.
pub type Files = BTreeMap<String, Vec<u8>>;

/// SHA-256, in lower-case hex.
pub fn sha256_hex(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(64);
    for b in Sha256::digest(bytes) {
        let _ = write!(out, "{b:02x}");
    }
    out
}

/// `sha256sum`'s lines for the files, in order: `HEX  NAME\n` each.
pub fn summary_lines(files: &Files) -> String {
    let mut out = String::new();
    for (name, bytes) in files {
        let _ = writeln!(out, "{}  {name}", sha256_hex(bytes));
    }
    out
}

/// in-toto's `dirHash`: Go's dirhash `h1` without its `h1:` prefix, in
/// lower-case hex.  That's the SHA-256 of [`summary_lines`], with names
/// relative to the directory.
pub fn dir_hash(files: &Files) -> String {
    sha256_hex(summary_lines(files).as_bytes())
}

/// Whether `text` is a semantic version (semver.org, 2.0.0): three
/// numbers without leading zeros, then perhaps a `-` pre-release and a
/// `+` build, each dot-separated identifiers of ASCII letters, digits,
/// and `-`, with no leading zeros in a numeric pre-release identifier.
pub fn is_semver(text: &str) -> bool {
    let (rest, build) = match text.split_once('+') {
        Some((rest, build)) => (rest, Some(build)),
        None => (text, None),
    };
    let (core, pre) = match rest.split_once('-') {
        Some((core, pre)) => (core, Some(pre)),
        None => (rest, None),
    };
    let numeric = |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_digit());
    let number = |s: &str| numeric(s) && (s == "0" || !s.starts_with('0'));
    let identifier =
        |s: &str| !s.is_empty() && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-');
    let numbers: Vec<&str> = core.split('.').collect();
    numbers.len() == 3
        && numbers.iter().all(|n| number(n))
        && pre.is_none_or(|p| {
            p.split('.')
                .all(|i| identifier(i) && (!numeric(i) || number(i)))
        })
        && build.is_none_or(|b| b.split('.').all(identifier))
}

/// Why a bundle couldn't be made.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Problem(pub String);

impl std::fmt::Display for Problem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Problem {}

/// Temper's rules for names in a part, beyond Go's: no empty, `.`, or `..`
/// segments, no line breaks or backslashes, Unicode NFC as far as can be
/// told without tables (see below), and no two names differing only in
/// case.
///
/// Full NFC checking needs Unicode's tables, which this crate doesn't
/// carry, so a name with a combining mark is refused, which catches the
/// decomposed forms file systems produce, as macOS's `cafe\u{301}`.
// TODO: Use the Rust translation of temperlang/is-a-slug.
pub fn check_names(part: &str, files: &Files) -> Result<(), Problem> {
    let mut folded: BTreeMap<String, &str> = BTreeMap::new();
    for name in files.keys() {
        if name.contains(['\n', '\r', '\\']) {
            return Err(Problem(format!(
                "{part}: {name:?} has a line break or backslash"
            )));
        }
        if name
            .split('/')
            .any(|s| s.is_empty() || s == "." || s == "..")
        {
            return Err(Problem(format!(
                "{part}: {name:?} isn't a plain relative name"
            )));
        }
        if name.chars().any(is_combining_mark) {
            return Err(Problem(format!(
                "{part}: {name:?} has a combining mark, so may not be in Unicode NFC"
            )));
        }
        if let Some(other) = folded.insert(name.to_lowercase(), name) {
            return Err(Problem(format!(
                "{part}: {other:?} and {name:?} differ only in case"
            )));
        }
    }
    Ok(())
}

/// The combining diacritical marks blocks, which decomposed Latin, Greek,
/// and Cyrillic letters use.
fn is_combining_mark(c: char) -> bool {
    matches!(c, '\u{300}'..='\u{36F}' | '\u{1AB0}'..='\u{1AFF}' | '\u{1DC0}'..='\u{1DFF}' | '\u{20D0}'..='\u{20FF}' | '\u{FE20}'..='\u{FE2F}')
}

/// What goes in a bundle.
#[derive(Clone, Debug)]
pub struct Bundle {
    /// The library's name, as its config gives it.
    pub name: String,
    /// Its semantic version.
    pub version: String,
    /// The files the build read, as it read them, by their paths under
    /// the work root.
    pub snapshot: Files,
    /// The Git commit checked out, SHA-1 or SHA-256 in lower-case hex, if
    /// the library is in a Git repository.
    pub git_head: Option<String>,
    /// READMEs, by their file names, no directories.
    pub readmes: Files,
    /// Each backend's translation, by the backend's name.
    pub outputs: BTreeMap<String, Files>,
}

impl Bundle {
    /// The top directory, and the bundle's file name without `.tar.gz`.
    pub fn top(&self) -> String {
        format!("{}-{}", self.name, self.version)
    }

    /// The translations, by directory: each `temper.out/BACKEND`.
    pub fn parts(&self) -> Vec<(String, &Files)> {
        (self.outputs.iter())
            .map(|(backend, files)| (format!("temper.out/{backend}"), files))
            .collect()
    }

    /// `.tempermeta/source/dirhash`'s digest.
    pub fn source_dir_hash(&self) -> String {
        dir_hash(&self.snapshot)
    }

    /// Every file but `bundle.json` and `files.txt`, named from the top
    /// directory.
    fn contents(&self) -> Files {
        let mut all = Files::new();
        let directories = [
            (SNAPSHOT.to_string(), &self.snapshot),
            (READMES.to_string(), &self.readmes),
        ];
        for (dir, files) in directories.into_iter().chain(self.parts()) {
            for (name, bytes) in files {
                all.insert(format!("{dir}/{name}"), bytes.clone());
            }
        }
        let line = |text: &str| format!("{text}\n").into_bytes();
        all.insert(SOURCE_DIRHASH.into(), line(&self.source_dir_hash()));
        if let Some(head) = &self.git_head {
            all.insert(SOURCE_GIT_HEAD.into(), line(head));
        }
        all
    }

    /// `.tempermeta/files.txt`.
    pub fn files_txt(&self) -> String {
        summary_lines(&self.contents())
    }

    /// `.tempermeta/bundle.json`: keys sorted, two-space indents, and a
    /// final newline.
    pub fn bundle_json(&self) -> String {
        let mut parts = Map::new();
        for (part, files) in self.parts() {
            parts.insert(part, json!({ "dirHash": dir_hash(files) }));
        }
        // Inserted in order, so sorted whether or not some crate turns on
        // serde_json's `preserve_order`.
        let mut top = Map::new();
        top.insert("format".into(), FORMAT.into());
        top.insert("name".into(), self.name.clone().into());
        top.insert("parts".into(), Value::Object(parts));
        top.insert("version".into(), self.version.clone().into());
        let mut text = serde_json::to_string_pretty(&Value::Object(top))
            .unwrap_or_else(|_| unreachable!("strings and numbers always serialize"));
        text.push('\n');
        text
    }

    /// The `.tar.gz`, reproducibly: entries sorted by name, each with mode
    /// 644, time 0, and no owners; gzip's header has no time or name.
    #[cfg(feature = "tarball")]
    pub fn tarball(&self) -> Result<Vec<u8>, Problem> {
        check_names(SNAPSHOT, &self.snapshot)?;
        check_names(READMES, &self.readmes)?;
        if let Some(nested) = self.readmes.keys().find(|n| n.contains('/')) {
            return Err(Problem(format!("{READMES}: {nested:?} is in a directory")));
        }
        for (part, files) in self.parts() {
            check_names(&part, files)?;
        }
        let mut all = self.contents();
        all.insert(FILES_TXT.to_string(), self.files_txt().into_bytes());
        all.insert(BUNDLE_JSON.to_string(), self.bundle_json().into_bytes());
        let top = self.top();
        let io = |e: std::io::Error| Problem(format!("writing the bundle: {e}"));
        let mut tar = tar::Builder::new(Vec::new());
        tar.mode(tar::HeaderMode::Deterministic);
        for (name, bytes) in &all {
            let mut header = tar::Header::new_gnu();
            header.set_size(bytes.len() as u64);
            header.set_mode(0o644);
            header.set_mtime(0);
            header.set_uid(0);
            header.set_gid(0);
            header.set_entry_type(tar::EntryType::Regular);
            tar.append_data(&mut header, format!("{top}/{name}"), bytes.as_slice())
                .map_err(io)?;
        }
        let raw = tar.into_inner().map_err(io)?;
        use std::io::Write as _;
        let mut gz = flate2::GzBuilder::new()
            .mtime(0)
            .write(Vec::new(), flate2::Compression::best());
        gz.write_all(&raw).map_err(io)?;
        gz.finish().map_err(io)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn files(entries: &[(&str, &[u8])]) -> Files {
        entries
            .iter()
            .map(|(n, b)| (n.to_string(), b.to_vec()))
            .collect()
    }

    fn tiny() -> Bundle {
        Bundle {
            name: "tiny".into(),
            version: "1.0.0".into(),
            snapshot: files(&[
                ("README.md", b"# Tiny\n\nSays hello.\n"),
                ("src/config.temper.md", b"cfg\n"),
            ]),
            git_head: Some("b1cd380a5e852efce4ea2748ec4de33279957142".into()),
            readmes: Files::new(),
            outputs: [("js".to_string(), files(&[("index.js", b"x\n")]))].into(),
        }
    }

    /// Digests that publish-action's `bundle.py` computed, and that Vale's
    /// publishing tests use, of the same files.
    #[test]
    fn digests_match_bundle_py() {
        let b = tiny();
        assert_eq!(
            b.source_dir_hash(),
            "3975381fcb31406e576f99d116e75004244eac3090e919be94f28b6c24610daa"
        );
        assert_eq!(
            dir_hash(&b.outputs["js"]),
            "330a06598048be83545ca6a0505183bd37f596db3c2ea5570c236d056eef23a6"
        );
    }

    #[test]
    fn files_txt_names_from_the_top() {
        assert_eq!(
            tiny().files_txt(),
            "54f5a5e98d768ad3ab5ee1837a8191fb6f1933852fdd0ffd6151b29dfc3d12bf  .tempermeta/source/dirhash\n\
             b02533ade3dcc7d23841a98808d704e2c48d6dea71c241da3c787c3971c16d1c  .tempermeta/source/git-head\n\
             73cb3858a687a8494ca3323053016282f3dad39d42cf62ca4e79dda2aac7d9ac  temper.out/js/index.js\n\
             345c4330c41e19c34270105d8211ade3bfb9977eee74d42d0f342b613998e9e8  workroot-snapshot/README.md\n\
             4d523dee6bc8c17a3e283570526d8d6ed3d1edda07c53e94c55e491bbf780337  workroot-snapshot/src/config.temper.md\n"
        );
    }

    #[test]
    fn bundle_json_is_sorted_and_indented() {
        assert_eq!(
            tiny().bundle_json(),
            r#"{
  "format": 1,
  "name": "tiny",
  "parts": {
    "temper.out/js": {
      "dirHash": "330a06598048be83545ca6a0505183bd37f596db3c2ea5570c236d056eef23a6"
    }
  },
  "version": "1.0.0"
}
"#
        );
    }

    #[test]
    fn no_git_head_outside_git() {
        let mut b = tiny();
        b.git_head = None;
        assert!(!b.files_txt().contains(SOURCE_GIT_HEAD));
    }

    #[test]
    fn sorts_by_utf8_bytes() {
        let f = files(&[("é", b""), ("a", b""), ("Z", b"")]);
        let lines = summary_lines(&f);
        let names: Vec<&str> = lines
            .lines()
            .map(|l| l.split_once("  ").unwrap().1)
            .collect();
        assert_eq!(names, ["Z", "a", "é"]);
    }

    /// Each entry's name and text, from a tarball.
    #[cfg(feature = "tarball")]
    fn entries(bytes: &[u8]) -> Vec<(String, String)> {
        let mut archive = tar::Archive::new(flate2::read::GzDecoder::new(bytes));
        let mut out = Vec::new();
        for entry in archive.entries().unwrap() {
            let mut entry = entry.unwrap();
            let h = entry.header();
            assert_eq!(
                (
                    h.mtime().unwrap(),
                    h.uid().unwrap(),
                    h.gid().unwrap(),
                    h.mode().unwrap()
                ),
                (0, 0, 0, 0o644)
            );
            let name = entry.path().unwrap().to_string_lossy().into_owned();
            let mut text = String::new();
            std::io::Read::read_to_string(&mut entry, &mut text).unwrap();
            out.push((name, text));
        }
        out
    }

    #[cfg(feature = "tarball")]
    #[test]
    fn tarball_is_reproducible_and_reads_back() {
        let a = tiny().tarball().unwrap();
        assert_eq!(a, tiny().tarball().unwrap());
        assert_eq!(&a[4..8], &[0, 0, 0, 0], "gzip's time");
        let entries = entries(&a);
        let names: Vec<&str> = entries.iter().map(|(n, _)| n.as_str()).collect();
        assert_eq!(
            names,
            [
                "tiny-1.0.0/.tempermeta/bundle.json",
                "tiny-1.0.0/.tempermeta/files.txt",
                "tiny-1.0.0/.tempermeta/source/dirhash",
                "tiny-1.0.0/.tempermeta/source/git-head",
                "tiny-1.0.0/temper.out/js/index.js",
                "tiny-1.0.0/workroot-snapshot/README.md",
                "tiny-1.0.0/workroot-snapshot/src/config.temper.md",
            ]
        );
        let text = |name: &str| &entries.iter().find(|(n, _)| n.ends_with(name)).unwrap().1;
        assert_eq!(
            text("source/dirhash"),
            "3975381fcb31406e576f99d116e75004244eac3090e919be94f28b6c24610daa\n"
        );
        assert_eq!(
            text("source/git-head"),
            "b1cd380a5e852efce4ea2748ec4de33279957142\n"
        );
    }

    #[cfg(feature = "tarball")]
    #[test]
    fn readmes_apart_from_the_snapshot() {
        let mut b = tiny();
        b.readmes = files(&[("README.md", b"en\n"), ("README.ja.md", b"ja\n")]);
        let dirhash = b.source_dir_hash();
        assert_eq!(dirhash, tiny().source_dir_hash());
        let names: Vec<String> = (entries(&b.tarball().unwrap()).into_iter())
            .map(|(n, _)| n)
            .filter(|n| n.contains("/readmes/"))
            .collect();
        assert_eq!(
            names,
            [
                "tiny-1.0.0/readmes/README.ja.md",
                "tiny-1.0.0/readmes/README.md"
            ]
        );
        assert!(b.files_txt().contains("  readmes/README.ja.md\n"));
        b.readmes = files(&[("docs/README.md", b"")]);
        assert!(b.tarball().is_err());
    }

    #[cfg(feature = "tarball")]
    #[test]
    fn long_names_survive() {
        let mut b = tiny();
        let long = format!("{}/x.js", "d".repeat(150));
        b.outputs
            .get_mut("js")
            .unwrap()
            .insert(long.clone(), b"y".to_vec());
        let bytes = b.tarball().unwrap();
        let found =
            (entries(&bytes).iter()).any(|(n, _)| *n == format!("tiny-1.0.0/temper.out/js/{long}"));
        assert!(found);
    }

    #[test]
    fn semantic_versions() {
        for good in [
            "0.0.0",
            "1.0.0",
            "0.0.0-unversioned",
            "1.2.3-rc.1+build.5",
            "10.20.30",
        ] {
            assert!(is_semver(good), "{good}");
        }
        for bad in [
            "1.0",
            "01.0.0",
            "1.0.0-01",
            "1.0.0-",
            "1.0.0+",
            "v1.0.0",
            "1.0.0-a..b",
        ] {
            assert!(!is_semver(bad), "{bad}");
        }
    }

    #[test]
    fn refuses_bad_names() {
        for bad in ["a\nb", "a\\b", "a/../b", "./a", "cafe\u{301}.md"] {
            let f = files(&[(bad, b"")]);
            assert!(check_names("source", &f).is_err(), "{bad:?}");
        }
        assert!(check_names("source", &files(&[("README.md", b""), ("readme.md", b"")])).is_err());
        assert!(check_names("source", &files(&[("café.md", b""), ("日本語.md", b"")])).is_ok());
    }
}
