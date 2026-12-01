package json_adapters;

import temper.core.Nullable;
import temper.std.json.JsonAdapter;
import temper.std.json.JsonDecodingContext;
import temper.std.json.JsonProducer;
import temper.std.json.JsonSyntaxTree;

final class BranchJsonAdapter implements JsonAdapter<Branch> {
    public BranchJsonAdapter() {}

    public void encodeToJson(Branch x, JsonProducer p) {
        x.encodeToJson(p);
    }

    public @Nullable Branch decodeFromJson(JsonSyntaxTree t, JsonDecodingContext d) {
        return Branch.decodeFromJson(t, d);
    }
}
