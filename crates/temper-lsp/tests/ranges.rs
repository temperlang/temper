//! Range formatting changes only space, and keeps the parse tree: for
//! each formatter case's input, and mutants of it (`FMT_FUZZ_SEED`,
//! `FMT_FUZZ_ROUNDS`, `FMT_FUZZ_CASE`, as temper-syntax's fmt fuzzing),
//! formatting each range of one or two lines, as `textDocument/rangeFormatting`
//! does ([`range_edits`]), without the server's check of the result after,
//! which is only a backstop.

#[path = "../../temper-syntax/tests/common/mod.rs"]
mod common;

use common::fmt::{FMT_PIECES, only_space_changed};
use common::{PIECES, case_files, env_number, mutate, rng_for};
use temper_lsp::{apply_edits, range_edits};
use temper_syntax::fmt::{check_same, format_parsed};
use temper_syntax::parse::parse;

#[test]
fn range_formatting_changes_only_space() {
    let seed = env_number("FMT_FUZZ_SEED", 1);
    let rounds = env_number("FMT_FUZZ_ROUNDS", 3);
    let only = std::env::var("FMT_FUZZ_CASE").ok();
    let pieces: Vec<&str> = PIECES.iter().chain(FMT_PIECES).copied().collect();
    let mut ranges = 0;
    for (_, cases) in case_files("../temper-syntax/tests/fmt", "formatted") {
        for case in cases {
            if only.as_ref().is_some_and(|name| *name != case.name) {
                continue;
            }
            for round in 0..=rounds {
                let text = if round == 0 {
                    case.input.clone()
                } else {
                    let what = ["range", &case.file, &case.name, &round.to_string()];
                    mutate(&case.input, &pieces, &mut rng_for(seed, &what))
                };
                let parsed = parse(&text, case.kind);
                let Ok(formatted) = format_parsed(&parsed, case.kind) else {
                    continue;
                };
                let lines = 1 + text.matches('\n').count();
                for start in 0..lines {
                    for end in [start + 1, start + 2] {
                        let edits = range_edits(&text, &formatted, case.kind, start..end);
                        let result = apply_edits(&text, &edits);
                        let checked =
                            only_space_changed(&text, &result, case.kind).and_then(|()| {
                                check_same(&parsed, &result, case.kind).map_err(|e| e.to_string())
                            });
                        if let Err(e) = checked {
                            panic!(
                                "{} case {:?} round {round}, lines {start}..{end}: {e}\n\
                                 input: {text:?}\nresult: {result:?}\nrerun: \
                                 FMT_FUZZ_SEED={seed} FMT_FUZZ_ROUNDS={round} \
                                 FMT_FUZZ_CASE={:?} cargo test -p temper-lsp --test ranges",
                                case.file, case.name, case.name
                            );
                        }
                        ranges += 1;
                    }
                }
            }
        }
    }
    println!("seed {seed}: {ranges} ranges formatted");
    assert!(only.is_some() || ranges > 1000, "only {ranges} ranges");
}

/// Widening a range to the comments and strings it touches takes linear
/// time, on a chain of block comments each sharing a line with the next
/// too: four times the comments take about four times as long (under
/// eight, where quadratic work takes sixteen; best of five, as
/// temper-syntax's `formatting_time_grows_linearly` times).
#[test]
fn range_widening_time_grows_linearly() {
    use temper_syntax::lex::SourceKind;
    let time = |n: usize| {
        let text = format!("/*\n{}*/\nlet x=1;\n", "*/ /*\n".repeat(n));
        let formatted = format_parsed(
            &parse(&text, SourceKind::Standalone),
            SourceKind::Standalone,
        )
        .unwrap();
        let start = std::time::Instant::now();
        let edits = range_edits(&text, &formatted, SourceKind::Standalone, n..n + 1);
        let elapsed = start.elapsed().as_secs_f64();
        assert_eq!(apply_edits(&text, &edits), text);
        elapsed
    };
    let (mut once, mut more) = (f64::INFINITY, f64::INFINITY);
    for _ in 0..5 {
        once = once.min(time(4000));
        more = more.min(time(16_000));
    }
    let message = format!("{:.1} ms, then {:.1} ms", once * 1e3, more * 1e3);
    println!("{message}");
    assert!(more < 8.0 * once.max(0.002), "{message}");
}
