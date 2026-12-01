# Test fails

`test.fail(message)` records why a test fails and ends it there, as a
failure that nothing in Temper catches: the test reports the message as its own failure, after any soft
`assert`s' before it, and the tests after it still run. Since `fail`
never returns, a null check that leaves through it narrows what
follows. A hard assertion, `assertHard`, and `softFailToHard` end a
test the same way, while soft `assert`s go on, collecting each message.

    let find(key: String): Int? {
      if (key == "one") { 1 } else { null }
    }

    test("passes before") {
      assert(find("one") == 1);
    }

    test("fails on purpose") { test =>
      test.fail("failed on purpose");
      test.fail("swallowed");
    }

    test("narrows after fail") { test =>
      let n = find("one");
      if (n == null) { test.fail("one not found") }
      assert(n + 1 == 2);
    }

    test("fails before narrowing") { test =>
      let n = find("two");
      if (n == null) { test.fail("two not found") }
      assert(n + 1 == 3) { "went on" };
    }

    test("collects soft failures") {
      assert(1 + 1 == 3) { "first" };
      assert(true) { "not shown" };
      assert(2 + 2 == 5) { "second" };
    }

    test("fails hard after soft failures") { test =>
      assert(false) { "soft before" };
      test.fail("then hard");
    }

    test("fails a hard assertion") { test =>
      test.assertHard(1 + 1 == 3) { "hard assertion" };
      test.fail("swallowed");
    }

    test("hardens soft failures") { test =>
      assert(false) { "soft only" };
      test.softFailToHard();
      test.fail("swallowed");
    }

    test("passes after") {
      assert(find("one") == 1);
    }

Each failing test, with what its failure says:

```failures
fails on purpose: failed on purpose
fails before narrowing: two not found
collects soft failures: first, second
fails hard after soft failures: soft before, then hard
fails a hard assertion: hard assertion
hardens soft failures: soft only
```

What no failure says, as it would if a test went on past its end:

```absent
fails on purpose: swallowed
fails before narrowing: went on
collects soft failures: not shown
fails a hard assertion: swallowed
hardens soft failures: swallowed
```
