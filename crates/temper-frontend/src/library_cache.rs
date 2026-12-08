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
//! files aren't all of its directory's, take a session of their own,
//! through the same rounds: core and std set where core's and std's
//! files are, which changes how every std import resolves, and an
//! ignore file can leave a file out of a library but not out of an
//! import of its directory, so the module differs. std's own program is
//! a round of the shared session ([`LibraryCache::with_std`]), whose
//! modules other libraries' rounds have mostly settled already.
//!
//! The arena only grows, so nothing is dropped before the cache is, but
//! for a session whose round ran out of steps: what it left half settled
//! would differ from settling alone, so the next library starts afresh. A
//! long-lived `watch` would key each library by its name, root, config,
//! files' text, and dependencies' keys, and on a change start a new
//! cache, or rewind to before the first changed library's round
//! (docs/internals/detail/07-cli.md).

use crate::library::{FileId, Library, ModuleId, normalize};
use crate::library_tests::own_tests_only;
use crate::project::{
    LibrarySources, arena_for, arena_naming, load_imports_from, module_files, source_kind,
};
use crate::settle::{Incremental, Settled, SettledModule};
use crate::sources::Sources;
use std::collections::HashMap;

/// Libraries settled once each, shared by those that import them
/// ([module docs](self)).
#[derive(Default)]
pub struct LibraryCache {
    /// Each session, by the root of the library it's its own for, or
    /// `None` for the one the rest share.
    sessions: HashMap<Option<String>, Session>,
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

    /// Adds `files` and what they import, and settles them, as a round,
    /// giving the view's modules ([`load`]).
    fn round(&mut self, sources: &Sources, files: &[String]) -> Result<Vec<SettledModule>, String> {
        let starts = crate::timings::time("load", || load(sources, files, self))?;
        Ok(self.settle.settle_modules(&starts))
    }
}

impl LibraryCache {
    pub fn new() -> LibraryCache {
        LibraryCache::default()
    }

    /// The shared session's arena, if any library was settled in it.
    pub fn library(&self) -> Option<&Library> {
        self.sessions.get(&None).map(|s| s.settle.library())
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
        let key = (!shareable(sources, library)).then(|| library.root.clone());
        let session = (self.sessions.entry(key.clone())).or_insert_with(|| Session::new(arena));
        #[cfg(test)]
        {
            session.settle.next_budget = self.next_budget.take();
        }
        let mut modules = session.round(sources, &library.files)?;
        own_tests_only(&mut modules, session.settle.library(), library, all);
        let result = session.settle.view_of(modules, f);
        self.drop_if_ran_out(key);
        Ok(result)
    }

    /// Settles std's modules that build as a library of its own, `std`
    /// ([`crate::stdlib::MODULES`]), those `sources` has, in the shared
    /// session, and lends `f` their view, as
    /// [`with_settled`](LibraryCache::with_settled) does a library's.
    pub fn with_std<R>(
        &mut self,
        sources: &Sources,
        all: &[LibrarySources],
        f: impl FnOnce(&Settled) -> R,
    ) -> R {
        let files: Vec<String> = (crate::stdlib::MODULES.iter())
            .map(|m| format!("{}/{m}/{m}.temper.md", crate::stdlib::DIR))
            .filter(|path| sources.read(path).is_ok())
            .collect();
        let session =
            (self.sessions.entry(None)).or_insert_with(|| Session::new(arena_naming(all)));
        let modules = (session.round(sources, &files)).expect("only files read already");
        let result = session.settle.view_of(modules, f);
        self.drop_if_ran_out(None);
        result
    }

    /// Drops a session whose last round ran out of steps, leaving
    /// modules half settled, so the next library to need one starts a
    /// new one and settles them again, as it would alone.
    fn drop_if_ran_out(&mut self, key: Option<String>) {
        if self.sessions.get(&key).is_some_and(|s| s.settle.ran_out()) {
            self.sessions.remove(&key);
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

/// Adds a library's files and the modules they import that aren't
/// loaded yet, giving its modules in the order loading it alone would
/// number them: its own, by its files' order, then, until none are new,
/// the modules their imports name, in the order they name them.
fn load(
    sources: &Sources,
    files: &[String],
    session: &mut Session,
) -> Result<Vec<ModuleId>, String> {
    let (arena, imports) = (session.settle.library_mut(), &mut session.imports);
    let file_at = |arena: &Library, path: &str| {
        (arena.files.iter())
            .position(|f| f.path == path)
            .map(|i| FileId(i as u32))
    };
    // Read first, so a file that can't be read leaves nothing half added.
    let mut texts = Vec::new();
    for path in files {
        if file_at(arena, path).is_none() {
            let text = sources.read(path).map_err(|e| format!("{path}: {e}"))?;
            texts.push((path, text));
        }
    }
    let first = arena.tree.len() as u32;
    let first_file = arena.files.len();
    for (path, text) in texts {
        arena.add_file(path, &text, source_kind(path));
    }
    for (file, dir) in load_imports_from(sources, arena, first) {
        imports.entry(file).or_default().push(dir);
    }
    // Only their text is read again, for positions and docs.
    for file in &mut arena.files[first_file..] {
        file.parsed.keep_only_source();
    }
    let mut files: Vec<FileId> = (files.iter())
        .filter_map(|path| file_at(arena, path))
        .collect();
    let mut modules: Vec<ModuleId> = Vec::new();
    for &file in &files {
        let module = arena.files[file.0 as usize].module;
        if !modules.contains(&module) {
            modules.push(module);
        }
    }
    let mut scanned = 0;
    loop {
        let mut named = Vec::new();
        for file in &files[scanned..] {
            for dir in imports.get(file).into_iter().flatten() {
                if let Some(module) = arena.module_at(dir) {
                    if !modules.contains(&module) && !named.contains(&module) {
                        named.push(module);
                    }
                }
            }
        }
        scanned = files.len();
        if named.is_empty() {
            return Ok(modules);
        }
        for module in named {
            modules.push(module);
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
