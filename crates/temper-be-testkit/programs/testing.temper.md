# Testing

Tests, each a function of a `Test` of std's `testing` module, which
backends run after the module's init, in their own test forms. Their
bodies use only what tmpl translates so far: no assertions yet, since
those are calls of `Test`'s methods, which wait for classes. Running the
tests needs std's `testing` on each backend, so backends check only their
form here, and that locals a test assigns may be assigned, and that a
`@fun` interface a test names, which isn't exported, is only a type: Lua
gives tests none of it to read. A test's local function may have a type
a backend makes its own, as Java's synthesized interfaces, which only
its tests then have.

    export let twice(n: Int): Int { n * 2 }
    var runs = 0;
    let base = 10;
    @fun interface Step(n: Int): Int;
    let stepped(f: Step, n: Int): Int { f(n) }

    test("twice works") {
      let x = twice(2);
      runs = runs + x + base;
    }

    test("names: punctuation, 'quotes', and ünïcode") { t =>
      twice(runs);
      let step: Step = twice;
      runs = stepped(step, runs);
    }

    test("locals a test assigns") {
      var n = 0;
      for (var i = 0; i < 3; i += 1) { n += twice(i); }
      let spread(a: String, k: Int, b: String): String { "${a}${k.toString()}${b}" }
      if (spread("(", 1, ")") == "(1)") { runs = n; }
    }

    console.log("init ${stepped(twice, 1).toString()}");

```log
init 2
```
