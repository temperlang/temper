use super::*;

/// The safety check catches what formatting must never do.
#[test]
fn check_refuses_changed_code() {
    let original = parse("let x = a - -b; // note\nf(x)\n", SourceKind::Standalone);
    let ok = |text: &str| check_same(&original, text, SourceKind::Standalone);
    assert_eq!(ok("let x = a - -b; // note\nf(x)\n"), Ok(()));
    assert_eq!(ok("  let x  =  a - -b;   // note\n\n\nf( x )"), Ok(()));
    // A lost comment, and merged tokens.
    assert!(ok("let x = a - -b;\nf(x)\n").is_err());
    assert!(ok("let x = a --b; // note\nf(x)\n").is_err());
    let markdown = parse("Prose.\n\n    let x = 1;\n", SourceKind::Markdown);
    let md = |text: &str| check_same(&markdown, text, SourceKind::Markdown);
    assert_eq!(md("Prose.\n\n    let x  = 1;\n"), Ok(()));
    assert!(md("Prose!\n\n    let x = 1;\n").is_err());
    // Code indented less, which turns it into prose.
    assert!(md("Prose.\n\n   let x = 1;\n").is_err());
}

/// The same tokens in a different tree: a line break before `{` ends
/// the call, so it's no longer a block argument.
#[test]
fn check_refuses_a_different_tree() {
    let original = parse("f() { x }\n", SourceKind::Standalone);
    let ok = |text: &str| check_same(&original, text, SourceKind::Standalone);
    assert_eq!(ok("f() {\n  x\n}\n"), Ok(()));
    assert_eq!(
        ok("f()\n{ x }\n"),
        Err(FmtError::Unsafe("the parse tree differs".to_string()))
    );
    assert_eq!(
        ok("f() { x\n"),
        Err(FmtError::Unsafe("the result doesn't parse".to_string()))
    );
}

/// A comment's lines may move together, but not apart.
#[test]
fn check_keeps_comments_lines_relative_indentation() {
    let original = parse("/*\n  a\n    b\n*/\nx;\n", SourceKind::Standalone);
    let ok = |text: &str| check_same(&original, text, SourceKind::Standalone);
    assert_eq!(ok("  /*\n    a\n      b\n  */\nx;\n"), Ok(()));
    assert_eq!(ok("/*\n  a   \n    b\n*/\nx;\n"), Ok(()));
    assert!(ok("/*\n  a\n  b\n*/\nx;\n").is_err());
    assert!(ok("/*\n    a\n  b\n*/\nx;\n").is_err());
    // Lines sharing no exact indentation can't move apart either.
    let tabs = parse("/*\n\t a\n  b\n*/\nx;\n", SourceKind::Standalone);
    let ok = |text: &str| check_same(&tabs, text, SourceKind::Standalone);
    assert_eq!(ok("  /*\n  \t a\n    b\n  */\nx;\n"), Ok(()));
    assert!(ok("/*\n a\n  b\n*/\nx;\n").is_err());
    // A doc comment as the compiler reads it (`block_comment_content`):
    // its gutter lines up anew, and is added where missing.
    let doc = parse(
        "/**\n   * a\n   *\n   *  c\n */\nx;\n",
        SourceKind::Standalone,
    );
    let ok = |text: &str| check_same(&doc, text, SourceKind::Standalone);
    assert_eq!(ok("/**\n * a\n *\n *  c\n */\nx;\n"), Ok(()));
    assert!(ok("/**\n * a\n *\n * c\n */\nx;\n").is_err());
    // Stars not lined up, or not on every line, are text.
    let doc = parse("/**\n   * a\n  * b\n */\nx;\n", SourceKind::Standalone);
    let ok = |text: &str| check_same(&doc, text, SourceKind::Standalone);
    assert!(ok("/**\n * a\n * b\n */\nx;\n").is_err());
    let doc = parse(
        "/**\n  Options:\n  * fast\n*/\nx;\n",
        SourceKind::Standalone,
    );
    let ok = |text: &str| check_same(&doc, text, SourceKind::Standalone);
    assert_eq!(ok("/**\n * Options:\n * * fast\n */\nx;\n"), Ok(()));
    assert!(ok("/**\n * Options:\n * fast\n */\nx;\n").is_err());
    let doc = parse("/**\n  a\n\n    b\n*/\nx;\n", SourceKind::Standalone);
    let ok = |text: &str| check_same(&doc, text, SourceKind::Standalone);
    assert_eq!(ok("/**\n * a\n *\n *   b\n */\nx;\n"), Ok(()));
    assert!(ok("/**\n * a\n *\n * b\n */\nx;\n").is_err());
    assert!(ok("/**\n * a\n *   b\n */\nx;\n").is_err());
    // Stars indented more than a line without one are text too.
    let doc = parse("/**\n a\n   * b\n */\nx;\n", SourceKind::Standalone);
    let ok = |text: &str| check_same(&doc, text, SourceKind::Standalone);
    assert_eq!(ok("/**\n * a\n *   * b\n */\nx;\n"), Ok(()));
    assert!(ok("/**\n * a\n * b\n */\nx;\n").is_err());
    // Indentation is spaces and tabs only, other space is text.
    let wide = parse("/*\n\u{3000}a\n b\n*/\nx;\n", SourceKind::Standalone);
    let ok = |text: &str| check_same(&wide, text, SourceKind::Standalone);
    assert_eq!(ok("/*\n  \u{3000}a\n   b\n  */\nx;\n"), Ok(()));
    assert!(ok("/*\n\u{3000}a\nb\n*/\nx;\n").is_err());
}

/// Brackets nested past the cap indent their contents no further, so
/// each line's indentation stays under a constant and output grows at
/// most linearly with the input. Each shape, nested `n` levels, gives
/// its lines' indentation under a cap: 2 spaces a level, the level
/// being the bracket depth up to the cap, plus a step for a line
/// continuing a statement (`a +` then a line), and in multi-quoted
/// strings, `:` lines past the string's column. The result is
/// idempotent, and passed the safety check (`check_same`) in
/// `format_capped`.
#[test]
fn indentation_stops_at_the_cap() {
    type Shape = (fn(usize) -> String, fn(usize, usize) -> Vec<usize>);
    let shapes: [Shape; 5] = [
        // Each `[` and `1` a level deeper, the `]`s back out.
        (
            |n| format!("let x={}1{};\n", "[\n".repeat(n), "]".repeat(n)),
            |n, cap| {
                (0..=n)
                    .chain((0..n).rev())
                    .map(|d| 2 * d.min(cap))
                    .collect()
            },
        ),
        (
            |n| format!("{}a;\n{}\n", "f {\n".repeat(n), "}".repeat(n)),
            |n, cap| {
                (0..=n)
                    .chain((0..n).rev())
                    .map(|d| 2 * d.min(cap))
                    .collect()
            },
        ),
        // Each `(` continues the `a +` before it, a step further, and
        // its contents indent from its line: two steps a level.
        (
            |n| format!("let x = {}1{};\n", "a +\n(\n".repeat(n), ")".repeat(n)),
            |n, cap| {
                let lines = (0..n).flat_map(|k| [4 * k.min(cap) + 2, 4 * (k + 1).min(cap)]);
                let closes = (0..n).rev().map(|k| (4 * k + 2).min(4 * cap));
                [0].into_iter().chain(lines).chain(closes).collect()
            },
        ),
        // Each `f(b +` line continues the `b +` before it.
        (
            |n| format!("let x = a{};\n", "+\nf(b".repeat(n) + &")".repeat(n)),
            |n, cap| {
                let line = |k: usize| if k > cap { 4 * cap } else { 4 * k + 2 };
                [0].into_iter().chain((0..n).map(line)).collect()
            },
        ),
        // `:` lines a step past the string's column for each bracket
        // they opened (a `:` line starting with a close one less).
        (
            |n| {
                let (opens, closes) = ("  :f(\n".repeat(n), "  :)\n".repeat(n));
                format!("let s = \"\"\"\n  \"x\n{opens}  :\n{closes};\n")
            },
            |n, cap| {
                let opens = (0..=n).map(|k| 2 + 2 * k.min(cap));
                let closes = (0..n).rev().map(|k| 2 * (k + 1).min(cap));
                [0, 2]
                    .into_iter()
                    .chain(opens)
                    .chain(closes)
                    .chain([0])
                    .collect()
            },
        ),
    ];
    let kind = SourceKind::Standalone;
    let indents = |text: &str| -> Vec<usize> {
        text.lines()
            .map(|l| l.len() - l.trim_start().len())
            .collect()
    };
    for (make, expected) in shapes {
        for cap in [4, 8] {
            let widest = [20, 30].map(|n| {
                let once = format_capped(&parse(&make(n), kind), kind, cap).unwrap();
                let twice = format_capped(&parse(&once, kind), kind, cap).unwrap();
                assert_eq!(once, twice, "not idempotent:\n{once}");
                assert_eq!(indents(&once), expected(n, cap), "cap {cap}:\n{once}");
                indents(&once).into_iter().max()
            });
            assert_eq!(widest[0], widest[1], "cap {cap}: {:?}", make(1));
        }
    }
    // The real cap, 256 levels.
    let deep = format!("let x={}1{};\n", "[\n".repeat(260), "]".repeat(260));
    let text = format(&deep, kind).unwrap();
    assert_eq!(indents(&text).into_iter().max(), Some(2 * 256));
}
