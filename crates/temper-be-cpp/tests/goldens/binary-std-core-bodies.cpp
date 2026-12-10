// init.hpp
#pragma once

#include <std/binary.hpp>

namespace binary_std_core_bodies {

// Runs the module's top level, once. Exported functions, constructors,
// static functions, and accessors run it first, so calling it is
// optional.
void global_init_init();

}  // namespace binary_std_core_bodies

// init.cpp
#include <binary-std-core-bodies/init.hpp>

#include <temper-core/temper_bubble.hpp>
#include <temper-core/str.hpp>
#include <temper-core/list.hpp>
#include <temper-core/module_init.hpp>
#include <temper-core/boolean.hpp>
#include <temper-core/int.hpp>
#include <temper-core/console.hpp>
#include <temper-core/string_builder.hpp>
#include <temper-core/bytes.hpp>
#include <cstdint>
#include <memory>
#include <string>
#include <vector>

namespace binary_std_core_bodies {

namespace core = temper::core;

static std::shared_ptr<std::vector<uint8_t> const> bytesOf(std::shared_ptr<std::vector<int32_t>> const & values) {
  std::shared_ptr<std::vector<uint8_t>> b = core::BytesBuilder::make();
  {
    int32_t length = core::List::length<int32_t>(values);
    int32_t i = 0;
    while (i < length) {
      int32_t v = core::List::get<int32_t>(values, i);
      i = core::Int::add(i, 1);
      core::BytesBuilder::appendU8(b, v);
    }
  }
  return core::BytesBuilder::toBytes(b);
}

void global_init_init() {
  core::init_once([] {
    temper_std::global_init_binary();
    std::shared_ptr<core::Console::Type> console = core::Console::get_console();
    {
      int32_t n = 0;
      while (n <= 6) {
        std::shared_ptr<std::vector<uint8_t> const> bytes = core::Bytes::slice(core::Bytes::toUtf8(TEMPER_STR("foobar")), 0, n);
        core::Str base64 = temper_std::toBase64(bytes);
        std::shared_ptr<std::vector<uint8_t> const> back;
        try {
          back = temper_std::fromBase64(base64);
        } catch (core::TemperBubble const &) {
          back = binary_std_core_bodies::bytesOf(core::List::make<int32_t>(238));
        }
        core::Str digits = temper_std::toHex(bytes);
        std::shared_ptr<std::vector<uint8_t> const> again;
        try {
          again = temper_std::fromHex(digits);
        } catch (core::TemperBubble const &) {
          again = binary_std_core_bodies::bytesOf(core::List::make<int32_t>(238));
        }
        bool eq = core::Bytes::eq(back, bytes);
        core::Console::log(console, "[" + base64 + "] [" + digits + "] " + core::Boolean::toString(eq) + " " + core::Boolean::toString(core::Bytes::eq(again, bytes)));
        n = core::Int::add(n, 1);
      }
    }
    std::shared_ptr<std::vector<uint8_t> const> foobar = core::Bytes::toUtf8(TEMPER_STR("foobar"));
    std::shared_ptr<std::vector<uint8_t> const> upper;
    try {
      upper = temper_std::fromHex(TEMPER_STR("666F6F626172"));
    } catch (core::TemperBubble const &) {
      upper = binary_std_core_bodies::bytesOf(core::List::make<int32_t>());
    }
    core::Console::log(console, core::Boolean::toString(core::Bytes::eq(upper, foobar)));
    {
      std::shared_ptr<std::vector<core::Str>> list = core::List::make<core::Str>(TEMPER_STR("Zm9v YmFy"), TEMPER_STR("Zg="), TEMPER_STR("Zg==="), TEMPER_STR("Zm9vYg==Zg=="), TEMPER_STR("Zh=="), TEMPER_STR("Zm8_"), TEMPER_STR("Z"));
      int32_t length = core::List::length<core::Str>(list);
      int32_t i3 = 0;
      while (i3 < length) {
        core::Str text = core::List::get<core::Str>(list, i3);
        i3 = core::Int::add(i3, 1);
        std::shared_ptr<std::vector<uint8_t> const> value2;
        try {
          value2 = temper_std::fromBase64(text);
        } catch (core::TemperBubble const &) {
          value2 = binary_std_core_bodies::bytesOf(core::List::make<int32_t>());
        }
        core::Console::log(console, text + ": " + std::to_string(core::Bytes::length(value2)));
      }
    }
    std::shared_ptr<std::vector<uint8_t> const> ff = binary_std_core_bodies::bytesOf(core::List::make<int32_t>(255, 254));
    std::shared_ptr<std::vector<uint8_t> const> urlDecoded;
    try {
      urlDecoded = temper_std::fromBase64Url(TEMPER_STR("__4"));
    } catch (core::TemperBubble const &) {
      urlDecoded = binary_std_core_bodies::bytesOf(core::List::make<int32_t>());
    }
    std::shared_ptr<std::vector<uint8_t> const> urlPadded;
    try {
      urlPadded = temper_std::fromBase64Url(TEMPER_STR("__4="));
    } catch (core::TemperBubble const &) {
      urlPadded = binary_std_core_bodies::bytesOf(core::List::make<int32_t>());
    }
    core::Str value3 = temper_std::toBase64(ff);
    core::Str base64Url = temper_std::toBase64Url(ff);
    core::Str hex = temper_std::toHex(urlDecoded);
    core::Console::log(console, value3 + " " + base64Url + " " + hex + " " + std::to_string(core::Bytes::length(urlPadded)));
    std::shared_ptr<std::vector<uint8_t> const> odd;
    try {
      odd = temper_std::fromHex(TEMPER_STR("abc"));
    } catch (core::TemperBubble const &) {
      odd = binary_std_core_bodies::bytesOf(core::List::make<int32_t>());
    }
    std::shared_ptr<std::vector<uint8_t> const> spaced;
    try {
      spaced = temper_std::fromHex(TEMPER_STR("ab cd"));
    } catch (core::TemperBubble const &) {
      spaced = binary_std_core_bodies::bytesOf(core::List::make<int32_t>());
    }
    std::shared_ptr<std::vector<uint8_t> const> mixed;
    try {
      mixed = temper_std::fromHex(TEMPER_STR("ABcd"));
    } catch (core::TemperBubble const &) {
      mixed = binary_std_core_bodies::bytesOf(core::List::make<int32_t>());
    }
    int32_t int32 = core::Bytes::length(odd);
    int32_t value4 = core::Bytes::length(spaced);
    core::Console::log(console, std::to_string(int32) + " " + std::to_string(value4) + " " + temper_std::toHex(mixed));
    std::shared_ptr<std::vector<uint8_t>> out = core::BytesBuilder::make();
    temper_std::appendUleb128(out, int64_t{624485});
    temper_std::appendUleb128(out, int64_t{150});
    temper_std::appendUleb128(out, int64_t{-1});
    {
      std::shared_ptr<std::vector<int64_t>> list2 = core::List::make<int64_t>(int64_t{0}, int64_t{-1}, int64_t{1}, int64_t{-2}, int64_t{2147483647}, int64_t{-2147483648});
      int32_t length2 = core::List::length<int64_t>(list2);
      int32_t i4 = 0;
      while (i4 < length2) {
        int64_t v = core::List::get<int64_t>(list2, i4);
        i4 = core::Int::add(i4, 1);
        temper_std::appendZigzag(out, v);
      }
    }
    std::shared_ptr<std::vector<uint8_t> const> varints = core::BytesBuilder::toBytes(out);
    core::Console::log(console, temper_std::toHex(varints));
    std::shared_ptr<temper_std::BytesReader> reader = temper_std::BytesReader::make(varints);
    int64_t value5;
    try {
      value5 = reader->readUleb128();
    } catch (core::TemperBubble const &) {
      value5 = int64_t{-9};
    }
    core::Str value = std::to_string(value5) + " ";
    int64_t value6;
    try {
      value6 = reader->readUleb128();
    } catch (core::TemperBubble const &) {
      value6 = int64_t{-9};
    }
    core::Str string = value + std::to_string(value6) + " ";
    int64_t value7;
    try {
      value7 = reader->readUleb128();
    } catch (core::TemperBubble const &) {
      value7 = int64_t{-9};
    }
    core::Str unsignedString = temper_std::toUnsignedString(value7);
    core::Console::log(console, string + unsignedString + " " + std::to_string(reader->get_position()));
    std::shared_ptr<std::string> zigzags = core::StringBuilder::make();
    {
      int32_t i = 0;
      while (i < 6) {
        int64_t value8;
        try {
          value8 = reader->readZigzag();
        } catch (core::TemperBubble const &) {
          value8 = int64_t{-9};
        }
        core::StringBuilder::append(zigzags, " " + std::to_string(value8));
        i = core::Int::add(i, 1);
      }
    }
    core::Str value9 = core::StringBuilder::toString(zigzags);
    core::Console::log(console, "zigzag:" + value9 + " " + std::to_string(reader->get_remaining()));
    int64_t int64 = temper_std::zigzagEncode(int64_t{2147483647});
    int64_t value10 = temper_std::zigzagEncode(int64_t{-2147483648});
    core::Console::log(console, std::to_string(int64) + " " + std::to_string(value10) + " " + std::to_string(temper_std::zigzagDecode(int64_t{4294967295})));
    std::shared_ptr<std::vector<uint8_t>> sixtyFiveBits = core::BytesBuilder::make();
    {
      int32_t i2 = 0;
      while (i2 < 9) {
        core::BytesBuilder::appendU8(sixtyFiveBits, 128);
        i2 = core::Int::add(i2, 1);
      }
    }
    core::BytesBuilder::appendU8(sixtyFiveBits, 2);
    std::shared_ptr<temper_std::BytesReader> tooLong = temper_std::BytesReader::make(core::BytesBuilder::toBytes(sixtyFiveBits));
    std::shared_ptr<temper_std::BytesReader> truncated = temper_std::BytesReader::make(binary_std_core_bodies::bytesOf(core::List::make<int32_t>(1, 229, 142)), 1);
    int64_t value11;
    try {
      value11 = tooLong->readUleb128();
    } catch (core::TemperBubble const &) {
      value11 = int64_t{-9};
    }
    core::Str string2 = std::to_string(value11) + " " + std::to_string(tooLong->get_position()) + " ";
    int64_t value12;
    try {
      value12 = truncated->readUleb128();
    } catch (core::TemperBubble const &) {
      value12 = int64_t{-9};
    }
    core::Console::log(console, string2 + std::to_string(value12) + " " + std::to_string(truncated->get_position()));
    std::shared_ptr<temper_std::BytesReader> r = temper_std::BytesReader::make(binary_std_core_bodies::bytesOf(core::List::make<int32_t>(1, 2, 3, 4, 5)));
    int32_t value13;
    try {
      value13 = r->readU16Be();
    } catch (core::TemperBubble const &) {
      value13 = -1;
    }
    core::Str string5 = std::to_string(value13) + " ";
    int32_t value14;
    try {
      value14 = r->readU16Le();
    } catch (core::TemperBubble const &) {
      value14 = -1;
    }
    core::Str string4 = string5 + std::to_string(value14) + " ";
    int32_t value15;
    try {
      value15 = r->readU16Be();
    } catch (core::TemperBubble const &) {
      value15 = -1;
    }
    int32_t value16 = r->get_position();
    core::Str string3 = string4 + std::to_string(value15) + " " + std::to_string(value16) + " " + std::to_string(r->get_remaining()) + " ";
    std::shared_ptr<std::vector<uint8_t> const> value17;
    try {
      value17 = r->readBytes(1);
    } catch (core::TemperBubble const &) {
      value17 = binary_std_core_bodies::bytesOf(core::List::make<int32_t>());
    }
    core::Str value18 = temper_std::toHex(value17);
    core::Console::log(console, string3 + value18 + " " + std::to_string(r->get_remaining()));
    std::shared_ptr<temper_std::BytesReader> past = temper_std::BytesReader::make(binary_std_core_bodies::bytesOf(core::List::make<int32_t>(1)), 5);
    int32_t value19;
    try {
      value19 = past->readU8();
    } catch (core::TemperBubble const &) {
      value19 = -1;
    }
    int32_t value20 = past->get_position();
    core::Console::log(console, std::to_string(value19) + " " + std::to_string(value20) + " " + std::to_string(past->get_remaining()));
    core::Str value21 = temper_std::toUnsignedString(int64_t{-1});
    int32_t value22 = temper_std::compareUnsigned(int64_t{-1}, int64_t{1});
    int32_t value23 = temper_std::compareUnsigned(int64_t{1}, int64_t{-1});
    core::Console::log(console, value21 + " " + std::to_string(value22) + " " + std::to_string(value23) + " " + std::to_string(temper_std::compareUnsigned(int64_t{-2}, int64_t{-2})));
    int64_t tenth = temper_std::divUnsigned(int64_t{-1}, int64_t{10});
    int64_t lastDigit = temper_std::remUnsigned(int64_t{-1}, int64_t{10});
    int64_t byHuge = temper_std::divUnsigned(int64_t{-1}, int64_t{-2});
    int64_t smallByHuge = temper_std::divUnsigned(int64_t{5}, int64_t{-2});
    core::Console::log(console, std::to_string(tenth) + " " + std::to_string(lastDigit) + " " + std::to_string(byHuge) + " " + std::to_string(smallByHuge));
  });
}

}  // namespace binary_std_core_bodies
