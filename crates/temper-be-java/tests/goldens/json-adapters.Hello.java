package json_adapters;

import temper.std.json.JsonAdapter;
import temper.std.json.JsonDecodingContext;
import temper.std.json.JsonGlobal;
import temper.std.json.JsonObject;
import temper.std.json.JsonProducer;
import temper.std.json.JsonSyntaxTree;

final class Hello implements Message {
    public final String text;

    public Hello(String text) {
        this.text = text;
    }

    public void encodeToJson(JsonProducer p) {
        p.startObject();
        p.objectKey("text");
        p.stringValue(this.text);
        p.objectKey("kind");
        p.stringValue("hello");
        p.endObject();
    }

    public static Hello decodeFromJson(JsonSyntaxTree t, JsonDecodingContext d) {
        JsonObject obj = d.expectObject(t);
        String text = JsonGlobal.stringJsonAdapter().decodeFromJson(d.expectProperty(obj, "text"), d);
        return new Hello(text);
    }

    public static JsonAdapter<Hello> jsonAdapter() {
        return new HelloJsonAdapter();
    }

    public String getText() {
        return this.text;
    }
}
