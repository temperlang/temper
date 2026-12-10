# Error causes

A `throw new` in a handler gives the error it makes the handled one as
its cause, so an error of the same type made among the thrown one's
arguments has none (in C#, each error class has an internal
constructor that takes the cause as well, which such a `throw` calls).
One with a constructor of its own, a defaulted parameter, and a
parameter named `cause` takes it the same way. C#'s `errors-interop`
host code reads them too.

    export sealed interface ErrorCausesError extends Error {}

    export class NotFound(public key: String) extends ErrorCausesError {}

    export let lookup(key: String): Int throws NotFound {
      if (key == "a") { return 1; }
      throw new NotFound(key);
    }

    export class Wrapped(public label: String, public first: Wrapped?) extends ErrorCausesError {}

    export let wrapLookup(name: String): Int throws Wrapped {
      lookup(name) orelse throw new Wrapped("outer", new Wrapped("inner", null))
    }

    export class Retry extends ErrorCausesError {
      public reason: String;
      public tries: Int;
      public constructor(cause: String, tries: Int = 1) {
        reason = "retry ${cause}";
        this.tries = tries;
      }
    }

    export let retried(name: String, n: Int): Int throws Retry {
      lookup(name) orelse do {
        if (n > 1) { throw new Retry(name, n); }
        throw new Retry(name);
      }
    }

Fields of errors made together, read where one is caught:

    let firstCause(name: String): String {
      wrapLookup(name).toString() catch (e) {
        let first = e.first;
        let inner = if (first != null && first.cause == null) { "none" } else { "some" };
        "${e.label} ${e.cause?.message ?? "none"}, ${first?.label ?? "-"} ${inner}"
      }
    }

    let retryCause(name: String, n: Int): String {
      retried(name, n).toString() catch (e) {
        "${e.reason} ${e.tries.toString()} ${e.cause?.message ?? "none"}"
      }
    }

    console.log(firstCause("x"));
    console.log("${retryCause("y", 1)}; ${retryCause("z", 3)}");

```log
outer not found (key: x), inner none
retry y 1 not found (key: y); retry z 3 not found (key: z)
```

## Causes

Only an error a handler makes with `throw new` takes the handled one as
its cause. Throwing an error that already exists never changes its
cause: the one being handled, one thrown before, or one made elsewhere,
even thrown from two handlers. An error a called function throws has
its own:

    class First(public n: Int) extends ErrorCausesError {}
    class Second extends ErrorCausesError {}
    let first(n: Int): Int throws First { throw new First(n) }
    let second(): Int throws Second { throw new Second() }
    let again(): Int throws First { first(1) catch (e) { throw e; } }
    let wrapped(): Int throws ErrorCausesError { first(2) catch (e) { throw new Second(); } }
    let called(): Int throws Second { first(3) catch (e) { try second() } }
    let twice(): Int throws ErrorCausesError { wrapped() catch (e) { throw e; } }
    let rewrapped(): Int throws ErrorCausesError { wrapped() catch (e) { throw new First(4); } }
    var kept = new First(0);
    first(5) catch (e) { kept = e; 0 };
    let thrownBefore(): Int throws First { first(6) catch (e) { throw kept; } }
    let fresh = new First(7);
    let madeBefore(n: Int): Int throws First { first(n) catch (e) { throw fresh; } }

    let chain(e: Error): String {
      let c = e.cause;
      if (c == null) { e.message } else { "${e.message} <- ${chain(c)}" }
    }
    let report(name: String, e: Error): Int {
      console.log("${name}: ${chain(e)}");
      0
    }
    again() catch (e) { report("again", e) };
    wrapped() catch (e) { report("wrapped", e) };
    called() catch (e) { report("called", e) };
    twice() catch (e) { report("twice", e) };
    rewrapped() catch (e) { report("rewrapped", e) };
    thrownBefore() catch (e) { report("thrown before", e) };
    madeBefore(8) catch (e) { report("made before", e) };
    madeBefore(9) catch (e) { report("made before", e) };

```log
again: first (n: 1)
wrapped: second <- first (n: 2)
called: second
twice: second <- first (n: 2)
rewrapped: first (n: 4) <- second <- first (n: 2)
thrown before: first (n: 5)
made before: first (n: 7)
made before: first (n: 7)
```

## Whose handler

A cause comes from the handler whose own function the `throw` is in,
a `for … of` body included, which is part of the function around it,
and the innermost where handlers nest. A function literal written in a
handler is a function of its own, so its `throw new` takes no cause. A
`throw new` after a `yield` in a handler still takes it, as after an
`await` (in `error-generators`, which C#'s host code here doesn't run,
as when an `await` resumes is up to the host):

    let looped(ns: List<Int>): Int throws ErrorCausesError {
      first(10) catch (e) {
        for (let n of ns) {
          if (n > 12) { throw new First(n); }
        }
        0
      }
    }
    let nested(): Int throws ErrorCausesError {
      first(11) catch (e) {
        second() catch (f) { throw new First(12); }
      }
    }
    let after(): Int throws ErrorCausesError {
      first(13) catch (e) {
        second() orelse 0;
        throw new Second();
      }
    }
    let calling(f: fn (): Int throws Second): Int throws Second { try f() }
    let literal(): Int throws ErrorCausesError {
      first(14) catch (e) {
        try calling(fn (): Int throws Second { throw new Second() })
      }
    }
    looped([15]) catch (e) { report("looped", e) };
    nested() catch (e) { report("nested", e) };
    after() catch (e) { report("after", e) };
    literal() catch (e) { report("literal", e) };

    let made(make: fn (): SafeGenerator<Int>): SafeGenerator<Int> { make() }
    let g = made { (): GeneratorResult<Int> extends GeneratorFn =>
      do {
        first(17) catch (e) {
          yield 1;
          throw new Second();
        }
      } catch (e) { report("yielded", e) };
    };
    g.nextSafe();
    g.nextSafe();

```log
looped: first (n: 15) <- first (n: 10)
nested: first (n: 12) <- second
after: second <- first (n: 13)
literal: second
yielded: second <- first (n: 17)
```
