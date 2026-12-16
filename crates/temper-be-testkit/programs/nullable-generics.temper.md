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
