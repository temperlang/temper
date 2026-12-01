package json_adapters;

import temper.core.Nullable;
import temper.std.json.JsonAdapter;
import temper.std.json.JsonDecodingContext;
import temper.std.json.JsonObject;
import temper.std.json.JsonProducer;
import temper.std.json.JsonString;
import temper.std.json.JsonSyntaxTree;

interface Message {
    void encodeToJson(JsonProducer p);

    static Message decodeFromJson(JsonSyntaxTree t, JsonDecodingContext d) {
        {
            JsonObject obj = d.expectObject(t);
            @Nullable JsonSyntaxTree valueForKind = obj.propertyValueOrNull("kind");
            if (valueForKind != null && valueForKind instanceof JsonString) {
                String subject = ((JsonString) valueForKind).content;
                if (subject.equals("hello")) {
                    return Hello.jsonAdapter().decodeFromJson(obj, d);
                } else if (subject.equals("bye")) {
                    return Bye.jsonAdapter().decodeFromJson(obj, d);
                }
            }
            return d.fail(Hello.jsonAdapter().decodeFromJson(obj, d));
        }
    }

    static JsonAdapter<Message> jsonAdapter() {
        return new MessageJsonAdapter();
    }
}
