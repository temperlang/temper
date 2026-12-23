using System.Collections.Generic;
using System.Globalization;
using System.Text;
using TemperLang.Core;
using TemperLang.Std.Json;

namespace JsonSyntaxTree;

public static class JsonSyntaxTreeGlobal
{
    internal static string QuoteJson(string s)
    {
        JsonTextProducer p = new JsonTextProducer();
        p.StringValue(s);
        try
        {
            return p.ToJsonString();
        }
        catch
        {
            return "?!";
        }
    }

    internal static string DescribeJson(IJsonSyntaxTree t)
    {
        {
            if (t is JsonObject)
            {
                IList<string> parts = new List<string>();
                Mapped.ForEach(((JsonObject)t).Properties, (string k, IReadOnlyList<IJsonSyntaxTree> vs) => parts.Add(QuoteJson(k) + ":[" + Listed.Join(vs, ",", (IJsonSyntaxTree v) => DescribeJson(v)) + "]"));
                return "{" + Listed.Join(parts, ",", (string p) => p) + "}";
            }
            else if (t is JsonArray)
            {
                return "[" + Listed.Join(((JsonArray)t).Elements, ",", (IJsonSyntaxTree v) => DescribeJson(v)) + "]";
            }
            else if (t is JsonString)
            {
                return QuoteJson(((JsonString)t).Content) + "#" + StringUtil.CountBetween(((JsonString)t).Content, 0, ((JsonString)t).Content.Length).ToString(CultureInfo.InvariantCulture);
            }
            else if (t is JsonInt32)
            {
                return "i32 " + ((JsonInt32)t).Content.ToString(CultureInfo.InvariantCulture);
            }
            else if (t is JsonInt64)
            {
                return "i64 " + ((JsonInt64)t).Content.ToString(CultureInfo.InvariantCulture);
            }
            else if (t is JsonFloat64)
            {
                return "f64 " + FormatFloat64(((JsonFloat64)t).Content);
            }
            else if (t is JsonNumericToken)
            {
                return "token " + ((JsonNumericToken)t).Content;
            }
            else if (t is JsonBoolean)
            {
                return ((JsonBoolean)t).Content ? "true" : "false";
            }
            else if (t is JsonNull)
            {
                return "null";
            }
            else
            {
                return "?";
            }
        }
    }

    internal static string ParseOutcome(string s)
    {
        JsonSyntaxTreeProducer p = new JsonSyntaxTreeProducer();
        JsonGlobal.ParseJsonToProducer(s, p);
        string? error = p.JsonError;
        if (error != null)
        {
            return "error: " + error;
        }
        try
        {
            return DescribeJson(p.ToJsonSyntaxTree());
        }
        catch
        {
            return "MISSING ERROR";
        }
    }

    internal static string FormatFloat64(double d)
    {
        if (double.IsInfinity(d))
        {
            return d < 0 ? "-Infinity" : "Infinity";
        }
        if (double.IsNaN(d))
        {
            return "NaN";
        }
        string s = d.ToString(global::System.Globalization.CultureInfo.InvariantCulture);
        int e = s.IndexOf('E', global::System.StringComparison.Ordinal);
        string main = e == -1 ? s : s[..e];
        string frac = main.Contains('.', global::System.StringComparison.Ordinal) ? "" : ".0";
        string exp = e == -1 ? "" : string.Concat("e", global::System.MemoryExtensions.AsSpan(s, e + 1));
        return main + frac + exp;
    }

    static JsonSyntaxTreeGlobal()
    {
        ILoggingConsole console = Support.Logging.LoggingConsoleFactory.CreateConsole("JsonSyntaxTree");
        {
            IReadOnlyList<string> list = Listed.CreateReadOnlyList<string>("[]", " [] ", " [ ] ", "[1]", "null");
            int length = list.Count;
            int i = 0;
            while (i < length)
            {
                string s = Listed.Get(list, i);
                i = i + 1;
                IJsonSyntaxTree? jsonValue;
                try
                {
                    jsonValue = JsonGlobal.ParseJson(s);
                }
                catch
                {
                    jsonValue = null;
                }
                console.Log("`" + s + "` is empty array: " + (jsonValue != null && jsonValue is JsonArray && ((JsonArray)jsonValue).Elements.Count == 0 ? "true" : "false"));
            }
        }
        {
            IReadOnlyList<string> list2 = Listed.CreateReadOnlyList<string>("[", "]", "[,]", "[]]", "[1,]", "[1,,2]");
            int length2 = list2.Count;
            int i2 = 0;
            while (i2 < length2)
            {
                string s2 = Listed.Get(list2, i2);
                i2 = i2 + 1;
                bool bubbled = false;
                JsonSyntaxTreeProducer p = new JsonSyntaxTreeProducer();
                JsonGlobal.ParseJsonToProducer(s2, p);
                try
                {
                    p.ToJsonSyntaxTree();
                }
                catch
                {
                    bubbled = true;
                }
                string? error = p.JsonError;
                console.Log("`" + s2 + "` has" + (bubbled ? "" : " no") + " error: " + (error == null ? "MISSING ERROR" : error));
            }
        }
        string selectCodePoints = "\0\u0001\u0002\u0003\u0004\u0005\u0006\u0007\u0008\t\n\u000B\u000C\r\u000E\u000F\u0010\u0011\u0012\u0013\u0014\u0015\u0016\u0017\u0018\u0019\u001A\u001B\u001C\u001D\u001E\u001F -𐀀-\uE000-퟿\u2028\u2029\u0085";
        {
            JsonTextProducer p2 = new JsonTextProducer(NullInterchangeContext.Instance);
            p2.StringValue(selectCodePoints);
            string t1;
            try
            {
                t1 = p2.ToJsonString();
            }
            catch
            {
                t1 = "?!";
            }
            console.Log("string with select code points: " + t1);
        }
        {
            JsonTextProducer p3 = new JsonTextProducer(NullInterchangeContext.Instance);
            p3.StartObject();
            OrNullJsonAdapter<int> intOrNullAdapter = new OrNullJsonAdapter<int>(JsonGlobal.Int32_JsonAdapter());
            int? x = null;
            int? y = 123;
            p3.ObjectKey("x");
            intOrNullAdapter.EncodeToJson(Optional.Of<int>(x), p3);
            p3.ObjectKey("y");
            intOrNullAdapter.EncodeToJson(Optional.Of<int>(y), p3);
            p3.EndObject();
            console.Log(p3.ToJsonString());
        }
        {
            string s3 = "{\"x\":null,\"y\":123,\"z\":123456789012}";
            IJsonSyntaxTree ast = JsonGlobal.ParseJson(s3);
            JsonObject obj = (JsonObject)ast;
            IJsonSyntaxTree xAst = obj.PropertyValueOrBubble("x");
            IJsonSyntaxTree yAst = obj.PropertyValueOrBubble("y");
            console.Log("for x, got JSON null: " + (xAst is JsonNull ? "true" : "false"));
            console.Log("for y, got JSON numeric: " + (yAst is IJsonNumeric ? "true" : "false"));
            OrNullJsonAdapter<int> intOrNullAdapter2 = new OrNullJsonAdapter<int>(JsonGlobal.Int32_JsonAdapter());
            int? x2 = Optional.ToNullable<int>(intOrNullAdapter2.DecodeFromJson(xAst, NullInterchangeContext.Instance));
            int? y2 = Optional.ToNullable<int>(intOrNullAdapter2.DecodeFromJson(yAst, NullInterchangeContext.Instance));
            console.Log("x ?? -1 -> " + (x2 == null ? -1 : x2.Value).ToString(CultureInfo.InvariantCulture));
            console.Log("y ?? -1 -> " + (y2 == null ? -1 : y2.Value).ToString(CultureInfo.InvariantCulture));
            IJsonSyntaxTree zAst = obj.PropertyValueOrBubble("z");
            OrNullJsonAdapter<long> int64OrNullAdapter = new OrNullJsonAdapter<long>(JsonGlobal.Int64_JsonAdapter());
            long? z = Optional.ToNullable<long>(int64OrNullAdapter.DecodeFromJson(zAst, NullInterchangeContext.Instance));
            console.Log("z ?? -1 -> " + (z == null ? -1L : z.Value).ToString(CultureInfo.InvariantCulture));
        }
        JsonTextProducer normalJson = new JsonTextProducer();
        JsonGlobal.ParseJsonToProducer("{\n  \"foo\": \"bar\",\n  \"baz\": [\n    \"boo\",\n    { \"f\": 1, \"a\": null, \"r\": 123.0 }\n  ]\n}\n", normalJson);
        console.Log("Normalized:");
        console.Log(normalJson.ToJsonString());
        {
            IReadOnlyList<string> list3 = Listed.CreateReadOnlyList<string>("\"\"", "\"abc\"", "\"😀é中\"", "{\"😀\":\"中\"}", "\"/\"", "\"\\/\"", "\"a\\\"b\"", "\"\\\"\"", "\"\\\\\"", "\"a\\\\\"", "\"\\\\a\"", "\"a\\\\b\\/c\\b\\f\\n\\r\\t\"", "\"\\u0041\\u00e9\\u4e2d\"", "\"\\u00E9\\u00e9\"", "\"ab\\u0063\"", "\"\\uD83D\\uDE00\"", "\"\\ud83d\\ude00\"", "\"\\uD83D\\uDE00x\"", "\"x\\uD83D\\uDE00\"", "[\"a\",\"b\\n\",\"\"]", "{\"a\\nb\":\"c\\td\"}", "{\"\\u0041\":1}", "{\"\":1,\"\":\"\"}", "\"abc\" ");
            int length3 = list3.Count;
            int i3 = 0;
            while (i3 < length3)
            {
                string s4 = Listed.Get(list3, i3);
                i3 = i3 + 1;
                console.Log("`" + s4 + "` -> " + ParseOutcome(s4));
            }
        }
        {
            IReadOnlyList<string> list4 = Listed.CreateReadOnlyList<string>("\"abc", "\"", "\"a\\", "\"\\", "\"\\u", "\"\\u00\"", "\"\\u004\"x", "\"\\u12\"", "\"\\u12g4\"", "\"a\\x\"", "\"\\U0041\"", "\"\\0\"", "\"abc\"def", "{\"a\\", "{\"a", "{\"", "{\"a\":\"b");
            int length4 = list4.Count;
            int i4 = 0;
            while (i4 < length4)
            {
                string s5 = Listed.Get(list4, i4);
                i4 = i4 + 1;
                console.Log("`" + s5 + "` -> " + ParseOutcome(s5));
            }
        }
        {
            IReadOnlyList<string> list5 = Listed.CreateReadOnlyList<string>("[\"abc, \"def\"]", "{\"a:1, \"b\":2}", "{\"a\":\"b, \"c\":\"d\"}", "\"a\\\\\\\"b\"", "[\"a\\\\\", \"b\"]", "{\"a\\\\\":\"\\\\\"}", "{\"a\\\"\":1}", "[\"x\",\"a\\\"b\"]", "\"a\"b\"", "{\"a\"x\"b\":1}");
            int length5 = list5.Count;
            int i5 = 0;
            while (i5 < length5)
            {
                string s6 = Listed.Get(list5, i5);
                i5 = i5 + 1;
                console.Log("`" + s6 + "` -> " + ParseOutcome(s6));
            }
        }
        {
            StringBuilder sb = new StringBuilder();
            {
                int k = 0;
                while (k < 1000)
                {
                    sb.Append("ab");
                    k = k + 1;
                }
            }
            string ab = sb.ToString();
            StringBuilder sb2 = new StringBuilder();
            {
                int k2 = 0;
                while (k2 < 300)
                {
                    sb2.Append("é中😀");
                    k2 = k2 + 1;
                }
            }
            string wide = sb2.ToString();
            IReadOnlyList<IReadOnlyList<string>> longCases = Listed.CreateReadOnlyList<IReadOnlyList<string>>(Listed.CreateReadOnlyList<string>("plain", "\"" + ab + "\"", ab), Listed.CreateReadOnlyList<string>("escape at the end", "\"" + ab + "\\n\"", ab + "\n"), Listed.CreateReadOnlyList<string>("escape at the start", "\"\\t" + ab + "\"", "\t" + ab), Listed.CreateReadOnlyList<string>("escaped quote between", "\"" + ab + "\\\"" + ab + "\"", ab + "\"" + ab), Listed.CreateReadOnlyList<string>("non-ASCII", "\"" + wide + "\"", wide), Listed.CreateReadOnlyList<string>("non-ASCII and an escape", "\"" + wide + "\\u00e9" + wide + "\"", wide + "é" + wide));
            {
                int length6 = longCases.Count;
                int i6 = 0;
                while (i6 < length6)
                {
                    IReadOnlyList<string> c = Listed.Get(longCases, i6);
                    i6 = i6 + 1;
                    IJsonSyntaxTree? tree;
                    try
                    {
                        tree = JsonGlobal.ParseJson(Listed.Get(c, 1));
                    }
                    catch
                    {
                        tree = null;
                    }
                    IJsonSyntaxTree? keyTree;
                    try
                    {
                        keyTree = JsonGlobal.ParseJson("{" + Listed.Get(c, 1) + ":0}");
                    }
                    catch
                    {
                        keyTree = null;
                    }
                    console.Log("long, " + Listed.Get(c, 0) + ": " + (tree != null && tree is JsonString && ((JsonString)tree).Content == Listed.Get(c, 2) ? "true" : "false") + ", as a key: " + (keyTree != null && keyTree is JsonObject && ((JsonObject)keyTree).Properties.ContainsKey(Listed.Get(c, 2)) ? "true" : "false"));
                }
            }
            console.Log("long, unclosed: " + ParseOutcome("\"" + ab));
            string badEscape = ParseOutcome("\"" + ab + "\\x" + ab + "\"");
            console.Log("long, bad escape: " + (badEscape == "error: Expected escape sequence, but got `" + ab + "\"`" ? "true" : "false"));
        }
        {
            IReadOnlyList<string> list6 = Listed.CreateReadOnlyList<string>("0", "-0", "7", "-7", "100", "1000000", "123456789", "-123456789", "999999999", "-999999999", "1000000000", "-1000000000", "1234567890", "2147483647", "2147483648", "-2147483648", "-2147483649", "9223372036854775807", "-9223372036854775807", "9223372036854775808", "-9223372036854775809", "99999999999999999999", "12345678901234567890123", "[999999999,1000000000,-1234567890]", "[12345678901234567890,2]", "{\"n\":-2147483649}", "1.8e308", "1e999", "-1e999", "123456789 ", "1234567890 ", "[-0,0]");
            int length7 = list6.Count;
            int i7 = 0;
            while (i7 < length7)
            {
                string s7 = Listed.Get(list6, i7);
                i7 = i7 + 1;
                console.Log("`" + s7 + "` -> " + ParseOutcome(s7));
            }
        }
        {
            IJsonSyntaxTree? negativeZero;
            try
            {
                negativeZero = JsonGlobal.ParseJson("-0");
            }
            catch
            {
                negativeZero = null;
            }
            string negativeZeroFloat = negativeZero != null && negativeZero is JsonInt32 ? FormatFloat64((double)((JsonInt32)negativeZero).Content) : "?";
            console.Log("`-0` as Float64: " + negativeZeroFloat);
        }
        IReadOnlyList<string> floatCases = Listed.CreateReadOnlyList<string>("0.5", "-0.5", "0.0", "-0.0", "2147483647.0", "123456789012.5", "9223372036854775807.5", "0.0000001", "1.25e3", "1E-2", "1e+2", "1e5", "0e0", "0E+0", "-0e-0", "1e-400", "1.7976931348623157e308", "123456789e2", "-123456789.5", "1234567890e0", "-1234567890.5");
        IReadOnlyList<double> floatValues = Listed.CreateReadOnlyList<double>(0.5, -0.5, 0.0, -0.0, 2147483647.0, 123456789012.5, 9.223372036854776e18, 1e-7, 1250.0, 0.01, 100.0, 100000.0, 0.0, 0.0, -0.0, 0.0, 1.7976931348623157e308, 12345678900.0, -123456789.5, 1234567890.0, -1234567890.5);
        {
            int k3 = 0;
            while (k3 < floatCases.Count)
            {
                string s8 = Listed.Get(floatCases, k3);
                IJsonSyntaxTree? tree2;
                try
                {
                    tree2 = JsonGlobal.ParseJson(s8);
                }
                catch
                {
                    tree2 = null;
                }
                bool ok = tree2 != null && tree2 is JsonFloat64 && FormatFloat64(((JsonFloat64)tree2).Content) == FormatFloat64(Listed.Get(floatValues, k3));
                console.Log("`" + s8 + "` -> " + (ok ? "f64 as expected" : ParseOutcome(s8)));
                k3 = k3 + 1;
            }
        }
        {
            IReadOnlyList<string> list7 = Listed.CreateReadOnlyList<string>("01", "00", "-01", "007", "0x10", "-", "- 1", "--1", "+1", ".5", "-.5", "-a", "1.", "1.e5", "1.5.2", "1e", "1E", "1e+", "1.0e-", "0.5e+", "1ee5", "1e5e5", "12a");
            int length8 = list7.Count;
            int i8 = 0;
            while (i8 < length8)
            {
                string s9 = Listed.Get(list7, i8);
                i8 = i8 + 1;
                console.Log("`" + s9 + "` -> " + ParseOutcome(s9));
            }
        }
        {
            IReadOnlyList<string> list8 = Listed.CreateReadOnlyList<string>("true", "false", "null", "tru", "nul", "fals", "nulll", "falsey", "True", "NaN", "Infinity", "-Infinity", "true false", "", " ", "{}", "[]", " { \"a\" : 1 , \"b\" : [ true , false , null ] } ", "{\"a\":1,\"a\":2,\"b\":3,\"a\":4}", "{\"k\":{\"k\":{\"k\":[]}},\"j\":{}}", "[{\"id\":1,\"name\":\"x\"},{\"id\":2,\"name\":\"y\",\"tags\":[\"a\",\"b\"]}]", "{", "{\"a\"", "{\"a\":", "{\"a\":1", "{\"a\":1,", "{\"a\" 1}", "{\"a\":}", "{\"a\":1,}", "{\"a\":1 \"b\":2}", "{,}", "{1:2}", "[", "[1", "[1,", "[1,2", "[1 2]", "[\"a\" \"b\"]", "[1]x");
            int length9 = list8.Count;
            int i9 = 0;
            while (i9 < length9)
            {
                string s10 = Listed.Get(list8, i9);
                i9 = i9 + 1;
                console.Log("`" + s10 + "` -> " + ParseOutcome(s10));
            }
        }
        console.Log("spaces: " + ParseOutcome(" \t\n\r[\t1\n,\r2 ] \n"));
    }
}
