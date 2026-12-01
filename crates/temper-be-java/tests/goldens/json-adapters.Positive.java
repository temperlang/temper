package json_adapters;

import temper.core.Nullable;
import temper.std.json.JsonAdapter;
import temper.std.json.JsonDecodingContext;
import temper.std.json.JsonGlobal;
import temper.std.json.JsonObject;
import temper.std.json.JsonProducer;
import temper.std.json.JsonSyntaxTree;

final class Positive {
    public final int n;

    public Positive(int n) {
        if (n <= 0) {
            throw new AssertionError("panic");
        }
        this.n = n;
    }

    public void encodeToJson(JsonProducer p) {
        p.startObject();
        p.objectKey("n");
        p.int32Value(this.n);
        p.endObject();
    }

    public static @Nullable Positive decodeFromJson(JsonSyntaxTree t, JsonDecodingContext d) {
        JsonObject obj;
        @Nullable JsonObject subject = d.expectObject(t);
        if (subject == null) {
            return null;
        } else {
            obj = subject;
        }
        int n;
        @Nullable Integer subject2 = d.decodeProperty(obj, "n", JsonGlobal.int32JsonAdapter());
        if (subject2 == null) {
            return null;
        } else {
            n = subject2;
        }
        return new Positive(n);
    }

    public static JsonAdapter<Positive> jsonAdapter() {
        return new PositiveJsonAdapter();
    }

    public int getN() {
        return this.n;
    }
}
