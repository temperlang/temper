package json_adapters;

import temper.core.Nullable;
import temper.std.json.JsonAdapter;
import temper.std.json.JsonDecodingContext;
import temper.std.json.JsonObject;
import temper.std.json.JsonProducer;
import temper.std.json.JsonSyntaxTree;

final class Leaf implements Tree {
    public final Positive value;

    public Leaf(Positive value) {
        this.value = value;
    }

    public void encodeToJson(JsonProducer p) {
        p.startObject();
        p.objectKey("value");
        Positive.jsonAdapter().encodeToJson(this.value, p);
        p.endObject();
    }

    public static @Nullable Leaf decodeFromJson(JsonSyntaxTree t, JsonDecodingContext d) {
        JsonObject obj;
        @Nullable JsonObject subject = d.expectObject(t);
        if (subject == null) {
            return null;
        } else {
            obj = subject;
        }
        Positive value;
        @Nullable Positive subject2 = d.decodeProperty(obj, "value", Positive.jsonAdapter());
        if (subject2 == null) {
            return null;
        } else {
            value = subject2;
        }
        return new Leaf(value);
    }

    public static JsonAdapter<Leaf> jsonAdapter() {
        return new LeafJsonAdapter();
    }

    public Positive getValue() {
        return this.value;
    }
}
