//! Prints the tokens `temper_syntax::lex` finds, as lines
//! (`lex::write_token_lines`).
//!
//!     lex-tokens FILE...
//!     lex-tokens --bench ROUNDS FILE...
//!
//! With `--bench`, it instead reads all files, lexes them all once per round,
//! and prints the time per round in milliseconds, one line per round.

use std::{
    env, fs,
    io::{self, Write},
    process::ExitCode,
    time::Instant,
};
use temper_syntax::lex::{SourceKind, lex, write_token_lines};

fn main() -> ExitCode {
    let mut args: Vec<String> = env::args().skip(1).collect();
    let rounds = if args.first().is_some_and(|a| a == "--bench") {
        match args.get(1).and_then(|n| n.parse::<usize>().ok()) {
            Some(n) => {
                args.drain(..2);
                Some(n)
            }
            None => {
                eprintln!("usage: lex-tokens --bench ROUNDS FILE...");
                return ExitCode::FAILURE;
            }
        }
    } else {
        None
    };

    let mut ok = true;
    let mut sources = Vec::with_capacity(args.len());
    for path in args {
        match fs::read_to_string(&path) {
            Ok(text) => sources.push((path, text)),
            Err(err) => {
                eprintln!("{path}: {err}");
                ok = false;
            }
        }
    }

    let mut out = io::BufWriter::new(io::stdout().lock());
    match rounds {
        Some(rounds) => {
            let bytes: usize = sources.iter().map(|(_, text)| text.len()).sum();
            let _ = writeln!(out, "# {} files, {bytes} bytes", sources.len());
            for _ in 0..rounds {
                let begin = Instant::now();
                let mut count = 0;
                for (path, text) in &sources {
                    count += lex(text, kind_of(path)).len();
                }
                let millis = begin.elapsed().as_secs_f64() * 1000.0;
                // Print the count so the work can't be optimized away.
                let _ = writeln!(out, "{millis:.3}\t{count}");
            }
        }
        None => {
            let mut lines = String::new();
            for (path, text) in &sources {
                lines.clear();
                lines.push_str("# ");
                lines.push_str(path);
                lines.push('\n');
                write_token_lines(text, &lex(text, kind_of(path)), &mut lines);
                let _ = out.write_all(lines.as_bytes());
            }
        }
    }
    let _ = out.flush();
    if ok {
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

fn kind_of(path: &str) -> SourceKind {
    if path.ends_with(".md") {
        SourceKind::Markdown
    } else {
        SourceKind::Standalone
    }
}
