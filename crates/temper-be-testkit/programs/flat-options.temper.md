# Flat options

RFC 684, "Flat options", end to end: a type formal is agnostic (`<T>`),
non-nullable (`<U extends AnyValue>`), or nullable
(`<V extends AnyValue?>`) by its bounds, so no backend ever needs a
nested option (`flat-translation`), and each logs the same. On Rust and
C#, a nullable formal binds the type without `?`, and each use of it is
an option. The log is what the interpreter gives. The run ends in
`firstNonNull`'s panic.

```text
@meta:arg expectRunFailure = true,
```

## First or null

A non-nullable formal's `U?` is a type like any other
(`agnostic-no-question`).

    export class Named(public name: String) {}

    let firstOrNull<U extends AnyValue>(ls: List<U>): U? {
      if (ls.isEmpty) { null } else { ls[0] }
    }

    console.log("${firstOrNull<String>([])} ${firstOrNull(["foo"])}");
    let noNameds: List<Named> = [];
    let oneNamed = firstOrNull([new Named("n")]);
    console.log("${firstOrNull(noNameds)?.name ?? "none"} ${oneNamed?.name ?? "none"} ${firstOrNull([3]) ?? -1}");

```log
null foo
none n 3
```

## Either or

A nullable formal's value may be checked for null (`null-checks`), and
once checked is still a `V` (`nullable-narrowing`). Where inference
picks a type that isn't nullable, it binds it with `?`
(`nullable-bindings`): `eitherOr("a", "b")` is a `String?`.

    let eitherOr<V extends AnyValue?>(a: V, b: V): V {
      if (a != null) { a } else { b }
    }
    let isNull<V extends AnyValue?>(x: V): Boolean { x == null }
    let orElse<V extends AnyValue?>(x: V, y: V): V { x ?? y }

    console.log("${eitherOr<String?>(null, "b")} ${eitherOr("a", "b")} ${eitherOr<Int?>(null, null) ?? -1}");
    console.log("${isNull<String?>(null)} ${isNull<String?>("a")} ${isNull("a")}");
    console.log("${isNull<Int?>(null)} ${isNull<Int?>(1)} ${isNull(1)}");
    console.log("${isNull<Named?>(null)} ${isNull(new Named("n"))}");
    console.log("${orElse<String?>(null, "y") ?? "null"} ${orElse("x", "y")} ${orElse<Int?>(null, 2) ?? -1}");

```log
b a -1
true false false
true false false
true false
y x 2
```

## First non-null

A checked `T extends U?` is a `U` (`nullable-narrowing`), and `U` is
solved from what binds `T` (`bounds-on-formals`). A list with no
non-null element is a bug here, so it panics (below).

    let firstNonNull<U extends AnyValue, T extends U?>(ls: List<T>): U {
      for (let el of ls) {
        if (el != null) {
          return el;
        }
      }
      panic()
    }

    console.log("firstNonNull: ${firstNonNull([null, null, "foo", "bar"])}");
    let maybeInts: List<Int?> = [null, 4];
    console.log("${firstNonNull(maybeInts) + 1} ${firstNonNull([new Named("m")]).name}");

```log
firstNonNull: foo
5 m
```

## Several bounds

A nullable formal's several bounds are its hidden non-nullable
formal's, so once checked its value has each bound's members
(`nullable-bounds`, `nullable-narrowing`), through a bound that's a
formal too.

    export interface Titled { public title(): String; }
    export interface Sized { public size(): Int; }
    export class Crate extends Titled & Sized {
      public title(): String { "crate" }
      public size(): Int { 3 }
    }

    let describe<V extends Titled? & Sized?>(v: V): String {
      if (v != null) { "${v.title()}: ${v.size()}" } else { "none" }
    }
    let describeBoth<W extends Titled?, V extends W & Sized?>(v: V): String {
      if (v != null) { "${v.title()} ${v.size()}" } else { "none" }
    }

    console.log("${describe<Crate?>(new Crate())} ${describe<Crate?>(null)} ${describeBoth<Crate?, Crate?>(new Crate())}");

```log
crate: 3 none crate 3
```

A nullable or non-nullable formal's value shows in a string by a
`toString()` that one of its bounds has, not only the first, or through
a bound that's a formal. It has no `==` of its own, but a class's `==`
may take one (`bounded-values`).

    export interface Labeled { public toString(): String; }
    export class Tin extends Sized & Labeled {
      public size(): Int { 1 }
      public toString(): String { "tin" }
      @operator("==") public eq(other: Tin): Boolean { size() == other.size() }
    }

    let label<U extends Sized & Labeled>(u: U): String { "${u}" }
    let labelVia<U extends Sized & Labeled, W extends U>(w: W): String { "${w}" }
    let maybeLabel<V extends Sized? & Labeled?>(v: V): String { "${v}" }
    let sameTin<U extends Tin>(tin: Tin, u: U): Boolean { tin == u }

    console.log("${label(new Tin())} ${labelVia<Tin, Tin>(new Tin())} ${maybeLabel<Tin?>(null)} ${maybeLabel<Tin?>(new Tin())} ${sameTin(new Tin(), new Tin())}");

```log
tin tin null tin true
```

## Nullable lists and callbacks

A `List<String?>` goes through `List`'s agnostic `T` and core's callback
roles, whose results are agnostic (`core-std-bounds`): `map` gives a
`List<String?>`, and `reduceFrom` folds into a `String?`.

    let words: List<String?> = ["a", null, "c"];
    let marked = words.map { (w: String?): String? => if (w == null) { null } else { "${w}!" } };
    let orNull(w: String?): String { w ?? "null" }
    let shown = marked.join(",", orNull);
    let noWord: String? = null;
    let lastWord = words.reduceFrom(noWord) { (acc: String?, w: String?): String? => w ?? acc };
    let present = words.filter { (w: String?): Boolean => w != null };
    console.log("${shown} ${lastWord ?? "null"} ${present.length} ${firstNonNull(marked)}");

```log
a!,null,c! c 2 a!
```

## Agnostic values

A value of an agnostic `T` may be stored, returned, and passed where a
`T` is wanted, whatever `T` binds (`agnostic-values`); comparing or
showing one needs a bound.

    let listOf2<T>(a: T, b: T): List<T> { [a, b] }
    let lastOf<T>(ls: List<T>): T { let last: T = ls[ls.length - 1]; last }

    let maybes = listOf2<String?>(null, "a");
    console.log("${maybes.length} ${lastOf(maybes) ?? "null"} ${lastOf(listOf2<Int?>(1, null)) ?? -1} ${lastOf(listOf2(2, 3))}");

```log
2 a -1 3
```

`Empty`, which isn't nullable, binds agnostic, non-nullable, and
nullable formals, and `Empty?` is a flat option like any other.

    let empties = listOf2<Empty>(empty(), empty());
    let maybeEmpty: Empty? = eitherOr<Empty?>(null, empty());
    console.log("${empties.length} ${maybeEmpty != null} ${firstOrNull<Empty>([]) == null} ${isNull<Empty?>(empty())}");

```log
2 true true false
```

Generic calls and classes nest, each formal binding a nullable or
non-nullable type as its kind allows.

    export class Box<T>(public item: T) {
      public get(): T { item }
    }
    let identity<T>(t: T): T { t }
    let relay<T>(t: T): T { identity(identity(t)) }

    let firsts = listOf2(firstOrNull(["p"]), firstOrNull<String>([]));
    console.log("${firsts.length} ${relay(firsts[0]) ?? "null"} ${relay(firsts[1]) ?? "null"} ${firsts[1] == null}");
    console.log(eitherOr(firstOrNull<String>([]), firstOrNull(["q"])) ?? "null");
    let boxed = new Box<String?>(null);
    let innerBox = new Box(firstOrNull(["r"]));
    let boxedBox = new Box(innerBox);
    console.log("${boxed.get() ?? "null"} ${boxedBox.get().get() ?? "null"}");

```log
2 p null true
q
null r
```

## Defaults

A parameter of a nullable or non-nullable formal's type may have a
default, which a null passed takes too (`parameter-defaults`).

    let withDefault<V extends AnyValue?>(x: V, y: V = x): V { y }
    let pairWith<U extends AnyValue>(x: U, y: U = x): List<U> { [x, y] }

    let noString: String? = null;
    console.log("${withDefault<String?>("a", noString) ?? "null"} ${withDefault<String?>("a", "b") ?? "null"} ${withDefault<String?>("a") ?? "null"}");
    console.log("${withDefault<Int?>(1, null) ?? -1} ${withDefault("c") ?? "null"}");
    let dd = pairWith("d");
    let de = pairWith("d", "e");
    console.log("${dd[0]}${dd[1]} ${de[0]}${de[1]}");

```log
a b a
1 c
dd de
```

## Nested

A nullable formal's type argument, `Cell<Int?>`, and an agnostic one
given a nullable type, `List<Int?>` from `listOf2`, are type arguments
like any other, inside a list and a function type too
(`flat-translation`).

    class Cell<V extends AnyValue?>(public var held: V) {
      public swap(v: V): V { let old = held; held = v; old }
    }
    let cells: List<Cell<Int?>> = [new Cell<Int?>(0), new Cell<Int?>(1)];
    cells[0].held = null;
    let old = cells[1].swap(null);
    let heldNow = cells.map { (c: Cell<Int?>): Int? => c.held };
    @fun interface EitherInt(a: Int?, b: Int?): Int?;
    let eitherInt(a: Int?, b: Int?): Int? { a ?? b }
    let either: EitherInt = eitherInt;
    console.log("${old ?? -1} ${cells[1].held ?? -1} ${heldNow.length} ${either(null, 3) ?? -1} ${lastOf(listOf2<Int?>(2, null)) ?? -1}");

```log
1 -1 2 3 -1
```

## The panic

A list with no non-null element is a bug for `firstNonNull`, which
panics, ending the run.

    let nothing: List<String?> = [null];
    console.log("before");
    console.log(firstNonNull(nothing));
    console.log("after");

```log
before
```
