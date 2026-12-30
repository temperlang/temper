# Blocks

Blocks that each backend may write as their statements or must keep
(`temper_tmpl::blocks`), and locals set after they're declared. Blocks
written `do { … }` are explicit scopes, which every backend that writes
blocks keeps where they declare a local, so Rust and C++ free it where
the block ends: a local that shadows a module-level function called
after the block, sibling blocks that each declare `x`, an `Int` then a
`String` (Python, which has no blocks, names the second `x2`), and
`doubled`, whose name is its function's alone. The block a `for` loop
makes for its `i`, and a `do` block declaring nothing, join their
parent, but for the `for` loop's in Lua, which keeps any block declaring
a local. A `for` loop whose initializer declares anything but `Int`s,
like `held`'s `for … of` over a call's list and its `for` over a
`ListBuilder`, keeps its block in C++ and Rust, which free the list and
the builder where their loops end, and joins its parent in C#, Java,
and JS, whose runtimes find where values die; `held`'s nested loops
`continue` and `break` the outer one from within both kept blocks. A local declared without
a value is set by every branch of an
`if … else if … else`, and one is set again after, which Rust writes as
`let x: T = if …`, `mut` only for the second; one is set by one branch
only, the other logging, and one is read in the branch that sets it,
which stay `let d; if …`. (Rust doesn't yet translate a captured local
declared without a value: its `functional.rs` checks one says so.) The
log is what the interpreter gives.

    let helper(): Int { 1 }

    let shadowed(): Int {
      var t = 0;
      do {
        let helper = 5;
        t += helper;
      }
      t + helper()
    }

    let redeclared(): String {
      var s = "";
      do {
        let x = 1;
        s = "${s}${x + 1}";
      }
      do {
        let x = "a";
        s = "${s}${x}b";
      }
      s
    }

    let scoped(n: Int): Int {
      var t = 0;
      do {
        let doubled = n * 2;
        t += doubled;
      }
      for (var i = 0; i < n; ++i) {
        t += i;
      }
      do {
        t += 1;
      }
      t
    }

    let counts(): List<Int> { [1, 2, 3] }

    let held(): Int {
      var t = 0;
      for (let c of counts()) {
        t += c;
      }
      for (let b = new ListBuilder<Int>(); b.length < 3; b.add(t)) {
        t += 1;
      }
      outer: for (let c of counts()) {
        for (let d of counts()) {
          if (d > c) { continue outer; }
          if (c == 3) { break outer; }
          t += d;
        }
      }
      t
    }

    let chain(n: Int): Int {
      let d: Int;
      if (n == 0) {
        d = 10;
      } else if (n == 1) {
        d = 11;
      } else {
        d = 12;
      }
      d + n
    }

    let again(n: Int): Int {
      var d: Int;
      if (n > 0) { d = n; } else { d = -n; }
      d += 1;
      d
    }

    let partial(n: Int): Int {
      var total = 0;
      var d: Int;
      if (n > 0) {
        d = n;
        total += d;
      } else {
        console.log("none");
      }
      total
    }

    let unset(n: Int): Int {
      let d: Int;
      if (n > 0) {
        d = n * 2;
      } else {
        console.log("unset");
      }
      n
    }

    console.log("shadowed ${shadowed()}");
    console.log("redeclared ${redeclared()}");
    console.log("scoped ${scoped(3)}");
    console.log("held ${held()}");
    console.log("chain ${chain(0)} ${chain(1)} ${chain(2)}");
    console.log("again ${again(2)} ${again(-3)}");
    console.log("partial ${partial(2)} ${partial(0)}");
    console.log("unset ${unset(3)} ${unset(0)}");

```log
shadowed 6
redeclared 2ab
scoped 10
held 13
chain 10 12 14
again 3 4
none
partial 2 0
unset
unset 3 0
```
