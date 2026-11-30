# Host exceptions

What handlers do with a host's own exception, one that isn't a declared
error, on every backend. Here a connected function's host code throws
one, `host io failed`, caused by another, `disk full`, where Temper says
it throws `Oops`. A handler checks the types it declares, so neither one
of `Oops` nor one of two libraries' errors catches it: it passes them,
as a panic does. (A handler of an error parameter, in generic code,
would need a check hosts that erase it can't make: it's a compile error
for now.) A generator's `next()` wraps only what its body declares, in
a `BrokenGenerator`, so a host's exception passes it as it is, and an
`await` of a broken promise throws a `BrokenPromise` of its own, caused
by what broke it. Rust's and C++'s errors are
values, so host code's exception is a panic there, and passes every
handler. A panic, division by zero's too, passes every handler on every
backend: each runtime checks for it, rather than leaving it to a host's
exception. Each section is a run of its own, as each ends at what
nothing handles; the interpreter, which has no host, runs the Temper
bodies, of which `hostFails` panics. A host exception's `message` and
`cause` are its host's own.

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

    @connected
    export let hostBroken(): Promise<Int> {
      let broken = new PromiseBuilder<Int>();
      broken.breakPromise();
      broken.promise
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

## A generator's step

A generator's `next()` wraps what its body declares, an `Oops`, in a
`BrokenGenerator`, its cause, but a host's exception passes as it is:

    let generated(make: fn (): Generator<Int>): Generator<Int> { make() }

    let steps(host: Boolean): Generator<Int> {
      generated { (): GeneratorResult<Int> throws Oops extends GeneratorFn =>
        if (host) { yield hostFails(1); }
        throw new Oops();
      }
    }

    let stepped(g: Generator<Int>): String {
      g.next() catch (e) { return "${e.message}, caused by an Oops: ${e.cause is Oops}"; };
      "no error"
    }

    console.log(stepped(steps(false)));
    console.log(stepped(steps(true)));

```log
before
broken generator, caused by an Oops: true
```

```stderr interp
Panicked: panic()
```

```stderr ~interp
host io failed
```

## An await

Each `await` of a broken promise throws a `BrokenPromise` of its own,
whose cause is what broke the promise: here host code's own exception,
`host promise broken`, where the host has one. Lua's, Rust's, and C++'s
host code breaks it as Temper does, whose own `BrokenPromise` is the
cause there, as it is for a promise Temper breaks, on every backend.
Either way, `catch` handles it; then `hostFails`' exception passes
`specific`'s handler:

    let caused(e: Error): String { e.cause?.message ?? "nothing" }

    async { (): GeneratorResult<Empty> extends GeneratorFn =>
      let p = hostBroken();
      let first = await p catch (e) { console.log("first caused by ${caused(e)}"); -1 };
      let again = await p catch (e) { console.log("again caused by ${caused(e)}"); -2 };
      console.log("after ${first} ${again}");
      let ours = new PromiseBuilder<Int>();
      ours.breakPromise();
      let o = await ours.promise catch (e) { console.log("ours caused by ${caused(e)}"); -3 };
      console.log("after ${o}");
      let m = specific(fn (): Int throws Oops { hostFails(1) });
      console.log("after ${m}");
    }

```log
before
```

```log interp lua rust cpp
first caused by broken promise
again caused by broken promise
```

```log csharp java js py
first caused by host promise broken
again caused by host promise broken
```

```log
after -1 -2
ours caused by broken promise
after -3
```

```stderr interp
Panicked: panic()
```

```stderr ~interp
host io failed
```

## Division by zero passes every handler

A panic passes a handler, as division by zero's does:

    let divided(n: Int): Int throws Oops {
      if (n < 0) { throw new Oops(); }
      10 / n
    }
    let d = divided(0) orelse -1;
    console.log("after ${d}");

```log
before
```
