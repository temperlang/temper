# Unreleased

- [🚨Breaking change: map walks are a `Map`'s; list walks see changes](#breaking-change-map-walks-are-a-maps-list-walks-see-changes)
- [🚨Breaking change: Rest parameter syntax removed.](#breaking-change-rest-parameter-syntax-removed)
- [Auto operator implementation](#auto-operator-implementation)
- [Rust resumes every block awaiting a promise](#rust-resumes-every-block-awaiting-a-promise)
- [Decorators for immutable types](#decorators-for-immutable-types)
- [🚨Breaking change: type parameter variance removed](#breaking-change-type-parameter-variance-removed)
- [🚨Breaking change: Multiline string syntax (yes, again)](#breaking-change-multiline-string-syntax-yes-again)
- [🆕 Bitwise operators](#-bitwise-operators)
- [🚨Breaking change: Details of rules for `<` ambiguity have changed](#breaking-change-details-of-rules-for--ambiguity-have-changed)
- [🚨Breaking change: Python parameters keep builtins' names](#breaking-change-python-parameters-keep-builtins-names)
- [🚨Breaking change: JavaScript tests run with Node's own runner](#breaking-change-javascript-tests-run-with-nodes-own-runner)
- [🚨Breaking change: backend settings are typed config values](#breaking-change-backend-settings-are-typed-config-values)
- [🚨Breaking change: `Deque` and `DenseBitVector` are std's `Queue` and `BitVector`](#breaking-change-deque-and-densebitvector-are-stds-queue-and-bitvector)
- [Lists and strings out of bounds panic everywhere](#lists-and-strings-out-of-bounds-panic-everywhere)
- [Explicit `null` for a parameter with a default gives the default](#explicit-null-for-a-parameter-with-a-default-gives-the-default)
- [🚨Breaking change: private constructors, connected types, and member names](#breaking-change-private-constructors-connected-types-and-member-names)
- [`Console`, `getConsole`, and `Equatable` are nameable again](#console-getconsole-and-equatable-are-nameable-again)
- [🚨Breaking change: no `Null` type](#breaking-change-no-null-type)
- [🆕 Module namespaces](#-module-namespaces)
- [🚨Breaking change: `builtins.X` removed](#breaking-change-builtinsx-removed)
- [🚨Breaking change: `Void` is never a value; type arguments fit their bounds](#breaking-change-void-is-never-a-value-type-arguments-fit-their-bounds)
- [Rust crates depend on `temper-std` only when they use it](#rust-crates-depend-on-temper-std-only-when-they-use-it)
- [`++ls[i]` gives the new value](#lsi-gives-the-new-value)
- [Unassigned locals in `for … of` bodies are errors](#unassigned-locals-in-for--of-bodies-are-errors)
- [`@json` adapters](#json-adapters)
- [A class has only one constructor](#a-class-has-only-one-constructor)
- [Extension methods](#extension-methods)
- [Generated packages need the matching runtimes](#generated-packages-need-the-matching-runtimes)
- [Fixes for code Temper 0.6.0 accepted](#fixes-for-code-temper-060-accepted)
- [🚨Breaking change: stricter checks of generic types and arguments](#breaking-change-stricter-checks-of-generic-types-and-arguments)
- [Classes' `==`](#classes-)
- [Lua: `Int64` and std `regex` on LuaJIT and Lua 5.1](#lua-int64-and-std-regex-on-luajit-and-lua-51)
- [C++: `Float64.toString` as on the JVM](#c-float64tostring-as-on-the-jvm)
- [C#: a bounded type parameter's `T?` is `T?`](#c-a-bounded-type-parameters-t-is-t)
- [Java: nullness that null checkers read](#java-nullness-that-null-checkers-read)
- [`temper` and its `TEMPER_*` settings](#temper-and-its-temper_-settings)
- [Fixes on Windows](#fixes-on-windows)
- [🚨Breaking change: `try` and `catch` are reserved](#breaking-change-try-and-catch-are-reserved)
- [🚨Breaking change: division by zero and failed casts panic](#breaking-change-division-by-zero-and-failed-casts-panic)
- [🚨Breaking change: core and std throw declared errors](#breaking-change-core-and-std-throw-declared-errors)
- [🚨Breaking change: std regex `find` gives null; tests may throw any error](#breaking-change-std-regex-find-gives-null-tests-may-throw-any-error)
- [🚨Breaking change: std regex rejects captures hosts disagree on](#breaking-change-std-regex-rejects-captures-hosts-disagree-on)
- [🚨Breaking change: `await` of a broken promise throws `BrokenPromise`](#breaking-change-await-of-a-broken-promise-throws-brokenpromise)
- [Functions generic over their callbacks' errors](#functions-generic-over-their-callbacks-errors)
- [🚨Breaking change: generators throw errors, not bubbles](#breaking-change-generators-throw-errors-not-bubbles)
- [🚨Breaking change: `Bubble` and `bubble()` are gone](#breaking-change-bubble-and-bubble-are-gone)
- [🚨Breaking change: `;` between statements](#breaking-change--between-statements)
- [🆕 `temper fmt`](#-temper-fmt)

## 🚨Breaking change: map walks are a `Map`'s; list walks see changes

`forEach`, `toListWith`, and `toListBuilderWith` are now `Map`'s
alone, not `Mapped`'s, so no map walk sees its map change. Walking a
`MapBuilder`, or a `Mapped` that may be one, is an error ("No member
forEach in MapBuilder<String, Int32>; walk `toList()` or `toMap()`
instead"): walk `builder.toList()`, which needs no hashing and gives
`Pair`s, or `builder.toMap()`.

List walks now behave on every backend as core's own definitions
always said ([#671](https://github.com/temperlang/temper/issues/671)).
Core defines each walk (`map`, `filter`, `join`, `reduce`,
`reduceFrom`, and `reduceFromIndex`) as reading item 0, 1, 2, … while
the index is less than the list's length at that moment, but the
backends' native versions didn't follow it: C#'s and Java's
collections threw their own exceptions, and other backends walked a
copy or stopped at the first length. Now a callback that changes the
`ListBuilder` it walks sees its changes as they happen, an item it
adds walked and one it removes not (so a callback that always adds
walks forever), and nothing throws. Java walks a list host code
passes that isn't `RandomAccess`, as a `LinkedList`, with that list's
own iterator.

A type parameter's value has its bound's members, builtin types' too:
`m.toList()` for `m: M` and `M extends Mapped<String, Int>` now works
on every backend (it couldn't be translated before), and a member the
bound lacks is an error, "No member frob in M", as for a `Mapped`'s or
`Listed`'s own value, so a map walk of such an `M` is the error above.

## 🚨Breaking change: backend settings are typed config values

`config.temper.md` sets each backend's options with one typed value,
in place of flat names such as `javaName` and `pyName`:

```temper
export let java: JavaConfig = { name: "geometry-java" };
export let py: PyConfig = { name: "geometry-py" };
```

The classes are `CSharpConfig`, `JavaConfig`, `JsConfig`, `PyConfig`,
and `RustConfig` (`CppConfig` and `LuaConfig` have no settings yet);
[Backends](../backends/README.md#configuration) lists every setting. A
setting the class doesn't have, or a value of the wrong type, is an
error when you build. **The old flat names are now ordinary values with
no effect**, so a config that still uses them silently gets the default
names: move them into the matching config value.

## 🚨Breaking change: `Deque` and `DenseBitVector` are std's `Queue` and `BitVector`

Core's `Deque` and `DenseBitVector` moved to a new std module,
`std/collections`, as `Queue` (it's first-in, first-out) and
`BitVector`. Code that used them adds one import:

```temper inert
let { Queue, BitVector } = import("std/collections");
```

Without it, `Deque` or `Queue` is an error that names that import. Both
are `@connected` to the same host types as before (`java.util.Deque`
and `java.util.BitSet` in Java, `collections.deque` in Python, and so
on); the runtimes' own types are renamed to match (`temper_core.BitVector`
in Python, `temper_core::Queue` in Rust, `temper.Queue` in Lua). Every
backend now agrees on the edges, as std's Temper body has them: `get` at
a negative index is `false`, `set` at one panics (setting `false` too),
`removeFirst` on an empty queue panics, as reading a list out of bounds
does, with the same message everywhere, and a negative capacity is none,
where each backend differed somewhere before (some threw a host
exception, some bubbled); and JavaScript's `set` far past the end no
longer drops the bit. See [`std/collections`](../std/collections.md).

## Lists and strings out of bounds panic everywhere

Reading or setting a list out of bounds (`ls[i]`, `set`, `add` at an
index), `removeLast` on an empty builder, `reduce` on an empty list, and
reading a string at or past its end panic on every backend, as core's
docs say, with the same message, "index 3 out of bounds for length 3".
Before, most backends raised a host exception or bubbled, which
`orelse` could catch, and JavaScript and Lua let `set` at a negative
index pass silently.

## Explicit `null` for a parameter with a default gives the default

As it always has, passing `null` for a parameter with a default, as
`f(null)` for `let f(x: Int? = 0)`, gives the default, `0`, even where
the parameter's type is nullable. It's now documented, under
[optional parameters](../language/builtins.md#optional-parameters).

## 🚨Breaking change: private constructors, connected types, and member names

- A class's private constructor is its own, as private methods are:
  `new C()` outside `C` is an error ("C is not a concrete type with a
  public constructor"), through an alias or object literal too. Make
  such values in a static method of the class instead.
- `DoneResult`'s constructor is private; `doneResult()` makes one.
- `MapKey` is sealed: only core's `Int32` and `String` are map keys.
- `is` and `as` may target a `@connected` type, core's or yours, only
  from a sealed supertype that tells its subtypes apart, as `r is
  DoneResult<T>` for `r: GeneratorResult<T>`. `x is StringIndex` or `x is
  StringBuilder` for `x: AnyValue` is an error, as in Kotlin Temper; JS
  translated it wrongly.
- `Pair`, `Listed`, `Mapped`, `SafeGenerator`, and `Console` (and std's
  `Queue` and `BitVector`, above) are `@connected`, as the host supplies
  them, so `x is Pair<K, V>` from `AnyValue` is an error too.
- A class or interface may not have a static and an instance member
  of the same name.
- A local alias of a type, as `let D = C;` in a function, is the type:
  checked as it is, and left out of generated code.

## `Console`, `getConsole`, and `Equatable` are nameable again

As in Temper 0.6.0, code may name `Console` (and implement it),
`getConsole(name)`, and `Equatable<T>` (as a type or bound, as `T
extends Equatable<T>`; it's sealed).

## 🚨Breaking change: no `Null` type

Core no longer declares `Null`. `null` has no type of its own: it takes
the nullable type its place wants, so it still works wherever a `T?` is
expected. A declaration whose only value is `null` now needs a type:

```temper inert
let a: String? = null; // not `let a = null;`
```

Code that named `Null` can use the nullable type it meant instead, and
may declare its own `Null`.

Null alone also has no members and is no condition: `null.isEmpty` and
`if (null)` are errors.

## 🆕 Module namespaces

`let NAME = import(PATH);` imports a whole module as a namespace:
`NAME.member` is its export `member`, in code and in types, and
translates just as a destructuring import of it would.

```temper inert
let rx = import("std/regex");
let pattern: rx.Regex = new rx.Regex(rx.oneOrMore(new rx.CodePoints("ab")));
```

In `new ns.C(x)`, the dots belong to the class, as `new (ns.C)(x)`.
Only a namespace may qualify the class there, and `new` without
arguments, as `new C` or `new { k: v }`, is an error.

## 🚨Breaking change: `builtins.X` removed

`builtins` is an ordinary name now, so a library's own `builtins` or
`core` works on every backend. Where a module declares a name core has,
as `class String`, it reaches core's through a namespace:
`let core = import("core");` then `core.String`.

## 🚨Breaking change: `Void` is never a value; type arguments fit their bounds

`Void` is only what a function returns, as `f(): Void`.
A parameter, local, or field of type `Void`, a type argument like
`List<Void>`, `Void?`, and a `Void` result where a value is wanted, as
in `let f(): AnyValue { g() }` for `g(): Void`, are errors.

A type argument must fit its parameter's bound wherever it's written,
annotations included, so `let m: Map<Boolean, Int>` is an error: a map
key must be a `MapKey` of itself. `AnyValue`, `MapKey<String>`, and
`Never<Int>` aren't map keys.

## 🚨Breaking change: Rest parameter syntax removed.

Previously, Temper allowed variadic functions, functions
that can accept more arguments than the number of declared
formals, when the extra arguments could fit into a
homogeneous list that is bound to a "rest" parameter.

```temper inert
export let sum(
  ...nums: Int32  // ERROR: syntax not supported
): Int32 {
  var total = 0;
  for (let num of nums) {
    total += num;
  }
  total
}
```

These were hard to translate. Dynamic languages tend to
handle them fine, but TmpL had two special forms:
an expression for the count of rest arguments, and
an expression for the n-th rest argument.
Most backends didn't bother translating them, so
it was unclear that translation was generally possible.

But internally, the way rest parameters were represented
in function signatures complicated a lot of things.

It was also unclear how to support connected, variadic
functions.

Temper may reintroduce rest parameters in the future,
in a way that only puts a burden on backends that want
to allow rest-calling conventions, and in a way that
does not have extra moving parts for the vast majority
of function signatures that are non-resty.
(Perhaps by establishing the convention that if the last
parameter has a type like `RestList<T>` then extra
parameters can be auto grouped into a list, so rest
parameter calling is a compiler fiction for list passing.)

Some builtins are still variadic: the list constructor
and string concatenation.  But variadicity is not supported
in user code.

## Auto operator implementation

For the upcoming `@operator` feature, there's also a way to implement `==`
automatically:

```temper
@auto("==")
export class Point(
  public x: Int,
  public y: Int,
) {}
```

This automatically creates an `@operator("==")` implementation named `eq` that
checks `==` for all backed properties. This also works automatically for whole
hierachies of sealed types, which also checks the type in those cases.

See documentation for more details.

## Rust resumes every block awaiting a promise

On the Rust backend, a promise used to remember only the last `async` block
that awaited it, so when two blocks awaited the same promise, only one of them
resumed. Now every waiting block resumes, in the order it started waiting.
A `breakPromise` after `complete` no longer replaces the first result.

## Decorators for immutable types

The following decorators are now built into Temper. These tags are commitments
on the part of any type that extends them:

- `@imu` - Any type decorated with `@imu` must be deeply immutable with not even
  any internal state changes allowed. Built-in `@imu` types include *String*,
  *Int32*, and *Boolean*, among others.
- `@partialImu` - Any type decorated with `@partialImu` is also immutable when
  actual type arguments are deeply immutable. Built-in *PartialImu* types
  include *List* and *Map*.

These restrictions also apply to subtypes of types with the above decorations.

Immutable types will allow for safe transfer across threads or for compile-time
evaluation, among other possible applications. Most target languages don't have
a way to explicitly state immutability, but it's possible these tags can affect
translation in some cases.

Decorations `@imu` and `@partialImu` are checked by the Temper compiler. For
example, the following declarations are legal:

```temper inert
// `@imu` tag is valid because all properties are imu.
// And `List<Int>` is imu because *Int* is imu.
@imu class SomeValues(
  public text: String,
  public numbers: List<Int>,
) {}

// `@partialImu` is valid because this type is imu if *T* is imu.
@partialImu class SummarizedItems<T>(
  public items: List<T>,
  public summary: T,
) {}

// `@imu` is valid because *T* is constrained.
@imu interface PropHolder<@imu T> {
  public prop: T;
}

// And `@imu` is still valid here because all tags follow rules.
class SummarizedItemsHolder(
  public prop: SummarizedItems<String>,
) extends PropHolder<SummarizedItems<String>> {}
```

But the following are illegal:

```temper inert
// No commitment tag here, so legal but not imu.
class NoCommitment {}

// Compiler error because *NoCommitment* isn't imu.
@imu class BadImuClass(
  public things: List<NoCommitment>,
) {}

// Compiler error because *reassignable* is `var`.
@partialImu class BadImuClassBecauseVar<T>(
  public var reassignable: List<T>,
) {}
```

This is just a sampling of the rules which enforce `@imu` and `@partialImu`
tagging.

## 🚨Breaking change: type parameter variance removed

Temper 0.6.0 let a type parameter be declared covariant, `<out T>` or
`<@out T>`, or contravariant, `<in T>` or `<@in T>`. Variance is gone:
every type parameter is invariant, core's too, as many target languages
can't express variance well. Remove `@out` and `@in` from your code;
"Stricter checks of generic types and arguments", below, shows how to
migrate code that relied on them.

## 🚨Breaking change: Multiline string syntax (yes, again)

Early on, Temper used Python-esque triple quoted string syntax but
with rules for stripping incidental spaces from the beginning and ends
of lines.

```temper inert
let s = """
  Two spaces stripped per line
  Including here
  Can't have """ here
  """;
```

A subsequent 🚨breaking change introduced multi-quoted string syntax
that uses margin characters and to allow embedding statement fragments
using `{: ... :}`.

With margin characters, there's no need for an end delimiter.

```temper inert
let a = """
  "I am the Count who loves to ${action}!
  "{: for (let number of numbers) { :}
      " ${number}! Ha HA ha.
  "{: } :}
  ;
```

Unfortunately, that scheme was visually noisy: `{: } :}` is 7
characters for a payload of one single-character token.
And the rules around stripping newlines were confusing.

The new, final, multi-quoted string expression syntax now leans more
heavily on margin characters.

There are now three margin characters:

- The double quote (`"`) and tilde (`~`) margin characters precede
  literal character content, escape sequences, and interpolations.
  See below for why there are two.
- The colon margin character precedes lines of statement fragment
  tokens.

```temper
let numbers = ["Zero", "One", "Two", "Three"];
// Starting at zero because the Count is a vampire, not a monster.
let action = "count";

let a = """
  ~I am the Count who loves to ${action}!
  : for (let number of numbers) {
      ~ ${number}! Ha HA ha.
  : }
  ;
```

Spaces (and tabs) are still stripped from the ends of lines, so use
`${}` if you need a line to end with spaces.

But the `~` and `"` margin characters give fine-grained control over
newline stripping via one simple rules: `"` lines have them, `~` lines
don't.

### Migration Guide

To migrate old style complex string expressions to new style, keep in
mind two things.

1. The old style dropped any newline at the end of the last line.
   If you want the last line to drop its newline *now*, use the
   `~` margin character instead of `"`.
2. `{: ... :}` statement fragments need to be on their own lines,
   without the delimiters, and with a `:` margin character instead
   of `"`.
   if you have lines that mix statement fragments and character data,
   separate the parts onto separate lines with the right margin
   character, and use `~` instead of `"` for character data lines
   that were followed by other stuff before a newline.

## 🆕 Bitwise operators

Previously, Temper had `&` and `|` for operating on *Int32* and
*Int64* values but was missing some operators from the usual suite.

Temper now has these operators:

- Prefix `~` performs bitwise complement on an integer.
- Infix `^` performs bitwise exclusive-or on two same-width integers.
- Infix `<<` can take an integer of either width on the left and an
  *Int32* on the right, and shifts left.
- Infix `>>` does a sign-extending right shift, and take the same
  kinds of arguments as the left shift.
- Infix `>>>` does a non sign-extending right shift.

These are documented under the builtin operators reference.

All the shift operators ignore any bit the five (for 32b shifts) or
six (for 64b shifts) least significant bits which emulates common
hardware practice.

None of these operands panic on underflow or overflow.

Negative integers have defined semantics for shifting, as per their
2's complement representation, and shifting a positive value's bit
left into the most significant bit produces a negative integer again
per 2's complement.

## 🚨Breaking change: Details of rules for `<` ambiguity have changed

The previous parsing rules for determining when a `<` token is an
infix comparison operator and when it is part of a `<...>` type
argument group have changed.

Previously, the rule was based on speculatively parsing ahead, a
technique that made it difficult to recreate Temper's exact parsing in
tools like TextMate grammars.

Now, it is based on whether there is a space or comment token preceding.

Previously, some expressions that looked like comparisons, would require
extra parentheses.

    f(a < b, c > d)

Now they don't, but if you need a comparison operator, always put spaces
around it.

See the builtin/< reference article for details.

## 🚨Breaking change: Python parameters keep builtins' names

Generated Python keeps a parameter's name when a Python builtin has it,
where Temper 0.6.0 added a trailing `_`. A constructor's parameters,
which Python code may pass by name, change with it: for

```temper inert
export class Option(public help: String, public max: Int) {}
```

Python callers now write `Option(help="…", max=9)`, not
`Option(help_="…", max_=9)`. Callers using the old names, such as
`help_=`, must drop the `_`. This includes std's: `temper_std.regex`'s
`CodeRange` and `Repeat` take `min=` and `max=`. Keywords still take
the `_` (`from_`), and so do module-level names (`max_`).

Inside a function that names a parameter or local like a builtin it
also uses, generated code reaches the builtin through Python's
`builtins` module (`_builtins.len(items)`); elsewhere builtins stay as
they are.

## 🚨Breaking change: JavaScript tests run with Node's own runner

Generated JavaScript tests run with Node's built-in test runner,
[`node:test`](https://nodejs.org/api/test.html), not Mocha. Each
module's tests file, now `test/<module>.test.js`, imports `it` from
`node:test`, and `package.json` runs
`node --enable-source-maps --test "test/**/*.test.js"`,
with no dev dependencies on `mocha` or `mocha-junit-reporter`, so
`npm test` needs Node 21 or later and no npm packages.
`temper test -b js` runs them the same way and no longer needs Mocha or
`MOCHA`. A test may take as long as it needs, as on the other backends,
where Mocha failed one after 2 seconds. A tests file that fails as it
loads is reported as one error saying why. The tests use only
`node:test`'s `it`, which Bun and Deno also implement, so
`bun test --timeout 0` and `deno test -A --no-check` run them too, in
the package's directory. Node 22 is the oldest Node supported for
tests, and `temper test -b js` needs 22.8 or later on the 22 line, as
it says on an older Node.

## JavaScript stack traces point at Temper source

`temper test -b js`, `temper run -b js`, and the generated
`package.json`'s `npm test` run Node with `--enable-source-maps`, and
tests files now have source maps too, so a stack trace, in a failed
test's JUnit results or an uncaught error from `temper run`, names the
`.temper` or `.temper.md` file and line, such as
`at boom (/work/a.temper.md:4:20)`, not the generated `.js` line. Deno
reads the maps without the flag; Bun accepts the flag but doesn't read
them.

A module-level declaration named `it` takes a trailing `_` in
JavaScript (`it_`), so it doesn't clash with the import; parameters and
locals keep the name. CI that installed Mocha to run generated tests
can drop it.

## Rust crates depend on `temper-std` only when they use it

A generated Rust crate no longer depends on `temper-std` when its
library doesn't use std, where it always did before. A project with a
committed `Cargo.lock` that builds such a crate sees `temper-std` drop
out of it once.

## `++ls[i]` gives the new value

`++ls[i]` and `--ls[i]` on a `ListBuilder` or `MapBuilder` now give the
element's new value, as `++x` does, where they gave `Void` before, so
they can be used as values. `ls[i]++` still gives the old value, and
`ls[i] += 1` still gives `Void`, as `ls[i] = v` does.

## Unassigned locals in `for … of` bodies are errors

A `for … of` loop's body that reads a local of the function around it,
where some path to the loop doesn't assign it, is now "x is not
initialized along branches", as it is anywhere else in the function.
It wasn't reported before, and failed when run.

```temper inert
let firsts(xs: List<Int>): Int {
  let first;
  for (let x of xs) {
    console.log(first.toString()); // ERROR: not initialized
  }
  first = 0;
  first
}
```

## `@json` adapters

`@json` on a class or sealed interface now gives it a static
`jsonAdapter()`, and, unless it writes them itself, `encodeToJson` and
`decodeFromJson`, as the [decorator's docs](../language/builtins.md#json-decorator)
describe, with `@jsonName` and `@jsonExtra`; before, it gave "No member
jsonAdapter". A module with `@json` needn't import `std/json` for them.
Not yet for generic types, nor std's `Date`.

## A class has only one constructor

Several constructors were never portable (the JS output, for
one, was invalid), and now each one after the first is an error. For
other ways to make instances, use a static method, or an object literal
with the one constructor.

```temper inert
class Thing {
  public n: Int;
  public constructor(hi: Int) { n = hi; }
  public constructor(lo: Int) { n = lo + 1; } // ERROR: only one constructor
}
```

## Extension methods

A function marked `@extension("name")` can now be called as a method
wherever it's visible, declared or imported: `"step on no pets".isPalindrome()`
calls `stringIsPalindrome("step on no pets")`, on every backend; before,
such a call couldn't be translated. A method of the same name that
takes the arguments still wins. Two extensions that fit a call equally
well, declared side by side, are now an error, where Temper 0.6.0
picked the first one.

## Generated packages need the matching runtimes

A generated package depends on exactly the compiler's version of its
language's runtime, `temper-core`, and of `std`, as
`0.7.0-alpha.0.123` (`0.7.0.dev123` for Python). Temper 0.6.0's output
named the 0.6.0 runtimes on the package registries; the new
runtimes gained APIs its output uses, and aren't on the registries
yet, so use them from `temper.out/BACKEND/`, where `temper build`
writes them, or from a release's packages
([target languages](../backends/README.md)).

## Fixes for code Temper 0.6.0 accepted

- An `await` in an `async` block or other generator with no `orelse`
  or `catch` is reported where it is (now "This await may fail with
  BrokenPromise …", [below](#breaking-change-await-of-a-broken-promise-throws-brokenpromise)),
  instead of stopping translation.
- `x ?? d`, where `x` is a nullable member named bare in its class, is
  a non-null value, as `this.x ?? d` is; it was an error.
- A function literal or function reference where another library's
  `@fun` interface is wanted translates for every backend.
- In a library with errors, a value whose type an error left unknown,
  as a parameter of an undeclared type, fails where it runs when it's
  in a string template or has a method called, instead of keeping the
  module from being translated (it panics there; see
  [below](#breaking-change-bubble-and-bubble-are-gone)).
- A handler whose value nothing uses, as `f() orelse -1;` or
  `f() catch (e) { log(e); -1 };`, drops its fallback's value, and
  translates for every backend, in an `async` block too; Java and C++
  rejected some, and C++ didn't compile `let m = f() orelse -2` after
  an `await`.
- A trailing block or function literal after type arguments, as
  `each<Int>(1) { y => y + 1 }`, takes its parameters' types from them
  and translates for every backend; it stopped translation.

## Errors where translation stopped without one

Typing fills gaps where translation stopped with no message, so what
Temper 0.6.0 rejects there is an error where it's written again:

- An operator no variant of which takes its operands, as `x * 2` for
  `x: AnyValue`:
  ``Operator `*` cannot be applied to AnyValue and Int32``; so for a
  function, a `String`'s `s++`, or `n + panic()`. `AnyValue` has no
  members: `No member toString in AnyValue`.
- An `if` or `orelse` whose branches have no common type is an
  `AnyValue`, as in Temper 0.6.0, where no type is wanted, so
  `let x = if (c) { 1 } else { "a" }` makes `x` one; where a type is wanted,
  each branch is still checked against it. A missing `else`, as a value,
  is `Void`: `let x = if (c) { 1 };` is
  `Cannot assign to AnyValue? from Void`.
- A type named as a value is a `Type` (`let t = Int`), and `async { … }`
  gives `Void`.
- A class is core's `Console` only if it extends it:
  `let q: Console = new Z()` is `Cannot assign to Console from Z`.
- Unary `+` gives its operand, an `Int64`'s and a `Float64`'s too, and a
  setter's assignment as a block's value, as `do { c.p = v }`, the value
  assigned; both stopped translation.
- Should typing still leave an expression's type unknown in a library
  with no other error, that's an error,
  `Temper couldn't work out the type of …`, naming what it is.

Null where it can't be says so, rather than
`Expected subtype of Int32, but got Int32?`:
`null where an Int32 is wanted`, and for a name whose value is null
there, `n is null here, but an Int32 is wanted`. `c + 1` for
`let c: Int? = 1`, which Temper 0.6.0 folds, is an error, as `c` is an
`Int?` whatever its value: check it for null first, or declare it `Int`.

## 🚨Breaking change: stricter checks of generic types and arguments

Code that relied on these going unchecked is now an error:

- A list literal's elements are checked against the element type its
  place wants, an argument's too, nullable or not: `take(["a", 3])` for
  `take(xs: List<String>?)` reports the `3`.
- Every type parameter is invariant, core's too, as C++ and Rust,
  among others, can't express variance well: a `List<Dog>` isn't a
  `List<Animal>`, as a `Box<Dog>` isn't a `Box<Animal>`, though Temper
  0.6.0 accepts the first. The same goes for `Listed`, `Map`, `Mapped`,
  `Pair`, `Generator`, `SafeGenerator`, `GeneratorResult`, `ValueResult`,
  `DoneResult`, and `Promise`. To migrate, make the function generic,
  `let names<T extends Animal>(xs: List<T>)` in place of `let names(xs:
  List<Animal>)`, or build the list you need in the first place: a list
  literal takes its element type from the type wanted, so `let xs:
  List<Animal> = [new Dog()]` works, as does `f([new Dog()])` for `f(xs:
  Listed<Animal>)`, which Temper 0.6.0 rejected. A `Never<Dog>` is still a
  `Never<Animal>`, as `Never` has no values. The type wanted binds only
  what a call's arguments leave, so `let b: Box<Animal> = new Box(new
  Dog())` is an error, a `Box<Dog>`; write `new Box<Animal>(new Dog())`,
  or keep the `Box<Dog>`. A generic call whose arguments bind a type
  parameter two ways binds it to their common supertype, as before,
  where the parameter's whole type is `T` or `T?`; a binding inside
  another type, as `List<T>`, pins it, whatever the arguments' order,
  so `k(dogs, cat)` for `k<T>(xs: List<T>, x: T)` and `dogs: List<Dog>`
  reports the `cat`, and `k(animals, new Dog())` passes. A list
  literal is typed from the solution, so its elements join rather than
  pin, by design: `k2(new Dog(), [new Cat()])` for `k2<T>(x: T, xs:
  List<T>)` binds `T` to `Animal`.
- A generic call whose arguments bind a type parameter to types whose
  common supertype is none of them and is above one marked
  `@mayDowncastTo(false)` (`String`, `Boolean`, the number types,
  `List`, `ListBuilder`, `Map`, and `MapBuilder`), as `new Two(1, "s")`
  for `class Two<T>(a: T, b: T)`, or `List<Int>` and `List<String>`, is
  an error: "T is bound to both Int32 and String, which can't be told
  apart once joined; give T explicitly". Temper 0.6.0 bound `T` to
  `AnyValue`. It's judged on the common supertype of all of them, in
  any order, so one that's among them is fine, as `AnyValue` for `Int`,
  `String`, and `AnyValue`, or `Listed<Int>` for `List<Int>` and
  `Listed<Int>`, for calls, list literals, and function literals'
  results alike. To migrate, give
  the type arguments, `new Two<AnyValue>(1, "s")`, or declare the type
  wanted, `let t: Two<AnyValue> = new Two(1, "s")`. A value and null
  still bind `T?`. List literals are the same: `[1, "s"]`, with no
  element type wanted, is "listT is bound to both Int32 and String, …";
  declare the type wanted, `let xs: List<AnyValue> = [1, "s"]`.
- Null alone binds no type parameter, so where it's passed for a bare
  `T`, as `id(null)` for `id<T>(x: T): T`, it's checked against `T`'s
  bound, `null where an AnyValue is wanted`, as Temper 0.6.0 reports
  it in other words, and so is `[null]`. To migrate, give the type
  argument, `id<Int?>(null)`.
- A generic call whose type parameter nothing binds and whose bound
  names it, as `none()` for `none<T extends Ord<T>>(): List<T>`, is
  "Could not infer type actuals …", as in Temper 0.6.0, where the
  backends failed instead. To migrate, give the type argument or the
  type wanted.
- `@out` and `@in` are gone: remove them from type parameters.
- A run-time check that would introduce a type argument is an error for
  every generic type, as `x is Generator<Int>` for an `x: AnyValue`,
  where Temper 0.6.0 left alone those marked `@out` or `@in`. So is one
  whose type argument the checked type has, but elsewhere: `i is C<Int>`
  for `i: I<Int>` and `class C<X> extends I<Int>`, which Temper 0.6.0
  allowed, though a `C<String>` passes it. Each of the target's type
  parameters must be one of the checked type's arguments, as for `class
  D<X, Y> extends J<Y, X>`, where `j is D<String, Int>` for `j: J<Int,
  String>` is fine.
- A generic call with too many type arguments, as `id<Int, Int>(n)`
  for `id<T>`, is `id takes 1 type argument, as id<T>`, as is
  a type written with the wrong number where no value gives the rest:
  `Map<Int>` in `f(m: Map<Int>)`, `Promise<Int, String>`, or `Box<Int,
  Int>` for `class Box<T>`. To migrate, give as many as the type
  declares.
- So is a generic type written without any where no value gives them,
  as `x is Box`, `f(xs: List)`, or `class C extends Sup`, adding what
  they'd be where the checked type says, as `Pair takes 2 type
  arguments, as Pair<K, V>; here, Pair<Int32, String>`, which Temper
  0.6.0 failed on in other ways, or a call's type argument that neither
  its arguments nor the type wanted complete, as `new
  ListBuilder<List>()`; `id<List>(xs)` for `xs: List<Int>` is fine. To
  migrate, write the arguments.
- Type arguments bind as written, even where Temper 0.6.0 folded a call
  of constants and ignored them: `pick<Int>(1, "s")` reports the `"s"`,
  and `let s: String = id<Int>("a")` the `"a"`. To migrate, fix the
  type argument.
- A function literal that doesn't declare its result binds a type
  parameter nothing else binds by the result its body gives, so `let a
  = ls.map { x => x.toString() }` is a `List<String>`, and `a[0]` a
  `String`, where Temper 0.6.0 made it a `List<AnyValue>`. As type
  parameters are invariant, `let ys: List<AnyValue> = a` is then an
  error; to migrate, give the type wanted at the call, `let ys:
  List<AnyValue> = ls.map { x => x.toString() }`. Several literals'
  results join as other arguments' types do, so `fnj(fn { 1 }, fn { "s"
  })` for `fnj<T>(a: Supplier<T>, b: Supplier<T>)` is "T is bound to both
  Int32 and String, …".
- Leading type arguments may be given with the rest inferred, as
  before: `pair<Int>(1, "s")`, `new P<Int>(1, "s")` (which Temper 0.6.0
  failed to translate), and `let p: P<Int> = new P(1, "s")`, a `P<Int,
  String>`; so may none, for a variable: `let xs: List = [1]` is a
  `List<Int>`, and `let ys: List? = [1]` a `List<Int>?`. The type arguments written must fit the value: `let p:
  P<Int> = new P("a", "s")` is now an error.
- A generic call's arguments are checked against the type arguments the
  type wanted gives: `let b: Box<List<String>> = new Box(["a", 3])`
  reports the `3`.

A generic method's or function's type parameter keeps its bound in
every backend, as `where TName : Named` in C#, even where no parameter's
type names it. `[]` with no element type wanted is a `List<AnyValue>`,
as in Temper 0.6.0, where the backends failed on it.
- In a `.temper.md` file, fenced code that a list item or block quote
  ends without a closing fence keeps its last line as code; that line
  was silently skipped.

## Classes' `==`

- `assert(a == b)` translates for every backend when a side has no
  `toString()`, as a class's value without one, or a list. If it fails,
  its message is `expected a == b`, without the values, where Temper
  0.6.0 reported "No member toString" at the `assert`.
- In Rust, `other == this` in a class with an `@operator("==")` method
  compiles; it was `other == self`, comparing a value with a reference.
- `==` and `!=` on a generic class's values, as a `Box<Int>`'s, call its
  `@operator("==")` method on every backend, as the interpreter did,
  where the backends compared identities.
- `==`, `!=`, `<`, and the other comparisons, on a class's or
  interface's value that has no method marked `@operator` for them, say
  so: "P does not support infix `==`; give it a method marked
  `@operator("==")`", instead of a mismatch with `Int32`'s signature.

## Lua: `Int64` and std `regex` on LuaJIT and Lua 5.1

`Int64` works on LuaJIT and Lua 5.1, as in earlier releases, and more
of it does there: bitwise operators and shifts, `toFloat64()`, and
`toInt32Unsafe()` of a negative value. Integer division by zero fails
there, as on Lua 5.3 and later, instead of giving NaN or an infinity;
`Int32`'s `%` gives `0`, not `-0`; and `String.countBetween` and
`hasAtLeast` count only their range. On every Lua, `Int64.toInt32()`
works, and base 36 writes `x`. Each `Int64` constant is made once, as
its module loads, so a loop's `Int64` literals don't call the runtime
each time round.

std `regex` runs on LuaJIT and Lua 5.1 too, where it needed Lua 5.3's
`utf8` library.

## C++: `Float64.toString` as on the JVM

C++ writes a `Float64` as the interpreter and Java do: plain from 1e-3 up
to 1e7 (`-1500.0`, not `-1.5e+03`), and otherwise with one digit before
the point and an `e+N` or `e-N` exponent (`1.0e+7`), in the fewest
digits that read back as the same number.

## C#: a bounded type parameter's `T?` is `T?`

Where a type parameter is bounded by a class or interface of your own
(or std's), as in `T extends Shown`, C# now writes its `T?` as C#'s own
`T?`, adding `class` to an interface's constraint (`where T : class,
IShown`), instead of `TemperLang.Core.Optional<T>`. So a generic
function's `Pair<A, B?>` result is the `KeyValuePair<int, Named?>` its
caller names. Other type parameters' `T?` stays `Optional<T>`, since
such a `T` may be a C# value type like `int`. Where that `T?` sits
inside a type argument or function type (`Pair<A, B?>`, `List<T?>`)
and a call gives it another type, the C# backend now says it's not yet
supported, suggesting a bound, where C#'s compiler failed before.

C# also writes every generic method's and function's bounds as `where`
constraints, as `where T : class, IShown`, where it wrote none before,
so exported C# signatures change: host C# code calling them must meet
the constraints, and a host struct implementing a Temper interface no
longer satisfies a `T` bounded by it. A call whose type parameter only
`null` or a left-out argument would give, as `Wrap<Tag>(null)` for
`wrap<T extends Shown>(x: T? = null)`, names its type arguments.

## Java: nullness that null checkers read

Generated Java says where null goes in a way JSpecify's checkers, such
as NullAway, read: a type parameter without bounds takes nullable
types (`<T extends @Nullable Object>`), as the runtime's do, so
`List<@Nullable String>` is a list of maybe-null strings, not an error;
and a field the compiler sets after construction, before it's read, is
`@LateInit` (`temper.core.LateInit`). Temper's own tests check its
Java output with NullAway; `TEMPER_JAVA_NULL_CHECKS=1`, a
[development switch](../contributing/README.md#development-switches),
has `temper test -b java` check a library's too, given NullAway's jars
and javac 21.0.8 or later
([contributing](../contributing/README.md#java-nullness)).

## `temper` and its `TEMPER_*` settings

The command line tool is `temper`, as in earlier releases, and each
release's downloads are `temper-VERSION-TARGET.tar.gz` (`.zip` on
Windows). The environment variables it reads are named `TEMPER_*`:
`TEMPER_TIMEOUT` and `TEMPER_MEMORY_LIMIT` set the limits on what
`temper test` and `temper run` start
([the command line](../tools/cli.md#what-tools-start)). Development
builds before this used other names for both, so scripts written for
them need the new ones.
`TEMPER_CXX_JOBS` sets how many compiles a C++ build runs at once,
one per CPU, four at most, by default.

## Fixes on Windows

- `temper run -b java` and `temper test -b java` give javac its sources
  in an argument file, so a large library, with std and the runtime, no
  longer runs past Windows' command line limit.
- `temper run -b py` and `temper test -b py` run Python in UTF-8 mode
  (`PYTHONUTF8=1`), so what a program logs isn't lost to the system's
  code page.
- `temper build`'s JavaScript source maps name sources on another drive
  than `temper.out` by `file:` URL.

## 🚨Breaking change: `try` and `catch` are reserved

`try` and `catch` are now operators, as `throw` already was, for the
declared errors RFC 164 proposes, and reserved words, so they can't
name a variable, function, type, parameter, or member: that's a syntax
error, whose message suggests nym`try` or nym`catch`, which can. After
a `.`, as in `promise.catch`, they're still members' names. A `try` whose errors an `orelse`
or `catch` around it all handle marks nothing that propagates, so it's
an error, as in `try f() orelse 0` (`try` binds tighter) or `do { try
f() } orelse 0`; write `try (f() orelse g())` to cover the fallback. A
call, `new`, or `await` whose error propagates out of a function, not handled
by an `orelse` or `catch` around it, must be marked `try`, as `let n =
try s.toInt32();`. `try` is a prefix operator, as `await` is: it
covers its operand's chain of members, calls, and indexes, so
`try a() + b()` marks only `a()`; write `try a() + try b()` or `try (a() +
b())`. `try do { … }` covers a whole block, but not the function
literals in it. An assignment's target can't be a `try`, as in `try
m[k] -= 1`: write `m[k] = try m[k] - 1` or `try do { m[k] -= 1; }`.
The syntax parses, is type
checked, and runs on the interpreter (`temper run -b interp`) and on
every backend; `try` and `catch` are reserved, so neither can name
anything. A constructor's `throws` covers its class's field
initializers too, and a class without one of its own can't fail; a
getter, a setter, and `toString()` (one whose parameters are all
optional, which string interpolation calls) can't declare `throws`, as
nothing marks where Temper calls them, so their bodies handle what may
fail there, or they become methods, as `getLevel()`. An
error type is under one of its library's roots, sealed interfaces
that extend core's `Error` (`export sealed interface WherewithError
extends Error {}`), which each backend makes the host's own exception
type; classes extend a root, never `Error` itself. In Python, a
library's error types are exception classes under its roots, as
`WherewithError(Exception)`; host code catches them by those types;
`str(e)` is the message, and the cause is `__cause__`. In Java, they're unchecked exceptions under the
roots, as `WherewithException extends RuntimeException`
(a type named `…Error` is `…Exception`); `getMessage()` is the message,
`getCause()` the cause (an error's own member that would be one of
`Throwable`'s, as `stackTrace`'s `getStackTrace()`, takes a `_`,
`getStackTrace_()`), and functions list what they may throw in a
`throws` clause. In Rust, a function that fails returns `Result<T, F>`;
each error class is a struct implementing `Display` (the message) and
`std::error::Error` (the cause as `source()`), each sealed error
interface, the roots among them, an `enum` of the types under it, which
`?` converts any of them into, and a library's one root its crate's
`Error` too; a panic stays a panic. In C++, a function that fails returns
`temper::core::Expected<T, std::shared_ptr<F>>` (the runtime's C++14
form of `std::expected`, at every standard, which converts implicitly
to C++23's `std::expected` and explicitly from it, or with
`temper::core::to_std` and `from_std`, and, unlike std's, has no
conversion to `bool`, so hosts test it with `has_value()`), and each
error class is a struct below a root, as `WherewithError`, which is the
runtime's `temper::core::Failure`, a `std::exception` whose `what()` is
the message, with `get_cause()`; errors are values, never thrown. In
JS, they're classes under the roots, as `WherewithError extends
Error`, so host code catches them with `instanceof`, by their
own types or as any `Error`; `message` is the message, `name` the
type's name (an error's own member named `name`, `stack`, or `cause`
is `name_`, and so on, in JS), the cause the standard `cause`, and
functions say what they may throw with JSDoc's `@throws`. In C#,
they're exception classes under the roots, as `WherewithException :
Exception` (`…Error` names say `…Exception`, as
in Java), sealed error interfaces abstract classes between and the
rest `sealed`; `Message` is the message (an error's own member named as
another of `Exception`'s, as `Data` or `Source`, is `Data_`, and so
on), `InnerException` the cause,
set where a `throw new` in a handler makes an error (another library's
error, whose constructor that takes it is internal, has it for
Temper's `cause` alone), and doc comments say what a function may
throw with `<exception cref="…">`. In Lua, they're the runtime's types
under the roots, as `temper.error_type("wherewith.WherewithError")`,
raised with `error(x)`, so host code catches them with
`pcall` and tells them apart with `temper.instance_of`; `tostring(e)`
and `message` are the message, `cause` the cause (an error's own member
named `cause` is `cause_` in Lua), and `temper run` reports one nothing
handles with its causes. An error's `message` is its type's own getter's, or else its
type's name and public fields, as `not found (key: y)`, whatever
`toString()` the type has (Temper's `"${e}"`, and the host's `toString()`
in C#, Java, and JS, but a plain method where the host's string form of
an error is its message: Python, Rust, C++, and Lua); an error a
`throw new` makes while handling another has that one as its `cause`,
and throwing an error that already exists never changes its cause; and one nothing
handles ends the run saying its message, where it was thrown, and its
causes. For now, members of an error interface's own, as `public get
code(): Int;` in a root, are "not yet" on C#, JavaScript, and Rust:
declare them on the error classes there.

Core gains an `Error` interface, the root of declared error types. A
library's own type named `Error` still takes its place there. Each
library should declare its own roots and throw its own types for its
own conditions, not core's: core's errors (`CoreError`'s) are for
core's own operations, and how a backend maps core's types to the
host's is that backend's own, which may change.
`throws X` for an `X` that isn't an error type or a type parameter,
which Temper 0.6.0 took as `throws Bubble`, is an error.

## 🚨Breaking change: division by zero and failed casts panic

Integer `/` and `%` by zero, and an `as` cast that fails, now panic, as
reading past a list's end does, instead of bubbling, so no `orelse`
handles them and functions using them needn't say `throws Bubble`.
`Float64` `/` and `%` never fail: a zero divisor gives IEEE 754's
infinities and NaN, as most backends already did. Check first where a
value may be zero or of another type:

```temper inert
let ratio(a: Int, b: Int): Int? { if (b == 0) { null } else { a / b } }
let side(s: Shape): Int? { if (s is Square) { s.side } else { null } }
```

`x as T orelse panic()` can drop its `orelse`. Every runtime checks
for a zero divisor itself, so the panic is Temper's own on every
backend (Java's `Core.div` and `Core.mod`, C#'s `Core.Div` and
`Core.Mod`), never the host's `ArithmeticException` or
`DivideByZeroException`; Rust's is its own panic. `@json` decoding
and std's adapters check a tree's shape with `is`, so decoding JSON of
another shape still fails as before. This was a first step toward
[removing `Bubble`](#breaking-change-bubble-and-bubble-are-gone).

## 🚨Breaking change: core and std throw declared errors

Core's and std's APIs that bubbled now throw declared errors, which
say what went wrong:

- Conversions, `String.toInt32`, `toInt64`, and `toFloat64`,
  `Float64.toInt32` and `toInt64`, and `Int64.toInt32` and `toFloat64`,
  throw core's `ParseError`, whose message says what's wrong without
  the input, as `invalid Int32` or `out of Int32 range`.
- `Map.get` (`m[key]`) and `MapBuilder.remove` throw core's
  `MissingKey`, which has no fields, as core's errors don't. `getOr(key, null)` is nullable (`V?`)
  where the values aren't, and `getOr(key, fallback)` stays a `V`.
- `String.fromCodePoint`, `String.fromCodePoints`, and
  `StringBuilder.appendCodePoint` throw core's `InvalidCodePoint` for
  what isn't a Unicode scalar value. All three classes are under core's
  `CoreError`, and have no fields: their messages say what's wrong
  without repeating the input, which may be large or secret (host code
  reading Python's `key`, `input`, `reason`, or `code_point`, or the
  other backends' spellings, breaks). On Python they're standard errors
  too: `ParseError` and `InvalidCodePoint` are `ValueError`s, and
  `MissingKey` a `KeyError`, so plain `except ValueError` catches a
  failed conversion.
- std `temporal`: `new Date(year, month, day)` throws `InvalidDate`, and
  `Date.fromIsoString` `InvalidIsoDate`, both under `TemporalError`.
  Neither has fields, as core's errors don't, so neither's message
  repeats the input (`invalid date`, `invalid iso date`).
- std `json`: `parseJson` throws `JsonSyntaxError`, and decoding JSON of
  another shape, by an adapter or `@json`'s, `JsonShapeError`, both under
  `JsonError`; `JsonObject.propertyValueOrBubble` is now
  `propertyValueOrThrow`, throwing `JsonShapeError` for a missing
  property; `JsonNumeric.asInt32()` and its siblings throw
  `ParseError`; `JsonTextProducer.toJsonString()` throws
  `JsonSyntaxError` unless one whole value was produced. A syntax
  error's problem no longer quotes the text (`Expected JSON value`,
  not ``Expected JSON value, but got `,2]` ``).

`orelse` handles them as it handled bubbles, so `s.toInt32() orelse 0`
is unchanged. What changes is a function that passes one on:

```temper inert
// Before
let port(s: String): Int throws Bubble { s.toInt32() }
// After: declare what it throws, or handle it
let port(s: String): Int throws ParseError { try s.toInt32() }
let portOrNull(s: String): Int? { s.toInt32() orelse null }
```

`catch (e)` reads the error's `e.message` and `e.cause`. A custom `decodeFromJson` declares `throws JsonError`.
A bad radix to `toInt32` or `toInt64`, outside 2 through 36, throws
`ParseError` on every backend (JavaScript read 0 as 10). Each backend's runtime has these classes (Python
`temper_core.ParseError`, Java `temper.core.ParseError`, and so on);
mapping them to hosts' own exceptions, as Python's `KeyError`, Java's
`NoSuchElementException`, and C#'s `KeyNotFoundException` for
`MissingKey`, may come later.

## 🚨Breaking change: std regex `find` gives null; tests may throw any error

std `regex`'s `find` gives `Match?`, `null` where nothing matches, as
Python's `re.search` and JavaScript's `match` do, instead of bubbling:

```temper inert
// Before
let word = r.find(text).full.value orelse "none";
// After
let word = r.find(text)?.full?.value ?? "none";
let m = r.find(text) ?? panic(); // where a match is certain
```

A test may now throw any error, unhandled: a call that throws a
declared error, as `s.toInt32()` or `new Date(y, m, d)`, needs no
`orelse panic()` in a test, and the error fails the test, saying its
message. A test's function throws what its body does, the join of its
errors. No code may write `throws Error`, core's root, std's and
tests' included. std `testing`'s runner functions (`runTest`,
`runTestCases`, `processTestCases`, `reportTestResults`) and its
aliases (`TestCase`, `TestFun`, and the like) are gone: each target's
own test framework runs tests, and the interpreter runs them itself.

`test.assertPanics { … }`'s block can't throw an error: it handles any
itself, maybe by panicking, as `test.assertPanics { parse("x") orelse
panic(); }`. So anything else that leaves the block is a panic, and a
host's own exception counts as one, on every backend.

## 🚨Breaking change: std regex rejects captures hosts disagree on

A capture inside a repeat holds the last pass's text, on every backend.
Hosts disagree where a pass may skip the capture or match empty text,
so std rejects those patterns: a regex literal like `/(?:(?a=a)|b)+/`
or `/(?a=a?)*/` is a compile-time error, `compiled()` (so a
`RegexNode`'s `found`, `find`, `replace`, and `split`) throws a
`RegexCaptureError`, a `RegexError`, and `new Regex(node)` panics. The rules, with examples,
are in [std/regex](../std/regex.md#captures-inside-repeats).

```temper inert
// Before
let regex = node.compiled();
// After
let regex = try node.compiled(); // or `orelse panic()` where it's known fine
```

## 🚨Breaking change: `await` of a broken promise throws `BrokenPromise`

`await` of a broken promise, broken by `PromiseBuilder.breakPromise()` or
by the host, as std `net`'s requests that get no response, throws core's
new `BrokenPromise`, under `CoreError`, instead of bubbling. It has no
fields; its message is `broken promise`. Each `await` of a broken
promise throws a `BrokenPromise` of its own, with its own stack trace,
whose cause is what broke the promise: the `BrokenPromise` that
`breakPromise()` made, or the host's error, as for a request with no
response. An `async` block can't throw,
so it handles each `await` that may fail, as before:

```temper inert
let body = await response.bodyContent orelse null;
let n = await count catch (e) { console.log(e.message); 0 };
```

A generator may pass it on if it says `throws BrokenPromise`, as its
`next()` then throws a `BrokenGenerator` caused by it (see below). Each backend's runtime throws
its own `BrokenPromise` (Python `temper_core.BrokenPromise`, Java
`temper.core.BrokenPromise`, and so on), and a `catch` around an
`await` works on every backend.

## Functions generic over their callbacks' errors

A function may pass on what its callbacks fail with, by a type parameter
after `throws`, which is bound by `Error` without saying so:

```temper inert
let mapAll<T, R, E>(xs: List<T>, f: fn (T): R throws E): List<R> throws E {
  let out = new ListBuilder<R>();
  for (let x of xs) { out.add(try f(x)); }
  out.toList()
}
let ports = mapAll(texts) { t => try t.toInt32() } orelse [];
let lengths = mapAll(texts) { t => t.countBetween(String.begin, t.end) };
```

Each call solves `E` from its arguments, a function literal's body too,
so `ports` may fail with `ParseError` and `lengths` can't fail; two
callbacks of one `E` give their closest common error type. Errors of
several libraries keep their roots, so `ks.map { k => try find(k) +
try k.toInt32() } orelse []` catches `find`'s library's errors and core's,
and nothing else, never a panic or a host's exception, on every
backend; a function can't throw them on, as it throws one type: "Cannot
throw errors of several libraries, AppError and CoreError, from a
function, which throws one type; handle them with orelse or catch, and
throw one of its own there if need be". Nor can a handler take an error
typed `Error` itself, which it couldn't check. A `@fun
interface` may take an `E` too. Core's `Listed`'s `map`, `filter`,
`reduce`, `reduceFrom`, `reduceFromIndex`, `join`, and `sorted`,
`List.forEach`, `String.forEach`, `ListBuilder.sort`, and `Mapped`'s
`forEach`, `toListWith`, and `toListBuilderWith` are generic so (those
of `Listed` and `Mapped` are extensions, as `listedFilter` and
`mappedForEach`, since an interface's methods may be overridden, so
can't be generic), and so is std's `Regex.replace`, so
a callback may now fail with a declared error there: `keys.filter { k
=> m[k] > 0 }` throws `MissingKey`, and `replace` passes on its
callback's first error, with no result (`RegexNode.replace` takes
only callbacks that can't fail). Python, Java, JS, C#, and Lua translate these: exceptions
are unchecked there, so `E` appears in no host signature (Java's
`mapAll` is `<T, R> List<R> mapAll(List<T> xs, Function<T, R> f)`), a
callback's error passes through unchanged, and a handler in generic
code catches errors, never panics or the host's own errors. Rust and
C++ keep `E` generic: `fn map_all<T, R, E: temper_core::Failure>(…) ->
Result<List<R>, E>` and a template's `core::Expected<…, E>`, with
"can't fail" as `std::convert::Infallible` and `core::Never`, whose
results are their values (`temper_core::into_ok`, `*`). There a value
of a `@fun` interface with an error parameter, core's roles among them,
returns such a result wherever it's kept (a parameter, a local, a
field, a list), so generic code over its error type takes it, a
`List<Step<Never<Error>>>` or a builder it adds to too:
`Arc<dyn Fn(i32) -> Result<i32, Infallible>>`,
`std::function<core::Expected<int32_t, core::Never>(int32_t)>`.
Converting it to an interface without one, or back, wraps it. But an
exported function's, method's, or constructor's own parameter of such
a role that can't fail takes the plain form, so host code passes its
own function without wrapping its results: `f: Mapper<Int, Int>` is
`Arc<dyn Fn(i32) -> i32 + Send + Sync>` and
`std::function<int32_t(int32_t)>`, which the function wraps once on
entry. Optional and nullable parameters, and
what functions return, keep the result form. A method takes it as the
methods it overrides do; a class joining interfaces that take it in
different forms, as `I`'s `apply(f: Mapper<Int, Int>)` and
`J<Mapper<Int, Int>>`'s `apply(f: F)`, implements each in its form,
calling its own method. In C++ those are overloads of one name, so host
code calls the class's with a `std::function`, not a bare lambda. Core's
members there have forms for such callbacks (`try_map`,
`List::tryMap`); a function literal or a function by name written as
the callback, which can't fail, takes the plain form, as before, but
for `Regex.replace`, std's own generic method, which they call as
`into_ok(r.replace::<Infallible>(…))` and `*r->replace<core::Never>(…)`.
Also fixed: a module's
`let` of a `@fun` interface, `let inc: Mapper<Int, Int> = fn …`, and
`let xs = f() orelse []`, which failed on every backend;
`Mapped.toListBuilderWith`, which didn't translate on any backend; and
on C#, `sorted` and `ListBuilder.sort` with a callback that fails,
whose error .NET's sort wrapped in an `InvalidOperationException`; and
a failing call among a failing call's arguments, as `h(g(x))`, which
went unchecked, only `h`'s error being reported where neither may
fail.

## 🚨Breaking change: generators throw errors, not bubbles

A generator body may throw what it declares, any error type, and its
factory then makes a `Generator<Y>`, whose `next()` throws core's new
`BrokenGenerator`, under `CoreError`, instead of bubbling: its `cause` is
the error the body threw, and the generator is done after. A body that
declares nothing makes a `SafeGenerator<Y>`, which can't fail, as
before; its `next()` throws `BrokenGenerator` too, as before it bubbled,
and `nextSafe()` can't fail. Callers handle `next()` with `orelse` or
`catch`, and `when` over `e.cause` tells the body's errors apart. A body
passing on an inner generator's error declares `throws BrokenGenerator`,
as any other error (no code may write `throws Error`):

```temper inert
let g = make { (): GeneratorResult<Int> throws TooBig extends GeneratorFn =>
  yield 1;
  throw new TooBig(2);
};
let r = g.next() catch (e) { when (e.cause) { is TooBig -> …; else -> … } };
let doubled = make { (): GeneratorResult<Int> throws BrokenGenerator extends GeneratorFn =>
  while (true) {
    let r = try g.next();
    if (r is ValueResult<Int>) { yield r.value * 2; } else { break; }
  }
};
```

A body that throws where a `SafeGenerator` is wanted is an error. All
seven backends translate generators that throw: Rust's
`temper_core::Generator<T>`, whose `next()` gives `Result<Option<T>,
BrokenGenerator>`, and C++'s `core::Generator<T>`, whose `next` gives
a `core::Expected<…, std::shared_ptr<core::BrokenGenerator>>`;
elsewhere, the body raises its `BrokenGenerator` from the errors it
declares, and a panic or a host's error passes as it is (Python's
`temper_core.generator_next` and JavaScript's `generatorNext` are
gone: `next()` steps the host's generator). Also fixed: Python's
`yield` of a value with an `orelse` in it.

Every backend now has handlers that span a generator's pauses: an
`orelse` or `catch` whose body or block yields or awaits, nested, in
a loop, or around a `break`, and a `catch` whose body jumps out of
its loop outside generators too, where Rust and C++ said "not yet".
The frontend wraps a body's errors in its `BrokenGenerator` for every
backend, so no runtime wraps anything: Rust's `GeneratorTrait` steps
give `Next<T>` (a `BrokenGenerator` error), its `Step<T>` is gone, and
C++'s `Generator<T>::Result` fails with a `BrokenGenerator`. C#'s
generators are state machines, as Java's are: `Core.AdaptGenerator`
and its predicate are gone (`Core.AdaptGeneratorFn<T>` takes a step).

## 🚨Breaking change: handlers check their types; no error markers

A handler checks the types it declares: one of `Oops` catches `Oops`,
and one of several libraries' errors catches each library's root, so a
host's own exception, which no Temper type declares, passes both, as a
panic does. Before, a handler of several libraries' errors caught any
Temper error by a marker. A generator's `next()` wraps only the errors
its body declares in a `BrokenGenerator`.

A handler of an error parameter in generic code, as `f() catch (e) {
… }` in `attempt<E>(f: fn (): Int throws E)`, is an error for now, on
every backend: "Can't handle generic error type E yet; declare `throws
E` and let it pass". Hosts that erase `E` can't check it, so such a
handler would catch hosts' own exceptions too. A generator body,
`async` blocks' too, that may throw an error parameter is likewise an
error. Generic code passes `E` on (`throws E`), as core's callback
methods do.

Core's `Error` is each host's common error type, with no Temper marker,
which each library's roots extend: Python `Exception` (a root gets a
`__str__` giving its `message`), Java `RuntimeException`, C#
`Exception`, JavaScript `Error`, and in Lua any error value (roots are
`temper.error_type(…)`). Gone: Python's `temper_core.Failure` and
`failure_cause`; Java's `temper.core.Failure`, `Core.failureCause`, and
`Core.throwFailure` (now `Core.throwError`); C#'s `IFailure`,
`Core.FailureCause` (use `InnerException`), and `Core.ThrowFailure` (now
`Core.ThrowError`); JavaScript's `isFailure`, `failureCause`, and
`failureBase` (now `namedErrors`, which gives a root's instances their
`name`); Lua's `temper.Failure`, `temper.is_failure`,
`temper.failure_cause`, and `temper.failure_report` (now
`temper.error_report`).

Panics have no marker either: where the host can't tell them from
errors, as JavaScript's plain `Error` and Lua's string, nothing needs
to, as no handler of declared types catches one, and
`test.assertPanics`' block can't throw an error. That includes a
handler of a generic call whose callbacks fail with several libraries'
errors: it checks each library's root, so it catches no other error
and no panic.

A handler's binding of core's `Error`, as for errors of several
libraries, has only `message` and `cause`: reading another member, as
`e.key`, is "No member key in Error", where it translated on no
backend before; narrow with `when (e) { is NotFound -> e.key; … }`.
Core's own error types' members are checked alike.

Also fixed: a generator literal that can't fail, passed where a
function that makes a `Generator<T>` is wanted, which didn't translate
(it fits, as its `SafeGenerator<T>` does), nor solved a generic
function's `T`; on C#, a handler of several libraries' errors around
an `await` or `yield`, and a `yield` of a value that may fail in one;
and on Java, Rust, and C++, a generator whose steps never loop back is
no longer a loop, which clippy rejected on Rust.

## 🚨Breaking change: `Bubble` and `bubble()` are gone

Temper has one error mechanism now: declared errors. `bubble()`,
`throws Bubble`, and `Bubble` are undeclared names, each reported with
how to migrate. Pick by what the error means:

- A reason matters: declare an error type and throw it.
- There's simply no value: return `null` (`?? return null` passes one
  on).
- It's a bug: `panic()`.

```temper inert
// Before
let parse(s: String): Int throws Bubble {
  s.toInt32() orelse bubble()
}
// After: an error type, null, or a panic
export sealed interface ConfigError extends Error {}
export class BadNumber(public text: String) extends ConfigError {}
let parse(s: String): Int throws ConfigError {
  s.toInt32() orelse throw new BadNumber(s)
}
let parseOrNull(s: String): Int? { s.toInt32() orelse null }
let parseOrPanic(s: String): Int { s.toInt32() orelse panic() }
```

`orelse` and `catch (e)` stay, handling any error. `catch` without a
binding, `f() catch { 0 }`, is gone, an error saying to write `f()
orelse 0`, which is the same. With no bubbles, there
are no rules about mixing them with declared errors, and a call that
may fail where nothing handles it is reported wherever it is: Temper
0.6.0 folded a call of constants first and reported it only if the
folded call failed.

Code with a compile error now **panics** where it runs, in the
interpreter (`Panicked: …`, where it said `Failed: …`) and on every
backend, so no `orelse` catches it; the interpreter's own errors, as a
value of the wrong kind, panic too. Temper still translates past
errors, but C++, C#, Java, and Rust stop at the first one where a type
error alone used to run on; the interpreter, JavaScript, Lua, and
Python run such code as written.

Each backend's runtime has one error mechanism, the errors' own
types, and loses its bubble:

- Python: `temper_core.Bubble` and `bubble()`; handlers are `except`
  of the error classes.
- JavaScript: `Bubble`, `isBubble`, and `bubble`; handlers check with
  `instanceof`.
- Java: `temper.core.Bubble`, `Core.bubble()`, and `Core.throwBubble()`;
  `Bubble.keepStackTraces()` is gone too: every error keeps its stack
  trace, `BrokenPromise` and `BrokenGenerator` included, and core's
  conversions check their input rather than catching Java's
  `NumberFormatException`, so a failed `toInt32()` costs only its own
  `ParseError`.
- C#: `TemperLang.Core.Bubble` and `Core.Bubble()`.
- Lua: handlers use `temper.catch` alone.
- Rust: `temper_core::Error` is now `Arc<dyn Failure>`, any error,
  and `temper_core::Result<T>` its alias, which module init and tests
  fail with; `keep_bubble_traces` is gone.
- C++: `temper::core::TemperPanic` and `bubble<T>()`; handlers branch
  on `Expected` alone, and runtime errors that bubbled now panic. An
  `orelse panic()` reports the error it replaces as its cause.
## 🚨Breaking change: `;` between statements

A missing `;` between two statements is now an error, "Expected `;`
between statements", where Temper 0.6.0 accepted `f()` on one line and
`g()` on the next. A line break is still enough after a `}`, as in
`if (c) { … }` or `let o = { a: 1 }` then `g()`. In a `.temper.md`
file, the prose between code blocks doesn't end a statement, so the
last statement before it needs its `;` too.

## 🆕 `temper fmt`

`temper fmt` lays out `.temper` and `.temper.md` files in one standard
style, with no options and no line width: it sets spacing and
indentation and keeps your line breaks, except in lists, which a line
break after the open bracket and a trailing comma lay out, and in
blocks over several lines, which get one statement per line. It never
changes what code means. `temper fmt --check` lists the files that need
formatting, for CI, and the language server formats too, on save by
default in VS Code. See [the formatting rules](../tools/fmt.md).

```diff
-let p = {x:1, y :2};
+let p = { x: 1, y: 2 };
```
