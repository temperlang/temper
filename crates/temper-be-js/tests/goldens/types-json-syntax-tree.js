import {
  float64ToString,
  listedGet,
  listedJoin,
  mappedForEach,
  requireInstanceOf,
  stringCountBetween,
} from "@temperlang/core";
import {
  InterchangeContext,
  JsonArray,
  JsonBoolean,
  JsonFloat64,
  JsonInt32,
  JsonInt64,
  JsonNull,
  JsonNumeric,
  JsonNumericToken,
  JsonObject,
  JsonProducer,
  JsonString,
  JsonSyntaxTree,
  JsonSyntaxTreeProducer,
  JsonTextProducer,
  NullInterchangeContext,
  OrNullJsonAdapter,
  int32JsonAdapter,
  int64JsonAdapter,
  parseJson,
  parseJsonToProducer,
} from "@temperlang/std/json";

/**
 * @param {string} s
 * @returns {string}
 */
function quoteJson(s) {
  const p = new JsonTextProducer();
  p.stringValue(s);
  try {
    return p.toJsonString();
  } catch {
    return "?!";
  }
}

/**
 * @param {JsonSyntaxTree} t
 * @returns {string}
 */
function describeJson(t) {
  {
    if (t instanceof JsonObject) {
      /** @type {string[]} */
      const parts = [];
      /**
       * @param {string} k
       * @param {readonly JsonSyntaxTree[]} vs
       */
      function fn(k, vs) {
        parts.push(`${quoteJson(k)}:[${listedJoin(/** @type {JsonSyntaxTree[]} */ (vs), ",", (v) => describeJson(v))}]`);
      }
      mappedForEach(/** @type {JsonObject} */ (/** @type {unknown} */ (t)).properties, fn);
      return `{${listedJoin(parts, ",", (p) => p)}}`;
    } else if (t instanceof JsonArray) {
      return `[${listedJoin(/** @type {JsonSyntaxTree[]} */ (/** @type {JsonArray} */ (/** @type {unknown} */ (t)).elements), ",", (v) => describeJson(v))}]`;
    } else if (t instanceof JsonString) {
      return `${quoteJson(/** @type {JsonString} */ (/** @type {unknown} */ (t)).content)}#${stringCountBetween(/** @type {JsonString} */ (/** @type {unknown} */ (t)).content, 0, /** @type {JsonString} */ (/** @type {unknown} */ (t)).content.length)}`;
    } else if (t instanceof JsonInt32) {
      return `i32 ${/** @type {JsonInt32} */ (/** @type {unknown} */ (t)).content}`;
    } else if (t instanceof JsonInt64) {
      return `i64 ${/** @type {JsonInt64} */ (/** @type {unknown} */ (t)).content.toString()}`;
    } else if (t instanceof JsonFloat64) {
      return `f64 ${float64ToString(/** @type {JsonFloat64} */ (/** @type {unknown} */ (t)).content)}`;
    } else if (t instanceof JsonNumericToken) {
      return `token ${/** @type {JsonNumericToken} */ (/** @type {unknown} */ (t)).content}`;
    } else if (t instanceof JsonBoolean) {
      return /** @type {JsonBoolean} */ (/** @type {unknown} */ (t)).content.toString();
    } else if (t instanceof JsonNull) {
      return "null";
    } else {
      return "?";
    }
  }
}

/**
 * @param {string} s
 * @returns {string}
 */
function parseOutcome(s) {
  const p = new JsonSyntaxTreeProducer();
  parseJsonToProducer(s, /** @type {JsonProducer} */ (/** @type {unknown} */ (p)));
  const error = p.jsonError;
  if (error != null) {
    return `error: ${error}`;
  }
  try {
    return describeJson(p.toJsonSyntaxTree());
  } catch {
    return "MISSING ERROR";
  }
}

{
  /** @type {readonly string[]} */
  const list = Object.freeze(["[]", " [] ", " [ ] ", "[1]", "null"]);
  const length = list.length;
  let i = 0;
  while (i < length) {
    const s = listedGet(/** @type {string[]} */ (list), i);
    i = (i + 1) | 0;
    /** @type {JsonSyntaxTree | null} */
    let jsonValue;
    try {
      jsonValue = parseJson(s);
    } catch {
      jsonValue = null;
    }
    console.log(`\`${s}\` is empty array: ${jsonValue != null && jsonValue instanceof JsonArray && !/** @type {JsonArray} */ (/** @type {unknown} */ (jsonValue)).elements.length}`);
  }
}
{
  /** @type {readonly string[]} */
  const list2 = Object.freeze(["[", "]", "[,]", "[]]", "[1,]", "[1,,2]"]);
  const length2 = list2.length;
  let i2 = 0;
  while (i2 < length2) {
    const s2 = listedGet(/** @type {string[]} */ (list2), i2);
    i2 = (i2 + 1) | 0;
    let bubbled = false;
    const p = new JsonSyntaxTreeProducer();
    parseJsonToProducer(s2, /** @type {JsonProducer} */ (/** @type {unknown} */ (p)));
    try {
      p.toJsonSyntaxTree();
    } catch {
      bubbled = true;
    }
    const error = p.jsonError;
    console.log(`\`${s2}\` has${bubbled ? "" : " no"} error: ${error == null ? "MISSING ERROR" : error}`);
  }
}
const selectCodePoints = "\x00\x01\x02\x03\x04\x05\x06\x07\x08\t\n\x0b\x0c\r\x0e\x0f\x10\x11\x12\x13\x14\x15\x16\x17\x18\x19\x1a\x1b\x1c\x1d\x1e\x1f -𐀀--퟿\u2028\u2029\x85";
{
  const p2 = new JsonTextProducer(/** @type {InterchangeContext} */ (/** @type {unknown} */ (NullInterchangeContext.instance)));
  p2.stringValue(selectCodePoints);
  /** @type {string} */
  let t$0;
  try {
    t$0 = p2.toJsonString();
  } catch {
    t$0 = "?!";
  }
  console.log(`string with select code points: ${t$0}`);
}
{
  const p3 = new JsonTextProducer(/** @type {InterchangeContext} */ (/** @type {unknown} */ (NullInterchangeContext.instance)));
  p3.startObject();
  /** @type {OrNullJsonAdapter<number>} */
  const intOrNullAdapter = new OrNullJsonAdapter(int32JsonAdapter());
  /** @type {number | null} */
  const x = null;
  const y = 123;
  p3.objectKey("x");
  intOrNullAdapter.encodeToJson(x, /** @type {JsonProducer} */ (/** @type {unknown} */ (p3)));
  p3.objectKey("y");
  intOrNullAdapter.encodeToJson(y, /** @type {JsonProducer} */ (/** @type {unknown} */ (p3)));
  p3.endObject();
  console.log(p3.toJsonString());
}
{
  const s3 = '{"x":null,"y":123,"z":123456789012}';
  const ast = parseJson(s3);
  const obj = requireInstanceOf(ast, JsonObject);
  const xAst = obj.propertyValueOrBubble("x");
  const yAst = obj.propertyValueOrBubble("y");
  console.log(`for x, got JSON null: ${xAst instanceof JsonNull}`);
  console.log(`for y, got JSON numeric: ${yAst instanceof JsonNumeric}`);
  /** @type {OrNullJsonAdapter<number>} */
  const intOrNullAdapter2 = new OrNullJsonAdapter(int32JsonAdapter());
  const x2 = intOrNullAdapter2.decodeFromJson(xAst, /** @type {InterchangeContext} */ (/** @type {unknown} */ (NullInterchangeContext.instance)));
  const y2 = intOrNullAdapter2.decodeFromJson(yAst, /** @type {InterchangeContext} */ (/** @type {unknown} */ (NullInterchangeContext.instance)));
  console.log(`x ?? -1 -> ${x2 == null ? -1 : x2}`);
  console.log(`y ?? -1 -> ${y2 == null ? -1 : y2}`);
  const zAst = obj.propertyValueOrBubble("z");
  /** @type {OrNullJsonAdapter<bigint>} */
  const int64OrNullAdapter = new OrNullJsonAdapter(int64JsonAdapter());
  const z = int64OrNullAdapter.decodeFromJson(zAst, /** @type {InterchangeContext} */ (/** @type {unknown} */ (NullInterchangeContext.instance)));
  console.log(`z ?? -1 -> ${(z == null ? -1n : z).toString()}`);
}
const normalJson = new JsonTextProducer();
parseJsonToProducer('{\n  "foo": "bar",\n  "baz": [\n    "boo",\n    { "f": 1, "a": null, "r": 123.0 }\n  ]\n}\n', /** @type {JsonProducer} */ (/** @type {unknown} */ (normalJson)));
console.log("Normalized:");
console.log(normalJson.toJsonString());
{
  /** @type {readonly string[]} */
  const list3 = Object.freeze(['""', '"abc"', '"😀é中"', '{"😀":"中"}', '"/"', '"\\/"', '"a\\"b"', '"\\""', '"\\\\"', '"a\\\\"', '"\\\\a"', '"a\\\\b\\/c\\b\\f\\n\\r\\t"', '"\\u0041\\u00e9\\u4e2d"', '"\\u00E9\\u00e9"', '"ab\\u0063"', '"\\uD83D\\uDE00"', '"\\ud83d\\ude00"', '"\\uD83D\\uDE00x"', '"x\\uD83D\\uDE00"', '["a","b\\n",""]', '{"a\\nb":"c\\td"}', '{"\\u0041":1}', '{"":1,"":""}', '"abc" ']);
  const length3 = list3.length;
  let i3 = 0;
  while (i3 < length3) {
    const s4 = listedGet(/** @type {string[]} */ (list3), i3);
    i3 = (i3 + 1) | 0;
    console.log(`\`${s4}\` -> ${parseOutcome(s4)}`);
  }
}
{
  /** @type {readonly string[]} */
  const list4 = Object.freeze(['"abc', '"', '"a\\', '"\\', '"\\u', '"\\u00"', '"\\u004"x', '"\\u12"', '"\\u12g4"', '"a\\x"', '"\\U0041"', '"\\0"', '"abc"def', '{"a\\', '{"a', '{"', '{"a":"b']);
  const length4 = list4.length;
  let i4 = 0;
  while (i4 < length4) {
    const s5 = listedGet(/** @type {string[]} */ (list4), i4);
    i4 = (i4 + 1) | 0;
    console.log(`\`${s5}\` -> ${parseOutcome(s5)}`);
  }
}
{
  /** @type {readonly string[]} */
  const list5 = Object.freeze(['["abc, "def"]', '{"a:1, "b":2}', '{"a":"b, "c":"d"}', '"a\\\\\\"b"', '["a\\\\", "b"]', '{"a\\\\":"\\\\"}', '{"a\\"":1}', '["x","a\\"b"]', '"a"b"', '{"a"x"b":1}']);
  const length5 = list5.length;
  let i5 = 0;
  while (i5 < length5) {
    const s6 = listedGet(/** @type {string[]} */ (list5), i5);
    i5 = (i5 + 1) | 0;
    console.log(`\`${s6}\` -> ${parseOutcome(s6)}`);
  }
}
{
  const sb = [""];
  {
    let k = 0;
    while (k < 1000) {
      sb[0] += "ab";
      k = (k + 1) | 0;
    }
  }
  const ab = sb[0];
  const sb2 = [""];
  {
    let k2 = 0;
    while (k2 < 300) {
      sb2[0] += "é中😀";
      k2 = (k2 + 1) | 0;
    }
  }
  const wide = sb2[0];
  /** @type {readonly (readonly string[])[]} */
  const longCases = Object.freeze([Object.freeze(["plain", `"${ab}"`, ab]), Object.freeze(["escape at the end", `"${ab}\\n"`, `${ab}\n`]), Object.freeze(["escape at the start", `"\\t${ab}"`, `\t${ab}`]), Object.freeze(["escaped quote between", `"${ab}\\"${ab}"`, `${ab}"${ab}`]), Object.freeze(["non-ASCII", `"${wide}"`, wide]), Object.freeze(["non-ASCII and an escape", `"${wide}\\u00e9${wide}"`, `${wide}é${wide}`])]);
  {
    const length6 = longCases.length;
    let i6 = 0;
    while (i6 < length6) {
      /** @type {readonly string[]} */
      const c = listedGet(/** @type {(readonly string[])[]} */ (longCases), i6);
      i6 = (i6 + 1) | 0;
      /** @type {JsonSyntaxTree | null} */
      let tree;
      try {
        tree = parseJson(listedGet(/** @type {string[]} */ (c), 1));
      } catch {
        tree = null;
      }
      /** @type {JsonSyntaxTree | null} */
      let keyTree;
      try {
        keyTree = parseJson(`{${listedGet(/** @type {string[]} */ (c), 1)}:0}`);
      } catch {
        keyTree = null;
      }
      console.log(`long, ${listedGet(/** @type {string[]} */ (c), 0)}: ${tree != null && tree instanceof JsonString && /** @type {JsonString} */ (/** @type {unknown} */ (tree)).content === listedGet(/** @type {string[]} */ (c), 2)}, as a key: ${keyTree != null && keyTree instanceof JsonObject && /** @type {JsonObject} */ (/** @type {unknown} */ (keyTree)).properties.has(listedGet(/** @type {string[]} */ (c), 2))}`);
    }
  }
  console.log(`long, unclosed: ${parseOutcome(`"${ab}`)}`);
  const badEscape = parseOutcome(`"${ab}\\x${ab}"`);
  console.log(`long, bad escape: ${badEscape === `error: Expected escape sequence, but got \`${ab}"\``}`);
}
{
  /** @type {readonly string[]} */
  const list6 = Object.freeze(["0", "-0", "7", "-7", "100", "1000000", "123456789", "-123456789", "999999999", "-999999999", "1000000000", "-1000000000", "1234567890", "2147483647", "2147483648", "-2147483648", "-2147483649", "9223372036854775807", "-9223372036854775807", "9223372036854775808", "-9223372036854775809", "99999999999999999999", "12345678901234567890123", "[999999999,1000000000,-1234567890]", "[12345678901234567890,2]", '{"n":-2147483649}', "1.8e308", "1e999", "-1e999", "123456789 ", "1234567890 ", "[-0,0]"]);
  const length7 = list6.length;
  let i7 = 0;
  while (i7 < length7) {
    const s7 = listedGet(/** @type {string[]} */ (list6), i7);
    i7 = (i7 + 1) | 0;
    console.log(`\`${s7}\` -> ${parseOutcome(s7)}`);
  }
}
{
  /** @type {JsonSyntaxTree | null} */
  let negativeZero;
  try {
    negativeZero = parseJson("-0");
  } catch {
    negativeZero = null;
  }
  const negativeZeroFloat = negativeZero != null && negativeZero instanceof JsonInt32 ? float64ToString(/** @type {JsonInt32} */ (/** @type {unknown} */ (negativeZero)).content) : "?";
  console.log(`\`-0\` as Float64: ${negativeZeroFloat}`);
}
/** @type {readonly string[]} */
const floatCases = Object.freeze(["0.5", "-0.5", "0.0", "-0.0", "2147483647.0", "123456789012.5", "9223372036854775807.5", "0.0000001", "1.25e3", "1E-2", "1e+2", "1e5", "0e0", "0E+0", "-0e-0", "1e-400", "1.7976931348623157e308", "123456789e2", "-123456789.5", "1234567890e0", "-1234567890.5"]);
/** @type {readonly number[]} */
const floatValues = Object.freeze([0.5, -0.5, 0.0, -0.0, 2147483647.0, 123456789012.5, 9.223372036854776e18, 1e-7, 1250.0, 0.01, 100.0, 100000.0, 0.0, 0.0, -0.0, 0.0, 1.7976931348623157e308, 12345678900.0, -123456789.5, 1234567890.0, -1234567890.5]);
{
  let k3 = 0;
  while (k3 < floatCases.length) {
    const s8 = listedGet(/** @type {string[]} */ (floatCases), k3);
    /** @type {JsonSyntaxTree | null} */
    let tree2;
    try {
      tree2 = parseJson(s8);
    } catch {
      tree2 = null;
    }
    const ok = tree2 != null && tree2 instanceof JsonFloat64 && float64ToString(/** @type {JsonFloat64} */ (/** @type {unknown} */ (tree2)).content) === float64ToString(listedGet(/** @type {number[]} */ (floatValues), k3));
    console.log(`\`${s8}\` -> ${ok ? "f64 as expected" : parseOutcome(s8)}`);
    k3 = (k3 + 1) | 0;
  }
}
{
  /** @type {readonly string[]} */
  const list7 = Object.freeze(["01", "00", "-01", "007", "0x10", "-", "- 1", "--1", "+1", ".5", "-.5", "-a", "1.", "1.e5", "1.5.2", "1e", "1E", "1e+", "1.0e-", "0.5e+", "1ee5", "1e5e5", "12a"]);
  const length8 = list7.length;
  let i8 = 0;
  while (i8 < length8) {
    const s9 = listedGet(/** @type {string[]} */ (list7), i8);
    i8 = (i8 + 1) | 0;
    console.log(`\`${s9}\` -> ${parseOutcome(s9)}`);
  }
}
{
  /** @type {readonly string[]} */
  const list8 = Object.freeze(["true", "false", "null", "tru", "nul", "fals", "nulll", "falsey", "True", "NaN", "Infinity", "-Infinity", "true false", "", " ", "{}", "[]", ' { "a" : 1 , "b" : [ true , false , null ] } ', '{"a":1,"a":2,"b":3,"a":4}', '{"k":{"k":{"k":[]}},"j":{}}', '[{"id":1,"name":"x"},{"id":2,"name":"y","tags":["a","b"]}]', "{", '{"a"', '{"a":', '{"a":1', '{"a":1,', '{"a" 1}', '{"a":}', '{"a":1,}', '{"a":1 "b":2}', "{,}", "{1:2}", "[", "[1", "[1,", "[1,2", "[1 2]", '["a" "b"]', "[1]x"]);
  const length9 = list8.length;
  let i9 = 0;
  while (i9 < length9) {
    const s10 = listedGet(/** @type {string[]} */ (list8), i9);
    i9 = (i9 + 1) | 0;
    console.log(`\`${s10}\` -> ${parseOutcome(s10)}`);
  }
}
console.log(`spaces: ${parseOutcome(" \t\n\r[\t1\n,\r2 ] \n")}`);
