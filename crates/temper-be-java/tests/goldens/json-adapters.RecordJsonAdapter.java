package json_adapters;

import temper.core.Nullable;
import temper.std.json.JsonAdapter;
import temper.std.json.JsonDecodingContext;
import temper.std.json.JsonProducer;
import temper.std.json.JsonSyntaxTree;

final class RecordJsonAdapter implements JsonAdapter<Record> {
    public RecordJsonAdapter() {}

    public void encodeToJson(Record x, JsonProducer p) {
        x.encodeToJson(p);
    }

    public @Nullable Record decodeFromJson(JsonSyntaxTree t, JsonDecodingContext d) {
        return Record.decodeFromJson(t, d);
    }
}
