package json_adapters;

import java.util.List;
import temper.core.Nullable;
import temper.std.json.InterchangeContext;
import temper.std.json.JsonAdapter;
import temper.std.json.JsonGlobal;
import temper.std.json.JsonObject;
import temper.std.json.JsonProducer;
import temper.std.json.JsonSyntaxTree;
import temper.std.json.OrNullJsonAdapter;

final class Gaps {
    public final List<@Nullable Integer> counts;
    public final List<@Nullable String> names;

    public Gaps(List<@Nullable Integer> counts, List<@Nullable String> names) {
        this.counts = counts;
        this.names = names;
    }

    public void encodeToJson(JsonProducer p) {
        p.startObject();
        p.objectKey("counts");
        JsonGlobal.listJsonAdapter(new OrNullJsonAdapter<Integer>(JsonGlobal.int32JsonAdapter())).encodeToJson(this.counts, p);
        p.objectKey("names");
        JsonGlobal.listJsonAdapter(new OrNullJsonAdapter<String>(JsonGlobal.stringJsonAdapter())).encodeToJson(this.names, p);
        p.endObject();
    }

    public static Gaps decodeFromJson(JsonSyntaxTree t, InterchangeContext ic) {
        JsonObject obj = (JsonObject) t;
        List<@Nullable Integer> counts = JsonGlobal.listJsonAdapter(new OrNullJsonAdapter<Integer>(JsonGlobal.int32JsonAdapter())).decodeFromJson(obj.propertyValueOrBubble("counts"), ic);
        List<@Nullable String> names = JsonGlobal.listJsonAdapter(new OrNullJsonAdapter<String>(JsonGlobal.stringJsonAdapter())).decodeFromJson(obj.propertyValueOrBubble("names"), ic);
        return new Gaps(counts, names);
    }

    public static JsonAdapter<Gaps> jsonAdapter() {
        return new GapsJsonAdapter();
    }

    public List<@Nullable Integer> getCounts() {
        return this.counts;
    }

    public List<@Nullable String> getNames() {
        return this.names;
    }

    public static final class Builder {
        @Nullable List<@Nullable Integer> counts;

        public Builder counts(List<@Nullable Integer> counts) {
            this.counts = counts;
            return this;
        }

        @Nullable List<@Nullable String> names;

        public Builder names(List<@Nullable String> names) {
            this.names = names;
            return this;
        }

        public Gaps build() {
            if (counts == null || names == null) {
                StringBuilder _message = new StringBuilder("Missing required fields:");
                if (counts == null) {
                    _message.append(" counts");
                }
                if (names == null) {
                    _message.append(" names");
                }
                throw new IllegalStateException(_message.toString());
            }
            return new Gaps(counts, names);
        }
    }
}
