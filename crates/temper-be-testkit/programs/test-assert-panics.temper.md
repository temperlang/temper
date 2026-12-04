# Test assert panics

`test.assertPanics { … }` runs its block and passes if the block panics,
as reading past a list's end does; if the block returns, the test fails,
saying "expected a panic", or the message given before the block. The
block can't throw an error, so it handles any itself, and anything that
leaves it is a panic, or a host's own exception, which counts as one
(`host-error-tests`). Like a soft `assert`, a failing `assertPanics`
lets the test go on. Only a panic in the block is caught: one after it
fails its test, alone, as ever, and a `test.fail` in the block still
ends the test. What the block changed before it panicked stays changed.

    sealed interface AtError extends Error {}
    class Unlucky() extends AtError {}

    let at(ls: List<Int>, i: Int): Int { ls[i] }

    let lucky(ls: List<Int>, i: Int): Int throws Unlucky {
      if (i == 99) { throw new Unlucky() }
      at(ls, i)
    }

    test("passes before") {
      assert(at([1, 2], 1) == 2);
    }

    test("passes when the block panics") { test =>
      test.assertPanics { at([1, 2], 5); };
      test.assertPanics { panic(); };
    }

Integer division by zero panics, as does a cast that fails, on every
backend, by the runtime's own check, never a host's exception for it
(Java's `ArithmeticException`, C#'s `DivideByZeroException`), so it's a
panic wherever host exceptions aren't (Rust's is its own panic):

    interface Shape {}
    class Square extends Shape {}
    class Circle extends Shape {}
    let divide(a: Int, b: Int): Int { a / b }
    let remainder(a: Int64, b: Int64): Int64 { a % b }
    let squared(s: Shape): Square { s as Square }

    test("passes when division by zero or a cast panics") { test =>
      test.assertPanics { divide(1, 0); };
      test.assertPanics { remainder(1i64, 0i64); };
      test.assertPanics { squared(new Circle()); };
      squared(new Square());
      assert(divide(-7, 2) == -3);
    }

    test("passes past an orelse") { test =>
      test.assertPanics {
        let n = lucky([1, 2], 5) orelse -1;
        assert(n == -1) { "caught by an orelse" };
      };
    }

    test("passes when the block panics for an error") { test =>
      test.assertPanics { lucky([1, 2], 99) orelse panic(); };
    }

    test("fails when the block returns") { test =>
      test.assertPanics { at([1, 2], 0); };
    }

    test("fails with its message") { test =>
      test.assertPanics("reading index 1 panics") { at([1, 2], 1); };
    }

    test("goes on after failing") { test =>
      test.assertPanics { at([1, 2], 0); };
      assert(false) { "went on" };
    }

    test("nests") { test =>
      test.assertPanics {
        test.assertPanics { panic(); };
        test.assertPanics("inner returns") { at([1, 2], 0); };
        panic();
      };
    }

    test("keeps what the block changed") { test =>
      var n = 0;
      test.assertPanics { n += 1; panic(); };
      assert(n == 1) { "lost the change" };
    }

    test("fails on a panic after the block") { test =>
      test.assertPanics { panic(); };
      at([1, 2], 7);
    }

    test("ends on a fail in the block") { test =>
      test.assertPanics { test.fail("failed inside"); };
      test.fail("swallowed");
    }

A test's body may throw any error, which fails the test, saying the
error's message, its own library's or another's, as `ParseError`:

    test("fails when its body throws") {
      try lucky([1, 2], 99);
    }

    test("fails when its body throws a core error") {
      let i = try "x".toInt32();
      try lucky([1, 2], i);
    }

    test("passes after") {
      assert(try lucky([1, 2], 0) == 1);
    }

Each failing test, with what its failure says:

```failures
fails when the block returns: expected a panic
fails with its message: reading index 1 panics
goes on after failing: expected a panic, went on
nests: inner returns
fails on a panic after the block: index 7 out of bounds for length 2
ends on a fail in the block: failed inside
fails when its body throws: unlucky
fails when its body throws a core error: invalid Int32
```

What no failure says:

```absent
fails when the block returns: threw
ends on a fail in the block: swallowed
```
