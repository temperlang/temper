# Unreleased

- [🆕 `temper bundle`](#-temper-bundle)
- [🚨Breaking change: file names every system can hold](#breaking-change-file-names-every-system-can-hold)
- [A library's `version` may be any semantic version](#a-librarys-version-may-be-any-semantic-version)
- [🚨Breaking change: a module's top-level names are declared once](#breaking-change-a-modules-top-level-names-are-declared-once)
- [🚨Breaking change: map walks are a `Map`'s; list walks see changes](#breaking-change-map-walks-are-a-maps-list-walks-see-changes)
- [🚨Breaking change: unused results are errors; `_ = x` drops one](#breaking-change-unused-results-are-errors-_--x-drops-one)
- [🚨Breaking change: an assignment statement has no value](#breaking-change-an-assignment-statement-has-no-value)
- [🚨Breaking change: Rest parameter syntax removed.](#breaking-change-rest-parameter-syntax-removed)
- [Auto operator implementation](#auto-operator-implementation)
- [Rust resumes every block awaiting a promise](#rust-resumes-every-block-awaiting-a-promise)
- [Decorators for immutable types](#decorators-for-immutable-types)
- [🚨Breaking change: type parameter variance removed](#breaking-change-type-parameter-variance-removed)
- [🚨Breaking change: Multiline string syntax (yes, again)](#breaking-change-multiline-string-syntax-yes-again)
- [🆕 Bitwise operators](#-bitwise-operators)
- [🆕 Object spread and `@data`](#-object-spread-and-data)
- [🚨Breaking change: Details of rules for `<` ambiguity have changed](#breaking-change-details-of-rules-for--ambiguity-have-changed)
- [🚨Breaking change: Python parameters keep builtins' names](#breaking-change-python-parameters-keep-builtins-names)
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
- [Lua: `Int64` on LuaJIT and Lua 5.1](#lua-int64-on-luajit-and-lua-51)
- [Lua: faster sorting](#lua-faster-sorting)
- [C++: `Float64.toString` as on the JVM](#c-float64tostring-as-on-the-jvm)
- [C#: a bounded type parameter's `T?` is `T?`](#c-a-bounded-type-parameters-t-is-t)
- [Java: nullness that null checkers read](#java-nullness-that-null-checkers-read)
- [`temper` and its `TEMPER_*` settings](#temper-and-its-temper_-settings)
- [Fixes on Windows](#fixes-on-windows)
- [🚨Breaking change: `;` between statements](#breaking-change--between-statements)
- [🚨Breaking change: `,` between `when` arms](#breaking-change--between-when-arms)
- [🆕 `temper fmt`](#-temper-fmt)
- [🚨Breaking change: `\x` escapes are ASCII](#breaking-change-x-escapes-are-ascii)

## 🆕 `temper bundle`

`temper bundle` builds the work root and makes a bundle of each of its
libraries for publishing.
[Temper RFC 719](https://github.com/temperlang/rfcs/blob/main/rfcs/719-library-bundles/README.md)
describes bundles and publishing, and `temper help bundle`, or
[`bundle`](../tools/cli.md#bundle), its options.

## 🚨Breaking change: file names every system can hold

Every name in a library's files and directories must be one Windows,
macOS, and Linux can all hold, or it's an error, as a parse error is,
whatever the command, `FileNameError` in JSON logs
([file names](../tools/cli.md#file-names)). A library that built before
may not now if it has, say, `aux.temper.md` (a Windows device name),
`foo~1.js` (which looks like a Windows short name), a name with a
zero-width space or not in Unicode NFC, or `Readme.md` beside
`README.md`, which macOS and Windows make one file: a tarball of both
made on Linux would unpack wrong on a Mac. Rename the file, or list it
in a `.temperignore` if the library doesn't need it.

## A library's `version` may be any semantic version

`version` in `config.temper.md` takes any
[semantic version](https://semver.org/), as `1.0.2-wip` or
`1.0.2+build.5`; before, only `1.2.3` and pre-releases `alpha.N`,
`beta.N`, and `rc.N` were allowed. Each backend spells it as its
package tools take it: Python as `1.0.2.dev0`, LuaRocks as
`1.0.2.pre.0.wip`, and Maven as `1.0.2-SNAPSHOT`, which Maven Central
won't publish, for `1.0.2-wip`, without build identifiers
([the rules](../internals/detail/06-backends.md#library-version-rules)).
Some registries can't then take every later version: PyPI, for one,
takes only one pre-release of each release outside `alpha.N`, `beta.N`,
and `rc.N`
([pre-releases on package registries](../backends/README.md#pre-releases)).

## 🚨Breaking change: a module's top-level names are declared once

Declaring a name twice at a module's top level is now an error, "x is
already declared in this module", where before the later declaration
silently won, even for uses that came before it. A module's top-level
declarations are reordered, and merged across all the module's
`.temper` and `.temper.md` files, test files included, so there's no
order a reader could follow to tell which declaration a use means.
Declaring a name that the module also imports is the same error, and so
is setting a config class, such as `export let java`, twice in
`config.temper.md`. A module namespace, as `let rx =
import("std/regex")`, counts as a top-level name too. Two files may
still each import the same export under the same name, as `let { Kind }
= import("../core")`, or the same module as the same namespace, so each
file can say what it needs: both mean the same thing.

Redeclaring a name is still fine in a block or function body, where the
new name is visible after its initializer, so `let n = n.toInt32()`
reads the earlier `n`, and in the REPL, where an input may mask an
earlier input's declaration.

Often a sequence of statements at the top level declares names that
aren't exported and are used only while the module initializes. Those
statements can usually move into a `do { ... }` block, whose locals
can't clash with other top-level names:

```temper
export let letters = do {
  let builder = new ListBuilder<String>();
  builder.add("a");
  builder.add("b");
  builder.toList()
};
```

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

## 🚨Breaking change: unused results are errors; `_ = x` drops one

A value dropped as a statement whose result isn't `Void` is an error,
"The result of f is unused; use it or write `_ = …`", unless the call
never returns, so a `Boolean` or `T?` that says whether something
worked isn't lost. Operators count as calls (`a == b;` is "The result
of `==` is unused"), as do getter reads, and a dropped name, literal,
or field read is "This value is unused". A `;` drops a value, and a
dropped `if`, `when`, or `orelse` drops its branches' last values too,
so `f() orelse log();` for a non-`Void` `f` needs `do { _ = f(); }
orelse log();`. Functions and methods marked `@mayIgnoreResult`, and overrides
of them, may be called for their effect alone; core's
`ListBuilder.removeLast`, `ListBuilder.splice`, and
`MapBuilder.remove`, and std's `Queue.removeFirst`, are
([`@mayIgnoreResult`](../language/builtins.md#mayignoreresult-decorator)),
and so are a short-form `@fun` interface's calls where it's marked; the
mark anywhere else is an error. A last value that nothing uses must be
`Void`: a loop's body's, a generator's or `async` block's, a module's
(but in the REPL, which shows each input's last value as its result),
and a function's whose result type is `Void`, declared or wanted where
a function literal is. `ls.forEach { x => b.removeLast() }` and `while
(c) { b.removeLast() }` are "Cannot assign to Void from Int32: end it
with `;`", marked or not; a `Void` call last needs nothing.

`_ = x;` evaluates `x` and drops its value; core's `ignore` is gone, so
write `_ = f();` for `ignore(f());`. A module may declare its own
`ignore`. `_` is no name otherwise: reading it, declaring it (`let _`,
a parameter `_`), or `_ += 1` is an error, and `x` must be a value, so
`_ = v();` for a `Void` function `v` is an error too.

## 🚨Breaking change: an assignment statement has no value

An assignment that is a statement is `Void`, so a block ending in
`x = 1;` has no value: `let b = do { x = 1; };` is an error. Anywhere
else, a bare `=` used as a value needs parentheses, as `return (x = 1)`
(a chain, `a = b = 0`, needs none): "Use parentheses for an assignment
as a value: `(x = 1)`". As a call's argument, `f(x = 2)`, a condition's
included, the argument is read as its value: Temper has no named
arguments.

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

## 🆕 Object spread and `@data`

An object literal may start with a spread, to copy an object with a few
properties changed:

```temper
@data class Point(x: Int, y: Int, label: String) {}
let p = new Point(1, 2, "a");
let q = { ...p, x: 3 };
console.log("${q.x} ${q.y} ${q.label}"); //!outputs "3 2 a"
// ✅
```

It's the object literal that gives every constructor parameter, those
not written read from the old object, so the constructor runs, and the
copy is shallow: a `ListBuilder` property is shared, not copied. For now,
there's one spread, written first, of a `@data` class's value, building
that same class.

`@data` is new too: a checked promise that a class is plain data. Each
constructor parameter is a public property, and the class has no other
instance properties and no constructor of its own (and no `var`
properties if it's `@imu`); methods and statics are fine. A `@data`
object round-trips, built again from its own properties with the same
values, so a property that can hold null (a nullable `var`, or one
whose default may give null) may default only to `null`. Its
properties are public by default, as interface members are, so they
need no `public`; its methods still need a visibility. Some
backends may copy a `@data` object natively for a spread, as an
optimization. Java and JavaScript host code can copy one too, with
`C.Builder.from(old)` and `old.with(changes)`; these forms are
provisional ([backends](../backends/README.md)).

Any property's value in an object literal may now use `orelse`, as in
`{ ...p, x: f() orelse -1 }`; before, only the first property's could,
and a later one needed parentheses.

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

- `new C(…)`, where `C`'s constructor `throws Bubble`, in a function
  that can't bubble is reported as "Cannot bubble from a function
  without Bubble in its return type", as Temper 0.6.0 reports it,
  instead of stopping translation.
- `x ?? d`, where `x` is a nullable member named bare in its class, is
  a non-null value, as `this.x ?? d` is; it was an error.
- A function literal or function reference where another library's
  `@fun` interface is wanted translates for every backend.
- In a library with errors, a value whose type an error left unknown,
  as a parameter of an undeclared type, fails where it runs when it's
  in a string template or has a method called, instead of keeping the
  module from being translated.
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
  setter's assignment used as a value, as `f((c.p = v))` or a used
  `(c.p = v) orelse …`, the value assigned; both stopped translation.
- Should typing still leave an expression's type unknown in a library
  with no other error, that's an error,
  `Temper couldn't work out the type of …`, naming what it is.

Null where it can't be says so, rather than
`Expected subtype of Int32, but got Int32?`:
`null where an Int32 is wanted`, and for a name whose value is null
there, `n is null here, but an Int32 is wanted`. `c + 1` for
`let c: Int? = 1`, which Temper 0.6.0 folds, translates.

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

## Lua: `Int64` on LuaJIT and Lua 5.1

`Int64` works on LuaJIT and Lua 5.1, as in earlier releases, and more
of it does there: bitwise operators and shifts, `toFloat64()`, and
`toInt32Unsafe()` of a negative value. Integer division by zero fails
there, as on Lua 5.3 and later, instead of giving NaN or an infinity;
`Int32`'s `%` gives `0`, not `-0`; and `String.countBetween` and
`hasAtLeast` count only their range. On every Lua, `Int64.toInt32()`
works, and base 36 writes `x`. Each `Int64` constant is made once, as
its module loads, so a loop's `Int64` literals don't call the runtime
each time round.

## Lua: faster sorting

`ListBuilder.sort` and `sorted` use a merge sort of the runtime's own,
in place of the generated powersort: still stable, 2 to 12 times as
fast on Lua 5.4, and on LuaJIT 1 to 2 times as fast on shuffled input
and up to 5 times on sorted or reversed input. Input already in a few
long runs sorts about as fast as before on LuaJIT, at times a little
slower. A comparison that fails now leaves the list as it was, instead
of partly sorted. The runtime no longer has a `temper-core/powersort`
module.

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
`--timings`, for `build`, `test`, and `run`, prints how long each of
the compiler's phases took, per library
([the command line](../tools/cli.md#timings)).

## Fixes on Windows

- `temper run -b java` and `temper test -b java` give javac its sources
  in an argument file, so a large library, with std and the runtime, no
  longer runs past Windows' command line limit.
- `temper run -b py` and `temper test -b py` run Python in UTF-8 mode
  (`PYTHONUTF8=1`), so what a program logs isn't lost to the system's
  code page.
- `temper build`'s JavaScript source maps name sources on another drive
  than `temper.out` by `file:` URL.

## 🚨Breaking change: `;` between statements

A missing `;` between two statements is now an error, "Expected `;`
between statements", where Temper 0.6.0 accepted `f()` on one line and
`g()` on the next. A line break is still enough after a `}`, as in
`if (c) { … }` then `g()`. In a `.temper.md` file, the prose between
code blocks doesn't end a statement, so the last statement before it
needs its `;` too.

Anything with `=` ends in a written `;`: an assignment (`x = 1`, `i++`,
`_ = f()`) or a declaration with an initializer (`let o = { a: 1 }`, or
a property's), also last in a block or module, and after a `}`:

```diff
-if (c) { x = 1 } else { x = 2 }
+if (c) { x = 1; } else { x = 2; }
```

In the REPL, an input missing one, like any input with a syntax error,
doesn't run.

A `;` with no statement before it, first in a block or module or right
after another `;`, is an error too: "Extra `;`: remove it". `temper fmt`
removes it. A `for` header's `;`s aren't statements' (`for (;;)`), and a
`;` after a block ends that statement (`if (c) { f() };`):

```diff
-f();;
+f();
-do { ; }
+do { }
```

## 🚨Breaking change: `,` between `when` arms

`when` arms are separated by `,`, not `;`, a trailing `,` allowed, and
an arm whose body ends in `}` needs its `,` too. An arm's body is one
expression: write an assignment as `-> do { x = 1; }`, and put a second
`->` in parentheses. An arm's cases are joined by `or` (`1 or 2 -> …`,
`is A or is B -> …`), the loosest operator in them, so `x > 0 or x < -5`
is two comparisons. `or` is now a keyword, an error anywhere else, a
name included: write ``nym`or` `` for one, as in ``x.nym`or`(y)``. `and` and `not` are keywords too, reserved for later: write ``nym`and` `` and ``nym`not` `` for names. Arms outside a `when` body are an error, and so is
`return`, `throw`, or `yield` before a `,`, as in `f(throw e, 2)`.

```diff
 when (n) {
-  0 -> "none";
-  1, 2, 3 -> "few";
-  else -> do { log(n); "many" }
+  0 -> "none",
+  1 or 2 or 3 -> "few",
+  else -> do { log(n); "many" },
 }
```

## 🆕 `temper fmt`

`temper fmt` lays out `.temper` and `.temper.md` files in one standard
style, with no options and no line width: it sets spacing and
indentation and keeps your line breaks, except in lists (`when` arms
among them), which a line break after the open bracket and a trailing
comma lay out, and in blocks over several lines, which get one
statement per line. It never changes what code means. `temper fmt --check` lists the files that need
formatting, for CI, and the language server formats too, on save by
default in VS Code. See [the formatting rules](../tools/fmt.md).

```diff
-let p = {x:1, y :2};
+let p = { x: 1, y: 2 };
```

## 🚨Breaking change: `\x` escapes are ASCII

A string's `\x` escape now takes only ASCII, `\x00` through `\x7F`.
`\x` gives a code point, not a byte, so `"\xC3\xA9"` was the two
characters `Ã©`, not the `é` that its UTF-8 bytes spell. It's an error
now, which suggests `\u{E9}`. For any other code point past `\x7F`,
write `\u{…}`, as `\u{80}`.

Bad escapes are also reported where they are, with what's wrong: an
unknown one, as `\q`; one cut short; or a UTF-16 surrogate, which a
string can't hold, where the error for `\uD83D\uDE00` suggests
`\u{1F600}`. They were errors before, reported only as malformed code.
