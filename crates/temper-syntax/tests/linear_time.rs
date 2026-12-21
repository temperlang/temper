//! Parsing time grows linearly with the code: `parsing_time_grows_linearly`
//! times inputs that once took quadratic time, long chains nesting to the
//! right and many literate code blocks. A test binary of its own, so the
//! property fuzzers in `parse.rs` don't run beside it and skew its timings.

use temper_syntax::lex::SourceKind;
use temper_syntax::parse::parse;

/// Parsing time grows linearly with the code, in long chains that nest
/// deeply to the right and in many literate code blocks. Parsing four
/// times as much should take about four times as long, and quadratic work
/// sixteen; the bound, eight, is twice from each, so timing noise on a busy
/// machine or CI runner doesn't fail linear work, and quadratic work can't
/// pass. Each size is timed at its best of five runs, the two sizes taking
/// turns so a busy spell slows both.
#[test]
fn parsing_time_grows_linearly() {
    let items = |n: usize, item: fn(usize) -> String, between: &str| {
        (0..n).map(item).collect::<Vec<_>>().join(between)
    };
    let make = |what: &str, n: usize| match what {
        // Chains that nest to the right, a level each.
        "an else-if chain" => format!("if (a) {{}}{}\n", " else if (a) {}".repeat(n)),
        "an && chain" => format!("let x = {};\n", items(n, |i| format!("b{i}"), " && ")),
        "an && chain of comparisons" => {
            format!("let x = {};\n", items(n, |i| format!("a < b{i}"), " && "))
        }
        "an assignment chain" => format!("{}1;\n", items(n, |i| format!("a{i} = "), "")),
        // Many blocks, each with its prose, four times as many.
        "markdown fenced code blocks" => "Prose.\n\n```temper\nlet x = 1;\n```\n".repeat(4 * n),
        "markdown indented code blocks" => "Prose.\n\n    let x = 1;\n\n".repeat(4 * n),
        _ => items(n, |i| format!("let x{i} = f({i});\n"), ""),
    };
    let shapes = [
        "an else-if chain",
        "an && chain",
        "an && chain of comparisons",
        "an assignment chain",
        "markdown fenced code blocks",
        "markdown indented code blocks",
        "a long statement list",
    ];
    let (n, step, bound) = (1000, 4, 8.0);
    let mut slow = Vec::new();
    for what in shapes {
        let (small, large) = (make(what, n), make(what, step * n));
        let kind = match what.starts_with("markdown") {
            true => SourceKind::Markdown,
            false => SourceKind::Standalone,
        };
        let time = |text: &str| {
            let start = std::time::Instant::now();
            let parsed = parse(text, kind);
            assert!(parsed.errors().is_empty(), "{what}: {:?}", parsed.errors());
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
        if more >= bound * once.max(0.002) {
            slow.push(message);
        }
    }
    assert!(slow.is_empty(), "grew faster than linearly: {slow:#?}");
}
