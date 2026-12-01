# Callback changes

What runtimes do when a builder is added to or spliced into itself, when
a callback changes the builder it walks, and when a sort's comparison
changes the builder it sorts. Each must stay memory safe and
never deadlock: no runtime holds a lock, an iterator, or a range over
its own storage while a callback runs.

```text
@meta:arg expectRunFailure = true,
```

    let show(ls: Listed<Int>): String {
      ls.join(",") { (n: Int): String => n.toString() }
    }

`addAll` and `splice` given the builder itself add a copy of its values
as they were before the call, as Python's `b[i:j] = b` does:

    let b = [1, 2].toListBuilder();
    b.addAll(b);
    let c = [1, 2].toListBuilder();
    c.addAll(c, 1);
    let d = [1, 2, 3].toListBuilder();
    let removed = d.splice(1, 1, d);
    console.log("self ${show(b)} ${show(c)} ${show(d)} ${show(removed)}");

A `filter` that keeps everything returns a new list, leaving the builder
as it was (JS once froze the builder itself):

    let e = [1, 2].toListBuilder();
    let kept = e.filter { (n: Int): Boolean => n > 0 };
    e.add(3);
    console.log("filter ${show(kept)} ${show(e)}");

A comparison may read the builder it sorts (Rust once deadlocked), and
sees it as it was, since every backend sorts a copy:

    let f = [3, 1, 2].toListBuilder();
    var peeks = 0;
    f.sort { (a: Int, z: Int): Int => peeks += f.length; a - z };
    console.log("peeking ${show(f)}");

A walk of a builder (`map`, `filter`, `join`, and the `reduce`s) reads
item 0, 1, 2, … while the index is less than the builder's length at
that moment, so a callback's changes are seen as they happen: an item
added is walked, an item removed isn't, and an item set is read as set.
None copies the builder or throws
([#671](https://github.com/temperlang/temper/issues/671)). The items are strings made at run
time, so that reading a removed one is a use after free that
AddressSanitizer reports:

    let words(): ListBuilder<String> {
      let w = new ListBuilder<String>();
      for (var i = 0; i < 3; i += 1) { w.add("w${i}"); }
      w
    }
    let g = [1, 2].toListBuilder();
    let grown = g.reduceFrom(0) { (sum: Int, n: Int): Int =>
      if (g.length < 4) { g.add(9); }
      sum * 10 + n
    };
    console.log("reduceFrom growing ${grown}");
    let w = words();
    let shrunk = w.map { (s: String): String =>
      if (w.length > 1) { w.removeLast(); }
      s
    };
    console.log("map shrinking ${shrunk.join(",") { (s: String): String => s }}");
    let v = words();
    let all = v.reduce { (acc: String, s: String): String =>
      if (v.length > 1) { v.removeLast(); }
      "${acc}${s}"
    };
    console.log("reduce shrinking ${all}");
    let h = [1, 2].toListBuilder();
    let filtered = h.filter { (n: Int): Boolean =>
      if (h.length < 4) { h.add(9); }
      true
    };
    console.log("filter growing ${show(filtered)}");
    let j = [1, 2].toListBuilder();
    let joined = j.join(",") { (n: Int): String =>
      if (j.length < 4) { j.add(9); }
      n.toString()
    };
    console.log("join growing ${joined}");
    let k = [1, 2, 3].toListBuilder();
    let seen = k.map { (n: Int): Int =>
      if (n == 1) { k[1] = 7; }
      n
    };
    console.log("map setting ${show(seen)}");
    let r = [1, 2, 3, 4].toListBuilder();
    let fromIndex = r.reduceFromIndex(0, 1) { (sum: Int, n: Int): Int =>
      r.removeLast();
      sum * 10 + n
    };
    console.log("reduceFromIndex shrinking ${fromIndex}");

A map has no walks while it's built: `forEach` and `toListWith` are a
`Map`'s, which nothing changes, so a `MapBuilder` is walked as its
`toList()` or `toMap()` gives it.

A comparison that changes the builder it sorts but not its length, as
by setting an item, or removing one and adding one, doesn't change
what's sorted, which is a copy: the sorted copy replaces the change, on
every backend (Python, Java, and Lua once sorted in place, reading or
keeping the change, or failing):

    let t = [3, 1, 2].toListBuilder();
    t.sort { (a: Int, z: Int): Int => t[0] = 99; a - z };
    let u = [3, 1, 2].toListBuilder();
    u.sort { (a: Int, z: Int): Int =>
      let last = u.removeLast() orelse 0;
      u.add(last + 10);
      a - z
    };
    console.log("same length ${show(t)} ${show(u)}");

A comparison that changes the length of the builder it sorts panics, on
every backend, as Java's `ConcurrentModificationException` and Python's
"list modified during sort" do, rather than dropping what it added or
reading freed memory. A panic ends the run, so this goes last:

    let s = [3, 1, 2].toListBuilder();
    s.sort { (a: Int, z: Int): Int =>
      if (s.length < 40) { s.add(0); }
      a - z
    };
    console.log("sorted ${s.length}");

The run must end in that panic, as each backend's panic ends one, with
this message (testkit's `check_case`), not a host exception or a crash:

```panic
ListBuilder changed length during sort
```

```log
self 1,2,1,2 1,1,2,2 1,1,2,3,3 2
filter 1,2 1,2,3
peeking 1,2,3
reduceFrom growing 1299
map shrinking w0,w1
reduce shrinking w0w1
filter growing 1,2,9,9
join growing 1,2,9,9
map setting 1,7,3
reduceFromIndex shrinking 23
```

```log
same length 1,2,3 1,2,3
```
