//! Temper's language server, which `temper lsp` runs over stdio,
//! answering an editor's questions from [`temper_analysis`], as the
//! playground does.
//!
//! - **Messages** are JSON-RPC 2.0, each after a `Content-Length` header
//!   ([`read_message`], [`write_message`]), as `serde_json` values; params
//!   and results are `lsp-types`' structs. The loop stays synchronous.
//! - **Documents** the editor opens are kept in memory, updated by
//!   incremental sync ([`apply_change`]), and read before the disk: a
//!   memory layer of [`Sources`] in front of it, so analysis sees unsaved
//!   text.
//! - **Units:** a document belongs to the library around it, found as
//!   `temper build` finds libraries (the nearest `config.temper.md`
//!   above it, under its work root), or else stands alone. Each unit is
//!   settled as one [`Analysis`], which answers for all its files. A
//!   library's `config.temper.md` stands alone too, and its problems are
//!   those `temper build` reports: its exports checked against the config
//!   classes [`serve`] is given ([`config_diagnostics`]).
//! - **Staying current:** a change marks the document stale. Stale units
//!   are analyzed again once typing pauses (a debounce), and their
//!   diagnostics published; a question about a stale document analyzes
//!   it first, so answers always match the text the editor has.
//! - **Positions** are LSP's lines and UTF-16 characters at the boundary,
//!   and byte offsets in a file everywhere else.
//! - **std:** going to a definition in std writes std's sources, once,
//!   to a directory in the system's temporary directory, for the editor
//!   to open, as built-in std has no files of its own.
//! - **Formatting** (`temper fmt`'s, for the whole document or the lines
//!   of a range) answers from the open text alone, without analysis,
//!   reusing its unit's parse when that's current. Its edits are the runs
//!   of changed lines ([`line_edits`]), or for a range, the pieces of the
//!   change within its lines, widened to whole comments and strings
//!   ([`range_edits`]), checked as formatting checks its own result
//!   ([`check_same`]). A document formatting refuses gets no edits and no
//!   error. If it doesn't parse, that's all, as its syntax error is
//!   already a diagnostic; otherwise (a lone `\r`, or, a bug, the result
//!   would change the code) a `window/showMessage` warning says why, once
//!   for each version of the document, so saving again doesn't nag.
//! - **Panics,** bugs in tempest, don't end the server: each request and
//!   each analysis runs under `catch_unwind`. A request that panics gets
//!   an error response, an analysis that panics an "internal error"
//!   diagnostic on its document, and the panic's message goes to stderr,
//!   which editors keep in the server's log. This needs unwinding, so
//!   native builds don't abort on panic (the workspace's Cargo.toml).

use lsp_types as lsp;
use serde::Serialize;
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use std::collections::{HashMap, HashSet};
use std::io::{self, BufRead, BufReader, Read, Write};
use std::ops::Range;
use std::panic::{AssertUnwindSafe, catch_unwind};
use std::path::PathBuf;
use std::sync::mpsc;
use std::time::{Duration, Instant};
use temper_analysis::{Analysis, DeclKind, Position, byte_offset};
use temper_frontend::config::Classes;
use temper_frontend::library::{FileId, Level, Library};
use temper_frontend::project::{
    CONFIG_FILE, Config, find_libraries, library_of, load_imports, load_library, work_root,
};
use temper_frontend::settle::settle;
use temper_frontend::sources::{Source, Sources};
use temper_frontend::{corelib, stdlib};
use temper_syntax::fmt::{FmtError, check_same, format_parsed};
use temper_syntax::lex::{SourceKind, Token, TokenKind, lex};

/// How long typing must pause before stale documents are analyzed again.
const DEBOUNCE: Duration = Duration::from_millis(250);

/// Reads one message's body, after its headers, or `None` at the end of
/// the input.
pub fn read_message(input: &mut impl BufRead) -> io::Result<Option<String>> {
    let mut length = None;
    let mut line = String::new();
    loop {
        line.clear();
        if input.read_line(&mut line)? == 0 {
            return Ok(None);
        }
        let header = line.trim_end_matches(['\r', '\n']);
        if header.is_empty() {
            if length.is_some() {
                break;
            }
            continue;
        }
        if let Some((name, value)) = header.split_once(':') {
            if name.trim().eq_ignore_ascii_case("content-length") {
                length = value.trim().parse::<usize>().ok();
            }
        }
    }
    let mut body = vec![0; length.unwrap_or(0)];
    input.read_exact(&mut body)?;
    String::from_utf8(body)
        .map(Some)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
}

/// Writes one message, with its header.
pub fn write_message(out: &mut impl Write, body: &Value) -> io::Result<()> {
    let text = body.to_string();
    write!(out, "Content-Length: {}\r\n\r\n{text}", text.len())?;
    out.flush()
}

/// Serves an editor over `input` and `output` until it says `exit`,
/// returning the exit code: 0 after a `shutdown`, else 1. `std_dir`
/// reads std from a directory rather than the built-in copy;
/// `config_classes` are the config classes that libraries' configs are
/// checked against, as `temper build` checks them (each backend's).
pub fn serve(
    input: impl Read + Send + 'static,
    output: impl Write,
    std_dir: Option<String>,
    config_classes: Classes,
) -> u8 {
    serve_with_hook(input, output, std_dir, config_classes, None)
}

/// [`serve`], for tests, with a hook that makes a panic: an analysis of
/// a unit whose open documents contain `panic_on` panics, as does the
/// request `tempest/testPanic`; and with it, the request
/// `tempest/testStats` answers with counts of the server's work.
#[doc(hidden)]
pub fn serve_with_hook(
    input: impl Read + Send + 'static,
    output: impl Write,
    std_dir: Option<String>,
    config_classes: Classes,
    panic_on: Option<String>,
) -> u8 {
    let (send, receive) = mpsc::channel();
    // Messages are read on a thread of their own, so the server can wait
    // for one or for the debounce, whichever comes first.
    std::thread::spawn(move || {
        let mut input = BufReader::new(input);
        loop {
            let message = match read_message(&mut input) {
                Ok(Some(text)) => Some(serde_json::from_str::<Value>(&text)),
                Ok(None) | Err(_) => None,
            };
            let end = message.is_none();
            if send.send(message).is_err() || end {
                return;
            }
        }
    });
    let mut server = Server {
        out: output,
        std_dir,
        config_classes,
        docs: Vec::new(),
        units: Vec::new(),
        stale: HashSet::new(),
        deadline: None,
        initialized: false,
        shut_down: false,
        std_copy: None,
        hook: panic_on.map(|panic_on| Hook {
            panic_on,
            format_parses_reused: 0,
        }),
    };
    loop {
        let message = match server.deadline {
            Some(deadline) => {
                let wait = deadline.saturating_duration_since(Instant::now());
                match receive.recv_timeout(wait) {
                    Ok(m) => m,
                    Err(mpsc::RecvTimeoutError::Timeout) => {
                        server.deadline = None;
                        server.refresh();
                        continue;
                    }
                    Err(mpsc::RecvTimeoutError::Disconnected) => None,
                }
            }
            None => receive.recv().unwrap_or(None),
        };
        match message {
            None => return 1,
            Some(Err(why)) => server.send(&error_response(Value::Null, -32700, &why.to_string())),
            Some(Ok(message)) => {
                if message.get("method").and_then(Value::as_str) == Some("exit") {
                    return if server.shut_down { 0 } else { 1 };
                }
                server.handle(message);
            }
        }
    }
}

/// An open document.
struct Doc {
    path: String,
    uri: String,
    text: String,
    /// Its version, the editor's count of its changes.
    version: i32,
    /// The version formatting last warned about, if any, so it warns once.
    format_warned: Option<i32>,
}

/// What's analyzed together: a library, or a file on its own.
struct Unit {
    /// The library's root, or the lone file's path.
    key: String,
    /// Its own source files, to publish diagnostics for; not std's or
    /// other libraries' it imports.
    files: Vec<String>,
    analysis: Analysis<'static>,
    /// The files diagnostics were last published for.
    published: Vec<String>,
}

struct Server<W: Write> {
    out: W,
    std_dir: Option<String>,
    /// The config classes configs are checked against.
    config_classes: Classes,
    docs: Vec<Doc>,
    units: Vec<Unit>,
    /// Paths of documents changed since their unit was analyzed.
    stale: HashSet<String>,
    /// When to analyze stale documents again.
    deadline: Option<Instant>,
    initialized: bool,
    shut_down: bool,
    /// Where std's sources were written for the editor, once they were.
    std_copy: Option<PathBuf>,
    /// The test hook, only in tests ([`serve_with_hook`]).
    hook: Option<Hook>,
}

/// The test hook ([`serve_with_hook`]): its text, and counts of the
/// server's work for `tempest/testStats`.
struct Hook {
    panic_on: String,
    /// How many formatting requests reused their unit's parse.
    format_parses_reused: usize,
}

/// A panic's message, from its payload.
fn panic_message(payload: &(dyn std::any::Any + Send)) -> String {
    match (
        payload.downcast_ref::<&str>(),
        payload.downcast_ref::<String>(),
    ) {
        (Some(text), _) => text.to_string(),
        (_, Some(text)) => text.clone(),
        _ => "a panic without a message".to_string(),
    }
}

/// What an editor is told about a panic, a bug in tempest.
fn internal_error(what: &str, message: &str) -> String {
    format!("internal error (a bug in Temper) {what}: {message}")
}

/// A request's failure: a JSON-RPC error code and message.
type Failure = (i32, String);

/// A request's params as LSP's type for them.
fn params<T: DeserializeOwned>(params: Value) -> Result<T, Failure> {
    serde_json::from_value(params).map_err(|why| (-32602, why.to_string()))
}

/// A request's result, as JSON.
fn answer(result: impl Serialize) -> Result<Value, Failure> {
    serde_json::to_value(result).map_err(|why| (-32603, why.to_string()))
}

impl<W: Write> Server<W> {
    fn send(&mut self, message: &Value) {
        let _ = write_message(&mut self.out, message);
    }

    fn handle(&mut self, mut message: Value) {
        let method = match message.get("method").and_then(Value::as_str) {
            Some(m) => m.to_string(),
            None => String::new(),
        };
        let params = message.get_mut("params").map_or(Value::Null, Value::take);
        let Some(id) = message.get_mut("id").map(Value::take) else {
            // A notification, or a response to us, which we never ask for.
            if !method.is_empty() {
                self.notified(&method, params);
            }
            return;
        };
        let result = match (self.initialized, method.as_str()) {
            (_, "initialize") => {
                self.initialized = true;
                answer(initialize_result())
            }
            (false, _) => Err((-32002, "not initialized yet".to_string())),
            (true, "shutdown") => {
                self.shut_down = true;
                Ok(Value::Null)
            }
            (true, method) => {
                let request = catch_unwind(AssertUnwindSafe(|| self.request(method, params)));
                request.unwrap_or_else(|payload| {
                    let why = internal_error(&format!("in {method}"), &panic_message(&*payload));
                    eprintln!("temper lsp: {why}");
                    Err((-32603, why))
                })
            }
        };
        let response = match result {
            Ok(result) => json!({"jsonrpc": "2.0", "id": id, "result": result}),
            Err((code, why)) => error_response(id, code, &why),
        };
        self.send(&response);
    }

    fn notified(&mut self, method: &str, params: Value) {
        match method {
            "textDocument/didOpen" => {
                let Ok(p) = serde_json::from_value::<lsp::DidOpenTextDocumentParams>(params) else {
                    return;
                };
                let uri = p.text_document.uri.as_str().to_string();
                let path = uri_to_path(&uri);
                self.docs.retain(|d| d.path != path);
                self.docs.push(Doc {
                    path: path.clone(),
                    uri,
                    text: p.text_document.text,
                    version: p.text_document.version,
                    format_warned: None,
                });
                self.touch(path);
                // Opening shows a document's problems at once.
                self.deadline = Some(Instant::now());
            }
            "textDocument/didChange" => {
                let Ok(p) = serde_json::from_value::<lsp::DidChangeTextDocumentParams>(params)
                else {
                    return;
                };
                let path = uri_to_path(p.text_document.uri.as_str());
                if let Some(doc) = self.docs.iter_mut().find(|d| d.path == path) {
                    doc.version = p.text_document.version;
                    // Incremental sync: each change replaces a range, or,
                    // without one, the whole text.
                    for change in p.content_changes {
                        apply_change(&mut doc.text, change);
                    }
                    self.touch(path);
                }
            }
            "textDocument/didClose" => {
                let Ok(p) = serde_json::from_value::<lsp::DidCloseTextDocumentParams>(params)
                else {
                    return;
                };
                let path = uri_to_path(p.text_document.uri.as_str());
                self.docs.retain(|d| d.path != path);
                // A lone file closed has nothing to show; a library's
                // file goes back to what's on disk.
                if let Some(i) = self.units.iter().position(|u| u.key == path) {
                    let unit = self.units.remove(i);
                    for file in unit.published {
                        self.publish(&file, Vec::new());
                    }
                    self.stale.remove(&path);
                } else {
                    self.touch(path);
                }
            }
            _ => {}
        }
    }

    /// Marks a document's unit stale, to analyze again after a pause.
    fn touch(&mut self, path: String) {
        // The unit holding it, if analyzed, is what's stale.
        if let Some(unit) = self.units.iter().find(|u| u.files.contains(&path)) {
            self.stale.extend(unit.files.iter().cloned());
        }
        self.stale.insert(path);
        self.deadline = Some(Instant::now() + DEBOUNCE);
    }

    /// Analyzes every stale document's unit again, publishing its
    /// diagnostics.
    fn refresh(&mut self) {
        let open: Vec<String> = self.docs.iter().map(|d| d.path.clone()).collect();
        for path in open {
            if self.stale.contains(&path) {
                self.analyze(&path);
            }
        }
        // Stale files no longer open, in a library with others open, are
        // analyzed with them; those left have nothing open to show.
        self.stale.clear();
    }

    /// The analysis of the unit holding `path`, analyzing it first if it's
    /// stale or wasn't yet.
    fn current(&mut self, path: &str) -> Option<usize> {
        let found = self
            .units
            .iter()
            .position(|u| u.files.iter().any(|f| f == path));
        match found {
            Some(i) if !self.stale.contains(path) => Some(i),
            _ => self.analyze(path),
        }
    }

    /// Analyzes the unit holding `path` and publishes its diagnostics,
    /// giving its index.
    fn analyze(&mut self, path: &str) -> Option<usize> {
        let sources = self.sources();
        let dir = parent(path);
        let root = work_root(&sources, &dir);
        // Finding libraries settles their configs, so it's under
        // `catch_unwind` too.
        let found = catch_unwind(AssertUnwindSafe(|| {
            find_libraries(&sources, &root, &self.config_classes)
        }));
        let libraries = found.unwrap_or_else(|payload| {
            let why = internal_error(
                &format!("reading configs under {root}"),
                &panic_message(&*payload),
            );
            eprintln!("temper lsp: {why}");
            Vec::new()
        });
        // A library's config, whose problems are its config's
        // ([`config_diagnostics`]), not its analysis's.
        let config = (library_of(&libraries, &dir))
            .filter(|lib| format!("{}/{CONFIG_FILE}", lib.root) == path)
            .map(|lib| &lib.config);
        let (key, files, lib) = match library_of(&libraries, &dir) {
            Some(lib) if lib.files.iter().any(|f| f == path) => {
                (lib.root.clone(), lib.files.clone(), Some(lib))
            }
            _ => (path.to_string(), vec![path.to_string()], None),
        };
        // Reading parses, so it's under `catch_unwind` with the rest.
        let load = || -> Option<Library> {
            if let Some(lib) = lib {
                return load_library(&sources, lib, &libraries).ok();
            }
            let text = sources.read(path).ok()?.into_owned();
            let mut library = Library::new();
            library.add_file(path, &text, temper_frontend::project::source_kind(path));
            load_imports(&sources, &mut library);
            Some(library)
        };
        for file in &files {
            self.stale.remove(file);
        }
        let hooked = (self.hook.as_ref().map(|h| h.panic_on.as_str())).filter(|marker| {
            (self.docs.iter()).any(|d| files.contains(&d.path) && d.text.contains(marker))
        });
        let analyzed = catch_unwind(AssertUnwindSafe(|| {
            if let Some(marker) = hooked {
                panic!("test hook: a document contains {marker}");
            }
            let analysis = Analysis::new(settle(load()?));
            let by_file = match config {
                Some(config) => {
                    let found = config_diagnostics(config);
                    vec![(path.to_string(), found)]
                }
                None => diagnostics_by_file(&analysis, &files),
            };
            Some((analysis, by_file))
        }));
        let (analysis, by_file) = match analyzed {
            Ok(analyzed) => analyzed?,
            Err(payload) => {
                // The unit's analysis, if any, no longer fits the text;
                // the next question about it analyzes it again.
                let why = internal_error(&format!("analyzing {key}"), &panic_message(&*payload));
                eprintln!("temper lsp: {why}");
                self.units
                    .retain(|u| !u.files.iter().any(|f| files.contains(f)));
                let diagnostic = lsp::Diagnostic {
                    range: lsp::Range::default(),
                    severity: Some(lsp::DiagnosticSeverity::ERROR),
                    source: Some("temper".to_string()),
                    message: why,
                    ..Default::default()
                };
                self.publish(path, vec![diagnostic]);
                return None;
            }
        };
        let old = match self.units.iter().position(|u| u.key == key) {
            Some(i) => self.units.remove(i).published,
            None => Vec::new(),
        };
        // A unit that took over a file from another (a lone file now in a
        // library, say) replaces it.
        self.units
            .retain(|u| !u.files.iter().any(|f| files.contains(f)));
        let published: Vec<String> = by_file.iter().map(|(f, _)| f.clone()).collect();
        for file in old.iter().filter(|f| !published.contains(f)) {
            self.publish(file, Vec::new());
        }
        for (file, diagnostics) in by_file {
            self.publish(&file, diagnostics);
        }
        self.units.push(Unit {
            key,
            files,
            analysis,
            published,
        });
        Some(self.units.len() - 1)
    }

    fn publish(&mut self, path: &str, diagnostics: Vec<lsp::Diagnostic>) {
        let Some(uri) = lsp_uri(&self.uri_of(path)) else {
            return;
        };
        let params = lsp::PublishDiagnosticsParams {
            uri,
            diagnostics,
            version: None,
        };
        let message = json!({
            "jsonrpc": "2.0",
            "method": "textDocument/publishDiagnostics",
            "params": params,
        });
        self.send(&message);
    }

    /// Where to read sources: open documents, then the disk, with std.
    fn sources(&self) -> Sources {
        let std = match &self.std_dir {
            Some(dir) => Source::Disk(dir.clone()),
            None => Source::Std,
        };
        let open = self.docs.iter().map(|d| (d.path.clone(), d.text.clone()));
        Sources::new()
            .mount(stdlib::DIR, std)
            .mount("", Source::Memory(open.collect()))
            .mount("", Source::Disk(String::new()))
    }

    /// A path's URI: an open document's as the editor gave it.
    fn uri_of(&self, path: &str) -> String {
        match self.docs.iter().find(|d| d.path == path) {
            Some(doc) => doc.uri.clone(),
            None => path_to_uri(path),
        }
    }

    fn request(&mut self, method: &str, p: Value) -> Result<Value, Failure> {
        match method {
            "textDocument/hover" => {
                let p: lsp::HoverParams = params(p)?;
                let (path, at) = position_of(&p.text_document_position_params);
                let found = self.query(&path, at, |_, a, file, offset| hover(a, file, offset));
                answer(found.flatten())
            }
            "textDocument/definition" => {
                let p: lsp::GotoDefinitionParams = params(p)?;
                let (path, at) = position_of(&p.text_document_position_params);
                let found = self.query(&path, at, |_, a, file, offset| {
                    let Some(target) = a.definition(file, offset) else {
                        // A builtin, in core's files.
                        let core = a.core_definition(file, offset)?;
                        let path = format!("{}/{}", corelib::DIR, core.path);
                        return Some((path, range(core.source, core.span.start, core.span.end)));
                    };
                    place(a, target.file, target.span)
                });
                let location = found.flatten().and_then(|(path, range)| {
                    let uri = lsp_uri(&self.location_uri(&path))?;
                    Some(lsp::GotoDefinitionResponse::Scalar(lsp::Location {
                        uri,
                        range,
                    }))
                });
                answer(location)
            }
            "textDocument/completion" => {
                let p: lsp::CompletionParams = params(p)?;
                let (path, at) = position_of(&p.text_document_position);
                let items = self.query(&path, at, |_, a, file, offset| {
                    (a.completions(file, offset).into_iter())
                        .map(|c| lsp::CompletionItem {
                            label: c.name,
                            kind: Some(completion_kind(c.kind)),
                            detail: c.detail,
                            ..Default::default()
                        })
                        .collect::<Vec<_>>()
                });
                answer(items.unwrap_or_default())
            }
            "textDocument/references" => {
                let p: lsp::ReferenceParams = params(p)?;
                let (path, at) = position_of(&p.text_document_position);
                let declaration = p.context.include_declaration;
                let found = self.query(&path, at, |_, a, file, offset| {
                    (a.references(file, offset, declaration).into_iter())
                        .filter_map(|l| place(a, l.file, l.span))
                        .collect::<Vec<_>>()
                });
                let locations: Vec<lsp::Location> = (found.unwrap_or_default().into_iter())
                    .filter_map(|(path, range)| {
                        let uri = lsp_uri(&self.location_uri(&path))?;
                        Some(lsp::Location { uri, range })
                    })
                    .collect();
                answer(locations)
            }
            "textDocument/prepareRename" => {
                let p: lsp::TextDocumentPositionParams = params(p)?;
                let (path, at) = position_of(&p);
                let found = self.query(&path, at, |source, a, file, offset| {
                    a.prepare_rename(file, offset).map(|(span, name)| {
                        lsp::PrepareRenameResponse::RangeWithPlaceholder {
                            range: range(source, span.start, span.end),
                            placeholder: name,
                        }
                    })
                });
                match found {
                    Some(Ok(found)) => answer(found),
                    Some(Err(why)) => Err((-32803, why)),
                    None => Ok(Value::Null),
                }
            }
            "textDocument/rename" => {
                let p: lsp::RenameParams = params(p)?;
                let (path, at) = position_of(&p.text_document_position);
                let new_name = p.new_name;
                let found = self.query(&path, at, |_, a, file, offset| {
                    a.rename(file, offset, &new_name).map(|edits| {
                        (edits.into_iter())
                            .filter_map(|e| Some((place(a, e.file, e.span)?, e.text)))
                            .collect::<Vec<_>>()
                    })
                });
                let edits = match found {
                    Some(Ok(edits)) => edits,
                    Some(Err(why)) => return Err((-32803, why)),
                    None => return Ok(Value::Null),
                };
                // Edits grouped by file, as `changes` keys them by URI.
                // `WorkspaceEdit` keys by `Uri`, whose cache clippy counts as
                // mutable; its hash and equality don't change.
                #[allow(clippy::mutable_key_type)]
                let mut changes: HashMap<lsp::Uri, Vec<lsp::TextEdit>> = HashMap::new();
                for ((path, range), new_text) in edits {
                    if let Some(uri) = lsp_uri(&self.uri_of(&path)) {
                        let edit = lsp::TextEdit { range, new_text };
                        changes.entry(uri).or_default().push(edit);
                    }
                }
                answer(lsp::WorkspaceEdit {
                    changes: Some(changes),
                    ..Default::default()
                })
            }
            "textDocument/documentSymbol" => {
                let p: lsp::DocumentSymbolParams = params(p)?;
                let path = uri_to_path(p.text_document.uri.as_str());
                let at = lsp::Position::new(0, 0);
                let found = self.query(&path, at, |source, a, file, _| {
                    let symbols = a.document_symbols(file);
                    symbols.iter().map(|s| doc_symbol(source, s)).collect()
                });
                answer(lsp::DocumentSymbolResponse::Nested(
                    found.unwrap_or_default(),
                ))
            }
            "textDocument/signatureHelp" => {
                let p: lsp::SignatureHelpParams = params(p)?;
                let (path, at) = position_of(&p.text_document_position_params);
                let found = self.query(&path, at, |_, a, file, offset| {
                    let help = a.signature_help(file, offset)?;
                    let parameters = (help.params.into_iter())
                        .map(|label| lsp::ParameterInformation {
                            label: lsp::ParameterLabel::Simple(label),
                            documentation: None,
                        })
                        .collect();
                    Some(lsp::SignatureHelp {
                        signatures: vec![lsp::SignatureInformation {
                            label: help.label,
                            documentation: help.doc.map(lsp::Documentation::String),
                            parameters: Some(parameters),
                            active_parameter: None,
                        }],
                        active_signature: Some(0),
                        active_parameter: Some(help.active as u32),
                    })
                });
                answer(found.flatten())
            }
            "textDocument/formatting" => {
                let p: lsp::DocumentFormattingParams = params(p)?;
                answer(self.format(&uri_to_path(p.text_document.uri.as_str()), None))
            }
            "textDocument/rangeFormatting" => {
                let p: lsp::DocumentRangeFormattingParams = params(p)?;
                let path = uri_to_path(p.text_document.uri.as_str());
                answer(self.format(&path, Some(p.range)))
            }
            "tempest/testPanic" if self.hook.is_some() => panic!("test hook: {method}"),
            "tempest/testStats" if self.hook.is_some() => answer(json!({
                "formatParsesReused": self.hook.as_ref().map_or(0, |h| h.format_parses_reused),
            })),
            _ => Err((-32601, format!("no method {method}"))),
        }
    }

    /// The edits formatting an open document, or those of its lines in
    /// `range`: none if formatting refuses it, with a warning saying why,
    /// once for each version of the document, unless it doesn't parse
    /// (a diagnostic already says so). A
    /// range's last line is left out if it ends at the line's start, as a
    /// selection of whole lines does. Each edit is a run of changed lines
    /// ([`line_edits`]), or the range's pieces of the change, widened to
    /// whole comments and strings ([`range_edits`]), their result checked
    /// as formatting checks its own ([`check_same`]).
    fn format(&mut self, path: &str, range: Option<lsp::Range>) -> Vec<lsp::TextEdit> {
        let Some(i) = self.docs.iter().position(|d| d.path == path) else {
            return Vec::new();
        };
        let Some(kind) = temper_frontend::project::file_kind(path) else {
            return Vec::new();
        };
        let doc = &self.docs[i];
        // Its unit's parse, if that's of this text.
        let reused = (self.units.iter())
            .flat_map(|u| &u.analysis.settled.library.files)
            .find(|f| f.path == path && f.parsed.source() == doc.text)
            .map(|f| &f.parsed);
        if let (Some(hook), Some(_)) = (&mut self.hook, reused) {
            hook.format_parses_reused += 1;
        }
        let own;
        let parsed = match reused {
            Some(parsed) => parsed,
            None => {
                own = temper_syntax::parse::parse(&doc.text, kind);
                &own
            }
        };
        let wanted = range.map(|r| {
            let whole_lines = r.end.character == 0 && r.end.line > r.start.line;
            let last = (r.end.line - u32::from(whole_lines)).max(r.start.line);
            r.start.line as usize..last as usize + 1
        });
        let old = &doc.text;
        let edits = format_parsed(parsed, kind).and_then(|text| match wanted {
            None => Ok(line_edits(old, &text, kind)),
            Some(wanted) => {
                let edits = range_edits(old, &text, kind, wanted);
                check_same(parsed, &apply_edits(old, &edits), kind).map(|()| edits)
            }
        });
        let edits = match edits {
            Ok(edits) => edits,
            Err(why) => {
                if matches!(why, FmtError::Unsafe(_)) {
                    eprintln!("temper lsp: formatting {path}: {why}");
                }
                // Not parsing is already a diagnostic: no warning for it.
                let doc = &mut self.docs[i];
                let quiet = matches!(why, FmtError::Unparseable(_));
                if !quiet && doc.format_warned != Some(doc.version) {
                    doc.format_warned = Some(doc.version);
                    let name = path.rsplit('/').next().unwrap_or(path);
                    let message = format!("temper fmt: {name}: {why}");
                    self.send(&json!({
                        "jsonrpc": "2.0",
                        "method": "window/showMessage",
                        "params": {"type": 2, "message": message},
                    }));
                }
                return Vec::new();
            }
        };
        let old = &self.docs[i].text;
        // Edits start at line starts, so most positions are a line's start;
        // only the end of a last line without a line break needs counting.
        let lines = 1 + old.matches('\n').count();
        let end = std::cell::OnceCell::new();
        let at = |line: usize| match line < lines {
            true => lsp::Position::new(line as u32, 0),
            false => *end.get_or_init(|| position(old, old.len() as u32)),
        };
        (edits.into_iter())
            .map(|e| lsp::TextEdit {
                range: lsp::Range::new(at(e.old.start), at(e.old.end)),
                new_text: e.new_text,
            })
            .collect()
    }

    /// Runs a query at a position in a document, against its unit's
    /// current analysis, with the position as a byte offset in its file.
    fn query<T>(
        &mut self,
        path: &str,
        at: lsp::Position,
        f: impl FnOnce(&str, &Analysis, FileId, u32) -> T,
    ) -> Option<T> {
        let i = self.current(path)?;
        let unit = &self.units[i];
        let library = &unit.analysis.settled.library;
        let file = library.files.iter().position(|f| f.path == path)?;
        let source = library.files[file].parsed.source();
        let offset = offset_at(source, at.line, at.character);
        Some(f(source, &unit.analysis, FileId(file as u32), offset))
    }

    /// A URI for a definition's file: std's or core's, written out for
    /// the editor.
    fn location_uri(&mut self, path: &str) -> String {
        if let Some(rest) = path.strip_prefix(&format!("{}/", corelib::DIR)) {
            let dir = self.std_copy.get_or_insert_with(write_std);
            let file = dir.join(CORE_SUBDIR).join(rest);
            return path_to_uri(&file.to_string_lossy().replace('\\', "/"));
        }
        let Some(rest) = path.strip_prefix(&format!("{}/", stdlib::DIR)) else {
            return self.uri_of(path);
        };
        if let Some(dir) = &self.std_dir {
            return path_to_uri(&format!("{}/{rest}", dir.trim_end_matches('/')));
        }
        let dir = self.std_copy.get_or_insert_with(write_std);
        path_to_uri(&dir.join(rest).to_string_lossy().replace('\\', "/"))
    }
}

/// An analysis's diagnostics in each of `files`, as LSP's, for each
/// file, even with none.
fn diagnostics_by_file(
    analysis: &Analysis,
    files: &[String],
) -> Vec<(String, Vec<lsp::Diagnostic>)> {
    let mut by_file: Vec<(String, Vec<lsp::Diagnostic>)> =
        files.iter().map(|f| (f.clone(), Vec::new())).collect();
    for problem in analysis.diagnostics() {
        let Some(file) = analysis.settled.library.files.get(problem.file.0 as usize) else {
            continue;
        };
        let Some(entry) = by_file.iter_mut().find(|(f, _)| *f == file.path) else {
            continue;
        };
        let source = file.parsed.source();
        entry.1.push(lsp::Diagnostic {
            range: range(source, problem.span.start, problem.span.end),
            severity: Some(match problem.level {
                Level::Error => lsp::DiagnosticSeverity::ERROR,
                Level::Warn => lsp::DiagnosticSeverity::WARNING,
                Level::Hint => lsp::DiagnosticSeverity::HINT,
            }),
            source: Some("temper".to_string()),
            message: problem.message,
            ..Default::default()
        });
    }
    by_file
}

/// A library config's problems, as `temper build` reports them, found
/// settling it with the config classes, as its own module, beside its
/// work root's other configs; not its library's analysis's.
fn config_diagnostics(config: &Config) -> Vec<lsp::Diagnostic> {
    (config.problems.iter().cloned())
        .map(|problem| lsp::Diagnostic {
            range: range(&config.text, problem.span.start, problem.span.end),
            severity: Some(lsp::DiagnosticSeverity::ERROR),
            source: Some("temper".to_string()),
            message: problem.message,
            ..Default::default()
        })
        .collect()
}

/// A document's path and a position in it.
fn position_of(p: &lsp::TextDocumentPositionParams) -> (String, lsp::Position) {
    (uri_to_path(p.text_document.uri.as_str()), p.position)
}

/// A URI as LSP's type, if it's a valid one.
fn lsp_uri(uri: &str) -> Option<lsp::Uri> {
    uri.parse().ok()
}

/// Applies one of `didChange`'s changes to a document's text.
pub fn apply_change(text: &mut String, change: lsp::TextDocumentContentChangeEvent) {
    match change.range {
        Some(r) => {
            let start = offset_at(text, r.start.line, r.start.character) as usize;
            let end = (offset_at(text, r.end.line, r.end.character) as usize).max(start);
            text.replace_range(start..end, &change.text);
        }
        None => *text = change.text,
    }
}

/// Where core's files go in the directory [`write_std`] writes, beside
/// std's modules, none of which is named so.
const CORE_SUBDIR: &str = "core";

/// Writes built-in std's sources, and core's in [`CORE_SUBDIR`], to a
/// directory named by their hash in the system's temporary directory,
/// once, read-only, giving it.
fn write_std() -> PathBuf {
    let core = corelib::FILES
        .iter()
        .map(|(p, t)| (format!("{CORE_SUBDIR}/{p}"), *t));
    let files: Vec<(String, &str)> = (stdlib::FILES.iter())
        .map(|(p, t)| (p.to_string(), *t))
        .chain(core)
        .collect();
    // FNV-1a over every path and text.
    let mut hash: u64 = 0xcbf29ce484222325;
    for (path, text) in &files {
        for b in path.bytes().chain([0]).chain(text.bytes()) {
            hash = (hash ^ b as u64).wrapping_mul(0x100000001b3);
        }
    }
    let dir = std::env::temp_dir().join(format!("temper-std-{hash:016x}"));
    for (path, text) in &files {
        let file = dir.join(path);
        if file.exists() {
            continue;
        }
        if let Some(parent) = file.parent() {
            let _ = std::fs::create_dir_all(parent);
        }
        if std::fs::write(&file, text).is_ok() {
            if let Ok(meta) = std::fs::metadata(&file) {
                let mut permissions = meta.permissions();
                permissions.set_readonly(true);
                let _ = std::fs::set_permissions(&file, permissions);
            }
        }
    }
    dir
}

/// A span in a file of an analysis, as the file's path and an LSP range.
fn place(
    a: &Analysis,
    file: FileId,
    span: temper_syntax::tree::Span,
) -> Option<(String, lsp::Range)> {
    let f = a.settled.library.files.get(file.0 as usize)?;
    Some((
        f.path.clone(),
        range(f.parsed.source(), span.start, span.end),
    ))
}

/// An outline's entry as an LSP `DocumentSymbol`.
// `deprecated` is a field LSP keeps for older clients; it stays unset.
#[allow(deprecated)]
fn doc_symbol(source: &str, s: &temper_analysis::DocSymbol) -> lsp::DocumentSymbol {
    use lsp::SymbolKind as K;
    let kind = match s.kind {
        DeclKind::Class => K::CLASS,
        DeclKind::Method => K::METHOD,
        DeclKind::Getter | DeclKind::Setter => K::PROPERTY,
        DeclKind::Field => K::FIELD,
        DeclKind::Constructor => K::CONSTRUCTOR,
        DeclKind::Interface => K::INTERFACE,
        DeclKind::Function => K::FUNCTION,
        DeclKind::Let | DeclKind::Var | DeclKind::Parameter | DeclKind::Builtin => K::VARIABLE,
        DeclKind::TypeParameter => K::TYPE_PARAMETER,
        DeclKind::Namespace => K::NAMESPACE,
    };
    lsp::DocumentSymbol {
        name: s.name.clone(),
        detail: s.detail.clone(),
        kind,
        tags: None,
        deprecated: None,
        range: range(source, s.span.start, s.span.end),
        selection_range: range(source, s.selection.start, s.selection.end),
        children: Some(s.children.iter().map(|c| doc_symbol(source, c)).collect()),
    }
}

/// What the server can do, for `initialize`.
fn initialize_result() -> lsp::InitializeResult {
    lsp::InitializeResult {
        capabilities: lsp::ServerCapabilities {
            text_document_sync: Some(lsp::TextDocumentSyncCapability::Options(
                lsp::TextDocumentSyncOptions {
                    open_close: Some(true),
                    change: Some(lsp::TextDocumentSyncKind::INCREMENTAL),
                    ..Default::default()
                },
            )),
            hover_provider: Some(lsp::HoverProviderCapability::Simple(true)),
            definition_provider: Some(lsp::OneOf::Left(true)),
            completion_provider: Some(lsp::CompletionOptions {
                trigger_characters: Some(vec![".".to_string()]),
                ..Default::default()
            }),
            references_provider: Some(lsp::OneOf::Left(true)),
            rename_provider: Some(lsp::OneOf::Right(lsp::RenameOptions {
                prepare_provider: Some(true),
                work_done_progress_options: Default::default(),
            })),
            document_symbol_provider: Some(lsp::OneOf::Left(true)),
            document_formatting_provider: Some(lsp::OneOf::Left(true)),
            document_range_formatting_provider: Some(lsp::OneOf::Left(true)),
            signature_help_provider: Some(lsp::SignatureHelpOptions {
                trigger_characters: Some(vec!["(".to_string(), ",".to_string()]),
                ..Default::default()
            }),
            ..Default::default()
        },
        server_info: Some(lsp::ServerInfo {
            name: "temper".to_string(),
            version: None,
        }),
    }
}

fn error_response(id: Value, code: i32, message: &str) -> Value {
    json!({"jsonrpc": "2.0", "id": id, "error": {"code": code, "message": message}})
}

/// Hover's answer: a Markdown code block with what the name is and its
/// type, then its doc comment.
fn hover(a: &Analysis, file: FileId, offset: u32) -> Option<lsp::Hover> {
    let h = a.hover(file, offset)?;
    let source = a
        .settled
        .library
        .files
        .get(file.0 as usize)?
        .parsed
        .source();
    let mut value = format!("```temper\n{}\n```", h.headline());
    if let Some(doc) = &h.doc {
        value.push_str("\n\n");
        value.push_str(doc);
    }
    Some(lsp::Hover {
        contents: lsp::HoverContents::Markup(lsp::MarkupContent {
            kind: lsp::MarkupKind::Markdown,
            value,
        }),
        range: Some(range(source, h.span.start, h.span.end)),
    })
}

/// LSP's `CompletionItemKind` for a declaration's kind.
fn completion_kind(kind: DeclKind) -> lsp::CompletionItemKind {
    use lsp::CompletionItemKind as K;
    match kind {
        DeclKind::Method => K::METHOD,
        DeclKind::Function => K::FUNCTION,
        DeclKind::Constructor => K::CONSTRUCTOR,
        DeclKind::Field => K::FIELD,
        DeclKind::Let | DeclKind::Var | DeclKind::Parameter => K::VARIABLE,
        DeclKind::Class => K::CLASS,
        DeclKind::Interface => K::INTERFACE,
        DeclKind::Getter | DeclKind::Setter => K::PROPERTY,
        DeclKind::Builtin => K::VALUE,
        DeclKind::TypeParameter => K::TYPE_PARAMETER,
        DeclKind::Namespace => K::MODULE,
    }
}

/// A run of changed lines: the old text's lines `old` (from 0, the end
/// excluded) become `new_text`.
#[derive(Debug, PartialEq, Eq)]
pub struct LineEdit {
    pub old: std::ops::Range<usize>,
    pub new_text: String,
}

/// The edits formatting `old` as `new` makes in the lines `wanted` (as a
/// range of line numbers): the [`pieces`] of the change within them, once
/// they're widened to take in whole every comment and string over
/// several lines that they touch, as those move as a unit.
pub fn range_edits(old: &str, new: &str, kind: SourceKind, wanted: Range<usize>) -> Vec<LineEdit> {
    let tokens = token_lines(old, kind);
    // Each comment's lines, and each string's, nested ones too.
    let mut spans = Vec::new();
    let mut opens = Vec::new();
    for (t, lines) in &tokens {
        match t.kind {
            TokenKind::Comment => spans.push(lines.clone()),
            TokenKind::LeftDelimiter => opens.push(lines.start),
            TokenKind::RightDelimiter => {
                if let Some(start) = opens.pop() {
                    spans.push(start..lines.end);
                }
            }
            _ => {}
        }
    }
    spans.retain(|s| s.len() > 1);
    // Overlapping spans merged, so taking in one can't bring in another.
    spans.sort_by_key(|s| s.start);
    let mut merged: Vec<Range<usize>> = Vec::new();
    for s in spans {
        match merged.last_mut() {
            Some(last) if s.start < last.end => last.end = last.end.max(s.end),
            _ => merged.push(s),
        }
    }
    let mut wanted = wanted;
    for s in &merged {
        if s.start < wanted.end && wanted.start < s.end {
            wanted = wanted.start.min(s.start)..wanted.end.max(s.end);
        }
    }
    (pieces(old, new, &tokens, &token_lines(new, kind)).into_iter())
        .filter(|e| wanted.start <= e.old.start && e.old.end <= wanted.end)
        .collect()
}

/// `old` with `edits` made, as runs of its lines in order.
pub fn apply_edits(old: &str, edits: &[LineEdit]) -> String {
    let mut lines: Vec<&str> = old.split_inclusive('\n').collect();
    for e in edits.iter().rev() {
        lines.splice(e.old.clone(), [e.new_text.as_str()]);
    }
    lines.concat()
}

/// The runs of lines that differ between `old` and `new`, its formatted
/// text, so an editor's cursor and folds stay where nothing changed: the
/// [`pieces`] of the change, those next to each other joined. A line's
/// break counts as part of it.
pub fn line_edits(old: &str, new: &str, kind: SourceKind) -> Vec<LineEdit> {
    let mut edits: Vec<LineEdit> = Vec::new();
    for piece in pieces(old, new, &token_lines(old, kind), &token_lines(new, kind)) {
        match edits.last_mut() {
            Some(last) if last.old.end == piece.old.start => {
                last.old.end = piece.old.end;
                last.new_text += &piece.new_text;
            }
            _ => edits.push(piece),
        }
    }
    edits
}

/// Each token of `text` with its lines (from 0, the end excluded), space
/// aside. A token's last line is its last character's (a line comment's
/// ends with its line break), or an empty one's its line (a multi-quoted
/// string's close quote is at the start of the line after its last).
fn token_lines(text: &str, kind: SourceKind) -> Vec<(Token, Range<usize>)> {
    let breaks: Vec<usize> = (text.match_indices('\n')).map(|(i, _)| i).collect();
    let line = |at: u32| breaks.partition_point(|&b| b < at as usize);
    (lex(text, kind).into_iter())
        .filter(|t| t.kind != TokenKind::Space)
        .map(|t| {
            let lines = line(t.start)..line(t.end.max(t.start + 1) - 1) + 1;
            (t, lines)
        })
        .collect()
}

/// The smallest pieces in which `old` and `new` differ, each some lines
/// of `old` and those of `new` that hold the same tokens (`old_tokens`
/// and `new_tokens`, by [`token_lines`]), as formatting, which changes only
/// space, keeps them: a line respaced, lines joined or split, a comment
/// moved; and between those, blank lines respaced, removed or added.
/// Texts whose tokens differ in number (no formatting's) are one piece,
/// their lines that differ.
fn pieces(
    old: &str,
    new: &str,
    old_tokens: &[(Token, Range<usize>)],
    new_tokens: &[(Token, Range<usize>)],
) -> Vec<LineEdit> {
    let a: Vec<&str> = old.split_inclusive('\n').collect();
    let b: Vec<&str> = new.split_inclusive('\n').collect();
    let real = |tokens: &[(Token, Range<usize>)]| -> Vec<Range<usize>> {
        (tokens.iter())
            .filter(|(t, _)| t.synthetic.is_none())
            .map(|(_, lines)| lines.clone())
            .collect()
    };
    let (ta, tb) = (real(old_tokens), real(new_tokens));
    // Each piece's lines in `old` and in `new`.
    let mut pairs = Vec::new();
    if ta.len() == tb.len() {
        // Blank lines between pieces: respaced one for one, the rest
        // removed or added.
        let blanks = |pairs: &mut Vec<_>, old: Range<usize>, new: Range<usize>| {
            let n = old.len().min(new.len());
            for k in 0..n {
                pairs.push((
                    old.start + k..old.start + k + 1,
                    new.start + k..new.start + k + 1,
                ));
            }
            pairs.push((old.start + n..old.end, new.start + n..new.end));
        };
        // The next lines of each not in a piece yet, and the next token.
        let (mut i, mut j, mut k) = (0, 0, 0);
        while k < ta.len() {
            let (i0, j0) = (ta[k].start, tb[k].start);
            blanks(&mut pairs, i..i0, j..j0);
            // The tokens starting on the piece's lines on either side.
            (i, j) = (ta[k].end, tb[k].end);
            k += 1;
            while k < ta.len() && (ta[k].start < i || tb[k].start < j) {
                (i, j) = (i.max(ta[k].end), j.max(tb[k].end));
                k += 1;
            }
            pairs.push((i0..i, j0..j));
        }
        blanks(&mut pairs, i..a.len(), j..b.len());
    } else {
        let same = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
        let rest = (a[same..].iter().rev())
            .zip(b[same..].iter().rev())
            .take_while(|(x, y)| x == y)
            .count();
        pairs.push((same..a.len() - rest, same..b.len() - rest));
    }
    (pairs.into_iter())
        .filter(|(old, new)| a[old.clone()] != b[new.clone()])
        .map(|(old, new)| LineEdit {
            old,
            new_text: b[new].concat(),
        })
        .collect()
}

/// An LSP position: a line from 0 and a UTF-16 character in it.
pub fn position(source: &str, offset: u32) -> lsp::Position {
    let p = Position::of(source, offset as usize);
    lsp::Position::new((p.line - 1) as u32, (p.column - 1) as u32)
}

/// An LSP range for a span of bytes.
pub fn range(source: &str, start: u32, end: u32) -> lsp::Range {
    lsp::Range::new(position(source, start), position(source, end))
}

/// The byte offset of an LSP position, clamped to its line and the text.
pub fn offset_at(source: &str, line: u32, character: u32) -> u32 {
    let mut start = 0;
    for _ in 0..line {
        match source[start..].find('\n') {
            Some(i) => start += i + 1,
            None => return source.len() as u32,
        }
    }
    let end = source[start..]
        .find('\n')
        .map_or(source.len(), |i| start + i);
    let line_text = source[start..end].trim_end_matches('\r');
    (start + byte_offset(line_text, character as usize)) as u32
}

/// A `file:` URI's path, `/`-joined, with `%` escapes decoded; other
/// URIs as they are.
pub fn uri_to_path(uri: &str) -> String {
    let Some(rest) = uri.strip_prefix("file://") else {
        return uri.to_string();
    };
    // Skip an authority, as `file://host/path`; `localhost` is local.
    let rest = match rest.find('/') {
        Some(i) => &rest[i..],
        None => rest,
    };
    let mut bytes = Vec::with_capacity(rest.len());
    let raw = rest.as_bytes();
    let mut i = 0;
    while i < raw.len() {
        let hex = (raw[i] == b'%')
            .then(|| rest.get(i + 1..i + 3))
            .flatten()
            .and_then(|h| u8::from_str_radix(h, 16).ok());
        match hex {
            Some(b) => {
                bytes.push(b);
                i += 3;
            }
            None => {
                bytes.push(raw[i]);
                i += 1;
            }
        }
    }
    let path = String::from_utf8_lossy(&bytes).into_owned();
    // `/c:/x` on Windows is `C:/x`: the drive in upper case, as the
    // frontend keeps paths (VS Code sends it lower).
    let windows = path.len() > 2 && path.as_bytes()[2] == b':';
    let path = if windows {
        temper_frontend::project::upper_drive(&path[1..])
    } else {
        path
    };
    normalized(&path)
}

/// A path's `file:` URI, escaping what URIs must.
pub fn path_to_uri(path: &str) -> String {
    let path = path.replace('\\', "/");
    let mut uri = String::from("file://");
    if !path.starts_with('/') {
        uri.push('/');
    }
    for (i, b) in path.bytes().enumerate() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'.' | b'_' | b'~' | b'/' => {
                uri.push(b as char)
            }
            // A Windows drive's, as `c:`.
            b':' if i == 1 => uri.push(':'),
            _ => uri.push_str(&format!("%{b:02X}")),
        }
    }
    uri
}

/// A path without `.` and `..` parts or doubled `/`s.
fn normalized(path: &str) -> String {
    let mut parts: Vec<&str> = Vec::new();
    for part in path.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                parts.pop();
            }
            part => parts.push(part),
        }
    }
    let joined = parts.join("/");
    match path.starts_with('/') {
        true => format!("/{joined}"),
        false => joined,
    }
}

/// A path's directory.
fn parent(path: &str) -> String {
    match path.rfind('/') {
        Some(0) => "/".to_string(),
        Some(i) => path[..i].to_string(),
        None => ".".to_string(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn positions_in_utf16() {
        let source = "let a = \"😀\";\r\nlet b = a;\n";
        let b = source.find("b =").unwrap() as u32;
        assert_eq!(position(source, b), lsp::Position::new(1, 4));
        assert_eq!(offset_at(source, 1, 4), b);
        // After the emoji, two UTF-16 units.
        let after = source.find("\";").unwrap() as u32;
        assert_eq!(offset_at(source, 0, 11), after);
        // Clamped to the line, before its `\r`.
        assert_eq!(offset_at(source, 0, 99), source.find('\r').unwrap() as u32);
        assert_eq!(offset_at(source, 9, 0), source.len() as u32);
    }

    #[test]
    fn uris() {
        assert_eq!(
            uri_to_path("file:///home/a%20b/x.temper"),
            "/home/a b/x.temper"
        );
        assert_eq!(uri_to_path("file:///c%3A/x/../y.temper"), "C:/y.temper");
        assert_eq!(uri_to_path("file:///C:/y.temper"), "C:/y.temper");
        assert_eq!(
            path_to_uri("/home/a b/x.temper"),
            "file:///home/a%20b/x.temper"
        );
        assert_eq!(path_to_uri("c:/y.temper"), "file:///c:/y.temper");
        let odd = "/tmp/é#?.temper";
        assert_eq!(uri_to_path(&path_to_uri(odd)), odd);
    }

    #[test]
    fn incremental_changes() {
        let mut text = "let a = \"😀\";\nlet b = a;\n".to_string();
        let change = |range: Option<((u32, u32), (u32, u32))>, text: &str| {
            lsp::TextDocumentContentChangeEvent {
                range: range.map(|((l0, c0), (l1, c1))| {
                    lsp::Range::new(lsp::Position::new(l0, c0), lsp::Position::new(l1, c1))
                }),
                range_length: None,
                text: text.to_string(),
            }
        };
        // `b` to `bee`, then after the emoji's two UTF-16 units, and across
        // the line break.
        apply_change(&mut text, change(Some(((1, 4), (1, 5))), "bee"));
        apply_change(&mut text, change(Some(((0, 11), (0, 11))), "!"));
        assert_eq!(text, "let a = \"😀!\";\nlet bee = a;\n");
        apply_change(&mut text, change(Some(((0, 14), (1, 0))), " "));
        assert_eq!(text, "let a = \"😀!\"; let bee = a;\n");
        // Without a range, the whole text.
        apply_change(&mut text, change(None, "x"));
        assert_eq!(text, "x");
    }

    #[test]
    fn line_edits_are_runs_of_changed_lines() {
        // A line respaced, one split, and blank lines removed.
        let old = "a\nb\nc\n\n\nd\ne f\ng\n";
        let new = "a\n  b\nc\n\nd\ne\nf\ng\n";
        let edits = line_edits(old, new, SourceKind::Standalone);
        assert_eq!(
            edits,
            [
                LineEdit {
                    old: 1..2,
                    new_text: "  b\n".to_string()
                },
                LineEdit {
                    old: 4..5,
                    new_text: String::new()
                },
                LineEdit {
                    old: 6..7,
                    new_text: "e\nf\n".to_string()
                },
            ]
        );
        assert_eq!(apply_edits(old, &edits), new);
        // Insertions, deletions, a last line without a break, and nothing.
        for (old, new) in [
            ("a\nb\n", "a\nx\nb\n"),
            ("a\nx\nb\n", "a\nb\n"),
            ("a\nb", "a\nc"),
            ("", "a\n"),
            ("a\n", ""),
            ("x\ny\nz\n", "z\ny\nx\n"),
            ("same\n", "same\n"),
        ] {
            let edits = line_edits(old, new, SourceKind::Standalone);
            assert_eq!(apply_edits(old, &edits), new, "{old:?} to {new:?}");
        }
        // Random texts of a few distinct lines.
        let mut seed: u64 = 1;
        let mut text = || {
            let mut out = String::new();
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            for i in 0..(seed >> 60) {
                out.push_str(["a\n", "b\n", "c"][((seed >> (i * 2 + 20)) % 3) as usize]);
            }
            out
        };
        for _ in 0..500 {
            let (old, new) = (text(), text());
            assert_eq!(
                apply_edits(&old, &line_edits(&old, &new, SourceKind::Standalone)),
                new,
                "{old:?} to {new:?}"
            );
        }
    }

    #[test]
    fn frames_messages() {
        let mut out = Vec::new();
        write_message(&mut out, &json!({"a": "é"})).unwrap();
        let text = String::from_utf8(out.clone()).unwrap();
        assert!(text.starts_with("Content-Length: 10\r\n\r\n"), "{text}");
        let mut input = io::Cursor::new([out.clone(), out].concat());
        assert_eq!(
            read_message(&mut input).unwrap().as_deref(),
            Some(r#"{"a":"é"}"#)
        );
        assert_eq!(
            read_message(&mut input).unwrap().as_deref(),
            Some(r#"{"a":"é"}"#)
        );
        assert_eq!(read_message(&mut input).unwrap(), None);
    }
}
