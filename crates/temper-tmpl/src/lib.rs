//! tmpl, Temper's backend IR: a settled, typed, fully explicit program
//! that a backend can translate without asking anything of the frontend
//! (notes/tmpl/README.md).
//!
//! This crate depends only on `temper-os`, for the processes its tools
//! start, and never lists backends:
//!
//! - [`Backend`], what tools need of a backend, and [`OutFile`], with
//!   its [`ConfigType`] ([`config`]); with
//!   [`Tools`], how a backend's language runs tests, natively, which
//!   [`tools`]'s helpers (tool lookup, commands, and JUnit XML) serve;
//! - [`Program`], with its tables: [`Nodes`], [`TypeTable`],
//!   [`DeclTable`], and [`Strings`];
//! - [`schema`], one table declaring every node kind, from which
//!   [`Kind`] and [`Node`] are generated;
//! - [`Builder`], for constructing programs;
//! - [`text`], the canonical text form, which reads back exactly;
//! - [`validate()`](mod@validate), the validator's rules, each problem
//!   with its code;
//! - [`ops`], the operator table;
//! - [`qname`], qualified names in Kotlin's format, and how connected
//!   declarations resolve;
//! - [`naming`], the naming pass, which gives each declaration a pretty
//!   output name by a target's [`naming::NamingRules`];
//! - [`analysis`], analyses that passes and backends share;
//! - [`reach`], which declarations the library needs, which only its
//!   tests do, and which nothing does, and each module split by it;
//! - [`host`], a library's host code, and which connected declarations
//!   each backend takes from it;
//! - [`source_map`], Source Map v3 files from spans, for backends;
//! - shared lowerings that backends pick by their profiles:
//!   [`coroutines`], [`errors`], [`nevers`], [`spill`], and [`switches`];
//! - [`blocks`], denesting blocks, which each backend that writes
//!   blocks runs last, after naming;
//! - [`chunks`], splitting long strings and many items under a target's
//!   limits;
//! - [`version`], Temper's version and its spelling in each ecosystem.

pub mod analysis;
mod backend;
pub mod blocks;
pub mod builder;
pub mod cells;
#[cfg(any(unix, windows))]
mod children;
pub mod chunks;
pub mod config;
pub mod coroutines;
mod decls;
pub mod errors;
pub mod files;
pub mod host;
mod ids;
pub mod naming;
pub mod nevers;
mod nodes;
pub mod ops;
mod profile;
pub mod qname;
pub mod reach;
mod same;
pub mod schema;
pub mod source_map;
pub mod spill;
pub mod switches;
pub mod text;
// Not in wasm, which runs no tools.
#[cfg(any(unix, windows))]
pub mod tools;
mod types;
pub mod validate;
pub mod version;

pub use backend::{Backend, OutFile, Run, TestResults, Tested, Tools, clashing_paths};
pub use builder::Builder;
pub use config::{
    ConfigType, Kind as ConfigKind, Problem as ConfigProblem, Property, Value as ConfigValue,
    dependency_parts, dotted_identifier, no_names, spelled,
};
pub use decls::{Decl, DeclKind, DeclTable, Facts, Strings};
pub use ids::{DeclId, FileId, NodeId, SourceFile, Span, StrId, TypeId};
#[cfg(feature = "work-count")]
pub use nodes::kids_read;
pub use nodes::{Flags, Kids, Nodes};
pub use profile::{Features, Profile};
pub use qname::{QName, QNames};
pub use same::difference;
pub use schema::{Kind, Node};
use temper_semver::{Dotted, PreReleaseId};
pub use types::{Scalar, Signature, TypeArgs, TypeData, TypeList, TypeTable};
pub use validate::{Problem, Rule, validate};

/// The library a program is.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Library {
    pub name: String,
    pub version: String,
}

pub use temper_semver::UNVERSIONED;

/// Whether a library's version says it gives none: [`UNVERSIONED`], as
/// the frontend gives a library whose config sets none, or blank.
pub fn is_unversioned(version: &str) -> bool {
    matches!(version, UNVERSIONED | "")
}

/// A version, or [`UNVERSIONED`] for a blank one, for the package files
/// that always name one. A config's `0.0.0` stays `0.0.0`.
pub fn version_or_default(version: &str) -> &str {
    match version {
        "" => UNVERSIONED,
        v => v,
    }
}

/// A library's version, as its config gives it, in an ecosystem's
/// spelling. A config's version is any semantic version; Temper's own
/// stages (`alpha.K`, `beta.K`, `rc.K`, and dev builds' `alpha.0.N`)
/// are spelled as [`version::Version::spell`] spells them, and other
/// pre-releases as each ecosystem can take them, still sorting before
/// their release:
///
/// | SemVer | Python (PEP 440) | LuaRocks |
/// | --- | --- | --- |
/// | `1.0.2-wip` | `1.0.2.dev0` | `1.0.2.pre.0.wip` |
/// | `1.0.2-beta` | `1.0.2.dev0` | `1.0.2.beta` |
/// | `1.0.2-0.3.7` | `1.0.2.dev0` | `1.0.2.pre.0.3.7` |
///
/// PEP 440 has no pre-release words of its own choosing, so every such
/// pre-release of a release is the same Python version. LuaRocks sorts
/// a word it doesn't know, and a number, after a release, so `pre`,
/// which it sorts before one, comes first, unless the first identifier
/// is already one of its words that do (`alpha`, `beta`, `pre`, `rc`).
/// It reads a word right after another in the first's place, so a `0`
/// goes between them.
/// Build identifiers (`+…`) stay in SemVer's and Go's spellings and are
/// left out of the others, which can't hold them or, as Maven, sort by
/// them. Maven's spelling makes any pre-release `X.Y.Z-SNAPSHOT`, which
/// Maven sorts before its release and Maven Central won't publish as
/// one. Text that isn't a semantic version is as it is.
pub fn spell_version(text: &str, spelling: version::Spelling) -> String {
    use version::Spelling as S;
    let Ok(v) = text.parse::<temper_semver::SemVer>() else {
        return text.to_string();
    };
    let base = [v.major, v.minor, v.patch];
    let numbers = format!("{}.{}.{}", base[0], base[1], base[2]);
    let release = || version::Version::new(base, version::Stage::Release, 0).spell(spelling);
    // Build identifiers are informative: only SemVer's and Go's spellings
    // keep them, as registries that take them don't sort by them.
    let build = match spelling {
        S::SemVer | S::Go if !v.build.is_empty() => format!("+{}", Dotted(&v.build)),
        _ => String::new(),
    };
    match (v.pre.is_empty(), spelling) {
        (true, _) => format!("{}{build}", release()),
        // Maven sorts a qualifier it doesn't know after the release, and
        // Maven Central has no use for pre-releases, so a pre-release is
        // a snapshot, which Maven sorts before its release, and which
        // Central won't take as a release.
        (false, S::Maven) => format!("{numbers}-SNAPSHOT"),
        (false, _) => {
            let semver = format!("{numbers}-{}", Dotted(&v.pre));
            let spelled = match version::Version::parse(&semver) {
                Some(staged) => staged.spell(spelling),
                None => spell_pre_release(&semver, base, &v.pre, spelling),
            };
            format!("{spelled}{build}")
        }
    }
}

/// A pre-release that isn't one of Temper's stages, `semver` in SemVer's
/// spelling, in an ecosystem's, without build identifiers.
fn spell_pre_release(
    semver: &str,
    base: [u64; 3],
    pre: &[PreReleaseId],
    spelling: version::Spelling,
) -> String {
    use version::Spelling as S;
    let numbers = format!("{}.{}.{}", base[0], base[1], base[2]);
    match spelling {
        S::SemVer => semver.to_string(),
        S::Go => format!("v{semver}"),
        S::Python => format!("{numbers}.dev0"),
        S::LuaRocks | S::Rockspec => {
            let ids = pre.iter().map(AsRef::as_ref);
            let sorts_first = ["alpha", "beta", "pre", "rc"];
            // `pre` first, unless the first is already a word LuaRocks
            // sorts before a release.
            let lead = match pre.first() {
                Some(first) if sorts_first.contains(&first.as_ref()) => None,
                _ => Some("pre"),
            };
            let mut lua = numbers;
            let mut after_word = false;
            for id in lead.into_iter().chain(ids) {
                // LuaRocks reads a word right after a word in the place
                // of the first, so a 0 keeps both.
                if after_word && id.starts_with(|c: char| c.is_ascii_alphabetic()) {
                    lua.push_str(".0");
                }
                lua.push('.');
                lua.push_str(id);
                after_word = id.ends_with(|c: char| c.is_ascii_alphabetic());
            }
            match spelling {
                S::Rockspec => format!("{lua}-1"),
                _ => lua,
            }
        }
        S::CMake => numbers,
        // A pre-release is a snapshot ([`spell_version`]).
        S::Maven => format!("{numbers}-SNAPSHOT"),
    }
}

/// What a library's config file says about it besides its name and
/// version, for package files: the string values it exports, by key, as
/// `license`, `description`, `authors`, `homepage`, and `repository`; and
/// what it sets for each backend in that backend's config class, as
/// `export let py: PyConfig = { name: "geometry-py" };`, which backends
/// read with [`ConfigType::get`] and [`ConfigType::strings`]. Given by the build; not in
/// tmpl's text, and not compared.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Metadata {
    pub exports: Vec<(String, String)>,
    /// Each backend's config, by its key (`py`), with the properties set
    /// and their values, as checked against its [`ConfigType`].
    pub configs: Vec<(String, Vec<(String, ConfigValue)>)>,
}

impl Metadata {
    /// A value the config sets, if it sets one that isn't blank.
    pub fn get(&self, key: &str) -> Option<&str> {
        (self.exports.iter())
            .find(|(k, v)| k == key && !v.trim().is_empty())
            .map(|(_, v)| v.as_str())
    }
}

/// A string quoted for JSON, which is also a TOML basic string: `"`,
/// `\\`, and control characters escaped.
pub fn json_string(s: &str) -> String {
    let mut out = String::from('"');
    for c in s.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\t' => out.push_str("\\t"),
            '\r' => out.push_str("\\r"),
            c if (c as u32) < 0x20 || c == '\u{7f}' => {
                out.push_str(&format!("\\u{:04x}", c as u32))
            }
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// Text escaped for XML's text and attribute values.
pub fn xml_text(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&apos;"),
            c => out.push(c),
        }
    }
    out
}

/// No metadata, for a library whose config the build didn't give.
static NO_METADATA: Metadata = Metadata {
    exports: Vec::new(),
    configs: Vec::new(),
};

/// A library this one uses: its declaration, of kind
/// [`DeclKind::Library`], which owns the external declarations used from
/// it, and its version.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Uses {
    pub decl: DeclId,
    pub version: String,
}

/// One module: its declarations and its init block.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Module {
    pub decl: DeclId,
    /// Its directory relative to the library's root, as `foo/bar`; empty
    /// at the root. Qnames start with it.
    pub path: String,
    /// `Function`, `BodilessFunction`, `ModuleLet`, `Class`, and
    /// `Interface` nodes, in source order: the library's, once
    /// [`reach::partition`] has moved out what only tests reach.
    pub items: Vec<NodeId>,
    /// A `Block`: `InitLet`s and top-level statements, in source order.
    pub init: NodeId,
    /// Items that only tests reach, in source order: empty until
    /// [`reach::partition`] moves them here.
    pub test_items: Vec<NodeId>,
    /// A `Block` of the init statements that set what only tests reach,
    /// in source order, which run after `init` and before the tests;
    /// `None` where there are none.
    pub test_init: Option<NodeId>,
    /// `Test` nodes, in source order, run after init. What a module
    /// imports isn't stored: it's the other modules' declarations its
    /// nodes and types name ([`analysis::imports`]).
    pub tests: Vec<NodeId>,
}

impl Module {
    /// Its items, the library's then the tests'.
    pub fn all_items(&self) -> impl Iterator<Item = NodeId> + '_ {
        self.items.iter().chain(&self.test_items).copied()
    }

    /// Every node that isn't another's child, in writing order: its
    /// items, its init block, its test items and init, and its tests.
    pub fn roots(&self) -> impl Iterator<Item = NodeId> + '_ {
        (self.items.iter().chain([&self.init]))
            .chain(&self.test_items)
            .chain(&self.test_init)
            .chain(&self.tests)
            .copied()
    }

    /// What tests may use beyond the library: its test items and init
    /// block, and its tests.
    pub fn test_roots(&self) -> impl Iterator<Item = NodeId> + '_ {
        (self.test_items.iter())
            .chain(&self.test_init)
            .chain(&self.tests)
            .copied()
    }
}

/// One library's program: modules plus the tables they share.
///
/// Programs compare equal when they mean the same: ids of nodes, types,
/// and strings may differ, but declarations keep theirs.
#[derive(Clone, Debug)]
pub struct Program {
    pub library: Library,
    /// The profile it's lowered for; `None` for starting tmpl.
    pub profile: Option<String>,
    /// The libraries it uses, core among them, with what it uses of each.
    pub uses: Vec<Uses>,
    /// In dependency order, then source order.
    pub modules: Vec<Module>,
    pub nodes: Nodes,
    pub types: TypeTable,
    pub decls: DeclTable,
    pub strings: Strings,
    /// The files that spans point into.
    pub files: Vec<SourceFile>,
    /// Whether nodes and declarations carry spans; `false` for a program
    /// read from text without its spans section.
    pub has_spans: bool,
    /// The library's host code and how to use it, given by the build; not
    /// in tmpl's text, and not compared ([`host`]).
    pub host: host::Host,
    /// Its dependencies' naming, for the backend it's translated for,
    /// given by the build: what the naming pass names their declarations
    /// ([`naming::Interface`]). Not in tmpl's text, and not compared.
    pub interfaces: Vec<naming::Interface>,
    /// What the configs of the library and of each library it uses say,
    /// by library name ([`Metadata`]); given by the build, not in tmpl's
    /// text, and not compared.
    pub metadata: Vec<(String, Metadata)>,
}

impl Program {
    /// The libraries it uses other than the runtime, `temper-core`: each
    /// one's name and version, sorted by name, for package files'
    /// dependencies. A version of `0.0.0` means the library sets none.
    pub fn dependencies(&self) -> Vec<(&str, &str)> {
        let mut found: Vec<(&str, &str)> = (self.uses.iter())
            .map(|u| (self.name(u.decl), u.version.as_str()))
            .filter(|(name, _)| *name != "temper-core")
            .collect();
        found.sort();
        found.dedup();
        found
    }

    /// Where a span starts, as `path:line:column`, both from 1, the column
    /// in UTF-16 units, as source maps count it; just the path without
    /// its file's text; `None` for an unknown span.
    pub fn location(&self, span: Span) -> Option<String> {
        let file = self.files.get(span.file.index())?;
        Some(match file.position(span.start) {
            Some((line, column)) => format!("{}:{}:{}", file.path, line + 1, column + 1),
            None => file.path.clone(),
        })
    }

    /// The library's version, or [`UNVERSIONED`] where it's blank, for
    /// the package files that always name one.
    pub fn version_or_default(&self) -> &str {
        version_or_default(&self.library.version)
    }

    /// What the library's config says ([`Metadata`]).
    pub fn metadata(&self) -> &Metadata {
        self.metadata_of(&self.library.name)
    }

    /// What a library's config says, this one's or one it uses.
    pub fn metadata_of(&self, library: &str) -> &Metadata {
        (self.metadata.iter())
            .find(|(name, _)| name == library)
            .map_or(&NO_METADATA, |(_, m)| m)
    }

    /// A declaration's name.
    pub fn name(&self, decl: DeclId) -> &str {
        let name = self.decls.get(decl).name;
        if name.is_none() {
            ""
        } else {
            self.strings.get(name)
        }
    }

    /// A function's, method's, or getter's signature.
    pub fn signature(&self, decl: DeclId) -> Option<Signature<'_>> {
        self.types.signature(self.decls.get(decl).ty)
    }

    /// A type as text writes it: a nominal type as its declaration,
    /// `Console#9`.
    pub fn show_type(&self, ty: TypeId) -> String {
        self.types.show_with(ty, &|d| {
            if !self.decls.contains(d) {
                return format!("#{}", d.0);
            }
            let made = self.decls.get(d).facts.contains(Facts::COMPILER_MADE);
            let tilde = if made { "~" } else { "" };
            format!("{tilde}{}#{}", text::name(self.name(d)), d.0)
        })
    }

    /// Whether a call of this method is virtual: exactly when its owner is
    /// an interface.
    pub fn is_virtual(&self, method: DeclId) -> bool {
        let owner = self.decls.get(method).owner;
        self.decls.contains(owner) && self.decls.get(owner).kind == DeclKind::Interface
    }
}

impl PartialEq for Program {
    fn eq(&self, other: &Program) -> bool {
        same::difference(self, other).is_none()
    }
}

#[cfg(test)]
mod tests {
    use super::spell_version;
    use crate::version::Spelling::{self, *};

    #[test]
    fn library_versions_in_each_spelling() {
        let all = [SemVer, Go, Python, LuaRocks, Rockspec, CMake, Maven];
        let cases: [(&str, [&str; _]); _] = [
            (
                "1.2.0",
                [
                    "1.2.0", "v1.2.0", "1.2.0", "1.2.0", "1.2.0-1", "1.2.0", "1.2.0",
                ],
            ),
            (
                "1.2.0-beta.1",
                [
                    "1.2.0-beta.1",
                    "v1.2.0-beta.1",
                    "1.2.0b1",
                    "1.2.0.beta.1",
                    "1.2.0.beta.1-1",
                    "1.2.0",
                    "1.2.0-SNAPSHOT",
                ],
            ),
            (
                "1.2.0-rc.1+b.7",
                [
                    "1.2.0-rc.1+b.7",
                    "v1.2.0-rc.1+b.7",
                    "1.2.0rc1",
                    "1.2.0.rc.1",
                    "1.2.0.rc.1-1",
                    "1.2.0",
                    "1.2.0-SNAPSHOT",
                ],
            ),
            (
                "1.0.2-wip",
                [
                    "1.0.2-wip",
                    "v1.0.2-wip",
                    "1.0.2.dev0",
                    "1.0.2.pre.0.wip",
                    "1.0.2.pre.0.wip-1",
                    "1.0.2",
                    "1.0.2-SNAPSHOT",
                ],
            ),
            (
                "1.0.2-beta",
                [
                    "1.0.2-beta",
                    "v1.0.2-beta",
                    "1.0.2.dev0",
                    "1.0.2.beta",
                    "1.0.2.beta-1",
                    "1.0.2",
                    "1.0.2-SNAPSHOT",
                ],
            ),
            (
                "1.0.2-0.3.7",
                [
                    "1.0.2-0.3.7",
                    "v1.0.2-0.3.7",
                    "1.0.2.dev0",
                    "1.0.2.pre.0.3.7",
                    "1.0.2.pre.0.3.7-1",
                    "1.0.2",
                    "1.0.2-SNAPSHOT",
                ],
            ),
            (
                "1.0.2+exp.sha.5114f85",
                [
                    "1.0.2+exp.sha.5114f85",
                    "v1.0.2+exp.sha.5114f85",
                    "1.0.2",
                    "1.0.2",
                    "1.0.2-1",
                    "1.0.2",
                    "1.0.2",
                ],
            ),
            // A config that gives no version, as the frontend fills it in.
            (
                super::UNVERSIONED,
                [
                    "0.0.0-unversioned",
                    "v0.0.0-unversioned",
                    "0.0.0.dev0",
                    "0.0.0.pre.0.unversioned",
                    "0.0.0.pre.0.unversioned-1",
                    "0.0.0",
                    "0.0.0-SNAPSHOT",
                ],
            ),
            // Not a version, so as it is.
            ("1.0", ["1.0", "1.0", "1.0", "1.0", "1.0", "1.0", "1.0"]),
        ];
        for (text, expected) in cases {
            let got: Vec<String> = all
                .iter()
                .map(|s: &Spelling| spell_version(text, *s))
                .collect();
            assert_eq!(got, expected, "{text}");
        }
    }
}
