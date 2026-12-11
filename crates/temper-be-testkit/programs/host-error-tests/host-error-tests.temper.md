# Host error tests

`test.assertPanics`' block can't throw an error, so anything that
leaves it is a panic, and a host's own exception counts as one, which
passes it, on every backend. Here connected functions' host code
throws errors of several kinds (each backend's own, such as a thrown
error of its runtime's, Python's a `ValueError`, and one from a bad
index or a null), and fails
the way its test framework does; the interpreter, which has no host,
runs the Temper bodies, which panic:

    export sealed interface OopsError extends Error {}
    export class Oops extends OopsError {}

    @connected
    export let hostFails(n: Int): Int throws Oops {
      if (n > 0) { panic() }
      throw new Oops()
    }

    @connected
    export let hostFailsTest(): Void { panic() }

    test("host errors are panics") { test =>
      test.assertPanics("host error 1") { let r = hostFails(1) orelse -1; assert(r != -1); };
      test.assertPanics("host error 2") { let r = hostFails(2) orelse -1; assert(r != -1); };
      test.assertPanics("host error 3") { let r = hostFails(3) orelse -1; assert(r != -1); };
    }

A failure of the host's test framework, as a host's own assertion
throws, isn't a panic: it fails the test, saying what it said. Rust
alone can't tell one from a panic, as both are panics there.

    test("host test failure is no panic") { test =>
      test.assertPanics { hostFailsTest(); };
    }

A handler checks the types it declares, so a host's own exception
passes it, as a panic does: a handler of `Oops`, the very type the
connected function declares; a handler of core's `ParseError` (Python's
host exception here is a `ValueError`, as Python's `ParseError` is too,
so the handler checks Temper's class, not the host's) and `orelse
panic()`, whose panic it isn't; a handler of several libraries' errors,
core's and this one's, a generic call's too, which checks their roots;
and a generator's `next()`, which wraps only what its body declares, in
a `BrokenGenerator`, past a handler around a `yield` too. Each test
fails saying the host's message, never "caught":

    let specific(f: fn (): Int throws Oops): Int {
      f() orelse -1
    }

    test("declared type handler") {
      let h = specific(fn (): Int throws Oops { try hostFails(1) });
      assert(h != -1) { "caught" };
    }

    let parsed(text: String): Int throws ParseError {
      let n = try text.toInt32();
      let h = hostFails(1) orelse panic();
      n + h
    }

    test("parse error handler") {
      let v = parsed("1") orelse -1;
      assert(v != -1) { "caught" };
    }

    test("several libraries handler") {
      let j = ("2".toInt32() + hostFails(1)) catch (e) {
        console.log("caught ${e.message}");
        -1
      };
      assert(j != -1) { "caught" };
    }

    let checked(n: Int): Int throws Oops {
      if (n > 1) { throw new Oops(); }
      n
    }
    let counted(texts: List<String>): String {
      let counts = texts.map { t => try checked(t.toInt32()) } orelse [];
      "[${counts.join(",") { n => n.toString() }}]"
    }

    test("generic call handler") { test =>
      let all = "${counted(["0", "1"])} ${counted(["0", "x"])} ${counted(["0", "9"])}";
      test.assert(all == "[0,1] [] []") { all };
      let h = ["0"].map { t => try t.toInt32() + try hostFails(1) } orelse [-1];
      assert(h[0] != -1) { "caught" };
    }

    let generated(make: fn (): Generator<Int>): Generator<Int> { make() }
    let steps(host: Boolean): Generator<Int> {
      generated { (): GeneratorResult<Int> throws Oops extends GeneratorFn =>
        do {
          yield 0;
          if (host) { hostFails(1); }
        } orelse do {
          yield -1;
        }
        throw new Oops();
      }
    }
    let stepped(g: Generator<Int>): String {
      g.next() orelse null;
      g.next() catch (e) { return "${e.message}, caused by an Oops: ${e.cause is Oops}"; };
      "no error"
    }

    test("generator step") { test =>
      let ours = stepped(steps(false));
      let want = "broken generator, caused by an Oops: true";
      test.assert(ours == want) { ours };
      let theirs = stepped(steps(true));
      assert(theirs == "") { "caught: ${theirs}" };
    }

The failing tests, with what their failures say:

```failures ~interp ~rust
host test failure is no panic: host test failure
```

```failures ~interp
declared type handler: host bug 1
parse error handler: host bug 1
several libraries handler: host bug 1
generic call handler: host bug 1
generator step: host bug 1
```

```failures interp
declared type handler: panic()
parse error handler: panic()
several libraries handler: panic()
generic call handler: panic()
generator step: panic()
```
