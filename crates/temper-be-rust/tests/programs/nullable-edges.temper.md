# Nullable edges

What's particular to Rust's `Option`s: a nullable string field that's
`var`, with its setter; `Float64?` and `Int64?` compared; `as` from a
nullable value (which panics on null, so only where it isn't); a `??`
whose body has statements, also as a function's last value; a `??`
whose fallback returns and whose body takes lines, held in a local that
a parameter's name mustn't clash with; and a nullable class value
narrowed and called. The log is what the interpreter gives.

    export class Label(public var text: String?) {
      public shown(): String {
        let t = text;
        if (t != null) { t } else { "(none)" }
      }
    }

    let sameFloat(a: Float64?, b: Float64?): Boolean { a == b }
    let sameLong(a: Int64?, b: Int64?): Boolean { a == b }

    let sure(s: String?): String { s as String }

    let longer(s: String?): Int {
      let v: Int = do {
        let t = s ?? return 0;
        let n = t.toInt32() ?? return 0;
        n + 1
      };
      v
    }

    let tried(s: String): Int {
      do {
        console.log("trying ${s}");
        s.toInt32()
      } ?? -1
    }

    interface Part {}
    class Code(public text: String) extends Part {}
    class NoCode() extends Part {}

    let codeOf(part: Part): Code? {
      if (part is Code) { part } else { null }
    }
    let firstCode(attempt: Part): Int? {
      (codeOf(attempt) ?? do {
        console.log("no code");
        return null
      }).text[String.begin]
    }

    let label = new Label(null);
    console.log(label.shown());
    label.text = "hi";
    console.log(label.shown());
    console.log("${sameFloat(1.5, 1.5)} ${sameFloat(null, 0.0)} ${sameFloat(null, null)}");
    console.log("${sameLong(2i64, 2i64)} ${sameLong(2i64, null)}");
    console.log("${longer("41")} ${longer(null)} ${longer("x")}");
    console.log(sure("ok"));
    console.log("${tried("7")} ${tried("x")}");
    console.log("${firstCode(new Code("a")) ?? -1} ${firstCode(new NoCode()) ?? -1}");

```log
(none)
hi
true false true
true false
42 0 0
ok
trying 7
trying x
7 -1
no code
97 -1
```
