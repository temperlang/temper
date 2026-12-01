package json_adapters;

import temper.core.Nullable;
import temper.std.json.JsonAdapter;
import temper.std.json.JsonDecodingContext;
import temper.std.json.JsonProducer;
import temper.std.json.JsonSyntaxTree;

final class HelloJsonAdapter implements JsonAdapter<Hello> {
    public HelloJsonAdapter() {}

    public void encodeToJson(Hello x, JsonProducer p) {
        x.encodeToJson(p);
    }

    public @Nullable Hello decodeFromJson(JsonSyntaxTree t, JsonDecodingContext d) {
        return Hello.decodeFromJson(t, d);
    }
}
