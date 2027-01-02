# Modules

A library of nine modules: this one, `helpers`, and `helpers/deep`,
which `helpers` imports too, and which run in that order, each after
those it imports; `core`, whose C# namespace would hide the runtime's
class `Core`; `client`, which imports this one, as a library's tests
may, so this one can't run it first; and `machine`, which uses
`state`'s classes, a function of `parts/regex`, and std's regex
module. C# namespaces would hide those classes there (`State` is a
namespace too, and `Parts` one above `parts/regex`'s), and both regex
modules' classes of functions are `RegexGlobal`. This module's own
`Engine` shares its name with `state`'s, which C++ keeps apart. The
ninth, `garage`, imports all of `state` with `let { ... }`, but
declares its own sealed `Engine` in a file read after it and imports
`core`'s `Ratio` as `Parts`: its explicit names beat the wildcard's.

Imports name functions, a `let`, and a `var`, which an import copies
when it runs, as the interpreter and Kotlin's backends read it, so
later writes don't show here; an alias, which lets a module declare
its own name as another module exports; and an instance extension,
which `n.doubled()` calls.

    let { twice as double, bump, calls, intDoubled } = import("./helpers");
    let { greet } = import("./helpers/deep");
    let { share } = import("./core");
    let { describe } = import("./machine");

    class Engine(public name: String) {}

This module's `base` is its own, and not exported; the helpers' is
imported as `helperBase`.

    let { base as helperBase } = import("./helpers");
    let base = 1;

    export let sum(n: Int): Int {
      double(n) + helperBase + base
    }

    console.log(greet("modules"));
    console.log("sum ${sum(3).toString()}");
    console.log("share ${share(7, 2).toString()} ${21.doubled()}");
    console.log("${new Engine("own").name}, ${describe()}");
    bump();
    bump();
    console.log("calls ${calls.toString()}");

```log
hello, helpers from deep
hello, modules from deep
sum 17
share 3 42
own, state 1 engine 4 parts 5
calls 0
```

    console.log("calls now ${bump().toString()}");

```log
calls now 3
```

`helpers`' `@fun` interface `Rule` types a local here and its
`applied`'s parameter there.

    let { Rule, applied } = import("./helpers");

    export let ruled(n: Int): Int {
      let rule: Rule = fn (x: Int): Int { x + 3 };
      applied(rule, n)
    }

    console.log("ruled ${ruled(4).toString()}");

```log
ruled 7
```

`core`'s `Ratio` has an `@operator("==")` method, which `==` calls
here too, with a nullable side or not.

    let { Ratio, ratioOf } = import("./core");
    let half = new Ratio(1, 2);
    console.log("${half == new Ratio(2, 4)} ${ratioOf(3, 6) == half} ${half != ratioOf(1, 0)}");

```log
true true true
```

A spread of `state`'s `@data` classes, which Rust builds by their
constructors, as their structs are private to `state`, and C++ copies.
Host code copies them too (be-java's and be-js's `tests/host`).

    let { Spot, Tag, Both } = import("./state");
    let moved = { ...new Spot(1, 2), y: 5 };
    let tag = { ...new Tag("t"), size: 3 };
    let both: Both<String?> = { ...new Both<String?>(null, "b"), second: "c" };
    let names = "${tag.name ?? "-"} ${both.first ?? "-"} ${both.second ?? "-"}";
    console.log("spot ${moved.x} ${moved.y} ${names} ${tag.with(1)}");

```log
spot 1 5 t - c 4
```

`garage`'s `Engine` and `Parts` are its own and `core`'s, though it
imports all of `state`'s exports too.

    let { garage } = import("./garage");
    console.log(garage());

```log
diesel 2 parts 2 state 3
```

`parts/regex`'s `Wheel` calls functions of both modules named `regex`, its
own and std's, whose Java classes of functions are both `RegexGlobal`.

    let { Wheel } = import("./parts/regex");
    console.log("${new Wheel().spokes()}");

```log
5
```
