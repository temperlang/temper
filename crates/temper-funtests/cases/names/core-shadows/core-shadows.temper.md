# Core Names Shadowed Functional Test

A module may declare core's names, as `String` or `List`, and its own
declarations are what they mean there; `ignore` is no longer core's.

    let { summary } = import("./mine");
    console.log(summary().toString());

Other modules still see core's:

    let s: String = "core's string";
    console.log(s);
    let xs: List<Int> = [1, 2];
    console.log(xs.length.toString());

And a local may shadow a core name, as `console`:

    let bump(console: Int): Int { console + 1 }
    console.log(bump(5).toString());

Dropping a value is `_ = …`, whatever `ignore` means in a module: it
runs a call, an operator, or a list literal for its effects alone.

    let drops(): Int {
      var n = 0;
      let counted(): Int { n += 1; n }
      _ = counted();
      _ = counted() + 1;
      _ = counted() == 3;
      _ = [counted(), 4];
      _ = n;
      n
    }
    console.log(drops().toString());

Expected output:

```log
31
core's string
2
6
4
```
