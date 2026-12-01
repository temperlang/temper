package json_adapters;

import temper.core.Nullable;
import temper.std.json.InterchangeContext;
import temper.std.json.JsonAdapter;
import temper.std.json.JsonObject;
import temper.std.json.JsonProducer;
import temper.std.json.JsonString;
import temper.std.json.JsonSyntaxTree;

interface Message {
    void encodeToJson(JsonProducer p);

    static @Nullable Message decodeFromJson(JsonSyntaxTree t, InterchangeContext ic) {
        {
            JsonObject obj;
            if (t instanceof JsonObject) {
                obj = (JsonObject) t;
            } else {
                return null;
            }
            @Nullable JsonSyntaxTree valueForKind = obj.propertyValueOrNull("kind");
            if (valueForKind != null && valueForKind instanceof JsonString) {
                String subject = ((JsonString) valueForKind).content;
                if (subject.equals("hello")) {
                    return Hello.jsonAdapter().decodeFromJson(obj, ic);
                } else if (subject.equals("bye")) {
                    return Bye.jsonAdapter().decodeFromJson(obj, ic);
                }
            }
            return null;
        }
    }

    static JsonAdapter<Message> jsonAdapter() {
        return new MessageJsonAdapter();
    }
}
