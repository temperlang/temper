package json_adapters;

import temper.std.json.JsonAdapter;
import temper.std.json.JsonDecodingContext;
import temper.std.json.JsonGlobal;
import temper.std.json.JsonObject;
import temper.std.json.JsonProducer;
import temper.std.json.JsonSyntaxTree;

final class Circle implements Shape {
    public final int radius;

    public Circle(int radius) {
        this.radius = radius;
    }

    public void encodeToJson(JsonProducer p) {
        p.startObject();
        p.objectKey("radius");
        p.int32Value(this.radius);
        p.endObject();
    }

    public static Circle decodeFromJson(JsonSyntaxTree t, JsonDecodingContext d) {
        JsonObject obj = d.expectObject(t);
        int radius = JsonGlobal.int32JsonAdapter().decodeFromJson(d.expectProperty(obj, "radius"), d);
        return new Circle(radius);
    }

    public static JsonAdapter<Circle> jsonAdapter() {
        return new CircleJsonAdapter();
    }

    public int getRadius() {
        return this.radius;
    }
}
