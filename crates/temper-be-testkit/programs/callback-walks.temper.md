# Callback walks

Callbacks that change the builder or map they walk, a test each. Which
values they see is open
([#671](https://github.com/temperlang/temper/issues/671)), and backends
differ: the interpreter, C++, and Rust walk a copy; Python, Java, JS,
and Lua the live builder or map. Each test logs what it saw. C#'s,
Java's, and Python's collections throw their own exceptions for some
(a list or map changed while it's walked), which no handler catches,
so those tests fail, saying so, as the `failures` blocks below list;
on the other backends, every test passes. The items are strings made
at run time, so that reading a removed one is a use after free that
AddressSanitizer reports. What runtimes do when a builder is added to
itself, or its sort's comparison changes it, is `callback-changes`.

    let words(): ListBuilder<String> {
      let w = new ListBuilder<String>();
      for (var i = 0; i < 3; i += 1) { w.add("w${i}"); }
      w
    }
    let reduceFromGrowing(): Int {
      let g = [1, 2].toListBuilder();
      g.reduceFrom(0) { (sum: Int, n: Int): Int =>
        if (g.length < 4) { g.add(9); }
        sum * 10 + n
      }
    }
    let mapShrinking(): Int {
      let w = words();
      w.map { (s: String): String =>
        if (w.length > 1) { w.removeLast(); }
        s
      }.length
    }
    let reduceShrinking(): Int {
      let w = words();
      let all = w.reduce { (all: String, s: String): String =>
        if (w.length > 1) { w.removeLast(); }
        all
      };
      if (all.isEmpty) { 0 } else { 1 }
    }
    let filterGrowing(): Int {
      let g = [1, 2].toListBuilder();
      g.filter { (n: Int): Boolean =>
        if (g.length < 4) { g.add(9); }
        true
      }.length
    }
    let joinGrowing(): Int {
      let g = [1, 2].toListBuilder();
      let joined = g.join(",") { (n: Int): String =>
        if (g.length < 4) { g.add(9); }
        n.toString()
      };
      if (joined.isEmpty) { 0 } else { 1 }
    }
    let letters(): MapBuilder<String, Int> {
      let m = new MapBuilder<String, Int>();
      m.set("a${1}", 1);
      m.set("b${2}", 2);
      m.set("c${3}", 3);
      m
    }
    let forEachRemoving(): Int {
      let m = letters();
      var sum = 0;
      m.forEach { (k: String, v: Int): Void =>
        if (m.has("c3")) { m.remove("c3") orelse void; }
        sum += v;
      };
      sum
    }
    let forEachAdding(): Int {
      let m = letters();
      var count = 0;
      m.forEach { (k: String, v: Int): Void =>
        count += 1;
        if (m.length < 30) { m.set("k${m.length}", 1); }
      };
      count
    }
    let toListWithRemoving(): Int {
      let m = letters();
      m.toListWith { (k: String, v: Int): Int =>
        if (m.has("c3")) { m.remove("c3") orelse void; }
        v
      }.length
    }

    test("walk reduce from growing") { console.log("reduceFrom growing ${reduceFromGrowing()}"); }
    test("walk map shrinking") { console.log("map shrinking ${mapShrinking()}"); }
    test("walk reduce shrinking") { console.log("reduce shrinking ${reduceShrinking()}"); }
    test("walk filter growing") { console.log("filter growing ${filterGrowing()}"); }
    test("walk join growing") { console.log("join growing ${joinGrowing()}"); }
    test("walk for each removing") { console.log("forEach removing ${forEachRemoving()}"); }
    test("walk for each adding") { console.log("forEach adding ${forEachAdding()}"); }
    test("walk to list with removing") { console.log("toListWith removing ${toListWithRemoving()}"); }

Each failing test, with what its failure says (Java's runner gives an
exception's message, which its `ConcurrentModificationException` lacks,
so `null`):

```failures csharp
walk reduce from growing: Collection was modified
walk map shrinking: Index was out of range
walk reduce shrinking: Collection was modified
walk filter growing: Index was outside the bounds
walk join growing: Collection was modified
walk for each removing: Collection was modified
walk for each adding: Collection was modified
walk to list with removing: Collection was modified
```

```failures java
walk map shrinking: null
walk filter growing: null
walk join growing: null
walk for each removing: null
walk for each adding: null
walk to list with removing: null
```

```failures py
walk for each removing: dictionary changed size during iteration
walk for each adding: dictionary changed size during iteration
walk to list with removing: dictionary changed size during iteration
```
