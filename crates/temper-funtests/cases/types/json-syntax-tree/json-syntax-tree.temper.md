# Parse JSON tests

(These tests should probably be `test { ... }` blocks in std/json.temper.md
but we don't auto-run those on all backends as of this writing: 2024-8)

    let {
      JsonArray,
      JsonBoolean,
      JsonFloat64,
      JsonInt32,
      JsonInt64,
      JsonNull,
      JsonNumeric,
      JsonNumericToken,
      JsonObject,
      JsonString,
      JsonSyntaxTree,
      JsonSyntaxTreeProducer,
      JsonTextProducer,
      OrNullJsonAdapter,
      NullInterchangeContext,
      int32JsonAdapter,
      int64JsonAdapter,
      parseJson,
      parseJsonToProducer,
    } = import("std/json");

## Empty list

    for (let s of ['[]', ' [] ', ' [ ] ', '[1]', 'null']) {
      let jsonValue: JsonSyntaxTree? = parseJson(s) orelse null;
      console.log(
        "`${s}` is empty array: ${
          (jsonValue is JsonArray && jsonValue.elements.isEmpty).toString()
        }"
      );
    }

```log
`[]` is empty array: true
` [] ` is empty array: true
` [ ] ` is empty array: true
`[1]` is empty array: false
`null` is empty array: false
```

## Malformed "lists"

    for (let s of ['[', ']', '[,]', '[]]', '[1,]', '[1,,2]']) {
      var bubbled = false;
      let p = new JsonSyntaxTreeProducer();
      parseJsonToProducer(s, p);
      p.toJsonSyntaxTree() orelse do { bubbled = true; }
      let error = p.jsonError;
      console.log(
        "`${s}` has${if (bubbled) { "" } else { " no" }} error: ${error ?? "MISSING ERROR"}"
      );
    }

```log
`[` has error: Expected ']', but got end-of-file
`]` has error: Expected JSON value, but got `]`
`[,]` has error: Expected JSON value, but got `,]`
`[]]` has error: Extraneous JSON `]`
`[1,]` has error: Expected JSON value, but got `]`
`[1,,2]` has error: Expected JSON value, but got `,2]`
```

## String encoding

Encoding a string mirrors the behaviour of JavaScript's *JSON.stringify*
so that our output can exactly match that of a platform where code-size
is so important that shipping a JSON encoder/decoder is a bad idea.

    let selectCodePoints = "\x00\x01\x02\x03\x04\x05\x06\x07\x08\x09\x0a\x0b\x0c\x0d\x0e\x0f\x10\x11\x12\x13\x14\x15\x16\x17\x18\x19\x1a\x1b\x1c\x1d\x1e\x1f\x20-\u{10000}-\ue000-\ud7ff\u2028\u2029\u0085";

That string contains all ASCII control characters, a number of code-points
that often trigger boundary conditions, non-ASCII line terminators, and a
supplementary code point. We can't test orphaned surrogates from pure Temper
because Temper itself can only create strings with valid Unicode.

    do {
      let p = new JsonTextProducer(NullInterchangeContext.instance);
      p.stringValue(selectCodePoints);
      console.log(
        "string with select code points: ${
          p.toJsonString() orelse "?!"
        }"
      );
    }

The output below was derived by running JavaScript *JSON.stringify*.

```log
string with select code points: "\u0000\u0001\u0002\u0003\u0004\u0005\u0006\u0007\b\t\n\u000b\f\r\u000e\u000f\u0010\u0011\u0012\u0013\u0014\u0015\u0016\u0017\u0018\u0019\u001a\u001b\u001c\u001d\u001e\u001f -𐀀--퟿  "
```

## Nullable fields

The *OrNullJsonAdapter* maps between JSON `null` and Temper `null`.
It's used in `@json` generation of adapters for classes with nullable fields.
`null` type parameters are a throny translation issue in some backends
(especially C# and its generic reification and bounded monomorphization).

Let's encode and decode a JSON object with one null property and one-non-null.

    do {
      let p = new JsonTextProducer(NullInterchangeContext.instance);
      p.startObject();
      let intOrNullAdapter = new OrNullJsonAdapter<Int>(Int.jsonAdapter());
      var x: Int? = null;
      var y: Int? = 123;
      p.objectKey("x");
      intOrNullAdapter.encodeToJson(x, p);
      p.objectKey("y");
      intOrNullAdapter.encodeToJson(y, p);
      p.endObject();

      console.log(p.toJsonString());
    }

```log
{"x":null,"y":123}
```

Now to decode:

    do {
      let s = '{"x":null,"y":123,"z":123456789012}';
      let ast = parseJson(s);

      let obj = ast as JsonObject;
      let xAst = obj.propertyValueOrBubble("x");
      let yAst = obj.propertyValueOrBubble("y");

      console.log("for x, got JSON null: ${xAst is JsonNull}");
      console.log("for y, got JSON numeric: ${yAst is JsonNumeric}");

      let intOrNullAdapter = new OrNullJsonAdapter<Int>(Int.jsonAdapter());
      let x: Int? = intOrNullAdapter.decodeFromJson(xAst, NullInterchangeContext.instance);
      let y: Int? = intOrNullAdapter.decodeFromJson(yAst, NullInterchangeContext.instance);

      console.log("x ?? -1 -> ${x ?? -1}");
      console.log("y ?? -1 -> ${y ?? -1}");

Also prove that Int64 works.

      let zAst = obj.propertyValueOrBubble("z");
      let int64OrNullAdapter = new OrNullJsonAdapter<Int64>(Int64.jsonAdapter());
      let z: Int64? = int64OrNullAdapter.decodeFromJson(zAst, NullInterchangeContext.instance);
      console.log("z ?? -1 -> ${z ?? -1i64}");
    }

```log
for x, got JSON null: true
for y, got JSON numeric: true
x ?? -1 -> -1
y ?? -1 -> 123
z ?? -1 -> 123456789012
```

## Parsing can normalize JSON

If we just parse JSON straight to a JSON text producer, we get the original JSON but normalized.

    let normalJson = new JsonTextProducer();
    parseJsonToProducer(
      """
      "{
      "  "foo": "bar",
      "  "baz": [
      "    "boo",
      "    { "f": 1, "a": null, "r": 123.0 }
      "  ]
      "}
      ,
      normalJson,
    );
    console.log("Normalized:");
    console.log(normalJson.toJsonString());

```log
Normalized:
{"foo":"bar","baz":["boo",{"f":1,"a":null,"r":123.0}]}
```

## Parsing, case by case

Each case below gives its tree, with each node's type, or its error,
whose message quotes the rest of the text, so it also says where the
error is. `"abc"#3` is a string of 3 code points.

    let quoteJson(s: String): String {
      let p = new JsonTextProducer();
      p.stringValue(s);
      p.toJsonString() orelse "?!"
    }

    let describeJson(t: JsonSyntaxTree): String {
      when (t) {
        is JsonObject -> do {
          let parts = new ListBuilder<String>();
          t.properties.forEach { k: String, vs: List<JsonSyntaxTree> =>
            parts.add("${quoteJson(k)}:[${vs.join(",") { v => describeJson(v) }}]");
          }
          "{${parts.join(",") { p => p }}}"
        }
        is JsonArray -> "[${t.elements.join(",") { v => describeJson(v) }}]";
        is JsonString -> "${quoteJson(t.content)}#${
          t.content.countBetween(String.begin, t.content.end).toString()
        }";
        is JsonInt32 -> "i32 ${t.content.toString()}";
        is JsonInt64 -> "i64 ${t.content.toString()}";
        is JsonFloat64 -> "f64 ${t.content.toString()}";
        is JsonNumericToken -> "token ${t.content}";
        is JsonBoolean -> t.content.toString();
        is JsonNull -> "null";
        else -> "?";
      }
    }

    let parseOutcome(s: String): String {
      let p = new JsonSyntaxTreeProducer();
      parseJsonToProducer(s, p);
      let error = p.jsonError;
      if (error != null) {
        return "error: ${error}";
      }
      describeJson(p.toJsonSyntaxTree()) orelse "MISSING ERROR"
    }

Strings, with and without escapes, as values and as keys. Escaped lone
surrogates (`"\uD83D"`, `"\uDE00"`) are left out: they panic on some
backends (t2197).

    for (let s of [
      '""', '"abc"', '"😀é中"', '{"😀":"中"}', '"/"', '"\\/"',
      '"a\\"b"', '"\\""', '"\\\\"', '"a\\\\"', '"\\\\a"',
      '"a\\\\b\\/c\\b\\f\\n\\r\\t"', '"\\u0041\\u00e9\\u4e2d"',
      '"\\u00E9\\u00e9"', '"ab\\u0063"', '"\\uD83D\\uDE00"',
      '"\\ud83d\\ude00"', '"\\uD83D\\uDE00x"', '"x\\uD83D\\uDE00"',
      '["a","b\\n",""]', '{"a\\nb":"c\\td"}', '{"\\u0041":1}',
      '{"":1,"":""}', '"abc" ',
    ]) {
      console.log("`${s}` -> ${parseOutcome(s)}");
    }

```log
`""` -> ""#0
`"abc"` -> "abc"#3
`"😀é中"` -> "😀é中"#3
`{"😀":"中"}` -> {"😀":["中"#1]}
`"/"` -> "/"#1
`"\/"` -> "/"#1
`"a\"b"` -> "a\"b"#3
`"\""` -> "\""#1
`"\\"` -> "\\"#1
`"a\\"` -> "a\\"#2
`"\\a"` -> "\\a"#2
`"a\\b\/c\b\f\n\r\t"` -> "a\\b/c\b\f\n\r\t"#10
`"\u0041\u00e9\u4e2d"` -> "Aé中"#3
`"\u00E9\u00e9"` -> "éé"#2
`"ab\u0063"` -> "abc"#3
`"\uD83D\uDE00"` -> "😀"#1
`"\ud83d\ude00"` -> "😀"#1
`"\uD83D\uDE00x"` -> "😀x"#2
`"x\uD83D\uDE00"` -> "x😀"#2
`["a","b\n",""]` -> ["a"#1,"b\n"#2,""#0]
`{"a\nb":"c\td"}` -> {"a\nb":["c\td"#3]}
`{"\u0041":1}` -> {"A":[i32 1]}
`{"":1,"":""}` -> {"":[i32 1,""#0]}
`"abc" ` -> "abc"#3
```

Bad strings. Raw control characters inside strings are left out: std
accepts them, though JSON doesn't (t2197).

    for (let s of [
      '"abc', '"', '"a\\', '"\\', '"\\u', '"\\u00"', '"\\u004"x',
      '"\\u12"', '"\\u12g4"', '"a\\x"', '"\\U0041"', '"\\0"',
      '"abc"def', '{"a\\', '{"a', '{"', '{"a":"b',
    ]) {
      console.log("`${s}` -> ${parseOutcome(s)}");
    }

```log
`"abc` -> error: Expected ", but got end-of-file
`"` -> error: Expected ", but got end-of-file
`"a\` -> error: Expected escape sequence, but got end-of-file
`"\` -> error: Expected escape sequence, but got end-of-file
`"\u` -> error: Expected four hex digits, but got end-of-file
`"\u00"` -> error: Expected four hex digits, but got `00"`
`"\u004"x` -> error: Expected four hex digits, but got `x`
`"\u12"` -> error: Expected four hex digits, but got `12"`
`"\u12g4"` -> error: Expected four hex digits, but got `"`
`"a\x"` -> error: Expected escape sequence, but got `"`
`"\U0041"` -> error: Expected escape sequence, but got `0041"`
`"\0"` -> error: Expected escape sequence, but got `"`
`"abc"def` -> error: Extraneous JSON `def`
`{"a\` -> error: Expected escape sequence, but got end-of-file
`{"a` -> error: Expected ", but got end-of-file
`{"` -> error: Expected ", but got end-of-file
`{"a":"b` -> error: Expected ", but got end-of-file
```

The parser finds a string's end by searching for the next quote, so an
escaped quote, an escaped backslash before the closing quote, or the
next string's opening quote after an unclosed one must each end up where
the general loop puts them.

    for (let s of [
      '["abc, "def"]', '{"a:1, "b":2}', '{"a":"b, "c":"d"}',
      '"a\\\\\\"b"', '["a\\\\", "b"]', '{"a\\\\":"\\\\"}',
      '{"a\\"":1}', '["x","a\\"b"]', '"a"b"', '{"a"x"b":1}',
    ]) {
      console.log("`${s}` -> ${parseOutcome(s)}");
    }

```log
`["abc, "def"]` -> error: Expected ']', but got `def"]`
`{"a:1, "b":2}` -> error: Expected ':', but got `b":2}`
`{"a":"b, "c":"d"}` -> error: Expected '}', but got `c":"d"}`
`"a\\\"b"` -> "a\\\"b"#4
`["a\\", "b"]` -> ["a\\"#2,"b"#1]
`{"a\\":"\\"}` -> {"a\\":["\\"#1]}
`{"a\"":1}` -> {"a\"":[i32 1]}
`["x","a\"b"]` -> ["x"#1,"a\"b"#3]
`"a"b"` -> error: Extraneous JSON `b"`
`{"a"x"b":1}` -> error: Expected ':', but got `x"b":1}`
```

Long strings take the same paths as short ones.

    do {
      let sb = new StringBuilder();
      for (var k = 0; k < 1000; k += 1) { sb.append("ab") }
      let ab = sb.toString();
      let sb2 = new StringBuilder();
      for (var k = 0; k < 300; k += 1) { sb2.append("é中😀") }
      let wide = sb2.toString();
      let longCases: List<List<String>> = [
        ["plain", "\"${ab}\"", ab],
        ["escape at the end", "\"${ab}\\n\"", "${ab}\n"],
        ["escape at the start", "\"\\t${ab}\"", "\t${ab}"],
        ["escaped quote between", "\"${ab}\\\"${ab}\"", "${ab}\"${ab}"],
        ["non-ASCII", "\"${wide}\"", wide],
        ["non-ASCII and an escape", "\"${wide}\\u00e9${wide}\"", "${wide}é${wide}"],
      ];
      for (let c of longCases) {
        let tree = parseJson(c[1]) orelse null;
        let keyTree = parseJson("{${c[1]}:0}") orelse null;
        console.log("long, ${c[0]}: ${
          (tree is JsonString && tree.content == c[2]).toString()
        }, as a key: ${
          (keyTree is JsonObject && keyTree.properties.has(c[2])).toString()
        }");
      }
      console.log("long, unclosed: ${parseOutcome("\"${ab}")}");
      let badEscape = parseOutcome("\"${ab}\\x${ab}\"");
      console.log("long, bad escape: ${
        (badEscape == "error: Expected escape sequence, but got `${ab}\"`").toString()
      }");
    }

```log
long, plain: true, as a key: true
long, escape at the end: true, as a key: true
long, escape at the start: true, as a key: true
long, escaped quote between: true, as a key: true
long, non-ASCII: true, as a key: true
long, non-ASCII and an escape: true, as a key: true
long, unclosed: error: Expected ", but got end-of-file
long, bad escape: true
```

Numbers: which kind each becomes, at every limit. The smallest *Int64*,
`-9223372036854775808`, is left out: std gives a numeric token for it
(t2197).

    for (let s of [
      '0', '-0', '7', '-7', '100', '1000000', '123456789', '-123456789',
      '999999999', '-999999999', '1000000000', '-1000000000',
      '1234567890', '2147483647', '2147483648', '-2147483648',
      '-2147483649', '9223372036854775807', '-9223372036854775807',
      '9223372036854775808', '-9223372036854775809',
      '99999999999999999999', '12345678901234567890123',
      '[999999999,1000000000,-1234567890]', '[12345678901234567890,2]',
      '{"n":-2147483649}', '1.8e308', '1e999', '-1e999',
      '123456789 ', '1234567890 ', '[-0,0]',
    ]) {
      console.log("`${s}` -> ${parseOutcome(s)}");
    }

    // A negative zero would print as 0 on JS as an Int, but not as a Float64.
    // In a block, since Python misses the narrowing at top level (t2239).
    do {
      let negativeZero = parseJson("-0") orelse null;
      let negativeZeroFloat = if (negativeZero is JsonInt32) {
        negativeZero.content.toFloat64().toString()
      } else { "?" };
      console.log("`-0` as Float64: ${negativeZeroFloat}");
    }

```log
`0` -> i32 0
`-0` -> i32 0
`7` -> i32 7
`-7` -> i32 -7
`100` -> i32 100
`1000000` -> i32 1000000
`123456789` -> i32 123456789
`-123456789` -> i32 -123456789
`999999999` -> i32 999999999
`-999999999` -> i32 -999999999
`1000000000` -> i32 1000000000
`-1000000000` -> i32 -1000000000
`1234567890` -> i32 1234567890
`2147483647` -> i32 2147483647
`2147483648` -> i64 2147483648
`-2147483648` -> i32 -2147483648
`-2147483649` -> i64 -2147483649
`9223372036854775807` -> i64 9223372036854775807
`-9223372036854775807` -> i64 -9223372036854775807
`9223372036854775808` -> token 9223372036854775808
`-9223372036854775809` -> token -9223372036854775809
`99999999999999999999` -> token 99999999999999999999
`12345678901234567890123` -> token 12345678901234567890123
`[999999999,1000000000,-1234567890]` -> [i32 999999999,i32 1000000000,i32 -1234567890]
`[12345678901234567890,2]` -> [token 12345678901234567890,i32 2]
`{"n":-2147483649}` -> {"n":[i64 -2147483649]}
`1.8e308` -> token 1.8e308
`1e999` -> token 1e999
`-1e999` -> token -1e999
`123456789 ` -> i32 123456789
`1234567890 ` -> i32 1234567890
`[-0,0]` -> [i32 0,i32 0]
`-0` as Float64: 0.0
```

Numbers with a fraction or an exponent become *Float64*, each compared
with the value of a Temper literal, since backends spell some of them
differently in *toString*.

    let floatCases: List<String> = [
      '0.5', '-0.5', '0.0', '-0.0', '2147483647.0', '123456789012.5',
      '9223372036854775807.5', '0.0000001', '1.25e3', '1E-2', '1e+2', '1e5',
      '0e0', '0E+0', '-0e-0', '1e-400', '1.7976931348623157e308',
      '123456789e2', '-123456789.5', '1234567890e0', '-1234567890.5',
    ];
    let floatValues: List<Float64> = [
      0.5, -0.5, 0.0, -0.0, 2147483647.0, 123456789012.5,
      9223372036854775807.5, 0.0000001, 1250.0, 0.01, 100.0, 100000.0,
      0.0, 0.0, -0.0, 0.0, 1.7976931348623157e308,
      12345678900.0, -123456789.5, 1234567890.0, -1234567890.5,
    ];
    for (var k = 0; k < floatCases.length; k += 1) {
      let s = floatCases[k];
      let tree = parseJson(s) orelse null;
      // toString tells 0.0 from -0.0, which == doesn't.
      let ok = tree is JsonFloat64 &&
        tree.content.toString() == floatValues[k].toString();
      console.log("`${s}` -> ${if (ok) { "f64 as expected" } else { parseOutcome(s) }}");
    }

```log
`0.5` -> f64 as expected
`-0.5` -> f64 as expected
`0.0` -> f64 as expected
`-0.0` -> f64 as expected
`2147483647.0` -> f64 as expected
`123456789012.5` -> f64 as expected
`9223372036854775807.5` -> f64 as expected
`0.0000001` -> f64 as expected
`1.25e3` -> f64 as expected
`1E-2` -> f64 as expected
`1e+2` -> f64 as expected
`1e5` -> f64 as expected
`0e0` -> f64 as expected
`0E+0` -> f64 as expected
`-0e-0` -> f64 as expected
`1e-400` -> f64 as expected
`1.7976931348623157e308` -> f64 as expected
`123456789e2` -> f64 as expected
`-123456789.5` -> f64 as expected
`1234567890e0` -> f64 as expected
`-1234567890.5` -> f64 as expected
```

Bad numbers, including leading zeros.

    for (let s of [
      '01', '00', '-01', '007', '0x10', '-', '- 1', '--1', '+1', '.5',
      '-.5', '-a', '1.', '1.e5', '1.5.2', '1e', '1E', '1e+', '1.0e-',
      '0.5e+', '1ee5', '1e5e5', '12a',
    ]) {
      console.log("`${s}` -> ${parseOutcome(s)}");
    }

```log
`01` -> error: Extraneous JSON `1`
`00` -> error: Extraneous JSON `0`
`-01` -> error: Extraneous JSON `1`
`007` -> error: Extraneous JSON `07`
`0x10` -> error: Extraneous JSON `x10`
`-` -> error: Expected digit, but got end-of-file
`- 1` -> error: Expected digit, but got ` 1`
`--1` -> error: Expected digit, but got `-1`
`+1` -> error: Expected JSON value, but got `+1`
`.5` -> error: Expected digit, but got `.5`
`-.5` -> error: Expected digit, but got `.5`
`-a` -> error: Expected digit, but got `a`
`1.` -> error: Expected digit, but got end-of-file
`1.e5` -> error: Expected digit, but got `e5`
`1.5.2` -> error: Extraneous JSON `.2`
`1e` -> error: Expected sign or digit, but got end-of-file
`1E` -> error: Expected sign or digit, but got end-of-file
`1e+` -> error: Expected exponent digit, but got end-of-file
`1.0e-` -> error: Expected exponent digit, but got end-of-file
`0.5e+` -> error: Expected exponent digit, but got end-of-file
`1ee5` -> error: Expected exponent digit, but got `e5`
`1e5e5` -> error: Extraneous JSON `e5`
`12a` -> error: Extraneous JSON `a`
```

Keywords, containers, and errors at each place in them.

    for (let s of [
      'true', 'false', 'null', 'tru', 'nul', 'fals', 'nulll', 'falsey',
      'True', 'NaN', 'Infinity', '-Infinity', 'true false', '', ' ',
      '{}', '[]', ' { "a" : 1 , "b" : [ true , false , null ] } ',
      '{"a":1,"a":2,"b":3,"a":4}', '{"k":{"k":{"k":[]}},"j":{}}',
      '[{"id":1,"name":"x"},{"id":2,"name":"y","tags":["a","b"]}]',
      '{', '{"a"', '{"a":', '{"a":1', '{"a":1,', '{"a" 1}', '{"a":}',
      '{"a":1,}', '{"a":1 "b":2}', '{,}', '{1:2}', '[', '[1', '[1,',
      '[1,2', '[1 2]', '["a" "b"]', '[1]x',
    ]) {
      console.log("`${s}` -> ${parseOutcome(s)}");
    }

    console.log("spaces: ${parseOutcome(" \t\n\r[\t1\n,\r2 ] \n")}");

```log
`true` -> true
`false` -> false
`null` -> null
`tru` -> error: Expected `false` or `true`, but got `tru`
`nul` -> error: Expected `null`, but got `nul`
`fals` -> error: Expected `false` or `true`, but got `fals`
`nulll` -> error: Extraneous JSON `l`
`falsey` -> error: Extraneous JSON `y`
`True` -> error: Expected JSON value, but got `True`
`NaN` -> error: Expected JSON value, but got `NaN`
`Infinity` -> error: Expected JSON value, but got `Infinity`
`-Infinity` -> error: Expected digit, but got `Infinity`
`true false` -> error: Extraneous JSON `false`
`` -> error: Expected JSON value, but got end-of-file
` ` -> error: Expected JSON value, but got end-of-file
`{}` -> {}
`[]` -> []
` { "a" : 1 , "b" : [ true , false , null ] } ` -> {"a":[i32 1],"b":[[true,false,null]]}
`{"a":1,"a":2,"b":3,"a":4}` -> {"a":[i32 1,i32 2,i32 4],"b":[i32 3]}
`{"k":{"k":{"k":[]}},"j":{}}` -> {"k":[{"k":[{"k":[[]]}]}],"j":[{}]}
`[{"id":1,"name":"x"},{"id":2,"name":"y","tags":["a","b"]}]` -> [{"id":[i32 1],"name":["x"#1]},{"id":[i32 2],"name":["y"#1],"tags":[["a"#1,"b"#1]]}]
`{` -> error: Expected '}', but got end-of-file
`{"a"` -> error: Expected ':', but got end-of-file
`{"a":` -> error: Expected JSON value, but got end-of-file
`{"a":1` -> error: Expected '}', but got end-of-file
`{"a":1,` -> error: Expected ", but got end-of-file
`{"a" 1}` -> error: Expected ':', but got `1}`
`{"a":}` -> error: Expected JSON value, but got `}`
`{"a":1,}` -> error: Expected ", but got `}`
`{"a":1 "b":2}` -> error: Expected '}', but got `"b":2}`
`{,}` -> error: Expected ", but got `,}`
`{1:2}` -> error: Expected ", but got `1:2}`
`[` -> error: Expected ']', but got end-of-file
`[1` -> error: Expected ']', but got end-of-file
`[1,` -> error: Expected JSON value, but got end-of-file
`[1,2` -> error: Expected ']', but got end-of-file
`[1 2]` -> error: Expected ']', but got `2]`
`["a" "b"]` -> error: Expected ']', but got `"b"]`
`[1]x` -> error: Extraneous JSON `x`
spaces: [i32 1,i32 2]
```
