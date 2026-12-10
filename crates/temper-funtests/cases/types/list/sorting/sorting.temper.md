# Sorting Functional Test

TODO Move all other sort testing from the list operations test to here?

## Stable sorting

Sorting is stable in Temper, which means we don't change the order of items
considered equal by the compare function. So let's make a type to test that.

    class Entry(
      public id: Int,
      public group: Int,
    ) {
      public toString(): String {
        "{ id: ${id}, group: ${group} }"
      }
    }

Now make a list with a bunch of equal groups for sorting. Keep the `id`
incrementing, so we can easily see later if they stayed in order.

For now, this is a manual list, but consider making a pseudorandom list in the
future. But we want enough cases to make accidental stability very unlikely.

    let entries = [
      { id: 0, group: 0 },
      { id: 1, group: 1 },
      { id: 2, group: 2 },
      { id: 3, group: 0 },
      { id: 4, group: 1 },
      { id: 5, group: 2 },
      { id: 6, group: 0 },
      { id: 7, group: 1 },
      { id: 8, group: 2 },
    ].toListBuilder();

Now get them sorted by `group`.

    let sortedEntries = entries.sorted { a, b => a.group - b.group };
    console.log(sortedEntries.join("\n") { a => a.toString() });

```log
{ id: 0, group: 0 }
{ id: 3, group: 0 }
{ id: 6, group: 0 }
{ id: 1, group: 1 }
{ id: 4, group: 1 }
{ id: 7, group: 1 }
{ id: 2, group: 2 }
{ id: 5, group: 2 }
{ id: 8, group: 2 }
```

## Sorted vs sort

Also verify that the above didn't change the original. Just be sloppy for now
and check one entry.

    console.log(entries[1].toString());

```log
{ id: 1, group: 1 }
```

But then also sort the existing `ListBuilder` instance to verify that works too.

    entries.sort { a, b => a.group - b.group };
    console.log(entries.join("\n") { a => a.toString() });

```log
{ id: 0, group: 0 }
{ id: 3, group: 0 }
{ id: 6, group: 0 }
{ id: 1, group: 1 }
{ id: 4, group: 1 }
{ id: 7, group: 1 }
{ id: 2, group: 2 }
{ id: 5, group: 2 }
{ id: 8, group: 2 }
```

## Sorting primitives

Java was having trouble sorting ints, because it makes the callback work on
primitive ints, so test those. In particular,

    let mungeInts(ints: List<Int>): Void {
      let builder = ints.toListBuilder();
      builder.sort { a, b => a - b };
      console.log(ints.sorted { a, b => a - b }.join(", ") { a => "${a}" });
      console.log(builder.join(", ") { a => "${a}" });
    }
    mungeInts([2, 1]);

```log
1, 2
1, 2
```

And might as well try floats also.

    let mungeFloats(floats: List<Float64>): Void {
      let builder = floats.toListBuilder();
      let compareFloats(a: Float64, b: Float64): Int {
        (a - b).sign().toInt32Unsafe()
      }
      builder.sort(compareFloats);
      console.log(floats.sorted(compareFloats).join(", ") { a => "${a}" });
      console.log(builder.join(", ") { a => "${a}" });
    }
    mungeFloats([3.4, 1.2]);

```log
1.2, 3.4
1.2, 3.4
```

Maybe should deal with Boolean someday, too.

## Many shapes and sizes

`sorted` and `sort` should match a plain stable sort on inputs of many
shapes and sizes, from empty to past where sorts often change strategy.
Each item knows its first place, so a stable order is easy to check.

    class Item(
      public key: Int,
      public index: Int,
    ) {}

A Park–Miller generator gives every backend the same inputs. Its
products fit in `Int64`.

    class Random(private var seed: Int64) {
      public next(limit: Int): Int {
        seed = seed * 16807i64 % 2147483647i64;
        // Never by zero, as limits are positive.
        let value = seed % limit.toInt64() orelse panic();
        value.toInt32Unsafe()
      }

      public get state(): Int64 { seed }
    }

    let first = new Random(1172i64);
    let firstValues = new ListBuilder<Int>();
    for (var i = 0; i < 5; ++i) {
      firstValues.add(first.next(1000));
    }
    console.log("prng ${firstValues.join(", ") { a => "${a}" }}");

```log
prng 804, 190, 961, 737, 232
```

The key of item `i` of `n` in each shape, in order, so that the
generator's values land in the same places everywhere.

    let shapeNames = [
      "descending_big", "descending_rest", "dups", "equal", "nearly",
      "random", "reversed", "reversed_dups", "sawtooth", "sorted",
      "sorted_tail", "swapped",
    ];

    let shapeKey(name: String, n: Int, i: Int, random: Random): Int {
      let key = when (name) {
        // Strictly descending, then one above them all.
        "descending_big" -> if (i == n - 1) { n } else { n - 1 - i };
        // Strictly descending for two thirds, then any order.
        "descending_rest" -> if (i < 2 * n / 3) { n - 1 - i } else { random.next(n + 1) };
        "dups" -> random.next(4);
        "equal" -> 7;
        // Sorted, then one out of place at the end.
        "nearly" -> if (n > 1 && i == n - 1) { 0 } else { i + 1 };
        "random" -> random.next(n + 1);
        "reversed" -> n - 1 - i;
        // Descending, but not strictly.
        "reversed_dups" -> (n - 1 - i) / 3;
        "sawtooth" -> (i + 1) % 5;
        "sorted" -> i + 1;
        // Sorted, then a few in any order.
        "sorted_tail" -> if (i >= n - 3) { random.next(n + 1) } else { i + 1 };
        // Sorted, then two swapped in the middle.
        "swapped" -> if (i == n / 2 - 1) { i + 2 } else if (i == n / 2 && i > 0) { i } else { i + 1 };
        else -> panic();
      };
      key
    }

    let shapeItems(name: String, n: Int, random: Random): List<Item> {
      let items = new ListBuilder<Item>();
      for (var i = 0; i < n; ++i) {
        items.add(new Item(shapeKey(name, n, i, random), i));
      }
      items.toList()
    }

The reference is a counting sort, stable by construction, as keys are
small and never negative.

    let reference(items: List<Item>): List<Item> {
      var most = 0;
      for (let item of items) {
        most = most.max(item.key);
      }
      // Where each key's items start, after counting those below it.
      let starts = new ListBuilder<Int>();
      for (var k = 0; k <= most + 1; ++k) {
        starts.add(0);
      }
      for (let item of items) {
        starts.set(item.key + 1, starts[item.key + 1] + 1);
      }
      for (var k = 1; k <= most + 1; ++k) {
        starts.set(k, starts[k] + starts[k - 1]);
      }
      let out = items.toListBuilder();
      for (let item of items) {
        out.set(starts[item.key], item);
        starts.set(item.key, starts[item.key] + 1);
      }
      out.toList()
    }

    let sameOrder(got: Listed<Item>, want: Listed<Item>): Boolean {
      if (got.length != want.length) {
        return false;
      }
      for (var i = 0; i < want.length; ++i) {
        if (got[i].index != want[i].index) {
          return false;
        }
      }
      true
    }

Checks `List`'s `sorted`, and `ListBuilder`'s `sorted`, which leaves its
input alone, and `sort`, logging any that differ.

    let checkSorts(what: String, items: List<Item>, compare: fn (Item, Item): Int): Boolean {
      let want = reference(items);
      let builder = items.toListBuilder();
      var ok = true;
      if (!sameOrder(items.sorted(compare), want)) {
        console.log("${what}: List sorted differs");
        ok = false;
      }
      if (!sameOrder(builder.sorted(compare), want)) {
        console.log("${what}: ListBuilder sorted differs");
        ok = false;
      }
      if (!sameOrder(builder, items)) {
        console.log("${what}: sorted changed its input");
        ok = false;
      }
      builder.sort(compare);
      if (!sameOrder(builder, want)) {
        console.log("${what}: ListBuilder sort differs");
        ok = false;
      }
      ok
    }

    let sizes = new ListBuilder<Int>();
    for (var n = 0; n <= 40; ++n) {
      sizes.add(n);
    }
    sizes.addAll([63, 64, 65, 100, 257, 1000, 3001]);
    let random = new Random(1172i64);
    for (let name of shapeNames) {
      var passed = 0;
      for (let n of sizes.toList()) {
        let ok = checkSorts("${name} ${n}", shapeItems(name, n, random)) { a, b => a.key - b.key };
        if (ok) {
          passed += 1;
        }
      }
      console.log("${name}: ${passed} sizes ok");
    }

```log
descending_big: 48 sizes ok
descending_rest: 48 sizes ok
dups: 48 sizes ok
equal: 48 sizes ok
nearly: 48 sizes ok
random: 48 sizes ok
reversed: 48 sizes ok
reversed_dups: 48 sizes ok
sawtooth: 48 sizes ok
sorted: 48 sizes ok
sorted_tail: 48 sizes ok
swapped: 48 sizes ok
```

Only a comparison's sign matters, not its size. A `Float64` comparison
goes through `sign`, as `compareFloats` above.

    let bySign(label: String, compare: fn (Item, Item): Int): Void {
      var ok = true;
      for (let name of shapeNames) {
        for (let n of [2, 13, 100, 1000]) {
          if (!checkSorts("${name} ${n} by ${label}", shapeItems(name, n, random), compare)) {
            ok = false;
          }
        }
      }
      if (ok) {
        console.log("by ${label} ok");
      }
    }
    let millionsApart(a: Item, b: Item): Int { (a.key - b.key) * 1000000 }
    bySign("Int difference * 1") { a, b => a.key - b.key };
    bySign("Int difference * 1000000", millionsApart);
    bySign("Float64 difference * 0.25") { a, b =>
      ((a.key.toFloat64() - b.key.toFloat64()) * 0.25).sign().toInt32Unsafe()
    };

And the generator ends in the same state everywhere.

    console.log("prng ends at ${random.state}");

```log
by Int difference * 1 ok
by Int difference * 1000000 ok
by Float64 difference * 0.25 ok
prng ends at 1174614466
```
