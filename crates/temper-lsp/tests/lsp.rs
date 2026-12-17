//! The language server, driven as an editor drives `temper lsp`: a
//! scripted JSON-RPC session over a stream, on a library folder with a
//! `config.temper.md` and two files.

use serde_json::{Value as Json, json};
use std::io::BufReader;
use std::net::{TcpListener, TcpStream};
use std::path::{Path, PathBuf};
use std::thread::JoinHandle;
use temper_lsp::{path_to_uri, read_message, write_message};

struct Client {
    /// The server, whose result is its exit code.
    server: JoinHandle<u8>,
    input: TcpStream,
    output: BufReader<TcpStream>,
    next: u32,
    /// Notifications that came while waiting for a response.
    notes: Vec<Json>,
}

impl Client {
    /// The server on a thread, with as much stack as `temper` gives
    /// it, over a loopback socket, as an editor's pipes.
    fn start() -> Client {
        Client::start_with_hook(None)
    }

    /// [`Client::start`], with the server's hidden panic hook
    /// ([`temper_lsp::serve_with_hook`]).
    fn start_with_hook(panic_on: Option<&str>) -> Client {
        let panic_on = panic_on.map(String::from);
        let listener = TcpListener::bind("127.0.0.1:0").unwrap();
        let input = TcpStream::connect(listener.local_addr().unwrap()).unwrap();
        let (stream, _) = listener.accept().unwrap();
        // Without Nagle's delay, which pipes don't have, so timings match
        // an editor's.
        input.set_nodelay(true).unwrap();
        stream.set_nodelay(true).unwrap();
        let reader = stream.try_clone().unwrap();
        let server = std::thread::Builder::new()
            .stack_size(64 << 20)
            .spawn(move || {
                let classes = temper_frontend::config::Classes {
                    types: vec![&TOY_CONFIG],
                    elsewhere: Vec::new(),
                };
                temper_lsp::serve_with_hook(reader, stream, None, classes, panic_on)
            })
            .unwrap();
        let output = BufReader::new(input.try_clone().unwrap());
        Client {
            server,
            input,
            output,
            next: 1,
            notes: Vec::new(),
        }
    }

    fn send(&mut self, message: Json) {
        write_message(&mut self.input, &message).unwrap();
    }

    fn notify(&mut self, method: &str, params: Json) {
        self.send(json!({"jsonrpc": "2.0", "method": method, "params": params}));
    }

    /// Sends a request and gives its response's `result`, or panics with
    /// its error.
    fn request(&mut self, method: &str, params: Json) -> Json {
        match self.respond(method, params) {
            Ok(result) => result,
            Err(error) => panic!("{method}: {error}"),
        }
    }

    /// Sends a request and gives its response's `result` or `error`.
    fn respond(&mut self, method: &str, params: Json) -> Result<Json, Json> {
        let id = self.next;
        self.next += 1;
        self.send(json!({"jsonrpc": "2.0", "id": id, "method": method, "params": params}));
        loop {
            let message = self.receive();
            if message.get("id") == Some(&json!(id)) {
                if let Some(error) = message.get("error") {
                    return Err(error.clone());
                }
                return Ok(message.get("result").cloned().unwrap_or(Json::Null));
            }
            self.notes.push(message);
        }
    }

    fn receive(&mut self) -> Json {
        let text = read_message(&mut self.output).unwrap().expect("a message");
        serde_json::from_str(&text).unwrap()
    }

    /// The next diagnostics published for a URI, kept or waited for.
    fn diagnostics(&mut self, uri: &str) -> Vec<Json> {
        loop {
            let found = self.notes.iter().position(|n| {
                n.get("method").and_then(Json::as_str) == Some("textDocument/publishDiagnostics")
                    && at_path(n, &["params", "uri"]).and_then(Json::as_str) == Some(uri)
            });
            if let Some(i) = found {
                let note = self.notes.remove(i);
                let list = at_path(&note, &["params", "diagnostics"]).and_then(Json::as_array);
                return list.cloned().unwrap_or_default();
            }
            let message = self.receive();
            self.notes.push(message);
        }
    }

    fn finish(mut self) -> i32 {
        assert_eq!(self.request("shutdown", Json::Null), Json::Null);
        self.notify("exit", Json::Null);
        self.server.join().unwrap().into()
    }
}

/// A library in a fresh directory: its config and files, by name.
fn library(test: &str, files: &[(&str, &str)]) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("tempest-lsp-{}-{test}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("config.temper.md"), "# Shapes\n").unwrap();
    for (name, text) in files {
        std::fs::write(dir.join(name), text).unwrap();
    }
    dir
}

fn uri(dir: &Path, name: &str) -> String {
    path_to_uri(&dir.join(name).to_string_lossy())
}

fn doc(uri: &str) -> Json {
    json!({"uri": uri})
}

/// `textDocument` and `position` params.
fn at(uri: &str, line: u32, character: u32) -> Json {
    json!({"textDocument": doc(uri), "position": {"line": line, "character": character}})
}

/// The value at a path of object keys.
fn at_path<'a>(value: &'a Json, path: &[&str]) -> Option<&'a Json> {
    path.iter().try_fold(value, |v, key| v.get(key))
}

fn open(client: &mut Client, uri: &str, text: &str) {
    client.notify(
        "textDocument/didOpen",
        json!({"textDocument": {"uri": uri, "languageId": "temper", "version": 1, "text": text}}),
    );
}

fn change(client: &mut Client, uri: &str, version: u32, text: &str) {
    client.notify(
        "textDocument/didChange",
        json!({
            "textDocument": {"uri": uri, "version": version},
            "contentChanges": [{"text": text}],
        }),
    );
}

/// An incremental change: replaces a range on one line.
fn edit(client: &mut Client, uri: &str, version: u32, line: u32, from: u32, to: u32, text: &str) {
    let range = json!({
        "start": {"line": line, "character": from},
        "end": {"line": line, "character": to},
    });
    client.notify(
        "textDocument/didChange",
        json!({
            "textDocument": {"uri": uri, "version": version},
            "contentChanges": [{"range": range, "text": text}],
        }),
    );
}

fn str_at<'a>(value: &'a Json, path: &[&str]) -> &'a str {
    at_path(value, path)
        .and_then(Json::as_str)
        .unwrap_or_else(|| panic!("{path:?} in {value}"))
}

fn num_at(value: &Json, path: &[&str]) -> u32 {
    at_path(value, path)
        .and_then(Json::as_u64)
        .map(|n| n as u32)
        .unwrap_or_else(|| panic!("{path:?} in {value}"))
}

/// A config class, as a backend gives the server one.
const TOY_CONFIG: temper_tmpl::ConfigType = temper_tmpl::ConfigType {
    key: "toy",
    class: "ToyConfig",
    source: "export class ToyConfig(public name: String? = null) {}\n",
    properties: &[temper_tmpl::Property {
        name: "name",
        doc: "The toy's name.",
        kind: temper_tmpl::ConfigKind::String {
            form: "anything",
            valid: |_| true,
        },
    }],
    std: &[],
    names: temper_tmpl::no_names,
    runtime: &[],
};

const SHAPES: &str = "/** A square's area. */
export let area(side: Int): Int { side * side }
";

#[test]
fn a_session() {
    let dir = library(
        "session",
        &[
            ("shapes.temper", SHAPES),
            ("use.temper", "let a = area(3);\n"),
        ],
    );
    let (shapes, uses) = (uri(&dir, "shapes.temper"), uri(&dir, "use.temper"));
    let mut client = Client::start();
    let init = client.request("initialize", json!({"processId": null, "capabilities": {}}));
    // Incremental sync.
    assert_eq!(
        num_at(&init, &["capabilities", "textDocumentSync", "change"]),
        2
    );
    assert_eq!(
        at_path(&init, &["capabilities", "hoverProvider"]),
        Some(&json!(true))
    );
    client.notify("initialized", json!({}));

    // Unsaved text with an error, in a file of the library.
    let text = "let a = area(3);\nlet b: String = a;\n";
    open(&mut client, &uses, text);
    let found = client.diagnostics(&uses);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(num_at(&found[0], &["range", "start", "line"]), 1);
    assert_eq!(num_at(&found[0], &["severity"]), 1);
    // Fixed, as typed: no problems.
    change(&mut client, &uses, 2, "let a = area(3);\nlet b: Int = a;\n");
    assert_eq!(client.diagnostics(&uses), Vec::<Json>::new());
    // Incremental edits: `Int` to `String` and back, as ranges.
    edit(&mut client, &uses, 3, 1, 7, 10, "String");
    assert_eq!(client.diagnostics(&uses).len(), 1);
    edit(&mut client, &uses, 4, 1, 7, 13, "Int");
    assert_eq!(client.diagnostics(&uses), Vec::<Json>::new());
    // An unnecessary type check is a hint (severity 4), not a warning.
    change(
        &mut client,
        &uses,
        5,
        "let a = area(3);\nlet b = a is Int;\n",
    );
    let found = client.diagnostics(&uses);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(num_at(&found[0], &["severity"]), 4);
    change(&mut client, &uses, 6, "let a = area(3);\nlet b: Int = a;\n");
    assert_eq!(client.diagnostics(&uses), Vec::<Json>::new());

    // Hover on `area`, declared in the other file.
    let hover = client.request("textDocument/hover", at(&uses, 0, 9));
    let value = str_at(&hover, &["contents", "value"]);
    assert!(
        value.contains("function area(side: Int32): Int32"),
        "{value}"
    );
    assert!(value.contains("A square's area."), "{value}");
    assert_eq!(num_at(&hover, &["range", "start", "character"]), 8);
    assert_eq!(num_at(&hover, &["range", "end", "character"]), 12);

    // Its definition, in the other file.
    let def = client.request("textDocument/definition", at(&uses, 0, 9));
    assert_eq!(str_at(&def, &["uri"]), shapes);
    assert_eq!(num_at(&def, &["range", "start", "line"]), 1);
    assert_eq!(num_at(&def, &["range", "start", "character"]), 11);

    // Completion at the start of the second line.
    let items = client.request("textDocument/completion", at(&uses, 1, 0));
    let labels: Vec<&str> = (items.as_array().unwrap().iter())
        .map(|i| str_at(i, &["label"]))
        .collect();
    assert!(
        labels.contains(&"area") && labels.contains(&"a"),
        "{labels:?}"
    );

    // References across both files, with the declaration.
    let mut params = at(&uses, 0, 9);
    params["context"] = json!({"includeDeclaration": true});
    let refs = client.request("textDocument/references", params);
    let uris: Vec<&str> = (refs.as_array().unwrap().iter())
        .map(|r| str_at(r, &["uri"]))
        .collect();
    assert_eq!(uris, [shapes.as_str(), uses.as_str()]);

    // Rename, checked first, across both files.
    let prepared = client.request("textDocument/prepareRename", at(&uses, 0, 9));
    assert_eq!(str_at(&prepared, &["placeholder"]), "area");
    let mut params = at(&uses, 0, 9);
    params["newName"] = json!("squared");
    let edit = client.request("textDocument/rename", params);
    for file in [&shapes, &uses] {
        let edits = at_path(&edit, &["changes", file.as_str()]).and_then(Json::as_array);
        let edits = edits.unwrap_or_else(|| panic!("{file} in {edit}"));
        assert_eq!(edits.len(), 1, "{edit}");
        assert_eq!(str_at(&edits[0], &["newText"]), "squared");
    }
    // Builtins can't be renamed.
    client.send(json!({
        "jsonrpc": "2.0",
        "id": 50,
        "method": "textDocument/prepareRename",
        "params": at(&shapes, 1, 23),
    }));
    let reply = loop {
        let m = client.receive();
        if m.get("id") == Some(&json!(50)) {
            break m;
        }
    };
    let why = at_path(&reply, &["error", "message"])
        .and_then(Json::as_str)
        .unwrap_or("");
    assert!(why.contains("builtin"), "{reply}");

    // The other file's outline.
    let symbols = client.request(
        "textDocument/documentSymbol",
        json!({"textDocument": doc(&shapes)}),
    );
    let first = &symbols.as_array().unwrap()[0];
    assert_eq!(str_at(first, &["name"]), "area");
    assert_eq!(num_at(first, &["kind"]), 12);
    assert_eq!(num_at(first, &["selectionRange", "start", "character"]), 11);

    // Signature help, typing a call's second line.
    change(
        &mut client,
        &uses,
        7,
        "let a = area(3);
let b: Int = area(",
    );
    let help = client.request("textDocument/signatureHelp", at(&uses, 1, 18));
    let signature = &help.get("signatures").and_then(Json::as_array).unwrap()[0];
    assert_eq!(str_at(signature, &["label"]), "area(side: Int32): Int32");
    assert_eq!(num_at(&help, &["activeParameter"]), 0);
    assert_eq!(str_at(signature, &["documentation"]), "A square's area.");

    // Unknown requests fail, but the server goes on.
    let id = 99u32;
    client.send(json!({"jsonrpc": "2.0", "id": id, "method": "tempest/nothing"}));
    let reply = loop {
        let m = client.receive();
        if m.get("id") == Some(&json!(id)) {
            break m;
        }
    };
    assert_eq!(
        at_path(&reply, &["error", "code"]).and_then(Json::as_i64),
        Some(-32601)
    );
    assert_eq!(client.finish(), 0);
    let _ = std::fs::remove_dir_all(&dir);
}

/// A library's `config.temper.md` shows its problems as `temper build`
/// reports them, settled with the config classes the server was given:
/// here a property its class doesn't have, at the property's name, with
/// the one meant, and then a class it doesn't have. Fixed, as typed, it
/// has none.
#[test]
fn config_problems() {
    let dir = library("config", &[("a.temper", "export let a = 1;\n")]);
    let config = uri(&dir, "config.temper.md");
    let mut client = Client::start();
    client.request("initialize", json!({"capabilities": {}}));
    let text = "# Shapes\n\n    export let toy: ToyConfig = { nme: \"x\" };\n";
    open(&mut client, &config, text);
    let found = client.diagnostics(&config);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(
        str_at(&found[0], &["message"]),
        "ToyConfig has no property `nme`; did you mean `name`?"
    );
    assert_eq!(num_at(&found[0], &["severity"]), 1);
    assert_eq!(num_at(&found[0], &["range", "start", "line"]), 2);
    assert_eq!(num_at(&found[0], &["range", "start", "character"]), 34);
    assert_eq!(num_at(&found[0], &["range", "end", "character"]), 37);
    // A class the server doesn't have.
    change(
        &mut client,
        &config,
        2,
        "# Shapes\n\n    export let toy: ToyConfg = {};\n",
    );
    let found = client.diagnostics(&config);
    assert_eq!(found.len(), 1, "{found:?}");
    assert_eq!(
        str_at(&found[0], &["message"]),
        "ToyConfg has not been declared"
    );
    change(
        &mut client,
        &config,
        3,
        "# Shapes\n\n    export let toy: ToyConfig = { name: \"x\" };\n",
    );
    assert_eq!(client.diagnostics(&config), Vec::<Json>::new());
    assert_eq!(client.finish(), 0);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn utf16_positions_and_a_lone_file() {
    let dir = std::env::temp_dir().join(format!("tempest-lsp-{}-lone", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let file = uri(&dir, "lone.temper");
    let mut client = Client::start();
    client.request("initialize", json!({"capabilities": {}}));
    // Not saved, and no library around it: it stands alone.
    let text = "let s = \"😀\"; let t = s;\n";
    open(&mut client, &file, text);
    // `t`, after the emoji's two UTF-16 units: character 18.
    let hover = client.request("textDocument/hover", at(&file, 0, 18));
    let value = str_at(&hover, &["contents", "value"]);
    assert!(value.contains("let t: String"), "{value}");
    assert_eq!(num_at(&hover, &["range", "start", "character"]), 18);
    let def = client.request("textDocument/definition", at(&file, 0, 22));
    assert_eq!(num_at(&def, &["range", "start", "character"]), 4);
    assert_eq!(client.diagnostics(&file), Vec::<Json>::new());
    assert_eq!(client.finish(), 0);
    let _ = std::fs::remove_dir_all(&dir);
}

/// Hover on a value of a `@fun` interface shows its `apply`'s shape on a
/// line of its own in the code block.
#[test]
fn hover_shows_fun_interface_shape() {
    let dir = std::env::temp_dir().join(format!("tempest-lsp-{}-fun", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let file = uri(&dir, "fun.temper");
    let mut client = Client::start();
    client.request("initialize", json!({"capabilities": {}}));
    let text = "let keep(p: Predicate<Int>): Boolean { p(1) }\n";
    open(&mut client, &file, text);
    let hover = client.request("textDocument/hover", at(&file, 0, 9));
    let value = str_at(&hover, &["contents", "value"]);
    assert!(
        value.contains("\nPredicate<Int32> = fn (item: Int32): Boolean\n```"),
        "{value}"
    );
    assert_eq!(client.finish(), 0);
    let _ = std::fs::remove_dir_all(&dir);
}

/// An untyped `let f = fn (…) { … }` declares a function, as `let g(…)
/// { … }` does (F6 `literals-in-lets`): hover on a use shows the same,
/// doc comment and all, and definition goes to its name.
#[test]
fn hover_and_definition_of_let_of_literal() {
    let dir = std::env::temp_dir().join(format!("tempest-lsp-{}-letfn", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let file = uri(&dir, "letfn.temper");
    let mut client = Client::start();
    client.request("initialize", json!({"capabilities": {}}));
    let text = "/** Same. */\nlet f = fn (x: Int): Int { x };\n/** Same. */\nlet g(x: Int): Int { x }\n\
let a = f(1) + g(2);\n";
    open(&mut client, &file, text);
    let hover_f = client.request("textDocument/hover", at(&file, 4, 8));
    let hover_g = client.request("textDocument/hover", at(&file, 4, 15));
    let value_f = str_at(&hover_f, &["contents", "value"]);
    let value_g = str_at(&hover_g, &["contents", "value"]);
    assert!(value_f.contains("Same."), "{value_f}");
    assert_eq!(value_f.replace("f(", "g("), value_g);
    let def = client.request("textDocument/definition", at(&file, 4, 8));
    assert_eq!(num_at(&def, &["range", "start", "line"]), 1);
    assert_eq!(num_at(&def, &["range", "start", "character"]), 4);
    assert_eq!(client.diagnostics(&file), Vec::<Json>::new());
    assert_eq!(client.finish(), 0);
    let _ = std::fs::remove_dir_all(&dir);
}

/// A `.temper.md` file's prose documents what it declares: hover in
/// another file shows the paragraphs, from the one starting with the
/// name, as Kotlin Temper's convention has it.
#[test]
fn hover_shows_prose_docs() {
    let prose = "# Shapes\n\n`Area` is a square's area.\n\nSide times side.\n\n\
```temper\nexport let area(side: Int): Int { side * side }\n```\n";
    let dir = library(
        "prose",
        &[
            ("shapes.temper.md", prose),
            ("use.temper", "let a = area(3);\n"),
        ],
    );
    let uses = uri(&dir, "use.temper");
    let mut client = Client::start();
    client.request("initialize", json!({"capabilities": {}}));
    client.notify("initialized", json!({}));
    open(&mut client, &uses, "let a = area(3);\n");
    let hover = client.request("textDocument/hover", at(&uses, 0, 9));
    let value = str_at(&hover, &["contents", "value"]);
    assert!(
        value.ends_with("`Area` is a square's area.\n\nSide times side."),
        "{value}"
    );
    assert_eq!(client.finish(), 0);
    let _ = std::fs::remove_dir_all(&dir);
}

/// A panic, a bug in tempest, doesn't end the server: one in an analysis
/// becomes an "internal error" diagnostic, one in a request an error
/// response, and the next request is answered. The server's hidden hook
/// makes the panics.
#[test]
fn panics_become_internal_errors() {
    let dir = library("panics", &[("shapes.temper", SHAPES)]);
    let shapes = uri(&dir, "shapes.temper");
    let mut client = Client::start_with_hook(Some("BOOM"));
    client.request("initialize", json!({"capabilities": {}}));
    open(&mut client, &shapes, SHAPES);
    assert_eq!(client.diagnostics(&shapes), Vec::<Json>::new());
    // An analysis that panics: a hover, which analyzes the changed text
    // first, finds nothing, and the panic is an error on the document.
    change(&mut client, &shapes, 2, &format!("{SHAPES}// BOOM\n"));
    assert_eq!(
        client.request("textDocument/hover", at(&shapes, 1, 12)),
        Json::Null
    );
    let diagnostics = client.diagnostics(&shapes);
    assert_eq!(diagnostics.len(), 1, "{diagnostics:?}");
    let message = str_at(&diagnostics[0], &["message"]);
    assert!(
        message.starts_with("internal error (a bug in Temper) analyzing "),
        "{message}"
    );
    assert!(
        message.ends_with(": test hook: a document contains BOOM"),
        "{message}"
    );
    assert_eq!(num_at(&diagnostics[0], &["severity"]), 1);
    // A request that panics gets an internal error.
    let error = client.respond("tempest/testPanic", Json::Null).unwrap_err();
    assert_eq!(error.get("code"), Some(&json!(-32603)));
    let message = str_at(&error, &["message"]);
    assert_eq!(
        message,
        "internal error (a bug in Temper) in tempest/testPanic: test hook: tempest/testPanic"
    );
    // And the server goes on: the text fixed, a hover answers.
    change(&mut client, &shapes, 3, SHAPES);
    let hover = client.request("textDocument/hover", at(&shapes, 1, 12));
    let value = str_at(&hover, &["contents", "value"]);
    assert!(value.contains("area"), "{value}");
    assert_eq!(client.diagnostics(&shapes), Vec::<Json>::new());
    assert_eq!(client.finish(), 0);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn exit_without_shutdown_fails() {
    let mut client = Client::start();
    client.notify("exit", Json::Null);
    assert_eq!(client.server.join().unwrap(), 1);
}

#[test]
fn definition_into_std() {
    let dir = std::env::temp_dir().join(format!("tempest-lsp-{}-std", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let file = uri(&dir, "uses-std.temper");
    let mut client = Client::start();
    client.request("initialize", json!({"capabilities": {}}));
    open(
        &mut client,
        &file,
        "let { Regex } = import(\"std/regex\");\nlet r: Regex? = null;\n",
    );
    let def = client.request("textDocument/definition", at(&file, 1, 8));
    let target = str_at(&def, &["uri"]);
    assert!(
        target.contains("temper-std-") && target.ends_with("regex.temper.md"),
        "{def}"
    );
    let path = temper_lsp::uri_to_path(target);
    let text = std::fs::read_to_string(&path).unwrap();
    let line = num_at(&def, &["range", "start", "line"]) as usize;
    assert!(text.lines().nth(line).unwrap().contains("Regex"), "{def}");
    assert_eq!(client.finish(), 0);
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn definition_and_hover_into_core() {
    let dir = std::env::temp_dir().join(format!("tempest-lsp-{}-core", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let file = uri(&dir, "uses-core.temper");
    let mut client = Client::start();
    client.request("initialize", json!({"capabilities": {}}));
    let text = [
        "let names: ListBuilder<String> = new ListBuilder<String>();",
        "names.add(\"a\");",
        "let frozen: List<String> = names.toList();",
        "let blank = \"\".isEmpty;",
        "ignore(frozen.length);",
        "console.log(\"hi\");",
        "let shout(s: String): Int { 1 }",
        "if (blank) { panic(); }",
        "let yes = true;",
        "let sum = 1 + 2;",
        "",
    ];
    open(&mut client, &file, &text.join("\n"));
    // Each name's place in core, as the line there, and its hover.
    let mut core_line = |line: u32, character: u32| {
        let def = client.request("textDocument/definition", at(&file, line, character));
        let target = str_at(&def, &["uri"]).to_string();
        assert!(target.contains("temper-std-"), "{def}");
        let file = target.rsplit('/').next().unwrap();
        let listed = temper_frontend::corelib::SOURCES
            .iter()
            .any(|(p, _)| *p == file);
        assert!(target.contains("/core/") && listed, "{def}");
        let path = temper_lsp::uri_to_path(&target);
        let readonly = std::fs::metadata(&path).unwrap().permissions().readonly();
        assert!(readonly, "{path}");
        let core = std::fs::read_to_string(&path).unwrap();
        let start = num_at(&def, &["range", "start", "character"]) as usize;
        let line = num_at(&def, &["range", "start", "line"]) as usize;
        let shown = core.lines().nth(line).unwrap();
        (shown.trim().to_string(), shown[start..].to_string())
    };
    // `String`, a builtin type.
    let (line, name) = core_line(0, 24);
    assert!(line.starts_with("export class String "), "{line}");
    assert!(name.starts_with("String "), "{name}");
    // `add` on a `ListBuilder<String>`.
    let (line, _) = core_line(1, 7);
    assert!(line.starts_with("public add(newValue: T"), "{line}");
    // `isEmpty` on a string, `ignore`, `length` on a `List<String>`, and
    // `console.log`.
    let (line, _) = core_line(3, 17);
    assert!(
        line.starts_with("public get isEmpty(): Boolean { this"),
        "{line}"
    );
    let (line, _) = core_line(4, 2);
    assert!(line.starts_with("export let ignore("), "{line}");
    let (line, _) = core_line(4, 16);
    assert_eq!(line, "public get length(): Int;");
    let (line, _) = core_line(5, 9);
    assert_eq!(line, "public log(message: String): Void;");
    // A parameter's type.
    let (line, _) = core_line(6, 13);
    assert!(line.starts_with("export class String "), "{line}");
    // Builtins that only bodiless `@connected` declarations document: a
    // macro, a function, and a value, quoted.
    let (line, name) = core_line(7, 0);
    assert_eq!((line.as_str(), name.as_str()), ("export let if;", "if;"));
    let (line, _) = core_line(7, 13);
    assert_eq!(line, "export let panic;");
    let (line, name) = core_line(8, 10);
    assert_eq!(
        (line.as_str(), name.as_str()),
        ("export let nym`true`;", "nym`true`;")
    );
    // Nothing for an operator, which core doesn't declare.
    let def = client.request("textDocument/definition", at(&file, 9, 12));
    assert_eq!(def, Json::Null);
    // Hover shows core's doc comment after the signature.
    let hover = client.request("textDocument/hover", at(&file, 1, 7));
    let value = str_at(&hover, &["contents", "value"]);
    assert_eq!(
        value,
        "```temper\nmethod add(newValue: String, at?: Int32): Void\n```\n\n\
         Panics for `at` less than 0 or greater than `length`."
    );
    let hover = client.request("textDocument/hover", at(&file, 4, 16));
    let value = str_at(&hover, &["contents", "value"]);
    assert!(value.contains("\n\nThe *length* of a listed"), "{value}");
    let hover = client.request("textDocument/hover", at(&file, 2, 13));
    let value = str_at(&hover, &["contents", "value"]);
    assert!(value.contains("*List* is a random-access"), "{value}");
    // A parameter's type and a result type, with core's docs.
    let hover = client.request("textDocument/hover", at(&file, 6, 13));
    let value = str_at(&hover, &["contents", "value"]);
    assert!(
        value.starts_with("```temper\nbuiltin String\n```\n\n*String* is"),
        "{value}"
    );
    let hover = client.request("textDocument/hover", at(&file, 6, 22));
    let value = str_at(&hover, &["contents", "value"]);
    assert!(
        value.starts_with("```temper\nbuiltin Int: Int32\n```\n\n*Int32*"),
        "{value}"
    );
    // Their hovers, an operator's, and `console.log`'s.
    let mut hover = |line: u32, character: u32| {
        let hover = client.request("textDocument/hover", at(&file, line, character));
        str_at(&hover, &["contents", "value"]).to_string()
    };
    let value = hover(7, 0);
    assert!(
        value.starts_with("```temper\nbuiltin if\n```\n\n`if (condition)"),
        "{value}"
    );
    let value = hover(7, 13);
    assert!(
        value.starts_with("```temper\nbuiltin panic\n```\n\n`panic` immediately panics"),
        "{value}"
    );
    let value = hover(8, 10);
    assert!(
        value.starts_with("```temper\nbuiltin true: Boolean\n```\n\n`true` is the true value"),
        "{value}"
    );
    let value = hover(9, 12);
    assert!(!value.contains(": ?"), "{value}");
    let value = hover(5, 9);
    assert!(
        value.starts_with("```temper\nmethod log(message: String): Void\n```\n\nLog a"),
        "{value}"
    );
    // Nothing for a local.
    let def = client.request("textDocument/definition", at(&file, 4, 9));
    assert!(
        str_at(&def, &["uri"]).ends_with("uses-core.temper"),
        "{def}"
    );
    assert_eq!(client.finish(), 0);
    let _ = std::fs::remove_dir_all(&dir);
}

/// Applies LSP text edits, as an editor does, to a text of whole lines.
fn apply_edits(text: &str, edits: &Json) -> String {
    let mut text = text.to_string();
    let mut edits = edits.as_array().unwrap().clone();
    edits.sort_by_key(|e| std::cmp::Reverse(num_at(e, &["range", "start", "line"])));
    for e in &edits {
        let change = lsp_types::TextDocumentContentChangeEvent {
            range: Some(serde_json::from_value(e["range"].clone()).unwrap()),
            range_length: None,
            text: str_at(e, &["newText"]).to_string(),
        };
        temper_lsp::apply_change(&mut text, change);
    }
    text
}

/// Formatting answers with edits of just the changed lines, for the whole
/// document or a range's lines, laying lists out by their line breaks and
/// trailing commas; a document that formatting refuses gets none, and no
/// error. One that doesn't parse gets no warning either, as its syntax
/// error is already a diagnostic; one refused for another reason (a lone
/// `\r`) gets a warning saying why, once for each version of the
/// document, so saving again doesn't nag.
#[test]
fn formatting() {
    let text =
        "let  x=1;\nlet y = 2;\nf( a ,\n  b );\ng(\n  a,\n  b);\nh(a, b,);\nlet z = x\n+ y;\n";
    let dir = library("formatting", &[("f.temper", text)]);
    let file = uri(&dir, "f.temper");
    let mut client = Client::start();
    client.request("initialize", json!({"capabilities": {}}));
    open(&mut client, &file, text);
    let options = json!({"tabSize": 2, "insertSpaces": true});
    let params = json!({"textDocument": doc(&file), "options": options});
    let edits = client.request("textDocument/formatting", params.clone());
    assert_eq!(edits.as_array().unwrap().len(), 4, "{edits}");
    assert_eq!(
        apply_edits(text, &edits),
        "let x = 1;\nlet y = 2;\nf(a, b);\ng(\n  a, b\n);\nh(\n  a,\n  b,\n);\nlet z = x\n  + y;\n"
    );
    // A range on the call's lines: only its edit.
    let range = json!({"start": {"line": 2, "character": 0}, "end": {"line": 4, "character": 0}});
    let ranged = client.request(
        "textDocument/rangeFormatting",
        json!({"textDocument": doc(&file), "range": range, "options": options}),
    );
    assert_eq!(
        apply_edits(text, &ranged),
        "let  x=1;\nlet y = 2;\nf(a, b);\ng(\n  a,\n  b);\nh(a, b,);\nlet z = x\n+ y;\n"
    );
    // Formatted, or not parsing: no edits, and no error.
    change(&mut client, &file, 2, "let x = 1;\n");
    assert_eq!(
        client.request("textDocument/formatting", params.clone()),
        json!([])
    );
    change(&mut client, &file, 3, "let f(x: Int {\n  x\n");
    assert_eq!(
        client.request("textDocument/formatting", params.clone()),
        json!([])
    );
    let warnings = |client: &mut Client| -> Vec<String> {
        let (shown, rest): (Vec<Json>, Vec<Json>) = client
            .notes
            .drain(..)
            .partition(|n| n.get("method").and_then(Json::as_str) == Some("window/showMessage"));
        client.notes = rest;
        (shown.iter())
            .inspect(|n| assert_eq!(num_at(n, &["params", "type"]), 2, "{n}"))
            .map(|n| str_at(n, &["params", "message"]).to_string())
            .collect()
    };
    // Not parsing: no warning, as the syntax error is a diagnostic.
    assert_eq!(warnings(&mut client), Vec::<String>::new());
    change(&mut client, &file, 4, "let a=1;\rlet b=2;\n");
    assert_eq!(
        client.request("textDocument/formatting", params.clone()),
        json!([])
    );
    let shown = warnings(&mut client);
    assert_eq!(shown.len(), 1, "{shown:?}");
    assert!(
        shown[0].contains("f.temper:") && shown[0].contains("carriage return"),
        "{shown:?}"
    );
    // The same version again: no second warning.
    client.request("textDocument/formatting", params.clone());
    assert_eq!(warnings(&mut client), Vec::<String>::new());
    assert_eq!(client.finish(), 0);
    let _ = std::fs::remove_dir_all(&dir);
}

/// After analysis, formatting reuses the document's parse, with the same
/// result, counted by the server's hidden test statistics.
#[test]
fn formatting_reuses_the_parse() {
    let text = "let  x=1;\n";
    let dir = library("formatting-reuse", &[("f.temper", text)]);
    let file = uri(&dir, "f.temper");
    let mut client = Client::start_with_hook(Some("no such marker"));
    client.request("initialize", json!({"capabilities": {}}));
    open(&mut client, &file, text);
    let params =
        json!({"textDocument": doc(&file), "options": {"tabSize": 2, "insertSpaces": true}});
    let reused = |client: &mut Client| {
        num_at(
            &client.request("tempest/testStats", Json::Null),
            &["formatParsesReused"],
        )
    };
    // Formatting may come before or after the first analysis.
    let before = client.request("textDocument/formatting", params.clone());
    client.request("textDocument/hover", at(&file, 0, 5));
    let analyzed = reused(&mut client);
    let after = client.request("textDocument/formatting", params.clone());
    assert_eq!(after, before);
    assert_eq!(reused(&mut client), analyzed + 1);
    // Changed since: parsed again.
    change(&mut client, &file, 2, "let  y=1;\n");
    client.request("textDocument/formatting", params);
    assert_eq!(reused(&mut client), analyzed + 1);
    assert_eq!(client.finish(), 0);
    let _ = std::fs::remove_dir_all(&dir);
}

/// Range formatting, as for VS Code's `formatOnSaveMode: "modifications"`:
/// edits stay within the range's lines. A range of whole lines, which
/// editors end at the next line's character 0, leaves that next line
/// alone; changed lines are formatted line by line, but lines joined or
/// split only if the range holds them all, and a comment or string over
/// several lines whole if the range holds any of it.
/// Markdown prose gets no edits; an edit to the end of a last line
/// without a line break ends at its UTF-16 length; CRLF lines keep their
/// line breaks; and a document that isn't open gets no edits.
#[test]
fn formatting_ranges_and_documents() {
    let lines = "let  a=1;\nlet c = 3;\nlet  b=2;\n";
    let three = "let  a=1;\nlet  b=2;\nlet  c=3;\n";
    let run = "f(a,\n  b,\n  c);\nlet y = 0;\nlet  z=1;\n";
    let many = "let  x=1;\n".repeat(600);
    let notes = "# Notes\n\nSome  prose.  \n\n    let a=1;\n";
    let wide = "let s = \"😀\";  ";
    let crlf = "let  x=1;\r\nlet y = 2;\r\n";
    // Block comments and a multi-quoted string that must move, each as a
    // unit, so a range with only some of their lines widens to them all.
    let comment = "let f(): Void {\n/*\n  a\n    b\n*/\n}\n";
    let comments = "if (a) {\n/* one\n   two\n     three\n*/\nx();\n}\n";
    let string = "if (a) {\nlet s = \"\"\"\n\"one\n  \"two\n;\nx();\n}\n";
    let dir = library(
        "formatting-ranges",
        &[
            ("lines.temper", lines),
            ("three.temper", three),
            ("run.temper", run),
            ("many.temper", &many),
            ("notes.temper.md", notes),
            ("wide.temper", wide),
            ("crlf.temper", crlf),
            ("comment.temper", comment),
            ("comments.temper", comments),
            ("string.temper", string),
        ],
    );
    let mut client = Client::start();
    client.request("initialize", json!({"capabilities": {}}));
    let options = json!({"tabSize": 2, "insertSpaces": true});
    let mut format = |name: &str, text: &str, range: Option<[u32; 4]>| {
        let file = uri(&dir, name);
        open(&mut client, &file, text);
        let edits = match range {
            None => client.request(
                "textDocument/formatting",
                json!({"textDocument": doc(&file), "options": options}),
            ),
            Some([l0, c0, l1, c1]) => client.request(
                "textDocument/rangeFormatting",
                json!({
                    "textDocument": doc(&file),
                    "range": {
                        "start": {"line": l0, "character": c0},
                        "end": {"line": l1, "character": c1},
                    },
                    "options": options,
                }),
            ),
        };
        (apply_edits(text, &edits), edits)
    };
    let (formatted, _) = format("lines.temper", lines, Some([0, 0, 2, 0]));
    assert_eq!(formatted, "let a = 1;\nlet c = 3;\nlet  b=2;\n");
    let (formatted, _) = format("lines.temper", lines, Some([0, 0, 2, 3]));
    assert_eq!(formatted, "let a = 1;\nlet c = 3;\nlet b = 2;\n");
    let (formatted, _) = format("three.temper", three, Some([1, 0, 1, 9]));
    assert_eq!(formatted, "let  a=1;\nlet b = 2;\nlet  c=3;\n");
    let (formatted, _) = format("three.temper", three, Some([1, 0, 3, 0]));
    assert_eq!(formatted, "let  a=1;\nlet b = 2;\nlet c = 3;\n");
    let (formatted, _) = format("run.temper", run, Some([1, 0, 1, 2]));
    assert_eq!(formatted, run);
    let (formatted, _) = format("run.temper", run, Some([0, 0, 3, 0]));
    assert_eq!(formatted, "f(a, b, c);\nlet y = 0;\nlet  z=1;\n");
    let (formatted, _) = format("many.temper", &many, Some([0, 0, 0, 3]));
    assert_eq!(
        formatted,
        "let x = 1;\n".to_string() + &"let  x=1;\n".repeat(599)
    );
    let (formatted, _) = format("many.temper", &many, Some([0, 0, 600, 0]));
    assert_eq!(formatted, "let x = 1;\n".repeat(600));
    let (formatted, _) = format("comment.temper", comment, Some([0, 0, 3, 0]));
    assert_eq!(
        formatted,
        "let f(): Void {\n  /*\n    a\n      b\n  */\n}\n"
    );
    let (formatted, _) = format("comments.temper", comments, Some([2, 0, 4, 0]));
    assert_eq!(
        formatted,
        "if (a) {\n  /* one\n     two\n       three\n  */\nx();\n}\n"
    );
    let (formatted, _) = format("string.temper", string, Some([3, 0, 3, 3]));
    assert_eq!(
        formatted,
        "if (a) {\n  let s = \"\"\"\n    \"one\n    \"two\n  ;\nx();\n}\n"
    );
    let (formatted, edits) = format("notes.temper.md", notes, None);
    assert_eq!(formatted, "# Notes\n\nSome  prose.  \n\n    let a = 1;\n");
    assert_eq!(edits.as_array().unwrap().len(), 1, "{edits}");
    let (_, edits) = format("wide.temper", wide, None);
    assert_eq!(
        edits,
        json!([{
            "range": {"start": {"line": 0, "character": 0}, "end": {"line": 0, "character": 15}},
            "newText": "let s = \"😀\";\n",
        }])
    );
    let (formatted, edits) = format("crlf.temper", crlf, None);
    assert_eq!(formatted, "let x = 1;\r\nlet y = 2;\r\n");
    assert_eq!(str_at(&edits[0], &["newText"]), "let x = 1;\r\n");
    let unopened = uri(&dir, "unopened.temper");
    assert_eq!(
        client.request(
            "textDocument/formatting",
            json!({"textDocument": doc(&unopened), "options": options}),
        ),
        json!([])
    );
    assert_eq!(client.finish(), 0);
    let _ = std::fs::remove_dir_all(&dir);
}

/// Times formatting the largest files in core and std through the server,
/// as format on save does: the request and its answer, in release (budget:
/// tens of milliseconds). Run with
/// `cargo test --release --test lsp format_speed -- --ignored --nocapture`.
#[test]
#[ignore]
fn format_speed() {
    let lib = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../lib");
    let mut files: Vec<PathBuf> = [
        "core/strings.temper.md",
        "std/json/json.temper.md",
        "std/regex/regex.temper.md",
    ]
    .iter()
    .map(|f| lib.join(f))
    .collect();
    files.retain(|f| f.exists());
    let dir = std::env::temp_dir().join(format!("tempest-lsp-{}-speed", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let mut client = Client::start();
    client.request("initialize", json!({"capabilities": {}}));
    for path in &files {
        let name = path.file_name().unwrap().to_string_lossy().to_string();
        let text = std::fs::read_to_string(path).unwrap();
        // As it is, and with every line indented one more space, a worst
        // case for the edits.
        let shifted: String = text.lines().flat_map(|l| [" ", l, "\n"]).collect();
        let shifted = if name.ends_with(".md") {
            &text
        } else {
            &shifted
        };
        let file = uri(&dir, &name);
        open(&mut client, &file, &text);
        let params =
            json!({"textDocument": doc(&file), "options": {"tabSize": 2, "insertSpaces": true}});
        // Analysis on opening, out of the way.
        client.request("textDocument/hover", at(&file, 0, 0));
        for (what, text) in [("as is", &text), ("shifted", shifted)] {
            change(&mut client, &file, 2, text);
            let mut times = Vec::new();
            for _ in 0..10 {
                let start = std::time::Instant::now();
                client.request("textDocument/formatting", params.clone());
                times.push(start.elapsed().as_secs_f64() * 1000.0);
            }
            times.sort_by(f64::total_cmp);
            println!(
                "{name} {what}: {} KiB, fastest {:.1} ms, median {:.1} ms",
                text.len() / 1024,
                times[0],
                times[times.len() / 2]
            );
        }
    }
    assert_eq!(client.finish(), 0);
    let _ = std::fs::remove_dir_all(&dir);
}

/// Opened from a definition, core's own (read-only) files navigate
/// within themselves and to each other: builtin types, members, aliases,
/// and locals.
#[test]
fn definition_and_hover_within_core() {
    let dir = std::env::temp_dir().join(format!("tempest-lsp-{}-in-core", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let file = uri(&dir, "uses-core.temper");
    let mut client = Client::start();
    client.request("initialize", json!({"capabilities": {}}));
    open(&mut client, &file, "let names: List<String> = [];\n");
    let def = client.request("textDocument/definition", at(&file, 0, 12));
    let core = str_at(&def, &["uri"]).to_string();
    assert!(core.ends_with("/core/lists.temper.md"), "{def}");
    // Core's files, each opened, by name, with its lines.
    let core_dir = core.rsplit_once('/').unwrap().0.to_string();
    let mut files = Vec::new();
    for (name, _) in temper_frontend::corelib::SOURCES {
        let uri = format!("{core_dir}/{name}");
        let text = std::fs::read_to_string(temper_lsp::uri_to_path(&uri)).unwrap();
        open(&mut client, &uri, &text);
        files.push((uri, text));
    }
    let lines = |uri: &str| -> Vec<&str> {
        let (_, text) = files.iter().find(|(u, _)| u == uri).unwrap();
        text.lines().collect()
    };
    // The place of `name` after `after` on the line starting with
    // `line`, in whichever of core's files has it.
    let find = |line: &str, after: &str, name: &str| -> (String, u32, u32) {
        for (uri, _) in &files {
            let lines = lines(uri);
            let Some(i) = (lines.iter()).position(|l| l.trim_start().starts_with(line)) else {
                continue;
            };
            let from = lines[i].find(after).unwrap() + after.len();
            let column = from + lines[i][from..].find(name).unwrap();
            return (uri.clone(), i as u32, column as u32);
        }
        panic!("no line {line}")
    };
    // The definition of what's at a place, as its file's name and its
    // line there, trimmed.
    let mut target = |(uri, line, character): (String, u32, u32)| {
        let def = client.request("textDocument/definition", at(&uri, line, character));
        let found = str_at(&def, &["uri"]);
        assert!(found.starts_with(&core_dir), "{def}");
        let line = num_at(&def, &["range", "start", "line"]) as usize;
        let name = found.rsplit('/').next().unwrap().to_string();
        (name, lines(found)[line].trim().to_string())
    };
    let reduce = "export let listedReduceFromIndex<";
    let append = "append(try String.fromCodePoint(cp));";
    // Builtin types, in a parameter, an `extends`, and a result type.
    let (file, listed) = target(find(reduce, "(", "Listed"));
    assert_eq!(file, "lists.temper.md");
    assert!(
        listed.starts_with("export sealed interface Listed<T>"),
        "{listed}"
    );
    let (_, listed) = target(find("export class List<", "extends ", "Listed"));
    assert!(
        listed.starts_with("export sealed interface Listed<T>"),
        "{listed}"
    );
    let (_, list) = target(find("public toList(): List<T> { this }", ":", "List"));
    assert!(list.starts_with("export class List<"), "{list}");
    // `Int`, an alias, in another of core's files.
    let (file, int) = target(find(reduce, "index: ", "Int"));
    assert_eq!(file, "numbers.temper.md");
    assert!(int.starts_with("export let Int = Int32"), "{int}");
    // `String`, a static member on it, and a method on `this`.
    let (file, string) = target(find(append, "(", "String"));
    assert_eq!(file, "strings.temper.md");
    assert!(string.starts_with("export class String "), "{string}");
    let (_, from) = target(find(append, ".", "fromCodePoint"));
    assert!(from.starts_with("public static fromCodePoint("), "{from}");
    let (_, method) = target(find(append, "", "append"));
    assert!(
        method.starts_with("public append(substring: String)"),
        "{method}"
    );
    // A member of a parameter, and a local.
    let (_, length) = target(find(
        "for (var i = index; i < listed.length;",
        ".",
        "length",
    ));
    assert_eq!(length, "public get length(): Int;");
    let (_, result) = target(find("result = try accumulate(result,", "", "result"));
    assert_eq!(result, "var result = initial;");
    // Hover shows core's declarations and docs.
    let mut hover = |(uri, line, character): (String, u32, u32)| {
        let hover = client.request("textDocument/hover", at(&uri, line, character));
        str_at(&hover, &["contents", "value"]).to_string()
    };
    let value = hover(find(reduce, "(", "Listed"));
    assert!(value.contains("*Listed* is an immutable view"), "{value}");
    let value = hover(find(append, ".", "fromCodePoint"));
    assert!(value.contains("fromCodePoint(codePoint: Int"), "{value}");
    // Core's own files analyze cleanly.
    for (uri, _) in &files {
        assert_eq!(client.diagnostics(uri), Vec::<Json>::new(), "{uri}");
    }
    assert_eq!(client.finish(), 0);
    let _ = std::fs::remove_dir_all(&dir);
}

/// Core's sources opened where they live in a checkout, `lib/core/`, as
/// one edits them, are core too: their bodiless `@connected` declarations
/// of builtins, as `export let if;`, declare nothing there, and their
/// classes named as builtins, as `AnyValue`, are those builtins, so each
/// analyzes cleanly, in a workspace at the checkout's root, as it is and
/// once edited, when it no longer matches the core built into the server,
/// as it doesn't for a server built from another version. A copy of one
/// alone, outside any library, is core while its text is; a lone file
/// can't otherwise claim to be core.
#[test]
fn core_source_in_a_checkout_is_core() {
    // Not canonicalized: on Windows that's a `\\?\` path, which no
    // editor sends, and whose URI's path isn't the checkout's.
    let repo = Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .unwrap();
    let mut client = Client::start();
    let root = path_to_uri(&repo.to_string_lossy());
    client.request("initialize", json!({"capabilities": {}, "rootUri": root}));
    let edit = |text: &str| format!("{text}\n    /** An edit. */\n    export let edited = 1;\n");
    for (name, _) in temper_frontend::corelib::SOURCES {
        let path = repo.join("lib/core").join(name);
        let core = path_to_uri(&path.to_string_lossy());
        let text = std::fs::read_to_string(&path).unwrap();
        open(&mut client, &core, &text);
        assert_eq!(client.diagnostics(&core), Vec::<Json>::new(), "{name}");
        change(&mut client, &core, 2, &edit(&text));
        assert_eq!(client.diagnostics(&core), Vec::<Json>::new(), "{name}");
    }
    // A lone copy of the file that documents builtins, as it is, and
    // edited. (A lone file sees no other file, so a lone copy of one that
    // names a sibling's declaration, as `numbers.temper.md` does
    // `Equatable`, reports it undeclared, as any lone file would.)
    let dir = std::env::temp_dir().join(format!("tempest-lsp-{}-lone-core", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    let (name, text) = (temper_frontend::corelib::SOURCES.iter())
        .find(|(name, _)| *name == "language.temper.md")
        .unwrap();
    std::fs::write(dir.join(name), text).unwrap();
    let lone = uri(&dir, name);
    open(&mut client, &lone, text);
    assert_eq!(client.diagnostics(&lone), Vec::<Json>::new());
    change(&mut client, &lone, 2, &edit(text));
    let shadows = (client.diagnostics(&lone).iter())
        .any(|d| str_at(d, &["message"]).contains("declared after a use that it would shadow"));
    assert!(shadows, "an edited lone copy isn't core");
    assert_eq!(client.finish(), 0);
    let _ = std::fs::remove_dir_all(&dir);
}
