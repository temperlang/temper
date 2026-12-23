package json_syntax_tree;

import java.util.ArrayList;
import java.util.List;
import java.util.logging.Logger;
import temper.core.Core;
import temper.core.Core.Console;
import temper.core.Nullable;
import temper.std.json.JsonArray;
import temper.std.json.JsonBoolean;
import temper.std.json.JsonFloat64;
import temper.std.json.JsonGlobal;
import temper.std.json.JsonInt32;
import temper.std.json.JsonInt64;
import temper.std.json.JsonNull;
import temper.std.json.JsonNumeric;
import temper.std.json.JsonNumericToken;
import temper.std.json.JsonObject;
import temper.std.json.JsonString;
import temper.std.json.JsonSyntaxTree;
import temper.std.json.JsonSyntaxTreeProducer;
import temper.std.json.JsonTextProducer;
import temper.std.json.NullInterchangeContext;
import temper.std.json.OrNullJsonAdapter;

public final class JsonSyntaxTreeGlobal {
    private JsonSyntaxTreeGlobal() {}

    static String quoteJson(String s) {
        JsonTextProducer p = new JsonTextProducer();
        p.stringValue(s);
        try {
            return p.toJsonString();
        } catch (RuntimeException ignored) {
            return "?!";
        }
    }

    static String describeJson(JsonSyntaxTree t) {
        if (t instanceof JsonObject) {
            List<String> parts = new ArrayList<>();
            Core.mappedForEach(((JsonObject) t).properties, (k, vs) -> parts.add(quoteJson(k) + ":[" + Core.listJoinObj(vs, ",", v -> describeJson(v)) + "]"));
            return "{" + Core.listJoinObj(parts, ",", p -> p) + "}";
        } else if (t instanceof JsonArray) {
            return "[" + Core.listJoinObj(((JsonArray) t).elements, ",", v -> describeJson(v)) + "]";
        } else if (t instanceof JsonString) {
            return quoteJson(((JsonString) t).content) + "#" + Core.stringCountBetween(((JsonString) t).content, 0, ((JsonString) t).content.length());
        } else if (t instanceof JsonInt32) {
            return "i32 " + ((JsonInt32) t).content;
        } else if (t instanceof JsonInt64) {
            return "i64 " + Long.toString(((JsonInt64) t).content);
        } else if (t instanceof JsonFloat64) {
            return "f64 " + Core.float64ToString(((JsonFloat64) t).content);
        } else if (t instanceof JsonNumericToken) {
            return "token " + ((JsonNumericToken) t).content;
        } else if (t instanceof JsonBoolean) {
            return Boolean.toString(((JsonBoolean) t).content);
        } else if (t instanceof JsonNull) {
            return "null";
        } else {
            return "?";
        }
    }

    static String parseOutcome(String s) {
        JsonSyntaxTreeProducer p = new JsonSyntaxTreeProducer();
        JsonGlobal.parseJsonToProducer(s, p);
        @Nullable String error = p.getJsonError();
        if (error != null) {
            return "error: " + error;
        }
        try {
            return describeJson(p.toJsonSyntaxTree());
        } catch (RuntimeException ignored) {
            return "MISSING ERROR";
        }
    }

    static {
        Console console = Core.getConsole(Logger.getLogger("json_syntax_tree"));
        {
            List<String> list = List.<String>of("[]", " [] ", " [ ] ", "[1]", "null");
            int length = list.size();
            int i = 0;
            while (i < length) {
                String s = Core.listGet(list, i);
                i = i + 1;
                @Nullable JsonSyntaxTree jsonValue;
                try {
                    jsonValue = JsonGlobal.parseJson(s);
                } catch (RuntimeException ignored) {
                    jsonValue = null;
                }
                console.log("`" + s + "` is empty array: " + (jsonValue != null && jsonValue instanceof JsonArray && ((JsonArray) jsonValue).elements.isEmpty()));
            }
        }
        {
            List<String> list2 = List.<String>of("[", "]", "[,]", "[]]", "[1,]", "[1,,2]");
            int length2 = list2.size();
            int i2 = 0;
            while (i2 < length2) {
                String s2 = Core.listGet(list2, i2);
                i2 = i2 + 1;
                boolean bubbled = false;
                JsonSyntaxTreeProducer p = new JsonSyntaxTreeProducer();
                JsonGlobal.parseJsonToProducer(s2, p);
                try {
                    p.toJsonSyntaxTree();
                } catch (RuntimeException ignored2) {
                    bubbled = true;
                }
                @Nullable String error = p.getJsonError();
                console.log("`" + s2 + "` has" + (bubbled ? "" : " no") + " error: " + (error == null ? "MISSING ERROR" : error));
            }
        }
        String selectCodePoints = "\u0000\u0001\u0002\u0003\u0004\u0005\u0006\u0007\b\t\n\u000b\f\r\u000e\u000f\u0010\u0011\u0012\u0013\u0014\u0015\u0016\u0017\u0018\u0019\u001a\u001b\u001c\u001d\u001e\u001f -𐀀--퟿\u2028\u2029\u0085";
        {
            JsonTextProducer p2 = new JsonTextProducer(NullInterchangeContext.getInstance());
            p2.stringValue(selectCodePoints);
            String t;
            try {
                t = p2.toJsonString();
            } catch (RuntimeException ignored3) {
                t = "?!";
            }
            console.log("string with select code points: " + t);
        }
        {
            JsonTextProducer p3 = new JsonTextProducer(NullInterchangeContext.getInstance());
            p3.startObject();
            OrNullJsonAdapter<Integer> intOrNullAdapter = new OrNullJsonAdapter<Integer>(JsonGlobal.int32JsonAdapter());
            @Nullable Integer x = null;
            @Nullable Integer y = 123;
            p3.objectKey("x");
            intOrNullAdapter.encodeToJson(x, p3);
            p3.objectKey("y");
            intOrNullAdapter.encodeToJson(y, p3);
            p3.endObject();
            console.log(p3.toJsonString());
        }
        {
            String s3 = "{\"x\":null,\"y\":123,\"z\":123456789012}";
            JsonSyntaxTree ast = JsonGlobal.parseJson(s3);
            JsonObject obj = (JsonObject) ast;
            JsonSyntaxTree xAst = obj.propertyValueOrBubble("x");
            JsonSyntaxTree yAst = obj.propertyValueOrBubble("y");
            console.log("for x, got JSON null: " + (xAst instanceof JsonNull));
            console.log("for y, got JSON numeric: " + (yAst instanceof JsonNumeric));
            OrNullJsonAdapter<Integer> intOrNullAdapter2 = new OrNullJsonAdapter<Integer>(JsonGlobal.int32JsonAdapter());
            @Nullable Integer x2 = intOrNullAdapter2.decodeFromJson(xAst, NullInterchangeContext.getInstance());
            @Nullable Integer y2 = intOrNullAdapter2.decodeFromJson(yAst, NullInterchangeContext.getInstance());
            console.log("x ?? -1 -> " + (x2 == null ? -1 : x2));
            console.log("y ?? -1 -> " + (y2 == null ? -1 : y2));
            JsonSyntaxTree zAst = obj.propertyValueOrBubble("z");
            OrNullJsonAdapter<Long> int64OrNullAdapter = new OrNullJsonAdapter<Long>(JsonGlobal.int64JsonAdapter());
            @Nullable Long z = int64OrNullAdapter.decodeFromJson(zAst, NullInterchangeContext.getInstance());
            console.log("z ?? -1 -> " + Long.toString(z == null ? -1L : z));
        }
        JsonTextProducer normalJson = new JsonTextProducer();
        JsonGlobal.parseJsonToProducer("{\n  \"foo\": \"bar\",\n  \"baz\": [\n    \"boo\",\n    { \"f\": 1, \"a\": null, \"r\": 123.0 }\n  ]\n}\n", normalJson);
        console.log("Normalized:");
        console.log(normalJson.toJsonString());
        {
            List<String> list3 = List.<String>of("\"\"", "\"abc\"", "\"😀é中\"", "{\"😀\":\"中\"}", "\"/\"", "\"\\/\"", "\"a\\\"b\"", "\"\\\"\"", "\"\\\\\"", "\"a\\\\\"", "\"\\\\a\"", "\"a\\\\b\\/c\\b\\f\\n\\r\\t\"", "\"\\u0041\\u00e9\\u4e2d\"", "\"\\u00E9\\u00e9\"", "\"ab\\u0063\"", "\"\\uD83D\\uDE00\"", "\"\\ud83d\\ude00\"", "\"\\uD83D\\uDE00x\"", "\"x\\uD83D\\uDE00\"", "[\"a\",\"b\\n\",\"\"]", "{\"a\\nb\":\"c\\td\"}", "{\"\\u0041\":1}", "{\"\":1,\"\":\"\"}", "\"abc\" ");
            int length3 = list3.size();
            int i3 = 0;
            while (i3 < length3) {
                String s4 = Core.listGet(list3, i3);
                i3 = i3 + 1;
                console.log("`" + s4 + "` -> " + parseOutcome(s4));
            }
        }
        {
            List<String> list4 = List.<String>of("\"abc", "\"", "\"a\\", "\"\\", "\"\\u", "\"\\u00\"", "\"\\u004\"x", "\"\\u12\"", "\"\\u12g4\"", "\"a\\x\"", "\"\\U0041\"", "\"\\0\"", "\"abc\"def", "{\"a\\", "{\"a", "{\"", "{\"a\":\"b");
            int length4 = list4.size();
            int i4 = 0;
            while (i4 < length4) {
                String s5 = Core.listGet(list4, i4);
                i4 = i4 + 1;
                console.log("`" + s5 + "` -> " + parseOutcome(s5));
            }
        }
        {
            List<String> list5 = List.<String>of("[\"abc, \"def\"]", "{\"a:1, \"b\":2}", "{\"a\":\"b, \"c\":\"d\"}", "\"a\\\\\\\"b\"", "[\"a\\\\\", \"b\"]", "{\"a\\\\\":\"\\\\\"}", "{\"a\\\"\":1}", "[\"x\",\"a\\\"b\"]", "\"a\"b\"", "{\"a\"x\"b\":1}");
            int length5 = list5.size();
            int i5 = 0;
            while (i5 < length5) {
                String s6 = Core.listGet(list5, i5);
                i5 = i5 + 1;
                console.log("`" + s6 + "` -> " + parseOutcome(s6));
            }
        }
        {
            StringBuilder sb = new StringBuilder();
            {
                int k = 0;
                while (k < 1000) {
                    sb.append("ab");
                    k = k + 1;
                }
            }
            String ab = sb.toString();
            StringBuilder sb2 = new StringBuilder();
            {
                int k2 = 0;
                while (k2 < 300) {
                    sb2.append("é中😀");
                    k2 = k2 + 1;
                }
            }
            String wide = sb2.toString();
            List<List<String>> longCases = List.<List<String>>of(List.<String>of("plain", "\"" + ab + "\"", ab), List.<String>of("escape at the end", "\"" + ab + "\\n\"", ab + "\n"), List.<String>of("escape at the start", "\"\\t" + ab + "\"", "\t" + ab), List.<String>of("escaped quote between", "\"" + ab + "\\\"" + ab + "\"", ab + "\"" + ab), List.<String>of("non-ASCII", "\"" + wide + "\"", wide), List.<String>of("non-ASCII and an escape", "\"" + wide + "\\u00e9" + wide + "\"", wide + "é" + wide));
            {
                int length6 = longCases.size();
                int i6 = 0;
                while (i6 < length6) {
                    List<String> c = Core.listGet(longCases, i6);
                    i6 = i6 + 1;
                    @Nullable JsonSyntaxTree tree;
                    try {
                        tree = JsonGlobal.parseJson(Core.listGet(c, 1));
                    } catch (RuntimeException ignored4) {
                        tree = null;
                    }
                    @Nullable JsonSyntaxTree keyTree;
                    try {
                        keyTree = JsonGlobal.parseJson("{" + Core.listGet(c, 1) + ":0}");
                    } catch (RuntimeException ignored5) {
                        keyTree = null;
                    }
                    console.log("long, " + Core.listGet(c, 0) + ": " + (tree != null && tree instanceof JsonString && ((JsonString) tree).content.equals(Core.listGet(c, 2))) + ", as a key: " + (keyTree != null && keyTree instanceof JsonObject && ((JsonObject) keyTree).properties.containsKey(Core.listGet(c, 2))));
                }
            }
            console.log("long, unclosed: " + parseOutcome("\"" + ab));
            String badEscape = parseOutcome("\"" + ab + "\\x" + ab + "\"");
            console.log("long, bad escape: " + badEscape.equals("error: Expected escape sequence, but got `" + ab + "\"`"));
        }
        {
            List<String> list6 = List.<String>of("0", "-0", "7", "-7", "100", "1000000", "123456789", "-123456789", "999999999", "-999999999", "1000000000", "-1000000000", "1234567890", "2147483647", "2147483648", "-2147483648", "-2147483649", "9223372036854775807", "-9223372036854775807", "9223372036854775808", "-9223372036854775809", "99999999999999999999", "12345678901234567890123", "[999999999,1000000000,-1234567890]", "[12345678901234567890,2]", "{\"n\":-2147483649}", "1.8e308", "1e999", "-1e999", "123456789 ", "1234567890 ", "[-0,0]");
            int length7 = list6.size();
            int i7 = 0;
            while (i7 < length7) {
                String s7 = Core.listGet(list6, i7);
                i7 = i7 + 1;
                console.log("`" + s7 + "` -> " + parseOutcome(s7));
            }
        }
        {
            @Nullable JsonSyntaxTree negativeZero;
            try {
                negativeZero = JsonGlobal.parseJson("-0");
            } catch (RuntimeException ignored6) {
                negativeZero = null;
            }
            String negativeZeroFloat = negativeZero != null && negativeZero instanceof JsonInt32 ? Core.float64ToString((double) ((JsonInt32) negativeZero).content) : "?";
            console.log("`-0` as Float64: " + negativeZeroFloat);
        }
        List<String> floatCases = List.<String>of("0.5", "-0.5", "0.0", "-0.0", "2147483647.0", "123456789012.5", "9223372036854775807.5", "0.0000001", "1.25e3", "1E-2", "1e+2", "1e5", "0e0", "0E+0", "-0e-0", "1e-400", "1.7976931348623157e308", "123456789e2", "-123456789.5", "1234567890e0", "-1234567890.5");
        List<Double> floatValues = List.<Double>of(0.5, -0.5, 0.0, -0.0, 2147483647.0, 123456789012.5, 9.223372036854776e18, 1e-7, 1250.0, 0.01, 100.0, 100000.0, 0.0, 0.0, -0.0, 0.0, 1.7976931348623157e308, 12345678900.0, -123456789.5, 1234567890.0, -1234567890.5);
        {
            int k3 = 0;
            while (k3 < floatCases.size()) {
                String s8 = Core.listGet(floatCases, k3);
                @Nullable JsonSyntaxTree tree2;
                try {
                    tree2 = JsonGlobal.parseJson(s8);
                } catch (RuntimeException ignored7) {
                    tree2 = null;
                }
                boolean ok = tree2 != null && tree2 instanceof JsonFloat64 && Core.float64ToString(((JsonFloat64) tree2).content).equals(Core.float64ToString(Core.listGet(floatValues, k3)));
                console.log("`" + s8 + "` -> " + (ok ? "f64 as expected" : parseOutcome(s8)));
                k3 = k3 + 1;
            }
        }
        {
            List<String> list7 = List.<String>of("01", "00", "-01", "007", "0x10", "-", "- 1", "--1", "+1", ".5", "-.5", "-a", "1.", "1.e5", "1.5.2", "1e", "1E", "1e+", "1.0e-", "0.5e+", "1ee5", "1e5e5", "12a");
            int length8 = list7.size();
            int i8 = 0;
            while (i8 < length8) {
                String s9 = Core.listGet(list7, i8);
                i8 = i8 + 1;
                console.log("`" + s9 + "` -> " + parseOutcome(s9));
            }
        }
        {
            List<String> list8 = List.<String>of("true", "false", "null", "tru", "nul", "fals", "nulll", "falsey", "True", "NaN", "Infinity", "-Infinity", "true false", "", " ", "{}", "[]", " { \"a\" : 1 , \"b\" : [ true , false , null ] } ", "{\"a\":1,\"a\":2,\"b\":3,\"a\":4}", "{\"k\":{\"k\":{\"k\":[]}},\"j\":{}}", "[{\"id\":1,\"name\":\"x\"},{\"id\":2,\"name\":\"y\",\"tags\":[\"a\",\"b\"]}]", "{", "{\"a\"", "{\"a\":", "{\"a\":1", "{\"a\":1,", "{\"a\" 1}", "{\"a\":}", "{\"a\":1,}", "{\"a\":1 \"b\":2}", "{,}", "{1:2}", "[", "[1", "[1,", "[1,2", "[1 2]", "[\"a\" \"b\"]", "[1]x");
            int length9 = list8.size();
            int i9 = 0;
            while (i9 < length9) {
                String s10 = Core.listGet(list8, i9);
                i9 = i9 + 1;
                console.log("`" + s10 + "` -> " + parseOutcome(s10));
            }
        }
        console.log("spaces: " + parseOutcome(" \t\n\r[\t1\n,\r2 ] \n"));
    }
}
