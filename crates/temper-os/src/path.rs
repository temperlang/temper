//! Paths as tempest shows them, in diagnostics and messages alike: with
//! `/` between their parts on every platform, without Windows' verbatim
//! prefixes. No OS calls, and so no unsafe code.

#![forbid(unsafe_code)]

use std::path::Path;

/// A Windows path's drive letter in upper case: `c:/x` is `C:/x`.
pub fn upper_drive(path: &str) -> String {
    match path.as_bytes() {
        [d, b':', ..] if d.is_ascii_lowercase() => {
            format!("{}{}", d.to_ascii_uppercase() as char, &path[1..])
        }
        _ => path.to_string(),
    }
}

/// A path with `/` between its parts, on Windows too, where a verbatim
/// prefix (`\\?\C:\…`, as `fs::canonicalize` gives) is dropped
/// (`\\?\UNC\server\…` is `//server/…`), and a drive letter is upper
/// case (`c:\x` is `C:/x`), as editors' URIs may give it lower.
pub fn slashed(path: &str) -> String {
    if cfg!(windows) {
        let path = match (path.strip_prefix(r"\\?\UNC\"), path.strip_prefix(r"\\?\")) {
            (Some(unc), _) => format!(r"\\{unc}"),
            (None, Some(local)) => local.to_string(),
            (None, None) => path.to_string(),
        };
        upper_drive(&path.replace('\\', "/"))
    } else {
        path.to_string()
    }
}

/// A path as tempest shows it, in its messages and lists alike:
/// [`slashed`], as diagnostics name files.
pub fn slashed_path(path: &Path) -> String {
    slashed(&path.to_string_lossy())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn drives_upper_case() {
        assert_eq!(upper_drive("c:/x"), "C:/x");
        assert_eq!(upper_drive("C:/x"), "C:/x");
        assert_eq!(upper_drive("/c:/x"), "/c:/x");
        assert_eq!(upper_drive("ab"), "ab");
    }

    /// Windows' path forms, as `/`-joined paths the frontend keeps.
    #[test]
    #[cfg(windows)]
    fn windows_paths_slashed() {
        assert_eq!(
            slashed(r"C:\Users\Zoë\My Projects"),
            "C:/Users/Zoë/My Projects"
        );
        assert_eq!(slashed(r"c:\x\y"), "C:/x/y");
        assert_eq!(slashed(r"\\?\C:\x\y"), "C:/x/y");
        assert_eq!(slashed(r"\\?\UNC\server\share\x"), "//server/share/x");
        assert_eq!(slashed(r"\\server\share\x"), "//server/share/x");
        // A path joined from parts with either separator, as the CLI shows it.
        assert_eq!(slashed_path(&Path::new(r"c:\x").join("a/b")), "C:/x/a/b");
    }

    /// Elsewhere a path is as given, `\` and all, as it's a name's.
    #[test]
    #[cfg(not(windows))]
    fn other_paths_kept() {
        assert_eq!(slashed(r"/a/b\c"), r"/a/b\c");
        assert_eq!(slashed_path(Path::new("/a").join("b").as_path()), "/a/b");
    }
}
