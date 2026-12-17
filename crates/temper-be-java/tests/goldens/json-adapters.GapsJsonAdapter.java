package json_adapters;

import temper.std.json.InterchangeContext;
import temper.std.json.JsonAdapter;
import temper.std.json.JsonProducer;
import temper.std.json.JsonSyntaxTree;

final class GapsJsonAdapter implements JsonAdapter<Gaps> {
    public GapsJsonAdapter() {}

    public void encodeToJson(Gaps x, JsonProducer p) {
        x.encodeToJson(p);
    }

    public Gaps decodeFromJson(JsonSyntaxTree t, InterchangeContext ic) {
        return Gaps.decodeFromJson(t, ic);
    }
}
