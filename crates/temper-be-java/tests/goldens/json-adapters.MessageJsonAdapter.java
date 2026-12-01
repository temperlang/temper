package json_adapters;

import temper.core.Nullable;
import temper.std.json.JsonAdapter;
import temper.std.json.JsonDecodingContext;
import temper.std.json.JsonProducer;
import temper.std.json.JsonSyntaxTree;

final class MessageJsonAdapter implements JsonAdapter<Message> {
    public MessageJsonAdapter() {}

    public void encodeToJson(Message x, JsonProducer p) {
        x.encodeToJson(p);
    }

    public @Nullable Message decodeFromJson(JsonSyntaxTree t, JsonDecodingContext d) {
        return Message.decodeFromJson(t, d);
    }
}
