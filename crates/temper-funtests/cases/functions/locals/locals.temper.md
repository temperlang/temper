# Local scopes

Some utility functions for later use.

    let show(x: Listed<Int>): String {
      let s = new ListBuilder<String>();
      s.add("[");
      var c = "";
      for (var i = 0; i < x.length; i++) {
        s.add(c);
        // Can't actually bubble here, but swallow anyway until we can panic.
        s.add(x[i].toString());
        c = ", ";
      }
      s.add("]");
      // this seems a bit verbose for identity :-/
      return s.join("") { v => v };
    }

    let nestBlock<T>(b: Supplier<T>): T { b() }
    // TODO need to handle Void as a possible <T>
    @fun interface BlockBody(): Void;
    let nestBlockVoid(b: BlockBody): Void { b() }

The easy case has a free constant.

    let constantCapture(x: Listed<Int>, a: Int): Void {
      // ensure free value isn't inlined
      let b: Int = a * 1;
      let out = x.map { (n: Int): Int => n + b };
      console.log("constantCapture = ${show(out)}");
    }
    constantCapture([1, 2, 3], 1);

```log
constantCapture = [2, 3, 4]
```

The slightly less easy case has a free constant in a nested block.

    let constantCaptureNested(x: Listed<Int>, a: Int): Void {
      let b: Int = a * 1;
      let out = nestBlock { (): List<Int> =>
        x.map { (n: Int): Int => n + b }
      };
      console.log("constantCaptureNested = ${show(out)}");
    }
    constantCaptureNested([1, 2, 3], 1);

```log
constantCaptureNested = [2, 3, 4]
```

Mutable captures may need special handling.

    let mutableCapture(x: Listed<Int>): Void {
      var sum = 0;  // free variable
      let out = x.map {
        (n: Int): Int =>
        sum += n;
        sum
      };
      console.log("mutableCapture = ${show(out)}; sum=${sum}");
    }
    mutableCapture([1, 2, 3]);

```log
mutableCapture = [1, 3, 6]; sum=6
```

Make sure we can capture mutables through nested functions.

    let mutableCaptureNested(x: Listed<Int>): Void {
      var sum = 0;  // free variable
      let out = nestBlock { (): List<Int> =>
        x.map {
          (n: Int): Int =>
          sum += n;
          sum
        }
      };
      console.log("mutableCaptureNested = ${show(out)}; sum=${sum}");
    }
    mutableCaptureNested([1, 2, 3]);

```log
mutableCaptureNested = [1, 3, 6]; sum=6
```

Also capture of awkwardly mutable parameters and locals.

    export let thresh(values: Listed<Int>, var value: Int): Void {
      value += 1;
      let result = values.filter { it => it > value };
      console.log("thresh length = ${result.length}");
    }
    thresh([4, 5, 6], 4);

    export let thresh2(values: Listed<Int>, value: Int): Void {
      var value = value;
      value += 1;
      let result = values.filter { it => it > value };
      console.log("thresh2 length = ${result.length}");
    }
    thresh2([4, 5, 6], 4);

```log
thresh length = 1
thresh2 length = 1
```

Self recursive functions may need hoisting or a similar mechanism.

    let selfRecursion(x: List<Int>): Void {
      let mapper(i: Int, out: ListBuilder<Int>): Void {
        if (i < x.length) {
          out.add(x[i] * 2);
          mapper(i + 1, out);
        }
      }
      let out = new ListBuilder<Int>();
      mapper(0, out);
      console.log("selfRecursion = ${show(out)}");
    }
    selfRecursion([1, 2, 3]);

```log
selfRecursion = [2, 4, 6]
```

Self recursive functions may need hoisting or a similar mechanism.

    let selfRecursionNested(x: List<Int>): Void {
      let mapper(i: Int, out: ListBuilder<Int>): Void {
        nestBlockVoid { (): Void =>
          if (i < x.length) {
            out.add(x[i] * 2);
            mapper(i + 1, out);
          }
        }
      }
      let out = new ListBuilder<Int>();
      mapper(0, out);
      console.log("selfRecursionNested = ${show(out)}");
    }
    selfRecursionNested([1, 2, 3]);

```log
selfRecursionNested = [2, 4, 6]
```

Mutually recursive local functions need hoisting or forward declaration.

    let mutualRecursion(x: List<Int>): Void {
      let walker(i: Int, out: ListBuilder<Int>): Void {
        if (i < x.length) {
          putter(i, out);
        }
      }
      let putter(i: Int, out: ListBuilder<Int>): Void {
        out.add(x[i] * 2);
        walker(i + 1, out);
      }
      let out = new ListBuilder<Int>();
      walker(0, out);
      console.log("mutualRecursion = ${show(out)}");
    }
    mutualRecursion([1, 2, 3]);

```log
mutualRecursion = [2, 4, 6]
```

Local functions may take more parameters than a backend's standard
function types have, of a class that isn't exported, or of a type
parameter.

    class Tally(public n: Int) {}

    let sumTallies(n: Int): Int {
      let add = fn (a: Tally, b: Tally, c: Tally): Tally {
        new Tally(a.n + b.n + c.n)
      };
      let scale(a: Tally, k: Int, b: Tally): Tally { new Tally((a.n + b.n) * k) }
      add(new Tally(n), scale(new Tally(n), 2, new Tally(n)), new Tally(n)).n
    }
    console.log("sumTallies = ${sumTallies(1)}");

    let pickOf<T>(a: T, b: T, c: T, i: Int): T {
      let pick(x: T, y: T, z: T): T {
        if (i == 0) { x } else if (i == 1) { y } else { z }
      }
      pick(a, b, c)
    }
    console.log("pickOf = ${pickOf("a", "b", "c", 1)}");

```log
sumTallies = 6
pickOf = b
```

Their parameters and results may be of any type: a backend's function
types may take only some as they are, others boxed, as Java's
synthesized interfaces take `Int64`, `Boolean`, and `Int?` as their
type arguments, and have other names for results of `Boolean`,
`Float64`, and `Void`.

    let kinds(n: Int): String {
      let out = new ListBuilder<String>();
      let describe(a: Int64, b: Boolean, c: Int?): String {
        "${a.toString()} ${b.toString()} ${(c ?? -1).toString()}"
      }
      let weigh(s: String, i: Int, d: Float64): Float64 {
        i.toFloat64() * d + s.countBetween(String.begin, s.end).toFloat64()
      }
      let joinsTo(a: String, b: String, c: String): Boolean { "${a}${b}" == c }
      let note(a: String, b: Int, c: Float64): Void { out.add("${a}${b.toString()}:${c.toString()}"); }
      let noteTwo(a: String, k: Int): Void { out.add("${a}${k.toString()}"); }
      note("w", n, weigh("ab", n, 0.5));
      noteTwo("k", n);
      "${describe(1234567890123i64, n > 1, null)} ${joinsTo("a", "b", "ab")} ${out.join(" ") { x => x }}"
    }
    console.log("kinds = ${kinds(2)}");

A local function in a generic class's method may take the class's type
parameter.

    class Trio<T>(public a: T, public b: T, public c: T) {
      public last(): T {
        let pick(x: T, y: T, z: T): T { z }
        pick(a, b, c)
      }
    }
    console.log("last = ${new Trio<String>("x", "y", "z").last()}");

```log
kinds = 1234567890123 true -1 true w2:3.0 k2
last = z
```

### Capture scope in a loop

Capture scope can also get tricky across languages. Here we gather up some
closures with capture from a loop var.

    let hub = new Hub<Int>();
    let items = gatherHandlers(hub);
    hub.actionPerformed(1);

    let gatherHandlers(hub: Hub<Int>): ListBuilder<Int> {
      let items = new ListBuilder<Int>();
      for (var i = 0; i < 3; i++) {

Ideally, we don't need `let i = i;` but our `for` desugaring fails to capture
the changing value without this.

        let i = i;
        hub.onAction { item =>
          items.add(item + i);
          // console.log("items: ${items.join(" ") { i => i.toString() }}");
        }
      }
      items
    }

This could represent any kind of event system.

    @fun interface Handler<T>(item: T): Void;

    class Hub<T> {
      private handlers: ListBuilder<Handler<T>> =
        new ListBuilder<Handler<T>>();

      public onAction(handler: Handler<T>): Void {
        handlers.add(handler);
      }

      public actionPerformed(item: T): Void {
        for (var i = 0; i < handlers.length; ++i) {
          handlers[i](item);
        }
      }
    }

Python without extra attention has all `2` values below. And without
`int i = i;`, we get `3` for all values everywhere.

Note that this is ignored until we fix Python.

```ignore log
items: 1
items: 1 2
items: 1 2 3
```
