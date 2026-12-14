# Local edges

What's particular to Rust's locals: one whose value an `if` chain
gives, with a branch that returns instead, declared with that value
(`let d = if … { … } else { return -1; };`), as clippy's
`needless_late_init` wants, rather than assigned in each branch; one
that's assigned again after, so `mut`, whose branch logs first; and
one an `if` nested in a branch assigns. Then such a local that's the
function's value right after its `if`, so the `if` is (`sign`), a null
check as the `if` (`orNone`), or with a branch that returns (`orZero`),
a long chain whose last branch holds an `if` (`pick`), an inner local
of the same name that isn't it (`shadowed`), and ones that stay assigned in branches: not set on every
path (`partial`), read in a branch (`reads`), set before a branch ends
(`thenAssign`), or set again in a loop (`looped`). And assignments of a
value to itself, which aren't written, but for an index's, whose index
expressions still run, and a top-level `var`'s. The log is what the
interpreter gives.

    let digitValue(cp: Int): Int {
      let digit = if (cp >= char'a') {
        cp - char'a' + 10
      } else if (cp >= char'0') {
        cp - char'0'
      } else {
        return -1;
      };
      digit * 2
    }

    let bumped(b: Boolean): Int {
      var n: Int;
      if (b) {
        n = 1;
      } else {
        console.log("zero");
        n = 0;
      }
      n += 1;
      n
    }

    let nested(a: Boolean, b: Boolean): String {
      let s: String;
      if (a) {
        if (b) { s = "ab"; } else { s = "a"; }
      } else {
        s = "-";
      }
      "[${s}]"
    }

    let sign(n: Int): Int {
      let s: Int;
      if (n > 0) {
        s = 1;
      } else {
        console.log("non-positive");
        return -1;
      }
      s
    }

    let orNone(n: String?): String {
      let s: String;
      if (n == null) { s = "none"; } else { s = n; }
      s
    }

    let orZero(n: Int?): Int {
      let s: Int;
      if (n != null) { s = n; } else { return 0; }
      s
    }

    let pick(n: Int): String {
      let s: String;
      if (n == 0) {
        s = "zero";
      } else if (n == 1) {
        console.log("one!");
        s = "one";
      } else {
        console.log("many");
        if (n > 5) { s = "big"; } else { s = "small"; }
      }
      s
    }

    let shadowed(b: Boolean): Void {
      var s: Int;
      if (b) { s = 1; } else { var s = 5; s = 7; }
    }

    let partial(b: Boolean): Void {
      var s: String;
      if (b) { s = "x"; } else { console.log("no"); }
    }

    let tick(s: String): Int { console.log(s); 0 }

    let reads(b: Boolean): Int {
      var s: Int;
      if (b) { s = 1; } else { s = 2; s = s + 10; }
      s
    }

    let thenAssign(b: Boolean): Int {
      var s: Int;
      if (b) {
        s = 1;
      } else {
        s = tick("x");
        console.log("after");
      }
      s
    }

    let looped(b: Boolean): Int {
      var x: Int;
      if (b) { x = 1; } else { x = 2; }
      while (x < 5) { x += 1; }
      x
    }

    let selfs(): Void {
      var a = 1;
      a = a;
      var b = a + 1;
      a = b;
      b = b;
      let l = new ListBuilder<Int>();
      l.add(10);
      l[tick("i1")] = l[tick("i2")];
      console.log("${a} ${b} ${l[0]}");
    }

    var m = 1;
    m = m;
    let getM(): Int { m }

    console.log("${digitValue(char'7')} ${digitValue(char'c')} ${digitValue(char' ')}");
    console.log("${bumped(true)} ${bumped(false)}");
    console.log("${nested(true, true)} ${nested(true, false)} ${nested(false, true)}");

    console.log("${sign(5)} ${sign(-5)}");
    console.log("${orNone(null)}${orNone("v")}");
    console.log("${orZero(null)} ${orZero(4)}");
    console.log("${pick(0)} ${pick(1)} ${pick(3)} ${pick(9)}");
    shadowed(true);
    shadowed(false);
    partial(true);
    partial(false);
    console.log("${reads(true)} ${reads(false)} ${thenAssign(false)}");
    console.log("${looped(true)} ${looped(false)}");
    selfs();
    console.log(getM().toString());

```log
14 24 -1
zero
2 1
[ab] [a] [-]
non-positive
1 -1
nonev
0 4
one!
many
many
zero one small big
no
x
after
1 12 0
5 5
i1
i2
2 2 10
1
```
