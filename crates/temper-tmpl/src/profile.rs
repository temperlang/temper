//! Profiles: what a target handles natively (notes/tmpl/profiles.md).
//!
//! A backend's profile picks the shared lowerings it gets: the features
//! it keeps natively, and how it writes generators.

use crate::{Builder, Program};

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
    /// in their one order, on one copy renumbered once ([`Lowering`]), or
    /// `None` where none changes it; each backend then runs its own
    /// (cells, spilling, naming):
    ///
    /// 1. type-only errors run as written, or fail where they are
    ///    ([`crate::errors::settle`]);
    /// 2. error parameters as their bounds in code, where errors are
    ///    exceptions ([`crate::declared_errors::erase_params`]);
    /// 3. `Never<T>` as `T`, but where the profile keeps it
    ///    ([`crate::nevers::lower`]);
    /// 4. handlers whose bodies can't fail as their bodies alone
    ///    ([`crate::declared_errors::drop_dead_handlers`]);
    /// 5. host-facing parameters of roles that can't fail as plain
    ///    functions, where errors are results ([`crate::plain_roles`]);
    /// 6. generators as state machines, by the profile's strategy
    ///    ([`crate::coroutines::lower`]);
    /// 7. `orelse panic()`'s panic caused by the error it handles, where
    ///    errors are exceptions ([`crate::declared_errors::cause_panics`]);
    /// 8. `Switch` as `if`s, where it isn't native
    ///    ([`crate::switches::to_if_chains`]).
    pub fn lower(&self, p: &Program) -> Result<Option<Program>, String> {
        use crate::declared_errors as errors;
        let exceptions = !self.native.contains(Features::ERROR_RESULTS);
        let switches = !self.native.contains(Features::SWITCH);
        let mut l = Lowering::new(p);
        crate::errors::settle_in(&mut l, self);
        if exceptions {
            errors::erase_params_in(&mut l)?;
        }
        crate::nevers::lower_in(&mut l, self);
        errors::drop_dead_handlers_in(&mut l);
        if !exceptions {
            crate::plain_roles::lower_in(&mut l);
        }
        crate::coroutines::lower_in(&mut l, self.coroutines)?;
        if exceptions {
            errors::cause_panics_in(&mut l);
        }
        if switches {
            crate::switches::to_if_chains_in(&mut l, &|_| true);
        }
        Ok(l.finish())
    }
}

/// A program as lowering steps leave it: the input until a step changes
/// it, then one copy, which each later step edits in place, so a profile's
/// steps copy and renumber the program once between them. A step reads
/// the program as the last left it ([`Lowering::program`]), and takes
/// [`Lowering::builder`] only to change it.
pub struct Lowering<'a> {
    input: &'a Program,
    copy: Option<Builder>,
}

impl<'a> Lowering<'a> {
    pub fn new(input: &'a Program) -> Lowering<'a> {
        Lowering { input, copy: None }
    }

    /// Runs one step alone, as its own lowering.
    pub fn run(input: &Program, step: impl FnOnce(&mut Lowering)) -> Option<Program> {
        let mut l = Lowering::new(input);
        step(&mut l);
        l.finish()
    }

    /// Runs one step that may fail alone, as its own lowering.
    pub fn try_run(
        input: &Program,
        step: impl FnOnce(&mut Lowering) -> Result<(), String>,
    ) -> Result<Option<Program>, String> {
        let mut l = Lowering::new(input);
        step(&mut l)?;
        Ok(l.finish())
    }

    /// The program as the steps so far left it.
    pub fn program(&self) -> &Program {
        self.copy.as_ref().map_or(self.input, Builder::program)
    }

    /// A builder on the program as the steps so far left it, copying the
    /// input the first time.
    pub fn builder(&mut self) -> &mut Builder {
        let input = self.input;
        self.copy
            .get_or_insert_with(|| Builder::from_program(input.clone()))
    }

    /// The lowered program, its nodes renumbered, or `None` where no step
    /// changed it.
    pub fn finish(self) -> Option<Program> {
        self.copy.map(|mut b| {
            b.renumber();
            b.finish()
        })
    }
}
