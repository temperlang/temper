package json_adapters;

import temper.core.Nullable;
import temper.std.json.JsonAdapter;
import temper.std.json.JsonDecodingContext;
import temper.std.json.JsonProducer;
import temper.std.json.JsonSyntaxTree;

final class TreeJsonAdapter implements JsonAdapter<Tree> {
    public TreeJsonAdapter() {}

    public void encodeToJson(Tree x, JsonProducer p) {
        x.encodeToJson(p);
    }

    public @Nullable Tree decodeFromJson(JsonSyntaxTree t, JsonDecodingContext d) {
        return Tree.decodeFromJson(t, d);
    }
}
