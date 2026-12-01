package json_adapters;

import temper.core.Nullable;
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

    public static @Nullable Circle decodeFromJson(JsonSyntaxTree t, JsonDecodingContext d) {
        JsonObject obj;
        @Nullable JsonObject subject = d.expectObject(t);
        if (subject == null) {
            return null;
        } else {
            obj = subject;
        }
        int radius;
        @Nullable Integer subject2 = d.decodeProperty(obj, "radius", JsonGlobal.int32JsonAdapter());
        if (subject2 == null) {
            return null;
        } else {
            radius = subject2;
        }
        return new Circle(radius);
    }

    public static JsonAdapter<Circle> jsonAdapter() {
        return new CircleJsonAdapter();
    }

    public int getRadius() {
        return this.radius;
    }
}
