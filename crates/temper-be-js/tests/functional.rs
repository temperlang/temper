//! The JS backend on Kotlin Temper's functional tests that tmpl's
//! translation covers so far, in `temper-funtests`'s
//! `cases/`, with the class and interface tests
//! (`temper_be_testkit::CLASSES`), and on the shared programs
//! (`crates/temper-be-testkit/programs/`), which cover operators,
//! jumps, module state, classes, and nullables beyond those tests, with
//! the nullable and `orelse` tests (`temper_be_testkit::NULLABLES`) and
//! the generics tests (`temper_be_testkit::GENERICS`), the function
//! values, defaults, and core's other types tests
//! (`temper_be_testkit::FUNCTIONS`, `DEFAULTS`, and `CORE_TYPES`), the
//! tests of a library's own connected functions and classes, with host
//! code in `_connected.js` (`temper_be_testkit::CONNECTED`, each as is and
//! under `--no-connected`, which tsc checks with the host code), those
//! of divisions that can't fail and maps (`temper_be_testkit::DIVISIONS`),
//! of labeled loops' jumps and classes declared in functions
//! (`temper_be_testkit::LOOPS_AND_CLASSES`), and of generators, `async`,
//! and `await`, as `function*`s (`temper_be_testkit::ASYNC`),
//! and this crate's own programs (`tests/programs/`): `hoisting`, for what
//! JS writes as statements before the expression they're in, and
//! `tree-shaking`, for what bundlers may drop.
//!
//! - `goldens`: each program's generated package, laid out as Kotlin's,
//!   with its root module's `.internal.js` matching the golden in
//!   `tests/goldens/`, named for the test's path (`algos-fibonacci.js`),
//!   and its other files, if it has more modules or tests, theirs, named
//!   for the path and the file (`modules.helpers.deep.internal.js`,
//!   `testing.test.testing.js`, `modules.package.json`). To accept new or
//!   changed output, run with `UPDATE_SNAPSHOTS=1` and review the diff.
//! - `source_maps`: each program's `.internal.js.map`, decoded and
//!   checked: none is empty; every mapping lands where it should (a
//!   `while` on a `while`, a function's or member's name on its source
//!   name, and code the compiler made, on what it's made for), in bounds
//!   and in column order; every statement (those the compiler made too)
//!   and declaration JS writes starts a mapping, and each function's,
//!   class's, interface's, and member's name a mapping with that name;
//!   and a block's statements are written in their order. Two maps
//!   (`MAP_GOLDENS`) are also goldens, `tests/goldens/NAME.map.txt`, a
//!   line per mapping with the generated and source text there, as
//!   readable examples, updated as `goldens` is.
//!   `map_checks_catch_broken_maps` shows the checks catch broken maps;
//!   `inherited_members_map_nowhere`, that an interface's copies of
//!   inherited members map nothing in the file they come from.
//! - `runs`: each generated package runs under Node (`node`, or `NODE`),
//!   against `@temperlang/core`
//!   (`crates/temper-be-js/runtime/temper-core`), and logs what the test expects
//!   of Kotlin's `js` backend; and TypeScript's checker (`tsc`, or `TSC`)
//!   finds no problems in it with `--checkJs --strict`, against
//!   declarations it generates from the runtime. Node's own source map
//!   support (`SourceMap` from `node:module`) reads each map to the same
//!   positions, in source files that exist; and with
//!   `--enable-source-maps`, an error thrown in generated code has a stack
//!   trace that points into its Temper source. A package that imports
//!   another (`imports-library`) finds it in `node_modules`, as it
//!   finds std's package, `@temperlang/std`. `node --check` parses tests
//!   files, and a test that runs as tests (`testing/asserts`) runs with
//!   Mocha (`mocha`, or `MOCHA`; its `xunit` reporter, where Kotlin's
//!   uses `mocha-junit-reporter`), its failures compared with its
//!   `expectedFailures`.
//!   Skipped, with a message,
//!   without Node, and its type check without `tsc`; with
//!   `TEMPER_REQUIRE_CHECKERS` set, as in CI, either missing fails it
//!   instead.
//! - `missing_host_code`: a connected class whose `_connected.js` is
//!   missing is `NotYet`, naming the file.
//! - `bundles_drop_unused`: esbuild (`esbuild`, or `ESBUILD`) bundles an
//!   app that imports one function of `tree-shaking` without the classes
//!   and values it doesn't use, keeping what has an effect as the library
//!   loads, and the bundle logs what the library and the app do. Skipped
//!   without Node or esbuild, as `runs` is.

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::{env, fs};
use temper_be_js::{JS, OutFile, translate, translate_with_source_maps};
use temper_be_testkit::{self as kit, Case, Goldens};
use temper_tmpl::source_map::{Segment, decode_mappings};
use temper_tmpl::{DeclId, DeclKind, Facts, NodeId, Program, Span};

fn cases() -> Vec<Case> {
    let tests = [
        &kit::CLASSES[..],
        &kit::NULLABLES[..],
        &kit::GENERICS[..],
        &kit::NAMES[..],
        &kit::FUNCTIONS[..],
        &kit::DEFAULTS[..],
        &kit::CORE_TYPES[..],
        &kit::CONNECTED[..],
        &kit::DIVISIONS[..],
        &kit::LOOPS_AND_CLASSES[..],
        &kit::TYPING[..],
        &kit::ANY_VALUES[..],
        &kit::CORE_CHECKS[..],
        &kit::ERRORS[..],
        &kit::TYPE_VALUES[..],
        &kit::ASYNC[..],
        &kit::TESTS[..],
        &kit::WITH_STD[..],
        &kit::NET[..],
    ]
    .concat();
    let mut cases = kit::cases_with("js", &kit::PROGRAMS, &tests);
    // This crate's own programs, in `tests/programs/`.
    cases.extend(OWN_PROGRAMS.iter().map(|name| own_program(name)));
    cases
}

/// This crate's own programs, in `tests/programs/`.
const OWN_PROGRAMS: &[&str] = &["hoisting", "tree-shaking"];

/// One of this crate's own programs, a library of one module.
fn own_program(name: &str) -> Case {
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/programs");
    let path = dir.join(format!("{name}.temper.md"));
    let text = fs::read_to_string(&path).unwrap();
    Case {
        key: name.into(),
        library: name.into(),
        expected: log_block(&text),
        sources: vec![(path.to_string_lossy().into_owned(), text)],
        dir,
        libraries: Vec::new(),
        host_files: Vec::new(),
        no_connected: false,
        tests: None,
        fails: false,
        panic: None,
        allowed_errors: Vec::new(),
    }
}

/// The lines of a program's one log block.
fn log_block(text: &str) -> Vec<String> {
    (text.lines())
        .skip_while(|l| !l.starts_with("```log"))
        .skip(1)
        .take_while(|l| !l.starts_with("```"))
        .map(str::to_string)
        .collect()
}

/// A case's generated files.
fn generate(case: &Case) -> Vec<OutFile> {
    translate(&kit::program_for(case, &JS.rules), &JS)
        .unwrap_or_else(|e| panic!("{}: {e}", case.key))
}

#[test]
fn goldens() {
    kit::with_stack(|| {
        let mut goldens = Goldens::new(env!("CARGO_MANIFEST_DIR"));
        for case in cases() {
            let files = generate(&case);
            let library = &case.library;
            let file = library.replace('-', "_");
            let paths: Vec<&str> = files.iter().map(|f| f.path.as_str()).collect();
            let root = format!("{library}/{file}.internal.js");
            assert_eq!(
                paths[..2],
                [
                    format!("{library}/package.json"),
                    format!("{library}/index.js"),
                ],
                "{}",
                case.key
            );
            assert!(paths.contains(&root.as_str()), "{}", case.key);
            assert!(files[0].text.contains("\"type\": \"module\""));
            let core = temper_tmpl::version::current();
            assert!(
                files[0]
                    .text
                    .contains(&format!("\"@temperlang/core\": \"{core}\""))
            );
            let single = files.len() == 4;
            if single {
                assert_eq!(files[1].text, format!("export * from \"./{file}.js\";\n"));
            } else {
                assert!(
                    files[1]
                        .text
                        .ends_with(&format!("export * from \"./{file}.js\";\n"))
                );
            }
            for f in &files {
                let rest = &f.path[library.len() + 1..];
                // Host code, copied as it is.
                let host = case.host_files.iter().any(|(path, _)| path == rest);
                let public = !host
                    && rest.ends_with(".js")
                    && !rest.ends_with(".internal.js")
                    && !rest.starts_with("test/")
                    && rest != "index.js";
                if public {
                    // A public module only re-exports, as checked here,
                    // after its `@fun` interfaces' `@typedef`s, if any,
                    // which its golden shows.
                    let leaf = rest
                        .rsplit('/')
                        .next()
                        .unwrap()
                        .strip_suffix(".js")
                        .unwrap();
                    let from = format!(" from \"./{leaf}.internal.js\";\n");
                    assert!(f.text.ends_with(&from), "{}", f.text);
                    if !f.text.contains("@typedef") {
                        continue;
                    }
                }
                let index = format!("export * from \"./{file}.js\";\n");
                let name = if f.path == root {
                    format!("{}.js", case.key)
                } else if single || rest == "index.js" && f.text == index {
                    continue;
                } else {
                    format!("{}.{}", case.key, rest.replace('/', "."))
                };
                goldens.check(&name, &f.text);
            }
        }
        goldens.finish();
    });
}

/// The shared `reach` program's test parts only in its tests file, and
/// what nothing reaches nowhere, as tmpl's `reach::partition` splits the
/// program; `runs` runs its test, which passes only if they're set.
#[test]
fn test_parts_apart() {
    kit::with_stack(|| {
        let case = (cases().into_iter()).find(|c| c.key == "reach").unwrap();
        let files = generate(&case);
        let lines = (files.iter().filter(|f| f.path.ends_with(".js"))).flat_map(|f| {
            let tests = f.path.contains("/test/");
            (f.text.lines()).map(move |line| (f.path.as_str(), tests, line))
        });
        kit::check_test_parts_apart(lines, &kit::REACH_TESTS_ONLY, &kit::REACH_UNREACHED);
    });
}

/// Host code that's needed but missing fails, naming the file it'd be in.
#[test]
fn missing_host_code() {
    kit::with_stack(|| {
        let mut case = (cases().into_iter())
            .find(|c| c.key == "types-connected")
            .unwrap();
        case.host_files.retain(|(path, _)| path != "_connected.js");
        let e = translate(&kit::program_for(&case, &JS.rules), &JS).unwrap_err();
        assert!(e.what.contains("with no _connected.js"), "{e}");
    });
}

/// A source map's fields, read from the one line of JSON it's written as.
#[derive(Clone)]
struct Map {
    sources: Vec<String>,
    names: Vec<String>,
    lines: Vec<Vec<Segment>>,
}

/// A JSON string's content from `at` on, without escapes but `\"` and
/// `\\`, and the rest after its closing quote.
fn json_string(text: &str) -> (String, &str) {
    let mut out = String::new();
    let mut chars = text.char_indices();
    while let Some((i, c)) = chars.next() {
        match c {
            '"' => return (out, &text[i + 1..]),
            '\\' => out.push(chars.next().unwrap().1),
            c => out.push(c),
        }
    }
    panic!("unterminated string in {text}")
}

fn read_map(json: &str) -> Map {
    let field = |key: &str| {
        let at = json.find(&format!("\"{key}\":")).unwrap() + key.len() + 3;
        &json[at..]
    };
    let list = |key: &str| {
        let mut rest = field(key).strip_prefix('[').unwrap();
        let mut items = Vec::new();
        while let Some(item) = rest.strip_prefix('"') {
            let (s, after) = json_string(item);
            items.push(s);
            rest = after.strip_prefix(',').unwrap_or(after);
        }
        assert!(rest.starts_with(']'), "{json}");
        items
    };
    let (mappings, _) = json_string(field("mappings").strip_prefix('"').unwrap());
    Map {
        sources: list("sources"),
        names: list("names"),
        lines: decode_mappings(&mappings).unwrap(),
    }
}

/// A line's text from a column counted in UTF-16 units.
fn from_column(line: &str, column: u32) -> &str {
    let mut units = 0;
    for (i, c) in line.char_indices() {
        if units >= column {
            return &line[i..];
        }
        units += c.len_utf16() as u32;
    }
    ""
}

/// A case's source that a map names, by its path from the library's
/// root after any `../`s: its main file, or another module's, read.
fn source_text(case: &Case, source: &str) -> String {
    let mut rest = source;
    while let Some(r) = rest.strip_prefix("../") {
        rest = r;
    }
    let main = (case.sources.iter()).find(|(path, _)| Path::new(path) == case.dir.join(rest));
    match main {
        Some((_, text)) => text.clone(),
        None => fs::read_to_string(case.dir.join(rest))
            .unwrap_or_else(|_| panic!("{}: no source {source}", case.key)),
    }
}

/// What Temper source a generated statement starting this way starts
/// with: one of these.
fn expected_source(generated: &str) -> Option<&'static [&'static str]> {
    const STARTS: &[(&str, &[&str])] = &[
        ("/**", &["let ", "var ", "fn", "{", "for"]),
        // A function literal declared before the statement it's in.
        ("function ", &["let ", "fn", "{"]),
        // `for … of`'s variable.
        ("const ", &["let ", "var ", "for"]),
        ("let ", &["let ", "var "]),
        ("while (", &["while", "for"]),
        ("do ", &["do"]),
        ("if (", &["if"]),
        ("console.log(", &["console.log("]),
        ("break", &["break"]),
        ("continue", &["continue"]),
    ];
    STARTS
        .iter()
        .find(|(js, _)| generated.starts_with(js))
        .map(|&(_, temper)| temper)
}

/// Whether source text is what the compiler made code from, which maps
/// there whatever it is: an `@auto("==")` class's `eq` and its body, or
/// what `@json` adds.
fn synthesized(temper: &str) -> bool {
    temper.starts_with('@') || temper.starts_with("auto(")
}

/// Whether a generated statement is a compiler-made local's declaration
/// (`const o = a;`, for `a.n += 1`), or code lowered from `||` or `&&`,
/// which map to the source they're made for.
fn compiler_local(js: &str, temper: &str) -> bool {
    let declared = ["const ", "let "]
        .iter()
        .find_map(|k| js.strip_prefix(k))
        .and_then(|rest| rest.split([' ', ';']).next());
    let word = |name: &str| {
        temper
            .split(|c: char| !c.is_alphanumeric() && c != '_')
            .any(|w| w == name)
    };
    match declared {
        Some(name) => !temper.starts_with("let ") && !temper.starts_with("var ") && !word(name),
        None => js.starts_with("if (") && (temper.contains("||") || temper.contains("&&")),
    }
}

/// A place in a source that a map must have a mapping at: a path, line,
/// and column (from 0, UTF-16), what starts there, the name the
/// mapping must carry, if any, and for a statement, its block.
struct Start {
    path: String,
    line: u32,
    column: u32,
    what: String,
    name: Option<String>,
    block: Option<NodeId>,
}

/// The source positions JS's source maps must cover, which
/// [`map_problems`] checks every program's maps against, so maps need
/// no golden per program (only [`MAP_GOLDENS`] keep one, as examples).
///
/// Where each statement and declaration that JS writes starts in its
/// source, and each declaration's name, in the program as JS translates
/// it (errors settled, what nothing reaches left out, and blocks
/// denested, as `generate` does): every statement in a block, those the compiler made (an
/// implicit `return`) too, every declaration people wrote, and the name
/// of each function, class, interface, and member, each with a known
/// span. Left out, as JS writes no code of their own for them:
/// - what only tests reach (test files have no maps yet);
/// - `@fun` interfaces, which are function types;
/// - connected declarations, which host code supplies;
/// - a function literal's lone `return`, the expression body of an
///   arrow, which maps at the literal;
/// - an interface's abstract member whose name an earlier one has (a
///   setter beside its getter), as JS declares one field for them;
/// - a module `let`'s name, as JS writes `let x = …` with no name
///   mapping.
fn statement_starts(p: &Program) -> Vec<Start> {
    use temper_tmpl::schema::Node;
    let settled = temper_tmpl::errors::settle(p, &JS.profile);
    let parted = temper_tmpl::reach::partition(
        settled.as_ref().unwrap_or(p),
        temper_be_js::connected::connects_std,
    );
    // Blocks denested as JS writes them, whose own braces aren't written.
    let names = temper_tmpl::naming::assign_checked(&parted, &JS.rules).unwrap();
    let p = &temper_tmpl::blocks::denest(parted, &names, temper_be_js::names::BLOCKS);
    let skipped = |d: DeclId| {
        let facts = p.decls.get(d).facts;
        facts.contains(Facts::FUN) || facts.contains(Facts::CONNECTED)
    };
    let mut spans = Vec::new();
    let mut arrow_bodies = HashSet::new();
    let mut else_ifs = HashSet::new();
    let mut abstract_members = HashSet::new();
    let mut stack: Vec<NodeId> = (p.modules.iter())
        .flat_map(|m| m.items.iter().copied().chain([m.init]))
        .collect();
    let mut seen: HashSet<NodeId> = stack.iter().copied().collect();
    while let Some(id) = stack.pop() {
        match p.nodes.get(id) {
            Node::Block { stmts } => {
                let stmts = p.nodes.list(stmts);
                let inside = |inner: Span, outer: Span| {
                    inner.file == outer.file && outer.start <= inner.start && inner.end <= outer.end
                };
                // Which statements keep their block's order: not one
                // within a sibling's span, or with the same span as a
                // later one, which it's made for (a `for` loop's
                // variable, a value its statement needs first, the
                // console that a module's first `console.log` gets); nor
                // one outside the block's span, moved in (a `for` loop's
                // update, at its body's end).
                // An `if` alone in an `else`, written `else if` after its
                // `}`, starts no line either.
                let block = p.nodes.span(id);
                let ordered = |k: usize| {
                    let span = p.nodes.span(stmts[k]);
                    !(stmts.iter().enumerate()).any(|(j, &o)| {
                        let other = p.nodes.span(o);
                        j != k && inside(span, other) && (other != span || j > k)
                    }) && (!block.is_known() || inside(span, block))
                        && !else_ifs.contains(&stmts[k])
                };
                for (k, &stmt) in stmts.iter().enumerate() {
                    if !arrow_bodies.contains(&stmt) {
                        let what = format!("{:?}", p.nodes.get(stmt).kind());
                        let block = ordered(k).then_some(id);
                        spans.push((p.nodes.span(stmt), what, None, block));
                    }
                }
            }
            Node::FunctionLiteral { body, .. } => {
                if let [only] = p.nodes.kids(body)
                    && matches!(p.nodes.get(*only), Node::Return { .. })
                {
                    arrow_bodies.insert(*only);
                }
            }
            Node::If { els: Some(els), .. } => {
                if let Node::Block { stmts } = p.nodes.get(els)
                    && let [only] = p.nodes.list(stmts)
                    && matches!(p.nodes.get(*only), Node::If { .. })
                {
                    else_ifs.insert(*only);
                }
            }
            Node::AbstractMethod { decl, .. } => {
                abstract_members.insert(decl);
            }
            Node::Function { decl, .. }
            | Node::Class { decl, .. }
            | Node::Interface { decl, .. }
                if skipped(decl) =>
            {
                continue;
            }
            _ => {}
        }
        stack.extend(p.nodes.kids(id).iter().filter(|&&kid| seen.insert(kid)));
    }
    // Declarations' spans start within the items JS writes.
    let items: Vec<Span> = (p.modules.iter())
        .flat_map(|m| &m.items)
        .map(|&item| p.nodes.span(item))
        .collect();
    let in_items = |span: Span| {
        (items.iter()).any(|i| i.file == span.file && i.start <= span.start && span.start < i.end)
    };
    let mut abstract_names = HashSet::new();
    for decl in p.decls.ids() {
        let d = p.decls.get(decl);
        let declared = matches!(
            d.kind,
            DeclKind::Function
                | DeclKind::Class
                | DeclKind::Interface
                | DeclKind::Method
                | DeclKind::Getter
                | DeclKind::Setter
                | DeclKind::ModuleLet
        );
        let owner_skipped = p.decls.contains(d.owner) && skipped(d.owner);
        let declared_before =
            abstract_members.contains(&decl) && !abstract_names.insert((d.owner, p.name(decl)));
        if declared
            && !d.facts.contains(Facts::COMPILER_MADE)
            && !skipped(decl)
            && !owner_skipped
            && !declared_before
            && in_items(d.span)
        {
            let what = format!("{:?} {}", d.kind, p.name(decl));
            spans.push((d.span, what.clone(), None, None));
            if d.kind != DeclKind::ModuleLet {
                let name = Some(p.name(decl).to_string());
                spans.push((d.name_span, format!("{what}'s name"), name, None));
            }
        }
    }
    // A file's path is its name in its module's directory.
    let mut dirs = HashMap::new();
    for m in &p.modules {
        for &node in m.items.iter().chain([&m.init]) {
            dirs.insert(p.nodes.span(node).file, m.path.as_str());
        }
    }
    (spans.into_iter())
        .filter(|(span, ..)| span.is_known())
        .filter_map(|(span, what, name, block)| {
            let file = p.files.get(span.file.index())?;
            let (line, column) = file.position(span.start)?;
            let path = match dirs.get(&span.file) {
                Some(dir) if !dir.is_empty() => format!("{dir}/{}", file.path),
                _ => file.path.clone(),
            };
            Some(Start {
                path,
                line,
                column,
                what,
                name,
                block,
            })
        })
        .collect()
}

/// A UTF-16 length, as source maps count columns.
fn units(text: &str) -> u32 {
    text.chars().map(|c| c.len_utf16() as u32).sum()
}

/// A map's mappings, a line each: generated line and column, source,
/// line and column (all from 1), name if any, and the text at both ends;
/// and its problems, whatever the program: a mapping out of bounds (an
/// index, line, or column at or past its end), out of column order, or
/// not landing where it should.
fn describe(case: &Case, module: &str, map: &Map) -> (String, Vec<String>) {
    let mut out =
        String::from("# generated line:column -> source:line:column, and the text at each\n");
    let mut problems = Vec::new();
    let texts: Vec<String> = (map.sources.iter()).map(|s| source_text(case, s)).collect();
    let generated: Vec<&str> = module.lines().collect();
    if map.lines.len() > generated.len() {
        problems.push(format!("{}: mappings past the last line", case.key));
    }
    for (i, line) in generated.iter().enumerate() {
        let segments = map.lines.get(i).map_or(&[][..], |s| &s[..]);
        let at = |what: String| format!("{}: {}: {what}", case.key, i + 1);
        for pair in segments.windows(2) {
            if pair[0].column >= pair[1].column {
                problems.push(at(format!(
                    "column {} after {}",
                    pair[1].column + 1,
                    pair[0].column + 1
                )));
            }
        }
        for s in segments {
            let name = match s.name {
                Some(n) if n as usize >= map.names.len() => {
                    problems.push(at(format!("name {n} of {}", map.names.len())));
                    continue;
                }
                n => n.map(|n| map.names[n as usize].as_str()),
            };
            let Some(text) = texts.get(s.source as usize) else {
                problems.push(at(format!("source {} of {}", s.source, texts.len())));
                continue;
            };
            let Some(source_line) = text.lines().nth(s.source_line as usize) else {
                problems.push(at(format!(
                    "source line {} past the end",
                    s.source_line + 1
                )));
                continue;
            };
            if s.column >= units(line) {
                problems.push(at(format!("column {} past the line's end", s.column + 1)));
                continue;
            }
            if s.source_column >= units(source_line) {
                problems.push(at(format!(
                    "source column {}:{} past its line's end",
                    s.source_line + 1,
                    s.source_column + 1
                )));
                continue;
            }
            let source = &map.sources[s.source as usize];
            let (js, temper) = (
                from_column(line, s.column),
                from_column(source_line, s.source_column),
            );
            let snippet = |t: &str| {
                t.chars()
                    .take(28)
                    .collect::<String>()
                    .trim_end()
                    .to_string()
            };
            out.push_str(&format!(
                "{}:{} -> {source}:{}:{}{}  {} <- {}\n",
                i + 1,
                s.column + 1,
                s.source_line + 1,
                s.source_column + 1,
                name.map(|n| format!(" ({n})")).unwrap_or_default(),
                snippet(js),
                snippet(temper)
            ));
            let lands = match name {
                // Or a declaration a decorator makes, as `@json`'s.
                Some(name) => temper.starts_with(name) || synthesized(temper),
                None => {
                    // Exported or not, the same.
                    fn unexported(t: &str) -> &str {
                        t.strip_prefix("export ").unwrap_or(t)
                    }
                    let temper = unexported(temper);
                    // What a JSDoc comment is before: a declaration, or a
                    // class's member, which its name's mapping checks.
                    let documented = (generated[i + 1..].iter())
                        .map(|l| l.trim_start())
                        .find(|l| !l.starts_with('*'))
                        .map(unexported)
                        .unwrap_or("");
                    let js = unexported(js);
                    let member = js.starts_with("/**")
                        && !["let ", "const ", "function ", "class "]
                            .iter()
                            .any(|d| documented.starts_with(d));
                    // A generic class's `@template`s, before it.
                    let class_doc = js.starts_with("/**")
                        && documented.starts_with("class ")
                        && ["class ", "interface ", "sealed interface "]
                            .iter()
                            .any(|k| temper.starts_with(k));
                    // The `is` check of the `eq` a class below an
                    // `@auto("==")` interface gets, at the class.
                    let auto_eq = (temper.split(['(', ' ', '<']).next()).is_some_and(|c| {
                        !c.is_empty() && js.starts_with(&format!("if (other instanceof {c})"))
                    });
                    // A compiler-made local's type.
                    let local_doc = js.starts_with("/**") && compiler_local(documented, temper);
                    // A `when`'s arm, `??`, `?.`, an `if` value, or an
                    // `orelse` whose fallback jumps, each of which may
                    // become an `if` statement, maps to its value or the
                    // statement it's in.
                    let arm = js.starts_with("if (")
                        && (source_line.contains("->")
                            || temper.contains("when (")
                            || temper.contains("??")
                            || temper.contains("?.")
                            || temper.contains("if (")
                            || temper.contains("orelse"));
                    // A parameter's default, at the parameter.
                    let default = (js.split_once(" ??= ").map(|(n, _)| n))
                        .or_else(|| js.strip_prefix("if (")?.strip_suffix(" == null) {"))
                        .is_some_and(|name| temper.contains(&format!("{name}:")));
                    // Core's `forEach`, or a `for … of` loop, inlined as
                    // a loop, its index, and its item.
                    let for_each = ["while (", "const ", "let "]
                        .iter()
                        .any(|k| js.starts_with(k))
                        && (temper.contains(".forEach") || temper.starts_with("for ("));
                    member
                        || class_doc
                        || auto_eq
                        || local_doc
                        || arm
                        || default
                        || for_each
                        || synthesized(temper)
                        || compiler_local(js, temper)
                        || expected_source(js)
                            .is_none_or(|starts| starts.iter().any(|t| temper.starts_with(t)))
                }
            };
            if !lands {
                problems.push(format!(
                    "{}: {}:{} `{}` maps to `{}`",
                    case.key,
                    i + 1,
                    s.column + 1,
                    snippet(js),
                    snippet(temper)
                ));
            }
        }
    }
    (out, problems)
}

/// The programs whose decoded maps are goldens, as readable examples: a
/// function, and a class with a getter.
const MAP_GOLDENS: [&str; 2] = ["triple", "classes-direct-getter"];

/// Each of a case's maps, given with its module's text, described
/// ([`describe`]), and where they're wrong: a map with no mappings; a
/// mapping out of bounds or order, or not landing where it should
/// ([`describe`]); or, for what [`statement_starts`] gives, in any of
/// the program's files, a statement or declaration with no mapping at
/// its start, a declaration's name with no mapping carrying it, or a
/// block's statement that doesn't start a generated line (a mapping at
/// its first column that isn't a space) after a line the statement
/// before it starts. The block's order is tmpl's, which is the source's
/// but at a module's top level, where values come before what uses
/// them. What JS writes for a statement before it, as a function
/// literal declared first, maps inside the statement, so it doesn't
/// count; nor do declarations, as JS writes a module's in its own order
/// (base classes first), and class members.
fn map_problems(
    case: &Case,
    program: &Program,
    maps: &[(String, Map)],
) -> (Vec<String>, Vec<String>) {
    let mut descriptions = Vec::new();
    let mut problems = Vec::new();
    let mut mapped = HashSet::new();
    // The generated lines each source position starts, as a module and
    // a line, in order.
    let mut written = HashMap::new();
    for (m, (module, map)) in maps.iter().enumerate() {
        let first = module.lines().next().unwrap_or("");
        if map.lines.iter().all(Vec::is_empty) {
            problems.push(format!(
                "{}: the map of `{first}` has no mappings",
                case.key
            ));
        }
        let (description, wrong) = describe(case, module, map);
        descriptions.push(description);
        problems.extend(wrong);
        let path = |source: u32| {
            let source = map.sources.get(source as usize)?;
            Some(source.trim_start_matches("../").to_string())
        };
        for (i, (segments, line)) in map.lines.iter().zip(module.lines()).enumerate() {
            let indent = units(line) - units(line.trim_start());
            for s in segments {
                let Some(path) = path(s.source) else {
                    continue;
                };
                let at = (path, s.source_line, s.source_column);
                if s.column == indent {
                    written
                        .entry(at.clone())
                        .or_insert_with(Vec::new)
                        .push((m, i));
                }
                let name = s.name.and_then(|n| map.names.get(n as usize)).cloned();
                mapped.insert((at.clone(), None));
                mapped.insert((at, name));
            }
        }
    }
    // Each block's statements, each with what it is, where it starts,
    // and the lines it starts.
    let mut blocks: BTreeMap<NodeId, Vec<_>> = BTreeMap::new();
    for start in statement_starts(program) {
        let Start {
            path,
            line,
            column,
            what,
            name,
            block,
        } = start;
        // A name the source doesn't spell there, which a decorator
        // makes (`@auto("==")`'s `eq`, or `@json`'s adapter classes, as
        // `PointJsonAdapter`), has no name to map.
        let spelled = name.as_ref().is_none_or(|name| {
            let text = source_text(case, &path);
            let line = text.lines().nth(line as usize).unwrap_or("");
            from_column(line, column).starts_with(name.as_str())
        });
        let at = (path, line, column);
        let place = format!("{what} at {}:{}:{}", at.0, line + 1, column + 1);
        if spelled && !mapped.contains(&(at.clone(), name)) {
            problems.push(format!("{}: {place} isn't mapped", case.key));
        }
        if let Some(block) = block {
            match written.get(&at) {
                Some(lines) => blocks.entry(block).or_default().push((place, lines)),
                None => problems.push(format!("{}: {place} starts no generated line", case.key)),
            }
        }
    }
    // Each statement starts a line after the one the statement before
    // it starts, taking the first such line.
    for stmts in blocks.into_values() {
        let mut last: Option<(&(usize, usize), &str)> = None;
        for (place, lines) in &stmts {
            match last {
                Some((after, above)) => match lines.iter().find(|&l| l > after) {
                    Some(line) => last = Some((line, place)),
                    None => {
                        problems.push(format!("{}: {place} is written before {above}", case.key))
                    }
                },
                None => last = Some((&lines[0], place)),
            }
        }
    }
    (descriptions, problems)
}

#[test]
fn source_maps() {
    kit::with_stack(|| {
        let mut goldens = Goldens::new(env!("CARGO_MANIFEST_DIR"));
        let mut problems = Vec::new();
        let cases = cases();
        // `MAP_GOLDENS`' keys whose goldens are checked.
        let mut kept = Vec::new();
        for case in &cases {
            let program = kit::program_for(case, &JS.rules);
            let plain = translate(&program, &JS).unwrap();
            let files = translate_with_source_maps(&program, &JS, "../").unwrap();
            let name = format!("{}.map.txt", case.key);
            if !program.has_spans {
                // Read from tmpl's text without spans: no map.
                assert_eq!(files, plain, "{}", case.key);
                let golden = goldens.path(&name);
                assert!(!golden.exists(), "{}", golden.display());
                continue;
            }
            // The same files, each module with a comment naming its map,
            // and the map after it.
            let unmapped: Vec<&OutFile> =
                files.iter().filter(|f| !f.path.ends_with(".map")).collect();
            assert_eq!(unmapped.len(), plain.len(), "{}", case.key);
            let mut paths = Vec::new();
            let mut maps = Vec::new();
            for (f, before) in unmapped.iter().zip(&plain) {
                assert_eq!(f.path, before.path, "{}", case.key);
                let map_path = format!("{}.map", f.path);
                let Some(map_file) = files.iter().find(|m| m.path == map_path) else {
                    assert_eq!(f.text, before.text, "{}", case.key);
                    continue;
                };
                let internal = f.path.rsplit('/').next().unwrap();
                assert_eq!(
                    f.text,
                    format!("{}//# sourceMappingURL={internal}.map\n", before.text)
                );
                let json = &map_file.text;
                assert!(
                    json.starts_with(&format!("{{\"version\":3,\"file\":\"{internal}\",")),
                    "{json}"
                );
                let map = read_map(json);
                assert!(map.sources.iter().all(|s| s.starts_with("../")), "{json}");
                paths.push(f.path.as_str());
                maps.push((f.text.clone(), map));
            }
            let (descriptions, wrong) = map_problems(case, &program, &maps);
            problems.extend(wrong);
            // Only these keep goldens, as readable examples; the checks
            // above cover every program.
            if !MAP_GOLDENS.contains(&case.key.as_str()) {
                let golden = goldens.path(&name);
                assert!(!golden.exists(), "{} isn't kept", golden.display());
                continue;
            }
            // Several maps, each after its module's path.
            let description = match &descriptions[..] {
                [one] => one.clone(),
                _ => (paths.iter().zip(&descriptions))
                    .map(|(path, text)| ["# ", path, "\n", text].concat())
                    .collect(),
            };
            goldens.check(&name, &description);
            kept.push(case.key.clone());
        }
        // Each golden's case is here, with spans, once, so a renamed case
        // or one losing its spans fails rather than leaving its golden
        // unchecked; `TEMPER_CASES` may leave a case out.
        for key in MAP_GOLDENS {
            let checked = kept.iter().filter(|k| *k == key).count();
            let left_out =
                env::var_os("TEMPER_CASES").is_some() && !cases.iter().any(|c| c.key == key);
            assert!(
                checked == 1 || left_out,
                "{key}'s map golden checked {checked} times"
            );
        }
        kit::assert_none(&problems);
        goldens.finish();
    });
}

/// A case's program, and each JS module that has a map, with its text
/// and decoded map.
fn mapped(key: &str) -> (Case, Program, Vec<(String, Map)>) {
    mapped_case((cases().into_iter()).find(|c| c.key == key).unwrap())
}

/// [`mapped`] for a case given.
fn mapped_case(case: Case) -> (Case, Program, Vec<(String, Map)>) {
    let program = kit::program_for(&case, &JS.rules);
    let files = translate_with_source_maps(&program, &JS, "../").unwrap();
    let maps = (files.iter())
        .filter_map(|f| {
            let map = files.iter().find(|m| m.path == format!("{}.map", f.path))?;
            Some((f.text.clone(), read_map(&map.text)))
        })
        .collect();
    (case, program, maps)
}

/// The checks that stand in for most map goldens catch a map gone wrong:
/// an empty map, a statement or declaration's name left unmapped or
/// mapped elsewhere, statements out of their source order, mappings out
/// of column order, and positions at or past either end.
#[test]
fn map_checks_catch_broken_maps() {
    kit::with_stack(|| {
        let (case, program, maps) = mapped("triple");
        let [(js, map)] = &maps[..] else {
            panic!("triple has one map")
        };
        let line_of = |start: &str| {
            (js.lines())
                .position(|l| l.trim_start().starts_with(start))
                .unwrap()
        };
        let broken = |change: &dyn Fn(&mut Map)| {
            let mut map = map.clone();
            change(&mut map);
            map_problems(&case, &program, &[(js.clone(), map)])
                .1
                .join("\n")
        };
        assert_eq!(broken(&|_| {}), "");
        let problems = broken(&|m| m.lines.clear());
        assert!(problems.contains("has no mappings"), "{problems}");
        let log = line_of("console.log(");
        let problems = broken(&|m| m.lines[log][0].source_column += 1);
        assert!(
            problems.contains("ExprStatement at triple.temper.md:9:5 isn't mapped"),
            "{problems}"
        );
        // Mapped, but past its line's indent, so it starts no line.
        let problems = broken(&|m| m.lines[log][0].column += 1);
        assert!(
            problems.contains("ExprStatement at triple.temper.md:9:5 starts no generated line"),
            "{problems}"
        );
        // The implicit `return` that the compiler made.
        let ret = line_of("return ");
        let problems = broken(&|m| m.lines[ret][0].source_column = 15);
        assert!(
            problems.contains("Return at triple.temper.md:8:31 isn't mapped"),
            "{problems}"
        );
        // The function's name: unnamed, gone, or at another `triple`.
        let function = line_of("function triple");
        let name_missing = "Function triple's name at triple.temper.md:8:9 isn't mapped";
        let problems = broken(&|m| m.lines[function].iter_mut().for_each(|s| s.name = None));
        assert!(problems.contains(name_missing), "{problems}");
        let problems = broken(&|m| m.lines[function].retain(|s| s.name.is_none()));
        assert!(problems.contains(name_missing), "{problems}");
        let problems = broken(&|m| {
            for s in m.lines[function].iter_mut().filter(|s| s.name.is_some()) {
                (s.source_line, s.source_column) = (8, 32);
            }
        });
        assert!(problems.contains(name_missing), "{problems}");
        // Columns out of order, or twice.
        let problems = broken(&|m| m.lines[function].reverse());
        assert!(problems.contains("column 1 after"), "{problems}");
        let problems = broken(&|m| {
            let first = m.lines[function][0];
            m.lines[function].insert(1, first);
        });
        assert!(problems.contains("column 1 after 1"), "{problems}");
        // Positions just past either end.
        let source = &case.sources[0].1;
        let problems = broken(&|m| {
            let s = &mut m.lines[ret][0];
            s.source_column = units(source.lines().nth(s.source_line as usize).unwrap());
        });
        assert!(problems.contains("past its line's end"), "{problems}");
        let problems = broken(&|m| m.lines[ret][0].column = units(js.lines().nth(ret).unwrap()));
        assert!(problems.contains("past the line's end"), "{problems}");
        let problems = broken(&|m| m.lines[ret][0].source_line = source.lines().count() as u32);
        assert!(problems.contains("past the end"), "{problems}");
        let past = js.lines().count();
        let problems = broken(&|m| {
            let s = m.lines[ret][0];
            m.lines.resize(past + 1, Vec::new());
            m.lines[past].push(s);
        });
        assert!(
            problems.contains("mappings past the last line"),
            "{problems}"
        );
        let problems = broken(&|m| m.lines.extend(vec![Vec::new(); 100]));
        assert!(
            problems.contains("mappings past the last line"),
            "{problems}"
        );

        // Two statements of a block, each mapped where the other starts.
        let (case, program, maps) = mapped("types-int-basics");
        let [(js, map)] = &maps[..] else {
            panic!("types-int-basics has one map")
        };
        let lines: Vec<&str> = js.lines().collect();
        let log = (lines.windows(2))
            .position(|pair| {
                pair.iter()
                    .all(|l| l.trim_start().starts_with("console.log("))
            })
            .unwrap();
        let mut swapped = map.clone();
        let (a, b) = (swapped.lines[log][0], swapped.lines[log + 1][0]);
        (
            swapped.lines[log][0].source_line,
            swapped.lines[log][0].source_column,
        ) = (b.source_line, b.source_column);
        (
            swapped.lines[log + 1][0].source_line,
            swapped.lines[log + 1][0].source_column,
        ) = (a.source_line, a.source_column);
        assert_eq!(map_problems(&case, &program, &maps).1.join("\n"), "");
        let problems = map_problems(&case, &program, &[(js.clone(), swapped)])
            .1
            .join("\n");
        assert!(
            problems.contains("is written before ExprStatement"),
            "{problems}"
        );

        // One module's map of several emptied.
        let (case, program, maps) = mapped("modules");
        assert!(maps.len() > 1);
        assert_eq!(map_problems(&case, &program, &maps).1.join("\n"), "");
        for i in 0..maps.len() {
            let mut maps = maps.clone();
            maps[i].1.lines.clear();
            let problems = map_problems(&case, &program, &maps).1.join("\n");
            assert!(problems.contains("has no mappings"), "{problems}");
            assert!(problems.contains("isn't mapped"), "{i}: {problems}");
        }
    });
}

/// An interface's copies of what it inherits, from an interface in
/// another file, map nothing there: not their names either, which map
/// only where they're declared.
#[test]
fn inherited_members_map_nowhere() {
    kit::with_stack(|| {
        let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("inherited");
        let base = "export interface Base {
  public get size(): Int;
  public describe(): String { \"base\" }
}
";
        let sub = "export interface Sub extends Base {}
export class Impl extends Sub {
  public get size(): Int { 1 }
}
";
        let source = |name: &str, text: &str| {
            let path = dir.join(name).to_string_lossy().into_owned();
            (path, text.to_string())
        };
        let case = Case {
            key: "inherited".into(),
            library: "inherited".into(),
            expected: Vec::new(),
            sources: vec![source("a.temper", sub), source("b.temper", base)],
            dir,
            libraries: Vec::new(),
            host_files: Vec::new(),
            no_connected: false,
            tests: None,
            fails: false,
            panic: None,
            allowed_errors: Vec::new(),
        };
        let (case, program, maps) = mapped_case(case);
        let [(js, map)] = &maps[..] else {
            panic!("one map")
        };
        assert_eq!(map_problems(&case, &program, &maps).1.join("\n"), "");
        let b = (map.sources.iter())
            .position(|s| s.ends_with("b.temper"))
            .unwrap() as u32;
        let lines: Vec<&str> = js.lines().collect();
        let start = (lines.iter())
            .position(|l| l.starts_with("export class Sub "))
            .unwrap();
        let end = start + (lines[start..].iter()).position(|l| *l == "}").unwrap();
        let sub = (lines.iter().zip(&map.lines).enumerate())
            .take(end + 1)
            .skip(start);
        for (i, (line, segments)) in sub {
            assert!(
                segments.iter().all(|s| s.source != b),
                "{}: {line} maps into b.temper",
                i + 1
            );
        }
    });
}

fn runtime() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("runtime/temper-core")
}

/// The relative path from one directory to another, both absolute, with
/// `/` after each part, as a source map's `sources` prefix.
fn relative(from: &Path, to: &Path) -> String {
    let normal = |p: &Path| {
        let mut parts: Vec<std::ffi::OsString> = Vec::new();
        for c in p.components() {
            match c {
                std::path::Component::ParentDir => {
                    parts.pop();
                }
                std::path::Component::CurDir => {}
                c => parts.push(c.as_os_str().to_owned()),
            }
        }
        parts
    };
    let (from, to) = (normal(from), normal(to));
    let common = from.iter().zip(&to).take_while(|(a, b)| a == b).count();
    let mut out = "../".repeat(from.len() - common);
    for part in &to[common..] {
        out.push_str(&part.to_string_lossy());
        out.push('/');
    }
    out
}

/// Has Node load a generated module with `--enable-source-maps`, then
/// look up each of its map's mappings, and a column after each, with its
/// own source map support; and says where Node reads them differently,
/// or finds a source that isn't there.
fn node_reads_map(node: &str, case: &Case, module: &Path, map: &Map) -> Vec<String> {
    const LOOKUP: &str = r#"
import { findSourceMap } from "node:module";
import { pathToFileURL } from "node:url";
const [file, ...queries] = process.argv.slice(1);
const url = pathToFileURL(file).href;
// A module whose run fails (`semantics/broken`) still has its map.
try { await import(url); } catch {}
const map = findSourceMap(url);
for (const query of queries) {
  const [line, column] = query.split(":").map(Number);
  const e = map.findEntry(line, column);
  console.log(["@@", query, e.originalSource, e.originalLine, e.originalColumn, e.name ?? "-"].join("\t"));
}
"#;
    let mut queries = Vec::new();
    for (i, segments) in map.lines.iter().enumerate() {
        for s in segments {
            for column in [s.column, s.column + 1] {
                let next = segments.iter().any(|t| t.column == column && t != s);
                if !next {
                    queries.push((format!("{i}:{column}"), s));
                }
            }
        }
    }
    let run = Command::new(node)
        .args(["--enable-source-maps", "--input-type=module", "-e", LOOKUP])
        .arg(module)
        .args(queries.iter().map(|(q, _)| q))
        .current_dir(module.parent().unwrap())
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&run.stdout);
    let answers: Vec<Vec<&str>> = (stdout.lines())
        .filter_map(|l| l.strip_prefix("@@\t"))
        .map(|l| l.split('\t').collect())
        .collect();
    if !run.status.success() || answers.len() != queries.len() {
        return vec![format!(
            "{}: Node's source map lookup failed:\n{stdout}{}",
            case.key,
            String::from_utf8_lossy(&run.stderr)
        )];
    }
    let mut failures = Vec::new();
    let dir = module.parent().unwrap();
    for ((query, s), answer) in queries.iter().zip(&answers) {
        let source = &map.sources[s.source as usize];
        let name = s.name.map_or("-", |n| map.names[n as usize].as_str());
        let expected = [
            s.source_line.to_string(),
            s.source_column.to_string(),
            name.into(),
        ];
        // Node's source, a URL resolved against the map's, is the file
        // the map names relative to the module.
        let same = match (fs::canonicalize(file_url_path(answer[1]))).ok() {
            Some(read) => fs::canonicalize(dir.join(source)).is_ok_and(|s| s == read),
            None => false,
        };
        if !same || answer[2..] != expected {
            failures.push(format!(
                "{}: at {query}, Node reads {answer:?}, not {source} {expected:?} (from {})",
                case.key,
                dir.display()
            ));
        }
    }
    failures
}

/// The path a `file:` URL names: `file:///D:/a%20b` is `D:/a b` on
/// Windows, and `file:///a%20b` is `/a b` elsewhere. Anything else is
/// taken as a path.
fn file_url_path(url: &str) -> PathBuf {
    let Some(path) = url.strip_prefix("file://") else {
        return PathBuf::from(url);
    };
    // A drive's path, `/D:/…`, without its first `/`.
    let path = match path.as_bytes() {
        [b'/', drive, b':', ..] if cfg!(windows) && drive.is_ascii_alphabetic() => &path[1..],
        _ => path,
    };
    let mut bytes = Vec::new();
    let mut rest = path.as_bytes();
    while let Some((&b, after)) = rest.split_first() {
        let hex = |i: usize| after.get(i).and_then(|h| (*h as char).to_digit(16));
        match (b, hex(0), hex(1)) {
            (b'%', Some(high), Some(low)) => {
                bytes.push((high * 16 + low) as u8);
                rest = &after[2..];
            }
            _ => {
                bytes.push(b);
                rest = after;
            }
        }
    }
    PathBuf::from(String::from_utf8_lossy(&bytes).into_owned())
}

/// An error thrown in generated code, from a call with a value Temper
/// doesn't allow, has a stack trace that points into its Temper source,
/// with Node's `--enable-source-maps`.
fn stack_trace(node: &str, out: &Path) -> Vec<String> {
    let dir = out.join("traces-src");
    fs::create_dir_all(&dir).unwrap();
    let text =
        "# Traces\n\n    export let twice(n: Int): Int {\n      let m = n * 2;\n      m\n    }\n";
    let path = dir.join("traces.temper.md");
    fs::write(&path, text).unwrap();
    let case = Case {
        dir: dir.clone(),
        ..Case::inline("traces", &path.to_string_lossy(), text, Vec::new())
    };
    let root = out.join("traces");
    let prefix = relative(&root.join("traces"), &dir);
    let files =
        translate_with_source_maps(&kit::program_for(&case, &JS.rules), &JS, &prefix).unwrap();
    kit::write_files(
        &root,
        files.iter().map(|f| (f.path.as_str(), f.text.as_str())),
    );
    let harness = root.join("harness.mjs");
    fs::write(
        &harness,
        "import { twice } from \"./traces/index.js\";\n\
         try { twice(Symbol()); } catch (e) { console.log(e.stack); }\n",
    )
    .unwrap();
    let run = Command::new(node)
        .arg("--enable-source-maps")
        .arg(&harness)
        .current_dir(out)
        .output()
        .unwrap();
    let stdout = String::from_utf8_lossy(&run.stdout);
    // `let m = n * 2;`, which throws converting the symbol to a number.
    let frame = stdout
        .lines()
        .find(|l| l.trim_start().starts_with("at twice "));
    // Node names the source by its path, with `\` on Windows.
    match frame.map(|f| f.replace('\\', "/")) {
        Some(frame) if frame.contains("/traces-src/traces.temper.md:4:7)") => Vec::new(),
        _ => vec![format!(
            "the stack trace doesn't point at traces.temper.md:4:7:\n{stdout}{}",
            String::from_utf8_lossy(&run.stderr)
        )],
    }
}

/// TypeScript's options for checking generated code, as a tsconfig's
/// `compilerOptions`: strict, as ES modules under Node's rules, with the
/// runtime's declarations taken as given (`skipLibCheck`), since they
/// don't all check themselves.
const TSC_CHECK: &str = r#"{
    "checkJs": true,
    "allowJs": true,
    "noEmit": true,
    "strict": true,
    "skipLibCheck": true,
    "module": "nodenext",
    "target": "es2022"
  }"#;

/// A tsconfig, `tsconfig.check.json` in `dir`, that checks `files` with
/// [`TSC_CHECK`]; tsc reads it with `-p`, since a command line naming
/// the files can be more than Windows takes (8K for `tsc.cmd`).
fn tsc_check_config(dir: &Path, files: &[PathBuf]) -> PathBuf {
    let quoted: Vec<String> = (files.iter())
        .map(|f| {
            let mut out = String::from("\"");
            for c in f.to_string_lossy().chars() {
                match c {
                    '"' | '\\' => {
                        out.push('\\');
                        out.push(c);
                    }
                    c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
                    c => out.push(c),
                }
            }
            out.push('"');
            out
        })
        .collect();
    let path = dir.join("tsconfig.check.json");
    let text = format!(
        "{{\n  \"compilerOptions\": {TSC_CHECK},\n  \"files\": [\n    {}\n  ]\n}}\n",
        quoted.join(",\n    ")
    );
    fs::write(&path, text).unwrap();
    path
}

/// `tests/host/interop.mjs`, host code that uses `async-turns` the
/// standard way, beside its package in `root`: it `await`s a generated
/// promise and loops over a generated generator with `for…of`, which a
/// failed step leaves done. Gives its path, for tsc to check.
fn host_interop(node: &str, root: &Path, logged: &[String], failures: &mut Vec<String>) -> PathBuf {
    let script = root.join("interop.mjs");
    let source = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/host/interop.mjs");
    fs::copy(source, &script).unwrap();
    let run = Command::new(node).arg(&script).output().unwrap();
    let expected: Vec<String> = (logged.iter().cloned())
        .chain(
            [
                "await 2",
                "for…of 0,1,2",
                "passing 2,3",
                "guarded 6 -1",
                "failed step",
                "then done true",
                "fibonacci 0,1,1,2,3,5,8,13",
                "collatz 7,22,11,34,17,52,26,13,40,20,10,5,16,8,4,2,1",
            ]
            .map(String::from),
        )
        .collect();
    kit::check_log(failures, "host interop", &run, &expected);
    script
}

/// `tests/host/copies.mjs`, host code that copies `modules`' `@data`
/// classes with `with(changes)`, beside its package in `root`: with some
/// properties changed, `undefined` or `null`, and as they are, leaving
/// the originals. Gives its path, for tsc to check.
fn host_copies(node: &str, root: &Path, failures: &mut Vec<String>) -> PathBuf {
    let script = root.join("copies.mjs");
    let source = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests/host/copies.mjs");
    fs::copy(source, &script).unwrap();
    let run = Command::new(node).arg(&script).output().unwrap();
    kit::check_log(
        failures,
        "host copies",
        &run,
        &[
            "with 1 5 2 12".to_string(),
            "tag null 2 t 3 t 1 3".to_string(),
            "both null c".to_string(),
        ],
    );
    script
}

/// What std's JS uses of Node's `assert`, as `@types/node` declares it.
const ASSERT_TYPES: &str = "declare module \"assert\" {
    export namespace strict {
        function fail(message?: string | Error): never;
    }
}
";

/// Runs a package's tests, as Kotlin's `RunJs`, with Mocha, its
/// failures, from Mocha's `xunit` reporter (Kotlin's uses
/// `mocha-junit-reporter`), compared with its `expectedFailures`; std's
/// package, `@temperlang/std`, is beside it in `node_modules`.
fn run_tests(failures: &mut Vec<String>, case: &Case, package: &Path, mocha: Option<&str>) {
    let Some(mocha) = mocha else {
        return;
    };
    let results = package.join("test-results.xml");
    let run = Command::new(mocha)
        .args([
            "test",
            "--recursive",
            "--reporter",
            "xunit",
            "--reporter-option",
        ])
        .arg(format!("output={}", results.display()))
        .current_dir(package)
        .output()
        .unwrap();
    let actual = kit::junit_file_failures(&results);
    kit::check_tests(failures, case, actual, &run, |n| n.to_string());
}

#[test]
fn runs() {
    let Some(node) = kit::tool("NODE", "node") else {
        kit::missing("no Node (on PATH, or named by NODE)");
        return;
    };
    let tsc = kit::tool("TSC", "tsc");
    if tsc.is_none() {
        kit::missing("type check: no tsc (on PATH, or named by TSC)");
    }
    let mocha = kit::tool("MOCHA", "mocha");
    if mocha.is_none() {
        kit::missing("tests: no Mocha (on PATH, or named by MOCHA)");
    }
    kit::with_stack(move || {
        let out = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("be-js");
        let _ = fs::remove_dir_all(&out);
        // The runtime, where Node and tsc look for `@temperlang/core`.
        let core = out.join("node_modules/@temperlang/core");
        kit::copy_dir(&runtime(), &core, &[]);
        let mut failures = Vec::new();
        let mut checked = Vec::new();
        // std's package, `@temperlang/std`, where Node finds packages, and
        // checked there, so tsc reads its JSDoc.
        let std = translate(&kit::std_program(), &JS).unwrap_or_else(|e| panic!("std: {e}"));
        let modules = out.join("node_modules/@temperlang");
        kit::write_files(
            &modules,
            std.iter().map(|f| (f.path.as_str(), f.text.as_str())),
        );
        checked.extend(
            (std.iter())
                .filter(|f| f.path.ends_with(".js"))
                .map(|f| modules.join(&f.path)),
        );
        // Node's `assert`, which std's `Test.bail()` uses, typed as
        // `@types/node` types it, which isn't installed here.
        let assert = out.join("assert.d.ts");
        fs::write(&assert, ASSERT_TYPES).unwrap();
        checked.push(assert);
        for case in kit::with_split_programs(cases()) {
            let root = out.join(&case.key);
            let package = root.join(&case.library);
            let prefix = relative(&package, &case.dir);
            let files =
                translate_with_source_maps(&kit::program_for(&case, &JS.rules), &JS, &prefix)
                    .unwrap_or_else(|e| panic!("{}: {e}", case.key));
            kit::write_files(
                &root,
                files.iter().map(|f| (f.path.as_str(), f.text.as_str())),
            );
            // The libraries it imports, where Node finds packages, and
            // checked there too, so tsc reads their JSDoc.
            for library in kit::libraries(&case, "js") {
                let files = generate(&library);
                let modules = out.join("node_modules");
                kit::write_files(
                    &modules,
                    files.iter().map(|f| (f.path.as_str(), f.text.as_str())),
                );
                checked.extend(
                    (files.iter())
                        .filter(|f| f.path.ends_with(".js") && !f.path.contains("/test/"))
                        .map(|f| modules.join(&f.path)),
                );
            }
            // A case given as text (`kit::huge`) has no source file for
            // its map to point to.
            let maps = files.iter().filter(|_| !case.dir.as_os_str().is_empty());
            for map in maps.filter(|f| f.path.ends_with(".map")) {
                let module = root.join(map.path.strip_suffix(".map").unwrap());
                failures.extend(node_reads_map(&node, &case, &module, &read_map(&map.text)));
            }
            for test in files.iter().filter(|f| f.path.contains("/test/")) {
                let check = Command::new(&node)
                    .arg("--check")
                    .arg(root.join(&test.path))
                    .output()
                    .unwrap();
                if !check.status.success() {
                    failures.push(format!(
                        "{}: node --check {}:\n{}",
                        case.key,
                        test.path,
                        String::from_utf8_lossy(&check.stderr)
                    ));
                }
            }
            if case.tests.is_some() {
                run_tests(&mut failures, &case, &package, mocha.as_deref());
                checked.extend(
                    (files.iter())
                        .filter(|f| f.path.ends_with(".js") && !f.path.contains("/test/"))
                        .map(|f| root.join(&f.path)),
                );
                continue;
            }
            let index = root.join(&case.library).join("index.js");
            let run = Command::new(&node)
                .arg(&index)
                .current_dir(&out)
                .output()
                .unwrap();
            kit::check_case(&mut failures, "js", &case.key, &run, &case);
            // Ill-typed code runs as written, which tsc would reject.
            if kit::ill_typed(&case) {
                continue;
            }
            checked.extend(
                files
                    .iter()
                    .filter(|f| f.path.ends_with(".js") && !f.path.contains("/test/"))
                    .map(|f| root.join(&f.path)),
            );
            if case.key == "async-turns" {
                checked.push(host_interop(&node, &root, &case.expected, &mut failures));
            }
            if case.key == "modules" {
                checked.push(host_copies(&node, &root, &mut failures));
            }
        }
        failures.extend(stack_trace(&node, &out));
        if let Some(tsc) = &tsc {
            // Declarations for the runtime, beside its modules, generated
            // from a copy outside `node_modules`, which tsc won't emit for.
            let source = out.join("temper-core");
            kit::copy_dir(&runtime(), &source, &[]);
            let emit = Command::new(tsc)
                .args(["--allowJs", "--declaration", "--emitDeclarationOnly"])
                .args(["--module", "nodenext", "--target", "es2022", "--outDir"])
                .arg(&core)
                .arg(source.join("index.js"))
                .current_dir(&out)
                .output()
                .unwrap();
            if !core.join("index.d.ts").exists() {
                failures.push(format!(
                    "tsc made no declarations for the runtime:\n{}",
                    String::from_utf8_lossy(&emit.stdout)
                ));
            } else {
                let check = Command::new(tsc)
                    .arg("-p")
                    .arg(tsc_check_config(&out, &checked))
                    .current_dir(&out)
                    .output()
                    .unwrap();
                if !check.status.success() {
                    failures.push(format!(
                        "tsc --checkJs --strict:\n{}{}",
                        String::from_utf8_lossy(&check.stdout),
                        String::from_utf8_lossy(&check.stderr)
                    ));
                }
            }
        }
        kit::assert_none(&failures);
    });
}

/// std's package is named `@temperlang/std`, as its importers name it
/// and as Kotlin's is, so Node finds it in a workspace's `node_modules`.
#[test]
fn std_package_name() {
    kit::with_stack(|| {
        let files = translate(&kit::std_program(), &JS).unwrap();
        let package = files.iter().find(|f| f.path == "std/package.json");
        let text = &package.expect("std/package.json").text;
        assert!(text.contains("\"name\": \"@temperlang/std\""), "{text}");
    });
}

/// A std class whose constructor JS connects is made by the host, so
/// its shell declares no private fields, which only that constructor
/// would set (tsc's TS2564); one with private fields must connect every
/// member too, or a member's Temper body would read a field the shell
/// lacks.
#[test]
fn host_made_std_classes_are_shells() {
    use temper_tmpl::Node;
    use temper_tmpl::qname::connected_member_node;
    kit::with_stack(|| {
        let p = kit::std_program();
        let connects = temper_be_js::connected::connects_std;
        let mut host_made = Vec::new();
        for module in &p.modules {
            for item in module.all_items() {
                let Node::Class { decl, members, .. } = p.nodes.get(item) else {
                    continue;
                };
                let members = p.nodes.list(members);
                let is_constructor = |&m: &temper_tmpl::NodeId| match p.nodes.get(m) {
                    Node::Method { decl, .. } | Node::AbstractMethod { decl, .. } => {
                        p.decls.get(decl).kind == temper_tmpl::DeclKind::Constructor
                    }
                    _ => false,
                };
                let made = (members.iter())
                    .any(|m| is_constructor(m) && connected_member_node(&p, *m, connects));
                if !made {
                    continue;
                }
                let name = p.strings.get(p.decls.get(decl).name).to_string();
                let private = (members.iter()).any(|&m| match p.nodes.get(m) {
                    Node::Field { decl } => p
                        .decls
                        .get(decl)
                        .facts
                        .contains(temper_tmpl::Facts::PRIVATE),
                    _ => false,
                });
                if !private {
                    continue;
                }
                for &m in members {
                    let is_member = matches!(
                        p.nodes.get(m),
                        Node::Method { .. } | Node::AbstractMethod { .. }
                    );
                    assert!(
                        !is_member || connected_member_node(&p, m, connects),
                        "{name}: a member isn't connected"
                    );
                }
                host_made.push(name);
            }
        }
        host_made.sort();
        assert_eq!(host_made, ["BitVector", "Queue"]);
        let files = translate(&p, &JS).unwrap();
        let collections = files
            .iter()
            .find(|f| f.path.ends_with("collections.internal.js"));
        let text = &collections.expect("std's collections.internal.js").text;
        for class in ["Queue", "BitVector"] {
            let start = text.find(&format!("class {class} ")).expect(class);
            let body = &text[start..];
            let body = &body[..body.find("\n}").unwrap_or(body.len())];
            assert!(
                !body.contains('#'),
                "{class} declares private fields:\n{body}"
            );
        }
    });
}

/// An app that imports only `greet` from `tree-shaking`, bundled by
/// esbuild, keeps none of the library's classes or values but `Noisy`'s,
/// whose constructor logs as the library loads.
#[test]
fn bundles_drop_unused() {
    let Some(node) = kit::tool("NODE", "node") else {
        kit::missing("no Node (on PATH, or named by NODE)");
        return;
    };
    let Some(esbuild) = kit::tool("ESBUILD", "esbuild") else {
        kit::missing("bundling: no esbuild (on PATH, or named by ESBUILD)");
        return;
    };
    kit::with_stack(move || {
        let out = PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("be-js-bundle");
        let _ = fs::remove_dir_all(&out);
        let modules = out.join("node_modules");
        kit::copy_dir(&runtime(), &modules.join("@temperlang/core"), &[]);
        let case = own_program("tree-shaking");
        let files = generate(&case);
        kit::write_files(
            &modules,
            files.iter().map(|f| (f.path.as_str(), f.text.as_str())),
        );
        let entry = out.join("app.mjs");
        fs::write(
            &entry,
            "import { greet } from \"tree-shaking\";\nconsole.log(greet(\"app\"));\n",
        )
        .unwrap();
        let bundle = out.join("bundle.mjs");
        let built = Command::new(&esbuild)
            .args([
                "--bundle",
                "--format=esm",
                "--platform=node",
                "--log-level=warning",
            ])
            .arg(format!("--outfile={}", bundle.display()))
            .arg(&entry)
            .current_dir(&out)
            .output()
            .unwrap();
        assert!(
            built.status.success(),
            "esbuild:\n{}",
            String::from_utf8_lossy(&built.stderr)
        );
        let text = fs::read_to_string(&bundle).unwrap();
        let mut failures = Vec::new();
        for gone in [
            "Shape",
            "Square",
            "Circle",
            "Unit",
            "unitSquare",
            "symbols",
            "scales",
        ] {
            if text.contains(gone) {
                failures.push(format!("the bundle keeps {gone}"));
            }
        }
        for kept in ["Noisy = class", "Noisy$instance", "made "] {
            if !text.contains(kept) {
                failures.push(format!("the bundle lacks {kept}"));
            }
        }
        let run = Command::new(&node).arg(&bundle).output().unwrap();
        let logged = ["made first", "hello tree", "hello app"].map(String::from);
        kit::check_log(&mut failures, "bundle", &run, &logged);
        if !failures.is_empty() {
            failures.push(format!("bundle.mjs:\n{text}"));
        }
        kit::assert_none(&failures);
    });
}
