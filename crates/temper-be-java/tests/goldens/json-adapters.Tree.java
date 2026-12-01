package json_adapters;

import temper.core.Nullable;
import temper.std.json.JsonAdapter;
import temper.std.json.JsonDecodingContext;
import temper.std.json.JsonObject;
import temper.std.json.JsonProducer;
import temper.std.json.JsonSyntaxTree;

interface Tree {
    void encodeToJson(JsonProducer p);

    static @Nullable Tree decodeFromJson(JsonSyntaxTree t, JsonDecodingContext d) {
        {
            JsonObject obj;
            @Nullable JsonObject subject = d.expectObject(t);
            if (subject == null) {
                return null;
            } else {
                obj = subject;
            }
            @Nullable JsonSyntaxTree valueForLeft = obj.propertyValueOrNull("left");
            if (valueForLeft != null) {
                return Branch.jsonAdapter().decodeFromJson(obj, d);
            }
            if (valueForLeft == null) {
                return Leaf.jsonAdapter().decodeFromJson(obj, d);
            }
            d.failed = true;
            return null;
        }
    }

    static JsonAdapter<Tree> jsonAdapter() {
        return new TreeJsonAdapter();
    }
}
