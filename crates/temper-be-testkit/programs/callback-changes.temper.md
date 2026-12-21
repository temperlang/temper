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

    let words(n: Int): ListBuilder<String> {
      let w = new ListBuilder<String>();
      for (var i = 0; i < n; i += 1) { w.add("w${i}"); }
      w
    }
    let showWords(ls: Listed<String>): String {
      ls.join(",") { (s: String): String => s }
    }
    let g = [1, 2].toListBuilder();
    let grown = g.reduceFrom(0) { (sum: Int, n: Int): Int =>
      if (g.length < 4) { g.add(9); }
      sum * 10 + n
    };
    console.log("reduceFrom growing ${grown}");
    let w = words(3);
    let shrunk = w.map { (s: String): String =>
      if (w.length > 1) { w.removeLast(); }
      s
    };
    console.log("map shrinking ${showWords(shrunk)}");
    let v = words(3);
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

An item removed before the index moves the rest down one, so the next
item is passed by, as a `for` loop over an index would pass it by: here
`w2`. A `clear()` ends the walk after the item it was called for.
Strings made at run time are walked as they grow and shrink in
`filter` and `join` too:

    let x = words(4);
    let skipping = x.map { (s: String): String =>
      if (s == "w1") { x.splice(0, 1); }
      s
    };
    console.log("map removing before ${showWords(skipping)} ${showWords(x)}");
    let y = words(3);
    let cleared = y.map { (s: String): String => y.clear(); s };
    console.log("map clearing ${showWords(cleared)} ${y.length}");
    let z = words(3);
    let fewer = z.filter { (s: String): Boolean =>
      if (z.length > 1) { z.removeLast(); }
      true
    };
    console.log("filter shrinking ${showWords(fewer)}");
    let jw = words(2);
    let joinedWords = jw.join(",") { (s: String): String =>
      if (jw.length < 4) { jw.add("x${jw.length}"); }
      s
    };
    console.log("join growing words ${joinedWords}");

Walks of one builder nest, each with its own index, and each sees what
the other's callbacks change: the first inner `join` grows the builder
to five items, which it and every later one walk:

    let nest = [1, 2].toListBuilder();
    let outer = nest.map { (n: Int): String =>
      nest.join("") { (m: Int): String =>
        if (nest.length < 5) { nest.add(m * 10); }
        m.toString()
      }
    };
    console.log("nested ${showWords(outer)} ${show(nest)}");

A type parameter's value has its bound's members, so one bounded by a
`Listed` walks as a list does, and one bounded by a `Mapped` walks its
`toList()`:

    let total<L extends Listed<Int>>(ls: L): Int {
      ls.reduceFrom(0) { (sum: Int, n: Int): Int => sum + n }
    }
    let totalValues<M extends Mapped<String, Int>>(m: M): Int {
      m.toList().reduceFrom(0) { (sum: Int, e: Pair<String, Int>): Int => sum + e.value }
    }
    let counts = new Map<String, Int>([new Pair("a", 1), new Pair("b", 2)]);
    console.log("type parameters ${total([1, 2, 3])} ${totalValues(counts)}");

A generator's step that reassigns the variable holding it ends the
generator it belongs to, not the variable's new one (C++ once marked
the new one done):

    let generated<T>(make: Supplier<SafeGenerator<T>>): SafeGenerator<T> { make() }
    let fresh(): SafeGenerator<String> {
      generated { (): GeneratorResult<String> extends GeneratorFn =>
        for (var i = 0; i < 1; i += 1) {
          yield showWords(words(1));
        }
      }
    }
    let stepped(g: SafeGenerator<String>): String {
      let got = new ListBuilder<String>();
      let r = g.nextSafe();
      if (r is ValueResult<String>) {
        got.add(r.value);
      }
      if (got.isEmpty) { "done" } else { got[0] }
    }
    var current = fresh();
    current = generated { (): GeneratorResult<String> extends GeneratorFn =>
      for (var i = 0; i < 2; i += 1) {
        if (i == 1) {
          current = fresh();
        } else {
          yield "first";
        }
      }
    };
    let firstStep = stepped(current);
    let lastStep = stepped(current);
    console.log("generator reassigning ${firstStep} ${lastStep} ${stepped(current)}");

An argument read from a variable is the variable's value when the call
begins, even where the callee, through a callback, reassigns it: a
module `var`, a field of the object one holds, and a local `var` that a
function literal assigns, given to a function, a method, and a
constructor (C++ once passed a reference to the variable's storage, so
the callee saw the new value, or the freed object a field was of):

    @fun interface Hook(): Void;
    let keptText(s: String, cb: Hook): String { cb(); s }
    let keptLength(ls: Listed<String>, cb: Hook): Int { cb(); ls.length }
    let keptWrapped(w: Wrapped, cb: Hook): String { cb(); w.s }
    let keptMapped(m: Map<String, String>, cb: Hook): String { cb(); m.getOr("a", "none") }
    let keptCount(n: Int, cb: Hook): Int { cb(); n }
    interface Keeps {
      keep(s: String, cb: Hook): String;
    }
    class Keeper() extends Keeps {
      public keep(s: String, cb: Hook): String { cb(); s }
      public static kept(s: String, cb: Hook): String { cb(); s }
    }
    class Kept {
      public s: String;
      public constructor(s: String, cb: Hook) { cb(); this.s = s; }
    }
    class Wrapped(public s: String) {
      public read(cb: Hook): String { cb(); s }
    }
    class Outer(public inner: Wrapped) {}
    var spoken = showWords(words(3));
    var spokenList = words(3).toList();
    var wrapped = new Wrapped(showWords(words(2)));
    let fromModule = keptText(spoken) { (): Void => spoken = "x"; };
    let fromModuleList = keptLength(spokenList) { (): Void => spokenList = []; };
    let fromField = keptText(wrapped.s) { (): Void => wrapped = new Wrapped("y"); };
    let fromLocal(): String {
      var mine = showWords(words(2));
      let a = keptText(mine) { (): Void => mine = "p"; };
      let b = new Keeper().keep(mine) { (): Void => mine = "q"; };
      let c = new Kept(mine, fn (): Void { mine = "r"; });
      "${a} ${b} ${c.s} ${mine}"
    }
    console.log("arguments ${fromModule} ${fromModuleList} ${fromField} ${fromLocal()} ${spoken}");

So is a method's receiver, the object it runs for, which the callback
frees when it reassigns the only variable that holds it: a module `var`,
a field of the object one holds, and a local `var` (C++ once ran the
method for the freed object); and a function value called, read from a
module `var` or a `var` field, which it reassigns as it runs (C++ once
freed the running closure, and what it captured):

    var held = new Wrapped(showWords(words(2)));
    var holding = new Outer(new Wrapped(showWords(words(2))));
    let fromReceiver = held.read { (): Void => held = new Wrapped("y"); };
    let fromInner = holding.inner.read { (): Void => holding = new Outer(new Wrapped("y")); };
    let fromLocalReceiver(): String {
      var w = new Wrapped(showWords(words(2)));
      w.read { (): Void => w = new Wrapped("y"); }
    }
    var hook: Hook = fn (): Void {};
    var hooked = "none";
    let hookOf(s: String): Hook {
      fn (): Void { hook = fn (): Void {}; hooked = s; }
    }
    hook = hookOf(showWords(words(2)));
    hook();
    class Holder(public var onPress: Hook) {
      public press(): Void { onPress(); }
    }
    let holder = new Holder(fn (): Void {});
    var pressed = "none";
    let pressOf(s: String): Hook {
      fn (): Void { holder.onPress = fn (): Void {}; pressed = s; }
    }
    holder.onPress = pressOf(showWords(words(2)));
    holder.press();
    console.log("receivers ${fromReceiver} ${fromInner} ${fromLocalReceiver()} ${hooked} ${pressed}");

And so are an object and a map, an argument of an interface's method
and of a static one, a field of a field, a local `var` of a generator,
and one that a function literal in a function literal assigns; an
`Int`, which every backend copies; and, where a choice's part holds the
call, as `&&`'s right or an `if`'s branch does, a list literal's item,
and an argument of std's regex `replace`:

    let { CodePoints } = import("std/regex");
    var wrappedToo = new Wrapped(showWords(words(2)));
    var mapped = new Map<String, String>([new Pair("a", showWords(words(2)))]);
    var told = showWords(words(2));
    var toldStatic = showWords(words(2));
    var chained = new Outer(new Wrapped(showWords(words(2))));
    var count = 1;
    let keeps: Keeps = new Keeper();
    let fromObject = keptWrapped(wrappedToo) { (): Void => wrappedToo = new Wrapped("y"); };
    let fromMap = keptMapped(mapped) { (): Void => mapped = new Map<String, String>([]); };
    let fromInterface = keeps.keep(told) { (): Void => told = "z"; };
    let fromStatic = Keeper.kept(toldStatic) { (): Void => toldStatic = "z"; };
    let fromChain = keptText(chained.inner.s) { (): Void =>
      chained = new Outer(new Wrapped("y"));
    };
    let fromGenerator = stepped(generated { (): GeneratorResult<String> extends GeneratorFn =>
      var g = showWords(words(2));
      let got = keptText(g) { (): Void => g = "z"; };
      for (var i = 0; i < 1; i += 1) {
        yield got;
      }
    });
    let fromNested(): String {
      var mine = showWords(words(2));
      let outer = fn (): String { keptText(mine) { (): Void => mine = "z"; } };
      outer()
    }
    let fromCount = keptCount(count) { (): Void => count = 2; };
    var going = true;
    var listed = showWords(words(2));
    var replaced = showWords(words(2));
    let letterW = new CodePoints("w").compiled();
    let fromListItem = going && keptLength([listed]) { (): Void => listed = "z"; } == 1;
    let fromRegex = if (going) {
      letterW.replace(replaced) { (m): String => replaced = "z"; "W" }
    } else {
      "none"
    };
    console.log("more arguments ${fromObject} ${fromMap} ${fromInterface} ${fromStatic} ${fromChain} ${fromGenerator} ${fromNested()} ${fromCount} ${fromListItem} ${fromRegex}");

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
map removing before w0,w1,w3 w1,w2,w3
map clearing w0 0
filter shrinking w0,w1
join growing words w0,w1,x2,x3
nested 121020100,121020100,121020100,121020100,121020100 1,2,10,20,100
type parameters 6 3
generator reassigning first done w0
arguments w0,w1,w2 3 w0,w1 w0,w1 p q r x
receivers w0,w1 w0,w1 w0,w1 w0,w1 w0,w1
more arguments w0,w1 w0,w1 w0,w1 w0,w1 w0,w1 w0,w1 w0,w1 1 true W0,W1
```

```log
same length 1,2,3 1,2,3
```
