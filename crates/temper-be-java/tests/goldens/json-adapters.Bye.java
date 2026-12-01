package json_adapters;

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

    public static Bye decodeFromJson(JsonSyntaxTree t, JsonDecodingContext d) {
        JsonObject obj = d.expectObject(t);
        String text = JsonGlobal.stringJsonAdapter().decodeFromJson(d.expectProperty(obj, "text"), d);
        return new Bye(text);
    }

    public static JsonAdapter<Bye> jsonAdapter() {
        return new ByeJsonAdapter();
    }

    public String getText() {
        return this.text;
    }
}
