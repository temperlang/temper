package json_adapters;

import temper.core.Nullable;
import temper.std.json.JsonAdapter;
import temper.std.json.JsonDecodingContext;
import temper.std.json.JsonProducer;
import temper.std.json.JsonSyntaxTree;

final class PositiveJsonAdapter implements JsonAdapter<Positive> {
    public PositiveJsonAdapter() {}

    public void encodeToJson(Positive x, JsonProducer p) {
        x.encodeToJson(p);
    }

    public @Nullable Positive decodeFromJson(JsonSyntaxTree t, JsonDecodingContext d) {
        return Positive.decodeFromJson(t, d);
    }
}
