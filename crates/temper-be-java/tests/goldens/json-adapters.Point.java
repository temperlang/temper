package json_adapters;

import temper.core.Nullable;
import temper.std.json.InterchangeContext;
import temper.std.json.JsonAdapter;
import temper.std.json.JsonNumeric;
import temper.std.json.JsonObject;
import temper.std.json.JsonProducer;
import temper.std.json.JsonSyntaxTree;

final class Point {
    public final int x;
    public final int y;

    public Point(int x, int y) {
        this.x = x;
        this.y = y;
    }

    public void encodeToJson(JsonProducer p) {
        p.startObject();
        p.objectKey("x");
        p.int32Value(this.x);
        p.objectKey("y");
        p.int32Value(this.y);
        p.endObject();
    }

    public static @Nullable Point decodeFromJson(JsonSyntaxTree t, InterchangeContext ic) {
        JsonObject obj;
        if (t instanceof JsonObject) {
            obj = (JsonObject) t;
        } else {
            return null;
        }
        JsonSyntaxTree xTree;
        @Nullable JsonSyntaxTree subject = obj.propertyValueOrNull("x");
        if (subject == null) {
            return null;
        } else {
            xTree = subject;
        }
        JsonNumeric xJson;
        if (xTree instanceof JsonNumeric) {
            xJson = (JsonNumeric) xTree;
        } else {
            return null;
        }
        int x;
        @Nullable Integer subject2 = xJson.asInt32();
        if (subject2 == null) {
            return null;
        } else {
            x = subject2;
        }
        JsonSyntaxTree yTree;
        @Nullable JsonSyntaxTree subject3 = obj.propertyValueOrNull("y");
        if (subject3 == null) {
            return null;
        } else {
            yTree = subject3;
        }
        JsonNumeric yJson;
        if (yTree instanceof JsonNumeric) {
            yJson = (JsonNumeric) yTree;
        } else {
            return null;
        }
        int y;
        @Nullable Integer subject4 = yJson.asInt32();
        if (subject4 == null) {
            return null;
        } else {
            y = subject4;
        }
        return new Point(x, y);
    }

    public static JsonAdapter<Point> jsonAdapter() {
        return new PointJsonAdapter();
    }

    public int getX() {
        return this.x;
    }

    public int getY() {
        return this.y;
    }

    public static final class Builder {
        int x;
        boolean x__set;

        public Builder x(int x) {
            x__set = true;
            this.x = x;
            return this;
        }

        int y;
        boolean y__set;

        public Builder y(int y) {
            y__set = true;
            this.y = y;
            return this;
        }

        public Point build() {
            if (!x__set || !y__set) {
                StringBuilder _message = new StringBuilder("Missing required fields:");
                if (!x__set) {
                    _message.append(" x");
                }
                if (!y__set) {
                    _message.append(" y");
                }
                throw new IllegalStateException(_message.toString());
            }
            return new Point(x, y);
        }
    }
}
