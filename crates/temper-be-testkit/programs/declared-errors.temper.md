# Errors

Declared errors as RFC 164 has them, on every backend. The log is what
the interpreter gives. It was written ahead of them, assuming:

- Each error type is under one root, a sealed interface of the
  library's own that extends core's `Error`; a library may have several
  roots. Another name for `Error` changes only the roots' lines.
- `try x` is `x`, and each call that propagates an error writes it.
- `throw x`, `f() catch (e) { … }`, `do { … } catch (e) { … }`, and
  `orelse`, with parentheses wherever precedence might matter.
- Nothing reads an error's cause (`host-declared-errors` shows that),
  nor depends on how the compiler holds `T throws E`. Messages are read
  in a section of their own.
- A `for … of` body passes errors through, as one would expect of a
  loop.

## Throwing, and defaults

An error is an object of a declared error type, with fields, under
a root the library declares. `throw` ends the function with it, and
`orelse` gives a default instead:

    sealed interface DeclaredErrorsError extends Error {}
    class NotFound(public key: String) extends DeclaredErrorsError {}

    let lookup(key: String): Int throws NotFound {
      if (key == "a") { return 1; }
      if (key == "b") { return 2; }
      throw new NotFound(key);
    }

    let found = lookup("a") orelse -1;
    let missing = lookup("z") orelse -1;
    console.log("${found} ${missing}");

```log
1 -1
```

## Catching

`catch (e)` binds the error, whose fields are readable (a `catch`
without a binding is a compile error, which points to `orelse`). The
block's value is the expression's when it fails:

    let n = lookup("q") catch (e) {
      console.log("not found: ${e.key}");
      0
    };
    let m = lookup("b") orelse -1;
    console.log("${n} ${m}");

```log
not found: q
0 2
```

## Propagating

`try` passes an error on to the caller, whose error type is the
same, and stops where it fails. A handler's block may `return`:

    let sum(a: String, b: String): Int throws NotFound {
      let x = try lookup(a);
      let y = try lookup(b);
      x + y
    }

    let shown(a: String, b: String): String {
      let total = sum(a, b) catch (e) { return "no ${e.key}"; };
      total.toString()
    }

    console.log("${shown("a", "b")} ${shown("a", "x")} ${shown("y", "z")}");

```log
3 no x no y
```

## Constructors

A constructor that declares `throws` may fail in its body and in its
class's field initializers, which it runs, each marked with `try`:

    class Lookups {
      public first: Int = try lookup("a");
      public second: Int;
      public constructor(key: String): Void throws NotFound {
        second = try lookup(key);
      }
    }

    class Unready {
      public value: Int = try lookup("u");
      public constructor(): Void throws NotFound {}
    }

    let made(key: String): String {
      let l = new Lookups(key) catch (e) { return "no ${e.key}"; };
      "${l.first} ${l.second}"
    }
    let unready = (new Unready() catch (e) { console.log("unready: no ${e.key}"); null })?.value ?? -1;
    console.log("${made("b")}, ${made("x")}, ${unready}");

```log
unready: no u
1 2, no x, -1
```

## Sealed error types

A sealed interface groups error types, and this one is a root of its
own, beside the first. A function that throws it may
throw any of them, or pass them on from a function that throws one, and
`when` tells them apart without `else`, as the function's result or
right in a handler:

    sealed interface SignError extends Error {}
    class EmptyText extends SignError {}
    class BadSign(public text: String) extends SignError {}

    let sign(text: String): Int throws BadSign {
      when (text) {
        "+" -> 1;
        "-" -> -1;
        else -> throw new BadSign(text);
      }
    }

    let parseSign(text: String): Int throws SignError {
      if (text == "") { throw new EmptyText(); }
      try sign(text)
    }

    let describe(e: SignError): String {
      when (e) {
        is EmptyText -> "empty";
        is BadSign -> "bad sign ${e.text}";
      }
    }

    for (let t of ["+", "-", "", "x"]) {
      let s = parseSign(t) catch (e) { console.log(describe(e)); continue; };
      console.log(s.toString());
    }
    let code = parseSign("?") catch (e) { when (e) { is EmptyText -> 0; is BadSign -> 9; } };
    console.log(code.toString());

```log
1
-1
empty
bad sign x
9
```

## Errors are values

A caught error is an ordinary object: kept in a variable or a list,
passed, and thrown again later:

    var kept = new NotFound("none");
    let v = lookup("k") catch (e) { kept = e; -1 };
    let problems = [new NotFound("x"), kept];
    console.log("${v} ${problems.join(",") { p => p.key }}");

    let rethrown(p: NotFound): Int throws NotFound { throw p; }
    let w = rethrown(kept) catch (e) { console.log("again ${e.key}"); 0 };

```log
-1 x,k
again k
```

## Converting

An error of another type passes on only explicitly, by throwing an
error of the function's own type from a handler:

    class ConfigError(public setting: String) extends DeclaredErrorsError {}

    let setting(name: String): Int throws ConfigError {
      lookup(name) catch (e) { throw new ConfigError("${name}: missing ${e.key}"); }
    }

    let port = setting("port") catch (e) { console.log(e.setting); -1 };
    let first = setting("a") orelse -1;
    console.log("${port} ${first}");

```log
port: missing port
-1 1
```

## Handlers as values

In parentheses, a `catch` is a value like any other, as an `orelse`
is: called, a receiver, an argument, an operand, or in a template. A
named function in either branch takes the other's `@fun` interface:

    @fun interface Step(x: Int): Int;
    @fun interface Stepper(f: Step): Int;
    let stepper(key: String): Stepper throws NotFound {
      try lookup(key);
      fn (f: Step): Int { f(10) }
    }
    let once(f: Step): Int { f(1) }
    let twice(x: Int): Int { x * 2 }
    let called = (stepper("z") catch (e) { once }) { x => x + 1 };
    let calledOrElse = (stepper("a") orelse once) { x => x + 1 };
    let empty = (lookup("z").toString() catch (e) { "" }).isEmpty;
    let argued = twice(lookup("z") catch (e) { 4 });
    let summed = (lookup("b") catch (e) { 0 }) + (lookup("z") catch (e) { 5 });
    console.log("${called} ${calledOrElse} ${empty} ${argued} ${summed} <${lookup("z").toString() catch (e) { e.key }}>");

```log
2 11 true 8 7 <z>
```

## Blocks and loops

`do { … } catch (e) { … }` handles what fails in its block, needing no
`try` there; a handler inside it handles its own operand first. In
a loop, a handler's block may `break` or `continue`:

    let pair(a: String, b: String): String {
      do {
        let x = lookup(a);
        let y = lookup(b) orelse 0;
        "${x}+${y}"
      } catch (e) {
        "outer ${e.key}"
      }
    }
    console.log("${pair("a", "z")} ${pair("z", "a")}");

    var total = 0;
    for (let k of ["a", "b", "c", "a"]) {
      total += lookup(k) orelse break;
    }
    console.log(total.toString());

```log
1+0 outer z
3
```

## Core's errors

Core's own errors have a root, `CoreError`, which a function may
declare and a handler catch, as any library's:

    let parsedAt(m: Map<String, String>, key: String): Int throws CoreError {
      let text = try m.get(key);
      try text.toInt32()
    }
    let parsedOr(m: Map<String, String>, key: String): String {
      parsedAt(m, key).toString() catch (e) {
        if (e is MissingKey) { "missing" } else { "bad" }
      }
    }
    let digits = new Map([new Pair("a", "12"), new Pair("b", "x")]);
    console.log("${parsedOr(digits, "a")} ${parsedOr(digits, "b")} ${parsedOr(digits, "c")}");

```log
12 bad missing
```

## Messages

An error's message, unless its type gives its own, is its type's name in
lowercase words, then its public fields, not getters, each as Temper
shows it: a nested error by its run-time type's name, even where a
field's type is a root, and a list as `List`:

    class Retry(public status: Int, public again: Boolean) extends DeclaredErrorsError {}
    class Range(public low: Int, public high: Float64, private secret: String) extends DeclaredErrorsError {
      public note: String? = null;
      public get hasSecret(): Boolean { !secret.isEmpty }
    }
    class Wrapped(
      public inner: NotFound,
      public any: DeclaredErrorsError,
      public maybe: DeclaredErrorsError?,
      public all: List<Int>,
    ) extends DeclaredErrorsError {}

    console.log(new Retry(503, true).message);
    let range = new Range(1, 3.0, "s");
    console.log("${range.message}, secret ${range.hasSecret}");
    let wrapped = new Wrapped(new NotFound("z"), new Retry(1, false), new NotFound("y"), [1]);
    console.log("${wrapped.message}, of ${wrapped.inner.key} ${wrapped.all.length}");

```log
retry (status: 503, again: true)
range (low: 1, high: 3.0, note: null), secret true
wrapped (inner: NotFound, any: Retry, maybe: NotFound, all: List), of z 1
```

A type gives its own message by a getter, or by a public field named
`message`, as every public field is read through its getter. Under a
sealed interface below the root, read as itself, as its root, and as
core's `Error`:

    sealed interface SyntaxProblem extends DeclaredErrorsError {}
    class Unexpected(public offset: Int, public message: String) extends SyntaxProblem {}

    let unexpected = new Unexpected(4, "unexpected `)`");
    let problem: DeclaredErrorsError = unexpected;
    let anyError: Error = unexpected;
    console.log("${unexpected.message} at ${unexpected.offset}; ${problem.message}; ${anyError.message}");

```log
unexpected `)` at 4; unexpected `)`; unexpected `)`
```

A type's own `toString()` is how Temper shows it, by a call or in a
string, and leaves its message as it was, read as itself or as its
root:

    class Labeled(public code: Int) extends DeclaredErrorsError {
      public toString(): String { "labeled ${code}" }
    }

    let labeled = new Labeled(7);
    let labeledError: DeclaredErrorsError = labeled;
    console.log("${labeled.message}; ${labeledError.message}; ${labeled.toString()}; ${labeled}");

```log
labeled (code: 7); labeled (code: 7); labeled 7; labeled 7
```

## Local functions

Local functions that declare errors, as any function may: one that
calls itself, two that call each other, one of those passed on as a
value, and a pair in a method that reads its instance:

    let joined(keys: List<String>): String throws NotFound {
      let add(i: Int): String throws NotFound {
        if (i >= keys.length) { return ""; }
        "${try lookup(keys[i])}${try add(i + 1)}"
      }
      try add(0)
    }
    let parity(n: Int, key: String): String throws NotFound {
      let even(k: Int): Int throws NotFound { if (k == 0) { try lookup(key) } else { try odd(k - 1) } }
      let odd(k: Int): Int throws NotFound { if (k == 0) { -(try lookup(key)) } else { try even(k - 1) } }
      let both = try [n, n + 1].map(even);
      "${both[0]},${both[1]}"
    }
    class Keyed(public key: String) {
      public deep(n: Int): Int throws NotFound {
        let down(k: Int): Int throws NotFound { if (k <= 0) { try lookup(key) } else { try up(k - 1) + 1 } }
        let up(k: Int): Int throws NotFound { try down(k - 1) }
        try down(n)
      }
    }
    let parityOf(key: String): String { parity(3, key) catch (e) { "no ${e.key}" } }
    console.log("${joined(["a", "b", "a"]) orelse "?"} ${joined(["a", "q"]) catch (e) { "no ${e.key}" }}");
    console.log("${parityOf("b")} ${parityOf("p")} ${new Keyed("a").deep(4) orelse -1} ${new Keyed("k").deep(4) orelse -1}");

```log
121 no q
-2,2 no p 3 -1
```

## Members named as hosts' exceptions'

An error's members may take names a backend's exception base class
already has, as C#'s `Data`, `Source`, `StackTrace`, and `HelpLink`, or
Java's `getStackTrace()` and `getCause()`: the backend names them apart.
(`cause` itself is core's `Error`'s, set only where an error is thrown in
a handler.)

    class Detailed(
      public data: Int,
      public source: String,
      public stackTrace: String,
      public helpLink: String,
    ) extends DeclaredErrorsError {
      public getCause(): String { "${source}:${data}" }
    }
    let detailed(): Int throws Detailed { throw new Detailed(4, "src", "trace", "help") }
    let details = detailed() catch (e) { console.log("${e.data} ${e.source} ${e.stackTrace} ${e.helpLink} ${e.getCause()}"); 0 };

```log
4 src trace help src:4
```

## Handlers as statements, and in async blocks

A handler whose value nothing uses drops it, its fallback's too, and
handlers work alike in an `async` block, before and after an `await`,
around one, whose `BrokenPromise` joins what else it handles as
`Error`, and with one in the handler's block:

    let noted(key: String): Int throws NotFound {
      console.log("looking up ${key}");
      try lookup(key)
    }
    noted("z") orelse -2;
    noted("a") catch (e) { console.log("missing ${e.key}"); -1 };
    noted("y") catch (e) { console.log("missing ${e.key}"); -1 };

    let ready = new PromiseBuilder<Int>();
    let later = new PromiseBuilder<Int>();
    async { (): GeneratorResult<Empty> extends GeneratorFn =>
      let before = lookup("x") orelse -2;
      noted("w") orelse -2;
      let r = await ready.promise orelse -3;
      let m = lookup("v") orelse -2;
      let c = lookup("u") catch (e) { console.log("async missing ${e.key}"); -1 };
      noted("t") orelse -2;
      noted("s") catch (e) { console.log("async missing ${e.key}"); -1 };
      console.log("async ${before} ${r} ${m} ${c}");
      let around = do { let a = await ready.promise; lookup("r${a}") } catch (e) {
        when (e) {
          is NotFound -> console.log("around missing ${e.key}");
          else -> console.log("around other");
        }
        -1
      };
      let waited = lookup("q") catch (e) {
        console.log("waiting, missing ${e.key}");
        await later.promise orelse -9
      };
      console.log("async ${around} ${waited}");
    }
    ready.complete(5);
    later.complete(7);

```log
looking up z
looking up a
looking up y
missing y
looking up w
async missing u
looking up t
looking up s
async missing s
async -2 5 -2 -1
around missing r5
waiting, missing q
async -1 7
```
