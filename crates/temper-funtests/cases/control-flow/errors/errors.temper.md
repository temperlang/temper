# Error control flow and typing

Verify we can handle calls that throw a declared error as return types. Try
out an immediate throw. Also use `Int` here for possibly value types in some
backends, in case that makes things interesting.

    sealed interface Problem extends Error {}
    class Missing() extends Problem {}

    let more(x: Int?): Int throws Missing { throw new Missing() }

And also conditional cases that are likely to be translated to assignments.

    let something(x: String?): String throws Missing {

Code here is a bit silly, because `x as String` achieves the same effect, but
this form exercises more constructs, unless we optimize it out at some point.

      when (x) {
        is String -> x;
        else -> throw new Missing();
      }
    }

    let report(x: String?): Void {
      let message = something(x) orelse "null";
      let suffix = more(if (x is String) { 1 } else { 0 }).toString() orelse "";
      console.log("${message}${suffix}");
    }

Try it out.

    report("hi");
    report(null);

```log
hi
null
```

## Error juggling

We had some problems with Lua dropping code in this function. Also, we include
logging to avoid inlining:

    let calcRows(cols: Int, total: Int): Int throws Missing {
      console.log("calcRows(${cols}, ${total})");
      if (total % cols != 0) { throw new Missing() }
      total / cols
    }

    console.log(calcRows(3, 6).toString());

```log
calcRows(3, 6)
2
```

## A loop whose condition throws

The frontend evaluates a call with constant arguments while compiling. When a
loop's condition failed during that evaluation, the interpreter unwound to
the `orelse` and then popped the loop a second time, from an empty stack, so
the build crashed with an IndexOutOfBoundsException instead of using the
`orelse`.

    let parsed(s: String): Int throws ParseError { try s.toInt32() }
    let countBelow(s: String): Int throws ParseError {
      var i = 0;
      while (i < try parsed(s)) { i += 1; }
      i
    }
    console.log((countBelow("abc") orelse -1).toString());

```log
-1
```

## Folding through `orelse`

Folding a call with constant arguments ran the callee in the interpreter, and
an `orelse` there took its fallback for things that aren't errors: a `break`,
`continue`, or `return` in a loop, before nested blocks are flattened, and an
`==` not yet expanded. So the wrong value was baked into the output.

    let firstOver(n: Int): Int throws Missing {
      var i = 0;
      while (i < 9) {
        i += 1;
        if (i > n) { break; }
      }
      i
    }
    let sumSkipping(n: Int): Int throws Missing {
      var sum = 0;
      for (var i = 0; i < 5; ++i) {
        if (i == n) { continue; }
        sum += i;
      }
      sum
    }
    let tenTimes(n: Int): Int throws Missing {
      for (var i = 0; i < 9; ++i) {
        if (i == n) { return i * 10; }
      }
      throw new Missing()
    }
    let isNone(r: Int?): Boolean { r == null }

    console.log("${firstOver(1) orelse -1} ${isNone(firstOver(1) orelse null)}");
    let viaOrElse(n: Int): String {
      "${firstOver(n) orelse -1} ${sumSkipping(n) orelse -1} ${tenTimes(n) orelse -1}"
    }
    console.log(viaOrElse(2));
    console.log(viaOrElse(12));

```log
2 false
3 8 20
9 10 -1
```

## Order around several `orelse`s

What runs between two `orelse`s in one statement runs after the first
and before the second, on backends that write an `orelse` as statements
before the statement it's in, too.

    let logged(s: String): Int throws ParseError {
      console.log("parse ${s}");
      try s.toInt32()
    }
    let noted(n: Int): Int {
      console.log("note ${n}");
      n
    }
    console.log("${noted(logged("1") orelse 0)} ${logged("x") orelse 2}");

```log
parse 1
note 1
parse x
1 2
```

## Helpers that never return

A helper that only panics or throws may declare `Never<T>` as its
result: it never returns, but stands for a `T` where it's called, and
translates to `T` where a language has no bottom type. Here as a
function, a generic one, a nullable `Never<String?>?`, which admits
null, and a `Never<Void>` that throws, as std's `Test` has; the shared
`classes` program has one as a method. A call of one ends its path, as
`panic()` does, so a local assigned on the other paths is assigned after
it, and a null check that leaves through one narrows.

    let unreachableInt(): Never<Int> { panic() }
    let failAs<T>(fallback: T): Never<T> throws Missing { throw new Missing() }
    let bail(): Never<Void> throws Missing { throw new Missing() }
    let noName(): Never<String?>? { null }
    let stop(): Never<Void> { panic() }

    let half(n: Int): Int throws Missing {
      if (n % 2 != 0) { try bail() }
      if (n < 0) { try failAs(n) } else { n / 2 }
    }
    let pick(b: Boolean): Int { if (b) { 1 } else { unreachableInt() } }
    let named(b: Boolean): String? { if (b) { "named" } else { noName() } }
    let chosen(b: Boolean): Int {
      let x: Int;
      if (b) {
        x = 3;
        console.log("chosen");
      } else {
        unreachableInt();
      }
      x
    }
    let shout(s: String?): String {
      if (s == null) { stop() }
      let t: String = s;
      "${t}!"
    }

    console.log("${pick(true)} ${named(true) ?? "-"} ${named(false) ?? "null"}");
    console.log("${half(4) orelse -1} ${half(3) orelse -1} ${half(-2) orelse -1}");
    console.log("${chosen(true)} ${shout("hey")}");

```log
1 named null
2 -1 -1
chosen
3 hey!
```

## Match miscellany

This code doesn't have anything to do with errors, but it failed in Lua, and
some code above uses `match`, so I'll just sneak this in here for now. Anyway,
Lua was dropping match branches after the 2nd and before the `else` at the end.

    let branch(a: Int, b: Int): Void {
      let c = when (a) {
        0 -> when (b) {
          0 -> "00";
          1 -> "01";
          2 -> "02";
          else -> "0x";
        }
        1 -> "1x";
        2 -> "2x";
        3 -> "3x";
        else -> "xx";
      };
      console.log("branch(${a}, ${b}) -> ${c}");
    }

    branch(0, 2);
    branch(2, 0);

```log
branch(0, 2) -> 02
branch(2, 0) -> 2x
```
