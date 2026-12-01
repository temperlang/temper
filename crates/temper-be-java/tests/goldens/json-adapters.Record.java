package json_adapters;

import java.util.List;
import temper.core.Nullable;
import temper.std.json.InterchangeContext;
import temper.std.json.JsonAdapter;
import temper.std.json.JsonBoolean;
import temper.std.json.JsonGlobal;
import temper.std.json.JsonNull;
import temper.std.json.JsonNumeric;
import temper.std.json.JsonObject;
import temper.std.json.JsonProducer;
import temper.std.json.JsonString;
import temper.std.json.JsonSyntaxTree;
import temper.std.json.OrNullJsonAdapter;

final class Record {
    public final String name;
    public final boolean active;
    public final double score;
    public final long big;
    public final @Nullable String nickname;
    public final List<Point> points;

    public Record(String name, boolean active, double score, long big, @Nullable String nickname, List<Point> points) {
        this.name = name;
        this.active = active;
        this.score = score;
        this.big = big;
        this.nickname = nickname;
        this.points = points;
    }

    public void encodeToJson(JsonProducer p) {
        p.startObject();
        p.objectKey("name");
        p.stringValue(this.name);
        p.objectKey("is-active");
        p.booleanValue(this.active);
        p.objectKey("score");
        p.float64Value(this.score);
        p.objectKey("big");
        p.int64Value(this.big);
        p.objectKey("nickname");
        new OrNullJsonAdapter<String>(JsonGlobal.stringJsonAdapter()).encodeToJson(this.nickname, p);
        p.objectKey("points");
        JsonGlobal.listJsonAdapter(Point.jsonAdapter()).encodeToJson(this.points, p);
        p.endObject();
    }

    public static @Nullable Record decodeFromJson(JsonSyntaxTree t, InterchangeContext ic) {
        JsonObject obj;
        if (t instanceof JsonObject) {
            obj = (JsonObject) t;
        } else {
            return null;
        }
        JsonSyntaxTree nameTree;
        @Nullable JsonSyntaxTree subject = obj.propertyValueOrNull("name");
        if (subject == null) {
            return null;
        } else {
            nameTree = subject;
        }
        JsonString nameJson;
        if (nameTree instanceof JsonString) {
            nameJson = (JsonString) nameTree;
        } else {
            return null;
        }
        String name = nameJson.content;
        JsonSyntaxTree activeTree;
        @Nullable JsonSyntaxTree subject2 = obj.propertyValueOrNull("is-active");
        if (subject2 == null) {
            return null;
        } else {
            activeTree = subject2;
        }
        JsonBoolean activeJson;
        if (activeTree instanceof JsonBoolean) {
            activeJson = (JsonBoolean) activeTree;
        } else {
            return null;
        }
        boolean active = activeJson.content;
        JsonSyntaxTree scoreTree;
        @Nullable JsonSyntaxTree subject3 = obj.propertyValueOrNull("score");
        if (subject3 == null) {
            return null;
        } else {
            scoreTree = subject3;
        }
        JsonNumeric scoreJson;
        if (scoreTree instanceof JsonNumeric) {
            scoreJson = (JsonNumeric) scoreTree;
        } else {
            return null;
        }
        double score;
        @Nullable Double subject4 = scoreJson.asFloat64();
        if (subject4 == null) {
            return null;
        } else {
            score = subject4;
        }
        JsonSyntaxTree bigTree;
        @Nullable JsonSyntaxTree subject5 = obj.propertyValueOrNull("big");
        if (subject5 == null) {
            return null;
        } else {
            bigTree = subject5;
        }
        JsonNumeric bigJson;
        if (bigTree instanceof JsonNumeric) {
            bigJson = (JsonNumeric) bigTree;
        } else {
            return null;
        }
        long big;
        @Nullable Long subject6 = bigJson.asInt64();
        if (subject6 == null) {
            return null;
        } else {
            big = subject6;
        }
        JsonSyntaxTree nicknameTree;
        @Nullable JsonSyntaxTree subject7 = obj.propertyValueOrNull("nickname");
        if (subject7 == null) {
            return null;
        } else {
            nicknameTree = subject7;
        }
        @Nullable String nickname;
        if (nicknameTree instanceof JsonNull) {
            nickname = null;
        } else {
            @Nullable String subject8 = JsonGlobal.stringJsonAdapter().decodeFromJson(nicknameTree, ic);
            if (subject8 == null) {
                return null;
            } else {
                nickname = subject8;
            }
        }
        List<Point> points;
        JsonAdapter<List<Point>> t3 = JsonGlobal.listJsonAdapter(Point.jsonAdapter());
        JsonSyntaxTree t2;
        @Nullable JsonSyntaxTree subject10 = obj.propertyValueOrNull("points");
        if (subject10 == null) {
            return null;
        } else {
            t2 = subject10;
        }
        @Nullable List<Point> subject9 = t3.decodeFromJson(t2, ic);
        if (subject9 == null) {
            return null;
        } else {
            points = subject9;
        }
        return new Record(name, active, score, big, nickname, points);
    }

    public static JsonAdapter<Record> jsonAdapter() {
        return new RecordJsonAdapter();
    }

    public String getName() {
        return this.name;
    }

    public boolean isActive() {
        return this.active;
    }

    public double getScore() {
        return this.score;
    }

    public long getBig() {
        return this.big;
    }

    public @Nullable String getNickname() {
        return this.nickname;
    }

    public List<Point> getPoints() {
        return this.points;
    }

    public static final class Builder {
        String name;

        public Builder name(String name) {
            this.name = name;
            return this;
        }

        boolean active;
        boolean active__set;

        public Builder active(boolean active) {
            active__set = true;
            this.active = active;
            return this;
        }

        double score;
        boolean score__set;

        public Builder score(double score) {
            score__set = true;
            this.score = score;
            return this;
        }

        long big;
        boolean big__set;

        public Builder big(long big) {
            big__set = true;
            this.big = big;
            return this;
        }

        @Nullable String nickname;
        boolean nickname__set;

        public Builder nickname(@Nullable String nickname) {
            nickname__set = true;
            this.nickname = nickname;
            return this;
        }

        List<Point> points;

        public Builder points(List<Point> points) {
            this.points = points;
            return this;
        }

        public Record build() {
            if (name == null || !active__set || !score__set || !big__set || !nickname__set || points == null) {
                StringBuilder _message = new StringBuilder("Missing required fields:");
                if (name == null) {
                    _message.append(" name");
                }
                if (!active__set) {
                    _message.append(" active");
                }
                if (!score__set) {
                    _message.append(" score");
                }
                if (!big__set) {
                    _message.append(" big");
                }
                if (!nickname__set) {
                    _message.append(" nickname");
                }
                if (points == null) {
                    _message.append(" points");
                }
                throw new IllegalStateException(_message.toString());
            }
            return new Record(name, active, score, big, nickname, points);
        }
    }
}
