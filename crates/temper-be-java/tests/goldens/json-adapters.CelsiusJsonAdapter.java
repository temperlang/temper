package json_adapters;

import temper.core.Nullable;
import temper.std.json.JsonAdapter;
import temper.std.json.JsonDecodingContext;
import temper.std.json.JsonProducer;
import temper.std.json.JsonSyntaxTree;

final class CelsiusJsonAdapter implements JsonAdapter<Celsius> {
    public CelsiusJsonAdapter() {}

    public void encodeToJson(Celsius x, JsonProducer p) {
        x.encodeToJson(p);
    }

    public @Nullable Celsius decodeFromJson(JsonSyntaxTree t, JsonDecodingContext d) {
        return Celsius.decodeFromJson(t, d);
    }
}
