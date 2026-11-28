# Host exceptions

What handlers do with a host's own exception, one that isn't a declared
error, written ahead as a specification (`SPECS` in the testkit). Here a
connected function's host code throws one, `host io failed`, caused by
another, `disk full`, where Temper says it throws `Oops`. A handler checks
the types it declares, so neither one of `Oops` nor one of two
libraries' errors catches it: it passes them, as a panic does. A handler
of an erased error parameter, in generic code, catches anything but a
panic, as whatever its callback threw is that call's error: there, on the
backends whose errors are exceptions, it's caught, with its message and
cause. Rust's and C++'s errors are values, so host code's exception is a
panic there, and passes every handler. A panic, division by zero's too,
passes every handler on every backend: each runtime checks for it, rather
than leaving it to a host's exception. Each section is a run of its own,
as each ends at what nothing handles; the interpreter, which has no
host, runs the Temper body, which panics. It assumes, of what's still
open, that a host exception's `message` and `cause` are its host's own
(Lua's string errors have no cause).

    export sealed interface OopsError extends Error {}
    export class Oops extends OopsError {}

    @connected
    export let hostFails(n: Int): Int throws Oops {
      if (n > 0) { panic() }
      throw new Oops()
    }

    export let specific(f: fn (): Int throws Oops): Int {
      f() orelse -1
    }

    let said(e: Error): String {
      "${e.message}, caused by ${e.cause?.message ?? "nothing"}"
    }

    export let attempt<E extends Error>(f: fn (): Int throws E): Int {
      f() catch (e) {
        console.log("caught ${said(e)}");
        -1
      }
    }

    console.log("before");

## Specific handler

A handler of `Oops` doesn't catch it:

    let h = specific(fn (): Int throws Oops { hostFails(1) });
    console.log("after ${h}");

```log
before
```

```stderr interp
Panicked: panic()
```

```stderr ~interp
host io failed
```

## Several libraries' handler

Nor does a handler of two libraries' errors, `count-errors`' and this
one's:

    let { parseCount } = import("count-errors");

    let j = (parseCount("two") + hostFails(1)) catch (e) {
      console.log("caught ${e.message}");
      -1
    };
    console.log("after ${j}");

```log
before
```

```stderr interp
Panicked: panic()
```

```stderr ~interp
host io failed
```

## Error parameter's handler

A handler of an erased error parameter catches it, with its message and
cause; a handler of `Oops` after still doesn't:

    let g = attempt(fn (): Int throws Oops { hostFails(1) });
    console.log("after ${g}");
    let h = hostFails(1) orelse -2;
    console.log("after ${h}");

```log
before
```

```log csharp java js py
caught host io failed, caused by disk full
after -1
```

```log lua
caught host io failed, caused by nothing
after -1
```

```stderr interp
Panicked: panic()
```

```stderr ~interp
host io failed
```

## Division by zero passes every handler

A panic passes even an error parameter's handler, as division by zero's
does:

    let divided(n: Int): Int { 10 / n }
    let d = attempt(fn (): Int { divided(0) });
    console.log("after ${d}");

```log
before
```
