# Dead code: what an app keeps of a library

An app that uses a little of a Temper library should carry, and start,
only that little. Today it carries most of the library, on every
backend, and pays to start all of it. This page is an audit of why, per
backend, and a plan, ordered by value for effort. It's a plan: nothing
here is built yet but where it says so.

Three things decide what an app keeps:

- **What the generated code runs at load or init.** Anything a
  module's init runs, and everything that reaches, is live to every
  linker and bundler.
- **What the host's tools can prove unused**: a bundler's tree-shaking,
  a linker's section garbage collection, a JVM or .NET shrinker. They
  drop only what nothing live names, and keep any call they can't prove
  pure.
- **The library's own design**: a table built at module level that names
  every feature's code keeps every feature, whatever the compiler does.

Reachability ([`reach_for`](../../crates/temper-tmpl/src/reach.rs)), as
in Kotlin, already splits each module three ways before a backend sees
it: what the library needs, what only its tests do (test items, and the
test init that sets their values), and what nothing does, which no
backend writes. Each backend owns where the first two go.

## Findings by backend

| Backend | Init: unit and trigger | An app using one export | Test-only code | What the host's tools drop |
|---|---|---|---|---|
| C++ | Per module: `global_init_<module>()`, which every exported function, constructor, static method, and accessor calls first, and which calls its imports' inits | Runs that module's init and its imports' only. Links the module's object file; with `-ffunction-sections -fdata-sections -Wl,--gc-sections`, keeps the init and all it reaches | `#ifdef TEMPER_TESTS` in the same files; the test program compiles them again with it. Never in the library | Unused functions, with gc-sections (not CMake's default); not what an init reaches |
| C# | Per module: the `…Global` class's static constructor, run on the first use of any of its members, so of any of the module's functions | Runs that module's init (and its imports', as they're used) | A separate test project | ILLink trims members, but keeps a static constructor and all it reaches; libraries aren't marked trimmable |
| Java | Per module: the `…Global` class's static initializer, run on the first use of any of the module's functions or values | As C# | `src/test/java` | R8 or ProGuard drop unused classes and methods, but keep `<clinit>` and all it reaches |
| JavaScript | Per module: an ES module's top-level statements, run when imported; the package's entry imports every module | Bundles every module the entry imports, and everything in each: `class C extends type(...)` is a call a bundler must keep, and so is all it names | `test/*.test.js` | esbuild and Rollup drop unused exports only if nothing kept names them and their statements have no effects |
| Lua | Per module, at `require`; the library's `init.lua` requires every module | Loads and runs every module | `tests/*-test.lua` | Nothing |
| Python | Per module, at import; the package's `__init__.py` imports every module | Imports and runs every module, and `temper_core`, which imports `http.client` and `urllib` | `tests/test_*.py` | Nothing |
| Rust | Per library: `lib.rs`'s `init` sets the config, inits every library it uses, then every module in order; reading or writing any module-level value calls it if nothing has (`init_on_first_use`) | Runs every module's init, its dependencies' too (std's `init` runs all of std's modules), as soon as anything reads or writes a module-level value | `#[cfg(test)]` in the same files | `--gc-sections` is on by default, and LTO helps a little, but `init` and all it reaches stay |

Each backend also has these in common:

- **One init function per module (per library, in Rust) sets every
  module-level value.** So any use of the module keeps every value's
  initializer, and the code each names, even values the app never reads.
- **Test-only data built with a function call stays in the library's
  init**, as Kotlin's does: only values reachability calls simple
  (literals, names, lists, and the program's own simple constructors,
  as of #741) move to the test init. For a value that calls a
  function, as `let checked = shown(2)` in the testkit program
  [`reach`](../../crates/temper-be-testkit/programs/reach.temper.md),
  moving it would change when the call runs. Then each backend exports
  it for its tests: from JavaScript's `*.internal.js`, Lua's `$test`
  table, and Java's and C#'s package-private and internal members.
- **A module of only tests leaves an empty module in the library**:
  Rust's `pub mod tests` and its `init` call, a `tests.cpp` in C++'s
  library target, Java's `TestsGlobal` and `TestsMain` in the main
  sources, and an import of an empty module in JavaScript, Lua, and
  Python. Small, but public names (Rust's `pub mod tests` is API).
- **Top-level effects run at different times.** In C++, C#, and Java,
  a module's init runs when the module is first used, so an unused
  module's `console.log` at top level never runs; in JavaScript, Lua,
  and Python, importing the library runs every module's; in Rust, the
  first use of any module-level value runs all of them.

## Measurements

From a large library (a CEL evaluator: one module, using std's regex and
a regex-parser library), built by `temper build`, on 2026-12-28. Sizes
are stripped release binaries or minified bundles; times are ranges of
five runs, warm. Each probe is a tiny program: **init** only starts the
library; **eval** compiles and evaluates `1 + 2`; **one function**
imports one small exported function.

| Backend | Probe | Size or time |
|---|---|---|
| Rust, release (`--gc-sections`) | hello world / init / eval | 0.34 / 3.39 / 3.93 MB |
| Rust, fat LTO | hello world / init / eval | 0.29 / 2.68 / 3.13 MB |
| Rust, the library's own init emptied by hand | init / eval | 2.59 / 3.73 MB |
| Rust | std's init alone (its `regex` feature on) / the regex-parser's | 2.34 / 2.43 MB |
| Rust | init time | 0.30 to 0.36 ms |
| C++ (CMake Release, no gc-sections) | init / eval | 2.74 / 2.74 MB |
| C++ (with gc-sections) | hello world / init / eval | 0.01 / 1.02 / 1.52 MB |
| C++ | init time | 0.72 to 0.82 ms |
| JavaScript (esbuild, minified) | one function / eval / everything | 254.3 / 254.4 / 258.9 kB |
| JavaScript, `/* @__PURE__ */` on every `type(...)` heritage | one function / eval / everything | 81.0 / 140.6 / 252.0 kB |
| JavaScript, and on every module-level initializer too | one function / eval / everything | 79.1 / 139.7 / 251.9 kB |
| JavaScript (Node) | import time, unbundled / bundled | 26 to 30 ms / 20 to 27 ms |
| Python 3.12 | import time (of which `http.client` and `urllib` alone: 32 ms) | 56 ms |
| Lua 5.4 | `require` time | 16 to 30 ms |

C# and Java weren't measured: neither shrinker is installed here.

What they show:

- **JavaScript keeps everything because of class heritage**: marking
  `type(...)` pure, by hand, cuts a one-function bundle by two thirds.
  Marking module-level values pure too gains only 2 kB more.
- **In C++, gc-sections matters**: without it, any use links the whole
  module. With it, starting the library keeps two thirds of what eval
  needs.
- **In Rust, starting the library keeps most of it**, and LTO trims
  only a fifth. Most of that is std's: its init runs every std module's,
  and with its `regex` feature on, that alone links the whole regex
  engine (2 MB), whether the app matches anything or not. The library's
  own init adds 0.8 MB, but its eval path, which reaches every extension
  by design, needs most of that anyway (3.73 MB with its init emptied).
- **Startup is cheap in Rust and C++** (under a millisecond for a large
  library), so init time matters less than size there. In Python, Lua,
  and JavaScript, loading the code is the cost, and Python's runtime
  spends half of it importing networking modules few apps use.

## Root causes

1. **JavaScript class heritage is a call** (`extends type(...)`), so
   bundlers keep every class and all it names.
2. **One eager init per module, or per library in Rust,** sets every
   module-level value, so whatever uses the module keeps every
   initializer and the code it reaches.
3. **Rust's init is all or nothing:** the first read or write of any
   value runs every module's init and every dependency library's.
4. **Test-only data that calls a function stays in library init,** and
   is exported for tests.
5. **Test-only modules leave empty shells** in library outputs.
6. **Python's runtime imports networking modules eagerly.**
7. **No check catches any of this regressing.**

Python and Lua have no dead-code tools, so for them only fewer imports,
or less generated code, can help (fix 8).

## Plan

In order of value for effort. All are output-only changes: what a
program does stays the same, but for the open questions.

### 1. JavaScript: pure class heritage

Emit `/* @__PURE__ */` before `type(...)` in class heritage, so
bundlers can drop unused classes. In progress on its own branch.
Highest value for the effort: two thirds of a one-function bundle.
**Test:** JavaScript goldens, and the check of fix 2. **Kotlin:** emits
the same unmarked `extends type(...)`; marking it changes no behavior.

### 2. A dead-code check in CI

A small fixture: a library with two modules and a test-only module, an
unused export, an unused module-level value, and test-only data, each
holding a unique marker string, and an app using one export. Per
backend, build it with the host's usual tools and check which markers
appear: esbuild (already pinned in the repo's playground) for
JavaScript, a release binary for Rust, `--gc-sections` for C++, the
library's jar, DLL, and package files for Java, C#, Python, and Lua
(test markers only). Markers, not sizes, so it's exact and stable;
expected results start as today's and flip as each fix lands, so each
fix has its test. Sizes stay with the nightly stats job. **Effort:**
medium, mostly CI plumbing.

### 3. Python: lazy networking imports

Import `http.client` and `urllib` inside the functions that use them,
not at the top of `temper_core`: about 32 ms off every import, half of
the measured library's. Look at `concurrent.futures` and `logging` too.
**Test:** a runtime test that importing `temper_core` doesn't load
`http.client` (`sys.modules`), and the `net` funtests. **Kotlin:** its
runtime imports them eagerly too.

### 4. Rust: per-module init

Init each module on its first use, calling only the modules and
libraries it imports, as C++ does, rather than every module of every
library at once: each value's getter calls its own module's init.
`lib.rs`'s `init` stays, for the config, and calls only the inits of
modules whose top level has effects (by tmpl's
[`Effects`](../../crates/temper-tmpl/src/analysis.rs)), so those still
run when the library starts. Then an app whose library turns on std's
`regex` feature links the regex engine only if it reaches std's regex
module: 2 MB of the 3.4 MB measured, for an app that never does.
Effect-free values are computed later, which no program can see, so
programs behave the same. **Effort:** medium. **Test:** goldens, the
init-order funtests, and fix 2's check. **Kotlin:** its Rust backend
inits the whole library (#636), as ours does today.

### 5. Test-only data with effect-free calls goes to the test init

Where a test-only value's initializer can't write, read a `var`, or
bubble, by tmpl's [`Effects`](../../crates/temper-tmpl/src/analysis.rs)
(C++'s [`effects`](../../crates/temper-be-cpp/src/effects.rs) extends it
to classes), moving it to the test init changes nothing a program can
see, so reachability can treat it as simple. `let checked = shown(2)`
stays, since `shown` writes. **Test:** `reach` unit tests and a case in
the `reach` testkit program, with every backend's goldens. **Kotlin:**
keeps such values in the library; this is a compatible improvement in
output only. Builds the effect check fix 6 needs.

### 6. Lazy, per-value init for effect-free values

Give each module-level value whose initializer is effect-free (as in
fix 5) its own once-only initializer, run on first read, and keep only
effectful statements in the module's ordered init. A linker then drops
values the app never reads, and what only they reach. Per backend:
Rust's `OnceLock::get_or_init` in the value's getter (generated crates
support Rust 1.71, before `LazyLock`), C++ a once flag per value, Java
a holder class per value, C# a nested static class or `Lazy<T>`.
JavaScript gets the same from fix 1 plus `/* @__PURE__ */` on such
initializers; Python and Lua keep eager init. **Watch:** an initializer
that may fail stays eager, so its failure still shows at init; values
that read each other in a cycle stay eager; thread safety as today's
init. **Value:** large for libraries of tables and constants; the
measurement after fix 2 says how large. **Effort:** medium to large,
one backend at a time, Rust and C++ first. **Test:** goldens, the
existing init-order funtests, and fix 2's check. **Kotlin:** inits every
value eagerly; when an effect-free value is computed can't be seen, so
programs behave the same.

### 7. No empty test-only modules in library outputs

Leave a module with only tests out of the library's outputs: no Rust
`pub mod tests`, no `tests.cpp` in the library target, no `TestsGlobal`
or `TestsMain` in Java's main sources, and no import of an empty module
in JavaScript, Lua, and Python. Small; it removes public names, so
it's a breaking change in name only. **Test:** goldens and fix 2's
check. **Kotlin:** writes the same shells.

### 8. Later: whole-program pruning for apps

When building an app (or a bundle of one), trace reachability from the
app's roots across every library it uses, and write only what they
reach, on every backend: the only way to shrink Python and Lua, and it
needn't trust any host tool. Large, and likely an RFC; wait for fixes
1 to 7 and what fix 2 then shows. `temper build --prod` (RFC 685) is
the natural switch for leaving out test code in the same pass.

### Also

- **.NET and JVM shrinkers:** mark generated C# libraries trimmable
  (`IsTrimmable`) once a trimmed build passes, and check that R8 needs
  no keep rules. Measure first, where the tools run.
- **Library design** stays the library's: a table at module level that
  names every feature's code keeps every feature (the measured library
  is moving its extensions into objects made on request).

## Open questions

1. **When do top-level effects run?** On first use of their module (C++,
   C#, Java today), when the library loads (JavaScript, Lua, Python
   today), or as soon as any module-level value is read (Rust today)?
   Fix 4 keeps Rust's effects at start, but the backends still differ.
   Leaving it unspecified, so libraries rely on none of these, is the
   simplest rule; the first lets every backend init lazily.
2. **Fix 7 removes public module names** (Rust's `pub mod tests`):
   fine before 1.0?
3. **Fix 6's scope:** every backend, or only those with linkers (Rust,
   C++, then Java and C#)?
4. **Fix 8:** worth an RFC now, or after the others are measured?
