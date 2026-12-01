package json_adapters;

import temper.std.json.JsonAdapter;
import temper.std.json.JsonDecodingContext;
import temper.std.json.JsonProducer;
import temper.std.json.JsonSyntaxTree;

final class ByeJsonAdapter implements JsonAdapter<Bye> {
    public ByeJsonAdapter() {}

    public void encodeToJson(Bye x, JsonProducer p) {
        x.encodeToJson(p);
    }

    public Bye decodeFromJson(JsonSyntaxTree t, JsonDecodingContext d) {
        return Bye.decodeFromJson(t, d);
    }
}
