# Errors

Code with errors still translates and runs: each error panics where it
runs (tmpl's `Error`), and everything else runs as written. Code that's
only ill-typed runs on as written on the interpreter and dynamically
typed backends, as in Kotlin's interpreter, and panics there on
statically typed ones, whose compilers would reject it.

    export let good(x: Int): Int { x + 1 }

A value that doesn't fit its place (a type-only error), an undeclared
name, a misspelled member and method, and the wrong number of
arguments:

    let mismatched(x: Int): Int { let s: String = x; 1 }
    let undeclared(): Int { missing(1) }
    let misspelled(s: String): Int { s.lenght }
    let misspelledMethod(s: String): Int { s.lengthy() }
    let wrongArity(): Int { good(1, 2) }

An undeclared type leaves the declaration usable, its type unknown:

    let unknownType(x: Nope): Int { 1 }

A missing bracket stays local, so what follows still parses:

    let unclosed(x: Int: Int { x * 2 }
    let afterUnclosed(x: Int): Int { x * 3 }

A missing operator is one error, and `part` is still declared, with
`cents`'s type, so only its `let` fails, where it runs:

    let dropped(cents: Int): String {
      let part = cents  100;
      "${part.toString()}"
    }

A method with an error panics, but not its class's others:

    class Box(public value: Int) {
      public get(): Int { value }
      public bad(): String { value }
    }

    let box = new Box(3);
    console.log("${good(1)} ${unknownType(1)} ${afterUnclosed(2)} ${box.get()}");

A type-only error runs on where ill-typed code runs, and panics
elsewhere; an undeclared name panics everywhere:

    console.log("${mismatched(1)}");
    console.log("${undeclared()}");

```log interp js lua py
2 1 6 3
1
```

```log cpp csharp java rust
2 1 6 3
```
