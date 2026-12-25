# Java generics

Generic values where Java's boxes could go wrong: two `Integer`s from a
list or a generic function compared with `==` would compare references,
so `1000 == 1000` would be false; and lists may hold null, which
`List.of` and `List.copyOf` reject.

    let id<T>(x: T): T { x }

    let a: List<Int> = [1000, 2];
    let b: List<Int> = [1000, 3];
    console.log((a[0] == b[0]).toString());
    console.log((a[1] != b[1]).toString());
    console.log((id(1000) == id(1000)).toString());
    let maybe: List<Int?> = [1, null];
    console.log((maybe[1] ?? -1).toString());
    let builder = new ListBuilder<Int?>();
    builder.add(null);
    console.log(builder.toList().length.toString());

A type parameter hides a class of its name in its package, as `Fns`,
the class holding the module's synthesized functional interfaces, and
`Box` here: a class it hides is written in full there, its package
before it.

    class Box(public v: Int) {}
    let boxOf(v: Int): Box { new Box(v) }

    let middle<Fns, Box>(a: Fns, b: Fns, c: Fns, x: Box): Fns {
      let pick(p: Fns, q: Fns, r: Fns): Fns { q }
      let box = boxOf(5);
      console.log("box ${box.v.toString()}");
      pick(a, b, c)
    }
    console.log(middle("a", "b", "c", 1));

A `@fun` interface named as a synthesized one, `ObjIntObjToIntFunction`,
is another interface: a value of the synthesized one, from a generic
call, is adapted to it.

    @fun interface ObjIntObjToIntFunction(a: String, b: Int, c: String): Int;
    let runIt(f: ObjIntObjToIntFunction): Int { f("a", 1, "b") }
    let same<T>(x: T): T { x }

    let viaSame(n: Int): Int {
      let three(a: String, b: Int, c: String): Int { b + n }
      let k = same(three);
      runIt(k)
    }
    console.log(viaSame(2).toString());

```log
true
true
true
-1
1
box 5
b
3
```
