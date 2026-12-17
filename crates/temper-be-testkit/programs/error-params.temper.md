# Error parameters

Functions generic over their callbacks' error types, as RFC 164 has
them:

- The error type is an ordinary type parameter, written here with its
  bound, `E extends Error`, which may be left out where `E` follows
  `throws`.
- A callback that can't fail makes `E` `Never<Error>`, and calls with
  it need no `try`; nothing writes one there.
- A `@fun interface` takes `E` as any other type parameter, as core's
  `Mapper<T, R, E>`, used here, does.
- Two callbacks of one function share one `E`, the join of what they
  fail with.
- Generic code passes `E` on; a handler of it is a compile error for
  now, as hosts that erase `E` can't check it.
- A generic class's constructor may throw its `E`, solved per `new`.

What every section uses:

    sealed interface ErrorParamsError extends Error {}
    class Missing(public key: String) extends ErrorParamsError {}

    let find(key: String): Int throws Missing {
      if (key == "one") { return 1; }
      if (key == "two") { return 2; }
      throw new Missing(key);
    }

    let mapAll<T, R, E extends Error>(xs: List<T>, f: Mapper<T, R, E>): List<R> throws E {
      let out = new ListBuilder<R>();
      for (let x of xs) { out.add(try f(x)); }
      out.toList()
    }

## Callbacks that can't fail

`E` is `Never<Error>`, so the call needs no `try` or handler, and
neither does a call of a `Mapper` declared that way:

    let doubled = mapAll([1, 2, 3], fn (n: Int): Int { n * 2 });
    let safe: Mapper<Int, Int, Never<Error>> = fn (n: Int): Int { n + 1 };
    console.log("${doubled.join(",") { n => n.toString() }} ${safe(1)}");

```log
2,4,6 2
```

## Callbacks that can

`E` is the callback's error type, which the call passes on or
handles, from a function literal or a function's name:

    let found(keys: List<String>): List<Int> throws Missing {
      try mapAll(keys, fn (k: String): Int throws Missing { try find(k) })
    }

    let shown(keys: List<String>): String {
      let ns = found(keys) catch (e) { return "missing ${e.key}"; };
      ns.join(",") { n => n.toString() }
    }

    let named = mapAll(["two", "one"], find) orelse [];
    console.log("${shown(["one", "two"])} ${shown(["one", "six", "ten"])} ${named.length}");

```log
1,2 missing six 2
```

## Where a failing callback is wanted

A function that can't fail fits where one that may is wanted:

    let applied(f: Mapper<Int, Int, Missing>, n: Int): Int throws Missing { try f(n) }
    let six = applied(fn (n: Int): Int { n * 3 }, 2) orelse -1;
    console.log(six.toString());

```log
6
```

## Two callbacks

Two callbacks share `E`: one that can't fail fits beside one that may,
and `E` is the one that may's:

    let both<E extends Error>(a: Mapper<String, Int, E>, b: Mapper<String, Int, E>, key: String): Int throws E {
      try a(key) + try b(key)
    }

    let twelve = both(find, fn (k: String): Int { 10 }, "two") orelse -1;
    let lost = both(find, find, "six") catch (e) { console.log("lost ${e.key}"); -1 };
    console.log("${twelve} ${lost}");

```log
lost six
12 -1
```

## Two callbacks that fail differently

Their errors' join is `E`, the sealed type both are under:

    class Unknown(public word: String) extends ErrorParamsError {}

    let word(key: String): Int throws Unknown {
      if (key == "ten") { return 10; }
      throw new Unknown(key);
    }

    let either(key: String): String {
      let n = both(find, word, key) catch (e) {
        return when (e) {
          is Missing -> "no ${e.key}";
          is Unknown -> "unknown ${e.word}";
        };
      };
      n.toString()
    }
    console.log("${either("one")} ${either("ten")}");

```log
unknown one no ten
```

## Core's functions that take callbacks

Core's `Listed` and `Mapped` functions that take callbacks fail as their
callbacks do, and can't where those can't:

    let parts(keys: List<String>): String throws Missing {
      let found = try keys.filter { k => try find(k) > 1 };
      let total = try keys.reduceFrom(0) { n, k => n + try find(k) };
      "${found.join(",") { k => k }} ${total} ${try keys.join("+") { k => try find(k).toString() }}"
    }
    console.log(parts(["one", "two"]) orelse "?");
    console.log(parts(["one", "six"]) catch (e) { "missing ${e.key}" });
    console.log([3, 1, 2].sorted { a, b => a - b }.join(",") { n => n.toString() });

```log
two 3 1+2
missing six
1,2,3
```

The others fail alike: each passes on its callback's first error,
having run it on what came before:

    let ks = ["one", "two", "six"];
    let reduced(): String throws Missing { try ks.reduce { a, b => if (try find(b) > 0) { "${a}${b}" } else { a } } }
    let sortedByKey(): List<String> throws Missing { try ks.sorted { a, b => try find(a) - try find(b) } }
    let sortedHere(): Void throws Missing {
      let b = new ListBuilder<String>();
      b.addAll(ks);
      try b.sort { x, y => try find(y) - try find(x) }
    }
    let each(): Void throws Missing { try ks.forEach { k => console.log("each ${try find(k)}"); } }
    let codes(): Void throws Missing {
      try "ox".forEach { c => console.log("code ${try find(if (c == char'o') { "one" } else { "six" })}"); }
    }
    let m = new Map([new Pair("one", 1), new Pair("six", 2)]);
    let entries(): Void throws Missing {
      m.forEach { k, v => console.log("entry ${k} ${v}"); }
      try m.forEach { k, v => console.log("entry ${try find(k)} ${v}"); }
    }
    let listed(): List<Int> throws Missing { try m.toListWith { k, v => try find(k) + v } }
    let built(): ListBuilder<Int> throws Missing { try m.toListBuilderWith { k, v => try find(k) + v } }
    let safeBuilt = m.toListBuilderWith { k, v => v * 10 };
    safeBuilt.add(30);
    console.log("${reduced() orelse "r"} ${sortedByKey().length orelse -1}");
    sortedHere() orelse console.log("sort failed");
    each() orelse console.log("each failed");
    codes() orelse console.log("codes failed");
    entries() orelse console.log("entries failed");
    console.log("${listed().length orelse -2} ${built().length orelse -3} ${safeBuilt.join(",") { n => n.toString() }}");

```log
r -1
sort failed
each 1
each 2
each failed
code 1
codes failed
entry one 1
entry six 2
entry 1 1
entries failed
-2 -3 10,20,30
```

## A generic class's constructor

A constructor may throw its class's error parameter, which each `new`
solves as a generic function's call does: `Never<Error>` from a
callback that can't fail, so the `new` can't either:

    class Holder<E> {
      public n: Int;
      public constructor(f: Mapper<String, Int, E>, key: String): Void throws E {
        n = try f(key);
      }
    }

    let held = new Holder<Never<Error>>(fn (k: String): Int { 4 }, "four");
    let holding(key: String): Holder<Missing> throws Missing { try new Holder(find, key) }
    let heldTwo = holding("two") catch (e) { null };
    let heldSix = holding("six") catch (e) { console.log("missing ${e.key}"); null };
    console.log("${held.n} ${heldTwo?.n ?? -1} ${heldSix?.n ?? -1}");

```log
missing six
4 2 -1
```

## Function values passed on

A `@fun` interface's value goes where core's functions take a callback,
and generic code passes its own callbacks on, to its functions and to
core's:

    let mapTwice<T, E extends Error>(xs: List<T>, f: Mapper<T, T, E>): List<T> throws E {
      let once = try mapAll(xs, f);
      try once.map(f)
    }

    let upToTwo(n: Int): Int throws Missing {
      if (n > 2) { throw new Missing(n.toString()); }
      n + 1
    }

    let bumped = [1, 2].map(safe);
    let twice = mapTwice([1, 2], safe);
    let failed = mapTwice([1, 2], upToTwo) catch (e) { console.log("missing ${e.key}"); [] };
    console.log("${bumped.join(",") { n => n.toString() }} ${twice.join(",") { n => n.toString() }} ${failed.length}");

```log
missing 3
2,3 3,4 0
```

## Lists and builders of callbacks

A list of an interface's values whose `E` is `Never<Error>` goes to
generic code over `E`, and so does a builder that it adds to and the
caller reads after, so hosts whose error parameters are generic (Rust,
C++) write such a value one way wherever it is. A conversion to an
interface without `E`, and back, adapts it; so does one to a core
role, passed to core's function or kept first:

    @fun interface Step<E extends Error>(x: Int): Int throws E;
    @fun interface PlainStep(x: Int): Int;

    let runSteps<E extends Error>(steps: List<Step<E>>, x: Int): Int throws E {
      var t = 0;
      for (let s of steps) { t += try s(x); }
      t
    }

    let addStep<E extends Error>(steps: ListBuilder<Step<E>>, f: Step<E>): Void {
      steps.add(f);
    }

    let applyPlain(f: PlainStep, x: Int): Int { f(x) }

    let plusOne(n: Int): Int { n + 1 }
    let stepList: List<Step<Never<Error>>> = [plusOne, fn (n: Int): Int { n * 2 }];
    let stepBuilder = new ListBuilder<Step<Never<Error>>>();
    stepBuilder.add(plusOne);
    addStep(stepBuilder, fn (n: Int): Int { n * 10 });
    console.log("steps ${runSteps(stepList, 3)} ${runSteps(stepBuilder.toList(), 1)} ${stepBuilder.length}");

    let failingSteps = new ListBuilder<Step<Missing>>();
    addStep(failingSteps, fn (n: Int): Int throws Missing { try find("three") + n });
    let stepsFailed = runSteps(failingSteps.toList(), 0) catch (e) { console.log("missing ${e.key}"); -1 };

    let firstPlain = PlainStep(stepBuilder[0]);
    let backToStep = Step<Never<Error>>(firstPlain);
    let asMapper = Mapper<Int, Int>(firstPlain);
    let mappedOnce = [1, 2].map(Mapper<Int, Int>(firstPlain));
    let mappedKept = [3].map(asMapper);
    let mapperPlain = PlainStep(asMapper);
    console.log("converted ${firstPlain(1)} ${applyPlain(firstPlain, 2)} ${backToStep(3)} ${runSteps([backToStep, Step(firstPlain)], 0)} ${stepsFailed}");
    console.log("mapped ${mappedOnce.join(",") { n => n.toString() }} ${mappedKept[0]} ${applyPlain(mapperPlain, 5)}");

```log
steps 10 12 2
missing three
converted 2 3 4 2 -1
mapped 2,3 4 6
```

## std's regex replace

std's `Regex.replace` fails as its callback does: the first error
passes out, with no result, and the callback isn't called again. One
whose callback can't fail, a literal or a function by name, needs no
handler:

    let { Match } = import("std/regex");

    let keyed(text: String): String throws Missing {
      try /[a-z]+/.replace(text) { m =>
        console.log("seen ${m.full.value}");
        try find(m.full.value).toString()
      }
    }

    let allKeyed = keyed("one+two") orelse "?";
    let noneKeyed = keyed("one+six+ten") catch (e) { "missing ${e.key}" };
    let bracketed(m: Match): String { "<${m.full.value}>" }
    let plain = /o/.replace("two") { m => "0" };
    console.log("${allKeyed} ${noneKeyed} ${plain} ${/w/.replace("two", bracketed)}");

```log
seen one
seen two
seen one
seen six
1+2 missing six tw0 t<w>o
```
