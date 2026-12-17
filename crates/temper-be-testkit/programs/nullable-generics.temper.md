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
builder. (On C#, any `X?` inside a type argument or function type is
`Optional<X>`, so generic and concrete code agree, and a builder the
callee adds to is the caller's.)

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
implemented by a class with a bare `T` too.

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
    console.log("${top} ${below}");

```log
1 2 3 4,5,-1,6 7 8 h
sh w -1 true 5
1 -1
```
