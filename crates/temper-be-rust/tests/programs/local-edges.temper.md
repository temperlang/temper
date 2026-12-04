# Local edges

What's particular to Rust's locals: one whose value an `if` chain
gives, with a branch that returns instead, declared with that value
(`let d = if … { … } else { return -1; };`), as clippy's
`needless_late_init` wants, rather than assigned in each branch; one
that's assigned again after, so `mut`, whose branch logs first; and
one an `if` nested in a branch assigns. The log is what the interpreter
gives.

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

    console.log("${digitValue(char'7')} ${digitValue(char'c')} ${digitValue(char' ')}");
    console.log("${bumped(true)} ${bumped(false)}");
    console.log("${nested(true, true)} ${nested(true, false)} ${nested(false, true)}");

```log
14 24 -1
zero
2 1
[ab] [a] [-]
```
