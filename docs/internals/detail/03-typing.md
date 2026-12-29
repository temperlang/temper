# Typing in detail

Typing works out what type every declaration and expression has, what
every call calls, and which programs are wrong. It runs inside the
[settle loop](02-settle-loop.md), as its second round, and in a few
passes over the settled tree after it. This page is the long companion
to [3. Typing](../03-typing.md): the decisions behind it, its main types
and functions, the tests that pin it, and what's weak. The rules
themselves are in [notes/typing.md](../../../notes/typing.md), and the
language's own semantics in the [language reference](../../language/README.md).

## Contents

- [Where it sits](#where-it-sits)
- [Decisions](#decisions)
  - [Types inside the settle loop, and on demand](#types-inside-the-settle-loop-and-on-demand)
  - [One interned type representation](#one-interned-type-representation)
  - [Unknown is never an error](#unknown-is-never-an-error)
  - [Side tables, not fields on nodes](#side-tables-not-fields-on-nodes)
  - [Flow facts without a control-flow graph](#flow-facts-without-a-control-flow-graph)
  - [Generic calls solved per call site](#generic-calls-solved-per-call-site)
  - [Invariant type parameters](#invariant-type-parameters)
  - [Target typing, and the object literal as a macro that waits](#target-typing-and-the-object-literal-as-a-macro-that-waits)
  - [Language changes typing makes](#language-changes-typing-makes)
  - [Checks after inference, deeper errors first, in Kotlin's words](#checks-after-inference-deeper-errors-first-in-kotlins-words)
  - [Resolutions recorded for later stages](#resolutions-recorded-for-later-stages)
  - [Core's members read from core's source](#cores-members-read-from-cores-source)
  - [Typing as methods on the settle loop's state](#typing-as-methods-on-the-settle-loops-state)
- [Object spread and `@data` classes](#object-spread-and-data-classes)
  - [Object spread](#object-spread)
  - [`@data` classes](#data-classes)
- [Assignments and dropped values (RFC 698)](#assignments-and-dropped-values-rfc-698)
  - [An assignment in statement position is `Void`](#an-assignment-in-statement-position-is-void)
  - [A function literal's `Void` result](#a-function-literals-void-result)
  - [The drop form](#the-drop-form)
- [The main types and functions](#the-main-types-and-functions)
- [Tests](#tests)
- [Known weaknesses and planned changes](#known-weaknesses-and-planned-changes)

## Where it sits

```mermaid
flowchart TD
  r1["Round 1 settled: core constructs, names resolved"] --> flow["find_flow_facts: narrowed uses"]
  flow --> queue["queue_typing: parents, one item per inferred let, object literals"]
  queue --> r2["Round 2: infer_decl and decide_object_literal, waiting on Fact::Type and Fact::ObjectLiteral"]
  r2 --> check["check_types: check, check_fields_first, check_members_exist"]
  check --> record["type_all_exprs: every expression's type, every call's resolution"]
  record --> out["Typing, read by the interpreter, to_tmpl, and editor queries"]
```

Everything typing learns goes into one table,
[`Typing`](../../../crates/temper-frontend/src/typing.rs), which ends up
in [`Settled`](../../../crates/temper-frontend/src/settle.rs). Later stages
read it through [`Typing::expr`](../../../crates/temper-frontend/src/typing.rs),
[`Typing::resolved`](../../../crates/temper-frontend/src/typing.rs), and
[`Typing::type_args`](../../../crates/temper-frontend/src/typing.rs), and
never work a type out again.

## Decisions

### Types inside the settle loop, and on demand

**Chosen:** a declaration whose type comes from its initializer, as `let
x = f(1)`, is a work item ([`infer_decl`](../../../crates/temper-frontend/src/typing.rs))
that publishes `Fact::Type` once it knows the type, waiting on the
declarations its initializer reads. Everything else is worked out on
demand: [`expr_type`](../../../crates/temper-frontend/src/typing.rs)
returns `Result<TypeId, Fact>`, memoizes what it finds, and returns the
fact it needs when a declaration's type isn't known yet
([`decl_type`](../../../crates/temper-frontend/src/typing.rs)). Declared
types and functions' signatures need no waiting. A cycle, as `let a =
b; let b = a`, is forced, and its type stays unknown.

**How Kotlin Temper does it:** in its Type stage, `Typer` fills each
node's `typeInferences`, in an order a `TyperPlan` works out for the
module, and solves constraints with a solver over bounds (`type2/TypeSolver.kt`).
Checks come later, in the GenerateCode stage (`TypeChecker.kt`).

**Alternatives:** a separate typing pass in dependency order; whole-module
constraint solving, as Kotlin; or Hindley–Milner-style inference.

**Pros:** the order comes for free from the loop, as for names. Inference
is local and cheap: one declaration, one initializer. Typing can grow a
piece at a time, since what isn't worked out is just unknown.

**Cons:** inference is weaker than a solver's: a type parameter that
arguments bind two ways is their join, or `AnyValue`, an error above a
`@mayDowncastTo(false)` type unless the type wanted binds it, where
Kotlin's solver weighs every constraint; a local's type comes from its
initializer alone, never its later uses. Forced results aren't memoized, since they may lack what
they didn't wait for, so a forced chain is worked out again on each
read. Most typing runs after the loop, not in it
([settle loop, two rounds](02-settle-loop.md#two-rounds-and-passes-between-and-after)).

**Why:** Temper requires signatures at module boundaries, so local
inference covers what the language asks for, and it fits the loop.
This compiler's design.

### One interned type representation

**Chosen:** a type is a [`TypeId`](../../../crates/temper-frontend/src/types.rs)
standing for one [`TypeData`](../../../crates/temper-frontend/src/types.rs),
interned in [`Types`](../../../crates/temper-frontend/src/types.rs), so
equal types have equal ids. The well-known ones are constants (`UNKNOWN`,
`NEVER`, `NULL`, `VOID`, `BOOLEAN`, `INT32`, and the rest). A class's
supertypes, type parameters, and `@fun` signature are a
[`ClassInfo`](../../../crates/temper-frontend/src/types.rs) beside them.

**How Kotlin Temper does it:** two type systems, `type/` and the newer
`type2/`, bridged by `hackMapOldStyleToNew`, and moving to the new one
(Kotlin issues #500 and #652).

**Pros:** comparing types is comparing two numbers; one set of rules
for subtyping, joins, and display; nothing to bridge.

**Cons:** `TypeData` is small on purpose, and some of Kotlin's types
are approximations here: `Never<T>` is a plain bottom type without its
`T` (notes/typing.md, "`Never<T>`"), and there are no intersection or
union types beyond nullability. Interning means a `TypeData` is cloned
to look at in places (`join` clones both sides).

**Why:** simplicity and speed. Listed as a recommended change for
Kotlin too; it lands on the team's current direction.

### Unknown is never an error

**Chosen:** [`UNKNOWN`](../../../crates/temper-frontend/src/types.rs)
stands for anything typing hasn't worked out, and is never a reason for
an error. [`is_subtype`](../../../crates/temper-frontend/src/types.rs)
answers `Option<bool>`: `None` where it can't tell, as for a type that
may have subtypes typing doesn't know. A mismatch is reported only when
both sides are fully known and the answer is `Some(false)`
([`is_mismatch`](../../../crates/temper-frontend/src/typing.rs)). An
error node's type is unknown, so code around an error checks without
follow-on errors.

**Alternatives:** an error type that absorbs everything, as Kotlin's
`InvalidType`; or reporting what can't be typed.

**Pros:** typing could be built a slice at a time, against Kotlin's
tests, without false errors along the way; errors don't cascade.

**Cons:** a gap in typing is silent: code typing doesn't understand is
simply not checked. `run-temper --untyped` and `compat/count_untyped.py`
measure what's left, per file, so it's visible, but nothing fails a
build on it. [notes/design.md](../../../notes/design.md), section 6,
still says an error node takes the expected type or `Never`; the code
gives it unknown.

### Side tables, not fields on nodes

**Chosen:** [`Typing`](../../../crates/temper-frontend/src/typing.rs)
holds everything, keyed by node: declarations' types (`decls`), every
expression's type (`exprs`, a `Vec` indexed by node), narrowed uses
(`non_null`, `is_type`), resolutions, type arguments, trailing blocks
placed, parents, and more.

**How Kotlin Temper does it:** each tree node carries its own
`typeInferences`, cleared and recomputed (`clearTypeInferences`).

**Pros:** the tree stays plain and shared by every stage; a table can be
dropped or rebuilt without touching nodes; nodes that typing never sees
cost nothing in the maps.

**Cons:** about twenty tables, some only for one check, in one struct;
the `exprs` and `parents` vectors are as long as the tree, garbage
included; nodes added after typing starts (an object literal's lowering)
have to be given parents by hand.

### Flow facts without a control-flow graph

**Chosen:** [`find_flow_facts`](../../../crates/temper-frontend/src/flow.rs),
one pass over each file in evaluation order, carries the set of
declarations known not to be null, or to be of a type after an `is`
check, merging where control merges and dropping what a jump leaves.
Only declarations that are never assigned again are narrowed, so a fact,
once true, stays true: loops need no fixed point, and a closure keeps
the facts where it's made. Uses that facts narrow go into `non_null` and
`is_type`, and [`narrowed`](../../../crates/temper-frontend/src/typing.rs)
applies them.

**How Kotlin Temper does it:** narrows only in the branches of an `if`
whose condition is one null or `is` check of a name, negated at most
once.

**Alternatives:** a control-flow graph with a dataflow fixed point; or
the fuller design in [notes/typing.md](../../../notes/typing.md) ("Flow
facts without a CFG"), with value ranges, loops iterated to a fixed
point, and narrowing of `var`s that no closure assigns.

**Pros:** linear time, simple, and it accepts everything Kotlin does and
more: through `&&`, `||`, `!`, `while`, and after an early `return`,
which Kotlin rejects.

**Cons:** narrower than its own design: no `var` narrowing, no ranges,
no definite assignment. Accepting more than Kotlin is a language
change, listed for the team ([below](#language-changes-typing-makes)).

### Generic calls solved per call site

**Chosen:** [`solve_call`](../../../crates/temper-frontend/src/typing/generic_calls.rs)
binds a generic function's, method's, or constructor's type parameters at
each call, from its type arguments if it has them, else by unifying
parameter types with arguments' types
([`unify`](../../../crates/temper-frontend/src/types.rs)), then from the
type the call's place wants. The result is a
[`Solved`](../../../crates/temper-frontend/src/typing/generic_calls.rs),
and the bindings are kept for `to_tmpl` ([`Typing::type_args`](../../../crates/temper-frontend/src/typing.rs)).

**How Kotlin Temper does it:** a bounds-based solver over the whole
module (`type2/TypeSolver.kt`, `InferBounds.kt`).

**Pros:** small and predictable; each call is solved once its arguments'
types are known, so it fits the loop.

**Cons:** a parameter bound several ways is joined (`AnyValue` where
nothing closer fits) and the type wanted binds it only where that join,
of all of them in any order, is none of them and goes above a
`@mayDowncastTo(false)` type, an error otherwise
([`joined_apart`](../../../crates/temper-frontend/src/types.rs)); a function
literal that doesn't declare its result type binds one by its body's
result only once its parameters' types are solved; what Kotlin's solver
infers from later uses isn't.

### Invariant type parameters

**Chosen:** type parameters are invariant: `List<Sub>` is never a
`List<Super>`, as
[`is_subtype`](../../../crates/temper-frontend/src/types.rs) reports.
Kotlin's `@out` and `@in` are gone, core's too; written on a type
parameter, each is an error saying to remove it. `Never<Sub>` is a
`Never<Super>` by `Never`'s own rule: it has no values, and a backend's
fallback type upcasts.

**Status:** decided by the team (2026-10-28), since C++ and Rust can't
express variance well; reported since 2026-11-26, once nothing in core,
std, the tests, or the showcase libraries was found to rely on it.
Kotlin Temper should drop variance too. Code that wants a list of any
subtype takes a `List<T>` for `<T extends Super>`.

### Target typing, and the object literal as a macro that waits

**Chosen:** the type a value's place wants
([`wanted_type`](../../../crates/temper-frontend/src/typing/targets.rs)):
a declared type, a function's result, a known callee's parameter, or a
list's element type, types literals that have none of their own:
`[]`, function literals' parameters and results
([`literal_type`](../../../crates/temper-frontend/src/typing/targets.rs)),
and object literals. An object literal without `class: C` keeps its
named values through round 1 and becomes a round 2 item
([`decide_object_literal`](../../../crates/temper-frontend/src/typing/object_literals.rs))
that waits on the type wanted, decides the class from it, and rewrites
itself into a constructor call, publishing `Fact::ObjectLiteral`. It's
the one macro that waits on types, which is what the loop is for.

**Pros:** object literals replace named arguments
([notes/language.md](../../../notes/language.md), "Object literals, not
named arguments") without guessing classes from property names alone;
`[]` and `{ x => … }` need no annotations where the type is plain.

**Cons:** the type wanted comes from parents, so typing builds a parent
table for the whole tree first; trailing blocks are placed during typing
([`record_trailing_block`](../../../crates/temper-frontend/src/typing/targets.rs)),
so typing changes what a call passes, and later stages must read that
back (`trailing_blocks`).

### Language changes typing makes

Some decisions change which programs compile, so they differ from
Kotlin Temper on purpose, each with tests. Where they stand
([notes/kotlin-differences.md](../../../notes/kotlin-differences.md),
"Changes we recommend to Temper"):

| Change | Status |
|---|---|
| Fields first: no use of `this` in a constructor until every field is set ([`check_fields_first`](../../../crates/temper-frontend/src/typing/fields_first.rs)) | Decided by the Temper team, 2026-11-02 |
| Named `@fun` interfaces are nominal, and a function literal needs a type wanted ([`fun_interfaces`](../../../crates/temper-frontend/src/typing/fun_interfaces.rs)) | This compiler's decision (2026-10-29); proposed to the team |
| Object literals take their class from the type wanted | Proposed |
| Narrowing through `&&`, `\|\|`, `!`, `while`, and after an early exit | Proposed; accepts more than Kotlin |
| Invariance, without `@out` and `@in` | Decided by the Temper team, 2026-10-28; reported since 2026-11-26 |
| Object spread, `{ ...old, x: 2 }`, of a `@data` class ([below](#object-spread)) | Proposed (#694); Kotlin doesn't parse it |
| `@data` classes, a checked promise of plain data ([below](#data-classes)) | Proposed (#694); Kotlin has no `@data` |
| An assignment in statement position is `Void` ([below](#an-assignment-in-statement-position-is-void)) | Proposed (RFC 698's `assignment-statements`); Kotlin uses the assigned value |
| `_ = e` drops a value, and core has no `ignore` ([below](#the-drop-form)) | Proposed (RFC 698's `underscore-drops`); Kotlin fails `_ = e` |

The ones that reject what Kotlin accepts (nominal `@fun` interfaces,
fields first) mean a library can pass one compiler and fail the other
while both are in use.

### Checks after inference, deeper errors first, in Kotlin's words

**Chosen:** once round 2 is done, [`check_types`](../../../crates/temper-frontend/src/typing.rs)
walks each file, checking each node after its children
([`check`](../../../crates/temper-frontend/src/typing.rs)), as Kotlin's
`TypeChecker` does, so deeper errors come first. Messages and positions
match Kotlin's by default ("Cannot assign to String from Int32"), and
fix only clearly bad ones, each listed in
notes/kotlin-differences.md. Topic checks live in their own files:
[`check_overrides`](../../../crates/temper-frontend/src/typing/overrides.rs),
[`check_bubbles`](../../../crates/temper-frontend/src/typing/bubbles.rs),
[`check_rtti`](../../../crates/temper-frontend/src/typing/rtti.rs),
[`check_fun_interface`](../../../crates/temper-frontend/src/typing/fun_interfaces.rs),
and [`check_connected_class`](../../../crates/temper-frontend/src/typing/connected.rs).

**Pros:** users and tests see the same errors from both compilers.

**Cons:** the checks recurse over the tree, so the compiler runs on a
big stack. Some checks scan every diagnostic so far to avoid reporting
twice at one place ([`check_not_void`](../../../crates/temper-frontend/src/typing.rs),
[`check_member_exists`](../../../crates/temper-frontend/src/typing.rs)),
which is quadratic in errors.

**Extensions:** a call `x.name(…)` where an instance extension,
`@extension("name")`, is visible, as a name is looked up (declared
there or in an enclosing scope, or imported; declarations and the
imports of them are recorded as static extensions are), becomes a
plain call `f(x, …)` while it's typed
([`instance_extensions`](../../../crates/temper-frontend/src/typing/instance_extensions.rs)),
unless a member of `x`'s type by that name fits, so later stages see
only function calls, as Kotlin's `SimplifyDotHelper` leaves them.
[`check_member_exists`](../../../crates/temper-frontend/src/typing.rs)
leaves alone only a call typing left as it was after reporting why;
`x.name` read alone is "No member", as in Kotlin. Until 2026-11-09 it
skipped the whole library if any file's text contained `@extension`, a
comment included (the audit's C1). The same function still lists the
builtin types whose members are known in full by name.

### Resolutions recorded for later stages

**Chosen:** after checking, [`type_all_exprs`](../../../crates/temper-frontend/src/typing/exprs.rs)
gives every expression its type and records what each call, operator,
and member read resolves to, as a
[`Resolved`](../../../crates/temper-frontend/src/typing/resolve.rs): a
declaration, a builtin by its key (`Int32.add`, `String.cat`), a null
check, or a call of a function value. `==` with nothing to call but
identity is noted apart ([`Typing::identity_eq`](../../../crates/temper-frontend/src/typing.rs)).

**Pros:** `to_tmpl` and the interpreter never resolve a call again, so
the frontend's rules live in one place; [`coverage`](../../../crates/temper-frontend/src/typing/exprs.rs)
can count what's left untyped or unresolved.

**Cons:** builtin keys are strings, matched against temper-tmpl's table
by name; a typo is found only when a backend can't translate it.

### Core's members read from core's source

**Chosen:** builtin types' members' signatures come from
`lib/core/`, begun as Kotlin's `core.temper`. [`core_class`](../../../crates/temper-frontend/src/typing/core_members.rs)
finds a type's declaration by scanning core's code (its literate files
with the prose blanked, at the same offsets) for its `export class`
line and slicing to the next `}` alone on a line at that line's indent,
parses that alone, and keeps what it read, once per type.

**Alternative:** load core as a library, settled like std, with its
types' members as ordinary declarations.

**Pros:** core stays close to Kotlin's file, easy to diff; no settle of
core per build.

**Cons:** a text search over source is fragile; core's own semantics
aren't checked; and core's types are special cases throughout typing
(`BUILTIN_SUPERTYPES` and other name lists in [`types`](../../../crates/temper-frontend/src/types.rs)).
Loading core as a library is planned.

### Typing as methods on the settle loop's state

**Chosen:** typing's steps are methods on [`Settle`](../../../crates/temper-frontend/src/settle.rs),
split by topic over [`typing/`](../../../crates/temper-frontend/src/typing/)'s
seventeen files, so a step can read the tree, scopes, and its own
tables, and wait on facts, without passing context around.

**Pros:** short signatures; the loop can call typing directly.

**Cons:** no boundary: typing can rewrite the tree (trailing blocks,
object literals, overloads renaming a call's key), and every table is
`pub(crate)`, so what typing reads and writes is hard to see. A typing
context that borrows the tree and scopes and owns its tables would make
it testable on its own.

## Object spread and `@data` classes

### Object spread

`{ ...old, b: e }` (#694;
[`place_spread`](../../../crates/temper-frontend/src/typing/object_literals.rs))
is sugar for the object literal that gives every constructor parameter,
so it goes through the same constructor call. Kotlin doesn't parse it.

- **Syntax:** a property `\... old`, first, after any `class: C`; another
  spread, or one later, is "Only one spread, written first, is supported
  in an object literal for now".
- **When:** in typing's round, even with `class: C`, once `old`'s type
  is known.
- **Which class:** `old`'s, which must be a class, not nullable ("A
  spread needs a value of a class type, not Shape"), and `@data` (below;
  "Spreads need a @data class; Square isn't one"); `class: C` must name
  it ("A spread of Sq builds Sq, so class: may name only Sq, not
  Other"). The type wanted is checked against it as for the written-out
  literal, through the block to its `new`, so a generic class's type
  arguments are solved from it and mismatches report the arguments. Not
  yet where a type parameter binds two ways, `{ ...ints, second: "s" }`,
  which generic calls in general miss (branch `instantiated-argument-checks`).
  A value whose type is unknown has its error reported already, which the
  spread fails with too.
- **What it copies:** each constructor parameter not given, from
  `old`'s property of that name, which `@data` makes public. A null
  there, as for any null passed to a defaulted parameter, takes the
  default, which `@data` allows only where the property can't hold
  null (below), so the copy is the value read.
- **What it becomes:** `do { let spread#1 = old; new C(spread#1.a, e) }`:
  `old` once, first, then the given values in the order written, the
  copies among them in the parameters' order, placed as for any object
  literal (temporaries only where the given values aren't in order).
  Where `old` is a name nothing can reassign (a parameter, `this`, or a
  non-`var` local or top-level name, not narrowed by a check, whose
  narrowed type a temporary keeps), there's no `spread#1`: the copies
  read it directly, `new C(old.a, e)`, which given values can't change,
  so the order holds and output reads as written by hand. One with
  nothing to copy keeps `spread#1`, so `old` is still read where it's
  written, and definite assignment sees that read. The copies passed as they are reach tmpl marked, `copy(spread#1.a)`,
  for targets with their own copy forms
  ([tmpl, spreads](05-tmpl.md#spreads)).

Each copy is read at its parameter's place, as the written-out literal
reads it, so a given value that sets a `var` of `old` is seen by the
copies after it; but one that assigns a `var` holding `old` another
object isn't, as `old` was held in `spread#1` where it's written.

Tests: settle/types.cases, "a spread copies the properties it doesn't
give", "a spread reads each copy at its parameter's place", "a spread
of a checked name keeps a temporary", "a spread that gives every
property still reads old", and "spreads report what they can't copy".

### `@data` classes

`@data` (#694, 2026-11-26;
[`check_data`](../../../crates/temper-frontend/src/classes.rs)) is a
checked promise that a class is plain data, so a spread can copy it by
its constructor's parameters. Kotlin has no `@data`. Its rules, each
broken one an error naming it ("@data class Field may declare only its
constructor's properties and methods, not property twice"), are kept
conservative, as loosening later is compatible and tightening isn't:

- It's a class, not an interface, and not `@connected`; on a `let` or
  function it's "@data applies only to classes", reported once
  expansion settles, for any `@data` not used up by a class.
- Each constructor parameter is a property (no `@noProperty`), public,
  and not a `var` if the class is `@imu`. One without a visibility is
  public (2026-11-26), as interface members need none: `@data` marks it
  `MEMBER_PUBLIC` as the class is lowered, before the visibility check,
  which still needs one on methods. An explicit `public` stays legal.
- **Defaults** (2026-11-26;
  [`check_data_defaults`](../../../crates/temper-frontend/src/typing/object_literals.rs),
  once typed): a `@data` object round-trips, constructed from its own
  properties with the same values, a promise of `@data`'s own that
  spreads rely on. Passing null gives a parameter's default, so a
  property that can hold null may default only to null ("@data class
  C's property x can hold null, so it may default only to null: rebuilding
  a C from its properties would turn its null into the default", at the
  property's name). A `var` can hold null if its type may (nullable,
  `Null`, or a type parameter, which may be bound to a nullable type);
  any other property, only if its default's type may. Other defaults,
  even ones that read earlier parameters or call functions, never run
  for a round trip.
- No other property: no field, getter, or setter, static or not; and no
  constructor of its own, so the implied one only stores its
  parameters.
- Methods, static or not, and supertypes are fine.

It's checked as the class is made, by its members' syntax, except for
defaults, which typing checks; a class that keeps to the other rules is
marked `CLASS_DATA`, and `data` in tmpl (`Facts::DATA`). One that breaks
one of them isn't `@data` to a spread; a bad default is an error, but
the class stays `@data`. `@imu` is read only for this check; this
compiler doesn't otherwise check it yet.

Tests: settle/types.cases, "@data classes keep to their rules", "a
@data property that can hold null may default only to null", and "@data
properties are public by default".

## Assignments and dropped values (RFC 698)

### An assignment in statement position is `Void`

An assignment (plain, compound, `++` or `--`, parenthesized or not) is
a statement, typed `Void`, by syntax alone: where it's a block's
statement, the last included, since `equals-ends-in-semicolon` ends
it in a `;`, a `for` header's last part, or a side of an `orelse`
that a `;` ends
([`is_assignment_statement`](../../../crates/temper-frontend/src/typing.rs);
an operator's lowering, as `x++`'s `{ let t = x; x = t + 1; t }`, is
marked `BLOCK_STEP` and keeps its value). Anywhere else its value is
the one assigned (`assignment-values`: `a = b = 42`, `f((x = 2))`, `ls[i++]`, and a used
`orelse`'s body, `(x = 2) orelse 0`, the last of a block included).
A `when` arm's assignment body is `one-expression-arms`' parse error
and keeps its value, but at an unused tail it reports nothing more
([`check_void_tail`](../../../crates/temper-frontend/src/typing/unused.rs)).

So `let count(): Void { n += 1; }` is fine, where Kotlin reports
"Cannot assign to Void from Int32", and `do { x = 1; }`, an `if` used
as a value whose branches end in assignments, and `let c(): Int { x =
2; }` are "Void expressions cannot be used as values", where Kotlin
uses the assigned value.

Tests: settle/types.cases, "function results", "an assignment in
statement position is a Void statement", and "a declared non-Void
result whose body ends in a dropped value is a Void used as a value".

### A function literal's `Void` result

A function literal without a result type whose place wants a value,
as `apply { x => n = x; }` where `apply` takes a `@fun` interface
returning `Int`, or `gen { b() }`, whose result binds to the type
parameter's bound, is "Void expressions cannot be used as values" at
its body's last statement, as a non-`Void` function's `Void` result is.
A loop that nothing breaks, as `while (true) { … return x; }`, is
`Never`, so it may end such a body; one that ends is `Void` (t2425).

Where `Void` is wanted, as by `forEach`, the body's tail must be `Void`,
which the unused values walk ([`unused`](../../../crates/temper-frontend/src/typing/unused.rs))
checks, with every other tail nothing uses: a loop body's, a
generator's, a module's, and a declared `Void` function's.

Tests: settle/types.cases, "a block lambda's Void body where a value is
wanted", "a loop with no exit never completes…", and "a for header's
parts drop their values, and every loop body needs a Void tail".

### The drop form

`_ = e` evaluates `e` and keeps nothing (`underscore-drops`). It parses as an
assignment, and settling makes it the internal `Ignore` call that
Kotlin's `ignore(e)` is, so trees and backends are unchanged. Kotlin
fails it ("Missing type info for _") and accepts `let _ = 2`. Here
reading `_`, declaring it (`let _`, a parameter `_`), or `_ += 1` is an
error, and core has no `ignore`, so `ignore(e)` is "ignore has not been
declared" unless a module declares its own.

Tests: settle/types.cases, the `_ = …` and `_` cases and "`ignore`
isn't declared"; settle.rs, `core_keeps_the_rules_it_sets`.

## The main types and functions

### Types

- [`TypeId`](../../../crates/temper-frontend/src/types.rs),
  [`TypeData`](../../../crates/temper-frontend/src/types.rs),
  [`Param`](../../../crates/temper-frontend/src/types.rs), and
  [`Types`](../../../crates/temper-frontend/src/types.rs) with
  [`intern`](../../../crates/temper-frontend/src/types.rs).
- [`is_subtype`](../../../crates/temper-frontend/src/types.rs),
  [`join`](../../../crates/temper-frontend/src/types.rs),
  [`unify`](../../../crates/temper-frontend/src/types.rs),
  [`substitute`](../../../crates/temper-frontend/src/types.rs), and
  [`display`](../../../crates/temper-frontend/src/types.rs), which writes
  a type as Kotlin's messages do.

### The table

- [`Typing`](../../../crates/temper-frontend/src/typing.rs), with
  [`Typing::expr`](../../../crates/temper-frontend/src/typing.rs),
  [`Typing::resolved`](../../../crates/temper-frontend/src/typing.rs),
  [`Typing::type_args`](../../../crates/temper-frontend/src/typing.rs),
  and [`Typing::is_unreachable`](../../../crates/temper-frontend/src/typing.rs).
- [`Resolved`](../../../crates/temper-frontend/src/typing/resolve.rs).

### Inference

- [`queue_typing`](../../../crates/temper-frontend/src/typing.rs) starts
  round 2; [`infer_decl`](../../../crates/temper-frontend/src/typing.rs)
  is one item's step.
- [`decl_type`](../../../crates/temper-frontend/src/typing.rs),
  [`expr_type`](../../../crates/temper-frontend/src/typing.rs),
  [`name_type`](../../../crates/temper-frontend/src/typing.rs), and
  [`call_type`](../../../crates/temper-frontend/src/typing.rs): the
  demand-driven core, each returning the fact it needs.
- [`eval_type`](../../../crates/temper-frontend/src/typing.rs): a type
  expression, as written, to a `TypeId`.
- [`solve_call`](../../../crates/temper-frontend/src/typing/generic_calls.rs),
  [`wanted_type`](../../../crates/temper-frontend/src/typing/targets.rs),
  [`resolve_overload`](../../../crates/temper-frontend/src/typing/overloads.rs),
  and [`initializers_type`](../../../crates/temper-frontend/src/typing/initializers.rs).
- [`find_flow_facts`](../../../crates/temper-frontend/src/flow.rs) and
  [`narrowed`](../../../crates/temper-frontend/src/typing.rs).
- Builtins' signatures: [`variants`](../../../crates/temper-frontend/src/typing/signatures.rs)
  for operators, [`core_class`](../../../crates/temper-frontend/src/typing/core_members.rs)
  and [`builtin_members`](../../../crates/temper-frontend/src/typing/core_members.rs)
  for core's types' members.

### Checking and recording

- [`check_types`](../../../crates/temper-frontend/src/typing.rs),
  [`check`](../../../crates/temper-frontend/src/typing.rs),
  [`check_value`](../../../crates/temper-frontend/src/typing.rs),
  [`check_call`](../../../crates/temper-frontend/src/typing.rs), and the
  topic checks above.
- [`type_all_exprs`](../../../crates/temper-frontend/src/typing/exprs.rs)
  and [`coverage`](../../../crates/temper-frontend/src/typing/exprs.rs),
  with [`FileCoverage`](../../../crates/temper-frontend/src/typing/exprs.rs).

## Tests

| What | Where | Covers |
|---|---|---|
| Types | unit tests in [`types.rs`](../../../crates/temper-frontend/src/types.rs) | Subtyping, function types, builtin supertypes against core, generic subtypes, users' generic supertypes |
| Core's members | unit tests in [`core_members.rs`](../../../crates/temper-frontend/src/typing/core_members.rs) | Signatures read from core, generic ones, the list editors complete from |
| Typing cases | [`types.cases`](../../../crates/temper-frontend/tests/settle/types.cases) (33), [`class-types.cases`](../../../crates/temper-frontend/tests/settle/class-types.cases) (17), [`flow.cases`](../../../crates/temper-frontend/tests/settle/flow.cases) (7), [`fields-first.cases`](../../../crates/temper-frontend/tests/settle/fields-first.cases) (11) | Each slice's types and errors as snapshots, many named "as Kotlin Temper reports them"; each language change has a case named in notes/kotlin-differences.md |
| Integration | [`settle.rs`](../../../crates/temper-frontend/tests/settle.rs): `every_expression_is_typed`, `calls_resolve_to_what_they_call`, `fun_values_take_their_interface`, `imported_extensions_called_where_imported` | No expression left untyped or call unresolved in a program using most of what's typed; resolutions by kind; an imported `@extension` called, under its name or an alias, only where it's imported |
| Coverage | `compat/count_untyped.py` over the functional tests, std, and real libraries | What's still unknown, unresolved, or relying on identity, per file |
| Downstream | tmpl goldens in `crates/temper-frontend/tests/to_tmpl/`, the functional tests on every backend under strict checkers (pyright, mypy, `tsc --strict`, clippy) | Types that reach generated code: a wrong type shows up as a type error in a statically typed backend |
| Property fuzzer | `mutated_inputs_settle` | Typing runs in it, so no panics or nondeterminism on edited input |

**What they don't cover:**

- No script compares type errors with Kotlin's automatically, as the
  syntax has. The cases were checked against Kotlin by hand when
  written, so a later change in either compiler goes unnoticed.
- Unknown types pass silently; only the coverage count shows them, and
  nothing fails when it grows.
- Error-heavy input is fuzzed only for panics, not for whether its
  errors make sense.

## Known weaknesses and planned changes

- **`Never` without its `T`:** a backend can't get the fallback type, and
  a `Never<A>` used as an unrelated `B` isn't reported. Planned before
  more of code generation relies on it.
- **Weaker inference than Kotlin's solver** in places: results of
  function literals that don't declare them, generators and `async`
  blocks, and list literals without a common
  type (notes/typing.md, "Every expression typed", "Left").
- **Flow facts are narrower than their design:** no `var` narrowing,
  ranges, or definite assignment yet.
- **Quadratic duplicate checks** that scan all diagnostics per node; a
  set of reported spans would do.
- **Names as strings:** builtin keys in `Resolved`, core's types' names
  in `types.rs`'s tables, and the member check's list of fully known
  types. Constants or an enum would catch typos at compile time.
- **Language changes to settle with the team:** nominal `@fun`
  interfaces, wider narrowing, and invariance, listed as proposals with
  their tests ([above](#language-changes-typing-makes)).
- **design.md is stale** on error nodes' types (it says the expected
  type or `Never`; it's unknown).
