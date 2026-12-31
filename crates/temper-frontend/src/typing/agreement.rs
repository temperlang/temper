//! The agreement check (RFC 675's single settle loop): while the first
//! pass grows beside the second, wherever they both decide something,
//! they must agree. Each disagreement is noted with where it is and what
//! each side said, and at the end of a round they're all reported at
//! once: in a debug build, as every `cargo test` uses, as a panic; in a
//! release build only if `TEMPER_CHECK_FIRST_PASS=1`, each as an error
//! ("compiler bug"), so a sweep over libraries lists them all.
//!
//! What's checked so far: that expansion never rewrites a node in a root
//! that has expanded ([`crate::settle`]'s roots), which the first pass
//! relies on to type a root then.

use crate::library::{Level, Library, Message};
use temper_syntax::tree::Span;

/// The disagreements found so far, if the check is on.
#[derive(Debug)]
pub(crate) struct Agreement {
    on: bool,
    found: Vec<(Span, String)>,
}

impl Default for Agreement {
    fn default() -> Agreement {
        let asked = || std::env::var("TEMPER_CHECK_FIRST_PASS").is_ok_and(|v| v == "1");
        Agreement {
            on: cfg!(debug_assertions) || asked(),
            found: Vec::new(),
        }
    }
}

impl Agreement {
    /// Whether the check is on: always in a debug build.
    pub fn on(&self) -> bool {
        self.on
    }

    pub fn is_empty(&self) -> bool {
        self.found.is_empty()
    }

    /// Notes a disagreement at `span`, saying what each side found.
    pub fn note(&mut self, span: Span, text: String) {
        self.found.push((span, text));
    }

    /// Reports the disagreements found, and forgets them: in a debug
    /// build, by panicking with all of them; else as errors.
    pub fn report(&mut self, lib: &mut Library) {
        if self.is_empty() {
            return;
        }
        let found = std::mem::take(&mut self.found);
        if cfg!(debug_assertions) {
            let lines: Vec<String> = (found.iter())
                .map(|(span, text)| {
                    let (file, at) = lib.locate(span.start);
                    format!("  {}@{at}: {text}", lib.files[file.0 as usize].path)
                })
                .collect();
            panic!(
                "typing's passes disagree ({}):\n{}",
                found.len(),
                lines.join("\n")
            );
        }
        for (span, text) in found {
            lib.report(Level::Error, Message::PassesDisagree(text), span);
        }
    }
}
