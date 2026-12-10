// init.hpp
#pragma once

namespace bytes_core_bodies {

// Runs the module's top level, once. Exported functions, constructors,
// static functions, and accessors run it first, so calling it is
// optional.
void global_init_init();

}  // namespace bytes_core_bodies

// init.cpp
#include <bytes-core-bodies/init.hpp>

#include <temper-core/temper_bubble.hpp>
#include <temper-core/str.hpp>
#include <temper-core/base_types.hpp>
#include <temper-core/list.hpp>
#include <temper-core/module_init.hpp>
#include <temper-core/boolean.hpp>
#include <temper-core/int.hpp>
#include <temper-core/int64.hpp>
#include <temper-core/float64.hpp>
#include <temper-core/console.hpp>
#include <temper-core/string.hpp>
#include <temper-core/string_builder.hpp>
#include <temper-core/bytes.hpp>
#include <cstdint>
#include <functional>
#include <initializer_list>
#include <limits>
#include <memory>
#include <string>
#include <vector>

namespace bytes_core_bodies {

namespace core = temper::core;

namespace temper_globals {

static core::GlobalSlot<int32_t> int32Min;
static core::GlobalSlot<int64_t> int64Min;
static core::GlobalSlot<double> two;
static core::GlobalSlot<double> largest;

}  // namespace temper_globals

static int32_t float64ToFloat32Bits(double float64) {
  if (core::Float64::eq(float64, std::numeric_limits<double>::quiet_NaN())) {
    return 2143289344;
  }
  int32_t sign = 0;
  double a = float64;
  if (core::Float64::lt(a, 0.0)) {
    sign = core::Int::sub(-2147483647, 1);
    a = -a;
  }
  double p1 = 2.0;
  double p2 = p1 * p1;
  double p4 = p2 * p2;
  double p8 = p4 * p4;
  double p16 = p8 * p8;
  double p32 = p16 * p16;
  double p64 = p32 * p32;
  double p128 = p64 * p64;
  if (core::Float64::ge(a, p128)) {
    return sign | 2139095040;
  }
  double whole = p32 * p16 * p4;
  if (core::Float64::lt(a * p128, p2)) {
    double units = a * p128 * p16 * p4 * p1;
    return sign | core::Float64::toInt32Unsafe(units + whole - whole);
  }
  double h1 = 0.5;
  double h2 = h1 * h1;
  double h4 = h2 * h2;
  double h8 = h4 * h4;
  double h16 = h8 * h8;
  double h32 = h16 * h16;
  double h64 = h32 * h32;
  double h128 = h64 * h64;
  double m = a * p128 * h2;
  double exponent = -126.0;
  if (core::Float64::ge(m, p128)) {
    m = m * h128;
    exponent = exponent + 128.0;
  }
  if (core::Float64::ge(m, p64)) {
    m = m * h64;
    exponent = exponent + 64.0;
  }
  if (core::Float64::ge(m, p32)) {
    m = m * h32;
    exponent = exponent + 32.0;
  }
  if (core::Float64::ge(m, p16)) {
    m = m * h16;
    exponent = exponent + 16.0;
  }
  if (core::Float64::ge(m, p8)) {
    m = m * h8;
    exponent = exponent + 8.0;
  }
  if (core::Float64::ge(m, p4)) {
    m = m * h4;
    exponent = exponent + 4.0;
  }
  if (core::Float64::ge(m, p2)) {
    m = m * h2;
    exponent = exponent + 2.0;
  }
  if (core::Float64::ge(m, p1)) {
    m = m * h1;
    exponent = exponent + 1.0;
  }
  double unit = p16 * p4 * p2 * p1;
  double significand = m * unit + whole - whole;
  return sign | core::Float64::toInt32Unsafe((exponent + 126.0) * unit + significand);
}

static void bytesBuilderAppendF32Be(std::shared_ptr<std::vector<uint8_t>> const & bytesBuilder, double value) {
  core::BytesBuilder::appendI32Be(bytesBuilder, float64ToFloat32Bits(value));
}

static void bytesBuilderAppendF32Le(std::shared_ptr<std::vector<uint8_t>> const & bytesBuilder, double value) {
  core::BytesBuilder::appendI32Le(bytesBuilder, float64ToFloat32Bits(value));
}

static double float64FromFloat32Bits(int32_t bits) {
  int32_t exponent = (bits >> 23) & 255;
  double fraction = core::Int::toFloat64(bits & 8388607);
  double magnitude = std::numeric_limits<double>::infinity();
  if (exponent == 255 && !core::Float64::eq(fraction, 0.0)) {
    return std::numeric_limits<double>::quiet_NaN();
  }
  if (exponent != 255) {
    double p1 = 2.0;
    double p2 = p1 * p1;
    double p4 = p2 * p2;
    double p8 = p4 * p4;
    double p16 = p8 * p8;
    double p32 = p16 * p16;
    double p64 = p32 * p32;
    double p128 = p64 * p64;
    double h1 = 0.5;
    double h4 = h1 * h1 * h1 * h1;
    double h16 = h4 * h4 * h4 * h4;
    double h128 = h16 * h16 * h16 * h16 * h16 * h16 * h16 * h16;
    int32_t scale = exponent;
    magnitude = fraction;
    if (exponent != 0) {
      magnitude = fraction + p16 * p4 * p2 * p1;
      scale = core::Int::sub(scale, 1);
    }
    magnitude = magnitude * (h128 * h16 * h4 * h1);
    if (scale >= 128) {
      magnitude = magnitude * p128;
      scale = core::Int::sub(scale, 128);
    }
    if (scale >= 64) {
      magnitude = magnitude * p64;
      scale = core::Int::sub(scale, 64);
    }
    if (scale >= 32) {
      magnitude = magnitude * p32;
      scale = core::Int::sub(scale, 32);
    }
    if (scale >= 16) {
      magnitude = magnitude * p16;
      scale = core::Int::sub(scale, 16);
    }
    if (scale >= 8) {
      magnitude = magnitude * p8;
      scale = core::Int::sub(scale, 8);
    }
    if (scale >= 4) {
      magnitude = magnitude * p4;
      scale = core::Int::sub(scale, 4);
    }
    if (scale >= 2) {
      magnitude = magnitude * p2;
      scale = core::Int::sub(scale, 2);
    }
    if (scale >= 1) {
      magnitude = magnitude * p1;
    }
  }
  if (bits < 0) {
    return -magnitude;
  } else {
    return magnitude;
  }
}

static double bytesGetF32Be(std::shared_ptr<std::vector<uint8_t> const> const & bytes, int32_t offset) {
  return float64FromFloat32Bits(core::Bytes::getI32Be(bytes, offset));
}

static double bytesGetF32Le(std::shared_ptr<std::vector<uint8_t> const> const & bytes, int32_t offset) {
  return float64FromFloat32Bits(core::Bytes::getI32Le(bytes, offset));
}

static int32_t utf8SequenceLength(std::shared_ptr<std::vector<uint8_t> const> const & bytes, int32_t at) {
  int32_t lead = core::Bytes::get(bytes, at);
  if (lead < 128) {
    return 1;
  }
  int32_t length;
  int32_t low = 128;
  int32_t high = 191;
  if (194 <= lead && lead <= 223) {
    length = 2;
  } else if (224 <= lead && lead <= 239) {
    length = 3;
    if (lead == 224) {
      low = 160;
    } else if (lead == 237) {
      high = 159;
    }
  } else if (240 <= lead && lead <= 244) {
    length = 4;
    if (lead == 240) {
      low = 144;
    } else if (lead == 244) {
      high = 143;
    }
  } else {
    return -1;
  }
  int32_t available = core::Int::sub(core::Bytes::length(bytes), at);
  if (available < 2) {
    return -1;
  }
  int32_t second = core::Bytes::get(bytes, core::Int::add(at, 1));
  if (second < low || second > high) {
    return -1;
  }
  if (length == 2) {
    return 2;
  }
  if (available < 3) {
    return -2;
  }
  int32_t third = core::Bytes::get(bytes, core::Int::add(at, 2));
  if (third < 128 || third > 191) {
    return -2;
  }
  if (length == 3) {
    return 3;
  }
  if (available < 4) {
    return -3;
  }
  int32_t fourth = core::Bytes::get(bytes, core::Int::add(at, 3));
  if (fourth < 128 || fourth > 191) {
    return -3;
  }
  return 4;
}

static int32_t utf8ValidUntil(std::shared_ptr<std::vector<uint8_t> const> const & bytes, int32_t begin) {
  int32_t end = core::Bytes::length(bytes);
  int32_t at = begin;
  while (at < end) {
    if (core::Bytes::get(bytes, at) < 128) {
      at = core::Int::add(at, 1);
    } else {
      int32_t length = bytes_core_bodies::utf8SequenceLength(bytes, at);
      if (length < 0) {
        return at;
      }
      at = core::Int::add(at, length);
    }
  }
  return end;
}

static core::Str stringFromUtf8(std::shared_ptr<std::vector<uint8_t> const> const & bytes) {
  int32_t end = core::Bytes::length(bytes);
  if (bytes_core_bodies::utf8ValidUntil(bytes, 0) < end) {
    core::bubble();
  }
  return core::Bytes::fromValidUtf8(bytes, 0, end);
}

static core::Str stringFromUtf8Lossy(std::shared_ptr<std::vector<uint8_t> const> const & bytes) {
  int32_t end = core::Bytes::length(bytes);
  int32_t bad = bytes_core_bodies::utf8ValidUntil(bytes, 0);
  if (bad == end) {
    return core::Bytes::fromValidUtf8(bytes, 0, end);
  }
  std::shared_ptr<std::string> out = core::StringBuilder::make();
  int32_t at = 0;
  while (bad < end) {
    core::StringBuilder::append(out, core::Bytes::fromValidUtf8(bytes, at, bad));
    core::StringBuilder::append(out, TEMPER_STR("�"));
    at = core::Int::sub(bad, bytes_core_bodies::utf8SequenceLength(bytes, bad));
    bad = bytes_core_bodies::utf8ValidUntil(bytes, at);
  }
  core::StringBuilder::append(out, core::Bytes::fromValidUtf8(bytes, at, end));
  return core::StringBuilder::toString(out);
}

static core::Str toHex(std::shared_ptr<std::vector<uint8_t> const> const & b) {
  std::shared_ptr<std::string> out = core::StringBuilder::make();
  {
    int32_t i = 0;
    while (i < core::Bytes::length(b)) {
      int32_t v = core::Bytes::get(b, i);
      if (v < 16) {
        core::StringBuilder::append(out, TEMPER_STR("0"));
      }
      core::StringBuilder::append(out, core::Int::toString(v, 16));
      i = core::Int::add(i, 1);
    }
  }
  return core::StringBuilder::toString(out);
}

static std::shared_ptr<std::vector<uint8_t> const> built(std::function<void(std::shared_ptr<std::vector<uint8_t>>)> const & f) {
  std::shared_ptr<std::vector<uint8_t>> b = core::BytesBuilder::make();
  f(b);
  return core::BytesBuilder::toBytes(b);
}

static core::Str codes(core::Str const & s) {
  std::shared_ptr<std::string> out = core::StringBuilder::make();
  {
    int32_t i = core::String::begin();
    while (core::String::hasIndex(s, i)) {
      int32_t c = core::String::get(s, i);
      i = core::String::next(s, i);
      core::StringBuilder::append(out, " " + core::Int::toString(c, 16));
    }
  }
  return core::StringBuilder::toString(out);
}

static std::shared_ptr<std::vector<uint8_t> const> bad(std::shared_ptr<std::vector<int32_t>> const & values) {
  return bytes_core_bodies::built([=](std::shared_ptr<std::vector<uint8_t>> b) -> void { { int32_t length = core::List::length<int32_t>(values); int32_t i = 0; while (i < length) { int32_t v = core::List::get<int32_t>(values, i); i = core::Int::add(i, 1); core::BytesBuilder::appendU8(b, v); } } });
}

void global_init_init() {
  core::init_once([] {
    temper_globals::int32Min.construct();
    temper_globals::int64Min.construct();
    temper_globals::two.construct();
    temper_globals::largest.construct();
    std::shared_ptr<core::Console::Type> console = core::Console::get_console();
    std::shared_ptr<std::vector<uint8_t> const> bytes2 = std::make_shared<std::vector<uint8_t> const>(std::initializer_list<uint8_t>{0, 255, 127});
    std::shared_ptr<std::vector<uint8_t> const> bytes3 = std::make_shared<std::vector<uint8_t> const>(std::initializer_list<uint8_t>{202, 254});
    std::shared_ptr<std::vector<uint8_t> const> bytes4 = std::make_shared<std::vector<uint8_t> const>(std::initializer_list<uint8_t>{0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127, 128, 129, 130, 131, 132, 133, 134, 135, 136, 137, 138, 139, 140, 141, 142, 143, 144, 145, 146, 147, 148, 149, 150, 151, 152, 153, 154, 155, 156, 157, 158, 159, 160, 161, 162, 163, 164, 165, 166, 167, 168, 169, 170, 171, 172, 173, 174, 175, 176, 177, 178, 179, 180, 181, 182, 183, 184, 185, 186, 187, 188, 189, 190, 191, 192, 193, 194, 195, 196, 197, 198, 199, 200, 201, 202, 203, 204, 205, 206, 207, 208, 209, 210, 211, 212, 213, 214, 215, 216, 217, 218, 219, 220, 221, 222, 223, 224, 225, 226, 227, 228, 229, 230, 231, 232, 233, 234, 235, 236, 237, 238, 239, 240, 241, 242, 243, 244, 245, 246, 247, 248, 249, 250, 251, 252, 253, 254, 255});
    auto fn = [](std::shared_ptr<std::vector<uint8_t>> b2) -> void {
      core::BytesBuilder::appendU8(b2, 97);
      core::BytesBuilder::appendU8(b2, 98);
      core::BytesBuilder::appendU8(b2, 99);
    };
    std::shared_ptr<std::vector<uint8_t> const> abc = bytes_core_bodies::built(fn);
    std::shared_ptr<std::vector<uint8_t> const> same = bytes_core_bodies::built([](std::shared_ptr<std::vector<uint8_t>> b2) -> void { core::BytesBuilder::appendUtf8(b2, TEMPER_STR("abc")); });
    std::shared_ptr<std::vector<uint8_t> const> slice = core::Bytes::slice(abc, 0, 1);
    std::shared_ptr<std::vector<uint8_t> const> joined = core::Bytes::concat(core::List::make<std::shared_ptr<std::vector<uint8_t> const>>(slice, core::Bytes::slice(abc, 1, 3)));
    int32_t int32 = core::Bytes::length(abc);
    int32_t get = core::Bytes::get(abc, 0);
    int32_t value2 = core::Bytes::get(abc, 2);
    core::Str hex = bytes_core_bodies::toHex(core::Bytes::slice(abc, 1, 9));
    core::Console::log(console, std::to_string(int32) + " " + std::to_string(get) + " " + std::to_string(value2) + " " + hex + " [" + bytes_core_bodies::toHex(core::Bytes::slice(abc, 2, 1)) + "]");
    bool eq = core::Bytes::eq(abc, same);
    bool boolean = core::Bytes::eq(abc, joined);
    bool value3 = core::Bytes::eq(abc, core::Bytes::slice(abc, 0, 2));
    core::Console::log(console, core::Boolean::toString(eq) + " " + core::Boolean::toString(boolean) + " " + core::Boolean::toString(value3) + " " + core::Boolean::toString(!core::Bytes::eq(abc, same)));
    std::shared_ptr<std::vector<uint8_t> const> literal = bytes2;
    auto fn3 = [](std::shared_ptr<std::vector<uint8_t>> b2) -> void {
      core::BytesBuilder::appendU8(b2, 0);
      core::BytesBuilder::appendU8(b2, 255);
      core::BytesBuilder::appendU8(b2, 127);
    };
    bool value4 = core::Bytes::eq(literal, bytes_core_bodies::built(fn3));
    core::Console::log(console, core::Boolean::toString(value4) + " " + bytes_core_bodies::toHex(bytes3));
    std::shared_ptr<std::vector<uint8_t> const> every = bytes4;
    int32_t value5 = core::Bytes::length(every);
    int32_t value6 = core::Bytes::get(every, 0);
    int32_t value7 = core::Bytes::get(every, 127);
    int32_t value8 = core::Bytes::get(every, 255);
    core::Console::log(console, std::to_string(value5) + " " + std::to_string(value6) + " " + std::to_string(value7) + " " + std::to_string(value8) + " " + core::Boolean::toString(core::Bytes::eq(every, bytes_core_bodies::built([](std::shared_ptr<std::vector<uint8_t>> b2) -> void { { int32_t i = 0; while (i < 256) { core::BytesBuilder::appendU8(b2, i); i = core::Int::add(i, 1); } } }))));
    std::shared_ptr<std::vector<uint8_t>> b = core::BytesBuilder::make();
    core::BytesBuilder::appendU8(b, 1);
    std::shared_ptr<std::vector<uint8_t> const> first = core::BytesBuilder::toBytes(b);
    core::BytesBuilder::setU8(b, 0, 2);
    core::BytesBuilder::appendU16Be(b, 0);
    core::BytesBuilder::appendUtf8(b, TEMPER_STR("hi"));
    core::BytesBuilder::setU16Be(b, 1, core::Int::sub(core::BytesBuilder::length(b), 3));
    core::Str value9 = bytes_core_bodies::toHex(first);
    core::Console::log(console, value9 + " " + bytes_core_bodies::toHex(core::BytesBuilder::toBytes(b)));
    auto fn5 = [](std::shared_ptr<std::vector<uint8_t>> b2) -> void {
      core::BytesBuilder::appendU8(b2, 0);
      core::BytesBuilder::appendU8(b2, 255);
      core::BytesBuilder::appendI8(b2, -128);
      core::BytesBuilder::appendI8(b2, 127);
    };
    core::Console::log(console, bytes_core_bodies::toHex(bytes_core_bodies::built(fn5)));
    auto fn6 = [](std::shared_ptr<std::vector<uint8_t>> b2) -> void {
      core::BytesBuilder::appendU16Be(b2, 4660);
      core::BytesBuilder::appendU16Le(b2, 4660);
      core::BytesBuilder::appendU16Le(b2, 65535);
    };
    core::Console::log(console, bytes_core_bodies::toHex(bytes_core_bodies::built(fn6)));
    auto fn7 = [](std::shared_ptr<std::vector<uint8_t>> b2) -> void {
      core::BytesBuilder::appendI16Be(b2, -2);
      core::BytesBuilder::appendI16Le(b2, -32768);
      core::BytesBuilder::appendI16Be(b2, 32767);
    };
    core::Console::log(console, bytes_core_bodies::toHex(bytes_core_bodies::built(fn7)));
    temper_globals::int32Min.value = core::Int::sub(-2147483647, 1);
    auto fn8 = [](std::shared_ptr<std::vector<uint8_t>> b2) -> void {
      core::BytesBuilder::appendI32Be(b2, temper_globals::int32Min.value);
      core::BytesBuilder::appendI32Le(b2, temper_globals::int32Min.value);
      core::BytesBuilder::appendI32Be(b2, 2147483647);
    };
    core::Console::log(console, bytes_core_bodies::toHex(bytes_core_bodies::built(fn8)));
    auto fn9 = [](std::shared_ptr<std::vector<uint8_t>> b2) -> void {
      core::BytesBuilder::appendU32Be(b2, int64_t{4294967295});
      core::BytesBuilder::appendU32Le(b2, int64_t{16909060});
    };
    core::Console::log(console, bytes_core_bodies::toHex(bytes_core_bodies::built(fn9)));
    temper_globals::int64Min.value = core::Int64::sub(int64_t{-9223372036854775807}, int64_t{1});
    auto fn10 = [](std::shared_ptr<std::vector<uint8_t>> b2) -> void {
      core::BytesBuilder::appendI64Be(b2, temper_globals::int64Min.value);
      core::BytesBuilder::appendI64Le(b2, int64_t{9223372036854775807});
    };
    core::Console::log(console, bytes_core_bodies::toHex(bytes_core_bodies::built(fn10)));
    auto fn11 = [](std::shared_ptr<std::vector<uint8_t>> b2) -> void {
      core::BytesBuilder::appendI64Be(b2, int64_t{-1});
      core::BytesBuilder::appendI64Le(b2, int64_t{72623859790382856});
    };
    core::Console::log(console, bytes_core_bodies::toHex(bytes_core_bodies::built(fn11)));
    auto fn12 = [](std::shared_ptr<std::vector<uint8_t>> b2) -> void {
      core::BytesBuilder::appendU8(b2, 128);
      core::BytesBuilder::appendU16Le(b2, 65534);
      core::BytesBuilder::appendU32Be(b2, int64_t{4294967295});
      core::BytesBuilder::appendI64Le(b2, temper_globals::int64Min.value);
      core::BytesBuilder::appendI64Be(b2, int64_t{-1});
    };
    std::shared_ptr<std::vector<uint8_t> const> w = bytes_core_bodies::built(fn12);
    int32_t u8 = core::Bytes::getU8(w, 0);
    int32_t i8 = core::Bytes::getI8(w, 0);
    int32_t u16Le = core::Bytes::getU16Le(w, 1);
    int32_t i16Le = core::Bytes::getI16Le(w, 1);
    core::Console::log(console, std::to_string(u8) + " " + std::to_string(i8) + " " + std::to_string(u16Le) + " " + std::to_string(i16Le) + " " + std::to_string(core::Bytes::getU16Be(w, 1)));
    int64_t u32Be = core::Bytes::getU32Be(w, 3);
    int32_t i32Be = core::Bytes::getI32Be(w, 3);
    core::Console::log(console, std::to_string(u32Be) + " " + std::to_string(i32Be) + " " + std::to_string(core::Bytes::getU32Le(w, 3)));
    int64_t i64Le = core::Bytes::getI64Le(w, 7);
    int64_t i64Be = core::Bytes::getI64Be(w, 7);
    int64_t u64BitsBe = core::Bytes::getI64Be(w, 15);
    core::Console::log(console, std::to_string(i64Le) + " " + std::to_string(i64Be) + " " + std::to_string(u64BitsBe) + " " + std::to_string(core::Bytes::getI64Le(w, 15)));
    temper_globals::two.value = 2.0;
    temper_globals::largest.value = (temper_globals::two.value - core::Float64::pow(temper_globals::two.value, -23.0)) * core::Float64::pow(temper_globals::two.value, 127.0);
    auto fn13 = [](std::shared_ptr<std::vector<uint8_t>> b2) -> void {
      bytes_core_bodies::bytesBuilderAppendF32Be(b2, 0.3333333333333333);
      bytes_core_bodies::bytesBuilderAppendF32Be(b2, 1.0 + core::Float64::pow(temper_globals::two.value, -24.0));
      bytes_core_bodies::bytesBuilderAppendF32Be(b2, 1.0 + 3.0 * core::Float64::pow(temper_globals::two.value, -24.0));
      bytes_core_bodies::bytesBuilderAppendF32Be(b2, temper_globals::largest.value);
      bytes_core_bodies::bytesBuilderAppendF32Be(b2, temper_globals::largest.value + core::Float64::pow(temper_globals::two.value, 102.0));
      bytes_core_bodies::bytesBuilderAppendF32Be(b2, temper_globals::largest.value + core::Float64::pow(temper_globals::two.value, 103.0));
      bytes_core_bodies::bytesBuilderAppendF32Le(b2, -0.0);
      bytes_core_bodies::bytesBuilderAppendF32Be(b2, std::numeric_limits<double>::infinity());
      bytes_core_bodies::bytesBuilderAppendF32Be(b2, -std::numeric_limits<double>::infinity());
      bytes_core_bodies::bytesBuilderAppendF32Be(b2, std::numeric_limits<double>::quiet_NaN());
    };
    std::shared_ptr<std::vector<uint8_t> const> f32s = bytes_core_bodies::built(fn13);
    {
      int32_t i = 0;
      while (i < core::Bytes::length(f32s)) {
        core::Console::log(console, bytes_core_bodies::toHex(core::Bytes::slice(f32s, i, core::Int::add(i, 4))));
        i = core::Int::add(i, 4);
      }
    }
    core::Str value10 = core::Float64::toString(bytes_core_bodies::bytesGetF32Be(f32s, 0));
    bool value11 = core::Float64::eq(bytes_core_bodies::bytesGetF32Be(f32s, 12), temper_globals::largest.value);
    core::Str value12 = core::Float64::toString(bytes_core_bodies::bytesGetF32Le(f32s, 24));
    core::Console::log(console, value10 + " " + core::Boolean::toString(value11) + " " + value12 + " " + core::Float64::toString(bytes_core_bodies::bytesGetF32Be(f32s, 36)));
    auto fn14 = [](std::shared_ptr<std::vector<uint8_t>> b2) -> void {
      core::BytesBuilder::appendF64Be(b2, 1.5);
      core::BytesBuilder::appendF64Le(b2, -0.0);
      core::BytesBuilder::appendF64Be(b2, std::numeric_limits<double>::quiet_NaN());
    };
    std::shared_ptr<std::vector<uint8_t> const> f64s = bytes_core_bodies::built(fn14);
    core::Console::log(console, bytes_core_bodies::toHex(f64s));
    core::Str value13 = core::Float64::toString(core::Bytes::getF64Be(f64s, 0));
    core::Str value14 = core::Float64::toString(core::Bytes::getF64Le(f64s, 8));
    core::Console::log(console, value13 + " " + value14 + " " + core::Float64::toString(core::Bytes::getF64Be(f64s, 16)));
    core::Str text = TEMPER_STR("Aé€😀");
    std::shared_ptr<std::vector<uint8_t> const> utf8 = core::Bytes::toUtf8(text);
    core::Str string = bytes_core_bodies::toHex(utf8) + " ";
    core::Str value15;
    try {
      value15 = bytes_core_bodies::stringFromUtf8(utf8);
    } catch (core::TemperBubble const &) {
      value15 = TEMPER_STR("invalid");
    }
    core::Console::log(console, string + core::Boolean::toString(value15 == text));
    {
      std::shared_ptr<std::vector<std::shared_ptr<std::vector<int32_t>>>> list = core::List::make<std::shared_ptr<std::vector<int32_t>>>(core::List::make<int32_t>(192, 175), core::List::make<int32_t>(237, 160, 128), core::List::make<int32_t>(244, 144, 128, 128), core::List::make<int32_t>(226, 130));
      int32_t length = core::List::length<std::shared_ptr<std::vector<int32_t>>>(list);
      int32_t i2 = 0;
      while (i2 < length) {
        std::shared_ptr<std::vector<int32_t>> input = core::List::get<std::shared_ptr<std::vector<int32_t>>>(list, i2);
        i2 = core::Int::add(i2, 1);
        std::shared_ptr<std::vector<uint8_t> const> bytes = bytes_core_bodies::bad(input);
        core::Str value = bytes_core_bodies::toHex(bytes) + ": ";
        core::Str value16;
        try {
          value16 = bytes_core_bodies::stringFromUtf8(bytes);
        } catch (core::TemperBubble const &) {
          value16 = TEMPER_STR("invalid");
        }
        core::Console::log(console, value + value16 + bytes_core_bodies::codes(bytes_core_bodies::stringFromUtf8Lossy(bytes)));
      }
    }
    core::Str lossy = bytes_core_bodies::stringFromUtf8Lossy(bytes_core_bodies::bad(core::List::make<int32_t>(225, 128, 226, 240, 145, 146, 241, 191, 65)));
    core::Console::log(console, "lossy:" + bytes_core_bodies::codes(lossy));
    std::shared_ptr<std::vector<uint8_t>> bothBad = core::BytesBuilder::make();
    core::BytesBuilder::appendU8(bothBad, 0);
    core::BytesBuilder::setU8(bothBad, 5, 300);
  });
}

}  // namespace bytes_core_bodies
