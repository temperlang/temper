//! The library cache: a work root's libraries settled in one growing
//! arena, so each module, std's and other libraries' among them, is
//! parsed and settled once per process, not again in every library that
//! imports it.
//!
//! Each library is a round of an [`Incremental`] session, as a REPL input
//! is: its files and the modules they import that aren't loaded yet are
//! added, and only those settle, against what earlier rounds settled.
//! Its view is its own modules and those they import, in the order they
//! run, which is the order settling it alone gives: the same modules,
//! found in the same order from each file's imports, recorded as it's
//! loaded. `to_tmpl`, the interpreter, and reports read only the view;
//! other libraries' modules and diagnostics are in the arena, but no
//! node of the view's refers to them.
//!
//! Core or std as the library built, and a library with a module whose
//! files aren't all of its directory's, settle in a session of their
//! own, through the same rounds, dropped with their view: core and std
//! set where core's and std's files are, which changes how every std
//! import resolves, and an ignore file can leave a file out of a library
//! but not out of an import of its directory, so the module differs.
//! std's own program is a round of the shared session
//! ([`LibraryCache::with_std`]), whose modules other libraries' rounds
//! have mostly settled already.
//!
//! The arena only grows, so a library that shares nothing with those
//! before it starts a new shared session, dropping the old one, so that
//! unrelated libraries don't pile up in one arena: none of its files is
//! in a module loaded before, and none imports one, std's aside, which
//! settle again. Only its own files' imports are looked at, before the
//! modules they import are loaded, so one that reaches an earlier
//! library only through a library not loaded yet settles that one again
//! too. A session whose round ran out of steps is dropped as well: what
//! it left half settled would differ from settling alone. A long-lived
//! `watch` would key each library by its name, root, config, files'
//! text, and dependencies' keys, and on a change start a new cache, or
//! rewind to before the first changed library's round
//! (docs/internals/detail/07-cli.md).

use crate::library::{FileId, Library, ModuleId, ParsedFile, module_dir, normalize};
use crate::library_tests::own_tests_only;
use crate::project::{
    LibrarySources, arena_for, arena_naming, load_imports_from, module_files, source_kind,
};
use crate::settle::{Incremental, Settled, SettledModule};
use crate::sources::Sources;
use crate::timings::Timer;
use std::borrow::Cow;
use std::collections::{HashMap, HashSet};

/// Libraries settled once each, shared by those that import them
/// ([module docs](self)).
#[derive(Default)]
pub struct LibraryCache {
    /// The session the libraries that can share one share, once one has
    /// been settled.
    shared: Option<Session>,
    /// The steps the next round may take ([`Incremental`]'s).
    #[cfg(test)]
    next_budget: Option<u64>,
}

/// A growing arena and what's settled in it.
struct Session {
    settle: Incremental,
    /// The directory each `import` names, by the file it's in, in order,
    /// as loaded, before settling rewrites them.
    imports: HashMap<FileId, Vec<String>>,
}

impl Session {
    fn new(arena: Library) -> Session {
        Session {
            settle: Incremental::new(arena),
            imports: HashMap::new(),
        }
    }

    /// Adds a library's files not loaded yet, parsed, starting a round.
    fn add<'f>(&mut self, files: impl IntoIterator<Item = (&'f String, ParsedFile)>) -> Added {
        let arena = self.settle.library_mut();
        let added = Added {
            node: arena.tree.len() as u32,
            file: arena.files.len(),
        };
        for (path, file) in files {
            arena.add_parsed(path, file);
        }
        added
    }

    /// Adds a library's files [`read`] for this, the shared session, or
    /// for a new one that replaces it if the library reuses none of its
    /// modules, std's aside, so unrelated libraries don't pile up in one
    /// arena. Its files are parsed as they're added, except, when it's
    /// not sure, those before one that imports what the session holds:
    /// those are held as text if they can't import anything
    /// ([`may_import`]), and else
    /// parsed, to see, without their trees, built again as they're added.
    fn add_shared(
        &mut self,
        read: Vec<(&String, Cow<'_, str>)>,
        files: &[String],
        all: &[LibrarySources],
    ) -> Added {
        if self.reused_by(files) {
            return self.add(parsed(read));
        }
        let (mut rest, mut held, mut reused) = (read.into_iter(), Vec::new(), false);
        while !reused {
            let Some((path, text)) = rest.next() else {
                break;
            };
            let file = may_import(&text).then(|| {
                let mut file = ParsedFile::parse(&text, source_kind(path));
                reused = self.imported_by(path, &file);
                if !reused {
                    file.free_tree();
                }
                file
            });
            held.push((path, text, file));
        }
        if !reused {
            *self = Session::new(arena_naming(all));
        }
        let held = (held.into_iter()).map(|(path, text, file)| {
            (
                path,
                file.unwrap_or_else(|| ParsedFile::parse(&text, source_kind(path))),
            )
        });
        self.add(held.chain(parsed(rest)))
    }

    /// Whether a library whose files are `files` surely reuses a module
    /// this session loaded: one of its files is in one. One that holds
    /// only std's modules, or none, counts as reused, as std's modules
    /// are whatever library loaded them.
    fn reused_by(&self, files: &[String]) -> bool {
        let arena = self.settle.library();
        !arena.modules.iter().any(|m| self.other(&m.dir))
            || files
                .iter()
                .any(|path| self.loaded_other(&module_dir(path)))
    }

    /// Whether a file not loaded yet, parsed, at `path`, imports a module
    /// this session loaded, std's aside.
    fn imported_by(&self, path: &str, file: &ParsedFile) -> bool {
        let arena = self.settle.library();
        let dir = module_dir(path);
        (file.imports().into_iter())
            .filter_map(|import| arena.import_dir_in(&dir, import))
            .any(|dir| self.loaded_other(&dir))
    }

    /// Whether a module directory isn't std's.
    fn other(&self, dir: &str) -> bool {
        self.settle.library().std_path(dir).is_none()
    }

    /// Whether a module directory, not std's, is loaded.
    fn loaded_other(&self, dir: &str) -> bool {
        self.settle.library().module_at(dir).is_some() && self.other(dir)
    }

    /// Adds what the files a round added import, and settles them,
    /// giving the view's modules ([`load_imports`]), and whether it ran
    /// out of steps ([`Incremental::settle_modules`]); `load`, timing
    /// loading, started before the files were added.
    fn round(
        &mut self,
        sources: &Sources,
        files: &[String],
        added: Added,
        load: Timer,
    ) -> (Vec<SettledModule>, bool) {
        let starts = load_imports(sources, files, added, self);
        load.stop("load");
        self.settle.settle_modules(&starts)
    }
}

/// Where a round's nodes and files start ([`Session::add`]).
struct Added {
    node: u32,
    file: usize,
}

/// Reads those of `files` that `arena` hasn't loaded, all before any is
/// added, so a file that can't be read leaves nothing half added.
fn read<'f, 's>(
    sources: &'s Sources,
    files: &'f [String],
    arena: &Library,
) -> Result<Vec<(&'f String, Cow<'s, str>)>, String> {
    let mut read = Vec::new();
    for path in files {
        if arena.file_at(path).is_none() {
            let text = sources.read(path).map_err(|e| format!("{path}: {e}"))?;
            read.push((path, text));
        }
    }
    Ok(read)
}

/// Whether a source's text may have an `import(…)` call: `import`, then,
/// past any space, `(`.
fn may_import(text: &str) -> bool {
    (text.match_indices("import"))
        .any(|(at, _)| text[at + "import".len()..].trim_start().starts_with('('))
}

/// Parses files [`read`], each as it's asked for.
fn parsed<'f, 's>(
    read: impl IntoIterator<Item = (&'f String, Cow<'s, str>)>,
) -> impl Iterator<Item = (&'f String, ParsedFile)> {
    (read.into_iter()).map(|(path, text)| (path, ParsedFile::parse(&text, source_kind(path))))
}

impl LibraryCache {
    pub fn new() -> LibraryCache {
        LibraryCache::default()
    }

    /// Settles `library`, with the modules it imports from std and from
    /// the libraries in `all`, those of its work root, sharing what's
    /// settled already, and lends `f` its view. Every call of one cache
    /// passes the same `all`. Only the library's own modules keep their
    /// tests to run ([`own_tests_only`]). The error names a file that
    /// can't be read, as [`load_library`](crate::project::load_library)'s,
    /// or a library that takes core's or std's name but isn't it.
    pub fn with_settled<R>(
        &mut self,
        sources: &Sources,
        library: &LibrarySources,
        all: &[LibrarySources],
        f: impl FnOnce(&Settled) -> R,
    ) -> Result<R, String> {
        let arena = arena_for(sources, library, all)?;
        let load = Timer::start();
        let mut own;
        let shared = shareable(sources, library);
        let (session, added) = match shared {
            true => {
                let session = self.shared.get_or_insert_with(|| Session::new(arena));
                let read = read(sources, &library.files, session.settle.library())?;
                let added = session.add_shared(read, &library.files, all);
                (session, added)
            }
            // Its session is used once, and dropped with its view.
            false => {
                own = Session::new(arena);
                let read = read(sources, &library.files, own.settle.library())?;
                let added = own.add(parsed(read));
                (&mut own, added)
            }
        };
        #[cfg(test)]
        {
            session.settle.next_budget = self.next_budget.take();
        }
        let (mut modules, ran_out) = session.round(sources, &library.files, added, load);
        own_tests_only(&mut modules, session.settle.library(), library, all);
        let result = session.settle.view_of(modules, f);
        self.drop_if(shared && ran_out);
        Ok(result)
    }

    /// Settles std's modules that build as a library of its own, `std`
    /// ([`crate::stdlib::MODULES`]), those `sources` has, in the shared
    /// session, and lends `f` their view, as
    /// [`with_settled`](LibraryCache::with_settled) does a library's.
    /// The error names a file that can't be read.
    pub fn with_std<R>(
        &mut self,
        sources: &Sources,
        all: &[LibrarySources],
        f: impl FnOnce(&Settled) -> R,
    ) -> Result<R, String> {
        let dir = crate::stdlib::DIR;
        let files: Vec<String> = (crate::stdlib::MODULES.iter())
            .map(|m| (format!("{dir}/{m}"), format!("{dir}/{m}/{m}.temper.md")))
            .filter(|(module, path)| module_files(sources, module).contains(path))
            .map(|(_, path)| path)
            .collect();
        let load = Timer::start();
        let session = (self.shared).get_or_insert_with(|| Session::new(arena_naming(all)));
        let read = read(sources, &files, session.settle.library())?;
        let added = session.add(parsed(read));
        let (modules, ran_out) = session.round(sources, &files, added, load);
        let result = session.settle.view_of(modules, f);
        self.drop_if(ran_out);
        Ok(result)
    }

    /// Drops the shared session if its last round `ran_out` of steps,
    /// leaving modules half settled, so the next library to share one
    /// starts a new one and settles them again, as it would alone.
    fn drop_if(&mut self, ran_out: bool) {
        if ran_out {
            self.shared = None;
        }
    }
}

/// Whether a library may share the shared session ([module docs](self)):
/// it's neither core nor std, and each of its modules has all its
/// directory's source files, as an import would load them.
fn shareable(sources: &Sources, library: &LibrarySources) -> bool {
    let name = library.config.name.as_str();
    if name == crate::corelib::NAME || name == "std" {
        return false;
    }
    let mut dirs: Vec<(String, Vec<String>)> = Vec::new();
    for path in &library.files {
        let path = normalize(path);
        let dir = path
            .rsplit_once('/')
            .map_or(".", |(dir, _)| dir)
            .to_string();
        match dirs.iter_mut().find(|(d, _)| *d == dir) {
            Some((_, files)) => files.push(path),
            None => dirs.push((dir, vec![path])),
        }
    }
    dirs.into_iter().all(|(dir, mut files)| {
        let mut listed: Vec<String> = (module_files(sources, &dir).iter())
            .map(|p| normalize(p))
            .collect();
        files.sort();
        listed.sort();
        files == listed
    })
}

/// Adds the modules that the files a round added import that aren't
/// loaded yet, giving the library's modules in the order loading it
/// alone would number them: its own, by its files' order, then, until
/// none are new, the modules their imports name, in the order they name
/// them.
fn load_imports(
    sources: &Sources,
    files: &[String],
    added: Added,
    session: &mut Session,
) -> Vec<ModuleId> {
    let (arena, imports) = (session.settle.library_mut(), &mut session.imports);
    for (file, dir) in load_imports_from(sources, arena, added.node) {
        imports.entry(file).or_default().push(dir);
    }
    // Only their text is read again, for positions and docs.
    for file in &mut arena.files[added.file..] {
        file.parsed.keep_only_source();
    }
    let mut files: Vec<FileId> = (files.iter())
        .filter_map(|path| arena.file_at(path))
        .collect();
    let mut modules: Vec<ModuleId> = Vec::new();
    let mut seen = HashSet::new();
    for &file in &files {
        let module = arena.files[file.0 as usize].module;
        if seen.insert(module) {
            modules.push(module);
        }
    }
    let mut scanned = 0;
    loop {
        let first_named = modules.len();
        for file in &files[scanned..] {
            for dir in imports.get(file).into_iter().flatten() {
                if let Some(module) = arena.module_at(dir) {
                    if seen.insert(module) {
                        modules.push(module);
                    }
                }
            }
        }
        scanned = files.len();
        if modules.len() == first_named {
            return modules;
        }
        for module in &modules[first_named..] {
            files.extend(&arena.modules[module.0 as usize].files);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::library::Message;
    use crate::project::{find_libraries, load_library};
    use crate::settle::settle;

    /// What a library's view gives: its tmpl, its modules, the
    /// diagnostics in their files, and its tests' results.
    fn summary(s: &Settled, name: &str) -> String {
        let lib = &s.library;
        let program = match crate::to_tmpl::to_tmpl(s, name) {
            Ok(program) => temper_tmpl::text::write(&program),
            Err(e) => e.to_string(),
        };
        let files: Vec<FileId> = (s.modules.iter())
            .flat_map(|m| lib.modules[m.id.0 as usize].files.clone())
            .collect();
        let mut text = program;
        for d in &lib.diagnostics {
            let (file, start) = lib.locate(d.span.start);
            if files.contains(&file) {
                let path = &lib.files[file.0 as usize].path;
                text += &format!("{path}:{start}: {}\n", d.message.text());
            }
        }
        let tests = crate::library_tests::run_settled_tests(s, None);
        text + &format!("{:?} {:?}", tests.results, tests.failure)
    }

    /// A round that runs out of steps leaves nothing behind for the next
    /// library's: `big`'s round, given too few, stops partway through
    /// std's json, which `small` imports too, and the error is `big`'s;
    /// `small`'s view is then what settling it alone gives.
    #[test]
    fn out_of_steps_stays_in_its_round() {
        let library = |name: &str| format!("    export let name = \"{name}\";\n");
        let (big, small) = (library("big"), library("small"));
        let sources = Sources::memory(&[
            ("w/big/config.temper.md", &big),
            (
                "w/big/big.temper",
                "let { JsonNull } = import(\"std/json\");\nexport let n = new JsonNull();\n",
            ),
            ("w/small/config.temper.md", &small),
            (
                "w/small/small.temper",
                "let { JsonNull } = import(\"std/json\");\n\
                 export let m = new JsonNull();\n\
                 test(\"m\") { assert(m is JsonNull) }\n",
            ),
        ]);
        let all = find_libraries(&sources, "w", &Default::default());
        let mut cache = LibraryCache::new();
        cache.next_budget = Some(50);
        let out_of_steps = |s: &Settled| {
            let lib = &s.library;
            (lib.diagnostics.iter())
                .filter(|d| matches!(d.message, Message::OutOfSteps(_)))
                .map(|d| {
                    lib.files[lib.locate(d.span.start).0.0 as usize]
                        .path
                        .clone()
                })
                .collect::<Vec<_>>()
        };
        let big = (cache.with_settled(&sources, &all[0], &all, out_of_steps)).unwrap();
        assert_eq!(big.len(), 1, "{big:?}");
        assert!(!big[0].starts_with("w/small/"), "{big:?}");
        let mut alone = settle(load_library(&sources, &all[1], &all).unwrap());
        own_tests_only(&mut alone.modules, &alone.library, &all[1], &all);
        let shared = cache.with_settled(&sources, &all[1], &all, |s| {
            (summary(s, "small"), out_of_steps(s))
        });
        let (shared, gave_up) = shared.unwrap();
        assert_eq!(shared, summary(&alone, "small"));
        assert!(
            gave_up.iter().all(|p| !p.starts_with("w/small/")),
            "{gave_up:?}"
        );
        assert!(shared.ends_with("[(\"m\", None)] None"), "{shared}");
    }
}
