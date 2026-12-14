//! Paths as tempest shows them, in diagnostics and messages alike: with
//! `/` between their parts on every platform, without Windows' verbatim
//! prefix where a plain path says the same. No OS calls, and so no
//! unsafe code.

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

/// A path with `/` between its parts, on Windows too, as
/// [`windows_slashed`] gives it; elsewhere as given, `\` and all, as
/// it's a name's.
pub fn slashed(path: &str) -> String {
    match cfg!(windows) {
        true => windows_slashed(path),
        false => path.to_string(),
    }
}

/// A Windows path with `/` between its parts, where a verbatim prefix
/// before a drive (`\\?\C:\…`, as `fs::canonicalize` gives) or a share
/// (`\\?\UNC\server\…` is `//server/…`) is dropped, but kept before
/// anything else (`\\?\Volume{…}\…` is `//?/Volume{…}/…`), which only
/// it names; and a drive letter is upper case (`c:\x` is `C:/x`), as
/// editors' URIs may give it lower.
fn windows_slashed(path: &str) -> String {
    let drive = |rest: &str| matches!(rest.as_bytes(), [d, b':', ..] if d.is_ascii_alphabetic());
    let path = match (path.strip_prefix(r"\\?\UNC\"), path.strip_prefix(r"\\?\")) {
        (Some(unc), _) => format!(r"\\{unc}"),
        (None, Some(local)) if drive(local) => local.to_string(),
        _ => path.to_string(),
    };
    upper_drive(&path.replace('\\', "/"))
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

    /// Windows' path forms, as `/`-joined paths the frontend keeps: a
    /// verbatim prefix dropped only where a drive or share follows, as
    /// one of a volume's GUID (`\\?\Volume{…}\`) or a device's names no
    /// path without it.
    #[test]
    fn windows_paths_slashed() {
        let cases = [
            (r"C:\Users\Zoë\My Projects", "C:/Users/Zoë/My Projects"),
            (r"c:\x\y", "C:/x/y"),
            (r"\\?\C:\x\y", "C:/x/y"),
            (r"\\?\c:\x", "C:/x"),
            (r"\\?\UNC\server\share\x", "//server/share/x"),
            (r"\\server\share\x", "//server/share/x"),
            (r"\\?\Volume{0a1b}\x", "//?/Volume{0a1b}/x"),
            (r"\\?\GLOBALROOT\Device\x", "//?/GLOBALROOT/Device/x"),
            (r"\\?\C", "//?/C"),
            (r"\\.\COM1", "//./COM1"),
        ];
        for (path, expected) in cases {
            assert_eq!(windows_slashed(path), expected, "{path}");
        }
    }

    /// A path joined from parts with either separator, as the CLI shows it.
    #[test]
    #[cfg(windows)]
    fn windows_joined_paths_slashed() {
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
