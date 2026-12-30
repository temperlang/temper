//! Semantic versions, as [semver.org](https://semver.org/spec/v2.0.0.html)
//! 2.0.0 defines them, for the versions libraries give themselves, and
//! *bump specifiers*, which say how to change one
//! (docs/tools/cli.md, "Bump specifiers").
//!
//! Temper's own version, with its stages and spellings for each
//! ecosystem, is [`temper_tmpl::version`]'s; this is any version a
//! library may have.
//!
//! ```
//! use temper_semver::{SemVer, bump};
//!
//! let v: SemVer = "1.0.1".parse().unwrap();
//! assert_eq!(bump(&v, "patch, pre+=wip").unwrap().to_string(), "1.0.2-wip");
//! ```
//!
//! [`temper_tmpl::version`]: ../temper_tmpl/version/index.html

use std::fmt;
use std::hash::Hash;
use std::str::FromStr;

/// The version of a library whose config gives none: a pre-release of
/// `0.0.0`, so before every version a library gives itself, and valid
/// in every ecosystem's spelling. Bundles and package files both use it,
/// so a translation and its bundle agree on what it is.
///
/// Why this one, so an empty config still builds:
///
/// - **A pre-release tag,** so checks that refuse to publish
///   pre-releases refuse it, which `0.0.0` or `0.0.1` would pass.
/// - **Major version zero,** which SemVer (item 4) gives to initial
///   development, when a config is likeliest to have no version yet.
/// - **First in order** (item 11): a pre-release sorts before its
///   release, so this is before `0.0.0` and before `0.1.0`, the first
///   release SemVer's FAQ suggests.
/// - **`unversioned`** says what it is, where it shows up in a package
///   file or a bundle's name.
pub const UNVERSIONED: &str = "0.0.0-unversioned";

/// A semantic version: three numbers, and lists of pre-release and build
/// identifiers, each empty if there are none. Any values the fields can
/// hold make a version: identifiers are only made by checking them
/// ([`Identifier`]).
#[derive(Clone, Debug, Default, PartialEq, Eq, Hash)]
pub struct SemVer {
    pub major: u64,
    pub minor: u64,
    pub patch: u64,
    /// Pre-release identifiers: `rc` and `1` for `-rc.1`.
    pub pre: Vec<PreReleaseId>,
    /// Build identifiers: `exp`, `sha`, and `5114f85` for
    /// `+exp.sha.5114f85`.
    pub build: Vec<BuildId>,
}

/// Why text isn't a version, or a bump specifier can't be parsed or
/// applied: a message, to be shown as it is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Problem(pub String);

impl fmt::Display for Problem {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for Problem {}

fn problem<T>(message: String) -> Result<T, Problem> {
    Err(Problem(message))
}

impl SemVer {
    /// `major.minor.patch`, with no identifiers.
    pub fn new(major: u64, minor: u64, patch: u64) -> SemVer {
        SemVer {
            major,
            minor,
            patch,
            ..SemVer::default()
        }
    }
}

impl FromStr for SemVer {
    type Err = Problem;

    /// Exactly SemVer's grammar: no `v` before it, no spaces, numbers
    /// without leading zeros.
    fn from_str(text: &str) -> Result<SemVer, Problem> {
        let not = |why: &str| Problem(format!("`{text}` isn't a semantic version: {why}"));
        let (rest, build) = match text.split_once('+') {
            Some((rest, build)) => (rest, Some(build)),
            None => (text, None),
        };
        let (numbers, pre) = match rest.split_once('-') {
            Some((numbers, pre)) => (numbers, Some(pre)),
            None => (rest, None),
        };
        let parts: Vec<&str> = numbers.split('.').collect();
        let [major, minor, patch] = parts[..] else {
            return Err(not("it needs three numbers, as `1.2.3`"));
        };
        let mut v = SemVer::default();
        for (slot, part) in [
            (&mut v.major, major),
            (&mut v.minor, minor),
            (&mut v.patch, patch),
        ] {
            *slot = match number(part) {
                Some(n) => n,
                None if text.starts_with('v') => return Err(not("it starts with `v`")),
                None => {
                    return Err(not(&format!(
                        "`{part}` isn't a number without leading zeros"
                    )));
                }
            };
        }
        if let Some(pre) = pre {
            v.pre = ids(pre).map_err(|Problem(why)| not(&why))?;
        }
        if let Some(build) = build {
            v.build = ids(build).map_err(|Problem(why)| not(&why))?;
        }
        Ok(v)
    }
}

impl fmt::Display for SemVer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}.{}.{}", self.major, self.minor, self.patch)?;
        if !self.pre.is_empty() {
            write!(f, "-{}", Dotted(&self.pre))?;
        }
        if !self.build.is_empty() {
            write!(f, "+{}", Dotted(&self.build))?;
        }
        Ok(())
    }
}

/// A numeric identifier's value: digits, with no leading zero unless it
/// is `0`, that fit in a `u64`.
fn number(text: &str) -> Option<u64> {
    let digits = !text.is_empty() && text.bytes().all(|b| b.is_ascii_digit());
    if digits && (text == "0" || !text.starts_with('0')) {
        text.parse().ok()
    } else {
        None
    }
}

/// A pre-release or build identifier, made only by [`FromStr`], so
/// always one that SemVer allows: ASCII letters, digits, and hyphens, not
/// empty.
pub trait Identifier:
    Clone + fmt::Debug + fmt::Display + Eq + Hash + FromStr<Err = Problem> + AsRef<str>
{
    /// Its name in bump specifiers and messages, `pre` or `build`.
    const KIND: &'static str;
}

/// A pre-release identifier, after `-`: a number without leading zeros,
/// or ASCII letters, digits, and hyphens with at least one that's not a
/// digit.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct PreReleaseId(String);

/// A build identifier, after `+`: ASCII letters, digits, and hyphens,
/// leading zeros allowed.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct BuildId(String);

impl Identifier for PreReleaseId {
    const KIND: &'static str = "pre";
}

impl Identifier for BuildId {
    const KIND: &'static str = "build";
}

/// Why `id` isn't an identifier of a kind, if it isn't.
fn id_problem(kind: &str, id: &str) -> Result<(), Problem> {
    if id.is_empty() {
        return problem(format!("an empty {kind} identifier"));
    }
    if let Some(c) = id.chars().find(|c| !c.is_ascii_alphanumeric() && *c != '-') {
        return problem(format!(
            "`{id}` holds `{c}`; identifiers are ASCII letters, digits, and hyphens"
        ));
    }
    Ok(())
}

impl FromStr for PreReleaseId {
    type Err = Problem;

    fn from_str(id: &str) -> Result<PreReleaseId, Problem> {
        id_problem(Self::KIND, id)?;
        let numeric = id.bytes().all(|b| b.is_ascii_digit());
        if numeric && number(id).is_none() {
            return problem(format!(
                "`{id}` is a number with a leading zero, which a pre-release can't have"
            ));
        }
        Ok(PreReleaseId(id.to_string()))
    }
}

impl FromStr for BuildId {
    type Err = Problem;

    fn from_str(id: &str) -> Result<BuildId, Problem> {
        id_problem(Self::KIND, id)?;
        Ok(BuildId(id.to_string()))
    }
}

impl AsRef<str> for PreReleaseId {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl AsRef<str> for BuildId {
    fn as_ref(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for PreReleaseId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl fmt::Display for BuildId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

impl PartialEq<str> for PreReleaseId {
    fn eq(&self, other: &str) -> bool {
        self.0 == other
    }
}

impl PartialEq<str> for BuildId {
    fn eq(&self, other: &str) -> bool {
        self.0 == other
    }
}

/// Identifiers, dot-separated, as a version writes them.
pub struct Dotted<'a, I>(pub &'a [I]);

impl<I: fmt::Display> fmt::Display for Dotted<'_, I> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        for (i, id) in self.0.iter().enumerate() {
            if i > 0 {
                f.write_str(".")?;
            }
            write!(f, "{id}")?;
        }
        Ok(())
    }
}

/// Dot-separated identifiers of a kind, none of them empty.
fn ids<I: Identifier>(text: &str) -> Result<Vec<I>, Problem> {
    let mut out = Vec::new();
    for id in text.split('.') {
        if id.is_empty() {
            return problem(format!("`{text}` has an empty {} identifier", I::KIND));
        }
        out.push(id.parse()?);
    }
    Ok(out)
}

/// How a bump specifier changes the identifiers of a kind.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Edit<I> {
    /// `pre=IDS` or `build=IDS`: the identifiers replaced, by none if
    /// `IDS` is empty.
    Replace(Vec<I>),
    /// `pre+=IDS` or `build+=IDS`: the identifiers appended, even ones
    /// already there.
    Append(Vec<I>),
    /// `pre-=IDS` or `build-=IDS`: every identifier equal to one given
    /// removed.
    Remove(Vec<I>),
}

impl<I: Identifier> Edit<I> {
    /// The edit `op` (`=`, `+=`, or `-=`) makes with the identifiers
    /// `given`, if `op` is one.
    fn parse(op: &str, given: &str) -> Option<Result<Edit<I>, Problem>> {
        let make: fn(Vec<I>) -> Edit<I> = match op {
            "=" => Edit::Replace,
            "+=" => Edit::Append,
            "-=" => Edit::Remove,
            _ => return None,
        };
        if op == "=" && given.is_empty() {
            return Some(Ok(Edit::Replace(Vec::new())));
        }
        Some(ids(given).map(make))
    }

    fn apply(&self, to: &mut Vec<I>) {
        match self {
            Edit::Replace(ids) => *to = ids.clone(),
            Edit::Append(ids) => to.extend(ids.iter().cloned()),
            Edit::Remove(ids) => to.retain(|id| !ids.contains(id)),
        }
    }
}

impl<I: Identifier> fmt::Display for Edit<I> {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let (op, ids) = match self {
            Edit::Replace(ids) => ("=", ids),
            Edit::Append(ids) => ("+=", ids),
            Edit::Remove(ids) => ("-=", ids),
        };
        write!(f, "{}{op}{}", I::KIND, Dotted(ids))
    }
}

/// One change in a bump specifier.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Change {
    /// A version, which replaces the one there was; first only.
    Set(SemVer),
    /// `major`: the major number up one, minor and patch zero.
    Major,
    /// `minor`: the minor number up one, patch zero.
    Minor,
    /// `patch`: the patch number up one.
    Patch,
    /// `pre=`, `pre+=`, or `pre-=` and identifiers.
    Pre(Edit<PreReleaseId>),
    /// `build=`, `build+=`, or `build-=` and identifiers.
    Build(Edit<BuildId>),
}

impl fmt::Display for Change {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Change::Set(v) => write!(f, "{v}"),
            Change::Major => f.write_str("major"),
            Change::Minor => f.write_str("minor"),
            Change::Patch => f.write_str("patch"),
            Change::Pre(edit) => write!(f, "{edit}"),
            Change::Build(edit) => write!(f, "{edit}"),
        }
    }
}

/// A bump specifier's changes, in order: comma-separated, with spaces
/// around the commas ignored, a version only first.
pub fn parse_bump_specifier(text: &str) -> Result<Vec<Change>, Problem> {
    let mut changes = Vec::new();
    for (i, item) in text.split(',').enumerate() {
        let item = item.trim_matches(' ');
        let change = change(item)?;
        if i > 0 && matches!(change, Change::Set(_)) {
            return problem(format!(
                "`{item}`: a version can only be the first change, as `{item}, patch`"
            ));
        }
        changes.push(change);
    }
    Ok(changes)
}

/// One change, its spaces trimmed.
fn change(item: &str) -> Result<Change, Problem> {
    match item {
        "" => return problem("a bump specifier has an empty change".into()),
        "major" => return Ok(Change::Major),
        "minor" => return Ok(Change::Minor),
        "patch" => return Ok(Change::Patch),
        _ => {}
    }
    let edit = edit(item, Change::Pre).or_else(|| edit(item, Change::Build));
    if let Some(change) = edit {
        return change.map_err(|Problem(why)| Problem(format!("`{item}`: {why}")));
    }
    if item.starts_with(|c: char| c.is_ascii_digit() || c == 'v') {
        return item.parse().map(Change::Set);
    }
    problem(format!(
        "`{item}` isn't a change: a version, `major`, `minor`, `patch`, or `pre` or `build` \
         with `=`, `+=`, or `-=` and identifiers"
    ))
}

/// The change `item` makes to identifiers of `I`'s kind, if it names
/// that kind and an edit.
fn edit<I: Identifier>(item: &str, wrap: fn(Edit<I>) -> Change) -> Option<Result<Change, Problem>> {
    let rest = item.strip_prefix(I::KIND)?;
    let (op, given) = ["+=", "-=", "="]
        .into_iter()
        .find_map(|op| Some((op, rest.strip_prefix(op)?)))?;
    Some(Edit::<I>::parse(op, given)?.map(wrap))
}

/// The version that changes give, applied in order to `version`.
pub fn apply(version: &SemVer, changes: &[Change]) -> Result<SemVer, Problem> {
    let mut v = version.clone();
    let up = |n: u64, name: &str| match n.checked_add(1) {
        Some(n) => Ok(n),
        None => problem(format!("the {name} number, {n}, is as high as it goes")),
    };
    for change in changes {
        match change {
            Change::Set(given) => v = given.clone(),
            Change::Major => (v.major, v.minor, v.patch) = (up(v.major, "major")?, 0, 0),
            Change::Minor => (v.minor, v.patch) = (up(v.minor, "minor")?, 0),
            Change::Patch => v.patch = up(v.patch, "patch")?,
            Change::Pre(edit) => edit.apply(&mut v.pre),
            Change::Build(edit) => edit.apply(&mut v.build),
        }
    }
    Ok(v)
}

/// [`parse_bump_specifier`], then [`apply`].
pub fn bump(version: &SemVer, specifier: &str) -> Result<SemVer, Problem> {
    apply(version, &parse_bump_specifier(specifier)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(text: &str) -> SemVer {
        text.parse().unwrap_or_else(|e| panic!("{e}"))
    }

    fn bumped(from: &str, spec: &str) -> String {
        match bump(&v(from), spec) {
            Ok(to) => to.to_string(),
            Err(e) => format!("error: {e}"),
        }
    }

    #[test]
    fn versions_read_and_write_back() {
        for text in [
            "0.0.0",
            "1.2.3",
            "10.20.30",
            "1.0.0-alpha",
            "1.0.0-alpha.1",
            "1.0.0-0.3.7",
            "1.0.0-x.7.z.92",
            "1.0.0-x-y-z.--",
            "1.0.0-alpha+001",
            "1.0.0+20130313144700",
            "1.0.0-beta+exp.sha.5114f85",
            "1.0.0+21AF26D3----117B344092BD",
            "18446744073709551615.0.0",
        ] {
            assert_eq!(v(text).to_string(), text);
        }
        let parsed = v("1.0.0-rc.1+b.007");
        let pre: Vec<&str> = parsed.pre.iter().map(AsRef::as_ref).collect();
        let build: Vec<&str> = parsed.build.iter().map(AsRef::as_ref).collect();
        assert_eq!((pre, build), (vec!["rc", "1"], vec!["b", "007"]));
        assert_eq!(parsed.pre[0], *"rc");
    }

    #[test]
    fn not_versions() {
        for (text, why) in [
            ("1.2", "it needs three numbers"),
            ("1.2.3.4", "it needs three numbers"),
            ("v1.2.3", "it starts with `v`"),
            ("01.2.3", "`01` isn't a number"),
            ("1.2.-3", "`` isn't a number"),
            ("1.2.3-", "empty pre identifier"),
            ("1.2.3+", "empty build identifier"),
            ("1.2.3-a..b", "empty pre identifier"),
            ("1.2.3-01", "leading zero"),
            ("1.2.3-a_b", "holds `_`"),
            ("1.2.3+é", "holds `é`"),
            (" 1.2.3", "isn't a number"),
            ("18446744073709551616.0.0", "isn't a number"),
        ] {
            let e = text.parse::<SemVer>().unwrap_err().0;
            assert!(e.contains(why), "{text}: {e}");
        }
    }

    #[test]
    fn the_examples() {
        // docs/tools/cli.md's, and RFC 719's.
        for (from, spec, to) in [
            ("1.4.3", "1.0.1", "1.0.1"),
            ("1.4.3", "minor", "1.5.0"),
            ("1.0.1-wip", "pre=", "1.0.1"),
            ("1.0.1", "patch, pre+=wip", "1.0.2-wip"),
            ("1.4.3", "major, pre=wip", "2.0.0-wip"),
            ("2.0.0-rc.1", "pre=rc.2", "2.0.0-rc.2"),
            ("1.0.0-wip.x", "pre-=wip, pre+=wip", "1.0.0-x.wip"),
            ("1.0.0-wip.wip.x", "pre-=wip, pre+=wip", "1.0.0-x.wip"),
            ("1.4.3", "minor,major,major", "3.0.0"),
        ] {
            assert_eq!(bumped(from, spec), to, "{from} with {spec}");
        }
    }

    #[test]
    fn numbers_keep_identifiers() {
        assert_eq!(bumped("1.2.3-rc.1+b", "patch"), "1.2.4-rc.1+b");
        assert_eq!(bumped("1.2.3-rc.1+b", "minor"), "1.3.0-rc.1+b");
        assert_eq!(bumped("1.2.3-rc.1+b", "major"), "2.0.0-rc.1+b");
        assert_eq!(bumped("1.2.3-rc.1+b", "1.0.0"), "1.0.0");
    }

    #[test]
    fn identifiers_are_lists() {
        assert_eq!(bumped("1.0.0-a", "pre+=a.b.a"), "1.0.0-a.a.b.a");
        assert_eq!(bumped("1.0.0-a.b.a", "pre-=a"), "1.0.0-b");
        assert_eq!(bumped("1.0.0-a", "pre-=z"), "1.0.0-a");
        assert_eq!(bumped("1.0.0+x", "build=001.y"), "1.0.0+001.y");
        assert_eq!(bumped("1.0.0+x", "build+=y"), "1.0.0+x.y");
        assert_eq!(bumped("1.0.0+x", "build="), "1.0.0");
        assert_eq!(bumped("1.0.0-a+x", "build-=x, pre-=a"), "1.0.0");
    }

    #[test]
    fn spaces_around_commas_only() {
        assert_eq!(bumped("1.0.0", "  patch ,pre+=wip  "), "1.0.1-wip");
        assert!(bumped("1.0.0", "pre += wip").starts_with("error:"));
        assert!(bumped("1.0.0", "patch,\tminor").starts_with("error:"));
    }

    #[test]
    fn mistakes() {
        for (spec, why) in [
            ("", "empty change"),
            ("patch,", "empty change"),
            ("patch,,minor", "empty change"),
            ("Patch", "`Patch` isn't a change"),
            ("pre", "`pre` isn't a change"),
            ("pre+=", "`pre+=`: `` has an empty pre identifier"),
            ("pre-=", "empty pre identifier"),
            ("pre=01", "leading zero"),
            ("build=a+b", "holds `+`"),
            ("prerelease=x", "isn't a change"),
            ("v1.0.0", "it starts with `v`"),
            ("1.0", "it needs three numbers"),
            ("patch, 1.0.0", "a version can only be the first change"),
        ] {
            let e = parse_bump_specifier(spec).unwrap_err().0;
            assert!(e.contains(why), "{spec:?}: {e}");
        }
        let top = SemVer::new(1, u64::MAX, 0);
        let e = bump(&top, "minor").unwrap_err().0;
        assert!(e.contains("as high as it goes"), "{e}");
    }

    #[test]
    fn identifiers_only_as_semver_allows() {
        assert!("01".parse::<PreReleaseId>().is_err());
        assert!("01".parse::<BuildId>().is_ok());
        for bad in ["", "a.b", "a+b", "é"] {
            assert!(bad.parse::<PreReleaseId>().is_err(), "{bad:?}");
            assert!(bad.parse::<BuildId>().is_err(), "{bad:?}");
        }
        assert_eq!("x-1".parse::<PreReleaseId>().unwrap().as_ref(), "x-1");
    }

    #[test]
    fn changes_print_as_written() {
        let spec = "2.0.0-rc.1, major, minor, patch, pre=, pre+=a.1, build-=x";
        let changes = parse_bump_specifier(spec).unwrap();
        let printed: Vec<String> = changes.iter().map(Change::to_string).collect();
        assert_eq!(printed.join(", "), spec);
    }
}
