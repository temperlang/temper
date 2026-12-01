package json_adapters;

import temper.core.Nullable;
import temper.std.json.InterchangeContext;
import temper.std.json.JsonAdapter;
import temper.std.json.JsonNumeric;
import temper.std.json.JsonObject;
import temper.std.json.JsonProducer;
import temper.std.json.JsonSyntaxTree;

final class Rect implements Shape {
    public final int width;
    public final int height;

    public Rect(int width, int height) {
        this.width = width;
        this.height = height;
    }

    public void encodeToJson(JsonProducer p) {
        p.startObject();
        p.objectKey("width");
        p.int32Value(this.width);
        p.objectKey("height");
        p.int32Value(this.height);
        p.endObject();
    }

    public static @Nullable Rect decodeFromJson(JsonSyntaxTree t, InterchangeContext ic) {
        JsonObject obj;
        if (t instanceof JsonObject) {
            obj = (JsonObject) t;
        } else {
            return null;
        }
        JsonSyntaxTree widthTree;
        @Nullable JsonSyntaxTree subject = obj.propertyValueOrNull("width");
        if (subject == null) {
            return null;
        } else {
            widthTree = subject;
        }
        JsonNumeric widthJson;
        if (widthTree instanceof JsonNumeric) {
            widthJson = (JsonNumeric) widthTree;
        } else {
            return null;
        }
        int width;
        @Nullable Integer subject2 = widthJson.asInt32();
        if (subject2 == null) {
            return null;
        } else {
            width = subject2;
        }
        JsonSyntaxTree heightTree;
        @Nullable JsonSyntaxTree subject3 = obj.propertyValueOrNull("height");
        if (subject3 == null) {
            return null;
        } else {
            heightTree = subject3;
        }
        JsonNumeric heightJson;
        if (heightTree instanceof JsonNumeric) {
            heightJson = (JsonNumeric) heightTree;
        } else {
            return null;
        }
        int height;
        @Nullable Integer subject4 = heightJson.asInt32();
        if (subject4 == null) {
            return null;
        } else {
            height = subject4;
        }
        return new Rect(width, height);
    }

    public static JsonAdapter<Rect> jsonAdapter() {
        return new RectJsonAdapter();
    }

    public int getWidth() {
        return this.width;
    }

    public int getHeight() {
        return this.height;
    }

    public static final class Builder {
        int width;
        boolean width__set;

        public Builder width(int width) {
            width__set = true;
            this.width = width;
            return this;
        }

        int height;
        boolean height__set;

        public Builder height(int height) {
            height__set = true;
            this.height = height;
            return this;
        }

        public Rect build() {
            if (!width__set || !height__set) {
                StringBuilder _message = new StringBuilder("Missing required fields:");
                if (!width__set) {
                    _message.append(" width");
                }
                if (!height__set) {
                    _message.append(" height");
                }
                throw new IllegalStateException(_message.toString());
            }
            return new Rect(width, height);
        }
    }
}
