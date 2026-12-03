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
//! A library is settled alone instead, as [`load_library`] and
//! [`settle`] do, when sharing could change it: core or std as the
//! library itself, which resolve std's paths differently, and a library
//! with a module whose files aren't all of its directory's (an ignore
//! file can leave one out of the library, but not out of an import).
//!
//! The arena only grows, so nothing is dropped before the cache is. A
//! long-lived `watch` would key each library by its name, root, config,
//! files' text, and dependencies' keys, and on a change start a new
//! cache, or rewind to before the first changed library's round
//! (docs/internals/detail/07-cli.md).

use crate::library::{FileId, Library, ModuleId, normalize};
use crate::library_tests::own_tests_only;
use crate::project::{LibrarySources, load_imports_from, load_library, module_files, source_kind};
use crate::settle::{Incremental, Settled, settle};
use crate::sources::Sources;
use std::collections::HashMap;

/// Libraries settled once each, shared by those that import them
/// ([module docs](self)).
#[derive(Default)]
pub struct LibraryCache {
    session: Option<Incremental>,
    /// The directory each `import` names, by the file it's in, in order,
    /// as loaded, before settling rewrites them.
    imports: HashMap<FileId, Vec<String>>,
}

impl LibraryCache {
    pub fn new() -> LibraryCache {
        LibraryCache::default()
    }

    /// The arena shared so far, if any library was.
    pub fn library(&self) -> Option<&Library> {
        self.session.as_ref().map(|s| s.library())
    }

    /// Settles `library`, with the modules it imports from std and from
    /// the libraries in `all`, those of its work root, sharing what's
    /// settled already, and lends `f` its view. Every call of one cache
    /// passes the same `all`. Only the library's own modules keep their
    /// tests to run ([`own_tests_only`]). The error names a file that
    /// can't be read, as [`load_library`]'s.
    pub fn with_settled<R>(
        &mut self,
        sources: &Sources,
        library: &LibrarySources,
        all: &[LibrarySources],
        f: impl FnOnce(&Settled) -> R,
    ) -> Result<R, String> {
        if !shareable(sources, library) {
            let mut settled = settle(load_library(sources, library, all)?);
            own_tests_only(&mut settled.modules, &settled.library, library, all);
            return Ok(f(&settled));
        }
        let session = self.session.get_or_insert_with(|| {
            let mut arena = Library::new();
            arena.libraries = (all.iter())
                .map(|l| (l.config.name.clone(), l.root.clone()))
                .collect();
            Incremental::new(arena)
        });
        let imports = &mut self.imports;
        let starts = crate::timings::time("load", || load(sources, library, session, imports))?;
        let mut modules = session.settle_modules(&starts);
        own_tests_only(&mut modules, session.library(), library, all);
        Ok(session.view_of(modules, f))
    }
}

/// Whether a library may share the arena ([module docs](self)): it's
/// neither core nor std, and each of its modules has all its directory's
/// source files, as an import would load them.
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
    library: &LibrarySources,
    session: &mut Incremental,
    imports: &mut HashMap<FileId, Vec<String>>,
) -> Result<Vec<ModuleId>, String> {
    let arena = session.library_mut();
    let file_at = |arena: &Library, path: &str| {
        (arena.files.iter())
            .position(|f| f.path == path)
            .map(|i| FileId(i as u32))
    };
    // Read first, so a file that can't be read leaves nothing half added.
    let mut texts = Vec::new();
    for path in &library.files {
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
    let mut files: Vec<FileId> = (library.files.iter())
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
