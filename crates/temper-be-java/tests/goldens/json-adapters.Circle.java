package json_adapters;

import temper.core.Nullable;
import temper.std.json.InterchangeContext;
import temper.std.json.JsonAdapter;
import temper.std.json.JsonNumeric;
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

    public static @Nullable Circle decodeFromJson(JsonSyntaxTree t, InterchangeContext ic) {
        JsonObject obj;
        if (t instanceof JsonObject) {
            obj = (JsonObject) t;
        } else {
            return null;
        }
        JsonSyntaxTree radiusTree;
        @Nullable JsonSyntaxTree subject = obj.propertyValueOrNull("radius");
        if (subject == null) {
            return null;
        } else {
            radiusTree = subject;
        }
        JsonNumeric radiusJson;
        if (radiusTree instanceof JsonNumeric) {
            radiusJson = (JsonNumeric) radiusTree;
        } else {
            return null;
        }
        int radius;
        @Nullable Integer subject2 = radiusJson.asInt32();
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
