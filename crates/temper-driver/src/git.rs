//! What `temper bundle` asks of Git, and nothing else: Temper doesn't
//! need version control, and a project may use Git, something Git-compatible
//! such as jj, or something else entirely. A bundle uses Git for two
//! things only, and is made the same without it:
//!
//! - the commit checked out, which `bundle.json` names as the bundle's
//!   `source.gitCommit`; and
//! - which of the files the build read aren't as that commit has them,
//!   so a workflow that left edits behind finds out, and so the bundle
//!   says it can't be rebuilt from its commit.
//!
//! No file's text is read through Git: what's compared is the bytes the
//! build read, hashed as Git names a file's content ([`blob_id`]), with
//! the ids a commit's tree lists. [`GitTool`] is the whole of what's
//! asked, so a test can give [`NoGit`], as where Git isn't installed or
//! the library isn't in a repository.

use std::process::Command;

/// What a bundle asks of Git; each answer is none where Git can't say,
/// as where it isn't installed or `dir` isn't in a repository.
pub trait GitTool {
    /// The commit checked out in the repository holding `dir`, in full.
    fn head(&self, dir: &str) -> Option<String>;
    /// The top directory of the work tree holding `dir`.
    fn toplevel(&self, dir: &str) -> Option<String>;
    /// How `repo` names objects: `sha1` or `sha256`.
    fn object_format(&self, repo: &str) -> Option<String>;
    /// Every file and submodule in `commit`'s tree, as `ls-tree -r`
    /// lists them.
    fn tree(&self, repo: &str, commit: &str) -> Option<Vec<TreeEntry>>;
}

/// A file, or a submodule, in a commit's tree.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TreeEntry {
    /// `blob` for a file or symbolic link, `commit` for a submodule.
    pub kind: String,
    /// The blob's id, or the submodule's commit.
    pub id: String,
    /// Its path in the repository, `/`-separated.
    pub path: String,
}

/// Git, as installed, by running `git`.
pub struct Git;

/// No Git: every answer none, as where Git isn't installed.
pub struct NoGit;

impl GitTool for NoGit {
    fn head(&self, _: &str) -> Option<String> {
        None
    }
    fn toplevel(&self, _: &str) -> Option<String> {
        None
    }
    fn object_format(&self, _: &str) -> Option<String> {
        None
    }
    fn tree(&self, _: &str, _: &str) -> Option<Vec<TreeEntry>> {
        None
    }
}

impl GitTool for Git {
    fn head(&self, dir: &str) -> Option<String> {
        text(git(dir, &["rev-parse", "HEAD"])?)
    }

    fn toplevel(&self, dir: &str) -> Option<String> {
        text(git(dir, &["rev-parse", "--show-toplevel"])?)
    }

    fn object_format(&self, repo: &str) -> Option<String> {
        text(git(repo, &["rev-parse", "--show-object-format"])?)
    }

    fn tree(&self, repo: &str, commit: &str) -> Option<Vec<TreeEntry>> {
        let listing = git(repo, &["ls-tree", "-r", "-z", "--full-tree", commit])?;
        // `MODE TYPE ID\tPATH`, each ended by a NUL.
        let mut entries = Vec::new();
        for record in listing.split(|&b| b == 0).filter(|r| !r.is_empty()) {
            let record = std::str::from_utf8(record).ok()?;
            let (info, path) = record.split_once('\t')?;
            let mut fields = info.split(' ');
            let (_mode, kind, id) = (fields.next()?, fields.next()?, fields.next()?);
            entries.push(TreeEntry {
                kind: kind.to_string(),
                id: id.to_string(),
                path: path.to_string(),
            });
        }
        Some(entries)
    }
}

/// Git's output where it succeeds; none where it fails or can't be run.
fn git(dir: &str, args: &[&str]) -> Option<Vec<u8>> {
    let output = Command::new("git")
        .arg("-C")
        .arg(dir)
        .args(args)
        .output()
        .ok()?;
    output.status.success().then_some(output.stdout)
}

/// Output as one line of text, trimmed.
fn text(bytes: Vec<u8>) -> Option<String> {
    let text = String::from_utf8(bytes).ok()?;
    Some(text.trim().to_string())
}

/// The id Git gives a file with these bytes, in lower-case hex, in an
/// object format, `sha1` or `sha256`: the digest of `blob`, the size in
/// decimal, a NUL, and the bytes. None for a format it doesn't know.
pub fn blob_id(format: &str, bytes: &[u8]) -> Option<String> {
    let mut object = format!("blob {}\0", bytes.len()).into_bytes();
    object.extend_from_slice(bytes);
    match format {
        "sha1" => {
            use sha1::{Digest, Sha1};
            Some(hex(&Sha1::digest(&object)))
        }
        "sha256" => Some(temper_bundle::sha256_hex(&object)),
        _ => None,
    }
}

fn hex(bytes: &[u8]) -> String {
    use std::fmt::Write;
    let mut out = String::with_capacity(bytes.len() * 2);
    for b in bytes {
        let _ = write!(out, "{b:02x}");
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blob_ids_are_gits() {
        // `printf 'hello\n' | git hash-object --stdin`, and with
        // `--object-format=sha256` in a SHA-256 repository.
        assert_eq!(
            blob_id("sha1", b"hello\n").unwrap(),
            "ce013625030ba8dba906f756967f9e9ca394464a"
        );
        assert_eq!(
            blob_id("sha256", b"hello\n").unwrap(),
            "2cf8d83d9ee29543b34a87727421fdecb7e3f3a183d337639025de576db9ebb4"
        );
        assert_eq!(
            blob_id("sha1", b"").unwrap(),
            "e69de29bb2d1d6434b8b29ae775ad8c2e48c5391"
        );
        assert_eq!(blob_id("md5", b""), None);
    }

    #[test]
    fn no_git_says_nothing() {
        assert_eq!(NoGit.head("."), None);
        assert_eq!(NoGit.toplevel("."), None);
        assert_eq!(NoGit.tree(".", "HEAD"), None);
    }
}
