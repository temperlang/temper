package json_adapters;

import temper.core.Nullable;
import temper.std.json.JsonAdapter;
import temper.std.json.JsonDecodingContext;
import temper.std.json.JsonGlobal;
import temper.std.json.JsonObject;
import temper.std.json.JsonProducer;
import temper.std.json.JsonSyntaxTree;

final class Bye implements Message {
    public final String text;

    public Bye(String text) {
        this.text = text;
    }

    public void encodeToJson(JsonProducer p) {
        p.startObject();
        p.objectKey("text");
        p.stringValue(this.text);
        p.objectKey("kind");
        p.stringValue("bye");
        p.endObject();
    }

    public static @Nullable Bye decodeFromJson(JsonSyntaxTree t, JsonDecodingContext d) {
        JsonObject obj;
        @Nullable JsonObject subject = d.expectObject(t);
        if (subject == null) {
            return null;
        } else {
            obj = subject;
        }
        String text;
        @Nullable String subject2 = d.decodeProperty(obj, "text", JsonGlobal.stringJsonAdapter());
        if (subject2 == null) {
            return null;
        } else {
            text = subject2;
        }
        return new Bye(text);
    }

    public static JsonAdapter<Bye> jsonAdapter() {
        return new ByeJsonAdapter();
    }

    public String getText() {
        return this.text;
    }
}
