# JSON adapters

`@json` types round trip through JSON text: a class's fields, as
built-in types read and written directly, a nullable field, a list of
another `@json` class, and a field `@jsonName` renames; a sealed
interface whose decoder tells its classes apart by their properties,
and one by a `@jsonExtra` value; a recursive one; a class whose
constructor checks its input; and a class that encodes itself.
Decoding gives null on a missing property, on a value no class has,
and on what doesn't fit anywhere inside, without running a
constructor on what doesn't fit. The log is what the interpreter
gives. (A list of nullable values is in settle-std's json.cases: C#
can't yet compile its adapter, t1314.)

    let {
      JsonAdapter,
      JsonDecodingContext,
      JsonProducer,
      JsonSyntaxTree,
      JsonTextProducer,
      NullInterchangeContext,
      decodeFromJson,
      int32JsonAdapter,
      listJsonAdapter,
      parseJson,
    } = import("std/json");

    @json class Point(public x: Int, public y: Int) {}

    @json class Record(
      public name: String,
      @jsonName("is-active") public active: Boolean,
      public score: Float64,
      public big: Int64,
      public nickname: String?,
      public points: List<Point>,
    ) {}

    @json sealed interface Shape {}
    @json class Circle(public radius: Int) extends Shape {}
    @json class Rect(public width: Int, public height: Int) extends Shape {}

    @json sealed interface Message {}
    @json @jsonExtra("kind", "hello")
    class Hello(public text: String) extends Message {}
    @json @jsonExtra("kind", "bye")
    class Bye(public text: String) extends Message {}

    @json class Positive {
      public n: Int;
      public constructor(n: Int) {
        if (n <= 0) { panic(); }
        this.n = n;
      }
    }

    @json sealed interface Tree {}
    @json class Branch(public left: Tree, public right: Tree) extends Tree {}
    @json class Leaf(public value: Positive) extends Tree {}

    @json class Celsius(public degrees: Int) {
      public encodeToJson(p: JsonProducer): Void {
        p.int32Value(degrees);
      }

      public static decodeFromJson(
        t: JsonSyntaxTree,
        d: JsonDecodingContext,
      ): Celsius? {
        new Celsius(Int.jsonAdapter().decodeFromJson(t, d) ?? return null)
      }
    }

    let encode<T>(adapter: JsonAdapter<T>, value: T): String {
      let p = new JsonTextProducer();
      adapter.encodeToJson(value, p);
      p.toJsonString()
    }

    let decode<T extends AnyValue>(adapter: JsonAdapter<T>, text: String): T? {
      decodeFromJson(adapter, (parseJson(text) ?? return null), NullInterchangeContext.instance)
    }

    let roundTrip<T extends AnyValue>(adapter: JsonAdapter<T>, value: T): Void {
      let text = encode(adapter, value);
      let back = decode(adapter, text) ?? panic();
      let again = encode(adapter, back);
      console.log(if (again == text) { text } else { "${text} became ${again}" });
    }

    roundTrip(Point.jsonAdapter(), new Point(1, -2));
    roundTrip(
      Record.jsonAdapter(),
      new Record("Ada", true, 1.5, 123456789012i64, null, [new Point(3, 4)]),
    );
    let shapes: List<Shape> = [new Circle(2), new Rect(3, 4)];
    roundTrip(List.jsonAdapter(Shape.jsonAdapter()), shapes);
    let messages: List<Message> = [new Hello("hi"), new Bye("so long")];
    roundTrip(List.jsonAdapter(Message.jsonAdapter()), messages);
    roundTrip(Celsius.jsonAdapter(), new Celsius(21));
    let tree: Tree = new Branch(
      new Leaf(new Positive(1)),
      new Branch(new Leaf(new Positive(2)), new Leaf(new Positive(3))),
    );
    roundTrip(Tree.jsonAdapter(), tree);

    let shape = decode(Shape.jsonAdapter(), "{\"height\": 6, \"width\": 5}") ?? panic();
    when (shape) {
      is Rect -> console.log("rect ${shape.width}x${shape.height}");
      else -> console.log("not a rect");
    }
    let record = decode(
      Record.jsonAdapter(),
      "{\"name\": \"Bo\", \"is-active\": false, \"score\": 2, \"big\": 7, \"nickname\": \"B\", \"points\": []}",
    ) ?? panic();
    console.log("${record.name} ${record.active} ${record.nickname ?? "none"} ${record.points.length}");
    let noY = decode(Point.jsonAdapter(), "{\"x\": 1}");
    console.log(if (noY == null) { "no y" } else { "decoded" });
    let noKind = decode(Message.jsonAdapter(), "{\"kind\": \"what\", \"text\": \"?\"}");
    console.log(if (noKind == null) { "no such kind" } else { "decoded" });
    let notPoint = decode(Point.jsonAdapter(), "[1, 2]");
    let badPoints = decode(
      List.jsonAdapter(Point.jsonAdapter()),
      "[{\"x\": 1, \"y\": 2}, {\"x\": true, \"y\": 2}]",
    );
    let badRecord = decode(
      Record.jsonAdapter(),
      "{\"name\": \"Cy\", \"is-active\": true, \"score\": 1, \"big\": 1, \"nickname\": null, \"points\": [{\"x\": 1}]}",
    );
    console.log("${notPoint == null} ${badPoints == null} ${badRecord == null}");
    let notPositive = decode(Positive.jsonAdapter(), "{\"n\": \"one\"}");
    let noTree = decode(Tree.jsonAdapter(), "{\"other\": 1}");
    let badLeaf = decode(Tree.jsonAdapter(), "{\"left\": {\"value\": {\"n\": 1}}, \"right\": {\"value\": []}}");
    console.log("${notPositive == null} ${noTree == null} ${badLeaf == null}");

```log
{"x":1,"y":-2}
{"name":"Ada","is-active":true,"score":1.5,"big":123456789012,"nickname":null,"points":[{"x":3,"y":4}]}
[{"radius":2},{"width":3,"height":4}]
[{"text":"hi","kind":"hello"},{"text":"so long","kind":"bye"}]
21
{"left":{"value":{"n":1}},"right":{"left":{"value":{"n":2}},"right":{"value":{"n":3}}}}
rect 5x6
Bo false B 0
no y
no such kind
true true true
true true true
```
