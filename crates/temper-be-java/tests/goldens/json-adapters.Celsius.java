package json_adapters;

import temper.core.Core;
import temper.core.Nullable;
import temper.std.json.InterchangeContext;
import temper.std.json.JsonAdapter;
import temper.std.json.JsonNumeric;
import temper.std.json.JsonProducer;
import temper.std.json.JsonSyntaxTree;

final class Celsius {
    public final int degrees;

    public Celsius(int degrees) {
        this.degrees = degrees;
    }

    public void encodeToJson(JsonProducer p) {
        p.int32Value(this.degrees);
    }

    public static @Nullable Celsius decodeFromJson(JsonSyntaxTree t, InterchangeContext ic) {
        int t2;
        @Nullable Integer subject = Core.cast(JsonNumeric.class, t).asInt32();
        if (subject == null) {
            return null;
        } else {
            t2 = subject;
        }
        return new Celsius(t2);
    }

    public static JsonAdapter<Celsius> jsonAdapter() {
        return new CelsiusJsonAdapter();
    }

    public int getDegrees() {
        return this.degrees;
    }
}
