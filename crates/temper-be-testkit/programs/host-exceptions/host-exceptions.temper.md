# Host exceptions

What only a run shows of a host's own exception, one that isn't a
declared error: here a connected function's host code throws one,
`host io failed`, caused by another, `disk full`, where Temper says it
throws `Oops`. A handler of `Oops` checks its type, so it doesn't catch
it, and the report of what nothing handles says both messages, where
the host keeps causes. Rust's and C++'s errors are values, so host
code's exception is a panic there. And an `await` of a broken promise
throws a `BrokenPromise` of its own, caused by what broke it. Each
section is a run of its own, as each ends at what nothing handles; the
interpreter, which has no host, runs the Temper bodies, of which
`hostFails` panics. `host-error-tests` shows the rest as tests: a
host's exception passing other handlers, a generic call's, and a
generator's `next()`; `host-errors` shows panics passing them.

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

    let h = specific(fn (): Int throws Oops { try hostFails(1) });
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

```stderr csharp java js py
disk full
```

## An await

Each `await` of a broken promise throws a `BrokenPromise` of its own,
whose cause is what broke the promise: here host code's own exception,
`host promise broken`, where the host has one. Lua's, Rust's, and C++'s
host code breaks it as Temper does, whose own `BrokenPromise` is the
cause there, as it is for a promise Temper breaks, on every backend.
Either way, `catch` handles it; then `hostFails`' exception passes a
handler of `Oops`:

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
      let m = hostFails(1) orelse -4;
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
