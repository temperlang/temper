# Generic references

Generic functions and methods as values (RFC 667's F5
`target-typed-values`): each reference takes its type arguments from the
`@fun` interface its place wants, so `identity` where a `Mapper<String,
String>` is wanted is `identity<String>`, and no function value is
itself generic, as hosts' lambdas, delegates, closures, and
`std::function`s can't be. References are kept in lets, a nullable let,
fields, and a list; passed to plain functions and to generic ones, which
solve them with the call (`ns.map(identity)`); returned; converted
between interfaces; given type arguments outright; and solved by a type
parameter of the generic code around them. Generic statics are used as
values and called directly (a class's that isn't generic, as C# and C++
don't call a generic class's statics yet), and instance methods are used
as values, bound to their receivers, from outside their class and by
bare name inside it. A reference whose parameter is wider than the
interface's (`T?` for `Int`) goes through an adapter. Generic results
and fields of role types, as `Mapper<T, T>`, are used at primitive type
arguments, `Int` and `Float64`, which Java's interfaces for them differ
by (`Function<Integer, Integer>` and `IntUnaryOperator`). Roles at `Int`
are also held inside other types (in a list, a map, a generic class's
fields, one assigned, a role's parameter and result), nullable, from a
generic function's nullable result, and read back out: called, passed to
an `Int`-typed role parameter, and looped over. The exported generic
functions keep their generic signatures (C#'s analyzers want an exported
type parameter's name to start with `T`, so the others aren't exported).
The log is what the interpreter gives.

    export let identity<T>(x: T): T { x }
    export let isPresent<T extends AnyValue>(x: T?): Boolean { x != null }
    let pairOf<A, B>(a: A, b: B): Pair<A, B> { new Pair(a, b) }
    export let single<T>(x: T): List<T> { [x] }
    export let nothing<T>(): List<T> { [] }

    @fun interface Same<T>(x: T): T;
    @fun interface IntOp(x: Int): Int;

    class Box<T>(public value: T) {
      public pairWith<U>(other: U): Pair<T, U> { new Pair(value, other) }
      public mapped<R>(f: Mapper<T, R>): Box<R> { new Box(f(value)) }
      public selfMapper(): Mapper<T, T> { identity }
      public pairer<U>(): Mapper<U, Pair<T, U>> { pairWith }
    }

    class Boxes {
      public static wrap<U>(x: U): Box<U> { new Box(x) }
    }

    class Holder(public op: IntOp, public same: Same<String>) {}
    class Twin<T>(public f: Mapper<T, T>) {}

    let apply(f: IntOp, x: Int): Int { f(x) }
    let twice<T>(f: Mapper<T, T>, x: T): T { f(f(x)) }
    let sameOf<T>(): Mapper<T, T> { identity }
    let keepAll<T>(xs: List<T>): List<T> {
      let f: Mapper<T, T> = identity;
      xs.map(f)
    }
    let orLess(f: Mapper<Int, Int>?, x: Int): Int {
      if (f != null) { f(x) } else { -1 }
    }

    let m: Mapper<String, String> = identity;
    let op: IntOp = identity;
    let present: Predicate<Int> = isPresent;
    let pairs2: EntryMapper<String, Int, Pair<String, Int>> = pairOf;
    let one: Mapper<Int, List<Int>> = single;
    let none: Supplier<List<String>> = nothing;
    let explicit: Mapper<Int, Int> = identity<Int>;
    let maybe: Mapper<Int, Int>? = identity;
    console.log("lets ${m("a")} ${op(1)} ${present(2)} ${pairs2("k", 3).key} ${one(4)[0]} ${none().length} ${explicit(5)} ${orLess(maybe, 6)}");

    let holder = new Holder(identity, identity);
    let ops: List<IntOp> = [identity, op];
    console.log("places ${apply(identity, 7)} ${holder.op(8)} ${holder.same("h")} ${ops[0](9)} ${sameOf<Int>()(10)} ${twice(identity, 11)}");

    let ofInt: Mapper<Int, Int> = sameOf<Int>();
    let boxed = new Box(4).selfMapper();
    let twin = new Twin<Int>(ofInt);
    let fromField: Mapper<Int, Int> = twin.f;
    console.log("instantiated ${ofInt(13)} ${boxed(14)} ${twin.f(15)} ${fromField(16)} ${twice(sameOf<Int>(), 17)} ${new Box(2.5).selfMapper()(1.5)}");

    let ns: List<Int> = [1, 2, 3];
    let same = ns.map(identity);
    let kept = keepAll(["x", "y"]);
    let wrapped = ns.map(Boxes.wrap);
    console.log("generic calls ${same.join(",") { (n: Int): String => n.toString() }} ${kept.join(",") { (s: String): String => s }} ${wrapped[2].value}");

    let s: Same<String> = identity;
    let back = Mapper<String, String>(s);
    let direct = Same<Int>(identity);
    let inferred: Same<Boolean> = Same(identity);
    console.log("converted ${back("b")} ${direct(12)} ${inferred(true)}");

    let wrap: Mapper<Int, Box<Int>> = Boxes.wrap;
    let box = new Box("v");
    let pairs: Mapper<Int, Pair<String, Int>> = box.pairWith;
    let pairer = box.pairer<Boolean>();
    console.log("methods ${wrap(13).value} ${Boxes.wrap(14).value} ${pairs(15).key}${pairs(15).value} ${box.pairWith(16).value} ${box.mapped(identity).value} ${box.selfMapper()("w")} ${pairer(true).value}");
    let incr(n: Int): Int { n + 1 }
    let lifted(f: Mapper<Int, Int>, x: Int): Int { f(x) }
    let maybeOf<T>(keep: Boolean): Mapper<T, T>? { if (keep) { identity } else { null } }
    let allOf<T>(): List<Mapper<T, T>> { [identity, identity] }
    class Pack<T>(public fs: List<Mapper<T, T>>, public var last: Mapper<T, T>?) {}
    class Cell<T>(public var value: T) {}
    @fun interface IntLift(f: Mapper<Int, Int>): Int;
    let nestedRoles(): Void {
      let plus: Mapper<Int, Int> = incr;
      let ops: List<Mapper<Int, Int>> = [plus, ofInt, incr];
      let first = ops[0];
      let byName = new Map([new Pair("plus", plus), new Pair("same", ofInt)]);
      let fallback = byName.getOr("none", plus);
      let fromList = allOf<Int>();
      let maybeInt = maybeOf<Int>(true);
      let noneInt = maybeOf<Int>(false);
      let mine: Mapper<Int, Int>? = plus;
      let pack = new Pack<Int>([plus], null);
      pack.last = plus;
      let held = new Box(plus);
      let cell = new Cell(ofInt);
      cell.value = plus;
      let lift: Mapper<Mapper<Int, Int>, Int> = fn (f: Mapper<Int, Int>): Int { f(30) };
      let liftNamed: IntLift = fn (f: Mapper<Int, Int>): Int { f(31) };
      let give: Supplier<Mapper<Int, Int>> = fn (): Mapper<Int, Int> { plus };
      let ones = ops.map(fn (f: Mapper<Int, Int>): Int { f(1) });
      var total = 0;
      for (let f of ops) { total += f(2); }
      console.log("nested ${ops[1](20)} ${first(21)} ${lifted(ops[2], 22)} ${byName.getOr("plus", ofInt)(23)} ${fallback(24)} ${fromList[0](25)}");
      console.log("nested ${orLess(maybeInt, 26)} ${orLess(noneInt, 27)} ${orLess(mine, 28)} ${pack.fs[0](29)} ${orLess(pack.last, 30)} ${held.value(33)} ${lifted(held.value, 34)}");
      console.log("nested ${lift(plus)} ${liftNamed(plus)} ${give()(32)} ${ones.join(",") { (n: Int): String => n.toString() }} ${total} ${cell.value(35)} ${single(plus)[0](40)}");
    }
    nestedRoles();

```log
lets a 1 true k 4 0 5 6
places 7 8 h 9 10 11
instantiated 13 14 15 16 17 1.5
generic calls 1,2,3 x,y 3
converted b 12 true
methods 13 14 v15 16 v w true
nested 20 22 23 24 25 25
nested 26 -1 29 30 31 34 35
nested 31 32 33 2,1,2 8 36 41
```
