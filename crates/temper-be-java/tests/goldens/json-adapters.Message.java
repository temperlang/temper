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

    static @Nullable Message decodeFromJson(JsonSyntaxTree t, JsonDecodingContext d) {
        {
            JsonObject obj;
            @Nullable JsonObject subject = d.expectObject(t);
            if (subject == null) {
                return null;
            } else {
                obj = subject;
            }
            @Nullable JsonSyntaxTree valueForKind = obj.propertyValueOrNull("kind");
            if (valueForKind != null && valueForKind instanceof JsonString) {
                String subject2 = ((JsonString) valueForKind).content;
                if (subject2.equals("hello")) {
                    return Hello.jsonAdapter().decodeFromJson(obj, d);
                } else if (subject2.equals("bye")) {
                    return Bye.jsonAdapter().decodeFromJson(obj, d);
                }
            }
            d.failed = true;
            return null;
        }
    }

    static JsonAdapter<Message> jsonAdapter() {
        return new MessageJsonAdapter();
    }
}
