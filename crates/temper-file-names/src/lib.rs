//! Which file names a Temper library, and the bundle it's published in
//! (temperlang/rfcs, `rfcs/719-library-bundles`), may hold.
//!
//! The point is to tell a developer early: a file name that no bundle
//! can hold is an error as soon as the compiler finds the library's
//! files, as a parse error is, whatever command is run (`build`, `test`,
//! `run`, the language server), not first when a bundle is made.
//! `temper bundle` and registries check every name in a bundle again.
//!
//! Why such names: a bundle is unpacked by `tar`, by Temper's tools, and
//! by registries, on Windows, macOS, and Linux, sometimes into a Git
//! checkout.  A name that's harmless on one can overwrite or run
//! something on another, or can't be created there, so a library holding
//! it can't be built there.
//!
//! There are two sets of rules:
//!
//! - **Safety**, for every name in a bundle, translations included: no
//!   empty, `.` or `..` component; no slash or backslash in one; no
//!   control characters; no invisible ones (Unicode's default-ignorable
//!   code points, which macOS's HFS+ drops and which hide what a name
//!   says); Unicode NFC, so a name has one spelling; and no component that
//!   any platform reads as `.git` or `.tempermeta` (`.GIT`, `.git.`,
//!   `.git::$INDEX_ALLOCATION`, `GIT~1`), since a `.git` directory unpacked
//!   into a checkout can plant hooks that Git runs (CVE-2014-9390).
//! - **Portability**, for a library's own files and its bundle's READMEs,
//!   so it builds anywhere: Windows' rules (no `< > : " | ? *`, no
//!   component ending in a dot or space, no device name like `CON` or
//!   `aux.txt`, nothing like a short name, `PROGRA~1`), and at most 255
//!   bytes a component.  A backend names its translation's files as its
//!   language does, so these are its choice there ([`Rules::Output`]).
//!
//! And no two names may differ only in case or Unicode spelling
//! ([`collisions`]), since macOS and Windows would make them one file.

use unicode_normalization::{UnicodeNormalization, is_nfc};

/// Which rules a name must meet.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Rules {
    /// A library's own files, and READMEs: safety and portability.
    Source,
    /// A backend's translation: safety only.
    Output,
}

/// The longest component, in UTF-8 bytes, that ext4, APFS, and NTFS all
/// allow.
pub const MAX_COMPONENT_BYTES: usize = 255;

/// Whether one component of a library's file path, a file's or a
/// directory's name, may be in a bundle: whether it meets
/// [`Rules::Source`].
pub fn is_file_path_component_safe_to_bundle(component: &str) -> bool {
    component_problem(component, Rules::Source).is_none()
}

/// Why `component` can't be in a bundle under `rules`, as a phrase to
/// follow its quoted name (`has a control character`); or none.
pub fn component_problem(component: &str, rules: Rules) -> Option<String> {
    if component.is_empty() || component == "." || component == ".." {
        return Some("isn't a plain name".into());
    }
    if component.contains(['/', '\\']) {
        return Some("has a slash or backslash".into());
    }
    if component.chars().any(char::is_control) {
        return Some("has a control character".into());
    }
    if let Some(c) = component.chars().find(|&c| is_default_ignorable(c)) {
        return Some(format!("has an invisible character, U+{:04X}", c as u32));
    }
    if !is_nfc(component) {
        let nfc: String = component.nfc().collect();
        return Some(format!("isn't in Unicode NFC, which spells it {nfc:?}"));
    }
    if let Some(reserved) = reads_as(component, &[".git", ".tempermeta"]) {
        return Some(format!("is read as {reserved} on some platforms"));
    }
    if rules == Rules::Output {
        return None;
    }
    if component.len() > MAX_COMPONENT_BYTES {
        return Some(format!("is longer than {MAX_COMPONENT_BYTES} bytes"));
    }
    if let Some(c) = component.chars().find(|c| "<>:\"|?*".contains(*c)) {
        return Some(format!("has {c:?}, which Windows doesn't allow"));
    }
    if component.ends_with(['.', ' ']) {
        return Some("ends with a dot or a space, which Windows drops".into());
    }
    let stem = component.split('.').next().unwrap_or_default();
    if is_device(stem.trim_end_matches(' ')) {
        return Some("is a Windows device name".into());
    }
    if is_short_name(stem) {
        return Some("looks like a Windows short name".into());
    }
    None
}

/// Why `path`, `/`-separated and relative, can't be in a bundle under
/// `rules`, naming the component; or none.
pub fn path_problem(path: &str, rules: Rules) -> Option<String> {
    (path.split('/')).find_map(|c| component_problem(c, rules).map(|why| format!("{c:?} {why}")))
}

/// A name as case-insensitive file systems compare it: its NFC, lower
/// case.
pub fn folded(name: &str) -> String {
    name.nfc().collect::<String>().to_lowercase()
}

/// Pairs of `paths` that macOS or Windows would make one: two files, or
/// two of the directories they're in, whose names differ only in case or
/// Unicode spelling.  The first of each pair came first in `paths`.
pub fn collisions<'a>(paths: impl IntoIterator<Item = &'a str>) -> Vec<(&'a str, &'a str)> {
    let mut seen: std::collections::HashMap<String, &'a str> = Default::default();
    let mut found = Vec::new();
    for path in paths {
        let ends = (path.match_indices('/').map(|(i, _)| i)).chain([path.len()]);
        for end in ends {
            let prefix = &path[..end];
            let earlier = *seen.entry(folded(prefix)).or_insert(prefix);
            if earlier != prefix {
                found.push((earlier, prefix));
                break;
            }
        }
    }
    found
}

/// Which of `names` a platform reads `component` as, if any: case
/// aside, without what NTFS drops (trailing dots and spaces, and an
/// alternate stream, `:…`), or as its NTFS short name (`GIT~1`).
fn reads_as(component: &str, names: &[&'static str]) -> Option<&'static str> {
    let before_stream = component.split(':').next().unwrap_or_default();
    let base = before_stream.trim_end_matches(['.', ' ']).to_lowercase();
    names.iter().copied().find(|name| {
        let short: String = name.trim_start_matches('.').chars().take(6).collect();
        base == *name || base == format!("{short}~1")
    })
}

/// Whether `stem`, a name before its first dot, is a Windows device,
/// whatever its case and extension.
fn is_device(stem: &str) -> bool {
    let upper = stem.to_uppercase();
    let numbered = |prefix: &str| {
        upper.strip_prefix(prefix).is_some_and(|n| {
            let mut chars = n.chars();
            matches!(
                (chars.next(), chars.next()),
                (Some('0'..='9' | '¹' | '²' | '³'), None)
            )
        })
    };
    matches!(
        upper.as_str(),
        "CON" | "PRN" | "AUX" | "NUL" | "CONIN$" | "CONOUT$"
    ) || numbered("COM")
        || numbered("LPT")
}

/// Whether `stem` looks like a Windows 8.3 short name, ending in `~` and
/// digits, which may already name another file.  Go's module paths
/// refuse these too.
fn is_short_name(stem: &str) -> bool {
    stem.rsplit_once('~')
        .is_some_and(|(_, n)| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
}

/// Unicode's `Default_Ignorable_Code_Point`s (DerivedCoreProperties.txt):
/// characters that render as nothing, including the joiners, direction
/// marks and overrides, and variation selectors.
fn is_default_ignorable(c: char) -> bool {
    matches!(
        c as u32,
        0xAD | 0x34F
            | 0x61C
            | 0x115F..=0x1160
            | 0x17B4..=0x17B5
            | 0x180B..=0x180F
            | 0x200B..=0x200F
            | 0x202A..=0x202E
            | 0x2060..=0x206F
            | 0x3164
            | 0xFE00..=0xFE0F
            | 0xFEFF
            | 0xFFA0
            | 0xFFF0..=0xFFF8
            | 0x1BCA0..=0x1BCA3
            | 0x1D173..=0x1D17A
            | 0xE0000..=0xE0FFF
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn refused(rules: Rules) -> impl Fn(&str) -> bool {
        move |c| component_problem(c, rules).is_some()
    }

    #[test]
    fn ordinary_names_in_any_script() {
        for ok in [
            "a.temper.md",
            "config.temper.md",
            "_connected.js",
            "README.ja.md",
            "café.temper.md",
            "数据.temper.md",
            "данные",
            "ملف",
            "Ünïcödé~x",
            "con-tents",
            "console.temper.md",
            "lpt",
            "com10",
            ".gitignore",
            ".temperignore",
            "git",
            "a~b",
        ] {
            assert!(is_file_path_component_safe_to_bundle(ok), "{ok}");
        }
    }

    #[test]
    fn unsafe_anywhere() {
        let refused = refused(Rules::Output);
        for bad in [
            "",
            ".",
            "..",
            "a\\b",
            "a\nb",
            "a\u{7F}",
            "a\u{85}b",
            "a\u{200B}b",
            ".g\u{200C}it",
            "a\u{202E}gpj.exe",
            "e\u{301}.temper.md",
            ".git",
            ".GIT",
            ".git.",
            ".git ",
            ".git::$INDEX_ALLOCATION",
            "git~1",
            "GIT~1",
            ".tempermeta",
            ".TemperMeta.",
            "TEMPER~1",
        ] {
            assert!(refused(bad), "{bad:?}");
        }
    }

    #[test]
    fn unportable_in_sources_only() {
        let long = "a".repeat(MAX_COMPONENT_BYTES + 1);
        for bad in [
            "a:b",
            "what?",
            "a*",
            "a<b>",
            "\"q\"",
            "a|b",
            "trailing.",
            "trailing ",
            "CON",
            "con.temper.md",
            "Aux.js",
            "nul",
            "com1",
            "LPT9.txt",
            "com¹",
            "conin$",
            "PROGRA~1",
            "foo~12.js",
            long.as_str(),
        ] {
            assert!(refused(Rules::Source)(bad), "{bad:?}");
            assert!(!refused(Rules::Output)(bad), "{bad:?}");
        }
        let longest = "é".repeat(MAX_COMPONENT_BYTES / 2);
        assert!(is_file_path_component_safe_to_bundle(&longest));
    }

    #[test]
    fn says_why() {
        assert_eq!(
            path_problem("src/aux.temper.md", Rules::Source).as_deref(),
            Some("\"aux.temper.md\" is a Windows device name")
        );
        assert_eq!(
            path_problem("x/.Git/hooks", Rules::Output).as_deref(),
            Some("\".Git\" is read as .git on some platforms")
        );
        assert_eq!(
            component_problem("e\u{301}", Rules::Output).as_deref(),
            Some("isn't in Unicode NFC, which spells it \"é\"")
        );
        assert_eq!(path_problem("src/ok/a.temper.md", Rules::Source), None);
    }

    #[test]
    fn collisions_by_case_and_spelling() {
        assert_eq!(
            collisions(["src/A.md", "src/b.md", "src/a.md"]),
            [("src/A.md", "src/a.md")]
        );
        assert_eq!(
            collisions(["Src/x.md", "src/y.md"]),
            [("Src", "src")],
            "directories too"
        );
        assert_eq!(
            collisions(["caf\u{e9}", "cafe\u{301}"]),
            [("caf\u{e9}", "cafe\u{301}")]
        );
        assert!(collisions(["a/b", "a/c", "b"]).is_empty());
    }
}
