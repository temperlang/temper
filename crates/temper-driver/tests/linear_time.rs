//! Building time grows linearly with the code, from source text through
//! the frontend, tmpl, naming, and every backend's translation.
//!
//! `building_time_grows_linearly` times each shape at two sizes. Building
//! four times as much should take about four times as long, and quadratic
//! work sixteen; the bound, eight, is twice from each, so timing noise on
//! a busy machine or CI runner doesn't fail linear work, and quadratic
//! work can't pass. Each size is timed at its best of three runs, the two
//! sizes taking turns so a busy spell slows both. Every slow shape is
//! listed, not only the first. temper-syntax's `parsing_time_grows_linearly`
//! does the same for parsing alone.

use temper_driver::{Registry, checked, interface, translate};
use temper_frontend::library::{Level, Library};
use temper_frontend::project::load_imports;
use temper_frontend::settle::settle;
use temper_frontend::sources::Sources;
use temper_syntax::lex::SourceKind;

/// `n` items, each made from its index, joined.
fn items(n: usize, item: impl Fn(usize) -> String) -> String {
    (0..n).map(item).collect()
}

/// A shape's source files at size `n`, by their paths, which say which
/// module each is in and whether it's Markdown.
fn make(what: &str, n: usize) -> Vec<(String, String)> {
    let text = match what {
        // Once quadratic: each same-named declaration's numbered name
        // tried every number taken before it. Names are numbered across
        // the module, so a block's local does; a module's top-level
        // names are declared once.
        "the same name in many blocks" => "do { let x = 1; }\n".repeat(n),
        "the same name in many markdown blocks" => {
            let text = "Prose.\n\n```temper\ndo { let x = 1; }\n```\n".repeat(n);
            return vec![("a.temper.md".into(), text)];
        }
        // Once quadratic in Java, Lua, C#, and C++: each module's
        // translator derived the whole program's names again. Modules
        // are named by letters, as C++ names their init functions without
        // digits.
        "many modules" => {
            let module = |i: usize| -> String {
                let (a, b) = (b'a' + (i / 26) as u8, b'a' + (i % 26) as u8);
                String::from_utf8(vec![b'm', a, b]).unwrap()
            };
            return (0..n)
                .map(|i| {
                    let text = format!("export let f{i}(a: Int): Int {{ a + {i} }}\n");
                    (format!("{}/a.temper", module(i)), text)
                })
                .collect();
        }
        // Baselines.
        "distinct top-level names" => items(n, |i| format!("let x{i} = {i};\n")),
        "many functions" => items(n, |i| format!("let f{i}(a: Int): Int {{ a + {i} }}\n")),
        "a long function body" => format!(
            "export let f(a: Int): Int {{\n  var s = a;\n{}  s\n}}\n",
            items(n, |i| format!("  s += {i};\n"))
        ),
        // Once quadratic in Rust: each local's `mut` counted its
        // assignments over the whole function. In blocks, as Lua allows
        // only 200 locals at once.
        "many locals in one function" => format!(
            "export let f(a: Int): Int {{\n{}  a\n}}\n",
            items(n, |i| format!("  if (a > {i}) {{ let a{i} = a + {i}; }}\n"))
        ),
        "many classes with members" => items(n, |i| {
            format!("class C{i}(public a: Int) {{\n  public b(): Int {{ a + {i} }}\n}}\n")
        }),
        "many imports of the same module" => {
            items(n, |i| format!("let rx{i} = import(\"std/regex\");\n"))
        }
        "a long string template" => format!(
            "export let f(a: Int): String {{ \"{}\" }}\n",
            items(n, |_| "${a}".into())
        ),
        _ => unreachable!("{what}"),
    };
    vec![("a.temper".into(), text)]
}

/// Builds a library from its files for every backend.
fn build(files: &[(String, String)]) {
    let settled = settled(files);
    let program = checked(&settled, "a").unwrap();
    for backend in Registry::built_in().all() {
        let _ = interface(&program, backend);
        translate(&program, backend, None).unwrap();
    }
}

/// A library settled from its files, without errors.
fn settled(files: &[(String, String)]) -> temper_frontend::settle::Settled {
    let mut library = Library::new();
    for (path, text) in files {
        let kind = match path.ends_with(".md") {
            true => SourceKind::Markdown,
            false => SourceKind::Standalone,
        };
        library.add_file(path, text, kind);
    }
    load_imports(&Sources::standard(), &mut library);
    let settled = settle(library);
    let errors: Vec<_> = (settled.library.diagnostics.iter())
        .filter(|d| d.level == Level::Error)
        .take(3)
        .collect();
    assert!(errors.is_empty(), "{errors:?}");
    settled
}

#[test]
fn building_time_grows_linearly() {
    // Sizes small enough for debug builds, which CI tests, and large
    // enough that quadratic work dominates. Deep nesting isn't here: it
    // grows a little faster than linearly, but the parser's depth cap
    // bounds it.
    let shapes = [
        ("the same name in many blocks", 250),
        ("the same name in many markdown blocks", 250),
        ("distinct top-level names", 250),
        ("many functions", 125),
        ("a long function body", 500),
        ("many locals in one function", 250),
        ("many classes with members", 50),
        ("many imports of the same module", 250),
        ("a long string template", 250),
        ("many modules", 40),
    ];
    assert_linear(shapes.to_vec(), build);
}

/// Times `work` on each shape at two sizes, as the module's doc says,
/// and fails listing every shape that grew faster than linearly.
fn assert_linear(shapes: Vec<(&'static str, usize)>, work: fn(&[(String, String)])) {
    let (step, bound) = (4, 8.0);
    // Room for the settle loop's recursion over long statement lists in
    // debug builds, as temper-frontend's to_tmpl tests give it.
    let slow = std::thread::Builder::new()
        .stack_size(64 << 20)
        .spawn(move || {
            let mut slow = Vec::new();
            for (what, n) in shapes {
                let small = make(what, n);
                let large = make(what, step * n);
                let time = |files: &[(String, String)]| {
                    let start = std::time::Instant::now();
                    work(files);
                    start.elapsed().as_secs_f64()
                };
                let (mut once, mut more) = (f64::INFINITY, f64::INFINITY);
                for _ in 0..3 {
                    once = once.min(time(&small));
                    more = more.min(time(&large));
                }
                let message = format!(
                    "{what}: {n}: {:.1} ms, {}: {:.1} ms",
                    once * 1e3,
                    step * n,
                    more * 1e3
                );
                println!("{message}");
                // The floor keeps a tiny first timing from making the bound tiny.
                if more >= bound * once.max(0.005) {
                    slow.push(message);
                }
            }
            slow
        })
        .unwrap()
        .join()
        .unwrap();
    assert!(slow.is_empty(), "grew faster than linearly: {slow:#?}");
}

/// Settling alone, at sizes where work done for each top-level name
/// that looks at every other one shows, which translating every backend
/// would bury at the sizes above.
#[test]
fn settling_time_grows_linearly() {
    // Once quadratic: checking a top-level name for an earlier one of
    // the same name scanned all the module's names.
    let shapes = vec![("distinct top-level names", 8000)];
    assert_linear(shapes, |files| drop(settled(files)));
}
