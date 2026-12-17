# Checks Among Core's Values

`is` and `as` may check for a class from `AnyValue`, and each backend
tells its values from core's, whatever the host makes those. (Core's
own types the host supplies are `@connected`, so they can't be checked
for from `AnyValue`, and so are std's `Queue` and `BitVector`, which
are here too.)

    let { BitVector, Queue } = import("std/collections");

    class Thing {
      public get name(): String { "thing" }
    }

    let describe(x: AnyValue): String {
      if (x is Thing) {
        // `as` passes where `is` does; elsewhere, it panics.
        return (x as Thing).name;
      }
      "other"
    }

    let bits = new BitVector(8);
    let ints: List<Int> = [1, 2];
    console.log(describe(new Thing()));
    console.log(describe(new Pair<String, Int>("a", 1)));
    console.log(describe(bits));
    console.log(describe("s"));
    console.log(describe(1));
    console.log(describe(ints));
    console.log(describe(new Map<String, Int>([new Pair<String, Int>("m", 2)])));
    console.log(describe(new ListBuilder<Int>()));
    console.log(describe(new Queue<Int>()));

prints

```log
thing
other
other
other
other
other
other
other
other
```

A local alias of a type is the type.

    let isThing(x: AnyValue): Boolean {
      let T = Thing;
      x is T
    }
    console.log(isThing(new Thing()).toString());
    console.log(isThing(bits).toString());

```log
true
false
```
