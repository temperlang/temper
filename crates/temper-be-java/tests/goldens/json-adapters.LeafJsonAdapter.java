package json_adapters;

import temper.core.Nullable;
import temper.std.json.JsonAdapter;
import temper.std.json.JsonDecodingContext;
import temper.std.json.JsonProducer;
import temper.std.json.JsonSyntaxTree;

final class LeafJsonAdapter implements JsonAdapter<Leaf> {
    public LeafJsonAdapter() {}

    public void encodeToJson(Leaf x, JsonProducer p) {
        x.encodeToJson(p);
    }

    public @Nullable Leaf decodeFromJson(JsonSyntaxTree t, JsonDecodingContext d) {
        return Leaf.decodeFromJson(t, d);
    }
}
