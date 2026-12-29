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

#include <temper-core/nullable_param.hpp>
#include <temper-core/str.hpp>
#include <temper-core/list.hpp>
#include <temper-core/module_init.hpp>
#include <temper-core/casting.hpp>
#include <temper-core/boolean.hpp>
#include <temper-core/int.hpp>
#include <temper-core/console.hpp>
#include <temper-core/expected.hpp>
#include <temper-core/failure.hpp>
#include <cstdint>
#include <memory>
#include <string>
#include <vector>

namespace json_syntax_tree {

namespace core = temper::core;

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
        auto parseJsonResult = temper_std::parseJson(s);
        if (parseJsonResult.has_value()) {
          jsonValue = *parseJsonResult;
        } else {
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
        bool failed = false;
        std::shared_ptr<temper_std::JsonSyntaxTreeProducer> p = temper_std::JsonSyntaxTreeProducer::make();
        temper_std::parseJsonToProducer(s2, core::to_base<temper_std::JsonProducer>(p));
        auto toJsonSyntaxTreeResult = p->toJsonSyntaxTree();
        if (!toJsonSyntaxTreeResult.has_value()) {
          failed = true;
        }
        core::NullableParam<core::Str> error = p->get_jsonError();
        core::Console::log(console, "`" + s2 + "` has" + (failed ? core::Str() : TEMPER_STR(" no")) + " error: " + (error == nullptr ? TEMPER_STR("MISSING ERROR") : error.value));
      }
    }
    {
      std::shared_ptr<std::vector<core::Str>> list3 = core::List::make<core::Str>(TEMPER_STR("[1,]"), TEMPER_STR("\"a\""), TEMPER_STR("7"));
      int32_t length3 = core::List::length<core::Str>(list3);
      int32_t i3 = 0;
      while (i3 < length3) {
        core::Str s3 = core::List::get<core::Str>(list3, i3);
        i3 = core::Int::add(i3, 1);
        core::Str decoded;
        auto result = [&]() -> core::Expected<core::Str, std::shared_ptr<temper_std::JsonError>> {
          auto parseJsonResult2 = temper_std::parseJson(s3);
          if (!parseJsonResult2.has_value()) {
            return core::unexpected(parseJsonResult2.error());
          }
          std::shared_ptr<temper_std::JsonSyntaxTree> tree = *parseJsonResult2;
          auto decodeFromJsonResult = temper_std::int32JsonAdapter()->decodeFromJson(tree, core::to_base<temper_std::InterchangeContext>(temper_std::NullInterchangeContext::instance()));
          if (!decodeFromJsonResult.has_value()) {
            return core::unexpected(decodeFromJsonResult.error());
          }
          return std::to_string(*decodeFromJsonResult);
        }();
        if (result.has_value()) {
          decoded = *result;
        } else {
          std::shared_ptr<temper_std::JsonError> e = result.error();
          decoded = e->get_message();
        }
        core::Console::log(console, decoded);
      }
    }
    core::Str notArray;
    std::shared_ptr<temper_std::JsonAdapter<std::shared_ptr<std::vector<int32_t>>>> jsonAdapter = temper_std::listJsonAdapter<int32_t>(temper_std::int32JsonAdapter());
    std::shared_ptr<temper_std::JsonAdapter<std::shared_ptr<std::vector<int32_t>>>> value = jsonAdapter;
    std::shared_ptr<temper_std::JsonSyntaxTree> value2;
    auto parseJsonResult3 = temper_std::parseJson(TEMPER_STR("7"));
    if (parseJsonResult3.has_value()) {
      value2 = *parseJsonResult3;
    } else {
      core::panic_caused_by(parseJsonResult3.error());
    }
    auto decodeFromJsonResult2 = value->decodeFromJson(value2, core::to_base<temper_std::InterchangeContext>(temper_std::NullInterchangeContext::instance()));
    if (decodeFromJsonResult2.has_value()) {
      notArray = std::to_string(core::List::length<int32_t>(*decodeFromJsonResult2));
    } else {
      std::shared_ptr<temper_std::JsonError> e2 = decodeFromJsonResult2.error();
      notArray = e2->get_message();
    }
    core::Console::log(console, notArray);
    core::Str selectCodePoints = TEMPER_STR("\000\u0001\u0002\u0003\u0004\u0005\u0006\u0007\u0008\t\n\u000B\u000C\r\u000E\u000F\u0010\u0011\u0012\u0013\u0014\u0015\u0016\u0017\u0018\u0019\u001A\u001B\u001C\u001D\u001E\u001F -𐀀-\uE000-퟿\u2028\u2029\u0085", 54);
    {
      std::shared_ptr<temper_std::JsonTextProducer> p2 = temper_std::JsonTextProducer::make(core::to_base<temper_std::InterchangeContext>(temper_std::NullInterchangeContext::instance()));
      p2->stringValue(selectCodePoints);
      core::Str value3;
      auto toJsonStringResult = p2->toJsonString();
      if (toJsonStringResult.has_value()) {
        value3 = *toJsonStringResult;
      } else {
        value3 = TEMPER_STR("?!");
      }
      core::Console::log(console, "string with select code points: " + value3);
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
      auto toJsonStringResult2 = p3->toJsonString();
      if (!toJsonStringResult2.has_value()) {
        core::uncaught_failure(toJsonStringResult2.error());
      }
      core::Console::log(console, *toJsonStringResult2);
    }
    {
      core::Str s4 = TEMPER_STR("{\"x\":null,\"y\":123,\"z\":123456789012}");
      auto parseJsonResult4 = temper_std::parseJson(s4);
      if (!parseJsonResult4.has_value()) {
        core::uncaught_failure(parseJsonResult4.error());
      }
      std::shared_ptr<temper_std::JsonSyntaxTree> ast = *parseJsonResult4;
      std::shared_ptr<temper_std::JsonObject> obj = core::checked_cast<temper_std::JsonObject>(ast);
      auto propertyValueOrThrowResult = obj->propertyValueOrThrow(TEMPER_STR("x"));
      if (!propertyValueOrThrowResult.has_value()) {
        core::uncaught_failure(propertyValueOrThrowResult.error());
      }
      std::shared_ptr<temper_std::JsonSyntaxTree> xAst = *propertyValueOrThrowResult;
      auto propertyValueOrThrowResult2 = obj->propertyValueOrThrow(TEMPER_STR("y"));
      if (!propertyValueOrThrowResult2.has_value()) {
        core::uncaught_failure(propertyValueOrThrowResult2.error());
      }
      std::shared_ptr<temper_std::JsonSyntaxTree> yAst = *propertyValueOrThrowResult2;
      core::Console::log(console, "for x, got JSON null: " + core::Boolean::toString(dynamic_cast<temper_std::JsonNull const *>(xAst.get()) != nullptr));
      core::Console::log(console, "for y, got JSON numeric: " + core::Boolean::toString(dynamic_cast<temper_std::JsonNumeric const *>(yAst.get()) != nullptr));
      std::shared_ptr<temper_std::OrNullJsonAdapter<int32_t>> intOrNullAdapter2 = temper_std::OrNullJsonAdapter<int32_t>::make(temper_std::int32JsonAdapter());
      auto decodeFromJsonResult3 = intOrNullAdapter2->decodeFromJson(xAst, core::to_base<temper_std::InterchangeContext>(temper_std::NullInterchangeContext::instance()));
      if (!decodeFromJsonResult3.has_value()) {
        core::uncaught_failure(decodeFromJsonResult3.error());
      }
      core::NullableParam<int32_t> x2 = *decodeFromJsonResult3;
      auto decodeFromJsonResult4 = intOrNullAdapter2->decodeFromJson(yAst, core::to_base<temper_std::InterchangeContext>(temper_std::NullInterchangeContext::instance()));
      if (!decodeFromJsonResult4.has_value()) {
        core::uncaught_failure(decodeFromJsonResult4.error());
      }
      core::NullableParam<int32_t> y2 = *decodeFromJsonResult4;
      core::Console::log(console, "x ?\? -1 -> " + std::to_string(x2 == nullptr ? -1 : x2.value));
      core::Console::log(console, "y ?\? -1 -> " + std::to_string(y2 == nullptr ? -1 : y2.value));
      auto propertyValueOrThrowResult3 = obj->propertyValueOrThrow(TEMPER_STR("z"));
      if (!propertyValueOrThrowResult3.has_value()) {
        core::uncaught_failure(propertyValueOrThrowResult3.error());
      }
      std::shared_ptr<temper_std::JsonSyntaxTree> zAst = *propertyValueOrThrowResult3;
      std::shared_ptr<temper_std::OrNullJsonAdapter<int64_t>> int64OrNullAdapter = temper_std::OrNullJsonAdapter<int64_t>::make(temper_std::int64JsonAdapter());
      auto decodeFromJsonResult5 = int64OrNullAdapter->decodeFromJson(zAst, core::to_base<temper_std::InterchangeContext>(temper_std::NullInterchangeContext::instance()));
      if (!decodeFromJsonResult5.has_value()) {
        core::uncaught_failure(decodeFromJsonResult5.error());
      }
      core::NullableParam<int64_t> z = *decodeFromJsonResult5;
      core::Console::log(console, "z ?\? -1 -> " + std::to_string(z == nullptr ? int64_t{-1} : z.value));
    }
    std::shared_ptr<temper_std::JsonTextProducer> normalJson = temper_std::JsonTextProducer::make();
    temper_std::parseJsonToProducer(TEMPER_STR("{\n  \"foo\": \"bar\",\n  \"baz\": [\n    \"boo\",\n    { \"f\": 1, \"a\": null, \"r\": 123.0 }\n  ]\n}\n"), core::to_base<temper_std::JsonProducer>(normalJson));
    core::Console::log(console, TEMPER_STR("Normalized:"));
    auto toJsonStringResult3 = normalJson->toJsonString();
    if (!toJsonStringResult3.has_value()) {
      core::uncaught_failure(toJsonStringResult3.error());
    }
    core::Console::log(console, *toJsonStringResult3);
  });
}

}  // namespace json_syntax_tree
