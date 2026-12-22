# Nullable generics

A non-nullable type parameter's `T?`, as a result and a method's
result, which is null wherever it's read, where `T` is a value or a
class, and a parameter of type `T` with a default, which takes the
default for null, as a nullable parameter's default does (RFC 684,
"Flat options": a bare `T` may itself be nullable, so it has
neither). The log is what the interpreter gives.

    export let firstOrNull<T extends AnyValue>(ls: List<T>): T? {
      if (ls.isEmpty) { null } else { ls[0] }
    }

    export class Slot<T extends AnyValue>(public value: T) {
      public kept(keep: Boolean): T? {
        if (keep) { value } else { null }
      }
    }

    export class Named(public name: String) {}

    let strings: List<String> = ["a", "b"];
    let noStrings: List<String> = [];
    let ints: List<Int> = [1, 2];
    let a = firstOrNull(strings);
    let b = firstOrNull(noStrings);
    let c = firstOrNull(ints);
    console.log("${a == null} ${b == null} ${c == null}");
    console.log(firstOrNull(["x"]) ?? "none");
    console.log("${firstOrNull(ints.slice(1, 2)) ?? -1} ${firstOrNull([3]) ?? -1}");
    let slot = new Slot<String>("s");
    console.log("${slot.kept(true) == null} ${slot.kept(false) == null}");
    console.log(new Slot<String>("s").kept(true) ?? "none");
    let nameds: List<Named> = [new Named("m")];
    let noNameds: List<Named> = [];
    let n = firstOrNull([new Named("n")]);
    console.log("${firstOrNull(nameds) == null} ${firstOrNull(noNameds) == null} ${n?.name ?? "none"}");
    console.log(firstOrNull(noNameds)?.name ?? "none");

```log
false true false
x
2 3
false true
s
false true n
none
```

A parameter of a non-nullable type parameter's type with a default,
left out, takes the default. (A nullable type parameter's, in
`flat-options`, takes it for a null given too.)

    export let withDefault<T extends AnyValue>(x: T, y: T = x): T { y }

    console.log(withDefault<String>("a", "b"));
    console.log(withDefault("a"));
    console.log("${withDefault<Int>(1)} ${withDefault("c")} ${withDefault(4, 5)}");

```log
b
a
1 c 5
```

A type parameter that only a result's `B?` names, solved as its bound
or given, and `x as T` from a `T?`, which bubbles for null, for a class
and for a value.

    let halfNamed<A, B extends Named>(a: A): Pair<A, B?> { new Pair<A, B?>(a, null) }
    let known<T extends AnyValue>(x: T?): T throws Bubble { x as T }
    let positive(n: Int): Int? { if (n > 0) { n } else { null } }
    let halfThree = halfNamed(3);
    let halfMade = halfNamed<Int, Named>(9);
    console.log("${halfThree.key} ${halfThree.value == null} ${halfMade.value == null}");
    let got = known(halfThree.value) orelse new Named("bubbled");
    let minus = known(positive(0)) orelse -1;
    console.log("${known(new Named("n")).name} ${got.name} ${known<Int>(2)} ${minus}");

```log
3 true true
n bubbled 2 -1
```

## Nested nullables

A non-nullable type parameter's `U?` inside a type argument or function
type, beside a bare `U`, given a value type, a class, and another type
parameter: in a list, a function type, a class's result, a pair, and a
builder. (On C#, any `X?` inside a type argument is `Optional<X>`, so
generic and concrete code agree, and a builder the callee adds to is
the caller's.)

    export let pick<T extends AnyValue>(x: T, ls: List<T?>): T { ls[0] ?? x }
    export let tryMap<T extends AnyValue>(x: T, f: Mapper<T, T?>): T { f(x) ?? x }
    export class Box<T extends AnyValue>(public item: T) {
      public all(): List<T?> { [item, null] }
    }
    export let pairUp<TA, TB extends AnyValue>(a: TA, b: TB): Pair<TA, TB?> { new Pair<TA, TB?>(a, b) }
    export let compact<T extends AnyValue>(ls: List<T?>): List<T> {
      let b = new ListBuilder<T>();
      for (let x of ls) {
        if (x != null) { b.add(x); }
      }
      b.toList()
    }
    export let fill(b: ListBuilder<Int?>): Void {
      b.add(null);
      b.add(7);
    }
    export let total(m: Map<String, Int?>): Int {
      var n = 0;
      m.forEach { (k: String, v: Int?): Void =>
        if (v != null) { n += v; }
      };
      n
    }
    let size<W extends AnyValue>(b: Box<W>): Int { b.all().length }
    let relay<W extends AnyValue>(w: W): W { pick<W>(w, [null]) }

    let someInts: List<Int?> = [null, 2];
    let someStrs: List<String?> = ["a", null];
    console.log("${pick(1, someInts)} ${pick("b", someStrs)} ${relay(6)} ${relay("r")}");
    let halve = fn (i: Int): Int? { if (i % 2 == 0) { i / 2 } else { null } };
    let dropS(s: String): String? { if (s == "s") { null } else { s } }
    console.log("${tryMap(8, halve)} ${tryMap(3, halve)} ${tryMap("s", dropS)} ${tryMap("t") { (s: String): String? => "${s}!" }}");
    let box = new Box<Int>(4);
    let all = box.all();
    console.log("${all.length} ${all[0] ?? -1} ${all[1] ?? -1} ${size(new Box("s"))} ${size(box)}");
    let pair = pairUp(1, "x");
    console.log("${pair.key} ${pair.value ?? "none"} ${pairUp("k", 2).value ?? -1}");
    let built = new ListBuilder<Int?>();
    built.add(1);
    fill(built);
    let counts = new Map<String, Int?>([new Pair<String, Int?>("a", null), new Pair<String, Int?>("b", 3)]);
    let second = built[1] ?? -1;
    let third = built[2] ?? -1;
    let gotA = counts.getOr("a", -1) ?? -2;
    console.log("${compact(someInts).length} ${compact(someStrs)[0]} ${built.length} ${second} ${third} ${compact(built.toList()).length} ${total(counts)} ${gotA}");

```log
1 a 6 r
4 3 s t!
2 4 -1 2 2
1 x 2
1 a 3 -1 7 2 3 -2
```

A class whose interface's type argument is nullable, `Holder<Int?>`,
given where that interface is wanted: as a `let`'s, a parameter's, a
result's, and a list's item, with the class generic, class-bounded, or
not generic, through an interface between, and with a nullable field
for an interface's getter and a method taking a nullable for an
interface's. And an interface with a `T?` in a type argument
implemented by a class with a bare `T` too, which an exported function
takes (each backend's host test implements it too).

    interface Holder<T> {
      public get(): T;
      public name(): String { "h" }
    }
    interface Mid<V> extends Holder<V> {}
    interface Valued<T> {
      public get value(): T;
    }
    interface Sink<T> {
      public put(x: T): Void;
    }
    class Held<U extends AnyValue>(public item: U) extends Holder<U?> {
      public get(): U? { item }
    }
    class Deep<U extends AnyValue>(public item: U) extends Mid<U?> {
      public get(): U? { item }
    }
    class IntBox(public item: Int) extends Holder<Int?> {
      public get(): Int? { item }
    }
    class Shelf<U extends Named>(public item: U) extends Holder<U?> {
      public get(): U? { item }
    }
    class Empty<U extends AnyValue>() extends Holder<U?> {
      public get(): U? { null }
    }
    class IntCell(public value: Int?) extends Valued<Int?> {}
    class IntSink() extends Sink<Int?> {
      public var last: Int? = 0;
      public put(x: Int?): Void { last = x; }
    }
    export interface Pile<T extends AnyValue> {
      public all(): List<T?>;
    }
    export class Labeled<T extends AnyValue>(public top: T, public label: T) extends Pile<T> {
      public all(): List<T?> { [top, null] }
    }
    export let present<T extends AnyValue>(p: Pile<T>): Int { compact(p.all()).length }

    let take(h: Holder<Int?>): Int { h.get() ?? 0 }
    let mk(): Holder<Int?> { new Held<Int>(3) }
    let up<W extends AnyValue>(b: Held<W>): Holder<W?> { b }
    let shown(h: Holder<Int?>): String { "${h.get() ?? -1}" }
    let held: Holder<Int?> = new Held<Int>(1);
    let holders: List<Holder<Int?>> = [new Held<Int>(4), new IntBox(5), new Empty<Int>(), new Deep<Int>(6)];
    let mid: Mid<Int?> = new Deep<Int>(7);
    let deep: Holder<Int?> = new Deep<Int>(8);
    let nine: Holder<Int?> = new Held<Int>(9);
    let fromHeld = held.get() ?? 0;
    let fromMk = mk().get() ?? 0;
    let fromMid = mid.get() ?? 0;
    let fromDeep = deep.get() ?? 0;
    console.log("${fromHeld} ${take(new Held<Int>(2))} ${fromMk} ${holders.join(",", shown)} ${fromMid} ${fromDeep} ${nine.name()}");
    let shelved: Holder<Named?> = new Shelf<Named>(new Named("sh"));
    let upped = up(new Held<String>("w"));
    let valued: Valued<Int?> = new IntCell(null);
    let sink = new IntSink();
    let asSink: Sink<Int?> = sink;
    asSink.put(null);
    let wasNull = sink.last == null;
    asSink.put(5);
    let stack: Pile<Int> = new Labeled<Int>(1, 2);
    let shelf = shelved.get()?.name ?? "none";
    let uppedOr = upped.get() ?? "none";
    let valuedOr = valued.value ?? -1;
    let lastOr = sink.last ?? -1;
    let top = stack.all()[0] ?? -1;
    let below = stack.all()[1] ?? -1;
    console.log("${shelf} ${uppedOr} ${valuedOr} ${wasNull} ${lastOr}");
    console.log("${top} ${below} ${present(stack)}");

```log
1 2 3 4,5,-1,6 7 8 h
sh w -1 true 5
1 -1 1
```

## Function types

A function type's own nullable parameters and result, where generic
code has them as a `T?`: a generic function's result, a generic class's
property, a list of functions, and a function that takes one; a core
role's, `Mapper<Int, Int?>`; and a generic interface with both a `T?`
and an `Int?` of its own. (On C#, an
`X?` that a `@fun` interface writes itself is C#'s own `X?` wherever
the interface is, so a `List<IntMaybe>` is a host's list of
`Func<int, int?>`; one from its type parameters is `Optional<X>` in a
type argument, as generic code has it, so a function value is wrapped
where the two meet.)

    export @fun interface IntMaybe(i: Int): Int?;
    export @fun interface OnMaybe(f: IntMaybe): Int?;
    export let applyOr(x: Int, f: IntMaybe): Int { f(x) ?? -1 }
    export let mapIntOr(x: Int, f: Mapper<Int, Int?>): Int { f(x) ?? -1 }
    export let maker<T extends AnyValue>(x: T, keep: Boolean): Mapper<T, T?> {
      if (keep) { fn (y: T): T? { x } } else { fn (y: T): T? { null } }
    }
    class Holds<T extends AnyValue>(public f: Mapper<T, T?>) {}
    export let applyAll(x: Int, fs: List<IntMaybe>): Int {
      var sum = 0;
      for (let f of fs) { sum += f(x) ?? -1; }
      sum
    }
    export @fun interface Mixed<T extends AnyValue>(x: T?): Int?;
    export let applyMixed<T extends AnyValue>(x: T?, fs: List<Mixed<T>>): Int {
      var sum = 0;
      for (let f of fs) { sum += f(x) ?? -1; }
      sum
    }

    let halveOr(i: Int): Int? { if (i % 2 == 0) { i / 2 } else { null } }
    let keeps = maker<Int>(5, true);
    let drops = maker<Int>(5, false);
    let holdsF = new Holds<Int>(halveOr).f;
    let maybes: List<IntMaybe> = [halveOr, IntMaybe(keeps)];
    let firstMaybe = maybes[0];
    let secondMaybe = maybes[1];
    let onMaybe: OnMaybe = fn (f: IntMaybe): Int? { f(4) };
    let fromHeld6 = holdsF(6) ?? -1;
    let fromHeld7 = holdsF(7) ?? -1;
    let fromFirst = firstMaybe(3) ?? -1;
    let fromSecond = secondMaybe(0) ?? -1;
    let fromOn = onMaybe(halveOr) ?? -1;
    let applied = applyOr(3, halveOr);
    console.log("${applyOr(1, IntMaybe(keeps))} ${applyOr(1, IntMaybe(drops))} ${fromHeld6} ${fromHeld7}");
    console.log("${fromFirst} ${fromSecond} ${fromOn} ${applied} ${mapIntOr(6, halveOr)} ${mapIntOr(5, halveOr)}");
    let sized(s: String?): Int? { if (s == null) { null } else { 1 } }
    let mixeds: List<Mixed<String>> = [sized, fn (s: String?): Int? { null }];
    let firstMixed = mixeds[0];
    console.log("${applyAll(4, maybes)} ${applyAll(3, maybes)} ${applyMixed<String>("a", mixeds)} ${applyMixed<String>(null, mixeds)} ${firstMixed("b") ?? -1}");

```log
5 -1 3 -1
-1 5 2 -1 3 -1
7 4 0 -2 1
```

## Nested function types

Values with nullable and function layers mixed, two to five deep,
through generic code: as a generic function's result and parameter, a
generic class's fields, and list items, with null at each nullable
layer, called through. (On C#, a `@fun` interface's own `X?`s are C#'s
own everywhere, so through generic code these convert only their
outermost nullable layer.) Hosts' tests pass `callOr` a nullable
function value of their own and call what `makeMaybe` gives back.

    export @fun interface MaybeMaker(i: Int): IntMaybe?;
    export @fun interface OnMaybeOr(f: IntMaybe?): Int?;
    let firstOf<U extends AnyValue>(ls: List<U?>): U? { ls[0] }
    let same<U extends AnyValue>(x: U): U { x }
    let callWith<U extends AnyValue>(f: Mapper<U?, Int>, x: U?): Int { f(x) }
    class Pod<U extends AnyValue>(public item: U, public spare: U?) {}

    export let makeMaybe(i: Int): IntMaybe? { if (i > 0) { halveOr } else { null } }
    let onMaybeOr(f: IntMaybe?): Int? { if (f != null) { f(10) } else { null } }
    export let callOr(f: IntMaybe?, x: Int): Int {
      if (f == null) { return -2; }
      f(x) ?? -1
    }
    let makeOr(f: MaybeMaker?, i: Int, x: Int): Int { if (f != null) { callOr(f(i), x) } else { -3 } }
    let onOr(f: OnMaybeOr?, g: IntMaybe?): Int {
      if (f == null) { return -4; }
      f(g) ?? -1
    }
    let callSix(g: IntMaybe?): Int { callOr(g, 6) }
    let makeFour(g: MaybeMaker?): Int { makeOr(g, 1, 4) }

    let m2: IntMaybe? = firstOf<IntMaybe>([halveOr, null]);
    let m2none: IntMaybe? = firstOf<IntMaybe>([null, halveOr]);
    console.log("${callOr(m2, 8)} ${callOr(m2, 5)} ${callOr(m2none, 8)}");
    let m3: MaybeMaker = same<MaybeMaker>(makeMaybe);
    let cell = new Pod<MaybeMaker>(makeMaybe, null);
    let fromCell: MaybeMaker = cell.item;
    let spare: MaybeMaker? = cell.spare;
    console.log("${callOr(m3(1), 6)} ${callOr(m3(1), 5)} ${callOr(m3(0), 6)} ${makeOr(fromCell, 1, 4)} ${makeOr(spare, 1, 4)}");
    let m4: MaybeMaker? = firstOf<MaybeMaker>([makeMaybe, null]);
    let m4none: MaybeMaker? = firstOf<MaybeMaker>([null]);
    console.log("${makeOr(m4, 1, 2)} ${makeOr(m4, 1, 3)} ${makeOr(m4, 0, 2)} ${makeOr(m4none, 1, 2)}");
    let p3: OnMaybeOr = same<OnMaybeOr>(onMaybeOr);
    let p4: OnMaybeOr? = firstOf<OnMaybeOr>([onMaybeOr]);
    console.log("${p3(halveOr) ?? -1} ${p3(null) ?? -1} ${onOr(p4, halveOr)} ${onOr(p4, null)} ${onOr(firstOf<OnMaybeOr>([null]), halveOr)}");
    let w2 = callWith<IntMaybe>(callSix, halveOr);
    let w2none = callWith<IntMaybe>(callSix, null);
    let w4 = callWith<MaybeMaker>(makeFour, makeMaybe);
    let w4none = callWith<MaybeMaker>(makeFour, null);
    console.log("${w2} ${w2none} ${w4} ${w4none}");
    let makers: List<MaybeMaker> = [makeMaybe];
    let ors: List<OnMaybeOr?> = [onMaybeOr, null];
    let maker0 = makers[0];
    console.log("${callOr(maker0(2), 8)} ${makeOr(makers[0], 0, 8)} ${onOr(ors[0], halveOr)} ${onOr(ors[1], halveOr)}");

```log
4 -1 -2
3 -1 -2 2 -3
1 -1 -2 -3
5 -1 5 -1 -4
3 -2 2 -3
4 -2 5 -4
```

The same layers with generic interfaces, whose `X?`s come from their
type parameters, but `OnOr`'s own `Int?`. (On C#, generic code has
those as `Optional<X>`, so a value converts layer by layer: a nullable
one is tested once, and a function is wrapped, its parameters and
result converting at each call.)

    @fun interface Make<T>(i: Int): T;
    @fun interface OnOr<T>(f: T): Int?;
    let mapOr(f: Make<Int?>?, x: Int): Int {
      if (f == null) { return -2; }
      f(x) ?? -1
    }
    let makeMapper(i: Int): Make<Int?>? { if (i > 0) { halveOr } else { null } }
    let makeMapOr(f: Make<Make<Int?>?>?, i: Int, x: Int): Int {
      if (f != null) { mapOr(f(i), x) } else { -3 }
    }
    let onMapper(f: Make<Int?>?): Int? { if (f != null) { f(10) } else { null } }
    let onMapOr(f: OnOr<Make<Int?>?>?, g: Make<Int?>?): Int {
      if (f == null) { return -4; }
      f(g) ?? -1
    }
    let mapSix(g: Make<Int?>?): Int { mapOr(g, 6) }

    let halves: List<Make<Int?>?> = [halveOr, null];
    let nullFirst: List<Make<Int?>?> = [null, halveOr];
    let g2 = firstOf<Make<Int?>>(halves);
    let g2none = firstOf<Make<Int?>>(nullFirst);
    console.log("${mapOr(g2, 8)} ${mapOr(g2, 5)} ${mapOr(g2none, 8)}");
    let makers2: List<Make<Make<Int?>?>?> = [makeMapper, null];
    let g3 = same<Make<Make<Int?>?>>(makeMapper);
    let g4 = firstOf<Make<Make<Int?>?>>(makers2);
    let g4none = firstOf<Make<Make<Int?>?>>([null]);
    console.log("${mapOr(g3(1), 6)} ${mapOr(g3(0), 6)} ${makeMapOr(g4, 1, 2)} ${makeMapOr(g4, 0, 2)} ${makeMapOr(g4none, 1, 2)}");
    let onMappers: List<OnOr<Make<Int?>?>?> = [onMapper];
    let q5 = firstOf<OnOr<Make<Int?>?>>(onMappers);
    let w2m = callWith<Make<Int?>>(mapSix, halveOr);
    let w2mNone = callWith<Make<Int?>>(mapSix, null);
    console.log("${onMapOr(q5, halveOr)} ${onMapOr(q5, null)} ${w2m} ${w2mNone}");

```log
4 -1 -2
3 -2 1 -2 -3
5 -1 3 -2
```

Going in the other way, through each slot that holds a single value,
then read back and called: a builder's `add` and `set`, a map's and a
map builder's values, a generic class's field set, and list items.

    class Perch<U extends AnyValue>(public var held: U?) {}

    let bag = new ListBuilder<IntMaybe?>();
    bag.add(null);
    bag.add(halveOr);
    bag.set(0, makeMaybe(1));
    bag.add(makeMaybe(0));
    let someMaker: MaybeMaker? = makeMaybe;
    let byName = new Map<String, MaybeMaker?>([new Pair<String, MaybeMaker?>("m", someMaker), new Pair<String, MaybeMaker?>("n", null)]);
    let onBuilder = new MapBuilder<String, OnMaybeOr?>();
    onBuilder.set("o", onMaybeOr);
    onBuilder.set("p", null);
    let perch = new Perch<MaybeMaker>(makeMaybe);
    perch.held = null;
    let wasEmpty = makeOr(perch.held, 1, 4);
    perch.held = makeMaybe;
    let bagged = bag.toList();
    console.log("${callOr(bag[0], 6)} ${callOr(bag[1], 7)} ${callOr(bagged[2], 6)} ${bag.length}");
    console.log("${makeOr(byName.getOr("m", null), 1, 2)} ${makeOr(byName.getOr("m", null), 0, 2)} ${makeOr(byName.getOr("n", null), 1, 2)}");
    console.log("${onOr(onBuilder.getOr("o", null), halveOr)} ${onOr(onBuilder.getOr("o", null), null)} ${onOr(onBuilder.getOr("p", null), halveOr)} ${wasEmpty} ${makeOr(perch.held, 1, 8)}");
    let mbag = new ListBuilder<Make<Int?>?>();
    mbag.add(null);
    mbag.add(halveOr);
    mbag.set(0, makeMapper(1));
    let byKey = new Map<String, Make<Int?>?>([new Pair<String, Make<Int?>?>("h", makeMapper(1)), new Pair<String, Make<Int?>?>("n", null)]);
    console.log("${mapOr(mbag[0], 6)} ${mapOr(mbag[1], 7)} ${mbag.length} ${mapOr(byKey.getOr("h", null), 4)} ${mapOr(byKey.getOr("n", null), 4)}");

```log
3 -1 -2 3
1 -2 -3
5 -1 -4 -3 4
3 -1 2 2 -2
```

## Nullable formals

A nullable type formal's values, `V` for `<V extends AnyValue?>`, in a
function and in a class's field, given null and values. Each backend's
host test calls them too, in its own idiom: `V` is its bound without
`?`, made nullable, so an optioning host gives `Option<String>` or
`String?`, not a nested option.

    export let eitherOr<V extends AnyValue?>(a: V, b: V): V {
      if (a != null) { a } else { b }
    }
    export class Cell<V extends AnyValue?>(public var held: V) {}

    let heldNow(c: Cell<String?>): String? { c.held }

    let noString: String? = null;
    let stored = new Cell<String?>(null);
    let wasHeld = stored.held;
    stored.held = "c";
    console.log("${eitherOr(noString, "b")} ${eitherOr("a", "b")} ${eitherOr(noString, noString)} ${wasHeld} ${heldNow(stored)}");

```log
b a null null c
```

## Checks of non-nullable values

A null check of a value of a non-nullable type stays where a host may
pass null for it: an item of a host's list, which Java's `List<Integer>`
and the dynamic hosts can hold, so each backend's host test passes one
where its lists can hold null; and a callback's parameter that its
host's interface boxes, as Java's `Predicate<Integer>` for generic
code's `Predicate<T>`, or a result that its host's interface boxes,
as Java's `Making<Integer>`'s for a `@fun` interface's generic result.
One held as a primitive, as Java's `IntPredicate`'s for `filter`,
can't be null.

    export let firstIsNull(ls: List<Int>): Boolean { ls[0] == null }
    let someOf<T>(ls: List<T>, p: Predicate<T>): Boolean {
      for (var i = 0; i < ls.length; ++i) {
        if (p(ls[i])) { return true; }
      }
      false
    }
    export let anyNull(ls: List<Int>): Boolean {
      someOf(ls, fn (x: Int): Boolean { x == null })
    }
    export let countNulls(ls: List<Int>): Int {
      ls.filter(fn (x: Int): Boolean { x == null }).length
    }
    @fun export interface Making<R>(): R;
    export let madeNull(m: Making<Int>): Boolean { m() == null }

    let some = [3, 1, 2];
    console.log("${firstIsNull(some)} ${anyNull(some)} ${countNulls(some)} ${madeNull(fn (): Int { 1 })}");

```log
false false 0 false
```
