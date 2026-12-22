# Nullable edges

What's particular to Rust's `Option`s: a nullable string field that's
`var`, with its setter; `Float64?` and `Int64?` compared; `as` from a
nullable value; an `orelse` whose body has statements, also as a
function's last value; an `orelse` whose fallback bubbles and whose
body takes lines, held in a local that a parameter's name mustn't
clash with; a nullable class value narrowed and called; and list
parameters, which take `impl ToListBuilder<T>`, `Option<impl
ToList<T>>`, and `Option<impl ToListed<T>>` and `Option<impl
ToListBuilder<T>>` for nullable ones, as Kotlin's did, so hosts pass
`vec![…]` and `Some(vec![…])` (`tests/host/interop.rs`): given a list,
a nullable list, null, and nothing, as a constructor's and as a
function value's, and a `Listed?`'s given a `List`, a `List?`, and a
`ListBuilder?`, which pass as they are.
The log is what the interpreter gives.

    export class Label(public var text: String?) {
      public shown(): String {
        let t = text;
        if (t != null) { t } else { "(none)" }
      }
    }

    let sameFloat(a: Float64?, b: Float64?): Boolean { a == b }
    let sameLong(a: Int64?, b: Int64?): Boolean { a == b }

    let must(s: String?): String throws Bubble { s as String }

    let longer(s: String?): Int {
      let v: Int = do {
        let t = must(s);
        let n = t.toInt32();
        n + 1
      } orelse 0;
      v
    }

    let tried(s: String): Int {
      do {
        console.log("trying ${s}");
        s.toInt32()
      } orelse -1
    }

    interface Part {}
    class Code(public text: String) extends Part {}
    class NoCode() extends Part {}

    let firstCode(attempt: Part): Int throws Bubble {
      (attempt as Code).text[String.begin] orelse do {
        console.log("no code");
        bubble()
      }
    }

    export let counted(ints: List<Int>?, names: Listed<String>? = null): Int {
      var n = 0;
      if (ints != null) { n = n + ints.length; }
      if (names != null) { n = n + names.length * 10; }
      n
    }

    export let passed(names: List<String>?, built: ListBuilder<String>?, plain: List<String>): Int {
      counted(null, names) + counted(null, built) + counted(null, plain)
    }

    export class Picks(public picks: List<Int>?) {
      public get count(): Int {
        let p = picks;
        if (p != null) { p.length } else { -1 }
      }
    }

    export let grown(b: ListBuilder<Int>, more: ListBuilder<Int>? = null): Int {
      b.add(b.length);
      if (more != null) { b.addAll(more); }
      b.length
    }

    @fun interface Grower(b: ListBuilder<Int>, more: ListBuilder<Int>?): Int;

    @fun interface Counter(ints: List<Int>?, names: Listed<String>?): Int;

    let label = new Label(null);
    console.log(label.shown());
    label.text = "hi";
    console.log(label.shown());
    console.log("${sameFloat(1.5, 1.5)} ${sameFloat(null, 0.0)} ${sameFloat(null, null)}");
    console.log("${sameLong(2i64, 2i64)} ${sameLong(2i64, null)}");
    console.log("${longer("41")} ${longer(null)} ${longer("x")}");
    console.log(must("ok") orelse "bad");
    console.log("${tried("7")} ${tried("x")}");
    console.log("${firstCode(new Code("a")) orelse -1} ${firstCode(new NoCode()) orelse -1}");
    let maybe: List<Int>? = if (label.shown() == "hi") { [4, 5, 6] } else { null };
    let counter(c: Counter): Int { c(null, ["b", "c"]) }
    console.log("counted ${counted([1, 2], ["a"])} ${counted(maybe, null)} ${counted(null)} ${counter(counted)}");
    let built = new ListBuilder<Int>();
    let extra = [9].toListBuilder();
    let grower(g: Grower): Int { g(built, null) }
    console.log("grown ${grown(built)} ${grown(built, null)} ${grown(built, extra)} ${grower(grown)}");
    console.log("picks ${new Picks([7]).count} ${new Picks(null).count} ${new Picks(maybe).count}");
    let letters = new ListBuilder<String>();
    letters.add("b");
    console.log("passed ${passed(["a"], letters, ["c", "d"])} ${passed(null, null, [])}");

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
counted 12 3 0 20
grown 1 2 4 5
picks 1 -1 3
passed 40 0
```
