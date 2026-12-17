# Language builtins

The builtin values, functions, and keywords of the language itself: values
like `true` and `null`, control flow like `if` and `orelse`, declarations
like `let` and `class`, and tests. Most have no Temper body; their
declarations here document them.

Ignore any value.

    @connected
    export let ignore(value: AnyValue): Void {}

The rest are builtins that the compiler provides: values, functions,
and macros. Each is `@connected` without a body: the compiler supplies
it, so in core the declaration declares nothing, and core's own code
still names the builtin. Each is here for its docs. Words the parser
treats specially are quoted, as ``nym`true` ``. Operators and jumps
(`return`, `break`, `continue`, `throw`) aren't declared here: operators wait on
the operator design, and jumps are syntax, neither values nor macros.

## Values

`true` is the true value of type [snippet/type/Boolean].

    @connected
    export let nym`true`;

`false` is the false value of type [snippet/type/Boolean].

    @connected
    export let nym`false`;

`null` is the singleton value that any nullable type admits: a type
followed by `?`, as *String?*. It may stand for an absent value, as an
unspecified, optional input. It has no type of its own, but takes the
nullable type its place wants, so a declaration it initializes needs a
type: `let name: String? = null;`.

    @connected
    export let nym`null`;

`void` does nothing, as a branch or fallback with nothing to do, as in
`x orelse void`. It has type [snippet/type/Void], which is never a
value's, so `void` can't be stored or passed.

    @connected
    export let nym`void`;

`NaN` is the [snippet/type/Float64] value for "Not a Number".

    @connected
    export let NaN;

`Infinity` is the [snippet/type/Float64] value for infinity.

    @connected
    export let Infinity;

## Types

### Void

*Void* is the return type for functions that are called for their
effect, not to produce a value. It has no values: it's disjoint from
[snippet/type/AnyValue], and no variable, parameter, or type argument
may be *Void*.

    export class Void {
      private constructor();
    }

### Type

Type values represent a Temper type, allowing them to be inputs to macros.

    export class Type {
      private constructor();
    }

## Functions

`panic` immediately panics, which is unrecoverable inside Temper.
It might be recoverable in backend code.

    @connected
    export let panic;

`char` is a string tag that requires a single code-point string and returns that
code point as an [snippet/type/Int32]: `char'a' == 97`.

    @connected
    export let char;

`raw` is a tag for raw strings, as `raw"a\b"`, whose escape sequences aren't expanded.

    @connected
    export let raw;

`rgx` constructs a compiled regex from a regex literal, as `rgx"a+"` or `/a+/`.

    @connected
    export let rgx;

`doPure { x }` is the same as `x` except that the result is available
to macro code early. `x` must be pure code: no side effects.

    @connected
    export let doPure;

`async { … }` takes a safe generator block and runs it out of band,
later, from the run queue.

    @connected
    export let async;

## Macros

`let` defines names for variables and functions.

    @connected
    export let let;

`fn` defines function values, `fn (x: Int): Int { x }`. Function types are named:
[snippet/type/Mapper] and core's other `@fun` interfaces, or a library's own.

    @connected
    export let fn;

`if (condition) { … } else { … }` branches on a [snippet/type/Boolean]:
it runs its first block when *condition* is true, and otherwise its
`else` block, if any.

    @connected
    export let if;

`while (condition) { body }` runs *body* for as long as *condition*
is true, checking it before each run.

    @connected
    export let while;

`for (initializer; condition; increment) { body }` is a simple loop,
and `for (let one of many) { body }` runs *body* for each element of
*many*.

    @connected
    export let for;

`do { body } while (condition)` runs *body* once before checking
*condition* the first time. Without a condition, `do { … }` runs its
block once, as an expression.

    @connected
    export let do;

`orelse` handles errors: in `a orelse b`, if *a* throws an error, *b* runs
and its result is used instead. It handles no panic.

    @connected
    export let nym`orelse`;

`when (x) { 0 -> a; is T -> b; else -> c }` checks what *x* matches,
values or types, and is the result of the first match's branch.

    @connected
    export let when;

`class` defines a concrete `class` type. Classes may extend `interface` types
but may not themselves be extended.

    @connected
    export let nym`class`;

`interface` defines an abstract `interface` type, which may declare abstract
properties and methods, but no constructors or backed properties.

    @connected
    export let interface;

`import` imports names that another module exports, as `let { a, b } = import("./path")`.

    @connected
    export let import;

`test` defines a test case, as `test("name") { … }`. A module that defines tests
is a test module rather than a production module.

    @connected
    export let test;

`assert` fails a test with the message unless *condition* is true, as `assert(condition) { "why" }` in a test.

    @connected
    export let assert;

`catch` handles an error: `x catch (e) { … }` binds what *x* throws to
*e*, typed as what *x* may throw, and is the block's result instead;
`do { … } catch (e) { … }` handles a block's errors. A `throw x`, a jump
as `return` is, fails with *x*, an [snippet/type/Error] of a type that
the function declares it [*throws*][snippet/builtin/throws], which the
closest enclosing `orelse` or `catch` handles.

    @connected
    export let nym`catch`;

`try x` is *x*: it marks a call that may throw, for readers.

    @connected
    export let nym`try`;

`await p`, in an `async` block, pauses until the [snippet/type/Promise]
*p* is complete, then is its value, or throws a
[snippet/type/BrokenPromise] if it was broken.

    @connected
    export let nym`await`;

`yield` is called from the body of a generator function to pause the body and
cause [snippet/type/Generator/method/next] to return: `yield x` with
the value *x*, or a bare `yield` with the [snippet/type/Empty] value.

    @connected
    export let nym`yield`;
