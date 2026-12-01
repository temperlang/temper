package json_adapters;

import java.util.List;
import java.util.logging.Logger;
import temper.core.Core;
import temper.core.Core.Console;
import temper.core.Nullable;
import temper.std.json.JsonAdapter;
import temper.std.json.JsonGlobal;
import temper.std.json.JsonSyntaxTree;
import temper.std.json.JsonTextProducer;
import temper.std.json.NullInterchangeContext;

public final class JsonAdaptersGlobal {
    private JsonAdaptersGlobal() {}

    static final Console console;

    static <T> String encode(JsonAdapter<T> adapter, T value) {
        JsonTextProducer p = new JsonTextProducer();
        adapter.encodeToJson(value, p);
        return p.toJsonString();
    }

    static <T> @Nullable T decode(JsonAdapter<T> adapter, String text) {
        JsonSyntaxTree t;
        @Nullable JsonSyntaxTree subject = JsonGlobal.parseJson(text);
        if (subject == null) {
            return null;
        } else {
            t = subject;
        }
        return JsonGlobal.decodeFromJson(adapter, t, NullInterchangeContext.getInstance());
    }

    static <T> void roundTrip(JsonAdapter<T> adapter, T value) {
        String text = encode(adapter, value);
        @Nullable T subject = decode(adapter, text);
        T back = subject == null ? Core.throwAssertionError("panic") : subject;
        String again = encode(adapter, back);
        console.log(again.equals(text) ? text : text + " became " + again);
    }

    static {
        console = Core.getConsole(Logger.getLogger("json_adapters"));
        roundTrip(Point.jsonAdapter(), new Point(1, -2));
        roundTrip(Record.jsonAdapter(), new Record("Ada", true, 1.5, 123456789012L, null, List.<Point>of(new Point(3, 4))));
        List<Shape> shapes = List.<Shape>of(new Circle(2), new Rect(3, 4));
        roundTrip(JsonGlobal.listJsonAdapter(Shape.jsonAdapter()), shapes);
        List<Message> messages = List.<Message>of(new Hello("hi"), new Bye("so long"));
        roundTrip(JsonGlobal.listJsonAdapter(Message.jsonAdapter()), messages);
        roundTrip(Celsius.jsonAdapter(), new Celsius(21));
        Tree tree = new Branch(new Leaf(new Positive(1)), new Branch(new Leaf(new Positive(2)), new Leaf(new Positive(3))));
        roundTrip(Tree.jsonAdapter(), tree);
        @Nullable Shape subject = decode(Shape.jsonAdapter(), "{\"height\": 6, \"width\": 5}");
        Shape shape = subject == null ? Core.<Shape>throwAssertionError("panic") : subject;
        if (shape instanceof Rect) {
            console.log("rect " + ((Rect) shape).width + "x" + ((Rect) shape).height);
        } else {
            console.log("not a rect");
        }
        @Nullable Record subject2 = decode(Record.jsonAdapter(), "{\"name\": \"Bo\", \"is-active\": false, \"score\": 2, \"big\": 7, \"nickname\": \"B\", \"points\": []}");
        Record record_ = subject2 == null ? Core.<Record>throwAssertionError("panic") : subject2;
        String t = record_.name + " " + record_.active + " ";
        @Nullable String subject3 = record_.nickname;
        console.log(t + (subject3 == null ? "none" : subject3) + " " + record_.points.size());
        @Nullable Point noY = decode(Point.jsonAdapter(), "{\"x\": 1}");
        console.log(noY == null ? "no y" : "decoded");
        @Nullable Message noKind = decode(Message.jsonAdapter(), "{\"kind\": \"what\", \"text\": \"?\"}");
        console.log(noKind == null ? "no such kind" : "decoded");
        @Nullable Point notPoint = decode(Point.jsonAdapter(), "[1, 2]");
        @Nullable List<Point> badPoints = decode(JsonGlobal.listJsonAdapter(Point.jsonAdapter()), "[{\"x\": 1, \"y\": 2}, {\"x\": true, \"y\": 2}]");
        @Nullable Record badRecord = decode(Record.jsonAdapter(), "{\"name\": \"Cy\", \"is-active\": true, \"score\": 1, \"big\": 1, \"nickname\": null, \"points\": [{\"x\": 1}]}");
        console.log((notPoint == null) + " " + (badPoints == null) + " " + (badRecord == null));
        @Nullable Positive notPositive = decode(Positive.jsonAdapter(), "{\"n\": \"one\"}");
        @Nullable Tree noTree = decode(Tree.jsonAdapter(), "{\"other\": 1}");
        @Nullable Tree badLeaf = decode(Tree.jsonAdapter(), "{\"left\": {\"value\": {\"n\": 1}}, \"right\": {\"value\": []}}");
        console.log((notPositive == null) + " " + (noTree == null) + " " + (badLeaf == null));
    }
}
