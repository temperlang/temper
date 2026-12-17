# Async turns

An `async` block runs until it finishes or reaches an `await`, and no
other block runs meanwhile, so blocks that share state need no locks
(after Temper PR #532's `async-one-at-a-time` and `async-complete-order`
tests). Completing a promise only queues its waiter, so code after
`complete` runs before the waiter resumes.

Host code uses the library the standard way for each language (each
backend's `host_interop` test): it awaits what `later` returns as its own
language's promise, and loops over what `ticks` returns with its own loop.
`ticks` yields `Empty`, reporting each step through `each`. If `each`
fails, the generator is done.

    export let later(n: Int): Promise<Int> {
      let pb = new PromiseBuilder<Int>();
      async { (): GeneratorResult<Empty> extends GeneratorFn =>
        pb.complete(n * 2);
      }
      pb.promise
    }

    @fun export interface Tick(i: Int): Void;

    let generated<T>(make: Supplier<SafeGenerator<T>>): SafeGenerator<T> { make() }

    export let ticks(n: Int, each: Tick): SafeGenerator<Empty> {
      generated { (): GeneratorResult<Empty> extends GeneratorFn =>
        for (var i = 0; i < n; i += 1) {
          each(i);
          yield;
        }
      }
    }

    let t = ticks(2) { (i: Int): Void => console.log("tick ${i.toString()}"); };
    t.nextSafe();
    t.nextSafe();
    t.nextSafe();

```log
tick 0
tick 1
```

`passing` takes a core role name, a *Predicate*, which host code gives as
its own language's function: a lambda, or a value of the type the name
reaches its language as.

    export let passing(items: List<Int>, test: Predicate<Int>): List<Int> {
      items.filter(test)
    }

    let passed = passing([1, 2, 3]) { (i: Int): Boolean => i != 2 };
    console.log("passing ${passed.length.toString()}");

```log
passing 2
```

More shapes host code calls with its own functions, as each language
writes them: a nullable role, a `Comparator`, a generic `Mapper`, a role
that Temper makes and host code calls, one that may bubble, whose `orelse`
also catches what a host's function throws, as its own failure, and one
of 17 parameters, past C#'s `Func`, which C# declares as a `delegate`
and Rust lays out on many lines.

    export let keptOr(items: List<Int>, test: Predicate<Int>?): List<Int> {
      if (test != null) { items.filter(test) } else { items }
    }
    export let orderedBy(items: List<Int>, order: Comparator<Int>): List<Int> {
      items.sorted(order)
    }
    export let mappedAll<TIn, TOut>(items: List<TIn>, f: Mapper<TIn, TOut>): List<TOut> { items.map(f) }
    export let above(n: Int): Predicate<Int> { fn (i) { i > n } }
    export @fun interface Risky(n: Int): Int throws Odd;
    export let guarded(f: Risky, n: Int): Int { f(n) orelse -1 }
    export @fun interface Wide(a1: Int, a2: Int, a3: Int, a4: Int, a5: Int, a6: Int, a7: Int, a8: Int, a9: Int, a10: Int, a11: Int, a12: Int, a13: Int, a14: Int, a15: Int, a16: Int, a17: Int): Int;
    export let wideSum: Wide = fn (a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17) {
      a1 + a2 + a3 + a4 + a5 + a6 + a7 + a8 + a9 + a10 + a11 + a12 + a13 + a14 + a15 + a16 + a17
    };
    export let wideApplied(f: Wide): Int { f(1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17) }

    let risky: Risky = fn (n: Int): Int throws Odd { if (n > 0) { n * 2 } else { throw new Odd(n) } };
    let down = orderedBy([2, 3, 1]) { (a: Int, b: Int): Int => b - a };
    let tagged = mappedAll([1, 2]) { (i: Int): String => "#${i.toString()}" };
    console.log("shapes ${keptOr([1, 2, 3], null).length.toString()} ${keptOr([1, 2, 3], above(1)).length.toString()} ${down[0].toString()} ${tagged[1]} ${guarded(risky, 0).toString()} ${guarded(risky, 4).toString()} ${wideApplied(wideSum).toString()}");

```log
shapes 3 2 3 #2 -1 8 153
```

An exported function, method, or constructor whose parameter is a role
that can't fail takes a plain function where errors are results (Rust,
C++): one that returns its value, or nothing, as `eachOf`'s `Consumer`
does, so host code passes its own without wrapping its results. Temper
code passes them as before, values of the role and functions by name
too.

    export let eachOf(items: List<Int>, f: Consumer<Int>): Void { items.forEach(f) }
    export class Scaled(public factor: Int, public adjust: Mapper<Int, Int>) {
      public applied(f: Mapper<Int, Int>): Int {
        let a = adjust;
        a(f(factor))
      }
    }
    @fun interface Filtering(items: List<Int>, test: Predicate<Int>): List<Int>;
    let filteredBy(f: Filtering, test: Predicate<Int>): List<Int> { f([1, 2, 3], test) }

    let big: Predicate<Int> = above(1);
    var total = 0;
    eachOf(filteredBy(passing, big)) { (i: Int): Void => total += i; };
    let scaled = new Scaled(3, fn (n: Int): Int { n + 1 });
    console.log("plain ${scaled.applied(fn (n: Int): Int { n * 2 }).toString()} ${total.toString()}");

```log
plain 7 5
```

Generators also yield values, lazily: `fibonacci` never ends, so its
callers take what they need, and `collatz` gets its start as its
literal's parameter and yields from a loop that it leaves early. Host
code loops over both with its own language's loop.

    let startedAt<T>(start: Int, make: Mapper<Int, SafeGenerator<T>>): SafeGenerator<T> {
      make(start)
    }

    export let fibonacci(): SafeGenerator<Int> {
      generated { (): GeneratorResult<Int> extends GeneratorFn =>
        var a = 0;
        var b = 1;
        while (true) {
          yield a;
          let next = a + b;
          a = b;
          b = next;
        }
      }
    }

    export let collatz(start: Int): SafeGenerator<Int> {
      startedAt(start) { (first: Int): GeneratorResult<Int> extends GeneratorFn =>
        var n = first;
        while (true) {
          yield n;
          if (n == 1) {
            break;
          }
          if (n % 2 == 0) {
            n = n / 2;
          } else {
            n = 3 * n + 1;
          }
        }
      }
    }

`take` steps a generator by `nextSafe`, whose result is a `ValueResult`
until the generator is done. Taking part of `fibonacci` leaves the rest
for later.

    let take(g: SafeGenerator<Int>, n: Int): List<Int> {
      let taken = new ListBuilder<Int>();
      while (taken.length < n) {
        let r = g.nextSafe();
        if (r is ValueResult<Int>) {
          taken.add(r.value);
        } else {
          break;
        }
      }
      taken.toList()
    }

    let shown(ints: List<Int>): String {
      ints.join(" ") { (i: Int): String => i.toString() }
    }

    console.log("fibonacci ${shown(take(fibonacci(), 10))}");
    console.log("collatz ${shown(take(collatz(6), 100))}");
    let fib = fibonacci();
    take(fib, 5);
    console.log("then ${shown(take(fib, 3))}");

```log
fibonacci 0 1 1 2 3 5 8 13 21 34
collatz 6 3 10 5 16 8 4 2 1
then 5 8 13
```

    class Counter {
      public var n: Int = 0;
      public bump(tag: String, times: Int): Void {
        console.log("${tag} start");
        for (var i = 0; i < times; ++i) {
          let before = n;
          n = before + 1;
        }
        console.log("${tag} done n=${n.toString()}");
      }
    }

    let c = new Counter();
    let gateA = new PromiseBuilder<Int>();
    let gateB = new PromiseBuilder<Int>();

Each of two blocks reads and writes the shared counter many times with no
`await` between, awaits its own gate, and does it again. A third block
opens the gates. Run in parallel, the blocks would interleave their
`start` lines and end below 40000.

    async { (): GeneratorResult<Empty> extends GeneratorFn =>
      c.bump("A", 10000);
      let k = await gateA.promise orelse -1;
      c.bump("A${k.toString()}", 10000);
    }
    async { (): GeneratorResult<Empty> extends GeneratorFn =>
      c.bump("B", 10000);
      let k = await gateB.promise orelse -1;
      c.bump("B${k.toString()}", 10000);
    }
    async { (): GeneratorResult<Empty> extends GeneratorFn =>
      console.log("opener: calling complete");
      gateA.complete(1);
      gateB.complete(2);
      console.log("opener: complete returned");
    }

```log
A start
A done n=10000
B start
B done n=20000
opener: calling complete
opener: complete returned
A1 start
A1 done n=30000
B2 start
B2 done n=40000
```

`halve` throws `Odd` for an odd number, which host code catches by its
own type: an exception class in Python, Java, C#, and JavaScript, an
`Expected`'s error in C++, a table `error` raises in Lua, and an `Err`
in Rust.

    export sealed interface HalveError extends Error {}
    export class Odd(public n: Int) extends HalveError {}

    export let halve(n: Int): Int throws Odd {
      if (n % 2 != 0) { throw new Odd(n) }
      n / 2
    }
