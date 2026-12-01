# Panics

Temper has no failures: what may have no value gives null, which `??`
reads with a fallback, and a bug panics, which nothing in Temper
handles. These give null: number parses and conversions out of range,
a regex that finds nothing, a date that doesn't exist, and malformed
JSON, each where a host library fails for it on some backend:

    let { Regex } = import("std/regex");
    let { Date } = import("std/temporal");
    let { parseJson } = import("std/json");

    let positive(n: Int): Int? {
      if (n > 0) { return null }
      n
    }

    let zero = positive(0) ?? -1;
    let a = positive(1) ?? -1;
    let e = "nope".toInt32() ?? -5;
    let f = "x".toFloat64() ?? -6.0;
    let digits: Regex = /[0-9]+/;
    let h = digits.find("none")?.full?.value ?? "no digits";
    console.log("${zero} ${a} ${e} ${(f == -6.0).toString()} ${h}");
    let k = "zz".toInt64() ?? -7i64;
    let l = "99999999999".toInt32() ?? -8;
    let m = 1.0e20.toInt32() ?? -9;
    let n = 5000000000i64.toInt32() ?? -10;
    let t = Date.fromIsoString("2023-13-01")?.toString() ?? "bad date";
    let u = if (parseJson("[1,") == null) { "bad json" } else { "parsed" };
    console.log("${k.toString()} ${l} ${m} ${n} ${t} ${u}");

A panic ends the run, so the line after it never logs:

    let explode(n: Int): Int {
      if (n > 0) { panic() }
      n
    }
    console.log("panicking");
    let p = explode(1);
    console.log("after the panic ${p}");

```log
0 -1 -5 true no digits
-7 -8 -9 -10 bad date bad json
panicking
```
