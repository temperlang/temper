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
(`question-on-formals`).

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

A non-nullable formal's value is never null, so null checks on it each
have one outcome (`bounded-values`), which translation folds, here
leaving `u` unread in `notNull` and `fallback` in `nameOr`, which still
translate cleanly; so is a `?.` on it. A `??` on that `?.`'s `String`
stays, as checks of values of other types do (below), except where
the host folds those too, as Rust does.

    let notNull<U extends Named>(u: U): String { "${u != null} ${null == u}" }
    let nameOr<U extends Named>(u: U, fallback: U): String { "${(u ?? fallback).name}" }
    let nameOf<U extends Named>(u: U): String? { u?.name }
    let nameOrElse<U extends Named>(u: U, fallback: String): String { "${u?.name ?? fallback}" }

    console.log("${notNull(new Named("n"))} ${nameOr(new Named("o"), new Named("p"))} ${nameOf(new Named("q")) ?? "none"} ${nameOrElse(new Named("r"), "s")}");

```log
true false o q r
```

So an `if` or a `while` on such a check is its branch alone, or
nothing, as no host need see a condition that's always the same; a
`while` whose body always returns runs it once, and what follows it
not at all.

    let branched<U extends Named>(u: U): String {
      var s = u.name;
      if (u == null) { s = "null"; } else { s = "${s}."; }
      if (u != null) { s = "${s}!"; }
      while (u == null) { s = "never"; }
      while (u != null) { return "${s}~"; }
      s
    }

    console.log(branched(new Named("b")));

```log
b.!~
```

So it is for a formal bound to a value type, as `Int`, `Boolean`, or
`Float64`, which no host writes as nullable either.

    export class Keep<U extends AnyValue>(public u: U) {
      public has(): Boolean { u != null }
      public or(o: U): U { u ?? o }
    }
    let checked<U extends AnyValue>(u: U, o: U): String { "${u != null} ${null == u} ${(u ?? o) == null}" }

    console.log("${new Keep(1).has()} ${new Keep(1).or(2)} ${checked(1, 2)} ${checked(true, false)} ${checked(1.5, 2.5)}");

```log
true 1 true false false true false false true false false
```

A `let` whose type is inferred holds the value it's given, so one given
a formal's `?.` is never null too, a `String`: a chain of `?.` on it,
and showing it in a string, check nothing, though a null check of it
stays, as on any `String`. One declared nullable, or a `var`, may hold
null, so checks of it stay.

    let heldName<U extends Named>(u: U): String {
      let name = u?.name;
      let empty = name?.isEmpty;
      "${name != null} ${empty ?? true} ${u?.name}"
    }
    let keptName<U extends Named>(u: U, fallback: String): String {
      let declared: String? = u?.name;
      var changing = u?.name;
      if (fallback == "x") { changing = null; }
      let first = declared ?? fallback;
      "${first} ${changing ?? fallback}"
    }

    console.log("${heldName(new Named("t"))} ${keptName(new Named("v"), "v")} ${keptName(new Named("w"), "x")}");

```log
true false t v v w x
```

A null check of a value of a non-nullable type that isn't a formal's,
as a `String`'s or an `Int`'s, stays as written, as a host may pass
null where Temper says it can't. Where a backend can't compare the
value with null, as an `Int` in C++, C#, or Java, or a `String` in
C++, it has its one outcome there, after the value, which still runs
where it does more than read, but only where it would have: past a
`||` or `&&` that decides first, not at all, and in a `while`'s
condition, first each time round of what's then a `while (true)`,
which only its `return` ends.

    let guarded(s: String): String { if (s == null) { "was null" } else { s } }
    let sumOr(i: Int, j: Int): Int { i ?? j }
    let counted(): Int { console.log("counted"); 1 }
    let isCounted(): Boolean { counted() != null }
    let yes(): Boolean { console.log("yes"); true }
    let no(): Boolean { console.log("no"); false }
    let orCounted(): Boolean { yes() || counted() != null }
    let andCounted(): Boolean { no() && counted() == null }
    let countedPast(n: Int): Int {
      var i = 0;
      while (counted() != null) {
        i += 1;
        if (i > n) { return i * 2; }
      }
      console.log("past");
      -1
    }

    console.log("${guarded("g")} ${sumOr(1, 2)} ${isCounted()} ${orCounted()} ${andCounted()} ${countedPast(1)}");

```log
counted
yes
no
counted
counted
g 1 true true false 4
```

So it is for string indices, which some hosts write as `int`; for a
literal, a field's read, or a local's, nothing else runs; and an `if`
or a `while` on a check with one outcome, alone or through `&&` and
`||`, is its branch alone, or nothing, the check's value still run
first, and no parameter that only checks read needs another read.

    let indexed(s: String, si: StringIndex): String {
      let sio: StringIndexOption = si;
      "${si == null} ${sio != null} ${s.countBetween(si, s.end)}"
    }
    let reads(n: Named, i: Int, l: Int64, f: Float64, b: Boolean): String {
      "${n.name == null} ${1.5 == null} ${"lit" != null} ${true == null} ${i != null} ${l == null} ${f != null} ${b == null}"
    }
    let looped(i: Int, f: Float64): Int {
      var n = 0;
      if (i == null) { n = 1; } else { n += 2; }
      if (f == null) { n = 30; }
      if (counted() == null) { n = 10; }
      while (i == null) { n += 1; }
      while (counted() == null) { n += 1; }
      while (i != null && i == null) { n += 1; }
      if (i == null || i == null) { n = 20; }
      n
    }

    console.log("${indexed("ab", String.begin)} ${reads(new Named("r"), 1, 2i64, 2.5, true)} ${looped(1, 1.5)}");

```log
counted
counted
false true 2 false false true false true false true false 2
```

## Either or

A nullable formal's value may be checked for null, and once checked is
still a `V` (`bounded-values`). Where inference picks a type that isn't
nullable, it binds it with `?` (`formal-bindings`): `eitherOr("a", "b")` is a `String?`.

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

A checked `T extends U?` is a `U` (`bounded-values`), and `U` is
solved from what binds `T` (`formal-bindings`). A list with no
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
(`nullable-bounds`, `bounded-values`), through a bound that's a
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

So a non-nullable formal's value has the members of each bound of a
formal it's bounded by, as `throughA`'s `B` has `A`'s, and one bounded
by a formal and another type, as `after`'s `V`, is each
(`bounded-values`).

    let throughA<A extends Titled & Sized, B extends A>(b: B): String { "${b.title()} ${b.size()}" }
    let after<W extends Titled, V extends Sized & W>(v: V?): String {
      if (v != null) { "${v.size()} ${v.title()}" } else { "none" }
    }

    console.log("${throughA(new Crate())} ${after<Crate, Crate>(new Crate())} ${after<Crate, Crate>(null)}");

```log
crate 3 3 crate none
```

A nullable or non-nullable formal's value shows in a string by a
`toString()` that one of its bounds has, not only the first, or through
a bound that's a formal (`bounded-values`).

    export interface Labeled { public toString(): String; }
    export class Tin extends Sized & Labeled {
      public size(): Int { 1 }
      public toString(): String { "tin" }
    }

    let label<U extends Sized & Labeled>(u: U): String { "${u}" }
    let labelVia<U extends Sized & Labeled, W extends U>(w: W): String { "${w}" }
    let maybeLabel<V extends Sized? & Labeled?>(v: V): String { "${v}" }

    console.log("${label(new Tin())} ${labelVia<Tin, Tin>(new Tin())} ${maybeLabel<Tin?>(null)} ${maybeLabel<Tin?>(new Tin())}");

```log
tin tin null tin
```

## Bounds on formals

A formal bounded by formals binds a nullable type where any of them
does, settled in the order bounds name formals, so a chain, a forward
reference, and several bounds all bind `Int?` (`formal-bindings`),
from `null` alone and a `let` holding null too; `sides` uses its `W` as
each of its bounds.

    let chain<T, W extends T, X extends W>(t: T, w: W, x: X): List<T> { [t, w, x] }
    let forward<X extends W, W extends T, T>(x: X, w: W, t: T): List<T> { [t, w, x] }
    let sides<S, T, W extends S & T>(s: S, t: T, w: W): Int {
      let ss: List<S> = [s, w];
      let ts: List<T> = [t, w];
      ss.length + ts.length
    }

    let noInt: Int? = null;
    let chained = chain(noInt, 1, 2);
    let forwards = forward(3, 4, noInt);
    let written = sides<Int?, Int?, Int?>(noInt, noInt, 5);
    let inferred = sides(noInt, noInt, 6);
    let nulled = sides(null, noInt, 7);
    console.log("${chained.length} ${chained[0] ?? -1} ${forwards[2] ?? -1} ${written} ${inferred} ${nulled}");

```log
3 -1 3 4 4 4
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

A generator of a nullable type yields null and values, and a never-null
value's null check folds but still runs it (`bounded-values`): `loud`
logs for `subject` and `chain`, but `never`, past a `??` whose left
side is never null, doesn't run; so too inside a string, as `shown`.

    let generated<T>(make: Supplier<SafeGenerator<T>>): SafeGenerator<T> { make() }
    let maybeWords(): SafeGenerator<String?> {
      generated { (): GeneratorResult<String?> extends GeneratorFn =>
        let words: List<String?> = [null, "a"];
        for (var i = 0; i < words.length; ++i) {
          yield words[i];
        }
      }
    }
    let stepped(r: GeneratorResult<String?>): String {
      if (r is ValueResult<String?>) { r.value ?? "null" } else { "done" }
    }
    let steps = maybeWords();
    let step1 = stepped(steps.nextSafe());
    let step2 = stepped(steps.nextSafe());
    let step3 = stepped(steps.nextSafe());
    console.log("${step1} ${step2} ${step3}");

    let loud<U extends Named>(u: U, what: String): U { console.log(what); u }
    let folded<U extends Named>(u: U): String {
      let a = loud(u, "subject") != null;
      let b = u?.name;
      let c = loud(u, "chain")?.name ?? loud(u, "never").name;
      "${a} ${b} ${c}"
    }
    console.log(folded(new Named("n")));
    let shownLoud<U extends Named>(u: U, b: Boolean): String { "${b} ${loud(u, "shown")?.name ?? "none"}" }
    console.log(shownLoud(new Named("s"), true));

```log
null a done
subject
chain
true n n
shown
true s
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
default, which a null passed takes too, computed or not
(`parameter-defaults`), and so may a `U?` one, here `null`, read or
not.

    let withDefault<V extends AnyValue?>(x: V, y: V = x): V { y }
    let pairWith<U extends AnyValue>(x: U, y: U = x): List<U> { [x, y] }
    let maybeWith<U extends AnyValue>(x: U, y: U? = null): U { y ?? x }
    let ignoring<U extends AnyValue>(x: U, y: U? = null): U { x }

    let noString: String? = null;
    console.log("${withDefault<String?>("a", noString) ?? "null"} ${withDefault<String?>("a", "b") ?? "null"} ${withDefault<String?>("a") ?? "null"}");
    console.log("${withDefault<Int?>(1, null) ?? -1} ${withDefault("c") ?? "null"}");
    let dd = pairWith("d");
    let de = pairWith("d", "e");
    let df = pairWith("f", null);
    let dg = pairWith("f", noString);
    console.log("${dd[0]}${dd[1]} ${de[0]}${de[1]} ${df[0]}${df[1]} ${dg[0]}${dg[1]} ${withDefault("v", noString) ?? "null"}");
    console.log("${maybeWith("g")} ${maybeWith("g", "h")} ${maybeWith(1, null)} ${ignoring("i")} ${ignoring(2, 3)}");

```log
a b a
1 c
dd de ff ff v
g h 1 i 2
```

A computed null takes the default of a host's member too, as
`toString`'s radix, `add`'s index, and `splice`'s index, count, and
new values, alone or together, and arguments still run once, in order.
Each backend passes it through where its host takes null for the
default, else chooses between calls, so each member with a default is
here: `addAll`'s index, `Int64`'s `toString` radix, `toInt32`'s and
`toInt64`'s radix, `indexOf`'s start, `near`'s tolerances, and
`getConsole`'s name.

    let maybeInt(n: Int): Int? { if (n > 0) { n } else { null } }
    let logged(i: Int?, what: String): Int? { console.log(what); i }
    let radixed(n: Int): String { 5.toString(maybeInt(n)) }
    let maybeList(n: Int): List<Int>? { if (n > 0) { [8] } else { null } }
    let added(n: Int): String {
      let b = new ListBuilder<Int>();
      b.add(1);
      b.add(2);
      b.add(9, maybeInt(n));
      b.add(logged(7, "value") ?? 0, logged(null, "at"));
      b.splice(1, 0, maybeList(n));
      b.toList().join(",") { (i: Int): String => i.toString() }
    }
    let spliced(at: Int, count: Int, adding: Int): String {
      let b = new ListBuilder<Int>();
      b.add(1);
      b.add(2);
      b.add(3);
      let removed = b.splice(maybeInt(at), maybeInt(count), maybeList(adding));
      let joined = b.toList().join(",") { (i: Int): String => i.toString() };
      "${joined}/${removed.length}"
    }

    let maybeStart(s: String, n: Int): StringIndex? {
      if (n > 0) { s.next(String.begin) } else { null }
    }
    let maybeTolerance(n: Int): Float64? { if (n > 0) { 0.1 } else { null } }
    let maybeName(n: Int): String? { if (n > 0) { "flat" } else { null } }
    let others(n: Int): String {
      let name = maybeName(n);
      getConsole(name).log("named ${name ?? "none"}");
      let b = new ListBuilder<Int>();
      b.add(1);
      b.addAll([5, 6], maybeInt(n));
      let big: Int64 = 255.toInt64();
      let r64 = big.toString(maybeInt(n * 16));
      let p32 = "11".toInt32(maybeInt(n * 2)) orelse -1;
      let p64: Int64 = "11".toInt64(maybeInt(n * 2)) orelse big;
      let s = "abab";
      let found = s.indexOf("a", maybeStart(s, n));
      let at = when (found) {
        is StringIndex -> s.countBetween(String.begin, found);
        else -> -1;
      };
      let near = (1.0).near(1.05, maybeTolerance(n), maybeTolerance(n - 1));
      "${b.toList().join(",") { (i: Int): String => i.toString() }} ${r64} ${p32} ${p64} ${at} ${near}"
    }

    console.log("${radixed(0)} ${radixed(2)} ${(logged(5, "receiver") ?? 0).toString(logged(null, "radix"))}");
    console.log("${added(0)} ${added(1)}");
    console.log("${spliced(1, -1, 1)} ${spliced(-1, 1, 1)} ${spliced(1, 1, -1)} ${spliced(2, 0, 1)}");
    console.log("${others(0)} ${others(1)}");

```log
receiver
radix
5 101 5
value
at
value
at
1,2,9,7 1,8,9,2,7
1,8/2 8,2,3/1 1,3/1 1,2,8/1
named none
named flat
1,5,6 255 11 11 0 false 1,5,6 ff 3 3 2 true
```

## Nested

A nullable formal's type argument, `Cell<Int?>`, and an agnostic one
given a nullable type, `List<Int?>` from `listOf2`, are type arguments
like any other, inside a list and a function type too
(`flat-translation`).

    class Cell<V extends AnyValue?>(public var held: V) {
      public swap(v: V): V { let old = held; held = v; old }
    }
    let cells: List<Cell<Int?>> = [new Cell<Int?>(null), new Cell<Int?>(1)];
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

A nullable formal inside a map's value type, a `@fun` interface's
signature, and a class's interface, each given null and a value.

    let lookup<V extends AnyValue?>(m: Map<String, V>, k: String, fallback: V): V { m.getOr(k, fallback) }
    @fun interface Pick<V extends AnyValue?>(a: V, b: V): V;
    let picked<V extends AnyValue?>(p: Pick<V>, a: V, b: V): V { p(a, b) }
    interface Holder<T> { public get(): T; }
    class C5<W extends Named?>(public w: W) extends Holder<W> {
      public get(): W { w }
    }
    let nameHeld<W extends Named?>(h: Holder<W>): String { h.get()?.name ?? "none" }

    let byKey = new Map<String, String?>([new Pair<String, String?>("a", null), new Pair<String, String?>("b", "x")]);
    let fromA = lookup(byKey, "a", "f");
    let fromB = lookup(byKey, "b", null);
    let fromC = lookup(byKey, "c", "f");
    let firstOf: Pick<String?> = fn (a: String?, b: String?): String? { a ?? b };
    let picked1 = picked(firstOf, null, "y");
    let picked2 = picked(firstOf, "z", null);
    let picked3 = picked<String?>(firstOf, null, null);
    console.log("${fromA} ${fromB} ${fromC} ${picked1} ${picked2} ${picked3}");
    console.log("${nameHeld(new C5<Named?>(null))} ${nameHeld(new C5<Named?>(new Named("w")))} ${nameHeld(new C5(new Named("v")))}");

```log
null x f y z null
none w v
```

A nullable formal bounds an interface's own formal, which a class binds
with a nullable type or with a nullable formal of its own, and a
method's, each checked for null where it's read.

    export interface Source<V extends Named?> {
      public get(): V;
      public put(v: V): String { if (v != null) { v.name } else { "none" } }
    }
    export class Fixed(private held: Named?) extends Source<Named?> {
      public get(): Named? { held }
    }
    export class Passing<W extends Named?>(private held: W) extends Source<W> {
      public get(): W { held }
    }
    class Picker {
      public pick<V extends AnyValue?>(a: V, b: V): V { if (a != null) { a } else { b } }
    }
    let sourceName<V extends Named?>(s: Source<V>): String { s.get()?.name ?? "none" }

    let fixedNone: Source<Named?> = new Fixed(null);
    let fixedA: Source<Named?> = new Fixed(new Named("a"));
    console.log("${sourceName(fixedNone)} ${sourceName(fixedA)} ${fixedNone.put(null)} ${fixedA.put(new Named("b"))}");
    let picker = new Picker();
    console.log("${sourceName(new Passing<Named?>(null))} ${sourceName(new Passing(new Named("c")))} ${picker.pick<Int?>(null, 1) ?? -1} ${picker.pick("d", "e")}");

```log
none a none b
none c 1 d
```

## Upcasts

A non-nullable or nullable formal's null is still null given as a
formal's that it's bounded by, or as an interface's `Titled?`
(`flat-translation`).

    let upFormal<U extends AnyValue, W extends U>(w: W?): U? { w }
    let upNullableFormal<V extends AnyValue?, W extends V>(w: W): V { w }
    let upTitled<W extends Titled, U extends W>(u: U?): Titled? { u }

    let noTitled = upTitled<Crate, Crate>(null);
    let titled = upTitled<Crate, Crate>(new Crate());
    console.log("${upFormal<Int, Int>(null) ?? -1} ${upFormal<Int, Int>(2) ?? -1} ${upNullableFormal<Int?, Int?>(null) ?? -1} ${upNullableFormal<Int?, Int?>(3) ?? -1} ${noTitled == null} ${titled?.title() ?? "-"}");

```log
-1 2 -1 3 true crate
```

## Setters and round trips

An interface's setter given a nullable type, `Slot<Int?>`, takes null
and a value through the interface. A function value passed through a
generic function and back, many times over, still works the same
(`flat-translation`).

    interface Slot<T> {
      public get value(): T;
      public set value(v: T): Void;
    }
    class IntSlot(private var v: Int?) extends Slot<Int?> {
      public get value(): Int? { v }
      public set value(x: Int?): Void { v = x; }
    }
    let slot: Slot<Int?> = new IntSlot(1);
    let nextInt: Int? = if (slot.value == null) { 1 } else { null };
    slot.value = nextInt;
    let slotted = slot.value ?? -1;
    let setSeven(s: Slot<Int?>): Void { s.value = 7; }
    setSeven(slot);

    let same<U extends AnyValue>(f: Mapper<U, U?>): Mapper<U, U?> { f }
    var shout: Mapper<String, String?> = fn (s: String): String? { if (s.isEmpty) { null } else { "${s}!" } };
    for (var i = 0; i < 200000; ++i) { shout = same(shout); }
    console.log("${slotted} ${slot.value ?? -1} ${shout("a") ?? "null"} ${shout("") ?? "null"}");

```log
-1 7 a! null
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
