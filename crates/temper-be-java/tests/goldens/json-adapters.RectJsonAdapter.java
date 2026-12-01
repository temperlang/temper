package json_adapters;

import temper.core.Nullable;
import temper.std.json.JsonAdapter;
import temper.std.json.JsonDecodingContext;
import temper.std.json.JsonProducer;
import temper.std.json.JsonSyntaxTree;

final class RectJsonAdapter implements JsonAdapter<Rect> {
    public RectJsonAdapter() {}

    public void encodeToJson(Rect x, JsonProducer p) {
        x.encodeToJson(p);
    }

    public @Nullable Rect decodeFromJson(JsonSyntaxTree t, JsonDecodingContext d) {
        return Rect.decodeFromJson(t, d);
    }
}
