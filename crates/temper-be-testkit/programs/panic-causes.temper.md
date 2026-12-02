# Panic causes

When something goes wrong, the report says what: a panic, which nothing
in Temper handles, ends the run saying what it was, with a stack trace
where the language gives one. Each section here is a run of its own, as
each ends at its panic:

    let positive(n: Int): Int? {
      if (n <= 0) { return null }
      n
    }
    console.log("before");

## Uncaught panic

    let boom(n: Int): Int {
      if (n > 0) { panic() }
      n
    }
    ignore(boom(1));
    console.log("after");

```log
before
```

```stderr interp
Panicked: panic()
```

```stderr cpp
panic
```

```stderr-absent cpp
uncaught
```

```stderr csharp
TemperLang.Core.Panic: panic
Global.Boom(Int32 n)
```

```stderr java
java.lang.AssertionError: panic
Global.boom(
```

```stderr js
Error: panic
at boom (
```

```stderr lua
panic
```

```stderr py
Traceback
BaseException: panic
```

```stderr rust
panicked at
explicit panic
```

## Panic in an async block

A panic in an `async` block ends the run, as anywhere else, after what
the block logged before it:

    let third(ls: List<Int>): Int { ls[2] }
    async { (): GeneratorResult<Empty> extends GeneratorFn =>
      console.log("in async");
      ignore(third([1, 2]));
    }

```log
before
in async
```

```stderr
index 2 out of bounds for length 2
```

## Panic on every branch

A module whose top-level code panics on every branch it can take still
builds, as in Java, whose static initializer must look as though it
could finish:

    let k = positive(1) ?? 0;
    if (k > 0) { panic() } else { positive(-1) ?? panic(); panic() }
    console.log("after");

```log
before
```

```stderr
panic
```
