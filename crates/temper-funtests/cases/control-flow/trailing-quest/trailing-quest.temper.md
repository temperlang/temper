# Trailing `?` Functional Test

`x?` gives `x` where it isn't null, and returns null from the
enclosing function where it is, as `x ?? return null` does. It goes
anywhere a value does: as an operator's operand, an argument, after
`?.` (`a?.b?`), in parentheses before a member (`(a?).b`), and in a
function literal.

    class Box(public label: String, public inner: Box?) {
      public get depth(): Int? { (inner?).labelLength() + 1 }
      public labelLength(): Int { label.countBetween(String.begin, label.end) }
    }

    let parse(s: String): Int? { s.toInt32() }

    let sum(a: String, b: String): Int? { parse(a)? + parse(b)? }

    let innerLabel(box: Box?): String? { "[${box?.inner?.label?}]" }

    let firstDigits(texts: List<String>): List<Int>? {
      let out = new ListBuilder<Int>();
      for (let text of texts) {
        out.add(parse(text)?);
      }
      out.toList()
    }

    let applied(s: String, f: fn (Int?): Int?): String {
      (f(parse(s)) ?? -1).toString()
    }

    let show(x: Int?): String { (x ?? -1).toString() }

    console.log("sum: ${show(sum("1", "2"))} ${show(sum("1", "x"))} ${show(sum("y", "2"))}");
    let box = new Box("outer", new Box("in", null));
    console.log("inner: ${innerLabel(box) ?? "none"} ${innerLabel(box.inner) ?? "none"} ${innerLabel(null) ?? "none"}");
    console.log("depth: ${show(box.depth)} ${show(new Box("leaf", null).depth)}");
    console.log("digits: ${(firstDigits(["1", "2"]) ?? []).length} ${firstDigits(["1", "z"]) == null}");
    let double: fn (Int?): Int? = fn (x: Int?): Int? { x? * 2 };
    console.log("literal: ${applied("4", double)} ${applied("w", double)}");

Expected results:

```log
sum: 3 -1 -1
inner: [in] none none
depth: 3 -1
digits: 2 true
literal: 8 -1
```
