//! A published Temper library's *bundle*, as temperlang/rfcs'
//! `rfcs/719-library-bundles` describes it: a tarball of the library's
//! translations and the sources they were built from, with `.tempermeta/`
//! saying what's in it.
//!
//! ```text
//! NAME-VERSION/
//!   .tempermeta/bundle.json       the format, name, version, the
//!                                 source's commit, and each part's digest
//!   .tempermeta/files.txt         each other file's SHA-256 and name, as
//!                                 sha256sum
//!   .tempermeta/tools.json        the compiler's version, and its
//!                                 executable's SHA-256 and the commit it
//!                                 was built from, if known
//!   .tempermeta/source/uncommitted
//!                                 the snapshot's files that aren't as
//!                                 that commit has them, if any
//!   legalese/                     license, notice, and copyright files
//!                                 given for the bundle, by their paths
//!                                 from the extras' root, as `LICENSE-MIT`
//!   readmes/                      READMEs given for the bundle, by their
//!                                 paths from the extras' root, as
//!                                 `README.ja.md` or `src/bar/README.md`
//!   workroot-snapshot/            the files the build read, by their
//!                                 paths under the work root
//!   temper.out/BACKEND/           each backend's translation
//! ```
//!
//! `NAME-VERSION` splits one way only: a name has no `.`, and a version
//! does.  Its version has no build identifiers (`+…`): as SemVer has
//! them, they say something about a build but don't tell versions
//! apart, so `1.0.0+a` and `1.0.0+b` are both `NAME-1.0.0`, one version
//! to a registry, and no file or release asset name holds a `+`.
//! `bundle.json`'s `version` is the config's, build identifiers and all.
//!
//! The snapshot is what the build read, as it read it, so what its scan
//! skips (`.temperignore`, `.gitignore`) isn't there, and no file is
//! singled out by its name.  READMEs aren't sources, and one about a whole
//! project may sit outside every library, so they're given explicitly
//! and kept apart, in `readmes/`, where a reader may choose among them,
//! as by a locale in their names.  They inform readers and aren't built
//! from, so they may come from anywhere, have a digest of their own, and
//! aren't checked against any commit.  So too *legalese*, license,
//! notice, and copyright files, which often sit at a repository's top,
//! outside every library, and apply to the whole of it, so a reader can
//! tell `LICENSE-MIT` from `docs/NOTICE` and say what they mean, as a
//! registry's license inference might.
//!
//! READMEs and legalese are named by their paths from the *extras'
//! root*: the deepest directory holding the work root and every one of
//! them, `bundle.json`'s `extras.parentsOfWorkRoot` parents of the work
//! root.  So where each was, relative to the snapshot, is the work
//! root's `..` that many times, then its path: nothing in a bundle
//! names a machine's directories, or depends on where it was made from.  Every digest
//! is in-toto's `dirHash` ([`dir_hash`]), which depends only on files'
//! names and contents, not on how the tarball is encoded or compressed.
//! The tarball itself is reproducible ([`Bundle::tarball`]): the same
//! files give the same bytes.

use std::collections::BTreeMap;
use std::fmt::Write as _;

use serde_json::{Map, Value, json};
use sha2::{Digest, Sha256};
use temper_file_names::{Rules, collisions, path_problem};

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
/// The directory holding license, notice, and copyright files.
pub const LEGALESE: &str = "legalese";
/// `.tempermeta/tools.json`: the compiler that built the bundle.
pub const TOOLS_JSON: &str = ".tempermeta/tools.json";

/// `.tempermeta/source/uncommitted`: the snapshot's files that differ
/// from the commit, one name a line.
pub const SOURCE_UNCOMMITTED: &str = ".tempermeta/source/uncommitted";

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

/// Why a bundle couldn't be made, as data, so a caller can report it as
/// it reports anything: [`Problem::template`] names it, as a log record's
/// template; [`Problem::values`] are what its text is made from; and its
/// [`Display`](std::fmt::Display) is that text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Problem {
    /// A name `part` can't hold, and why, as [`path_problem`] says.
    BadName {
        part: String,
        name: String,
        why: String,
    },
    /// Two of `part`'s names that macOS or Windows would make one.
    NamesCollide {
        part: String,
        first: String,
        second: String,
    },
    /// The tarball couldn't be put together: what the archiver said.
    Unarchivable(String),
}

impl Problem {
    /// Its log record's template.
    pub fn template(&self) -> &'static str {
        match self {
            Problem::BadName { .. } => "BundleNameBad",
            Problem::NamesCollide { .. } => "BundleNamesCollide",
            Problem::Unarchivable(_) => "BundleUnarchivable",
        }
    }

    /// What its text is made from, in order.
    pub fn values(&self) -> Vec<&str> {
        match self {
            Problem::BadName { part, name, why } => vec![part, name, why],
            Problem::NamesCollide {
                part,
                first,
                second,
            } => vec![part, first, second],
            Problem::Unarchivable(why) => vec![why],
        }
    }
}

impl std::fmt::Display for Problem {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Problem::BadName { part, name, why } => write!(f, "{part}: {name:?}: {why}"),
            Problem::NamesCollide {
                part,
                first,
                second,
            } => write!(
                f,
                "{part}: {first:?} and {second:?} differ only in case or Unicode spelling"
            ),
            Problem::Unarchivable(why) => write!(f, "writing the bundle: {why}"),
        }
    }
}

impl std::error::Error for Problem {}

/// Every way a part's names aren't ones a bundle may hold
/// ([`temper_file_names`]): a translation's, `temper.out/BACKEND`, by its
/// safety rules, which its backend names its files within; any other's,
/// the snapshot's, the READMEs', and legalese's, by its portability
/// rules too, which the compiler held the library's files to as it found
/// them.  And no two names may differ only in case or Unicode spelling.
pub fn check_names(part: &str, files: &Files) -> Vec<Problem> {
    let rules = match part.starts_with("temper.out/") {
        true => Rules::Output,
        false => Rules::Source,
    };
    let bad = (files.keys()).filter_map(|name| {
        path_problem(name, rules).map(|why| Problem::BadName {
            part: part.into(),
            name: name.clone(),
            why,
        })
    });
    let collide =
        (collisions(files.keys().map(String::as_str)).into_iter()).map(|(first, second)| {
            Problem::NamesCollide {
                part: part.into(),
                first: first.into(),
                second: second.into(),
            }
        });
    bad.chain(collide).collect()
}

/// The compiler that built a bundle, as `tools.json`'s `temper`.
#[derive(Clone, Debug)]
pub struct Compiler {
    /// Its version, as `temper --version` gives it, without the commit.
    pub version: String,
    /// The commit it was built from, SHA-1 or SHA-256 in lower-case hex,
    /// if its build knew: informative, since a build from that commit
    /// may have had other changes too.
    pub commit: Option<String>,
    /// Its executable's SHA-256, in lower-case hex, where it has one to
    /// read: what identifies it, as one of an attested release's
    /// binaries, or else as a build nobody else can vouch for.
    pub sha256: Option<String>,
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
    /// The snapshot's files, by name, whose bytes aren't the commit's:
    /// changed or untracked since, or outside the repository; with no
    /// commit, nothing is listed. A bundle that lists any doesn't match
    /// its commit, so it can't be rebuilt from it, and isn't published.
    pub uncommitted: Vec<String>,
    /// READMEs, by their paths from the extras' root.
    pub readmes: Files,
    /// License, notice, and copyright files, by their paths from the
    /// extras' root.
    pub legalese: Files,
    /// How many parents of the work root the extras' root is: the
    /// deepest directory holding the work root and every README and
    /// legalese file, so where each was is the work root's `..` that many
    /// times, then its path.
    pub extras_parents: usize,
    /// The compiler that built it.
    pub compiler: Compiler,
    /// Each backend's translation, by the backend's name.
    pub outputs: BTreeMap<String, Files>,
}

impl Bundle {
    /// The version without build identifiers, which names the bundle.
    pub fn version_named(&self) -> &str {
        self.version.split('+').next().unwrap_or_default()
    }

    /// The top directory, and the bundle's file name without `.tar.gz`:
    /// the name and [`Bundle::version_named`].
    pub fn top(&self) -> String {
        format!("{}-{}", self.name, self.version_named())
    }

    /// Every part, by its directory: the snapshot, the READMEs and
    /// legalese if any, and each `temper.out/BACKEND`.  Each has a digest of its own in
    /// `bundle.json`, and every file outside `.tempermeta` is in one.
    pub fn parts(&self) -> Vec<(String, &Files)> {
        let mut parts = vec![(SNAPSHOT.to_string(), &self.snapshot)];
        if !self.readmes.is_empty() {
            parts.push((READMES.to_string(), &self.readmes));
        }
        if !self.legalese.is_empty() {
            parts.push((LEGALESE.to_string(), &self.legalese));
        }
        let outputs =
            (self.outputs.iter()).map(|(backend, files)| (format!("temper.out/{backend}"), files));
        parts.extend(outputs);
        parts
    }

    /// The snapshot's digest, `workroot-snapshot`'s in `bundle.json`.
    pub fn source_dir_hash(&self) -> String {
        dir_hash(&self.snapshot)
    }

    /// Every file but `bundle.json` and `files.txt`, named from the top
    /// directory.
    fn contents(&self) -> Files {
        let mut all = Files::new();
        for (dir, files) in self.parts() {
            for (name, bytes) in files {
                all.insert(format!("{dir}/{name}"), bytes.clone());
            }
        }
        if !self.uncommitted.is_empty() {
            let mut names = self.uncommitted.clone();
            names.sort();
            names.dedup();
            let text: String = names.iter().map(|n| format!("{n}\n")).collect();
            all.insert(SOURCE_UNCOMMITTED.into(), text.into_bytes());
        }
        all.insert(TOOLS_JSON.into(), self.tools_json().into_bytes());
        all
    }

    /// `.tempermeta/tools.json`, formatted as `bundle.json`: the
    /// compiler, as `temper`, with its `version`, and its `commit` and
    /// `sha256` where known.
    pub fn tools_json(&self) -> String {
        let Compiler {
            version,
            commit,
            sha256,
        } = &self.compiler;
        let mut temper = Map::new();
        if let Some(commit) = commit {
            temper.insert("commit".into(), commit.clone().into());
        }
        if let Some(sha256) = sha256 {
            temper.insert("sha256".into(), sha256.clone().into());
        }
        temper.insert("version".into(), version.clone().into());
        let mut top = Map::new();
        top.insert("temper".into(), Value::Object(temper));
        pretty(top)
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
        if !self.readmes.is_empty() || !self.legalese.is_empty() {
            let extras = json!({ "parentsOfWorkRoot": self.extras_parents });
            top.insert("extras".into(), extras);
        }
        top.insert("format".into(), FORMAT.into());
        top.insert("name".into(), self.name.clone().into());
        top.insert("parts".into(), Value::Object(parts));
        // The commit, as in-toto names a digest, where there is one.
        if let Some(head) = &self.git_head {
            top.insert("source".into(), json!({ "gitCommit": head }));
        }
        top.insert("version".into(), self.version.clone().into());
        pretty(top)
    }

    /// The `.tar.gz`, reproducibly: entries sorted by name, each with mode
    /// 644, time 0, and no owners; gzip's header has no time or name.  Or
    /// every problem with its names, or, should archiving fail, why.
    #[cfg(feature = "tarball")]
    pub fn tarball(&self) -> Result<Vec<u8>, Vec<Problem>> {
        let problems: Vec<Problem> = (self.parts().into_iter())
            .flat_map(|(part, files)| check_names(&part, files))
            .collect();
        if !problems.is_empty() {
            return Err(problems);
        }
        let mut all = self.contents();
        all.insert(FILES_TXT.to_string(), self.files_txt().into_bytes());
        all.insert(BUNDLE_JSON.to_string(), self.bundle_json().into_bytes());
        let top = self.top();
        let io = |e: std::io::Error| vec![Problem::Unarchivable(e.to_string())];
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

/// JSON with two-space indents and a final newline, its keys inserted in
/// order, so sorted whether or not some crate turns on serde_json's
/// `preserve_order`.
fn pretty(top: Map<String, Value>) -> String {
    let mut text = serde_json::to_string_pretty(&Value::Object(top))
        .unwrap_or_else(|_| unreachable!("strings, numbers, and booleans always serialize"));
    text.push('\n');
    text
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
            uncommitted: Vec::new(),
            readmes: Files::new(),
            legalese: Files::new(),
            extras_parents: 0,
            compiler: Compiler {
                version: "9.8.7-test".into(),
                commit: Some("49701d18c1b2a1f9d6e3c0a7b8e5f4d3c2b1a090".into()),
                sha256: Some(sha256_hex(b"temper")),
            },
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
            "7531d6d74bf3ebd751309659e1ad725d2f9950bdf8329a0f84261907f94ceeb4  .tempermeta/tools.json\n\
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
    },
    "workroot-snapshot": {
      "dirHash": "3975381fcb31406e576f99d116e75004244eac3090e919be94f28b6c24610daa"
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
    fn readmes_have_their_own_digest() {
        let mut b = tiny();
        let before = b.bundle_json();
        b.readmes = files(&[("README.md", b"# Tiny\n")]);
        let json: Value = serde_json::from_str(&b.bundle_json()).unwrap();
        assert_eq!(
            json["parts"]["readmes"]["dirHash"],
            dir_hash(&b.readmes).as_str()
        );
        assert_eq!(
            json["parts"]["temper.out/js"],
            serde_json::from_str::<Value>(&before).unwrap()["parts"]["temper.out/js"],
            "a README changes no other part"
        );
        assert_eq!(b.source_dir_hash(), tiny().source_dir_hash());
    }

    #[test]
    fn tools_json_names_the_compiler() {
        let mut b = tiny();
        assert_eq!(
            b.tools_json(),
            r#"{
  "temper": {
    "commit": "49701d18c1b2a1f9d6e3c0a7b8e5f4d3c2b1a090",
    "sha256": "ca98e82217aeefd8bc2bf062085f8b9aeac6c6ccec07173cf710eadf26d83786",
    "version": "9.8.7-test"
  }
}
"#
        );
        b.compiler.commit = None;
        b.compiler.sha256 = None;
        assert_eq!(
            b.tools_json(),
            "{\n  \"temper\": {\n    \"version\": \"9.8.7-test\"\n  }\n}\n",
            "only what's known"
        );
    }

    /// Build identifiers are the config's, in `bundle.json`, but don't
    /// name the bundle.
    #[test]
    fn build_identifiers_inform_but_dont_name() {
        let mut b = tiny();
        b.version = "1.0.0-rc.1+b.5".into();
        assert_eq!(b.top(), "tiny-1.0.0-rc.1");
        assert!(b.bundle_json().contains(r#""version": "1.0.0-rc.1+b.5""#));
        #[cfg(feature = "tarball")]
        assert!(
            entries(&b.tarball().unwrap())
                .iter()
                .all(|(n, _)| n.starts_with("tiny-1.0.0-rc.1/"))
        );
    }

    #[test]
    fn uncommitted_files_listed_when_any() {
        let mut b = tiny();
        assert!(!b.files_txt().contains(SOURCE_UNCOMMITTED));
        b.uncommitted = vec!["src/config.temper.md".into(), "README.md".into()];
        assert_eq!(
            b.contents()[SOURCE_UNCOMMITTED],
            b"README.md\nsrc/config.temper.md\n"
        );
        assert!(b.files_txt().contains(SOURCE_UNCOMMITTED));
    }

    #[test]
    fn no_git_head_outside_git() {
        let mut b = tiny();
        b.git_head = None;
        assert!(!b.bundle_json().contains("source"));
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
                "tiny-1.0.0/.tempermeta/tools.json",
                "tiny-1.0.0/temper.out/js/index.js",
                "tiny-1.0.0/workroot-snapshot/README.md",
                "tiny-1.0.0/workroot-snapshot/src/config.temper.md",
            ]
        );
        let text = |name: &str| &entries.iter().find(|(n, _)| n.ends_with(name)).unwrap().1;
        assert_eq!(text("bundle.json"), &tiny().bundle_json());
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
    }

    /// Legalese keeps the paths it was given by, directories and all, and
    /// has a digest of its own.
    #[cfg(feature = "tarball")]
    #[test]
    fn legalese_by_its_paths() {
        let mut b = tiny();
        b.legalese = files(&[("LICENSE-MIT", b"mit\n"), ("docs/NOTICE", b"n\n")]);
        b.extras_parents = 1;
        assert_eq!(b.source_dir_hash(), tiny().source_dir_hash());
        let json: Value = serde_json::from_str(&b.bundle_json()).unwrap();
        assert_eq!(json["extras"]["parentsOfWorkRoot"], 1);
        assert!(!tiny().bundle_json().contains("extras"), "none, so no root");
        assert_eq!(
            json["parts"]["legalese"]["dirHash"],
            dir_hash(&b.legalese).as_str()
        );
        let names: Vec<String> = (entries(&b.tarball().unwrap()).into_iter())
            .map(|(n, _)| n)
            .filter(|n| n.contains("/legalese/"))
            .collect();
        assert_eq!(
            names,
            [
                "tiny-1.0.0/legalese/LICENSE-MIT",
                "tiny-1.0.0/legalese/docs/NOTICE"
            ]
        );
        b.legalese = files(&[("aux/LICENSE", b"")]);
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
            assert!(!check_names("source", &f).is_empty(), "{bad:?}");
        }
        let pair = files(&[("README.md", b""), ("readme.md", b"")]);
        assert_eq!(
            check_names("source", &pair),
            [Problem::NamesCollide {
                part: "source".into(),
                first: "README.md".into(),
                second: "readme.md".into(),
            }]
        );
        assert!(check_names("source", &files(&[("café.md", b""), ("日本語.md", b"")])).is_empty());
        // Every one, not just the first.
        let two = files(&[("aux.md", b""), ("nul.md", b"")]);
        let problems = check_names("source", &two);
        assert_eq!(problems.len(), 2, "{problems:?}");
        assert_eq!(problems[0].template(), "BundleNameBad");
        assert_eq!(problems[0].values()[..2], ["source", "aux.md"]);
    }

    #[test]
    fn translations_named_as_their_backends_choose() {
        let aux = files(&[("aux.js", b"")]);
        assert!(!check_names("workroot-snapshot", &aux).is_empty());
        assert!(!check_names("readmes", &aux).is_empty());
        assert!(check_names("temper.out/js", &aux).is_empty());
        for unsafe_anywhere in [
            ".git/hooks/post-checkout",
            "GIT~1/config",
            "a/.tempermeta/x",
        ] {
            let f = files(&[(unsafe_anywhere, b"")]);
            assert!(
                !check_names("temper.out/js", &f).is_empty(),
                "{unsafe_anywhere}"
            );
        }
    }
}
