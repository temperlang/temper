//! How long each phase of a build took, per library, for `--timings`
//! (RFC 675's C4): parsing and loading, each settle round with its steps
//! and the items it forced, the checks, recording types, ordering,
//! autoescaping, tmpl, and each backend's translation.
//!
//! Off unless [`enable`]d, on the thread that builds: a phase then costs
//! one thread-local read, and no clock is read, so wasm, whose clock
//! panics, never reads it. Phases are timed with [`Timer`] and recorded
//! under the library [`library`] names; the same phase of one library
//! recorded again (a REPL's rounds, say) adds up. [`report`] gives the
//! table, which a command prints to stderr at its end.

use std::cell::{Cell, RefCell};
use std::fmt::{Display, Write};
use std::time::Instant;

/// One library's phase: its time and counts, summed over its runs.
struct Row {
    library: String,
    phase: String,
    seconds: f64,
    runs: u32,
    counts: Vec<(&'static str, u64)>,
}

thread_local! {
    static ON: Cell<bool> = const { Cell::new(false) };
    static LIBRARY: RefCell<String> = const { RefCell::new(String::new()) };
    static ROWS: RefCell<Vec<Row>> = const { RefCell::new(Vec::new()) };
}

/// Starts recording phases on this thread.
pub fn enable() {
    ON.with(|on| on.set(true));
}

/// Whether phases are recorded on this thread.
pub fn enabled() -> bool {
    ON.with(Cell::get)
}

/// Records what follows under a library's name, until the guard is
/// dropped, when the name before it is back.
pub fn library(name: &str) -> LibraryGuard {
    match enabled() {
        true => LibraryGuard(Some(LIBRARY.with(|l| l.replace(name.to_string())))),
        false => LibraryGuard(None),
    }
}

/// See [`library`].
#[must_use]
pub struct LibraryGuard(Option<String>);

impl Drop for LibraryGuard {
    fn drop(&mut self) {
        if let Some(before) = self.0.take() {
            LIBRARY.with(|l| *l.borrow_mut() = before);
        }
    }
}

/// A phase being timed, if timings are on.
#[must_use]
pub struct Timer(Option<Instant>);

impl Timer {
    pub fn start() -> Timer {
        Timer(enabled().then(Instant::now))
    }

    /// Records the phase's time. Its name, as `format_args!("translate
    /// {name}")`, is made into text only if timings are on.
    pub fn stop(self, phase: impl Display) {
        self.stop_counting(phase, Vec::new);
    }

    /// Records the phase's time and counts, such as its steps, asked for
    /// only if timings are on.
    pub fn stop_counting(
        self,
        phase: impl Display,
        counts: impl FnOnce() -> Vec<(&'static str, u64)>,
    ) {
        let Some(start) = self.0 else {
            return;
        };
        let seconds = start.elapsed().as_secs_f64();
        let phase = phase.to_string();
        let library = LIBRARY.with(|l| l.borrow().clone());
        let counts = counts();
        ROWS.with(|rows| {
            let mut rows = rows.borrow_mut();
            let row = (rows.iter_mut()).find(|r| r.library == library && r.phase == phase);
            match row {
                Some(row) => {
                    row.seconds += seconds;
                    row.runs += 1;
                    for (what, n) in counts {
                        match row.counts.iter_mut().find(|(w, _)| *w == what) {
                            Some((_, total)) => *total += n,
                            None => row.counts.push((what, n)),
                        }
                    }
                }
                None => rows.push(Row {
                    library,
                    phase,
                    seconds,
                    runs: 1,
                    counts,
                }),
            }
        });
    }
}

/// Times a phase: what `f` gives.
pub fn time<T>(phase: impl Display, f: impl FnOnce() -> T) -> T {
    let timer = Timer::start();
    let value = f();
    timer.stop(phase);
    value
}

/// The phases recorded so far, as a table, emptying it; `None` if
/// timings are off. Each library's phases come together, in the order
/// first recorded, then its total; libraries in the order first seen.
/// Columns are two or more spaces apart: library, phase, milliseconds,
/// and counts, as `8512 steps, 0 forced`, then `(3 runs)` for a phase
/// run more than once.
///
/// ```text
/// timings, in milliseconds:
///   a    load      12.2
///   a    expand     2.9  8512 steps, 0 forced
///   a    total     15.1
/// ```
pub fn report() -> Option<String> {
    if !enabled() {
        return None;
    }
    let rows = ROWS.with(|rows| std::mem::take(&mut *rows.borrow_mut()));
    let mut libraries: Vec<&str> = Vec::new();
    for row in &rows {
        if !libraries.contains(&row.library.as_str()) {
            libraries.push(&row.library);
        }
    }
    // A phase recorded under no library's name is under `-`.
    fn shown(library: &str) -> &str {
        if library.is_empty() { "-" } else { library }
    }
    let mut lines: Vec<(&str, &str, f64, String)> = Vec::new();
    for library in libraries {
        let mut total = 0.0;
        for row in rows.iter().filter(|r| r.library == library) {
            total += row.seconds;
            let counts: Vec<String> = (row.counts.iter())
                .map(|(what, n)| format!("{n} {what}"))
                .collect();
            let mut rest = counts.join(", ");
            if row.runs > 1 {
                rest = format!("{rest} ({} runs)", row.runs)
                    .trim_start()
                    .to_string();
            }
            lines.push((shown(library), &row.phase, row.seconds, rest));
        }
        lines.push((shown(library), "total", total, String::new()));
    }
    let wide = |f: fn(&(&str, &str, f64, String)) -> usize| lines.iter().map(f).max().unwrap_or(0);
    let (library_width, phase_width) = (wide(|l| l.0.len()), wide(|l| l.1.len()));
    let mut out = String::from("timings, in milliseconds:\n");
    for (library, phase, seconds, rest) in &lines {
        let line = format!(
            "  {library:library_width$}  {phase:phase_width$}  {:9.1}  {rest}",
            seconds * 1000.0
        );
        let _ = writeln!(out, "{}", line.trim_end());
    }
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn off_records_nothing() {
        let _a = library("a");
        Timer::start().stop("load");
        assert_eq!(report(), None);
    }

    #[test]
    fn rows_per_library_with_totals() {
        enable();
        {
            let _a = library("a");
            Timer::start().stop("load");
            for _ in 0..2 {
                Timer::start().stop_counting("expand", || vec![("steps", 5), ("forced", 1)]);
            }
            let _std = library("std");
            Timer::start().stop("load");
        }
        Timer::start().stop("tmpl");
        let text = report().unwrap();
        let rows: Vec<Vec<&str>> = (text.lines().skip(1))
            .map(|l| {
                l.split("  ")
                    .map(str::trim)
                    .filter(|c| !c.is_empty())
                    .collect()
            })
            .collect();
        let shape: Vec<(&str, &str, &str)> = (rows.iter())
            .map(|r| (r[0], r[1], r.get(3).copied().unwrap_or("")))
            .collect();
        assert_eq!(
            shape,
            [
                ("a", "load", ""),
                ("a", "expand", "10 steps, 2 forced (2 runs)"),
                ("a", "total", ""),
                ("std", "load", ""),
                ("std", "total", ""),
                ("-", "tmpl", ""),
                ("-", "total", ""),
            ],
            "{text}"
        );
        assert!(text.starts_with("timings, in milliseconds:\n"), "{text}");
        assert!(rows.iter().all(|r| r[2].parse::<f64>().is_ok()), "{text}");
        // Reported once.
        assert_eq!(report().as_deref(), Some("timings, in milliseconds:\n"));
    }
}
