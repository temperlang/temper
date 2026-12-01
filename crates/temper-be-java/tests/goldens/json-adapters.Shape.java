package json_adapters;

import temper.core.Nullable;
import temper.std.json.JsonAdapter;
import temper.std.json.JsonDecodingContext;
import temper.std.json.JsonObject;
import temper.std.json.JsonProducer;
import temper.std.json.JsonSyntaxTree;

interface Shape {
    void encodeToJson(JsonProducer p);

    static Shape decodeFromJson(JsonSyntaxTree t, JsonDecodingContext d) {
        {
            JsonObject obj = d.expectObject(t);
            @Nullable JsonSyntaxTree valueForRadius = obj.propertyValueOrNull("radius");
            if (valueForRadius != null) {
                return Circle.jsonAdapter().decodeFromJson(obj, d);
            }
            if (valueForRadius == null) {
                return Rect.jsonAdapter().decodeFromJson(obj, d);
            }
            return d.fail(Circle.jsonAdapter().decodeFromJson(obj, d));
        }
    }

    static JsonAdapter<Shape> jsonAdapter() {
        return new ShapeJsonAdapter();
    }
}
