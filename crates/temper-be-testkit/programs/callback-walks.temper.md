# Callback walks

Callbacks that change the builder or map they walk. Which values they
see is open ([#671](https://github.com/temperlang/temper/issues/671)),
and backends differ: the interpreter walks a snapshot; Python and Java
walk the live builder; and C#'s, Java's, and Python's maps throw their
own exceptions, which no Temper code catches. So each walk is a test of
its own, which asserts what the interpreter sees, and each backend's
failures are pinned below, to notice when one changes. Each must stay
memory safe and never deadlock (`callback-changes`). The items are
strings made at run time, so that reading a removed one is a use after
free that AddressSanitizer reports.

    let words(): ListBuilder<String> {
      let w = new ListBuilder<String>();
      for (var i = 0; i < 3; i += 1) { w.add("w${i}"); }
      w
    }
    let letters(): MapBuilder<String, Int> {
      let m = new MapBuilder<String, Int>();
      m.set("a${1}", 1);
      m.set("b${2}", 2);
      m.set("c${3}", 3);
      m
    }

    test("reduce from growing") {
      let g = [1, 2].toListBuilder();
      let v = g.reduceFrom(0) { (sum: Int, n: Int): Int =>
        if (g.length < 4) { g.add(9); }
        sum * 10 + n
      };
      assert(v == 12) { "saw ${v}" };
    }

    test("map shrinking") {
      let w = words();
      let v = w.map { (s: String): String =>
        if (w.length > 1) { w.removeLast(); }
        s
      }.length;
      assert(v == 3) { "saw ${v}" };
    }

    test("reduce shrinking") {
      let w = words();
      let all = w.reduce { (all: String, s: String): String =>
        if (w.length > 1) { w.removeLast(); }
        all
      };
      let v = if (all.isEmpty) { 0 } else { 1 };
      assert(v == 1) { "saw ${v}" };
    }

    test("filter growing") {
      let g = [1, 2].toListBuilder();
      let v = g.filter { (n: Int): Boolean =>
        if (g.length < 4) { g.add(9); }
        true
      }.length;
      assert(v == 2) { "saw ${v}" };
    }

    test("join growing") {
      let g = [1, 2].toListBuilder();
      let joined = g.join(",") { (n: Int): String =>
        if (g.length < 4) { g.add(9); }
        n.toString()
      };
      let v = if (joined.isEmpty) { 0 } else { 1 };
      assert(v == 1) { "saw ${v}" };
    }

    test("for each removing") {
      let m = letters();
      var v = 0;
      m.forEach { (k: String, n: Int): Void =>
        if (m.has("c3")) { m.remove("c3"); }
        v += n;
      };
      assert(v == 6) { "saw ${v}" };
    }

    test("for each adding") {
      let m = letters();
      var v = 0;
      m.forEach { (k: String, n: Int): Void =>
        v += 1;
        if (m.length < 30) { m.set("k${m.length}", 1); }
      };
      assert(v == 3) { "saw ${v}" };
    }

    test("to list with removing") {
      let m = letters();
      let v = m.toListWith { (k: String, n: Int): Int =>
        if (m.has("c3")) { m.remove("c3"); }
        n
      }.length;
      assert(v == 3) { "saw ${v}" };
    }

Each backend's failing tests, with what its failure says: an
assertion's "saw" and the value its backend saw, or its host's
exception. On the interpreter and C++, every test passes.

```failures js
filter growing: saw 4
for each removing: saw 3
for each adding: saw 30
to list with removing: saw 2
```

```failures lua
map shrinking: saw 2
for each removing: saw 3
for each adding: saw 30
to list with removing: saw 2
```

```failures rust
for each removing: saw 3
to list with removing: saw 2
```

```failures py
reduce from growing: saw 1299
map shrinking: saw 2
filter growing: saw 4
for each removing: dictionary changed size during iteration
for each adding: dictionary changed size during iteration
to list with removing: dictionary changed size during iteration
```

Java's `ConcurrentModificationException` has no message, so its
runner says `null`:

```failures java
reduce from growing: saw 1299
map shrinking: null
filter growing: null
join growing: null
for each removing: null
for each adding: null
to list with removing: null
```

```failures csharp
reduce from growing: Collection was modified
map shrinking: Index was out of range
reduce shrinking: Collection was modified
filter growing: Index was outside the bounds of the array
join growing: Collection was modified
for each removing: Collection was modified
for each adding: Collection was modified
to list with removing: Collection was modified
```
