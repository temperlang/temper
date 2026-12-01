package json_adapters;

import temper.core.Nullable;
import temper.std.json.InterchangeContext;
import temper.std.json.JsonAdapter;
import temper.std.json.JsonObject;
import temper.std.json.JsonProducer;
import temper.std.json.JsonSyntaxTree;

interface Shape {
    void encodeToJson(JsonProducer p);

    static @Nullable Shape decodeFromJson(JsonSyntaxTree t, InterchangeContext ic) {
        {
            JsonObject obj;
            if (t instanceof JsonObject) {
                obj = (JsonObject) t;
            } else {
                return null;
            }
            @Nullable JsonSyntaxTree valueForRadius = obj.propertyValueOrNull("radius");
            if (valueForRadius != null) {
                return Circle.jsonAdapter().decodeFromJson(obj, ic);
            }
            if (valueForRadius == null) {
                return Rect.jsonAdapter().decodeFromJson(obj, ic);
            }
            return null;
        }
    }

    static JsonAdapter<Shape> jsonAdapter() {
        return new ShapeJsonAdapter();
    }
}
