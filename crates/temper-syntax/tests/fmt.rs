//! `temper fmt` tests.
//!
//! - `cases_format_as_expected` checks each case in `tests/fmt/*.cases`
//!   (format: `tests/common/mod.rs`, separator `--- formatted`): the
//!   formatted text, or `error: ` and the message when the input is left
//!   alone. `UPDATE_SNAPSHOTS=1` accepts new output for review.
//! - `repo_files_format_safely` formats every Temper file in the repository
//!   in memory, and checks that formatting is idempotent and keeps the parse
//!   tree, comments and markdown prose (the formatter checks those itself
//!   and refuses otherwise, so a refusal fails the test), and, apart from
//!   the formatter's own check, that only space changed ([`only_space_changed`]).
//! - `mutated_inputs_format_safely` does the same for the formatter,
//!   parser and lexer cases, as written (so formatting them twice changes
//!   nothing) and randomly edited (`FMT_FUZZ_SEED`, `FMT_FUZZ_ROUNDS`, and
//!   `FMT_FUZZ_CASE` for one case's name, as a failure's rerun line says;
//!   each mutant is seeded alone), which also exercises the refusal for
//!   code that doesn't parse; a share of the mutants must still parse, so
//!   the test can't pass by refusing them all. The checks of its own are
//!   in `tests/common/fmt.rs`, shared with the language server's range
//!   formatting tests.
//! - `formatting_time_grows_linearly` checks that formatting four times
//!   the code takes about four times as long (under eight, where quadratic
//!   work takes sixteen), on long lines, deep nesting, chained trailing
//!   blocks, strings, comments, `fmt: off` regions, lists, infix chains
//!   and markdown code blocks; `deep_nesting_caps_indentation`, that
//!   indentation stops growing past 256 bracket levels, and that 20,000
//!   levels format in linear time.

mod common;

use common::fmt::{FMT_PIECES, off_regions, only_space_changed};
use common::{case_files, check_cases, env_number, mutate, rng_for};
use std::{fs, path::Path, time::Instant};
use temper_syntax::fmt::{FmtError, format, format_parsed};
use temper_syntax::lex::SourceKind;
use temper_syntax::parse::parse;

/// Formats twice, checking the second run changes nothing.
fn format_twice(text: &str, kind: SourceKind) -> Result<String, String> {
    let once = format(text, kind).map_err(|e| e.to_string())?;
    match format(&once, kind) {
        Ok(twice) if twice == once => Ok(once),
        Ok(twice) => Err(format!("not idempotent:\n{}", first_change(&once, &twice))),
        Err(e) => Err(format!("second run: {e}")),
    }
}

/// The first line that differs, for messages.
fn first_change(a: &str, b: &str) -> String {
    let i = a.lines().zip(b.lines()).take_while(|(x, y)| x == y).count();
    format!(
        "line {}:\n  once:  {:?}\n  twice: {:?}",
        i + 1,
        a.lines().nth(i),
        b.lines().nth(i)
    )
}

/// Formats twice, as [`format_twice`], and checks that only space changed.
fn format_checked(text: &str, kind: SourceKind) -> Result<String, String> {
    let once = format_twice(text, kind)?;
    only_space_changed(text, &once, kind)?;
    Ok(once)
}

/// The test's own checks catch what formatting must never do.
#[test]
fn only_space_changed_catches_changes() {
    let ok = |a: &str, b: &str| only_space_changed(a, b, SourceKind::Standalone);
    assert_eq!(ok("let x=1;\n", "let x = 1;\n"), Ok(()));
    assert!(ok("let x = 1;\n", "let x = 2;\n").is_err());
    // Merged tokens.
    assert!(ok("a - -b;\n", "a --b;\n").is_err());
    // A comment's lines keep their indentation relative to each other.
    let comment = "/*\n  a\n    b\n*/\nx;\n";
    assert_eq!(ok(comment, "  /*\n    a\n      b\n  */\nx;\n"), Ok(()));
    assert!(ok(comment, "/*\n  a\n  b\n*/\nx;\n").is_err());
    // A doc comment's text after its gutter, which may be added.
    let doc = "/**\n  a\n    * b\n*/\nx;\n";
    assert_eq!(ok(doc, "/**\n * a\n *   * b\n */\nx;\n"), Ok(()));
    assert!(ok(doc, "/**\n * a\n * b\n */\nx;\n").is_err());
    assert!(ok(doc, "/**\n * a\n *   * c\n */\nx;\n").is_err());
    // A region kept as written.
    let off = "// fmt: off\nlet  x=1;\n// fmt: on\nf( y );\n";
    assert_eq!(
        ok(off, "// fmt: off\nlet  x=1;\n// fmt: on\nf(y);\n"),
        Ok(())
    );
    assert!(ok(off, "// fmt: off\nlet x = 1;\n// fmt: on\nf(y);\n").is_err());
    let open = "f(\n  // fmt: off\n  a ,b,\n  c)\n";
    let standalone = |text| off_regions(text, SourceKind::Standalone);
    assert_eq!(standalone(open), ["  a ,b,\n"]);
    assert_eq!(standalone("// fmt: off\nx  ;  \n\n"), ["x  ;  "]);
    assert_eq!(standalone("// fmt: off\n  \n// fmt: on\n"), ["  \n"]);
    assert!(standalone("x;\n// fmt: off\n  \n").is_empty());
    // In markdown, up to its code block's end, and prose isn't code.
    let markdown = "```temper\n// fmt: off\nx  ;\n```\n\n    y ;\n// prose\n";
    assert_eq!(off_regions(markdown, SourceKind::Markdown), ["x  ;"]);
    let md = |a: &str, b: &str| only_space_changed(a, b, SourceKind::Markdown);
    assert!(md(markdown, &markdown.replace("x  ;", "x ;")).is_err());
}

/// Formatting a file with CRLF line breaks writes CRLF where it adds or
/// moves a line break, and at the end.
#[test]
fn crlf_files_keep_their_line_breaks() {
    let standalone = [
        ("a=1;\r\nb=2;", "a = 1;\r\nb = 2;\r\n"),
        ("a=1;\r\nb=2;\r\n\r\n\r\n", "a = 1;\r\nb = 2;\r\n"),
        ("f(a, b,);\r\n", "f(\r\n  a,\r\n  b,\r\n);\r\n"),
        ("f(\r\n  a, b);\r\n", "f(\r\n  a, b\r\n);\r\n"),
        ("f(a,\r\n  b);\r\n", "f(a, b);\r\n"),
        (
            "// c  \r\n/* a  \r\n b */\r\nx;",
            "// c\r\n/* a\r\n b */\r\nx;\r\n",
        ),
        (
            "if (a) {\r\n\r\n\r\ng();\r\n}",
            "if (a) {\r\n\r\n  g();\r\n}\r\n",
        ),
        (" \r\n\r\n", ""),
        // Mixed: lines keep their own, and an end added or rewritten is
        // CRLF if the file has any.
        ("a=1;\r\nb=2;\nc=3;\n", "a = 1;\r\nb = 2;\nc = 3;\r\n"),
        ("a=1;\nb=2;\r\n", "a = 1;\nb = 2;\r\n"),
    ];
    for (input, expected) in standalone {
        assert_eq!(
            format_checked(input, SourceKind::Standalone).as_deref(),
            Ok(expected),
            "{input:?}"
        );
    }
    let markdown = "Prose.\r\n\r\n```temper\r\n\r\n\r\nlet x=1;\r\nf(a,b,)\r\n\r\n\r\n```\r\n";
    assert_eq!(
        format_checked(markdown, SourceKind::Markdown).as_deref(),
        Ok("Prose.\r\n\r\n```temper\r\n\r\nlet x = 1;\r\nf(\r\n  a,\r\n  b,\r\n)\r\n\r\n```\r\n")
    );
}

/// A doc comment's gutter keeps a file's CRLF line breaks.
#[test]
fn doc_gutter_keeps_crlf() {
    let text = "class C {\r\n/**\r\n  a  \r\n\r\n    b\r\n*/\r\nlet x;\r\n}\r\n";
    assert_eq!(
        format(text, SourceKind::Standalone),
        Ok(
            "class C {\r\n  /**\r\n   * a\r\n   *\r\n   *   b\r\n   */\r\n  let x;\r\n}\r\n"
                .to_string()
        )
    );
}

/// A lone `\r`, a line break to some editors but not to Temper, is
/// refused, with a message saying where, rather than formatted as one
/// line (or edited where an editor counts other lines).
#[test]
fn lone_carriage_returns_are_refused() {
    for (text, kind, line) in [
        ("let a=1;\rlet b=2;\r", SourceKind::Standalone, 1),
        ("let a = 1;\r\nlet b = 2;\r", SourceKind::Standalone, 2),
        ("let s = \"a\rb\";\n", SourceKind::Standalone, 1),
        ("Prose\rmore.\n\n    let a=1;\n", SourceKind::Markdown, 1),
    ] {
        let why = format(text, kind).map_err(|e| e.to_string());
        let expected = format!("line {line}: a carriage return without a line feed");
        assert!(
            why.as_ref().is_err_and(|e| e.contains(&expected)),
            "{text:?}: {why:?}"
        );
    }
    // CRLF alone is fine.
    assert_eq!(
        format("let a=1;\r\n", SourceKind::Standalone).as_deref(),
        Ok("let a = 1;\r\n")
    );
}

/// Brackets nested past 256 levels, which no real code reaches, format
/// as others do, but indent no further: each line's indentation level is
/// its bracket depth up to 256, so a line's indentation, continuation
/// steps included, stays under a constant, and output grows at most
/// linearly with the input.
#[test]
fn deep_nesting_caps_indentation() {
    // Each line at two spaces per bracket open before it (one less if it
    // starts with a close bracket), up to 256 levels.
    let check_levels = |text: &str| {
        let mut depth: usize = 0;
        for (i, line) in text.lines().enumerate() {
            let code = line.trim_start();
            let starts_closed = code.starts_with([']', '}', ')']);
            let level = depth.saturating_sub(usize::from(starts_closed)).min(256);
            let indent = line.len() - code.len();
            assert_eq!(indent, 2 * level, "line {}: {line:?}", i + 1);
            depth += code.matches(['[', '{', '(']).count();
            depth -= code.matches([']', '}', ')']).count();
        }
    };
    let lists = |n: usize| format!("let x={}1{};\n", "[\n".repeat(n), "]".repeat(n));
    let blocks = |n: usize| format!("{}a;\n{}\n", "f {\n".repeat(n), "}".repeat(n));
    for make in [lists, blocks] {
        for n in [255, 256, 257, 300] {
            let text = format_checked(&make(n), SourceKind::Standalone).unwrap();
            check_levels(&text);
        }
    }
    // Continuation lines, which indent past their statement's, and
    // multi-quoted strings' `:` lines, which indent for the brackets they
    // open, at every level: past the cap, lines indent no further.
    let shapes: [fn(usize) -> String; 4] = [
        lists,
        |n| format!("let x = {}1{};\n", "a +\n(\n".repeat(n), ")".repeat(n)),
        |n| format!("let x = a{};\n", "+\nf(b".repeat(n) + &")".repeat(n)),
        |n| {
            format!(
                "let s = \"\"\"\n  \"x\n{}  :\n{};\n",
                "  :f(\n".repeat(n),
                "  :)\n".repeat(n)
            )
        },
    ];
    for make in shapes {
        let widest = |n: usize| {
            let text = format_checked(&make(n), SourceKind::Standalone).unwrap();
            text.lines().map(|l| l.len() - l.trim_start().len()).max()
        };
        assert_eq!(widest(1_000), widest(20_000), "{}", &make(1)[..20]);
        // Linear time: four times the nesting, about four times as long
        // (as in `formatting_time_grows_linearly`).
        let time = |text: &str| {
            let start = Instant::now();
            format(text, SourceKind::Standalone).unwrap();
            start.elapsed().as_secs_f64()
        };
        let (small, large) = (make(5_000), make(20_000));
        let (mut once, mut more) = (f64::INFINITY, f64::INFINITY);
        for _ in 0..5 {
            once = once.min(time(&small));
            more = more.min(time(&large));
        }
        let message = format!("{:.1} ms, then {:.1} ms", once * 1e3, more * 1e3);
        println!("{message}");
        assert!(more < 8.0 * once.max(0.002), "{message}");
    }
}

/// Formatting time grows linearly with the code, on one long line and in
/// deep nesting too. Formatting four times as much should take about four
/// times as long, and quadratic work sixteen; the bound, eight, is twice
/// from each, so timing noise on a busy machine or CI runner doesn't fail
/// linear work, and quadratic work can't pass. Each size is timed at its
/// best of five runs, the two sizes taking turns so a busy spell slows
/// both. Nested shapes repeat, each 200 brackets deep, under the
/// indentation cap (`deep_nesting_caps_indentation` times deeper ones).
#[test]
fn formatting_time_grows_linearly() {
    let items = |n: usize, item: fn(usize) -> String, between: &str| {
        (0..n).map(item).collect::<Vec<_>>().join(between)
    };
    let make = |what: &str, n: usize| match what {
        "a list on one line" => format!("let x = f({});\n", items(n, |i| format!("a{i}"), ", ")),
        "statements on one line" => items(n, |i| format!("let x{i} = {i};"), "") + "\n",
        // Each to start a line of its own, in a block over several lines.
        "statements to split" => format!("let x = 0;\n{}\n", items(n, |i| format!("f({i});"), "")),
        "nested parentheses" => {
            format!("let x = {}1{};\n", "(".repeat(200), ")".repeat(200)).repeat(n / 200)
        }
        "nested blocks" => {
            format!("{}{}\n", "if (a) {".repeat(200), "}".repeat(200)).repeat(n / 200)
        }
        // Each with its contents to put on lines of their own.
        "blocks to split" => "if (a) { b(); c()\n}\n".repeat(n),
        // Each one's only statement hugging its braces.
        "nested hugging blocks" => {
            format!("{}a()\n{}\n", "run { x => ".repeat(200), "} ".repeat(200)).repeat(n / 200)
        }
        // Headers in headers: each function literal a default value in
        // the parameters of the one around it, two brackets each.
        "nested headers" => format!(
            "{}{}\n",
            items(100, |i| format!("let f{i}(a: Int = fn {{ "), ""),
            "}) {} ".repeat(100)
        )
        .repeat(n / 200),
        // Each call's header holding all the calls before it.
        "chained trailing blocks" => format!("let x = a{};\n", ".f { 1 }".repeat(n)),
        "chained trailing blocks on lines" => format!("let x = a{};\n", "\n.f { 1 }".repeat(n)),
        "interpolations" => format!("let s = \"{}\";\n", "${ f(x) } and ".repeat(n)),
        // Shapes of several lines each, a quarter as many.
        "multi-quoted strings" => {
            "if (a) {\nlet s = \"\"\"\n    \"a ${x}\n  :if (b) {\n    \"c\n  :}\n;\n}\n"
                .repeat(n / 4)
        }
        "doc comments" => "class C {\n/**\n  a\n    * b\n\n*/\nlet x;\n}\n".repeat(n / 4),
        "block comments" => "if (a) {\n/*\n  a\n    b\n*/\nf();\n}\n".repeat(n / 4),
        "fmt: off regions" => "// fmt: off\nlet  x=1;\n// fmt: on\nlet  y=2;\n".repeat(n / 4),
        // One list, split an item per line by its trailing comma.
        "a list split by its trailing comma" => {
            format!("f({},);\n", items(n, |i| format!("a{i}"), ", "))
        }
        // One list, hugged: its items over many lines onto one.
        "a hugged list over lines" => format!("f(\n{}\n);\n", items(n, |i| format!("a{i}"), ",\n")),
        "an infix chain over lines" => {
            format!("let x = a{};\n", items(n, |i| format!("\n+ b{i}"), ""))
        }
        // The parser is quadratic in the number of code blocks, so a
        // quarter as many, where formatting's own pass dominates.
        "markdown code blocks" => "Prose  .\n\n```temper\nlet x=1;\n```\n".repeat(n / 4),
        _ => "// c\n".repeat(4 * n) + "x;\n",
    };
    let inputs = [
        "a list on one line",
        "statements on one line",
        "statements to split",
        "nested parentheses",
        "nested blocks",
        "blocks to split",
        "nested hugging blocks",
        "nested headers",
        "chained trailing blocks",
        "chained trailing blocks on lines",
        "multi-quoted strings",
        "interpolations",
        "doc comments",
        "block comments",
        "fmt: off regions",
        "a list split by its trailing comma",
        "a hugged list over lines",
        "an infix chain over lines",
        "markdown code blocks",
        "comment lines",
    ];
    let (n, step, bound) = (1000, 4, 8.0);
    for what in inputs {
        let (small, large) = (make(what, n), make(what, step * n));
        let kind = match what.starts_with("markdown") {
            true => SourceKind::Markdown,
            false => SourceKind::Standalone,
        };
        let time = |text: &str| {
            let start = Instant::now();
            format(text, kind).unwrap();
            start.elapsed().as_secs_f64()
        };
        let (mut once, mut more) = (f64::INFINITY, f64::INFINITY);
        for _ in 0..5 {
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
        assert!(more < bound * once.max(0.002), "{message}");
    }
}

/// Only `UPDATE_SNAPSHOTS=1` updates the goldens, not any value.
#[test]
fn snapshots_update_only_when_asked() {
    assert!(common::updating(Some("1")));
    for value in [None, Some("0"), Some(""), Some("false")] {
        assert!(!common::updating(value), "{value:?}");
    }
}

#[test]
fn cases_format_as_expected() {
    check_cases("tests/fmt", "formatted", |case| {
        match format(&case.input, case.kind) {
            Ok(text) => text,
            Err(error) => format!("error: {error}\n"),
        }
    });
}

#[test]
fn repo_files_format_safely() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut files = Vec::new();
    for dir in ["lib", "crates", "benchmarks", "site"] {
        temper_files(&root.join(dir), &mut files);
    }
    assert!(files.len() > 100, "found only {} files", files.len());
    let mut failures = Vec::new();
    let mut formatted = 0;
    for path in &files {
        let text = fs::read_to_string(path).unwrap();
        let kind = if path.to_string_lossy().ends_with(".md") {
            SourceKind::Markdown
        } else {
            SourceKind::Standalone
        };
        match format_checked(&text, kind) {
            Ok(_) => formatted += 1,
            // Some test inputs are deliberately malformed.
            Err(_)
                if matches!(
                    format(&text, kind),
                    Err(FmtError::Unparseable(_) | FmtError::Unsupported(_))
                ) => {}
            Err(e) => failures.push(format!("{}: {e}", path.display())),
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
    assert!(
        formatted * 10 > files.len() * 9,
        "formatted only {formatted} of {}",
        files.len()
    );
}

#[test]
fn mutated_inputs_format_safely() {
    let seed = env_number("FMT_FUZZ_SEED", 1);
    let rounds = env_number("FMT_FUZZ_ROUNDS", 20);
    let only = std::env::var("FMT_FUZZ_CASE").ok();
    let pieces: Vec<&str> = (common::PIECES.iter()).chain(FMT_PIECES).copied().collect();
    // How many inputs were formatted, and how many refused as not parsing.
    let (mut formatted, mut refused) = (0, 0);
    for (dir, separator) in [
        ("tests/fmt", "formatted"),
        ("tests/parse", "tree"),
        ("tests", "tokens"),
    ] {
        for (_, cases) in case_files(dir, separator) {
            for case in cases {
                if only.as_ref().is_some_and(|name| *name != case.name) {
                    continue;
                }
                for round in 0..=rounds {
                    let text = if round == 0 {
                        case.input.clone()
                    } else {
                        let what = [dir, &case.file, &case.name, &round.to_string()];
                        mutate(&case.input, &pieces, &mut rng_for(seed, &what))
                    };
                    for kind in [SourceKind::Standalone, SourceKind::Markdown] {
                        if let Err(FmtError::Unparseable(_) | FmtError::Unsupported(_)) =
                            format(&text, kind)
                        {
                            refused += 1;
                            continue;
                        }
                        if let Err(e) = format_checked(&text, kind) {
                            panic!(
                                "{dir}/{} case {:?} round {round} as {kind:?}: {e}\n\
                                 input: {text:?}\nrerun: FMT_FUZZ_SEED={seed} \
                                 FMT_FUZZ_ROUNDS={round} FMT_FUZZ_CASE={:?} cargo test \
                                 -p temper-syntax --test fmt mutated_inputs_format_safely",
                                case.file, case.name, case.name
                            );
                        }
                        formatted += 1;
                    }
                }
            }
        }
    }
    println!("seed {seed}: {formatted} inputs formatted, {refused} refused as not parsing");
    assert!(
        only.is_some() || formatted * 4 >= formatted + refused,
        "seed {seed}: only {formatted} of {} inputs parse",
        formatted + refused
    );
}

fn temper_files(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    let mut entries: Vec<_> = entries.map(|e| e.unwrap().path()).collect();
    entries.sort();
    for path in entries {
        let name = path.file_name().unwrap().to_string_lossy().to_string();
        if path.is_dir() {
            if !matches!(
                name.as_str(),
                "target" | "temper.out" | "node_modules" | "build"
            ) {
                temper_files(&path, out);
            }
        } else if name.ends_with(".temper") || name.ends_with(".temper.md") {
            out.push(path);
        }
    }
}

/// Times formatting the largest files in core and std, which the language
/// server will do on save (budget: tens of milliseconds each, in release),
/// and parsing them alone: formatting parses twice (the second time to
/// check the result), and the rest is the formatter's own pass.
/// Run with `cargo test --release --test fmt -- --ignored --nocapture`.
#[test]
#[ignore]
fn format_speed() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../lib");
    let mut files = Vec::new();
    temper_files(&root, &mut files);
    files.sort_by_key(|p| std::cmp::Reverse(fs::metadata(p).unwrap().len()));
    for path in files.iter().take(4) {
        let text = fs::read_to_string(path).unwrap();
        let kind = if path.to_string_lossy().ends_with(".md") {
            SourceKind::Markdown
        } else {
            SourceKind::Standalone
        };
        let rounds = 20;
        let start = std::time::Instant::now();
        for _ in 0..rounds {
            format_parsed(&parse(&text, kind), kind).unwrap();
        }
        let ms = start.elapsed().as_secs_f64() * 1000.0 / rounds as f64;
        let start = std::time::Instant::now();
        for _ in 0..rounds {
            parse(&text, kind);
        }
        let parsing = start.elapsed().as_secs_f64() * 1000.0 / rounds as f64;
        let name = path.strip_prefix(&root).unwrap().display();
        println!(
            "{name}: {} KiB, {} lines, {ms:.1} ms (parsing once {parsing:.1} ms)",
            text.len() / 1024,
            text.lines().count()
        );
    }
}
