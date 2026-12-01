package json_adapters;

import temper.core.Nullable;
import temper.std.json.JsonAdapter;
import temper.std.json.JsonDecodingContext;
import temper.std.json.JsonProducer;
import temper.std.json.JsonSyntaxTree;

final class ShapeJsonAdapter implements JsonAdapter<Shape> {
    public ShapeJsonAdapter() {}

    public void encodeToJson(Shape x, JsonProducer p) {
        x.encodeToJson(p);
    }

    public @Nullable Shape decodeFromJson(JsonSyntaxTree t, JsonDecodingContext d) {
        return Shape.decodeFromJson(t, d);
    }
}
