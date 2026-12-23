// init.hpp
#pragma once

#include <std/json.hpp>

namespace json_syntax_tree {

// Runs the module's top level, once. Exported functions, constructors,
// static functions, and accessors run it first, so calling it is
// optional.
void global_init_init();

}  // namespace json_syntax_tree

// init.cpp
#include <json-syntax-tree/init.hpp>

#include <temper-core/temper_bubble.hpp>
#include <temper-core/nullable_param.hpp>
#include <temper-core/str.hpp>
#include <temper-core/list.hpp>
#include <temper-core/module_init.hpp>
#include <temper-core/casting.hpp>
#include <temper-core/boolean.hpp>
#include <temper-core/int.hpp>
#include <temper-core/float64.hpp>
#include <temper-core/console.hpp>
#include <temper-core/string.hpp>
#include <temper-core/string_builder.hpp>
#include <temper-core/list_builder.hpp>
#include <temper-core/mapped.hpp>
#include <cstdint>
#include <memory>
#include <sstream>
#include <string>
#include <vector>

namespace json_syntax_tree {

namespace core = temper::core;

static core::Str quoteJson(core::Str const & s) {
  std::shared_ptr<temper_std::JsonTextProducer> p = temper_std::JsonTextProducer::make();
  p->stringValue(s);
  try {
    return p->toJsonString();
  } catch (core::TemperBubble const &) {
    return TEMPER_STR("?!");
  }
}

static core::Str describeJson(std::shared_ptr<temper_std::JsonSyntaxTree> const & t) {
  {
    if (dynamic_cast<temper_std::JsonObject const *>(t.get()) != nullptr) {
      std::shared_ptr<std::vector<core::Str>> parts = core::ListBuilder::make<core::Str>();
      auto fn = [=](core::Str k, std::shared_ptr<std::vector<std::shared_ptr<temper_std::JsonSyntaxTree>>> vs) -> void {
        core::Str string = json_syntax_tree::quoteJson(k);
        core::ListBuilder::add<core::Str>(parts, string + ":[" + core::List::join(vs, TEMPER_STR(","), [](std::shared_ptr<temper_std::JsonSyntaxTree> v) -> core::Str { return json_syntax_tree::describeJson(v); }) + "]");
      };
      core::Mapped::forEach(core::checked_cast<temper_std::JsonObject>(t)->properties, fn);
      return "{" + core::List::join(parts, TEMPER_STR(","), [](core::Str p) -> core::Str { return p; }) + "}";
    } else if (dynamic_cast<temper_std::JsonArray const *>(t.get()) != nullptr) {
      return "[" + core::List::join(core::checked_cast<temper_std::JsonArray>(t)->elements, TEMPER_STR(","), [](std::shared_ptr<temper_std::JsonSyntaxTree> v) -> core::Str { return json_syntax_tree::describeJson(v); }) + "]";
    } else if (dynamic_cast<temper_std::JsonString const *>(t.get()) != nullptr) {
      return json_syntax_tree::quoteJson(core::checked_cast<temper_std::JsonString>(t)->content) + "#" + std::to_string(core::String::countBetween(core::checked_cast<temper_std::JsonString>(t)->content, core::String::begin(), core::String::end(core::checked_cast<temper_std::JsonString>(t)->content)));
    } else if (dynamic_cast<temper_std::JsonInt32 const *>(t.get()) != nullptr) {
      return "i32 " + std::to_string(core::checked_cast<temper_std::JsonInt32>(t)->content);
    } else if (dynamic_cast<temper_std::JsonInt64 const *>(t.get()) != nullptr) {
      return "i64 " + std::to_string(core::checked_cast<temper_std::JsonInt64>(t)->content);
    } else if (dynamic_cast<temper_std::JsonFloat64 const *>(t.get()) != nullptr) {
      return "f64 " + core::Float64::toString(core::checked_cast<temper_std::JsonFloat64>(t)->content);
    } else if (dynamic_cast<temper_std::JsonNumericToken const *>(t.get()) != nullptr) {
      return "token " + core::checked_cast<temper_std::JsonNumericToken>(t)->content;
    } else if (dynamic_cast<temper_std::JsonBoolean const *>(t.get()) != nullptr) {
      return core::Boolean::toString(core::checked_cast<temper_std::JsonBoolean>(t)->content);
    } else if (dynamic_cast<temper_std::JsonNull const *>(t.get()) != nullptr) {
      return TEMPER_STR("null");
    } else {
      return TEMPER_STR("?");
    }
  }
}

static core::Str parseOutcome(core::Str const & s) {
  std::shared_ptr<temper_std::JsonSyntaxTreeProducer> p = temper_std::JsonSyntaxTreeProducer::make();
  temper_std::parseJsonToProducer(s, core::to_base<temper_std::JsonProducer>(p));
  core::NullableParam<core::Str> error = p->get_jsonError();
  if (error != nullptr) {
    return "error: " + error.value;
  }
  try {
    return json_syntax_tree::describeJson(p->toJsonSyntaxTree());
  } catch (core::TemperBubble const &) {
    return TEMPER_STR("MISSING ERROR");
  }
}

void global_init_init() {
  core::init_once([] {
    temper_std::global_init_json();
    std::shared_ptr<core::Console::Type> console = core::Console::get_console();
    {
      std::shared_ptr<std::vector<core::Str>> list = core::List::make<core::Str>(TEMPER_STR("[]"), TEMPER_STR(" [] "), TEMPER_STR(" [ ] "), TEMPER_STR("[1]"), TEMPER_STR("null"));
      int32_t length = core::List::length<core::Str>(list);
      int32_t i = 0;
      while (i < length) {
        core::Str s = core::List::get<core::Str>(list, i);
        i = core::Int::add(i, 1);
        std::shared_ptr<temper_std::JsonSyntaxTree> jsonValue;
        try {
          jsonValue = temper_std::parseJson(s);
        } catch (core::TemperBubble const &) {
          jsonValue = nullptr;
        }
        core::Console::log(console, "`" + s + "` is empty array: " + core::Boolean::toString(jsonValue != nullptr && dynamic_cast<temper_std::JsonArray const *>(jsonValue.get()) != nullptr && core::List::isEmpty<std::shared_ptr<temper_std::JsonSyntaxTree>>(core::checked_cast<temper_std::JsonArray>(jsonValue)->elements)));
      }
    }
    {
      std::shared_ptr<std::vector<core::Str>> list2 = core::List::make<core::Str>(TEMPER_STR("["), TEMPER_STR("]"), TEMPER_STR("[,]"), TEMPER_STR("[]]"), TEMPER_STR("[1,]"), TEMPER_STR("[1,,2]"));
      int32_t length2 = core::List::length<core::Str>(list2);
      int32_t i2 = 0;
      while (i2 < length2) {
        core::Str s2 = core::List::get<core::Str>(list2, i2);
        i2 = core::Int::add(i2, 1);
        bool bubbled = false;
        std::shared_ptr<temper_std::JsonSyntaxTreeProducer> p = temper_std::JsonSyntaxTreeProducer::make();
        temper_std::parseJsonToProducer(s2, core::to_base<temper_std::JsonProducer>(p));
        try {
          p->toJsonSyntaxTree();
        } catch (core::TemperBubble const &) {
          bubbled = true;
        }
        core::NullableParam<core::Str> error = p->get_jsonError();
        core::Console::log(console, "`" + s2 + "` has" + (bubbled ? core::Str() : TEMPER_STR(" no")) + " error: " + (error == nullptr ? TEMPER_STR("MISSING ERROR") : error.value));
      }
    }
    core::Str selectCodePoints = TEMPER_STR("\000\u0001\u0002\u0003\u0004\u0005\u0006\u0007\u0008\t\n\u000B\u000C\r\u000E\u000F\u0010\u0011\u0012\u0013\u0014\u0015\u0016\u0017\u0018\u0019\u001A\u001B\u001C\u001D\u001E\u001F -𐀀-\uE000-퟿\u2028\u2029\u0085", 54);
    {
      std::shared_ptr<temper_std::JsonTextProducer> p2 = temper_std::JsonTextProducer::make(core::to_base<temper_std::InterchangeContext>(temper_std::NullInterchangeContext::instance()));
      p2->stringValue(selectCodePoints);
      core::Str value;
      try {
        value = p2->toJsonString();
      } catch (core::TemperBubble const &) {
        value = TEMPER_STR("?!");
      }
      core::Console::log(console, "string with select code points: " + value);
    }
    {
      std::shared_ptr<temper_std::JsonTextProducer> p3 = temper_std::JsonTextProducer::make(core::to_base<temper_std::InterchangeContext>(temper_std::NullInterchangeContext::instance()));
      p3->startObject();
      std::shared_ptr<temper_std::OrNullJsonAdapter<int32_t>> intOrNullAdapter = temper_std::OrNullJsonAdapter<int32_t>::make(temper_std::int32JsonAdapter());
      core::NullableParam<int32_t> x = nullptr;
      core::NullableParam<int32_t> y = 123;
      p3->objectKey(TEMPER_STR("x"));
      intOrNullAdapter->encodeToJson(x, core::to_base<temper_std::JsonProducer>(p3));
      p3->objectKey(TEMPER_STR("y"));
      intOrNullAdapter->encodeToJson(y, core::to_base<temper_std::JsonProducer>(p3));
      p3->endObject();
      core::Console::log(console, p3->toJsonString());
    }
    {
      core::Str s3 = TEMPER_STR("{\"x\":null,\"y\":123,\"z\":123456789012}");
      std::shared_ptr<temper_std::JsonSyntaxTree> ast = temper_std::parseJson(s3);
      std::shared_ptr<temper_std::JsonObject> obj = core::checked_cast<temper_std::JsonObject>(ast);
      std::shared_ptr<temper_std::JsonSyntaxTree> xAst = obj->propertyValueOrBubble(TEMPER_STR("x"));
      std::shared_ptr<temper_std::JsonSyntaxTree> yAst = obj->propertyValueOrBubble(TEMPER_STR("y"));
      core::Console::log(console, "for x, got JSON null: " + core::Boolean::toString(dynamic_cast<temper_std::JsonNull const *>(xAst.get()) != nullptr));
      core::Console::log(console, "for y, got JSON numeric: " + core::Boolean::toString(dynamic_cast<temper_std::JsonNumeric const *>(yAst.get()) != nullptr));
      std::shared_ptr<temper_std::OrNullJsonAdapter<int32_t>> intOrNullAdapter2 = temper_std::OrNullJsonAdapter<int32_t>::make(temper_std::int32JsonAdapter());
      core::NullableParam<int32_t> x2 = intOrNullAdapter2->decodeFromJson(xAst, core::to_base<temper_std::InterchangeContext>(temper_std::NullInterchangeContext::instance()));
      core::NullableParam<int32_t> y2 = intOrNullAdapter2->decodeFromJson(yAst, core::to_base<temper_std::InterchangeContext>(temper_std::NullInterchangeContext::instance()));
      core::Console::log(console, "x ?\? -1 -> " + std::to_string(x2 == nullptr ? -1 : x2.value));
      core::Console::log(console, "y ?\? -1 -> " + std::to_string(y2 == nullptr ? -1 : y2.value));
      std::shared_ptr<temper_std::JsonSyntaxTree> zAst = obj->propertyValueOrBubble(TEMPER_STR("z"));
      std::shared_ptr<temper_std::OrNullJsonAdapter<int64_t>> int64OrNullAdapter = temper_std::OrNullJsonAdapter<int64_t>::make(temper_std::int64JsonAdapter());
      core::NullableParam<int64_t> z = int64OrNullAdapter->decodeFromJson(zAst, core::to_base<temper_std::InterchangeContext>(temper_std::NullInterchangeContext::instance()));
      core::Console::log(console, "z ?\? -1 -> " + std::to_string(z == nullptr ? int64_t{-1} : z.value));
    }
    std::shared_ptr<temper_std::JsonTextProducer> normalJson = temper_std::JsonTextProducer::make();
    temper_std::parseJsonToProducer(TEMPER_STR("{\n  \"foo\": \"bar\",\n  \"baz\": [\n    \"boo\",\n    { \"f\": 1, \"a\": null, \"r\": 123.0 }\n  ]\n}\n"), core::to_base<temper_std::JsonProducer>(normalJson));
    core::Console::log(console, TEMPER_STR("Normalized:"));
    core::Console::log(console, normalJson->toJsonString());
    {
      std::shared_ptr<std::vector<core::Str>> list3 = core::List::make<core::Str>(TEMPER_STR("\"\""), TEMPER_STR("\"abc\""), TEMPER_STR("\"😀é中\""), TEMPER_STR("{\"😀\":\"中\"}"), TEMPER_STR("\"/\""), TEMPER_STR("\"\\/\""), TEMPER_STR("\"a\\\"b\""), TEMPER_STR("\"\\\"\""), TEMPER_STR("\"\\\\\""), TEMPER_STR("\"a\\\\\""), TEMPER_STR("\"\\\\a\""), TEMPER_STR("\"a\\\\b\\/c\\b\\f\\n\\r\\t\""), TEMPER_STR("\"\\u0041\\u00e9\\u4e2d\""), TEMPER_STR("\"\\u00E9\\u00e9\""), TEMPER_STR("\"ab\\u0063\""), TEMPER_STR("\"\\uD83D\\uDE00\""), TEMPER_STR("\"\\ud83d\\ude00\""), TEMPER_STR("\"\\uD83D\\uDE00x\""), TEMPER_STR("\"x\\uD83D\\uDE00\""), TEMPER_STR("[\"a\",\"b\\n\",\"\"]"), TEMPER_STR("{\"a\\nb\":\"c\\td\"}"), TEMPER_STR("{\"\\u0041\":1}"), TEMPER_STR("{\"\":1,\"\":\"\"}"), TEMPER_STR("\"abc\" "));
      int32_t length3 = core::List::length<core::Str>(list3);
      int32_t i3 = 0;
      while (i3 < length3) {
        core::Str s4 = core::List::get<core::Str>(list3, i3);
        i3 = core::Int::add(i3, 1);
        core::Console::log(console, "`" + s4 + "` -> " + json_syntax_tree::parseOutcome(s4));
      }
    }
    {
      std::shared_ptr<std::vector<core::Str>> list4 = core::List::make<core::Str>(TEMPER_STR("\"abc"), TEMPER_STR("\""), TEMPER_STR("\"a\\"), TEMPER_STR("\"\\"), TEMPER_STR("\"\\u"), TEMPER_STR("\"\\u00\""), TEMPER_STR("\"\\u004\"x"), TEMPER_STR("\"\\u12\""), TEMPER_STR("\"\\u12g4\""), TEMPER_STR("\"a\\x\""), TEMPER_STR("\"\\U0041\""), TEMPER_STR("\"\\0\""), TEMPER_STR("\"abc\"def"), TEMPER_STR("{\"a\\"), TEMPER_STR("{\"a"), TEMPER_STR("{\""), TEMPER_STR("{\"a\":\"b"));
      int32_t length4 = core::List::length<core::Str>(list4);
      int32_t i4 = 0;
      while (i4 < length4) {
        core::Str s5 = core::List::get<core::Str>(list4, i4);
        i4 = core::Int::add(i4, 1);
        core::Console::log(console, "`" + s5 + "` -> " + json_syntax_tree::parseOutcome(s5));
      }
    }
    {
      std::shared_ptr<std::vector<core::Str>> list5 = core::List::make<core::Str>(TEMPER_STR("[\"abc, \"def\"]"), TEMPER_STR("{\"a:1, \"b\":2}"), TEMPER_STR("{\"a\":\"b, \"c\":\"d\"}"), TEMPER_STR("\"a\\\\\\\"b\""), TEMPER_STR("[\"a\\\\\", \"b\"]"), TEMPER_STR("{\"a\\\\\":\"\\\\\"}"), TEMPER_STR("{\"a\\\"\":1}"), TEMPER_STR("[\"x\",\"a\\\"b\"]"), TEMPER_STR("\"a\"b\""), TEMPER_STR("{\"a\"x\"b\":1}"));
      int32_t length5 = core::List::length<core::Str>(list5);
      int32_t i5 = 0;
      while (i5 < length5) {
        core::Str s6 = core::List::get<core::Str>(list5, i5);
        i5 = core::Int::add(i5, 1);
        core::Console::log(console, "`" + s6 + "` -> " + json_syntax_tree::parseOutcome(s6));
      }
    }
    {
      std::shared_ptr<std::ostringstream> sb = core::StringBuilder::make();
      {
        int32_t k = 0;
        while (k < 1000) {
          core::StringBuilder::append(sb, TEMPER_STR("ab"));
          k = core::Int::add(k, 1);
        }
      }
      core::Str ab = core::StringBuilder::toString(sb);
      std::shared_ptr<std::ostringstream> sb2 = core::StringBuilder::make();
      {
        int32_t k2 = 0;
        while (k2 < 300) {
          core::StringBuilder::append(sb2, TEMPER_STR("é中😀"));
          k2 = core::Int::add(k2, 1);
        }
      }
      core::Str wide = core::StringBuilder::toString(sb2);
      std::shared_ptr<std::vector<std::shared_ptr<std::vector<core::Str>>>> longCases = core::List::make<std::shared_ptr<std::vector<core::Str>>>(core::List::make<core::Str>(TEMPER_STR("plain"), "\"" + ab + "\"", ab), core::List::make<core::Str>(TEMPER_STR("escape at the end"), "\"" + ab + "\\n\"", ab + "\n"), core::List::make<core::Str>(TEMPER_STR("escape at the start"), "\"\\t" + ab + "\"", "\t" + ab), core::List::make<core::Str>(TEMPER_STR("escaped quote between"), "\"" + ab + "\\\"" + ab + "\"", ab + "\"" + ab), core::List::make<core::Str>(TEMPER_STR("non-ASCII"), "\"" + wide + "\"", wide), core::List::make<core::Str>(TEMPER_STR("non-ASCII and an escape"), "\"" + wide + "\\u00e9" + wide + "\"", wide + "é" + wide));
      {
        int32_t length6 = core::List::length<std::shared_ptr<std::vector<core::Str>>>(longCases);
        int32_t i6 = 0;
        while (i6 < length6) {
          std::shared_ptr<std::vector<core::Str>> c = core::List::get<std::shared_ptr<std::vector<core::Str>>>(longCases, i6);
          i6 = core::Int::add(i6, 1);
          std::shared_ptr<temper_std::JsonSyntaxTree> tree;
          try {
            tree = temper_std::parseJson(core::List::get<core::Str>(c, 1));
          } catch (core::TemperBubble const &) {
            tree = nullptr;
          }
          std::shared_ptr<temper_std::JsonSyntaxTree> keyTree;
          try {
            keyTree = temper_std::parseJson("{" + core::List::get<core::Str>(c, 1) + ":0}");
          } catch (core::TemperBubble const &) {
            keyTree = nullptr;
          }
          core::Console::log(console, "long, " + core::List::get<core::Str>(c, 0) + ": " + core::Boolean::toString(tree != nullptr && dynamic_cast<temper_std::JsonString const *>(tree.get()) != nullptr && core::checked_cast<temper_std::JsonString>(tree)->content == core::List::get<core::Str>(c, 2)) + ", as a key: " + core::Boolean::toString(keyTree != nullptr && dynamic_cast<temper_std::JsonObject const *>(keyTree.get()) != nullptr && core::Mapped::has<core::Str, std::shared_ptr<std::vector<std::shared_ptr<temper_std::JsonSyntaxTree>>>>(core::checked_cast<temper_std::JsonObject>(keyTree)->properties, core::List::get<core::Str>(c, 2))));
        }
      }
      core::Console::log(console, "long, unclosed: " + json_syntax_tree::parseOutcome("\"" + ab));
      core::Str badEscape = json_syntax_tree::parseOutcome("\"" + ab + "\\x" + ab + "\"");
      core::Console::log(console, "long, bad escape: " + core::Boolean::toString(badEscape == "error: Expected escape sequence, but got `" + ab + "\"`"));
    }
    {
      std::shared_ptr<std::vector<core::Str>> list6 = core::List::make<core::Str>(TEMPER_STR("0"), TEMPER_STR("-0"), TEMPER_STR("7"), TEMPER_STR("-7"), TEMPER_STR("100"), TEMPER_STR("1000000"), TEMPER_STR("123456789"), TEMPER_STR("-123456789"), TEMPER_STR("999999999"), TEMPER_STR("-999999999"), TEMPER_STR("1000000000"), TEMPER_STR("-1000000000"), TEMPER_STR("1234567890"), TEMPER_STR("2147483647"), TEMPER_STR("2147483648"), TEMPER_STR("-2147483648"), TEMPER_STR("-2147483649"), TEMPER_STR("9223372036854775807"), TEMPER_STR("-9223372036854775807"), TEMPER_STR("9223372036854775808"), TEMPER_STR("-9223372036854775809"), TEMPER_STR("99999999999999999999"), TEMPER_STR("12345678901234567890123"), TEMPER_STR("[999999999,1000000000,-1234567890]"), TEMPER_STR("[12345678901234567890,2]"), TEMPER_STR("{\"n\":-2147483649}"), TEMPER_STR("1.8e308"), TEMPER_STR("1e999"), TEMPER_STR("-1e999"), TEMPER_STR("123456789 "), TEMPER_STR("1234567890 "), TEMPER_STR("[-0,0]"));
      int32_t length7 = core::List::length<core::Str>(list6);
      int32_t i7 = 0;
      while (i7 < length7) {
        core::Str s7 = core::List::get<core::Str>(list6, i7);
        i7 = core::Int::add(i7, 1);
        core::Console::log(console, "`" + s7 + "` -> " + json_syntax_tree::parseOutcome(s7));
      }
    }
    {
      std::shared_ptr<temper_std::JsonSyntaxTree> negativeZero;
      try {
        negativeZero = temper_std::parseJson(TEMPER_STR("-0"));
      } catch (core::TemperBubble const &) {
        negativeZero = nullptr;
      }
      core::Str negativeZeroFloat = negativeZero != nullptr && dynamic_cast<temper_std::JsonInt32 const *>(negativeZero.get()) != nullptr ? core::Float64::toString(core::Int::toFloat64(core::checked_cast<temper_std::JsonInt32>(negativeZero)->content)) : TEMPER_STR("?");
      core::Console::log(console, "`-0` as Float64: " + negativeZeroFloat);
    }
    std::shared_ptr<std::vector<core::Str>> floatCases = core::List::make<core::Str>(TEMPER_STR("0.5"), TEMPER_STR("-0.5"), TEMPER_STR("0.0"), TEMPER_STR("-0.0"), TEMPER_STR("2147483647.0"), TEMPER_STR("123456789012.5"), TEMPER_STR("9223372036854775807.5"), TEMPER_STR("0.0000001"), TEMPER_STR("1.25e3"), TEMPER_STR("1E-2"), TEMPER_STR("1e+2"), TEMPER_STR("1e5"), TEMPER_STR("0e0"), TEMPER_STR("0E+0"), TEMPER_STR("-0e-0"), TEMPER_STR("1e-400"), TEMPER_STR("1.7976931348623157e308"), TEMPER_STR("123456789e2"), TEMPER_STR("-123456789.5"), TEMPER_STR("1234567890e0"), TEMPER_STR("-1234567890.5"));
    std::shared_ptr<std::vector<double>> floatValues = core::List::make<double>(0.5, -0.5, 0.0, -0.0, 2147483647.0, 123456789012.5, 9.223372036854776e18, 1e-7, 1250.0, 0.01, 100.0, 100000.0, 0.0, 0.0, -0.0, 0.0, 1.7976931348623157e308, 12345678900.0, -123456789.5, 1234567890.0, -1234567890.5);
    {
      int32_t k3 = 0;
      while (k3 < core::List::length<core::Str>(floatCases)) {
        core::Str s8 = core::List::get<core::Str>(floatCases, k3);
        std::shared_ptr<temper_std::JsonSyntaxTree> tree2;
        try {
          tree2 = temper_std::parseJson(s8);
        } catch (core::TemperBubble const &) {
          tree2 = nullptr;
        }
        bool ok = tree2 != nullptr && dynamic_cast<temper_std::JsonFloat64 const *>(tree2.get()) != nullptr && core::Float64::toString(core::checked_cast<temper_std::JsonFloat64>(tree2)->content) == core::Float64::toString(core::List::get<double>(floatValues, k3));
        core::Console::log(console, "`" + s8 + "` -> " + (ok ? TEMPER_STR("f64 as expected") : json_syntax_tree::parseOutcome(s8)));
        k3 = core::Int::add(k3, 1);
      }
    }
    {
      std::shared_ptr<std::vector<core::Str>> list7 = core::List::make<core::Str>(TEMPER_STR("01"), TEMPER_STR("00"), TEMPER_STR("-01"), TEMPER_STR("007"), TEMPER_STR("0x10"), TEMPER_STR("-"), TEMPER_STR("- 1"), TEMPER_STR("--1"), TEMPER_STR("+1"), TEMPER_STR(".5"), TEMPER_STR("-.5"), TEMPER_STR("-a"), TEMPER_STR("1."), TEMPER_STR("1.e5"), TEMPER_STR("1.5.2"), TEMPER_STR("1e"), TEMPER_STR("1E"), TEMPER_STR("1e+"), TEMPER_STR("1.0e-"), TEMPER_STR("0.5e+"), TEMPER_STR("1ee5"), TEMPER_STR("1e5e5"), TEMPER_STR("12a"));
      int32_t length8 = core::List::length<core::Str>(list7);
      int32_t i8 = 0;
      while (i8 < length8) {
        core::Str s9 = core::List::get<core::Str>(list7, i8);
        i8 = core::Int::add(i8, 1);
        core::Console::log(console, "`" + s9 + "` -> " + json_syntax_tree::parseOutcome(s9));
      }
    }
    {
      std::shared_ptr<std::vector<core::Str>> list8 = core::List::make<core::Str>(TEMPER_STR("true"), TEMPER_STR("false"), TEMPER_STR("null"), TEMPER_STR("tru"), TEMPER_STR("nul"), TEMPER_STR("fals"), TEMPER_STR("nulll"), TEMPER_STR("falsey"), TEMPER_STR("True"), TEMPER_STR("NaN"), TEMPER_STR("Infinity"), TEMPER_STR("-Infinity"), TEMPER_STR("true false"), core::Str(), TEMPER_STR(" "), TEMPER_STR("{}"), TEMPER_STR("[]"), TEMPER_STR(" { \"a\" : 1 , \"b\" : [ true , false , null ] } "), TEMPER_STR("{\"a\":1,\"a\":2,\"b\":3,\"a\":4}"), TEMPER_STR("{\"k\":{\"k\":{\"k\":[]}},\"j\":{}}"), TEMPER_STR("[{\"id\":1,\"name\":\"x\"},{\"id\":2,\"name\":\"y\",\"tags\":[\"a\",\"b\"]}]"), TEMPER_STR("{"), TEMPER_STR("{\"a\""), TEMPER_STR("{\"a\":"), TEMPER_STR("{\"a\":1"), TEMPER_STR("{\"a\":1,"), TEMPER_STR("{\"a\" 1}"), TEMPER_STR("{\"a\":}"), TEMPER_STR("{\"a\":1,}"), TEMPER_STR("{\"a\":1 \"b\":2}"), TEMPER_STR("{,}"), TEMPER_STR("{1:2}"), TEMPER_STR("["), TEMPER_STR("[1"), TEMPER_STR("[1,"), TEMPER_STR("[1,2"), TEMPER_STR("[1 2]"), TEMPER_STR("[\"a\" \"b\"]"), TEMPER_STR("[1]x"));
      int32_t length9 = core::List::length<core::Str>(list8);
      int32_t i9 = 0;
      while (i9 < length9) {
        core::Str s10 = core::List::get<core::Str>(list8, i9);
        i9 = core::Int::add(i9, 1);
        core::Console::log(console, "`" + s10 + "` -> " + json_syntax_tree::parseOutcome(s10));
      }
    }
    core::Console::log(console, "spaces: " + json_syntax_tree::parseOutcome(TEMPER_STR(" \t\n\r[\t1\n,\r2 ] \n")));
  });
}

}  // namespace json_syntax_tree
