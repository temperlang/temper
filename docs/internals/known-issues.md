# Known issues

Bugs known in this compiler, each checked on `main` early in January
2027. It isn't a full list. When you fix one, remove it here.

## Language and typing

- **A parameter with a default before a required one** isn't
  reported: `let o(a: Int = 1, b: Int)` compiles, and `o(2, 3)` runs on
  the interpreter, but backends give defaults only to trailing
  parameters.
- **Too few type arguments,** as `Pair<String>`, aren't reported.
- **`@test("name")` on a function** is read as a plain function, so
  its test never runs. Write `test("name") { … }` instead.
- **A class declared in a function that reads the function's locals**
  can't be translated yet ("not yet in tmpl: a class"), and the build
  doesn't count that as an error.

## Core

- **`Int32.toString(radix)` and `Int64.toString(radix)`** fail for a
  radix outside 2 to 36, though their signatures declare no failure.
- **`Float64.toString` differs by backend** in where it switches to
  exponents and how it pads them, and the interpreter keeps only 16
  digits: `(0.1 + 0.2).toString()` is `"0.3000000000000000"`, which
  doesn't read back as the same value.

## Backends

- **JavaScript and Lua:** `orelse` catches `panic()`, which should be
  unrecoverable, since those runtimes' panic is their bubble.
- **JavaScript:** `StringBuilder.appendBetween(s, begin, end)` with
  `begin` after `end` appends the span between them, where it should
  append nothing.
- **Rust:**
  - `appendBetween` with `begin` after `end` panics ("byte range starts
    at 3 but ends at 0").
  - `String.step` by `Int32.min` panics ("attempt to negate with
    overflow").
  - `new ListBuilder<Int>().isEmpty` doesn't compile: the type argument
    is lost (E0283).
  - In generic code, a `T?` whose `T` is bound to a nullable type
    nests. With `firstOrNull<T>(ls): T?` and `firstOr(ls, d) {
    firstOrNull(ls) ?? d }`, `firstOr<String?>([null], "d")` gives
    null, where every other backend gives `"d"`.
