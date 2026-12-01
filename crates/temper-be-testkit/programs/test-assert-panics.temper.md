# Test assert panics

`test.assertPanics { … }` runs its block and passes if the block panics,
as reading past a list's end does; if the block returns, the test fails,
saying "expected a panic", or the message given before the block. Like a
soft `assert`, a failing `assertPanics` lets the test go on. Only a panic
in the block is caught: one after it fails its test, alone, as ever, and
a `test.fail` in the block still ends the test. What the block changed
before it panicked stays changed.

    let at(ls: List<Int>, i: Int): Int { ls[i] }

    test("passes before") {
      assert(at([1, 2], 1) == 2);
    }

    test("passes when the block panics") { test =>
      test.assertPanics { at([1, 2], 5); };
      test.assertPanics { panic(); };
    }

Integer division by zero panics, as does a cast that fails, on every
backend, whether it's the host's own error (Java's
`ArithmeticException`, C#'s `DivideByZeroException`, Rust's panic) or
the runtime's:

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

Builtins whose failure is a bug panic too: an invalid code point, a
missing map key, a null cast to a non-null type, and a day that doesn't
exist:

    let { Date } = import("std/temporal");
    let codePoint(n: Int): Int { n }

    test("passes when builtins' bugs panic") { test =>
      test.assertPanics { String.fromCodePoint(codePoint(0x110000)); };
      test.assertPanics { String.fromCodePoints([0x41, codePoint(0xD800)]); };
      test.assertPanics { new StringBuilder().appendCodePoint(codePoint(-1)); };
      let m = new Map([new Pair("a", 1)]);
      test.assertPanics { m["b"]; };
      let mb = new MapBuilder<String, Int>();
      test.assertPanics { mb.remove("b"); };
      let nothing: String? = null;
      test.assertPanics { nothing as String; };
      test.assertPanics { new Date(2023, 2, 30); };
      assert(m["a"] == 1);
      assert(m.getOr("b", 7) == 7);
      assert(String.fromCodePoint(codePoint(0x41)) == "A");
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

    test("passes after") {
      assert(at([1, 2], 0) == 1);
    }

Each failing test, with what its failure says:

```failures
fails when the block returns: expected a panic
fails with its message: reading index 1 panics
goes on after failing: expected a panic, went on
nests: inner returns
fails on a panic after the block: index 7 out of bounds for length 2
ends on a fail in the block: failed inside
```

What no failure says:

```absent
ends on a fail in the block: swallowed
```
