# Backends, in detail

A backend takes a tmpl program and writes one language's source and
package files. This compiler has seven, one crate each: `temper-be-cpp`,
`-csharp`, `-java`, `-js`, `-lua`, `-py`, and `-rust`, from about 5,600
to 9,800 lines each. Each depends only on
[`temper-tmpl`](../../../crates/temper-tmpl/src/lib.rs).
[The overview page](../06-backends.md) shows `triple.temper` in all
seven languages; [tmpl's detail page](05-tmpl.md) covers the IR and
the lowerings backends share. This page covers what the seven share,
where they differ, why, and how they're tested.

## Contents

- [Where it sits](#where-it-sits)
- [Shared decisions](#shared-decisions)
  - [Compatible API, prettier bodies](#compatible-api-prettier-bodies)
  - [A small tree and printer per language](#a-small-tree-and-printer-per-language)
  - [Profiles pick the shared lowerings](#profiles-pick-the-shared-lowerings)
  - [One naming pass, rules as data](#one-naming-pass-rules-as-data)
  - [Operators and connected declarations as tables](#operators-and-connected-declarations-as-tables)
  - [The runtimes, from Kotlin Temper's](#the-runtimes-from-kotlin-tempers)
  - [Changes from Kotlin Temper's runtimes](#changes-from-kotlin-tempers-runtimes)
  - [Pluggable: a description per backend](#pluggable-a-description-per-backend)
  - [Each language runs its own tests](#each-language-runs-its-own-tests)
- [The pipeline each backend runs](#the-pipeline-each-backend-runs)
- [Per-backend choices](#per-backend-choices)
  - [C++'s warning policy](#cs-warning-policy)
- [Naming rules by backend](#naming-rules-by-backend)
- [The main types and functions](#the-main-types-and-functions)
- [Tests](#tests)
- [Known weaknesses and plans](#known-weaknesses-and-plans)

## Where it sits

```mermaid
flowchart LR
  registry["temper-driver's Registry"] -->|"BACKEND"| translate["translate(program, variant)"]
  translate --> lower["Shared lowerings, by profile"]
  lower --> names["naming::assign_checked with names::RULES"]
  names --> tx["translate.rs: Translator, per module"]
  tx --> ops["ops.rs: operators"]
  tx --> conn["connected.rs: core and std"]
  tx --> tree["tree.rs: output tree"]
  tree --> print["Printer"]
  print --> files["Source files, package files, tests"]
  registry -->|"tools"| run["tools.rs: run the language's tests"]
```

## Shared decisions

Each says what was chosen, the alternatives, pros and cons, how Kotlin
Temper does it, and whose call it was: *team-agreed*, *this compiler's* (the
user's call), or *open*.

### Compatible API, prettier bodies

**Chosen:** what a library's users can see (layout, package files,
public names and signatures, the runtime it calls) matches what Kotlin
Temper writes for that language. Function bodies are free to read
better: source names, real loops, no needless temporaries or labels.
Where Kotlin's output is unsafe or wrong, this compiler's differs on purpose,
and each crate's `lib.rs` doc comment says where.

**Alternatives:** a fresh API per language, or byte-for-byte Kotlin
output.

**Pros:** existing users of Temper-built libraries can't tell the
difference; reviewers can read the generated code.

**Cons:** inherits Kotlin's API choices, including ones this compiler would
change ([notes/api-compat.md](../../../notes/api-compat.md),
"Proposed changes", lists eleven).

**Status:** this compiler's goal from the start; the API rules per language
are in api-compat.md. Changing a public API needs the Temper team.

### A small tree and printer per language

**Chosen:** each backend has its own hand-written output tree and
printer (`tree.rs`, about 900 to 1,950 lines), which adds parentheses
only where precedence needs them and lays code out in the language's
usual style.

**Alternatives:** Kotlin's generated per-language ASTs (from
`*.out-grammar` files, about 42,000 generated lines over seven
backends), or one shared output tree and printer.

**Pros:** small, readable, no code generator; each printer can follow
its language's conventions (rustfmt's widths, PEP 8's blank lines,
Lua's `end`s), which share little.

**Cons:** seven printers repeat helpers: float literals in four or
more, string concatenation parts in six, host wrappers in six. The
"shared document builder" in the size plan
([size-and-speed.md](../../../notes/size-and-speed.md)) wasn't built.

**Status:** this compiler's ([design.md](../../../notes/design.md),
section 9).

### Profiles pick the shared lowerings

**Chosen:** each backend's [`Profile`](../../../crates/temper-tmpl/src/profile.rs)
says what it keeps natively, and its `translate` calls the shared
lowerings it lacks ([tmpl's page](05-tmpl.md#the-shared-lowerings)
lists them). Anything still language-specific stays in the backend.

**Pros:** a fix to generators, switches, or evaluation order lands
once for every backend that uses it.

**Cons:** statements inside expressions (an `orelse`, a block's value)
are still mostly hoisted by each translator: C#'s `hoist` and `sink`,
C++'s `pending` and `temporary`, Java's `spilled`, JS's `pre` list,
Lua's and Python's own. Only the first step, keeping earlier operands
in order (`spill`), is shared, and only C#, C++, and Lua use it. So
profiles don't yet describe what each translator does
([the pipeline](#the-pipeline-each-backend-runs)).

**Kotlin Temper** chooses through each backend's `SupportNetwork`
while building its per-backend TmpL. **Status:** the principle "what
more than one backend needs belongs in tmpl" is the user's, 2026-11-06
([notes/tmpl/roadmap.md](../../../notes/tmpl/roadmap.md)).

### One naming pass, rules as data

**Chosen:** names come from tmpl's shared pass,
[`assign_checked`](../../../crates/temper-tmpl/src/naming.rs), by a
`RULES` constant in each backend's `names.rs`
([table below](#naming-rules-by-backend)). The checked form fails, as a
`NotYet`, where an export's name would have to change. A backend never
invents a name string; for helpers it asks the pass for hints.

**Pros:** no `x__123` names; numbers only on real clashes; dependents
spell another library's names from its interface.

**Cons:** each new scoping quirk is a new switch in `NamingRules`.

**Kotlin Temper** names per backend (`selectNames`), numbering
compiler-made and many local names.

### Operators and connected declarations as tables

**Chosen:** `ops.rs` spells each of tmpl's 69 operators;
`connected.rs` maps core's (and some of std's) connected declarations,
keyed by qname, to the language's runtime. Each backend's
`tests/tables.rs` checks that every operator is spelled and that each
key names a connected declaration.

**Pros:** what a backend does with core is one sorted table, checked
against core's own declarations.

**Cons:** the tables are code (templates and closures), so they can't
be shared or diffed across backends as data.

**Kotlin Temper** keeps the same in each backend's `SupportNetwork` and
helper files.

### The runtimes, from Kotlin Temper's

**Chosen:** each backend crate holds its language's runtime in
`runtime/temper-core/`, with that backend's std host code in
`runtime/std/` (Rust's, Java's, and C#'s), LuaUnit in Lua's
`runtime/luaunit/`, and C#'s library template in
`runtime/library-template/`. Each backend's `runtime.rs` embeds its
runtime's files for `temper build` to write beside the output. These,
with `lib/std/`, `lib/core/`, and `temper-funtests`'s `cases/`, began
as Kotlin Temper's at commit 69f1a5b0, with the changes below, and are
this compiler's own now. Rust's runtime and std are also published as crates
of their own, `temper-core` and `temper-std` on crates.io, rather than
packaged inside `temper-be-rust`.

**Pros:** generated code calls the same runtime APIs as Kotlin's, so
both compilers' output can mix; each runtime sits in the crate that
calls it, so a change to both is one change.

**Cons:** some changes add API (a top-level turn and `awakeUpon` for
Java, `awake_upon` for Rust, async for Lua), which Kotlin's published
0.6.0 runtimes lack, so output needs the runtime of its own build;
it names that build's version
([Versions](#versions-one-version-spelled-for-each-ecosystem)), which
isn't published yet.

### Changes from Kotlin Temper's runtimes

What this compiler changed in the runtimes it began with, numbered as the
patches that made them (other docs cite these numbers):

| Runtime | No. | Change |
| --- | --- | --- |
| C++ | 0005 | Drain the async queue when code outside any async block settles a promise; let C++20 coroutines `co_await` Temper promises |
| C++ | 0012 | Let a range-for step generators (C++14); a failed step leaves a generator done |
| C++ | 0019 | std/net through a pluggable client (`temper::core::net::set_client`), by default libcurl's multi interface on a `temper-io` thread where the build defines `TEMPER_NET_CURL`; other threads post work back to the async queue, which waits while any hold is out |
| C++ | 0021 | `to_base`, an upcast of a never-null `shared_ptr`, so g++'s `-Wnull-dereference` has no null path to follow |
| C++ | 0022 | Skip `List::make`'s `reserve` for Booleans, so g++'s false `-Warray-bounds` at -O3 in `vector<bool>` doesn't fail `-Werror` builds |
| C++ | 0023 | `DenseBitVector` (std's `BitVector` now), as core's Temper body: `get` past the end is false, and `set` past it grows the vector for a true bit, where both bubbled (the regex engine's `ctype`) |
| C++ | 0025 | `panic()` flushes what was logged and prints `panic` before `std::terminate`, which lost both |
| C++ | 0026 | `Date::makeDate`, and so `fromIso`, bubbles for no such date (month 13, February 30), where it kept the fields as given |
| C++ | 0027 | List and string index errors panic, as core's docs say, where they bubbled: reads, `set`, and inserts out of bounds, `removeLast` and `removeFirst` when empty, `reduce` of an empty list, and `String::get` at the end (`panic_out_of_bounds`) |
| C++ | 0028 | `panic()` calls `panic_hook()` first, which a test build's `run_tests` sets to throw `TemperPanic` and catches test by test, so a test that panics fails alone (`Panicked: MESSAGE`), where the whole run ended |
| C++ | 0029 | Stack traces (`stack_trace.hpp`): `install_stack_traces()`, which only generated programs call, sets a terminate handler printing an uncaught exception and the stack of generated functions (C++23 `std::stacktrace` where `stack_trace.cmake` finds it, else `backtrace()`, else none); a test's panic carries its trace (`TemperPanic::trace`); `init_once` resets its flag by a guard, not a `catch (...)` that unwound the stack before an uncaught bubble ended the process |
| C++ | 0030 | A panic while an error is being handled, as `orelse panic()`'s, adds `caused by: WHAT` to its message (`panic_cause`), and the terminate handler no longer reports the bubble it replaced as uncaught (`panicking()`), where it printed `panic` and then `uncaught bubble: bubble` |
| C++ | 0031 | No bubble (2026-11-27): `TemperPanic` and `bubble<T>()` are gone; errors are `Expected` values alone, handlers branch on them, runtime errors that bubbled now panic, and `orelse panic()` names the error as its cause (`panic_caused_by`) |
| C++ | 0034 | Each await of a broken promise gives a new `BrokenPromise`, caused by the one `breakpromise` made (2026-11-30) |
| C++ | 0035 | A generator's step fails with the `BrokenGenerator` its body throws, which `next` gives as it is, where it wrapped any failure (2026-12-01) |
| C++ | 0036 | A list builder's `splice` of its own values copies them first, where inserting a vector into itself was undefined |
| C++ | 0037 | Each plain callback form (`map`, `filter`, `join`, `reduce*`, `Mapped::forEach` and `toListWith`) is its `try` form given a callback that can't fail (`List::CantFail`); `Mapped`'s `try` forms walk a copy of the entries, as the plain forms did (2026-12-02) |
| C++ | 0038 | std regex: `compiledSplit` gone (std's Temper body splits as JavaScript does, by `compiledFind`) (2026-12-18) |
| C++ | 0043 | `Expected` converts implicitly to C++23's `std::expected` (any type declaring `value_type` and `unexpected_type`) and explicitly from one, by member templates the same at every standard, with no `#if`, so a C++14 library and a C++23 host share one definition; `to_std` and `from_std` spell them out where the host has `std::expected` (`__cpp_lib_expected`); it has no conversion to `bool` (hosts use `has_value()`), which `std::expected<bool, E> s(result)` would take as the value (2026-12-21) |
| C# | 0009 | Run async steps one at a time on one thread, and hold top-level code in a turn |
| C# | 0014 | Let host code swap the runner, block on a promise only where that can't deadlock, and resume after an await outside any turn |
| C# | 0026 | A distinct bubble, `TemperLang.Core.Bubble`, which `Core.Bubble()`, `Core.Cast<T>` (`as`), and `CastToNonNull` throw; builtins that threw host exceptions bubble (number parses and conversions, code points, string index casts, `Mapped.Get` and `RemoveGet` for a missing key, `Date` and `FromIsoString`, a regex that finds nothing), and `GetPromiseResult` turns a broken promise's exception into one |
| C# | 0027 | Index errors panic (`Core.Panic`, `Environment.FailFast`), as core's docs say, where host exceptions flew: `Listed.Get`, `Set`, `Add` and `AddAll` at a place, `RemoveLast`, `RemoveFirst`, `Reduce`, and `StringUtil.Get` |
| C# | 0028 | A panic throws `TemperLang.Core.Panic` (no `Bubble`), where `Environment.FailFast` ended the process, test runs too; an async step's panic passes the runner, and an await doesn't bubble it |
| C# | 0029 | A list builder's `splice` of its own values copies them first, where it put back what was left after removing |
| C# | 0030 | `Core.Panic(message, cause)`, a panic with the bubble an `orelse panic()` replaces as its inner exception |
| C# | 0032 | An async step's error, a panic or a host's error, is reported on stderr, not in what the program logs, and `WaitUntilSafeToExit` rethrows any, where only a panic ended the run |
| C# | 0033 | No bubble (2026-11-27): `Bubble` and `Core.Bubble()` are gone, so a handler catches only its error types; `Core.ThrowPanic<T>` panics where C# needs a value |
| C# | 0034 | No error marker (2026-11-28): `IFailure` and `Core.FailureCause` are gone (`Core.Cause` takes any exception); `Core.ThrowError<T>`, was `ThrowFailure`; `Core.IsError`, any exception but a `Panic` or a test's failure, what a handler of core's `Error` catches; `BlockPanics` catches all but a test's failure (its block can't throw an error, 2026-11-30); `AdaptGenerator` takes a predicate of what the body declares, which its steps wrap; `GeneratorNext` passes the rest as it is; `GetPromiseResult` throws a new `BrokenPromise` per wait, caused by what broke the promise |
| C# | 0035 | Generators as tmpl's state machines (2026-12-01): `Core.AdaptGeneratorFn<T>(step)` and `Core.Done<T>()`; `Async.LaunchGeneratorAsync` takes the factory and `Async.AwakeUpon(task, generator)` queues its next step; `AdaptGenerator`, its predicate of declared errors, and the iterator-driven steps are gone |
| C# | 0036 | Core's errors named as the program's (`ParseException`, was `ParseError`); an error class's constructor takes its cause last, `Exception? cause = null`, so Temper's `cause` is `InnerException`, and `Core.WithCause` and `Core.Cause` are gone (2026-12-02) |
| C# | 0041 | Sorts take `Comparison<T>`, core's `Comparator` as .NET names it, where they took `Func<T, T, int>` |
| C# | 0042 | std regex: a match's `groups` leaves out group `0`; `replace` gives the replaced text when every replacement is empty, where it gave the text unchanged; a set reaching past U+FFFF tries surrogate pairs before its basic set, so `.` matches a whole code point; a set reaching the surrogates leaves them out, so no set (`.`, any negated set, an empty one, any code point, which was `[\s\S]`, too) matches half of a pair; `PushEnd` (`\z`) and `PushWordBoundary` (ASCII, by lookaround); `CompiledSplit` gone, for std's Temper body (2026-12-18) |
| Java | 0008 | Run async steps one at a time on one runner; add `Core.awakeUpon` and the top-level turn; make `Generator` `Iterable` |
| Java | 0016 | Connect and send std/net requests on the common pool, never in the async step that calls `stdNetSend` |
| Java | 0026 | A distinct bubble, `temper.core.Bubble` (unchecked, no stack trace), which `Core.bubble()` makes; `Core.cast`, `castToNonNull`, `check`, and `requireNonNull` bubble for `as`; builtins that threw host exceptions bubble (number parses, code points, string index casts, std's `Date` through `temper.std.temporal.Core`, a regex that finds nothing), `getPromiseResult` bubbles for a broken promise (a panic's `Error` passes), and regex `replace` no longer swallows its callback's exceptions |
| Java | 0027 | Index errors panic (an `AssertionError`), as core's docs say, where host exceptions flew: `listGet`, new `listSet` and `stringGet`, `listAdd` and `listAddAll` at a place, `listRemoveLast`, `dequeRemoveFirst`, and `listedReduce*` |
| Java | 0030 | `Bubble.keepStackTraces()`, which a program's generated main method calls, so a bubble that escapes it has a stack trace; library code's stay stackless |
| Java | 0032 | `Core.finishProgram`, which generated `main`s call after the top level, waits as `waitUntilTasksComplete` does, then exits with status 1 if an error escaped an async step, where the run passed |
| Java | 0033 | No bubble (2026-11-27): `Bubble`, `Core.bubble()`, and `Core.throwBubble()` are gone, so a handler is one `catch` of its error type; `Core.keepStackTraces()` replaces `Bubble.keepStackTraces()`, for core's errors |
| Java | 0034 | No error marker (2026-11-28): `Failure` and `Core.failureCause` are gone (`Core.errorCause` takes any `RuntimeException`); `Core.throwError`, was `throwFailure`; `blockPanics` catches all but a test's failure (its block can't throw an error, 2026-11-30); a generator's step passes what's thrown (generated bodies wrap their declared errors); `getPromiseResult` throws a new `BrokenPromise` per wait, caused by what broke the promise |
| Java | 0035 | A list builder's `splice` of its own values copies them first, where clearing the removed range changed them |
| Java | 0038 | `@Nullable` where the runtime takes or keeps null (`float64Near`'s tolerances, `listSplice`'s optional arguments, `throwAssertionError`'s message, `NextIterator`'s element, `cast`'s value, `castToNonNull`'s value; `cast`'s, `castToNonNull`'s, `check`'s, and `requireNonNull`'s results are `@NonNull`, as they panic where they'd give null), so NullAway passes on it |
| Java | 0039 | `@LateInit`, for fields the compiler sets after construction; type parameters take nullable types (`<E extends @Nullable Object>`, but maps' keys), so NullAway's JSpecify mode passes on the runtime and its callers |
| Java | 0040 | std regex's `regexCompiledReplace` takes std's `Replacer` interface, where it took `Function<Match, String>` |
| Java | 0041 | std regex: `find` from an index searches the whole text (`Matcher.find(begin)`), so `^` and `\b` see its start, where a region made `^` match at the index; code points past U+00FF written `\x{…}`, which `Pattern` reads, where `\u{…}` failed; `regexFormatterPushEnd` (`\z`) and `regexFormatterPushWordBoundary` (ASCII, by lookaround); `regexCompiledSplit` gone, for std's Temper body (2026-12-18) |
| JS | 0001 | Fix the JSDoc types of eight helpers, so strict `tsc` takes generated calls without casts |
| JS | 0002 | Fix `listBuilderSplice`'s JSDoc types, likewise |
| JS | 0004 | Make `breakPromise`'s reason optional in its JSDoc |
| JS | 0015 | Type `sendRequest`'s method as any string in its JSDoc, for std/net's generated call |
| JS | 0025 | A distinct bubble: `bubble()` throws `Bubble` (an `Error` subclass carrying a mark that `isBubble` checks, the same across copies of the runtime), `panic()` a plain `Error`; builtins that threw host errors bubble (`divInt64` and `modInt64`, code points out of range, string index casts, a regex that finds nothing), and an awaited rejection bubbles |
| JS | 0026 | `Date`'s constructor and `dateFromIsoString` bubble for no such date, where JS rolled it over or gave an invalid `Date`; `requireNotNull` returns `NonNullable<T>`, so a value TypeScript narrowed to `null` checks |
| JS | 0027 | Index errors panic (`panic(message)`, an `Error`), as core's docs say: list reads, `set` (which ignored the index), inserts, and `removeLast` (which called a `bubble` they didn't import), `dequeRemoveFirst` (which bubbled), new `listedReduce`, and `stringGet` |
| JS | 0030 | `panic(message, cause)`, an `Error` with `cause`, for the bubble an `orelse panic()` replaces |
| JS | 0031 | No bubble (2026-11-27): `Bubble`, `isBubble`, and `bubble` are gone; handlers check failures by `instanceof` (`isFailure` for any) |
| JS | 0034 | No error marker (2026-11-28): `isFailure`, `failureCause`, and `failureBase` are gone (`errorCause`, `namedErrors`); `isError`, any `Error` but an `AssertionError`, a panic too, what a handler of core's `Error` catches; `blockPanics` loses its failure check (its block can't throw an error, 2026-11-30); `generatorNext` gone; each await of a broken promise throws a new `BrokenPromise`, caused by what broke it |
| JS | 0035 | List builders' `addAll` and `splice`, `filter`, and `String.fromCodePoints` take more values than a call's arguments can hold (about 120,000); `splice` clamps a negative index to 0, as core says, where JS's own counts from the end |
| JS | 0036 | std regex: `replace` gives the replaced text when every replacement is empty, where it gave the text unchanged; `split` gives an empty string for a capture that took no part, where it gave `undefined` (2026-12-18) |
| Lua | 0006 | Add promises and async blocks, which Kotlin's Lua calls but its runtime lacks |
| Lua | 0011 | Queue promise waiters behind one drain loop; make generators callable tables that `for`-`in` steps and a failed step leaves done |
| Lua | 0018 | std/net through a pluggable client (`temper.set_net_client`), by default LuaSocket's `socket.http`, on sockets that never block a turn |
| Lua | 0020 | Let generators yield values and take their factory's arguments |
| Lua | 0024 | `Int64`s on LuaJIT and 5.1: bitwise operators and shifts on the tables of halves; `int64_toint32` on every Lua; `toInt32Unsafe` signed; `toFloat64`, saturating `toInt64Unsafe`, and integer division by zero fixed; `countBetween` counting only its range without `utf8`; a 5.1 bit library that takes negatives |
| Lua | 0025 | `temper.pcall` catches only a bubble (`temper.is_bubble`, a table `temper.bubble` raises), raising anything else again; integer division by zero, failed `Float64` and `Int64` conversions, `String.toInt32` with a bad radix, and `as` on a value with no class (`temper.null`, a builtin's) bubble, where they raised strings or host errors |
| Lua | 0026 | List each module in the rockspec's `build.modules`, so `luarocks make` installs what `require` finds; powersort's early returns as `return`s, not `goto`s, so it loads on Lua 5.1 |
| Lua | 0027 | Index errors panic (`error`), as core's docs say, where they bubbled: list reads, `set` (which grew the list), inserts, `removeLast`, `removeFirst`, `reduce`, and `string_get`; `listbuilder_splice` clamps its index, where it bubbled |
| Lua | 0032 | `temper.pcall` runs its function under `xpcall`, keeping where an error that passes it was first raised (`temper.raised_trace(err)`), which `temper run`'s handler shows, where the trace began at the `orelse` that raised it again |
| Lua | 0033 | No bubble in generated code (2026-11-27): handlers use `temper.catch` alone; `temper.pcall` and `temper.bubble` stay only for the regex runtime that Kotlin generated |
| Lua | 0034 | No error marker (2026-11-28): `temper.Failure`, `is_failure`, `failure_cause`, and `failure_report` are gone (`temper.error_type` makes a root; `error_message`, `error_cause`, `error_report`); `temper.catch` with no types catches all but a test's failure, a panic too; `test_assertpanics` loses its failure check (its block can't throw an error, 2026-11-30); each await of a broken promise raises a new `BrokenPromise`, caused by the one that broke it |
| Lua | 0035 | `float64_max` and `float64_min` NaN if either argument is, where LuaJIT's `math.max` and `math.min` drop a NaN first argument (so `Float64.near` with a NaN tolerance, too) |
| Lua | 0036 | A list builder's `splice` clamps its index and count, as core says, where it bubbled or removed past the end; `splice` and `addAll` move the values after the change once, not once per value, so 200,000 values take linear time, not quadratic; both copy a builder's own values first |
| Lua | 0037 | `Float64.log10` on Lua 5.1, whose `math.log` takes no base: `math.log10` where Lua has it |
| Lua | 0038 | std regex: `compiledSplit` left to std's Temper body (`regex_compiledsplit` gone); the bundled engine rebuilt from temper-regex-engine's `lua-fixes` 3793109 with this compiler (unminified), where Kotlin had built it: `\s` has U+000B (not U+000E), space, and JavaScript's white space past ASCII, `.` excludes line ends (it excluded only U+0000), `\b` is ASCII, special sets inside a set count, `find` and `found` try a match at the end of the text, and a DFA's start includes what empty edges reach, so empty matches are found, and sets are kept as ranges, where a huge one grew per code point (2026-12-18, rebuilt 2026-12-21) |
| Lua | 0039 | Text loads through `loadstring` where Lua has it, as std regex's generated scanners need on Lua 5.1, whose `load` takes only a function, so std regex runs on 5.1 (2026-12-23) |
| Python | 0007 | Run async steps one at a time on one runner, settle promises by queueing waiters, and make promises awaitable from asyncio |
| Python | 0013 | Annotate promises and std/net's futures as `TemperFuture`, so strict checkers take a bare `await` of them |
| Python | 0026 | A distinct bubble, `temper_core.Bubble`, which `bubble()` raises, a `RuntimeError` as Kotlin's bubble is, so host code catches it as before; builtins that raised host errors raise it (casts, `Int` and `Float64` division by zero through `int_div`, `float64_div`, and the like, number parses and conversions, code points, string index casts, `mapped_get` and `map_builder_remove` for a missing key, `date_of` and `date_from_iso_string`, a regex that finds nothing), an awaited promise broken by any `Exception` bubbles, `list_map_dropping` drops only bubbles, and settling a settled promise catches only `InvalidStateError` |
| Python | 0027 | Index errors panic (`panic(message)`, a `BaseException`), as core's docs say, where `IndexError` flew: `list_get`, `list_builder_set`, inserts, new `list_builder_remove_last`, `deque_remove_first`, `listed_reduce`, and `string_get` |
| Python | 0028 | `temper_core.testing` gives an error's message (a panic's), where it left it empty |
| Python | 0029 | A label's `break_` and `continue_` return `NoReturn`, so strict checkers see a labeled jump end its branch, as `x ?? break outer` from an inner loop has it |
| Python | 0032 | `await_safe_to_exit` waits for async steps too, not only promises, and exits with status 1 if an error escaped one, where the run ended before a failing step's report and passed |
| Python | 0033 | No bubble (2026-11-27): `Bubble` and `bubble()` are gone, so handlers `except` error classes alone |
| Python | 0034 | No error marker (2026-11-28): `Failure` and `failure_cause` are gone (`error_cause` takes any exception; `CoreError` is an `Exception` with `__str__`); `block_panics` loses its failure check (its block can't throw an error, 2026-11-30); `generator_next` gone (generated bodies wrap their declared errors); each await of a broken promise raises a new `BrokenPromise`, caused by what broke it |
| Python | 0035 | Index a `Pair` as its key and value: `__getitem__`, which was misspelled `__subscript__` |
| Python | 0036 | std regex: `regex_formatter_push_end` (`\Z`); `regex_compiled_split` gone, for std's Temper body (2026-12-18) |
| Rust | 0003 | Make `Promise` a std `Future`, so Rust code can `.await` Temper promises on any executor |
| Rust | 0010 | Queue resumes on the runner (`AsyncRunner::awake_upon`), guard turns, and make `SafeGenerator` an `Iterator` |
| Rust | 0017 | Let work outside any turn hold the runner (`AsyncRunner::hold`), so `run_all_blocking` waits for the tasks it will queue |
| Rust | 0027 | Index errors panic with core's messages (`index 5 out of bounds for length 2`), where they unwrapped or panicked bare; `list_builder::splice` clamps its index, where it panicked past the end |
| Rust | 0031 | A bubble keeps the stack where it was made when `std::backtrace` captures one (`RUST_BACKTRACE` or `RUST_LIB_BACKTRACE` set; `Error::backtrace`), and `uncaught`, which a program's generated `main` calls, panics with it; a bubble without a cause or trace allocates nothing |
| Rust | 0032 | No bubble (2026-11-27): `temper_core::Error` is `Arc<dyn Failure>`, any error, and `temper_core::Result<T>` its alias, which module init and tests fail with; bubble traces and `keep_bubble_traces` are gone |
| Rust | 0033 | A list builder's `addAll` and `splice` take its own values, which deadlocked reading them under its write lock; `splice` clamps an index past the end, which overflowed |
| Rust | 0034 | Each wait for a broken promise gives a new `BrokenPromise`, caused by the one `break_promise` made (2026-11-30) |
| Rust | 0035 | Each plain callback form is its `try_` form given a callback that can't fail; the `try_` forms walk a copy of the items, as the plain forms did; `mapped::{for_each, to_list_with, try_for_each, try_to_list_with}`, were `mapped_to_list_with` and `mapped_try_*`; `TestWork` behind the `test-work` feature, which generated crates' tests turn on; core's errors by one `core_error!` macro, each message made once (2026-12-02) |
| Rust | 0036 | std regex: `compiled_find` searches the whole text from its index (`captures_at`), where it searched a slice, so positions were from the index and `^` matched there; `push_word_boundary` (`(?-u:\b)`); `compiled_split` gone, for std's Temper body (2026-12-18) |

### Versions: one version, spelled for each ecosystem

**Chosen:** Temper's version is written once, as the root `Cargo.toml`'s
`[workspace.package] version` (0.7.0), and every runtime, std, core,
generated package, and `temper --version` names it. `temper-tmpl`'s
[`version.rs`](../../../crates/temper-tmpl/src/version.rs) has the
rules: a `Version` is that base, a stage (dev, `alpha.K`, `beta.K`,
`rc.K`, or release), and the commits since the stage's tag, spelled
for each ecosystem so that every one sorts dev builds, pre-releases,
and releases in the same order:

| Stage | SemVer: npm, Cargo, NuGet, Maven, vcpkg, Conan | Python (PEP 440) | LuaRocks |
| --- | --- | --- | --- |
| dev build | `0.7.0-alpha.0.123` | `0.7.0.dev123` | `0.7.0.alpha.0.123-1` |
| alpha 1 | `0.7.0-alpha.1` | `0.7.0a1` | `0.7.0.alpha.1-1` |
| alpha 1 plus 5 commits | `0.7.0-alpha.1.5` | `0.7.0a2.dev5` | `0.7.0.alpha.1.5-1` |
| beta 1, rc 1 | `0.7.0-beta.1`, `0.7.0-rc.1` | `0.7.0b1`, `0.7.0rc1` | `0.7.0.beta.1-1`, `0.7.0.rc.1-1` |
| release | `0.7.0` | `0.7.0` | `0.7.0-1` |
| dev build after it | `0.7.1-alpha.0.5` | `0.7.1.dev5` | `0.7.1.alpha.0.5-1` |

Go would add `v`; CMake's `project(VERSION)` takes the numbers alone,
so generated `CMakeLists.txt` also sets `LIBRARY_VERSION_FULL`, and the
C++ runtime defines `TEMPER_CORE_VERSION`. `dev` appears nowhere, as
SemVer, Maven, and LuaRocks sort it above alphas or even releases; and
no spelling relies on build metadata (`+…`), which registries ignore or
reject. `temper-tmpl`'s
[`version_order`](../../../crates/temper-tmpl/tests/version_order.rs)
test sorts each spelling with its ecosystem's own comparator where one
is installed (pip's `packaging`, node-semver, Maven's
`ComparableVersion`, `NuGet.Versioning`, and LuaRocks' `vers`), all
required in CI (`TEMPER_REQUIRE_COMPARATORS`).

Where the version comes from:

- `temper-driver`'s `build.rs` reads git: the last `v` tag
  (`v0.7.0-beta.1`) and the commits since it, or since the first commit
  before any tag. After a release tag, dev builds are of the next
  patch; a workspace version ahead of the tag wins. `TEMPER_VERSION`
  (`0.7.0-rc.1`) overrides git; without git, outside this repository,
  or in a shallow clone without tags, the version is a dev build with
  no commits counted, `0.7.0-alpha.0.0`. It reruns only when HEAD or the
  tags move, so `--version`'s "modified" mark is as of then.
- `temper` sets that as the process's version first thing
  (`temper_driver::version::init`); the backends and the frontend read
  `temper_tmpl::version::current()`, which is otherwise the version
  with no commits counted. Tests, the playground, and other library
  users therefore get the same output at every commit, and a commit
  rebuilds only `temper-driver` and what uses it.
- Runtimes' package files say `0.0.0`, a version every ecosystem
  takes, so they build and test where they are; each backend's
  `runtime::VERSION` lists those spots, which `temper build` fills in
  `temper.out` (Lua's rockspec is renamed for it). std's
  `config.temper.md` says none, and std and core take Temper's in tmpl.
- Nothing is published by accident. The workspace's crates all say
  `publish = false` (`temper-driver`'s `version_guard` test checks).
  Runtimes' package files refuse publishing as they stand, and
  `temper build` drops that only for a release (no pre-release part),
  so a dev build's runtimes can't be published either
  (`runtime::VERSION`'s `unpublished`): Cargo's `publish = false`,
  npm's `"private": true`, a `Private :: Do Not Upload` classifier,
  which PyPI rejects, C#'s `IsPackable` false, and Maven's
  `skipPublishing` and `maven.deploy.skip`. LuaRocks has no such marker,
  and C++'s runtime no package file.
- Goldens of functional tests and shared programs show the version as a
  sentinel, a dev build of 0.0.0 (`0.0.0-alpha.0.0`, `0.0.0.dev0`,
  `0.0.0.alpha.0.0-1`), valid in each file, so a release changes only
  std's goldens and the version's own tests; std's, and one package file
  per backend (the `modules` program's), keep the real spellings
  (`temper-be-testkit`'s `Goldens`).
- `temper --version` prints `temper 0.7.0-alpha.0.123 (3f2b063,
  modified)`.

**Pros:** one place to change; packages built together name each
other's exact versions; every ecosystem orders builds the same way; a
version names the runtime API the output needs.

**Cons:** local tools that cache by version (Maven's `~/.m2`, NuGet's
global packages, pip) can mix two builds with the same version, as
uncommitted changes since a commit; output refers to runtimes by path
where the ecosystem allows. Commit counts can repeat across branches,
which is fine while only tagged releases are published.

Releases are tag-driven: a release comes only from a `v` tag whose
version is the workspace's (`v0.7.0`, or a pre-release of it as
`v0.7.0-beta.1`, for `version = "0.7.0"`), which
[release.yml](../../../.github/workflows/release.yml) checks
([release.py](../../../.github/ci-tools/release.py)'s `check`) before
it builds anything, and only tagged builds are released
([releasing](../../contributing/releasing.md)). The playground's About
names the build's version (temper-wasm's `version`); its generated code,
like tests', names the version with no commits counted.

### Pluggable: a description per backend

**Chosen:** each crate exports `BACKEND`, a
[`Backend`](../../../crates/temper-tmpl/src/backend.rs): name, comment
syntax, runtime files, naming rules, a `translate` function, whether
`build` writes it by default (all but C++, as Kotlin), and its
[`Tools`](../../../crates/temper-tmpl/src/backend.rs).
[`Registry`](../../../crates/temper-driver/src/lib.rs) in
`temper-driver` lists them, one cargo feature each; the frontend and
tmpl never do.

**Pros:** adding a backend is one crate, one registry line, and its
name in [`KNOWN`](../../../crates/temper-driver/src/lib.rs); the wasm
build leaves out runtimes and tools.

**Cons:** each crate also defines a `Variant` struct (profile, rules,
and version fields that differ by backend) and a `VARIANTS` list that
nothing reads.

**Status:** this compiler's ("Pluggable backends": frontend and tmpl never
list or count backends).

### Each language runs its own tests

**Chosen:** each crate's `tools.rs` says how its language runs a built
library's tests for `temper test -b`, through
[`Tools`](../../../crates/temper-tmpl/src/backend.rs)'s `test` (and an
optional `prepare`), and its top level for `temper run -b`, through
its `run`, with shared helpers in tmpl's
[`tools`](../../../crates/temper-tmpl/src/tools.rs). Most
read JUnit XML; Rust reads what `cargo test` prints, and Java a
line-per-test runner it compiles. A test that panics fails alone, with
the panic's message, and the others still run, on every backend: each
language's runner catches it test by test (C++'s through the panic
hook its test build sets), though no `orelse` does.
`temper-driver`'s
[`test_run`](../../../crates/temper-driver/src/test_run.rs) runs them
for any backend that has them, summarizing as the interpreter's runner
does, and its [`run`](../../../crates/temper-driver/src/run.rs) runs a
library, building quietly first where the language needs a build
(Cargo, CMake, `javac`, `dotnet build`), then the program with the
command's own output, so what it prints streams.

| Backend | How its tests run |
|---|---|
| C++ | CMake on the `CMakeLists.txt` this compiler writes, its test target, then the program, which writes JUnit XML |
| C# | `dotnet build`, then `dotnet test --logger:junit`, once over a solution of every library's `tests` project, then `dotnet build-server shutdown` |
| Java | `javac` on runtime, std, and libraries, then JUnit 5's launcher from Maven's local repository (Kotlin runs Maven, which needs the network) |
| JavaScript | Node's own runner, `node --test`, in one process, with its JUnit reporter, packages linked under `temper.out/js/node_modules` (Kotlin runs Mocha) |
| Lua | Each library's `tests/init-test.lua` with LuaUnit, writing JUnit XML |
| Python | `python3 -m temper_core.testing result.xml`, as Kotlin's `RunPython` |
| Rust | `cargo test`, offline, one shared target directory |

**Cons:** the backends' own CI tests (`tests/functional.rs`, about
6,500 lines over seven crates) mostly run tools with their own
commands rather than through `tools.rs`, so `temper test -b` for
Python, Lua, C++, and JS is checked only by the real-library runs in
CI and locally.

## The pipeline each backend runs

Every backend's `translate` starts the same way: the shared lowerings
its profile picks, in one order (`Profile::lower`: errors, error
parameters, `Never`, dead handlers, coroutines, panics' causes,
switches, on one copy of the program), then its own lowerings, the naming pass, and its own
translator, module by module.

| Backend | Profile: native | Generators | Lowerings, in order |
|---|---|---|---|
| C++ | `SWITCH`, `ERROR_RESULTS` | state machines | errors, coroutines, cells, naming (for its effects analysis), `spill_with` (what its order of evaluation needs), naming again |
| C# | `SWITCH` | state machines | errors, coroutines, `spill_with` (`panic()`), naming |
| Java | statements in expressions, `SWITCH` | state machines | errors, coroutines, cells, switches on `Int64` only, naming |
| JavaScript | `RUNS_TYPE_ERRORS` | `function*` | errors, switches, naming |
| Lua | `RUNS_TYPE_ERRORS` | coroutines | errors, switches, `spill`, naming |
| Python | statements in expressions, `RUNS_TYPE_ERRORS` | generators | errors, switches, naming |
| Rust | statements in expressions, `SWITCH`, `ERROR_RESULTS` | state machines | errors, coroutines, cells, naming |

Read across, the order is the same everywhere: errors, coroutines,
cells, switches, spill, naming. `Profile::lower` owns the shared part
of it; each crate lists only its own lowerings after. And "statements
in expressions" means
"handles them somehow": Rust has block expressions, but Java's and
Python's translators hoist them, and JS lacks the feature yet neither
spills nor fails; its translator hoists and orders operands itself.

## Per-backend choices

| | C++ | C# | Java | JavaScript | Lua | Python | Rust |
|---|---|---|---|---|---|---|---|
| **Target** | C++14, as Kotlin | .NET 6 (`net6.0`) | Java 17 | ES modules, Node | Lua 5.1 declared; tested on 5.4.6 and LuaJIT | Python 3.11+ | `rust-version` 1.71.1, as Kotlin, and checked on it; tested on 1.85.0, linted on 1.100.1 too |
| **Package** | `init.hpp`/`.cpp` per module, `main.cpp`, `test.cpp`, plus a CMake project (Kotlin writes none) | `src` and `program` projects, `ROOTGlobal` class, a file per type | Maven `pom.xml`, `NAMEGlobal` and `NAMEMain`, a file per type | `package.json`, `.internal.js` modules re-exported by public ones | `init.lua` per library, a rockspec | `pyproject.toml`, a package, `__all__` | a crate, `Cargo.toml` |
| **Failure (`orelse`)** | `core::Expected` values, branched on; never thrown | `try`/`catch` of the error's class; `panic()` a `Panic` | `try`/`catch` of the error's class; `panic()` an `AssertionError` | `try`/`catch`, rethrowing all but the error's class (`instanceof`) | `temper.catch`, which catches only the error's type | `try`/`except` of the error's class; `panic()` a `BaseException` | `Result` and `?`, closures for complex bodies |
| **Null** | null `shared_ptr` or `NullableParam` | `T?` | `@Nullable`, boxed | `T \| null` (JSDoc) | `temper.null` (Lua's `nil` can't be a table value) | `T \| None` | `Option<T>` |
| **Statements in expressions** | translator, after `spill_with` | translator (`hoist`, `sink`), after `spill_with` | translator (`spilled`) | translator (`pre`, `t$0`) | translator, after `spill` | translator (`:=` for `??`) | native block expressions |
| **Order of evaluation** | its own analysis ([`effects`](../../../crates/temper-be-cpp/src/effects.rs)), since C++ leaves argument order open | left to right | left to right | left to right | left to right | left to right | left to right |
| **Checked by** | `g++ -Wall -Wextra -Wpedantic -Werror` and more ([policy below](#cs-warning-policy)), at `-O1` to `-O3`; ASan, UBSan, TSan | `csc`, nullable references, warnings and analyzers as errors | `javac -Xlint:all -Werror` | `tsc --checkJs --strict` | `luac`, LuaLS | mypy and pyright, strict | `cargo build`, clippy |
| **Notable** | module `var`s under a lock; shifts defined for every count; only exports in headers; strings the runtime's shared `core::Str`, literals `TEMPER_STR("…")`, as Kotlin | parameter names are API, never renamed; culture-invariant formatting | lists that may hold null via `Core.listOf` | source maps ([`translate_with_source_maps`](../../../crates/temper-be-js/src/lib.rs)) | no `goto`, so 5.1 parses it; LuaCATS annotations | module privates start with `_` | module state safe across threads; `Arc<String>` strings |

Each row is from the crate's `lib.rs` doc comment and its profile;
the per-language API rules are in
[api-compat.md](../../../notes/api-compat.md), and the as-built notes
per backend in [notes/tmpl/profiles.md](../../../notes/tmpl/profiles.md).

### C++'s warning policy

Generated C++ compiles cleanly under whatever strict settings its
users build with, `-Werror` included, so no warning is turned off for
generated code to pass. The tests'
[`STRICT`](../../../crates/temper-be-cpp/tests/functional.rs) is `-Wall -Wextra -Wpedantic -Werror` and 33 more, `-Wnull-dereference`,
`-Wconversion`, and `-Wshadow` among them; only `-Weffc++`, older advice
than C++11's, is off. `runs` builds with it at `-O1`, and `strict`
compiles everything again at `-O2`, where more inlining shows GCC's
path-following warnings more, on g++ 12 and 14 (14 at `-O3` too,
CMake's `Release`), and in CI on clang++ with its own names for the
same set (`CLANG_STRICT`). The runtime's
headers are a system directory there, as in a user's build, so its
own few (`-Wshadow`, `-Wsign-conversion`, `-Wuseless-cast`,
`-Wfloat-equal`) are its own. When a warning is a false positive, the
fix is in what's generated or the runtime, not a pragma: an upcast to
an interface, a virtual base, goes through the runtime's `to_base`,
which tells the compiler the value isn't null, since the conversion's
null check otherwise gives `-Wnull-dereference` a path to report at the
next call on the result (a class's value is called as the class, with
no conversion); a list literal of Booleans skips `reserve`, whose
libstdc++ code g++ misreads at `-O3` (`-Warray-bounds`); and private
functions that only tests call are inside `#ifdef TEMPER_TESTS` with
the tests, so a build without them has no unused function.

## Naming rules by backend

| Rule | C++ | C# | Java | JS | Lua | Python | Rust |
|---|---|---|---|---|---|---|---|
| Private prefix | | | | | | `_` | |
| Raw keywords | | `@` | | | | | `r#` |
| Block-scoped locals | yes | yes | yes | yes | yes | no | no |
| Locals share a name only with the same type | | | | | | yes | |
| Init's lambdas avoid module names | yes | | yes | | | | |
| Members prefixed (storage `_name`) | | | | | | yes | |
| Fields apart from methods | | | | | | | yes |
| Types apart from functions and `let`s | | yes | yes | | | | |

Every backend escapes a reserved word with a trailing `_`. Case per
kind of declaration (`snake_case`, `PascalCase`, or as written) is each
`RULES`' `case` function.

## The main types and functions

Per crate, the same items:

| Language | Variant | Description | `translate` | Naming rules | Module translation | Test tools | Runtime files |
|---|---|---|---|---|---|---|---|
| C++ | [`CPP`](../../../crates/temper-be-cpp/src/lib.rs) | [`BACKEND`](../../../crates/temper-be-cpp/src/lib.rs) | [`translate`](../../../crates/temper-be-cpp/src/lib.rs) | [`RULES`](../../../crates/temper-be-cpp/src/names.rs) | [`module`](../../../crates/temper-be-cpp/src/translate.rs) | [`TOOLS`](../../../crates/temper-be-cpp/src/tools.rs) | [`FILES`](../../../crates/temper-be-cpp/src/runtime.rs) |
| C# | [`CSHARP`](../../../crates/temper-be-csharp/src/lib.rs) | [`BACKEND`](../../../crates/temper-be-csharp/src/lib.rs) | [`translate`](../../../crates/temper-be-csharp/src/lib.rs) | [`RULES`](../../../crates/temper-be-csharp/src/names.rs) | [`module`](../../../crates/temper-be-csharp/src/translate.rs) | [`TOOLS`](../../../crates/temper-be-csharp/src/tools.rs) | [`FILES`](../../../crates/temper-be-csharp/src/runtime.rs) |
| Java | [`JAVA`](../../../crates/temper-be-java/src/lib.rs) | [`BACKEND`](../../../crates/temper-be-java/src/lib.rs) | [`translate`](../../../crates/temper-be-java/src/lib.rs) | [`RULES`](../../../crates/temper-be-java/src/names.rs) | [`module`](../../../crates/temper-be-java/src/translate.rs) | [`TOOLS`](../../../crates/temper-be-java/src/tools.rs) | [`FILES`](../../../crates/temper-be-java/src/runtime.rs) |
| JavaScript | [`JS`](../../../crates/temper-be-js/src/lib.rs) | [`BACKEND`](../../../crates/temper-be-js/src/lib.rs) | [`translate`](../../../crates/temper-be-js/src/lib.rs) | [`RULES`](../../../crates/temper-be-js/src/names.rs) | [`module`](../../../crates/temper-be-js/src/translate.rs) | [`TOOLS`](../../../crates/temper-be-js/src/tools.rs) | [`FILES`](../../../crates/temper-be-js/src/runtime.rs) |
| Lua | [`LUA`](../../../crates/temper-be-lua/src/lib.rs) | [`BACKEND`](../../../crates/temper-be-lua/src/lib.rs) | [`translate`](../../../crates/temper-be-lua/src/lib.rs) | [`RULES`](../../../crates/temper-be-lua/src/names.rs) | [`module`](../../../crates/temper-be-lua/src/translate.rs) | [`TOOLS`](../../../crates/temper-be-lua/src/tools.rs) | [`FILES`](../../../crates/temper-be-lua/src/runtime.rs) |
| Python | [`PY`](../../../crates/temper-be-py/src/lib.rs) | [`BACKEND`](../../../crates/temper-be-py/src/lib.rs) | [`translate`](../../../crates/temper-be-py/src/lib.rs) | [`RULES`](../../../crates/temper-be-py/src/names.rs) | [`module`](../../../crates/temper-be-py/src/translate.rs) | [`TOOLS`](../../../crates/temper-be-py/src/tools.rs) | [`FILES`](../../../crates/temper-be-py/src/runtime.rs) |
| Rust | [`RUST`](../../../crates/temper-be-rust/src/lib.rs) | [`BACKEND`](../../../crates/temper-be-rust/src/lib.rs) | [`translate`](../../../crates/temper-be-rust/src/lib.rs) | [`RULES`](../../../crates/temper-be-rust/src/names.rs) | [`module`](../../../crates/temper-be-rust/src/translate.rs) | [`TOOLS`](../../../crates/temper-be-rust/src/tools.rs) | [`FILES`](../../../crates/temper-be-rust/src/runtime.rs) |

Also worth knowing: each crate's `NotYet` (what it doesn't cover yet;
`translate` returns it, never panics); its `ops.rs` `unspelled` (the
operators it lacks, which its `tables.rs` test expects empty) and
`connected.rs` `TABLE`; C++'s [`Effects`](../../../crates/temper-be-cpp/src/effects.rs)
and [`needing_temporaries`](../../../crates/temper-be-cpp/src/effects.rs),
[`cmake_lists`](../../../crates/temper-be-cpp/src/lib.rs), and
[`test_main`](../../../crates/temper-be-cpp/src/lib.rs); and Java's
[`pom`](../../../crates/temper-be-java/src/lib.rs) and
[`main_class`](../../../crates/temper-be-java/src/lib.rs).

Shared by the driver: [`checked`](../../../crates/temper-driver/src/lib.rs)
(to tmpl and validated), [`with_std`](../../../crates/temper-driver/src/lib.rs)
(std's naming interface for a backend), and
[`translate`](../../../crates/temper-driver/src/lib.rs). Shared by the
tests: [`temper-be-testkit`](../../../crates/temper-be-testkit/src/lib.rs).

## Tests

| Test | What it pins | Where |
|---|---|---|
| Goldens | Each covered functional test's and shared program's output, file by file, in `tests/goldens/` (93 for C++ to 404 for C#); `UPDATE_SNAPSHOTS=1` rewrites them for review | each crate's `tests/functional.rs` |
| Source maps | JavaScript's maps, on every case: none empty; each mapping lands on matching source, in bounds and in order; every statement (compiler-made too) and declaration written starts one, each declaration's name has a named one, and a block's statements are written in their order; two maps are goldens, as examples | `temper-be-js`'s `tests/functional.rs`, `source_maps` |
| Runs | The output runs with the language's own tools against its runtime and logs what Kotlin's backend is expected to log; tests run as tests compare their errors with `expectedFailures` | each crate's `tests/functional.rs` |
| Strict checkers | The checkers in [the table above](#per-backend-choices), on every case; ill-typed programs' output is skipped, as Kotlin's | each crate's `tests/functional.rs` |
| Strict at `-O2` | C++'s every generated file compiled at `-O2` with `STRICT` by g++ 12 and 14 (14 at `-O3` too), and in CI by clang++ too ([policy](#cs-warning-policy)) | `temper-be-cpp`'s `tests/functional.rs`, `strict` |
| Sanitizers | C++ under ASan, UBSan, and TSan; `module-state` from 8 threads on every backend that has threads | `temper-be-cpp`'s `tests/functional.rs`; testkit's `threads_expected` |
| Tables | Every operator spelled; every connection keyed by a real connected declaration | each crate's `tests/tables.rs` |
| Host code | A library's own connected functions and classes, with host files, as is and under `--no-connected` | each crate's `tests/host/` and `CONNECTED` cases |
| Against the interpreter | The shared programs log on the interpreter what each backend must log | [`programs_log_as_the_interpreter_does`](../../../crates/temper-be-testkit/tests/programs.rs) |
| Real libraries | Hrefine, Chromarite, Ordable, Kelpto, and Wherewith pass their tests on all seven locally; in CI, Chromarite and Ordable on C#, Java, JS, Lua, and Python | CI's `temper test -b` steps |

A missing tool skips its test with a message, unless
`TEMPER_REQUIRE_CHECKERS` is set, as in CI, where it fails, except
what `TEMPER_ALLOW_MISSING` names (comma-separated words in the
message, as `LuaLS`), which the weekly `platforms` job sets where a
platform can't have a tool ([ci.md](../../contributing/ci.md)).

`temper test -b csharp` and `-b java` hide the compilers' warnings,
as Kotlin's do, unless `TEMPER_STRICT_WARNINGS` is set, as in CI's
runs of the real libraries: then a warning in std, a library, or its
tests fails them, as in the backends' own tests (the C# runtime's
nullable warnings, Kotlin's, aside). All five libraries compile
without one (2026-11-10).

With `TEMPER_JAVA_NULL_CHECKS=1`, `-b java` also runs NullAway's null
checks in each javac, the runtime's too (`tools::nullaway_jars`; [Java
nullness](../../contributing/README.md#java-nullness)), failing without
its jars in Maven's local repository or javac 21.0.8 or later. Without
it, users' builds run no checker, as on other backends; the backend's
own tests run NullAway wherever it can, and CI requires it. The six
libraries pass it (2026-12-03).

Every command a backend's tools start goes through `temper_tmpl::tools`'s
`output` and `program` ([`children.rs`](../../../crates/temper-tmpl/src/children.rs)):
each runs in a process group of its own, killed when it ends, times
out (600 seconds by default), or `temper` is interrupted, and on Linux
dies with `temper`; tools that want a memory limit ask for it with
`limit_memory` ([the CLI's page](../../tools/cli.md#what-tools-start)).
The OS calls for this are `temper-os`'s
([OS calls in one crate](07-cli.md#os-calls-in-one-crate-the-only-unsafe-code)).

**Not covered:** the declared MSRV (generated crates say 1.71.1; CI
builds them with 1.85.0, and lints them with 1.100.1's clippy too);
PUC Lua 5.1 (LuaJIT runs the Lua tests);
C#'s `net48` side, and Java 8; output built against published
runtimes rather than those beside it; and `temper test -b`
through each `tools.rs` in the backends' own test suites.

## Known weaknesses and plans

- **Unpublished runtimes.** Output names its own build's runtime
  version ([Versions](#versions-one-version-spelled-for-each-ecosystem)),
  which no registry has until the first tagged release publishes them.
- **Untested MSRV and older targets.** One CI job on Rust 1.71.1, or a
  newer MSRV (api-compat.md, proposed change 11); C#'s `net48` and .NET
  8 are a to-do in [roadmap.md](../../../notes/tmpl/roadmap.md)
  ("State").
- **Hoisting in every translator.** The rest of the planned `hoist`
  pass would let translators handle only statements and plain
  expressions; then profiles could say truthfully which backends keep
  statements inside expressions.
- **Hand-written pipelines.** One `prepare(program, profile)` in tmpl,
  in a fixed order, validated in debug builds; C++'s double naming pass
  could then share one map.
- **Rust builds code as strings.** Its nullables write
  `if let Some(x) = x` as a path whose text starts with `let`, parse
  that text back, and the printer special-cases it, though the tree has
  `Expr::Let`; a tuple is a call of an empty path. Plan: use `Expr::Let`
  and add a tuple expression; goldens unchanged.
- **Java decides nullability by text.** Whether a field's type is
  nullable is read from its printed type (`@Nullable …`) and a list of
  primitive names; it should come from the `TypeId`.
- **Dead and repeated code.** `VARIANTS` in all seven crates, never
  read; `NotYet` and its `Display` in each; `Variant` fields that differ
  only in which version they carry; std special-cased by the name
  `"std"` in several crates. Plans: delete `VARIANTS`, one `NotYet` in
  tmpl, and one way to ask whether a library is std, each as
  restructuring.
- **Seven printers.** Helpers shared by several (float literals, string
  parts, host wrappers) could move to tmpl first, a shared printer core
  later.
- **Long functions.** Several translators' `module` functions run to
  400 lines, and Rust's and Java's `lib.rs` mix packaging with
  translation; splitting packaging out is restructuring for later.
- **Stale comments.** C++'s variant doc still says a program needing
  statements out of expressions is `NotYet` because the hoisting pass
  isn't built, though `spill` and its translator handle them now.
