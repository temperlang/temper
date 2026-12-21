# Functions

Function values, loops, extensions, and the ways each backend writes
them, a section at a time. Each section's log is what the interpreter
gives.

Closures and `@fun` values: a counter that writes a captured `var`, a
`@fun` interface passed and returned, a static method's reference, and
core's list members that take functions (`map`, `filter`, `join`, and
`sorted` with a comparator).

    @fun interface Counter(): Int;
    @fun interface IntOp(x: Int): Int;

    let makeCounter(start: Int): Counter {
      var count = start;
      fn (): Int {
        count += 1;
        count
      }
    }

    let twice(f: IntOp): IntOp {
      fn (x: Int): Int { f(f(x)) }
    }

    let applyTo(f: IntOp, x: Int): Int { f(x) }

    let addOne(x: Int): Int { x + 1 }

    class Scaler {
      public static triple(x: Int): Int { x * 3 }
    }

    class Button(public label: String, public onPress: Counter) {
      public press(): String { "${label} ${onPress()}" }
    }

    let counter = makeCounter(10);
    counter();
    console.log("count ${counter()}");
    let other = makeCounter(0);
    console.log("other ${other()} count ${counter()}");
    let addTwo = twice(addOne);
    console.log("twice ${addTwo(5)} ${applyTo(addOne, 1)}");
    console.log("triple ${applyTo(Scaler.triple, 4)} ${twice(Scaler.triple)(2)}");
    let ns: List<Int> = [5, 2, 8, 1, 4];
    let doubled = ns.map { (n: Int): Int => n * 2 };
    let big = doubled.filter { (n: Int): Boolean => n > 4 };
    console.log(big.join(", ") { (n: Int): String => n.toString() });
    let order = ns.sorted { (a: Int, b: Int): Int => a - b };
    console.log(order.join(" ") { (n: Int): String => "${n}" });
    var total = 0;
    ns.forEach { (n: Int): Void => total += n; };
    console.log("total ${total}");

```log
count 12
other 1 count 13
twice 7 2
triple 12 18
10, 16, 8
1 2 4 5 8
total 20
```

A closure stored in a class's field, and closures made in a loop, each
capturing that time round's `let`, in a function and in a generator,
which is stepped once past its end.

    let button = new Button("hits", makeCounter(0));
    button.press();
    console.log(button.press());
    let makers = new ListBuilder<Counter>();
    for (var i = 0; i < 3; i += 1) {
      let k = i * 10;
      makers.add(fn (): Int { k });
    }
    console.log(makers.join(" ") { (c: Counter): String => "${c()}" });
    let drive(steps: Int, body: Supplier<SafeGenerator<Empty>>): Void {
      let g = body();
      for (var s = 0; s < steps; s += 1) { g.nextSafe(); }
    }
    drive(5) { (): GeneratorResult<Empty> extends GeneratorFn =>
      let fs = new ListBuilder<Counter>();
      for (var i = 0; i < 3; i += 1) {
        let j = i * 10;
        fs.add(fn (): Int { j });
        yield;
        fs.add(fn (): Int { j + 1 });
      }
      console.log(fs.join(" ") { (c: Counter): String => "${c()}" });
      yield;
    }

```log
hits 2
0 10 20
0 1 10 11 20 21
```

Loops: `continue` in a `for … of`, and a `for` whose second declaration
reads the first.

    let sumFrom(xs: List<Int>, least: Int): Int {
      var sum = 0;
      for (let x of xs) {
        if (x < least) { continue; }
        sum += x;
      }
      sum
    }
    let doubles(s: String): Int {
      var n = 0;
      let end = s.end;
      for (var i = String.begin, prev = i; i < end; i = s.next(i)) {
        if (prev < i && s[prev] == s[i]) { n += 1; }
        prev = i;
      }
      n
    }
    console.log("sum ${sumFrom(ns, 4)} doubles ${doubles("bookkeeper")}");

```log
sum 17 doubles 3
```

A local function that calls itself, in a block that's a `let`'s value
and in one that's a function's.

    let climb(x: Int): Int {
      var d = when (x) {
        0 -> do {
          let down(n: Int): Int { if (n <= x) { 0 } else { down(n - 1) + 1 } }
          down(3)
        }
        else -> return -1;
      };
      d += 1;
      when (d) {
        4 -> do {
          let top = d + 1;
          let up(n: Int): Int { if (n >= top) { n } else { up(n + 1) } }
          up(d)
        }
        else -> d
      }
    }
    console.log("climb ${climb(0)} ${climb(1)}");

```log
climb 5 -1
```

Local functions that outlive the call that made them: two that call
each other, kept by the closure returned; a closure that one of them
returns, which calls the other; and a method's, kept by its closure;
each assigning what it captures (C++ once captured them by reference,
reaching into the dead call's frame, which AddressSanitizer checks).

    let parity(limit: Int): IntOp {
      var calls = 0;
      let isEven(n: Int): Boolean { calls += 1; n == 0 || isOdd(n - 1) }
      let isOdd(n: Int): Boolean { n != 0 && isEven(n - 1) }
      fn (n: Int): Int { if (n <= limit && isEven(n)) { calls } else { -calls } }
    }
    let escaping(seed: Int): Counter {
      var v = seed;
      let ping(n: Int): Counter {
        if (n <= 0) { fn (): Int { v += 1; pong(v) } } else { ping(n - 1) }
      }
      let pong(k: Int): Int { v += 1; k * 2 }
      ping(3)
    }
    class Countdown(public var left: Int) {
      public stepper(): Counter {
        let down(n: Int): Int { if (n <= 0) { left } else { left -= 1; down(n - 1) } }
        fn (): Int { down(2) }
      }
    }
    let even = parity(10);
    let esc = escaping(4);
    esc();
    let step = new Countdown(9).stepper();
    step();
    console.log("escaped ${even(4)} ${even(3)} ${esc()} ${step()}");

```log
escaped 3 -5 14 5
```

A nullable `@fun` value held in a local and called after a null check.

    class Gate() {
      public var check: IntOp? = null;
      public allows(n: Int): Boolean {
        let c = check;
        c == null || c(n) > 0
      }
      public passed(n: Int): Int {
        let c = check;
        if (c != null) { c(n) } else { n }
      }
    }
    let gate = new Gate();
    console.log("gate ${gate.allows(0)} ${gate.passed(4)}");
    gate.check = fn (x: Int): Int { x - 1 };
    console.log("gate ${gate.allows(1)} ${gate.allows(2)} ${gate.passed(4)}");

```log
gate true 4
gate false true 3
```

Instance extensions, functions marked `@extension("name")` that
`x.name(…)` calls with `x` first: of a builtin type, a generic one, a
nullable one, and a class, whose own method of that name wins where its
parameters fit.

    @extension("isPalindrome")
    let stringIsPalindrome(s: String): Boolean {
      var i = String.begin;
      var j = s.end;
      while (i < j) {
        j = s.prev(j);
        if (s[i] != s[j]) { return false }
        i = s.next(i);
      }
      return true
    }
    @extension("orZero") let intOrZero(n: Int?): Int { n ?? 0 }
    @extension("firstOr")
    let listFirstOr<T>(ls: List<T>, d: T): T {
      if (ls.isEmpty) { d } else { ls[0] }
    }
    @extension("padded")
    let stringPadded(s: String, n: Int, fill: String = "."): String {
      var out = s;
      for (var i = 0; i < n; ++i) { out = "${out}${fill}" }
      out
    }
    @extension("passed")
    let gatePassed(g: Gate, s: String): String { "${s} ${g.allows(1)}" }
    let none: Int? = if (gate.allows(0)) { 3 } else { null };
    console.log("${"step on no pets".isPalindrome()} ${"steps".isPalindrome()}");
    console.log("${none.orZero()} ${[4, 5].firstOr(0)} ${["x"].firstOr("-")}");
    console.log("${"ab".padded(2)} ${"ab".padded(1, "*")}");
    console.log("${gate.passed(4)} ${gate.passed("gate")}");

```log
true false
0 4 x
ab.. ab*
3 gate false
```

Calls with explicit type arguments, of core's generic list and map
extensions (`map<String>`, `reduceFrom<String>`, `toListWith<String>`)
and of a library's own, given the type parameters its receiver doesn't
name, as a method's, or all of them, as a function's.

    let tags = ns.map<String> { (n: Int): String => "<${n}>" };
    let digits = ns.reduceFrom<String>("") { (s: String, n: Int): String => "${s}${n}" };
    let named = new Map([new Pair("a", 1), new Pair("b", 2)]);
    let entries = named.toListWith<String> { (k: String, v: Int): String => "${k}=${v}" };
    console.log("${tags[0]}${tags[4]} ${digits} ${entries.join(",") { (e: String): String => e }}");
    @extension("firstThrough")
    let listFirstThrough<T, O>(ls: List<T>, f: Mapper<T, O>): O { f(ls[0]) }
    let hashed = [3].firstThrough<String> { (n: Int): String => "#${n}" };
    let bumped = [3].firstThrough<Int, Int> { (n: Int): Int => n + 1 };
    console.log("${hashed} ${bumped} ${[4, 5].firstOr<Int>(0)}");

```log
<5><4> 52814 a=1,b=2
#3 4 4
```

Conversions, `Step(f)`, between `@fun` interfaces of the same shape,
from a reference, and of a generic one, its type arguments wanted or
given.

    @fun interface Step(n: Int): Int;
    @fun interface Mapping<A, B>(a: A): B;
    let viaStep = Step(addTwo);
    let backToOp = IntOp(viaStep);
    let stepRef = Step(addOne);
    let mapping: Mapping<Int, Int> = Mapping(stepRef);
    let explicit = Mapping<Int, Int>(viaStep);
    console.log("converted ${viaStep(1)} ${backToOp(2)} ${applyTo(IntOp(stepRef), 4)} ${mapping(5)} ${explicit(6)}");

```log
converted 3 4 5 6 8
```

Core's role names as parameters' types, each value passed on to core's
member that takes it, which hosts with their own functional types (Java,
C#) adapt where a helper's differs, and one converted from and back to a
`Comparator`, which C# names apart from its other function types; and
adapters, where a reference or a value only fits a `@fun` interface,
taking a wider parameter (`Int?` for `Int`) or giving a narrower result
(`Int` for `Int?`).

    let kept(xs: List<Int>, keep: Predicate<Int>): List<Int> { xs.filter(keep) }
    let ordered(xs: List<Int>, order: Comparator<Int>): List<Int> { xs.sorted(order) }
    let summed(xs: List<Int>, add: Accumulator<Int, Int>): Int { xs.reduceFrom(0, add) }
    let shown(m: Map<String, Int>, show: EntryMapper<String, Int, String>): List<String> {
      m.toListWith(show)
    }
    let visited(m: Map<String, Int>, see: EntryConsumer<String, Int>): Void { m.forEach(see) }
    let odd = kept(ns) { (n: Int): Boolean => n % 2 == 1 };
    let down = ordered(ns) { (a: Int, b: Int): Int => b - a };
    let sum = summed(ns) { (a: Int, n: Int): Int => a + n };
    let pairs = shown(named) { (k: String, v: Int): String => "${k}${v}" };
    @fun interface IntOrder(a: Int, b: Int): Int;
    let backwards(a: Int, b: Int): Int { b - a }
    let reversed: Comparator<Int> = backwards;
    let viaOrder = IntOrder(reversed);
    let back = ordered(ns, Comparator<Int>(viaOrder));
    @fun interface MaybeInt(n: Int): Int?;
    let orZero(n: Int?): Int { n ?? 0 }
    let widened: IntOp = orZero;
    let maybeRef: MaybeInt = addOne;
    let maybeVal = MaybeInt(widened);
    var seen = "";
    visited(named) { (k: String, v: Int): Void => seen = "${seen}${k}"; };
    console.log("roles ${odd.join(",") { (n: Int): String => n.toString() }} ${down[0]} ${sum} ${pairs.join(",") { (e: String): String => e }} ${seen} ${viaOrder(1, 2)} ${back[0]}");
    let orLess(m: MaybeInt, n: Int): Int { m(n) ?? -1 }
    console.log("adapted ${widened(4)} ${orLess(maybeRef, 1)} ${orLess(maybeVal, 2)}");

```log
roles 5,1 8 20 a1,b2 ab 1 8
adapted 4 2 2
```

Role names of primitive types (`Mapper<Float64, Float64>`,
`Predicate<Float64>`, `Supplier<Boolean>`, `EntryConsumer<String, Int>`,
…), which Java gives the JDK's primitive interfaces, such as
`DoubleUnaryOperator`: called, passed to core's members, to a generic
`Mapper<T, T>`, and converted to a `@fun` interface, and held in a list,
nullable, and as an optional parameter's default; a function literal as
`??`'s right operand, in a result, an argument, and a list of a role;
and a list of function literals.

    let scaleAll(xs: List<Float64>, f: Mapper<Float64, Float64>): List<Float64> { xs.map(f) }
    let sizeAll(xs: List<String>, f: Mapper<String, Int>): List<Int> { xs.map(f) }
    let nameAll(xs: List<Int>, f: Mapper<Int, String>): List<String> { xs.map(f) }
    let halveAll(xs: List<Int>, f: Mapper<Int, Float64>): List<Float64> { xs.map(f) }
    let mapTwice<T>(f: Mapper<T, T>, x: T): T { f(f(x)) }
    let scaler(k: Float64): Mapper<Float64, Float64> { fn (x: Float64): Float64 { x * k } }
    let bumpWith(n: Int, f: Mapper<Int, Int> = addOne): Int { f(n) }
    let orNever(maybe: Predicate<Float64>?): Predicate<Float64> {
      maybe ?? fn (x: Float64): Boolean { false }
    }
    let primitiveRoles(): Void {
      let incr: Mapper<Int, Int> = addOne;
      let doubleIt = scaler(2.0);
      let wide: Mapper<Int64, Int64> = fn (n: Int64): Int64 { n * 3i64 };
      let tiny: Predicate<Float64> = fn (x: Float64): Boolean { x < 1.0 };
      let three: Supplier<Int> = fn (): Int { 3 };
      let half: Supplier<Float64> = fn (): Float64 { 0.5 };
      let yes: Supplier<Boolean> = fn (): Boolean { true };
      var tally = 0;
      let count: Consumer<Int> = fn (n: Int): Void { tally += n; };
      let times: Accumulator<Float64, Float64> = fn (a: Float64, x: Float64): Float64 { a * x };
      let keyed: EntryMapper<String, Int, Int> = fn (k: String, v: Int): Int { v * 10 };
      var notes = "";
      let note: EntryConsumer<String, Int> = fn (k: String, v: Int): Void { notes = "${notes}${k}${v}"; };
      let floats = [0.5, 1.5, 2.0];
      ns.forEach(count);
      named.forEach(note);
      let scaled = scaleAll(floats, doubleIt);
      let sizes = sizeAll(["ab", "c"]) { (s: String): Int => if (s == "c") { 1 } else { 2 } };
      let names = nameAll([1, 2]) { (n: Int): String => "n${n}" };
      let halves = halveAll([1, 3], fn (n: Int): Float64 { n.toFloat64() * 0.5 });
      console.log("primitive ${scaled[2]} ${sizes[0]} ${names[1]} ${halves[1]} ${mapTwice(incr, 3)} ${mapTwice(doubleIt, 1.5)} ${applyTo(IntOp(incr), 1)} ${wide(2i64)}");
      console.log("primitive ${floats.filter(tiny).length} ${three()} ${half()} ${yes()} ${tally} ${floats.reduceFrom(1.0, times)} ${named.toListWith(keyed)[1]} ${notes}");
      let scalers: List<Mapper<Float64, Float64>> = [doubleIt, scaler(3.0)];
      let maybeTiny: Predicate<Float64>? = tiny;
      let tinyAgain = orNever(maybeTiny);
      let kept = floats.filter(maybeTiny ?? fn (x: Float64): Boolean { true });
      console.log("held ${scalers[1](2.0)} ${scaleAll(floats, scalers[0])[1]} ${bumpWith(1)} ${bumpWith(2, incr)} ${tinyAgain(0.5)} ${floats.filter(tinyAgain).length} ${orNever(null)(0.5)} ${kept.length}");
      let checks: List<Predicate<Float64>> = [maybeTiny ?? fn (x: Float64): Boolean { true }, tiny];
      let bumps: List<Mapper<Int, Int>> = [fn (x: Int): Int { x + 1 }];
      console.log("listed ${checks[0](0.5)} ${floats.filter(checks[1]).length} ${bumps[0](2)}");
    }
    primitiveRoles();

```log
primitive 4.0 2 n2 1.5 5 6.0 2 6
primitive 1 3 0.5 true 20 1.5 20 a1b2
held 6.0 3.0 2 3 true 1 false 1
listed true 1 3
```

Module-level function values: literals in typed `let`s (an untyped
parameter's literal, a typed one, a `Consumer<Int>`), and a nullable one
called after a null check; and `p.apply(x)`, which is `p(x)` (F2
`only-apply`): of a library's interface, of core's roles at primitive
types (which Java calls as `test`, `applyAsInt`, `accept`, `apply`, and
`compare`), of a generic role, and of a narrowed nullable.

    @fun interface Pred(x: Int): Boolean;
    let positive: Pred = fn (x) { x > 0 };
    let doubler: IntOp = fn (x: Int): Int { x * 2 };
    var consumed = 0;
    let consume: Consumer<Int> = fn (n) { consumed += n; };
    let maybeDouble: IntOp? = if (positive(1)) { doubler } else { null };
    if (maybeDouble != null) {
      console.log("module ${positive(2)} ${doubler(3)} ${maybeDouble(4)} ${maybeDouble.apply(5)}");
    }
    consume(1);
    consume.apply(2);
    let shownAs: Mapper<Int, String> = fn (n) { "n${n}" };
    let plusOne: Mapper<Int, Int> = addOne;
    let cmp: Comparator<Int> = fn (a, b) { a - b };
    let applied<T>(f: Mapper<T, T>, x: T): T { f.apply(x) }
    let tinyOrNot(p: Predicate<Float64>?): Boolean {
      if (p != null) { p.apply(0.5) } else { false }
    }
    console.log("applied ${positive.apply(-1)} ${doubler.apply(6)} ${consumed} ${shownAs.apply(7)} ${applied(plusOne, 8)} ${plusOne.apply(9)} ${cmp.apply(1, 2)} ${tinyOrNot(fn (x: Float64): Boolean { x < 1.0 })}");

```log
module true 6 8 10
applied false 12 3 n7 9 10 -1 true
```

Method references bind their receivers early (F5 `target-typed-values`):
a module `var` reassigned later by a function, a local `var` reassigned,
and a receiver with a side effect, made once.

    class Tally(public n: Int) { public get(): Int { n } }
    var tallyNow = new Tally(1);
    let boundEarly: Counter = tallyNow.get;
    let retally(): Void { tallyNow = new Tally(2); }
    var tallies = 0;
    let nextTally(): Tally { tallies += 1; new Tally(tallies * 10) }
    let fromNext: Counter = nextTally().get;
    let boundLocal(): String {
      var t = new Tally(3);
      let g: Counter = t.get;
      t = new Tally(4);
      "${g()} ${t.get()}"
    }
    retally();
    console.log("bound ${boundEarly()} ${tallyNow.get()} ${boundLocal()} ${tallies} ${fromNext()} ${fromNext()} ${tallies}");

```log
bound 1 2 3 4 1 10 10 1
```

Untyped `let`s of function literals declare functions as `let f(…)` does
(F6 `literals-in-lets`): exported, called before their declaration
(hoisted), recursive by name, at module level and in a function, and
passed by reference where a `@fun` interface is wanted.

    let earlyFactorial = factorialOf(5);
    export let halfOf = fn (x: Int): Int { x / 2 };
    let factorialOf = fn (n: Int): Int { if (n <= 1) { 1 } else { n * factorialOf(n - 1) } };
    let untypedLocal(): Int {
      let thrice = fn (x: Int): Int { x * 3 };
      let countDown = fn (n: Int): Int { if (n <= 0) { 0 } else { countDown(n - 1) + 2 } };
      thrice(2) + applyTo(thrice, 3) + countDown(2)
    }
    console.log("declared ${earlyFactorial} ${halfOf(9)} ${applyTo(halfOf, 7)} ${twice(factorialOf)(3)} ${untypedLocal()}");

```log
declared 120 4 3 720 19
```

A generic call's result type solved from a literal's body (F5
`target-typed-values`), and a literal typed by a call's explicit type
arguments.

    let solvedShown = [1, 22].map { n => n.toString() };
    let solvedLocal(): Int {
      let doubled = [1, 2, 3].map { n => n * 2 };
      doubled[2]
    }
    let marked = [3, 4].map<String> { x => "${x}!" };
    console.log("solved ${solvedShown[1]} ${solvedLocal()} ${marked[0]}");

```log
solved 22 6 3!
```

Typed `let`s whose literals call themselves by the `let`'s name, at
module level (one, and two calling each other, which Java reads through
their class) and in functions (capturing a local, of a role, and passing
itself on), which hosts write as local functions.

    let selfCalled: Predicate<Int> = fn (n) { n <= 0 || !selfCalled(n - 1) };
    let evenAtTop: Predicate<Int> = fn (n) { n == 0 || oddAtTop(n - 1) };
    let oddAtTop: Predicate<Int> = fn (n) { n != 0 && evenAtTop(n - 1) };
    let selfReferring(): String {
      let step = 2;
      let evenly: Predicate<Int> = fn (n) { n == 0 || n > 0 && evenly(n - step) };
      let sizes: Mapper<Int, String> = fn (n) { if (n <= 0) { "." } else { "${n}${sizes(n - 1)}" } };
      let passed: IntOp = fn (x) { if (x <= 1) { x } else { applyTo(passed, x - 2) } };
      "${evenly(6)} ${evenly(3)} ${sizes(3)} ${passed(7)}"
    }
    console.log("itself ${selfCalled(4)} ${selfCalled(3)} ${evenAtTop(4)} ${oddAtTop(3)} ${selfReferring()}");

```log
itself true false true true true false 321. 1
```

Conversions of an `if` whose branches are literals, at module level and
in a function, and of a nullable role's value `??` a literal; and a
generic call's bare type parameter solved from the type wanted, for a
literal and a reference.

    @fun interface IntCheck(n: Int): Boolean;
    let checkOf(maybe: Predicate<Int>?): IntCheck { IntCheck(maybe ?? fn (n) { n > 5 }) }
    let picked = IntCheck(if (checkOf(null)(6)) { fn (n: Int): Boolean { n < 0 } } else { fn (n) { n > 0 } });
    let same<T>(x: T): T { x }
    let sameLiteral: IntOp = same(fn (x) { x + 2 });
    let sameRef: IntOp = same(addOne);
    let pickedHere(c: Boolean): Boolean {
      let held = IntCheck(if (c) { fn (n: Int): Boolean { n < 0 } } else { fn (n) { n > 0 } });
      held(-1)
    }
    console.log("branches ${checkOf(null)(6)} ${checkOf(selfCalled)(3)} ${picked(-1)} ${sameLiteral(1)} ${sameRef(1)} ${pickedHere(false)}");

```log
branches true false true 3 2 false
```

Local functions in a method that read its instance's field and call its
methods: a typed literal that calls itself, also passed on as a value; a
declared local function; and two that call each other, one with a
literal of its own that calls a method.

    class Climber(public limit: Int) {
      public scaled(x: Int): Int { x * limit }
      public evens(): String {
        let descend: Mapper<Int, Int> = fn (n) { if (n <= limit) { 0 } else { descend(n - 2) + 1 } };
        "${descend(10)} ${[5, 7].map(descend).join(",") { (n: Int): String => n.toString() }}"
      }
      public odds(from: Int): Int {
        let ascend(n: Int): Int { if (n >= limit) { n } else { ascend(n + 2) } }
        ascend(from)
      }
      public ping(k: Int): Int {
        let pinged(j: Int): Int { if (j <= 0) { limit } else { ponged(j - 1) } }
        let ponged(j: Int): Int { pinged(j - 1) + [1].map { (x: Int): Int => scaled(x) }[0] }
        pinged(k)
      }
    }
    let climber = new Climber(3);
    console.log("this ${climber.evens()} ${climber.odds(1)} ${climber.ping(3)}");

```log
this 4 1,2 3 9
```

A literal for a `Void` `apply` drops its last value where that does
nothing (an operator's, a comparison's, a getter's), and runs it where it
calls something: in an operator's operand, after `&&`, and in an `if`.

    var voided = 0;
    let bumpedBy(n: Int): Int { voided += n; n }
    let pureLast: Consumer<Int> = fn (n) { voided += n; n * 2 };
    let compared: Consumer<String> = fn (s) { s == "" };
    let emptyKey: EntryConsumer<String, Int> = fn (k, v) { k.isEmpty };
    let calledLast: Consumer<Int> = fn (n) { bumpedBy(n) * 2 };
    let shortCut: Consumer<Int> = fn (n) { n > 0 && bumpedBy(n) > 0 };
    let branchedLast: Consumer<Int> = fn (n) { if (n > 0) { bumpedBy(n) } else { 0 } };
    pureLast(1);
    compared("x");
    emptyKey("", 1);
    calledLast(10);
    shortCut(-1);
    shortCut(100);
    branchedLast(1000);
    [1, 2].forEach { n => n + 1 };
    [20000, 0].forEach { n => bumpedBy(n) + 1 };
    console.log("voided ${voided}");

```log
voided 21111
```

A `@fun` value is an `AnyValue`, alone, nullable, and in a list and a
map, though no `is` or `as` gets it back (F1 `only-fun-interfaces`), as
a nullable `Int` is too.

    let anyPositive: AnyValue = positive;
    let mixed: List<AnyValue> = [positive, 1, "two", doubler];
    let anyMap = new Map<String, AnyValue>([new Pair("p", anyPositive)]);
    let maybeAny: AnyValue? = maybeDouble;
    let maybeInt: Int? = if (positive(2)) { 3 } else { null };
    let maybeAnyInt: AnyValue? = maybeInt;
    console.log("any ${mixed.length} ${anyMap.length} ${maybeAny != null} ${maybeAnyInt != null}");

```log
any 4 1 true true
```

Generic `@fun` interfaces whose `apply` takes their type parameters out
of order, doesn't use one, which hosts can't infer from a call's
arguments, or bounds one.

    interface Named { public get name(): String; }
    class Dog(public name: String) extends Named {}
    @fun interface Flip<A, B>(b: B): A;
    @fun interface Tagged<T>(x: Int): Int;
    @fun interface Namer<T extends Named>(x: T): String;
    let flipped(f: Flip<Int, String>): Int { f("abc") }
    let tagged<T>(t: Tagged<T>): Int { t(1) }
    let nameWith<T extends Named>(n: Namer<T>, x: T): String { "${n(x)}/${x.name}" }
    class TagBox() {
      public run<T>(t: Tagged<T>): Int { t(2) }
    }
    let flip: Flip<Int, String> = fn (s) { if (s == "abc") { 3 } else { 0 } };
    let tag: Tagged<Boolean> = fn (x) { x + 1 };
    let namer: Namer<Dog> = fn (d) { "<${d.name}>" };
    let shownInt = Flip<String, Int>(fn (i) { i.toString() });
    console.log("shapes ${flipped(flip)} ${tagged(tag)} ${tagged<String>(fn (x) { x * 5 })} ${new TagBox().run(tag)} ${nameWith(namer, new Dog("rex"))} ${shownInt(5)}");

```log
shapes 3 2 5 3 <rex>/rex 5
```

Every row of Java's primitive specializations (the RFC's table): each
called, called with `apply`, and passed to core's member that takes it;
and a nullable role's value `??` a literal, where Java has no primitive
helper.

    let specialized(): Void {
      let longs: List<Int64> = [1i64, 2i64, 3i64];
      let halves: List<Float64> = [0.5, 1.5];
      let counts: List<Int> = [3, 1, 2];
      let byFloat = new Map([new Pair("a", 1.5), new Pair("b", 2.5)]);
      let byLong = new Map([new Pair("a", 1i64)]);
      let byInt = new Map([new Pair(1, 2)]);
      let addD: Accumulator<Float64, Float64> = fn (a, x) { a + x };
      let addI: Accumulator<Int, Int> = fn (a, x) { a + x };
      let addL: Accumulator<Int64, Int64> = fn (a, x) { a + x };
      let downL: Comparator<Int64> = fn (a, b) { if (a < b) { 1 } else if (a > b) { -1 } else { 0 } };
      console.log("accumulated ${halves.reduceFrom(1.0, addD)} ${counts.reduceFrom(0, addI)} ${longs.reduce(addL)} ${addD(1.0, 2.0)} ${addI.apply(1, 2)} ${addL(1i64, 2i64)} ${longs.sorted(downL)[0]} ${downL.apply(1i64, 2i64)}");
      var sunk = "";
      let sinkD: Consumer<Float64> = fn (x) { sunk = "${sunk} d${x}"; };
      let sinkI: Consumer<Int> = fn (x) { sunk = "${sunk} i${x}"; };
      let sinkL: Consumer<Int64> = fn (x) { sunk = "${sunk} l${x}"; };
      let seeD: EntryConsumer<String, Float64> = fn (k, v) { sunk = "${sunk} ${k}${v}"; };
      let seeI: EntryConsumer<Int, Int> = fn (k, v) { sunk = "${sunk} ${k}:${v}"; };
      let seeL: EntryConsumer<String, Int64> = fn (k, v) { sunk = "${sunk} ${k}${v}"; };
      halves.forEach(sinkD);
      counts.forEach(sinkI);
      longs.forEach(sinkL);
      byFloat.forEach(seeD);
      byInt.forEach(seeI);
      byLong.forEach(seeL);
      sinkD(9.5);
      sinkI.apply(9);
      sinkL(9i64);
      seeD.apply("z", 0.5);
      seeI(7, 8);
      seeL.apply("y", 4i64);
      console.log("consumed${sunk}");
      let mixD: EntryMapper<Float64, Float64, Float64> = fn (k, v) { k * v };
      let mixI: EntryMapper<Int, Int, Int> = fn (k, v) { k + v };
      let mixL: EntryMapper<Int64, Int64, Int64> = fn (k, v) { k - v };
      let toD: EntryMapper<String, Float64, Float64> = fn (k, v) { v * 2.0 };
      let toI: EntryMapper<String, Int64, Int> = fn (k, v) { 7 };
      let toL: EntryMapper<String, Int64, Int64> = fn (k, v) { v + 1i64 };
      console.log("entries ${mixD(2.0, 1.5)} ${mixI.apply(1, 2)} ${mixL(5i64, 2i64)} ${byInt.toListWith(mixI)[0]} ${byFloat.toListWith(toD)[1]} ${byLong.toListWith(toI)[0]} ${byLong.toListWith(toL)[0]} ${toD.apply("k", 1.0)} ${toI("k", 1i64)} ${toL.apply("k", 1i64)}");
      let mDD: Mapper<Float64, Float64> = fn (x) { x * 2.0 };
      let mDI: Mapper<Float64, Int> = fn (x) { if (x > 1.0) { 1 } else { 0 } };
      let mDL: Mapper<Float64, Int64> = fn (x) { 2i64 };
      let mID: Mapper<Int, Float64> = fn (x) { x.toFloat64() * 0.25 };
      let mII: Mapper<Int, Int> = fn (x) { x * 10 };
      let mIL: Mapper<Int, Int64> = fn (x) { x.toInt64() };
      let mLD: Mapper<Int64, Float64> = fn (x) { 0.25 };
      let mLI: Mapper<Int64, Int> = fn (x) { 4 };
      let mLL: Mapper<Int64, Int64> = fn (x) { x * 3i64 };
      let mDO: Mapper<Float64, String> = fn (x) { "d${x}" };
      let mIO: Mapper<Int, String> = fn (x) { "i${x}" };
      let mLO: Mapper<Int64, String> = fn (x) { "l${x}" };
      let mOD: Mapper<String, Float64> = fn (s) { 1.0 };
      let mOI: Mapper<String, Int> = fn (s) { 5 };
      let mOL: Mapper<String, Int64> = fn (s) { 9i64 };
      console.log("mapped ${halves.map(mDD)[1]} ${halves.map(mDI)[1]} ${halves.map(mDL)[0]} ${counts.map(mID)[0]} ${counts.map(mII)[1]} ${counts.map(mIL)[2]} ${longs.map(mLD)[0]} ${longs.map(mLI)[0]} ${longs.map(mLL)[2]}");
      console.log("mapped ${halves.map(mDO)[0]} ${counts.map(mIO)[0]} ${longs.map(mLO)[0]} ${["s"].map(mOD)[0]} ${["s"].map(mOI)[0]} ${["s"].map(mOL)[0]}");
      console.log("mapped ${mDD(1.0)} ${mDI.apply(0.5)} ${mDL(0.5)} ${mID.apply(2)} ${mII(2)} ${mIL.apply(2)} ${mLD(1i64)} ${mLI.apply(1i64)} ${mLL(2i64)} ${mDO.apply(1.5)} ${mIO(2)} ${mLO.apply(3i64)} ${mOD("s")} ${mOI.apply("s")} ${mOL("s")}");
      let pD: Predicate<Float64> = fn (x) { x < 1.0 };
      let pI: Predicate<Int> = fn (x) { x > 1 };
      let pL: Predicate<Int64> = fn (n) { n > 1i64 };
      let sB: Supplier<Boolean> = fn () { true };
      let sD: Supplier<Float64> = fn () { 0.5 };
      let sI: Supplier<Int> = fn () { 3 };
      let sL: Supplier<Int64> = fn () { 7i64 };
      let maybeL: Predicate<Int64>? = pL;
      let noL: Predicate<Int64>? = null;
      console.log("tested ${halves.filter(pD).length} ${counts.filter(pI).length} ${longs.filter(pL).length} ${pD(0.5)} ${pI.apply(1)} ${pL(2i64)} ${sB()} ${sD.apply()} ${sI()} ${sL.apply()} ${longs.filter(maybeL ?? fn (n) { true }).length} ${longs.filter(noL ?? fn (n) { true }).length}");
    }
    specialized();

```log
accumulated 3.0 6 6 3.0 3 3 3 1
consumed d0.5 d1.5 i3 i1 i2 l1 l2 l3 a1.5 b2.5 1:2 a1 d9.5 i9 l9 z0.5 7:8 y4
entries 3.0 3 3 3 5.0 7 2 2.0 7 2
mapped 3.0 1 2 0.75 10 2 0.25 4 9
mapped d0.5 i3 l1 1.0 5 9
mapped 2.0 0 2 0.5 20 2 0.25 4 6 d1.5 i2 l3 1.0 5 9
tested 1 2 2 true false true true 0.5 3 7 2 3
```
