package json_adapters;

import temper.core.Nullable;
import temper.std.json.JsonAdapter;
import temper.std.json.JsonDecodingContext;
import temper.std.json.JsonProducer;
import temper.std.json.JsonSyntaxTree;

final class PointJsonAdapter implements JsonAdapter<Point> {
    public PointJsonAdapter() {}

    public void encodeToJson(Point x, JsonProducer p) {
        x.encodeToJson(p);
    }

    public @Nullable Point decodeFromJson(JsonSyntaxTree t, JsonDecodingContext d) {
        return Point.decodeFromJson(t, d);
    }
}
