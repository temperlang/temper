# The settle loop in detail

The settle loop takes a library's trees from [syntax](01-syntax.md) and
rewrites them, in place, until every node is a core construct or an
error: names resolved, macros expanded, and, in a second round, types
inferred ([typing](03-typing.md)). This page is the long companion to
[2. The settle loop](../02-settle-loop.md): the decisions behind the
loop, its main types and functions, the tests that pin it, and what's
weak. It's about the compiler's architecture; for what Temper's macros
and names mean, see the [language reference](../../language/README.md).

## Contents

- [Where it sits](#where-it-sits)
- [Decisions](#decisions)
  - [Work items waiting on facts, instead of stages](#work-items-waiting-on-facts-instead-of-stages)
  - [A scheduler that knows nothing of Temper](#a-scheduler-that-knows-nothing-of-temper)
  - [Facts are only added](#facts-are-only-added)
  - [Deterministic order, and forcing the earliest stuck item](#deterministic-order-and-forcing-the-earliest-stuck-item)
  - [A step budget](#a-step-budget)
  - [Two rounds, and passes between and after](#two-rounds-and-passes-between-and-after)
  - [Reading a block before visiting it](#reading-a-block-before-visiting-it)
  - [Names as ids, symbols in one table](#names-as-ids-symbols-in-one-table)
  - [Builtin macros in Rust, rewriting in place](#builtin-macros-in-rust-rewriting-in-place)
  - [Decorators matched by name](#decorators-matched-by-name)
  - [`@json`'s members generated as Temper text](#jsons-members-generated-as-temper-text)
  - [Imported modules settled with the importer, once per process](#imported-modules-settled-with-the-importer-once-per-process)
  - [Top levels in dependency order](#top-levels-in-dependency-order)
  - [Content tags worked out after settling](#content-tags-worked-out-after-settling)
- [The main types and functions](#the-main-types-and-functions)
- [Tests](#tests)
- [Known weaknesses and planned changes](#known-weaknesses-and-planned-changes)

## Where it sits

```mermaid
flowchart LR
  files["Library: every file's tree in one arena"] --> r1["Round 1: read blocks, visit expressions, inherit"]
  r1 --> dead["drop_dead_branches"]
  dead --> flow["find_flow_facts, parents"]
  flow --> r2["Round 2: infer types, decide object literals"]
  r2 --> checks["check_types, type_all_exprs"]
  checks --> order["run_order, sort_top_levels, tests"]
  order --> settled["Settled: tree, scopes, typing, module order"]
```

[`settle`](../../../crates/temper-frontend/src/settle.rs) takes a
[`Library`](../../../crates/temper-frontend/src/library.rs) and returns a
[`Settled`](../../../crates/temper-frontend/src/settle.rs): the rewritten
tree, the [`Scopes`](../../../crates/temper-frontend/src/scope.rs) its
names resolved to, the [`Typing`](../../../crates/temper-frontend/src/typing.rs)
table, and each module as a
[`SettledModule`](../../../crates/temper-frontend/src/settle.rs), in the
order modules run. The interpreter, `to_tmpl`, and the editor queries
all start from a `Settled`. Its state while running is one struct,
[`Settle`](../../../crates/temper-frontend/src/settle.rs), whose methods
are spread by topic over `settle.rs`, `macros.rs`, `classes.rs`,
`imports.rs`, `testing.rs`, `extensions.rs`, `flow.rs`, and typing's
files.

## Decisions

### Work items waiting on facts, instead of stages

**Chosen:** each piece of work is an item. A step either finishes it or
stops on one missing fact, and the item waits on exactly that fact.
Publishing the fact makes exactly its waiters ready. The facts today are
the four cases of [`Fact`](../../../crates/temper-frontend/src/settle.rs):
a scope's declarations are complete, a class's scope is complete with
what it inherits, a declaration's type is known, and an object literal's
class is decided.

**How Kotlin Temper does it:** a module advances through fixed stages
(`stage/Stage.kt`: Lex, Parse, Import, DisAmbiguate, SyntaxMacro,
Define, Type, FunctionMacro, Export, Query, GenerateCode, and Run), each
one a pass over the whole module, mostly by partially interpreting it
(`InterpretiveDanceStage.kt`), which calls macros as values found in the
environment. A module waits for the modules it imports to reach Export
before it moves on (`Module.kt`, `prerequisitesMetFor`).

**Alternatives:** fixed passes, as Kotlin; a demand-driven query system
with memoization and recomputation (salsa style); or repeated passes to
a fixed point.

**Pros:**

- Forward references need no stage order: a name used before it's
  declared waits on its scope, nothing more.
- A macro that needs a type waits for it like any other fact, rather
  than needing a later stage of its own (the object literal does today).
- Work is done once: nothing is re-walked unless something it waits on
  arrives.
- Why something hasn't settled is a question with an answer: the fact
  an item waits on ([`Engine::chain`](../../../crates/temper-frontend/src/engine.rs)).

**Cons:**

- No stage boundary to dump and diff, as Kotlin's REPL can dump each
  stage; the settled tree is the one snapshot.
- Order is subtler: every rule that keeps results deterministic and
  final has to hold for every step ([below](#facts-are-only-added)).
- Recomputation isn't there: a fact can't change, so an editor's
  incremental rebuild can't reuse this within a library.

**Why:** Temper's macros can declare names other statements need, and
can need types before they know what to produce, so any fixed stage
order is wrong for some program. This compiler's design, not yet presented to the team.

### A scheduler that knows nothing of Temper

**Chosen:** [`Engine`](../../../crates/temper-frontend/src/engine.rs) is
generic over its fact type and holds only items, waits, and facts. What
an item does is [`Work`](../../../crates/temper-frontend/src/settle.rs),
dispatched in [`run`](../../../crates/temper-frontend/src/settle.rs).

**Pros:** about 250 lines, with unit tests that simulate plans of waits
without any Temper. Steps can't reach into scheduling.

**Cons:** steps return `Err(fact)` through many layers (`Result<_,
Fact>` runs through most of typing), and re-run from the start when
woken, so a step must be safe to redo. Partial progress is kept by hand,
as a block's `next` statement.

### Facts are only added

**Chosen:** a resolved name never changes, a declaration's type never
changes, and a macro rewrites only its own call node. Three rules keep
that true:

- **Outside in.** A call's arguments aren't visited until its callee
  resolves, and nothing under a macro call is touched until it expands.
- **No early publishing.** A macro call publishes nothing until it has
  expanded.
- **Lookups that passed an incomplete scope are recorded.** A statement's
  own macro name, and a forced lookup, may resolve past a scope that's
  still being read. Each such lookup is kept, and if the name is
  declared there later, that's an error, `DeclaredAfterUse`, rather than
  a changed resolution ([`declare`](../../../crates/temper-frontend/src/settle.rs)).
  They're kept by scope and name, so a declaration finds its own at once.

Debug builds check the rest: every read of a declaration and every
rewrite is logged with its step, and
[`check_reads`](../../../crates/temper-frontend/src/settle.rs) asserts no
step read a node that a later step rewrote. Tests run in debug, so the
fuzzer checks this on every input.

**Pros:** termination and determinism are easy to argue, and nothing is
ever recomputed.

**Cons:** a macro that would like to look at a sibling after it settles
can't, and typing can't revise a type it's published, so whatever's
forced stays unknown.

### Deterministic order, and forcing the earliest stuck item

**Chosen:** the ready queue is a heap ordered by (phase, source
position, creation). When it's empty and items still wait,
[`next_step`](../../../crates/temper-frontend/src/engine.rs) forces the
earliest waiting item ([`stuck`](../../../crates/temper-frontend/src/engine.rs)):
its step runs again knowing that its fact won't come, and usually makes
an error node, or for a type, leaves it unknown. A forced lookup treats
scopes as complete.

**Alternatives:** report every stuck item at once; or break only true
cycles and report the rest.

**Pros:** the same input gives the same tree and the same errors, in the
same order, every run, which the fuzzer checks. Forcing one item at a
time keeps follow-on errors down, since forcing it may let others go on.

Since a step always ends done, ready, or waiting, when nothing is ready
every waiting item's chain of waits ends at a done item, a fact nobody
produces, or a loop, so the earliest waiting item is stuck. The engine
keeps waiting items in an ordered set, so finding it is taking the
set's first, and an item forced leaves its fact's waiters as it is,
which publishing skips: forcing costs the same however many items
wait.

**Cons:** a long chain of stuck items is forced one by one.

### A step budget

**Chosen:** `1000 + 100 × nodes` steps, set once from the tree's size at
the start; in a session that grows (the REPL, the library cache), each
round gets that many for the nodes it adds, unused steps not carried
over. Running out reports `OutOfSteps` ("Gave up after N steps", the
round's) at the next item's node and stops the round. The library
cache then drops the session, so later libraries settle what it left
half done afresh, as they would alone. A cached round's budget counts
only the nodes it adds, not those of modules earlier rounds settled,
so whether a library near the limit gives up, and the N it gives,
may differ from settling it alone.

**Pros:** a runaway expansion can't hang the compiler, in the editor
or the playground.

**Cons:** the message doesn't say what was looping; the design meant it
to name the cycle. When round 1 runs out, typing and its checks don't
run at all.

### Two rounds, and passes between and after

**Chosen:** [`settle`](../../../crates/temper-frontend/src/settle.rs) runs
the loop twice: first expansion (phases 0 and 1: read blocks, visit
expressions, inherit), then typing (phase 2: infer declarations' types
and decide object literals). Between them,
[`drop_dead_branches`](../../../crates/temper-frontend/src/dead_branches.rs)
keeps only the live branch of an `if (false)` whose dead branch has an
error, after folding an undeclared name's `!= null` to `true`. Kotlin
does both silently; this compiler reports the errors as errors and folds only
to recover, so the code generated past them runs as Kotlin's does. Then
[`find_flow_facts`](../../../crates/temper-frontend/src/flow.rs)
walks every function. After them, typing's checks and recording, then
module order and top-level order, are passes over the whole tree.

**Alternatives:** truly one loop, with typing items made as soon as a
declaration expands, as the design describes; or full stages.

**Pros:** simple and fast today. Every macro but the object literal needs
only syntax, so typing after expansion loses nothing yet. Flow facts and
the checks see the whole settled tree.

**Cons:** "no stages" overstates it. The overview and the design notes
say one loop; it's one scheduler, run twice, with passes around it. A
macro can't wait on a type in round 1, so Temper-written macros and
on-demand compile-time evaluation, which Kotlin's interpretive dance
does, need typing to interleave with expansion first.

**Why:** typing came in milestone 4, after the loop, and the second
round was the smallest step. It's a known gap, to say plainly.

### Reading a block before visiting it

**Chosen:** a block's statements are read in order first
([`read_block`](../../../crates/temper-frontend/src/settle.rs), phase 0),
each expanded only as far as needed to see what it declares
([`head`](../../../crates/temper-frontend/src/settle.rs)): a statement
whose callee is a macro is expanded at once, and again if that gives
another macro call. Then the scope is complete, and the statements are
visited (phase 1) by [`expr`](../../../crates/temper-frontend/src/settle.rs).

A statement's macro name is looked up against the declarations so far
(`so_far` in [`lookup`](../../../crates/temper-frontend/src/scope.rs)),
so `let` can expand before the block is complete; a later local of the
same name then shadows it only after its declaration, as in Kotlin. A
block's locals are visible from their declaration on, and functions and
classes all through the block, for mutual recursion
([`declare`](../../../crates/temper-frontend/src/settle.rs)), which are
Kotlin's rules.

**Pros:** forward references work without a separate declaration pass,
and macro names resolve without waiting on the block they're in.

**Cons:** the phase split is per block, so a deep tree goes through many
small reads and visits, one item per expression visited.

### Names as ids, symbols in one table

**Chosen:** a name's text is an interned
[`NameId`](../../../crates/temper-syntax/src/names.rs); resolution is a
side table from each name node to a
[`SymbolId`](../../../crates/temper-frontend/src/scope.rs); and symbols
are one flat table of [`Symbol`](../../../crates/temper-frontend/src/scope.rs)
structs, each with a [`SymbolKind`](../../../crates/temper-frontend/src/scope.rs),
owner [`Scope`](../../../crates/temper-frontend/src/scope.rs), slot,
and declaring node. A macro that means a particular builtin inserts a
name already resolved to it ([`builtin_name`](../../../crates/temper-frontend/src/settle.rs),
[`hidden`](../../../crates/temper-frontend/src/scope.rs)), so a user's
local can't capture it. Compiler temporaries are never interned, so they
can't clash with source names.

**How Kotlin Temper does it:** a hierarchy of name types
(`ParsedName`, `ResolvedName`, `SourceName`, `Temporary`, `BuiltinName`,
`ModularName`, `ExportedName`, and more), with the tree re-mapped from
one to another as stages go.

**Pros:** comparing names is comparing integers; hygiene without a
separate resolved-name type; a symbol's slot is its place in the
interpreter's frame.

Scopes keep their symbols in declaration order, for frames and exports,
and a lookup finds a name's latest symbol in a scope from one map keyed
by scope and name, the earlier ones of that name following from each
symbol's `shadows` ([`named`](../../../crates/temper-frontend/src/scope.rs)),
so a lookup costs the same however many names a module or the builtins
have.

A type's name is read through aliases, `let A = B` and imports, by
[`type_symbol`](../../../crates/temper-frontend/src/scope.rs). Where
each chain of aliases ends is found once, when round 1 is done and
names are final ([`end_aliases`](../../../crates/temper-frontend/src/scope.rs)),
marking each alias passed as in a cycle until its end is found, so each
use reads it from a map; debug builds check it still holds after round
2. Before then, each call follows the chain itself.

**Cons:** a map entry for each name in each scope beside the list, and
round 1's few alias reads still follow each chain.

### Builtin macros in Rust, rewriting in place

**Chosen:** every macro is builtin: a case of
[`Macro`](../../../crates/temper-frontend/src/builtins.rs), expanded by
[`expand`](../../../crates/temper-frontend/src/macros.rs) into
[core constructs](../../../crates/temper-frontend/src/core.rs) by
rewriting its own call node ([`rewrite`](../../../crates/temper-frontend/src/settle.rs)).
Whatever it produces is visited afterwards. Builtins the grammar names
directly, such as `desugarOperation` and `stringExpr`, go through
[`expand_syntax`](../../../crates/temper-frontend/src/macros.rs).

**How Kotlin Temper does it:** macros are values in the builtin
environment, written in Kotlin, and the interpreter calls them as it
walks the module in each stage. Temper-written macros run the same way.

**Pros:** each expansion costs about as much as a parser rule; the core
constructs are a small, fixed set that typing, the interpreter, and
`to_tmpl` all understand ([`core`](../../../crates/temper-frontend/src/core.rs)
documents each layout).

**Cons:** no macros written in Temper yet, and adding a macro means
adding Rust. Core constructs pack flags and counts into the node's
`data` word (`LET_VAR`, `CLASS_SEALED`, counts shifted by
`TYPE_PARAMS_SHIFT`), so layouts are read through helpers such as
[`let_parts`](../../../crates/temper-frontend/src/core.rs) and
[`fn_parts`](../../../crates/temper-frontend/src/core.rs), not types.

### Decorators matched by name

**Chosen:** `@export`, `@fun`, `@sealed`, `@keep`, `@json`,
`@connected`, `@var`, and `@auto("==")` are recognized by the
decorator's text in [`expand_decorate`](../../../crates/temper-frontend/src/macros.rs),
and member modifiers (`public`, `private`, `static`, `connected`,
`overload`, `noProperty`, and more) by text in the class macro. Each
recognized one adds its declaration to a set on
[`Settle`](../../../crates/temper-frontend/src/settle.rs) (`exports`,
`connected`, `fun_interfaces`, `sealed`, `json_decorated`, and others),
read when the declaration expands. In core alone, a bodiless
`@connected` declaration of a builtin's name, as `export let if;`,
declares nothing ([`supplied_by_frontend`](../../../crates/temper-frontend/src/settle.rs)),
as core's class named as a builtin type is that type, so core's own
code still names the builtin; the declaration is there for its docs.

**How Kotlin Temper does it:** decorators are builtins in the
environment (`BuiltinEnvironment.kt`), resolved like any name.

**Cons:** a user's own `export` or `connected` doesn't shadow the
builtin, as it would in Kotlin; a misspelled decorator is silently
ignored; and a declaration's modifiers are spread over eight sets
rather than one record, which the design asked for (declaration
facts in one place). A few other places match
text the same way: `rgx` in [`call`](../../../crates/temper-frontend/src/settle.rs)
and `label` in [`enter_block`](../../../crates/temper-frontend/src/settle.rs).

**Status:** a known shortcut, with a plan to resolve decorators as
builtins.

### `@json`'s members generated as Temper text

**Chosen:** when the class macro lowers a `@json` type,
[`json_members`](../../../crates/temper-frontend/src/json.rs) writes its
`encodeToJson`, `decodeFromJson`, and `jsonAdapter` and its adapter
class as Temper source with placeholders, parses it
([`add_fragment`](../../../crates/temper-frontend/src/library.rs)), and
puts in for each placeholder a copy of the type's own type expression, a
value, or a name resolved in `std/json` ([`resolve_std_ref`](../../../crates/temper-frontend/src/json.rs)),
whatever the module imports. The members are lowered as written ones
are, and the adapter class is read after the type's statement. A sealed
interface's decoder needs all its subtypes, so it's a placeholder call
until the module's scope is complete
([`json_sealed_body`](../../../crates/temper-frontend/src/json.rs)). The
generated nodes are all spanned at the `@json`, with empty spans, so a
local is visible from where it's declared on.

**How Kotlin Temper does it:** `JsonInteropPass` builds the same code as
trees of resolved names, between the define and type stages.

**Cons:** text is parsed again for each type, and an error in generated
code points only at the `@json`.

### Imported modules settled with the importer, once per process

**Chosen:** a library is one [`Library`](../../../crates/temper-frontend/src/library.rs).
[`load_imports`](../../../crates/temper-frontend/src/project.rs) adds the
files of every module an import names, std's included (but not a
library's config, a module of its own), into the importer's library,
and the loop settles them all together. An import
([`import`](../../../crates/temper-frontend/src/imports.rs)) waits on the
imported module's scope, then becomes `let c = b`, with `b` resolved to
the exported symbol. Modules then run in import order
([`run_order`](../../../crates/temper-frontend/src/settle.rs)).

`build` and `test` share one arena across a work root's libraries
([`LibraryCache`](../../../crates/temper-frontend/src/library_cache.rs)):
each library is a round of an
[`Incremental`](../../../crates/temper-frontend/src/settle/incremental.rs)
session, as a REPL input is, which settles only the modules not loaded
yet, against those settled before. Its view is its own modules and
what they import, in the order settling it alone gives. So each module
is parsed and settled once per process. Autoescaping plans only the
round's own tagged strings, and a finished round's items and parse
trees are freed. A library that shares nothing with those before it
starts a new arena, so unrelated libraries don't pile up: peak memory
is about as before, or less (Kelpto's ten libraries about 103 MiB, as
before; nine showcase libraries in one work root 75 MiB, against 81).

**Alternatives:** settle each library once and give importers only its
exported interface, as the design describes ("Imports across
libraries"). That needs library-qualified ids in scopes, typing, tmpl, and
the interpreter, which all follow `NodeId`s into imported bodies.

**Pros:** one arena, one loop, and the same code path for one file or
fifty; cross-module forward references wait like any other. The shared
arena reuses the REPL's rounds, with nothing new to keep in step.

**Cons:** the arena only grows, so libraries that import each other
are all held until the next unrelated library starts a new arena, and
that one settles std's modules again. Whether a library is unrelated
is judged by its own files' imports only, so one that reaches earlier
libraries only through a library not loaded yet settles them again. A
library takes a session of its own, dropped with its view, when
sharing could change it: core or std as the library itself, or a
module missing some of its directory's files (as an ignore file can
make it). Which library a file belongs to is still
worked out from directory prefixes. The language server still settles
a library with its dependencies on each change.

**Status:** the cache landed 2026-12-03 (RFC 675's "beside" chunk); a
future `watch` would start a new cache, or rewind to before the first
changed library's round, when sources change
([library cache](../../../crates/temper-frontend/src/library_cache.rs)).

### Top levels in dependency order

**Chosen:** after settling, each module's top-level statements are put
in dependency order ([`sort_top_levels`](../../../crates/temper-frontend/src/order.rs)),
as Kotlin's `SortTopLevels.kt` arranges them: each after the
declarations it reads and their assignments, otherwise in source order,
a cycle broken where the walk enters it. The settled tree is reordered
to match, so it prints in the order it runs. This is Kotlin's language
behavior, copied.

### Content tags worked out after settling

**Chosen:** a tagged string, as a library's `html"<a href='${u}'>"`,
settles to appends on an accumulator, which would propagate the
language's contexts at run time. Where the accumulator's class
implements an interface named `ContextualAutoescapingAccumulator`, one
pass at the end of `settle`, once the tree is typed and ordered
([`optimize_autoescaping`](../../../crates/temper-frontend/src/autoescape.rs)),
runs the class's propagation over the fixed parts on the interpreter,
within [the compile-time allowlist](04-interpreter.md#what-runs-at-compile-time-an-allowlist),
and rewrites the block to append each fixed part's effects and call
the escapers it picked directly. The interpreter, tmpl, and every
backend see the rewritten code.

The walk is structured, over the tree: blocks in order, an `if` as two
branches, a loop's body once, jumps joined at their targets. Where
paths join, or a loop comes back to its start, the states must be the
same by the class's `sameStatePredicate`, so the convention needs that
predicate to be exact equality. A path that leaves the tagged string
(`return`, `bubble()`, `panic()`, or a jump out) is dropped, since no
later append runs on it. The new nodes are typed like the rest; if
anything doesn't hold, the rewrite is undone, so the pass never adds an
error. What the library reports through its callout becomes a
diagnostic at the level it gives (hints in a test's body).

**Pros:** generated code calls escapers directly, with no run-time
propagation. Anything the pass can't prove (an accumulator used other
than by its appends and `.accumulated`, appends in closures other than
`for … of` bodies or in conditions, a fixed part that isn't a
constant, a value code can't make again, a run past its steps) is
left as written, which is always safe.

**Cons:** it's one hard-coded pass, matched by an interface's name,
where the general answer is a macro written in Temper in the library.
`exportAnalyses`' data files aren't written, as no backend makes data
files. A branch or loop inside a nested language (`<script>`, a URL or
CSS attribute) folds only if the library's predicate compares those
states by value.

**Kotlin Temper** has the same pass (`OptimizeContextualAutoescapingBlocks`)
with the same conventions, so libraries written for it fold here too.

## The main types and functions

### The scheduler

- [`Engine`](../../../crates/temper-frontend/src/engine.rs): items, a
  ready heap, `waiters` from each fact to its items, `producers` from a
  fact to the item that will publish it, and `published`.
- [`ItemId`](../../../crates/temper-frontend/src/engine.rs) and
  [`Item`](../../../crates/temper-frontend/src/engine.rs): an item's phase,
  position, fact waited on, and whether it's done or queued.
- [`Next`](../../../crates/temper-frontend/src/engine.rs): run, force,
  settled, or out of budget.
- [`add`](../../../crates/temper-frontend/src/engine.rs),
  [`wait`](../../../crates/temper-frontend/src/engine.rs),
  [`again`](../../../crates/temper-frontend/src/engine.rs),
  [`done`](../../../crates/temper-frontend/src/engine.rs),
  [`publish`](../../../crates/temper-frontend/src/engine.rs), and
  [`will_produce`](../../../crates/temper-frontend/src/engine.rs).

### The loop

- [`Fact`](../../../crates/temper-frontend/src/settle.rs),
  [`Work`](../../../crates/temper-frontend/src/settle.rs) (block, expression,
  inherit, type, object literal), and the phases `READ_BLOCKS`, `VISIT`,
  and `TYPES`.
- [`run`](../../../crates/temper-frontend/src/settle.rs) dispatches each
  item and records its [`Outcome`](../../../crates/temper-frontend/src/settle.rs).
- [`read_block`](../../../crates/temper-frontend/src/settle.rs),
  [`head`](../../../crates/temper-frontend/src/settle.rs), and
  [`declare`](../../../crates/temper-frontend/src/settle.rs): reading.
- [`expr`](../../../crates/temper-frontend/src/settle.rs),
  [`call`](../../../crates/temper-frontend/src/settle.rs),
  [`resolve_name`](../../../crates/temper-frontend/src/settle.rs), and
  [`lookup`](../../../crates/temper-frontend/src/settle.rs): visiting.
- [`enter_block`](../../../crates/temper-frontend/src/settle.rs),
  [`enter_fn`](../../../crates/temper-frontend/src/settle.rs),
  [`enter_type_params`](../../../crates/temper-frontend/src/settle.rs), and
  [`enter_class`](../../../crates/temper-frontend/src/classes.rs): scopes
  from node kinds. [`inherit`](../../../crates/temper-frontend/src/classes.rs)
  completes a class's scope once its supertypes' are.
- [`rewrite`](../../../crates/temper-frontend/src/settle.rs),
  [`set_children`](../../../crates/temper-frontend/src/settle.rs),
  [`become_node`](../../../crates/temper-frontend/src/settle.rs), and
  [`error`](../../../crates/temper-frontend/src/settle.rs): every change to
  the tree, logged for the debug check.

### Scopes and symbols

- [`Scopes`](../../../crates/temper-frontend/src/scope.rs),
  [`Scope`](../../../crates/temper-frontend/src/scope.rs), and
  [`ScopeKind`](../../../crates/temper-frontend/src/scope.rs).
- [`Symbol`](../../../crates/temper-frontend/src/scope.rs) and
  [`SymbolKind`](../../../crates/temper-frontend/src/scope.rs).
- [`Lookup`](../../../crates/temper-frontend/src/scope.rs): found, wait on
  a scope, or missing.

### Macros and builtins

- [`Builtin`](../../../crates/temper-frontend/src/builtins.rs),
  [`Macro`](../../../crates/temper-frontend/src/builtins.rs), and
  [`Function`](../../../crates/temper-frontend/src/builtins.rs); the names
  every module starts with are [`BUILTINS`](../../../crates/temper-frontend/src/builtins.rs)
  and [`TYPES`](../../../crates/temper-frontend/src/builtins.rs).
- [`expand`](../../../crates/temper-frontend/src/macros.rs) and the
  macros: [`expand_let`](../../../crates/temper-frontend/src/macros.rs),
  [`expand_fn`](../../../crates/temper-frontend/src/macros.rs),
  [`expand_when`](../../../crates/temper-frontend/src/macros.rs),
  [`expand_decorate`](../../../crates/temper-frontend/src/macros.rs),
  [`desugar_operation`](../../../crates/temper-frontend/src/macros.rs),
  [`expand_class`](../../../crates/temper-frontend/src/classes.rs),
  [`expand_test`](../../../crates/temper-frontend/src/testing.rs), and the
  object literal, [`object_literal`](../../../crates/temper-frontend/src/classes.rs).
- [`flatten_declarations`](../../../crates/temper-frontend/src/macros.rs)
  and [`destructure`](../../../crates/temper-frontend/src/macros.rs): one
  statement standing for several, spliced into the block as it's read.

### Around the loop

- [`drop_dead_branches`](../../../crates/temper-frontend/src/dead_branches.rs),
  [`run_order`](../../../crates/temper-frontend/src/settle.rs), and
  [`sort_top_levels`](../../../crates/temper-frontend/src/order.rs).
- [`write_settled`](../../../crates/temper-frontend/src/print.rs): the
  settled tree as `run-temper --tree` and the tests print it.

## Tests

| What | Where | Covers |
|---|---|---|
| Scheduler | unit tests in [`engine.rs`](../../../crates/temper-frontend/src/engine.rs) | Phase and position order, waking exactly the waiters, cycles broken at the earliest item, chains, the budget |
| Linear time | `settling_time_grows_linearly` in [`linear_time.rs`](../../../crates/temper-frontend/tests/linear_time.rs) | Settling grows linearly with type cycles, cycles and chains of aliases, top-level names looked up past, and functions; and the engine with many items forced on one fact |
| Settle cases | [`names.cases`](../../../crates/temper-frontend/tests/settle/names.cases) (12), [`macros.cases`](../../../crates/temper-frontend/tests/settle/macros.cases) (23), [`builtins.cases`](../../../crates/temper-frontend/tests/settle/builtins.cases) (11), [`classes.cases`](../../../crates/temper-frontend/tests/settle/classes.cases) (18), [`run.cases`](../../../crates/temper-frontend/tests/settle/run.cases) (63) | The settled tree, diagnostics, and what running it logs, as snapshots |
| Integration | [`settle.rs`](../../../crates/temper-frontend/tests/settle.rs): `imports_across_modules`, `std_imports_and_spread`, `tests_and_asserts`, `regex_literals`, `bracket_recovery_stays_local` | Multi-module libraries, std, tests, and recovery |
| Property fuzzer | `mutated_inputs_settle` in [`settle.rs`](../../../crates/temper-frontend/tests/settle.rs) | Random edits of every settle and grammar case: no panic, the debug read check holds, within the step budget, the same output twice, and running it doesn't panic. `SETTLE_FUZZ_DIR` adds a directory of sources |
| Functional tests | `compat/check_functional.py`, in CI | The 72 functional tests built and run, logs compared |
| Real libraries | the backends' tests and the nightly | Chromarite, Ordable, Hrefine, Kelpto, and Wherewith settled and run |

**What they don't cover:**

- The fuzzer starts from the cases only (unless `SETTLE_FUZZ_DIR` is
  set) at 20 edits each, so it's small, and it checks properties, not
  meaning.
- Nothing pins how forcing orders errors on a long chain, beyond the
  engine's unit tests and whatever cases happen to force.
- Only a few shapes are timed for linear growth, at sizes small enough
  for debug builds; the functions shape's old quadratic cost showed only
  about six times the time for four times the code there, so it guards
  loosely.
- No test runs a library that imports another and checks how often its
  diagnostics are reported.

## Known weaknesses and planned changes

- **One arena per command** ([above](#imported-modules-settled-with-the-importer-once-per-process)): `build`, `test`, and `run`
  settle each module once, but the arena only grows, and the language
  server and the playground still settle dependencies per library.
  Separate compilation (importing an interface, or a cache of
  frontend results shared across processes) is later.
- **Waits aren't explained.** [`Engine::chain`](../../../crates/temper-frontend/src/engine.rs)
  answers "why is this waiting?", but only its unit test calls it: a
  forced item's error and `OutOfSteps` don't name the chain or cycle, as
  the design intends, and `producers` serves only `stuck` and `chain`.
- **Two rounds, not one loop** ([above](#two-rounds-and-passes-between-and-after)):
  the docs should say so plainly until macros can wait on types in round
  1 and compile-time evaluation exists.
- **Decorators matched by name** ([above](#decorators-matched-by-name)):
  resolve them as builtins, and keep a declaration's modifiers in one
  record.
- **Panics on broken invariants:** steps `unwrap` what earlier steps
  promise (a name node's name, a let's first child). The fuzzer has
  found none lately, but one panic ends a language server session, and
  nothing catches it there yet.
