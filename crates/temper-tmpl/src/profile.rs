//! Profiles: what a target handles natively (notes/tmpl/profiles.md).
//!
//! A backend's profile picks the shared lowerings it gets: the features
//! it keeps natively, and how it writes generators.

use crate::Program;

/// A set of features a target keeps natively.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Features(pub u32);

impl Features {
    pub const NONE: Features = Features(0);
    /// Statements inside expressions: `BlockValue`.
    pub const STATEMENT_EXPRESSIONS: Features = Features(1);
    /// `Switch` on integers, which [`crate::switches::to_if_chains`]
    /// lowers to `if`s where it's missing.
    pub const SWITCH: Features = Features(2);
    /// Code that's ill-typed but runnable, which a dynamically typed
    /// target runs as written, as Kotlin's interpreter does: a type-only
    /// `Error` runs as its value ([`crate::errors::settle`]). Without it,
    /// the `Error` fails where it runs, as a statically typed target's
    /// compiler would reject the code.
    pub const RUNS_TYPE_ERRORS: Features = Features(4);
    /// A bottom type, as a function's result: `Never<T>` kept where
    /// [`crate::nevers::may_keep`] allows; without it, `T` everywhere
    /// ([`crate::nevers::lower`]).
    pub const NEVER: Features = Features(8);
    /// Errors as results that functions return (Rust's `Result`, C++'s
    /// `expected`), whose handlers read the error from the result, and
    /// whose error parameters stay generic. Without it, errors are
    /// unchecked exceptions: error parameters are their bounds
    /// ([`crate::declared_errors::erase_params`]), and `orelse panic()`'s
    /// panic is caused by the error it handles
    /// ([`crate::declared_errors::cause_panics`]).
    pub const ERROR_RESULTS: Features = Features(16);
    pub const ALL: Features = Features(31);

    pub const fn with(self, other: Features) -> Features {
        Features(self.0 | other.0)
    }

    pub fn contains(self, other: Features) -> bool {
        self.0 & other.0 == other.0
    }
}

/// What a target handles natively, which lowering and validation read.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Profile {
    pub native: Features,
    /// How generator literals are written ([`crate::coroutines`]).
    pub coroutines: crate::coroutines::CoroutineStrategy,
}

impl Profile {
    /// Everything high-level: what starting tmpl may hold.
    pub fn full() -> Profile {
        Profile {
            native: Features::ALL,
            coroutines: crate::coroutines::CoroutineStrategy::TranslateToGenerator,
        }
    }

    /// The program as the shared lowerings this profile picks leave it,
    /// in their one order, or `None` where none changes it; each backend
    /// then runs its own (cells, spilling, naming):
    ///
    /// 1. type-only errors run as written, or fail where they are
    ///    ([`crate::errors::settle`]);
    /// 2. error parameters as their bounds in code, where errors are
    ///    exceptions ([`crate::declared_errors::erase_params`]);
    /// 3. `Never<T>` as `T`, but where the profile keeps it
    ///    ([`crate::nevers::lower`]);
    /// 4. handlers whose bodies can't fail as their bodies alone
    ///    ([`crate::declared_errors::drop_dead_handlers`]);
    /// 5. generators as state machines, by the profile's strategy
    ///    ([`crate::coroutines::lower`]);
    /// 6. `orelse panic()`'s panic caused by the error it handles, where
    ///    errors are exceptions ([`crate::declared_errors::cause_panics`]);
    /// 7. `Switch` as `if`s, where it isn't native
    ///    ([`crate::switches::to_if_chains`]).
    pub fn lower(&self, p: &Program) -> Result<Option<Program>, String> {
        use crate::declared_errors as errors;
        let exceptions = !self.native.contains(Features::ERROR_RESULTS);
        let switches = !self.native.contains(Features::SWITCH);
        let mut lowered: Option<Program> = None;
        // Each step on what the last left, where it's picked.
        let mut step = |run: bool, lower: &dyn Fn(&Program) -> Result<Option<Program>, String>| {
            if run {
                if let Some(next) = lower(lowered.as_ref().unwrap_or(p))? {
                    lowered = Some(next);
                }
            }
            Ok::<(), String>(())
        };
        step(true, &|p| Ok(crate::errors::settle(p, self)))?;
        step(exceptions, &errors::erase_params)?;
        step(true, &|p| Ok(crate::nevers::lower(p, self)))?;
        step(true, &|p| Ok(errors::drop_dead_handlers(p)))?;
        step(true, &|p| crate::coroutines::lower(p, self.coroutines))?;
        step(exceptions, &|p| Ok(errors::cause_panics(p)))?;
        step(switches, &|p| Ok(crate::switches::to_if_chains(p)))?;
        Ok(lowered)
    }
}
