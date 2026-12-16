//! A published Temper library's *bundle*, as temperlang/rfcs'
//! `rfcs/719-library-bundles` describes it: a tarball of the library's
//! source and its translations, with `.tempermeta/` saying what's in it.
//!
//! ```text
//! NAME-VERSION/
//!   .tempermeta/bundle.json   the format, name, version, source commit,
//!                             and each part's digest
//!   .tempermeta/files.txt     each file's SHA-256 and name, as sha256sum
//!   source/                   the library's committed files
//!   temper.out/BACKEND/       each backend's translation
//! ```
//!
//! A *part* is `source` or one `temper.out/BACKEND`.  Its digest is
//! in-toto's `dirHash` ([`dir_hash`]), which depends only on its files'
//! names and contents, not on how the tarball is encoded or compressed.
//! The tarball itself is reproducible ([`Bundle::tarball`]): the same
//! files give the same bytes.
//!
//! publish-action's `bundle.py` is an independent implementation, whose
//! digests this crate's tests check against.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::io::Write as _;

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

/// A file: its bytes, and whether it's executable.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct File {
    pub bytes: Vec<u8>,
    pub executable: bool,
}

impl File {
    pub fn new(bytes: Vec<u8>) -> File {
        File {
            bytes,
            executable: false,
        }
    }
}

/// Files by their names, `/`-separated, relative to their part.  Sorted by
/// the names' UTF-8 bytes, as Go sorts strings, since that's how `String`
/// orders.
pub type Files = BTreeMap<String, File>;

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
    for (name, file) in files {
        let _ = writeln!(out, "{}  {name}", sha256_hex(&file.bytes));
    }
    out
}

/// in-toto's `dirHash`: Go's dirhash `h1` without its `h1:` prefix, in
/// lower-case hex.  That's the SHA-256 of [`summary_lines`], with names
/// relative to the part's directory.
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
/// carry, so a name with a combining mark right after a letter is refused,
/// which catches the decomposed forms file systems produce, as macOS's
/// `cafe\u{301}`.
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
    /// The source's Git commit, SHA-1 or SHA-256, in lower-case hex.
    pub commit: String,
    /// The commit's time, in seconds since the Unix epoch, which every
    /// entry in the tarball carries.
    pub time: u64,
    /// The library's committed files.
    pub source: Files,
    /// Each backend's translation, by the backend's name.
    pub outputs: BTreeMap<String, Files>,
}

impl Bundle {
    /// The top directory, and the bundle's file name without `.tar.gz`.
    pub fn top(&self) -> String {
        format!("{}-{}", self.name, self.version)
    }

    /// The parts, by name: `source`, then each `temper.out/BACKEND`.
    pub fn parts(&self) -> Vec<(String, &Files)> {
        let mut parts = vec![("source".to_string(), &self.source)];
        for (backend, files) in &self.outputs {
            parts.push((format!("temper.out/{backend}"), files));
        }
        parts
    }

    /// Every file but the two in `.tempermeta`, named from the top
    /// directory.
    fn contents(&self) -> Files {
        let mut all = Files::new();
        for (part, files) in self.parts() {
            for (name, file) in files {
                all.insert(format!("{part}/{name}"), file.clone());
            }
        }
        all
    }

    /// `.tempermeta/files.txt`.
    pub fn files_txt(&self) -> String {
        summary_lines(&self.contents())
    }

    /// `.tempermeta/bundle.json`, with its keys sorted and two-space
    /// indents, as `bundle.py` writes it.
    pub fn bundle_json(&self) -> String {
        let mut parts = String::new();
        for (i, (part, files)) in self.parts().iter().enumerate() {
            let comma = if i + 1 < self.outputs.len() + 1 {
                ","
            } else {
                ""
            };
            let _ = write!(
                parts,
                "    {}: {{\n      \"dirHash\": \"{}\"\n    }}{comma}\n",
                json_string(part),
                dir_hash(files),
            );
        }
        format!(
            "{{\n  \"format\": {FORMAT},\n  \"name\": {},\n  \"parts\": {{\n{parts}  }},\n  \"source\": {{\n    \"gitCommit\": {}\n  }},\n  \"version\": {}\n}}\n",
            json_string(&self.name),
            json_string(&self.commit),
            json_string(&self.version),
        )
    }

    /// The `.tar.gz`, reproducibly: entries sorted by name, each with the
    /// commit's time, mode 644 or 755, and no owners; gzip's header has no
    /// time or name.
    pub fn tarball(&self) -> Result<Vec<u8>, Problem> {
        for (part, files) in self.parts() {
            check_names(&part, files)?;
        }
        let mut all = self.contents();
        all.insert(
            FILES_TXT.to_string(),
            File::new(self.files_txt().into_bytes()),
        );
        all.insert(
            BUNDLE_JSON.to_string(),
            File::new(self.bundle_json().into_bytes()),
        );
        let top = self.top();
        let io = |e: std::io::Error| Problem(format!("writing the bundle: {e}"));
        let mut tar = tar::Builder::new(Vec::new());
        tar.mode(tar::HeaderMode::Deterministic);
        for (name, file) in &all {
            let mut header = tar::Header::new_gnu();
            header.set_size(file.bytes.len() as u64);
            header.set_mode(if file.executable { 0o755 } else { 0o644 });
            header.set_mtime(self.time);
            header.set_uid(0);
            header.set_gid(0);
            header.set_entry_type(tar::EntryType::Regular);
            tar.append_data(&mut header, format!("{top}/{name}"), file.bytes.as_slice())
                .map_err(io)?;
        }
        let raw = tar.into_inner().map_err(io)?;
        let mut gz = flate2::GzBuilder::new()
            .mtime(0)
            .write(Vec::new(), flate2::Compression::best());
        gz.write_all(&raw).map_err(io)?;
        gz.finish().map_err(io)
    }
}

/// A JSON string, escaping what JSON requires.
fn json_string(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => {
                let _ = write!(out, "\\u{:04x}", c as u32);
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn files(entries: &[(&str, &[u8])]) -> Files {
        entries
            .iter()
            .map(|(n, b)| (n.to_string(), File::new(b.to_vec())))
            .collect()
    }

    /// The tiny bundle whose digests publish-action's `bundle.py` computed,
    /// as Vale's publishing tests use them.
    fn tiny() -> Bundle {
        Bundle {
            name: "tiny".into(),
            version: "1.0.0".into(),
            commit: "b1cd380a5e852efce4ea2748ec4de33279957142".into(),
            time: 1767323045,
            source: files(&[
                ("README.md", b"# Tiny\n\nSays hello.\n"),
                ("src/config.temper.md", b"cfg\n"),
            ]),
            outputs: [("js".to_string(), files(&[("index.js", b"x\n")]))].into(),
        }
    }

    #[test]
    fn digests_match_bundle_py() {
        let b = tiny();
        assert_eq!(
            dir_hash(&b.source),
            "3975381fcb31406e576f99d116e75004244eac3090e919be94f28b6c24610daa"
        );
        assert_eq!(
            dir_hash(&b.outputs["js"]),
            "330a06598048be83545ca6a0505183bd37f596db3c2ea5570c236d056eef23a6"
        );
        assert_eq!(
            b.files_txt(),
            "345c4330c41e19c34270105d8211ade3bfb9977eee74d42d0f342b613998e9e8  source/README.md\n\
             4d523dee6bc8c17a3e283570526d8d6ed3d1edda07c53e94c55e491bbf780337  source/src/config.temper.md\n\
             73cb3858a687a8494ca3323053016282f3dad39d42cf62ca4e79dda2aac7d9ac  temper.out/js/index.js\n"
        );
    }

    #[test]
    fn bundle_json_is_as_bundle_py_writes_it() {
        assert_eq!(
            tiny().bundle_json(),
            r#"{
  "format": 1,
  "name": "tiny",
  "parts": {
    "source": {
      "dirHash": "3975381fcb31406e576f99d116e75004244eac3090e919be94f28b6c24610daa"
    },
    "temper.out/js": {
      "dirHash": "330a06598048be83545ca6a0505183bd37f596db3c2ea5570c236d056eef23a6"
    }
  },
  "source": {
    "gitCommit": "b1cd380a5e852efce4ea2748ec4de33279957142"
  },
  "version": "1.0.0"
}
"#
        );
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

    #[test]
    fn tarball_is_reproducible_and_reads_back() {
        let a = tiny().tarball().unwrap();
        assert_eq!(a, tiny().tarball().unwrap());
        assert_eq!(&a[4..8], &[0, 0, 0, 0], "gzip's time");
        let mut archive = tar::Archive::new(flate2::read::GzDecoder::new(a.as_slice()));
        let mut names = Vec::new();
        for entry in archive.entries().unwrap() {
            let entry = entry.unwrap();
            let h = entry.header();
            assert_eq!(
                (h.mtime().unwrap(), h.uid().unwrap(), h.gid().unwrap()),
                (1767323045, 0, 0)
            );
            names.push(entry.path().unwrap().to_string_lossy().into_owned());
        }
        assert_eq!(
            names,
            [
                "tiny-1.0.0/.tempermeta/bundle.json",
                "tiny-1.0.0/.tempermeta/files.txt",
                "tiny-1.0.0/source/README.md",
                "tiny-1.0.0/source/src/config.temper.md",
                "tiny-1.0.0/temper.out/js/index.js",
            ]
        );
    }

    #[test]
    fn long_names_survive() {
        let mut b = tiny();
        let long = format!("{}/x.js", "d".repeat(150));
        b.outputs
            .get_mut("js")
            .unwrap()
            .insert(long.clone(), File::new(b"y".to_vec()));
        let bytes = b.tarball().unwrap();
        let mut archive = tar::Archive::new(flate2::read::GzDecoder::new(bytes.as_slice()));
        let found = archive.entries().unwrap().any(|e| {
            e.unwrap().path().unwrap().to_string_lossy()
                == format!("tiny-1.0.0/temper.out/js/{long}")
        });
        assert!(found);
    }

    #[test]
    fn semantic_versions() {
        for good in [
            "1.0.0",
            "0.0.0-dev.g0123456789ab",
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
