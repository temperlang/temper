// init.hpp
#pragma once

namespace bytes_matrix_core_bodies {

// Runs the module's top level, once. Exported functions, constructors,
// static functions, and accessors run it first, so calling it is
// optional.
void global_init_init();

}  // namespace bytes_matrix_core_bodies

// init.cpp
#include <bytes-matrix-core-bodies/init.hpp>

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

namespace bytes_matrix_core_bodies {

namespace core = temper::core;

namespace temper_globals {

static core::GlobalSlot<std::shared_ptr<std::vector<int32_t>>> u8s;
static core::GlobalSlot<std::shared_ptr<std::vector<int32_t>>> i8s;
static core::GlobalSlot<std::shared_ptr<std::vector<int32_t>>> u16s;
static core::GlobalSlot<std::shared_ptr<std::vector<int32_t>>> i16s;
static core::GlobalSlot<std::shared_ptr<std::vector<int32_t>>> i32s;
static core::GlobalSlot<std::shared_ptr<std::vector<int64_t>>> u32s;
static core::GlobalSlot<std::shared_ptr<std::vector<int64_t>>> i64s;
static core::GlobalSlot<std::shared_ptr<std::vector<double>>> f32s;
static core::GlobalSlot<std::shared_ptr<std::vector<double>>> f64s;
static core::GlobalSlot<core::Str> text;
static core::GlobalSlot<std::shared_ptr<std::vector<uint8_t> const>> g6;
static core::GlobalSlot<std::shared_ptr<std::vector<uint8_t> const>> g7;
static core::GlobalSlot<std::shared_ptr<std::vector<double>>> edges;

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
      int32_t length = bytes_matrix_core_bodies::utf8SequenceLength(bytes, at);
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
  if (bytes_matrix_core_bodies::utf8ValidUntil(bytes, 0) < end) {
    core::bubble();
  }
  return core::Bytes::fromValidUtf8(bytes, 0, end);
}

static double float64RoundToFloat32(double float64) {
  return float64FromFloat32Bits(float64ToFloat32Bits(float64));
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

static std::shared_ptr<std::vector<uint8_t> const> written(std::function<void(std::shared_ptr<std::vector<uint8_t>>)> const & f) {
  std::shared_ptr<std::vector<uint8_t>> b = core::BytesBuilder::make();
  f(b);
  return core::BytesBuilder::toBytes(b);
}

void global_init_init() {
  core::init_once([] {
    temper_globals::u8s.construct();
    temper_globals::i8s.construct();
    temper_globals::u16s.construct();
    temper_globals::i16s.construct();
    temper_globals::i32s.construct();
    temper_globals::u32s.construct();
    temper_globals::i64s.construct();
    temper_globals::f32s.construct();
    temper_globals::f64s.construct();
    temper_globals::text.construct();
    temper_globals::g6.construct();
    temper_globals::g7.construct();
    temper_globals::edges.construct();
    std::shared_ptr<core::Console::Type> console = core::Console::get_console();
    std::shared_ptr<std::vector<uint8_t> const> bytes = std::make_shared<std::vector<uint8_t> const>(std::initializer_list<uint8_t>{0, 1, 127, 128, 255, 128, 255, 0, 1, 127});
    std::shared_ptr<std::vector<uint8_t> const> bytes2 = std::make_shared<std::vector<uint8_t> const>(std::initializer_list<uint8_t>{0, 0, 0, 0, 0, 1, 1, 0, 18, 52, 52, 18, 127, 255, 255, 127, 128, 0, 0, 128, 255, 255, 255, 255});
    std::shared_ptr<std::vector<uint8_t> const> bytes3 = std::make_shared<std::vector<uint8_t> const>(std::initializer_list<uint8_t>{128, 0, 0, 128, 255, 255, 255, 255, 0, 0, 0, 0, 0, 1, 1, 0, 127, 255, 255, 127});
    std::shared_ptr<std::vector<uint8_t> const> bytes4 = std::make_shared<std::vector<uint8_t> const>(std::initializer_list<uint8_t>{128, 0, 0, 0, 0, 0, 0, 128, 255, 255, 255, 255, 255, 255, 255, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 0, 0, 0, 18, 52, 86, 120, 120, 86, 52, 18, 127, 255, 255, 255, 255, 255, 255, 127});
    std::shared_ptr<std::vector<uint8_t> const> bytes5 = std::make_shared<std::vector<uint8_t> const>(std::initializer_list<uint8_t>{0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 0, 0, 0, 18, 52, 86, 120, 120, 86, 52, 18, 128, 0, 0, 0, 0, 0, 0, 128, 255, 255, 255, 255, 255, 255, 255, 255});
    std::shared_ptr<std::vector<uint8_t> const> bytes6 = std::make_shared<std::vector<uint8_t> const>(std::initializer_list<uint8_t>{128, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 128, 128, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 128, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 1, 35, 69, 103, 137, 171, 205, 239, 239, 205, 171, 137, 103, 69, 35, 1, 1, 35, 69, 103, 137, 171, 205, 239, 239, 205, 171, 137, 103, 69, 35, 1, 127, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 127, 127, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 127});
    std::shared_ptr<std::vector<uint8_t> const> bytes7 = std::make_shared<std::vector<uint8_t> const>(std::initializer_list<uint8_t>{0, 0, 0, 0, 0, 0, 0, 0, 128, 0, 0, 0, 0, 0, 0, 128, 63, 128, 0, 0, 0, 0, 128, 63, 191, 192, 0, 0, 0, 0, 192, 191, 62, 170, 170, 171, 171, 170, 170, 62, 127, 127, 255, 255, 255, 255, 127, 127, 0, 128, 0, 0, 0, 0, 128, 0, 0, 0, 0, 1, 1, 0, 0, 0, 127, 128, 0, 0, 0, 0, 128, 127, 255, 128, 0, 0, 0, 0, 128, 255, 127, 192, 0, 0, 0, 0, 192, 127});
    std::shared_ptr<std::vector<uint8_t> const> bytes8 = std::make_shared<std::vector<uint8_t> const>(std::initializer_list<uint8_t>{0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 128, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 128, 63, 240, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 240, 63, 191, 248, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 248, 191, 63, 213, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 213, 63, 127, 239, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 239, 127, 0, 16, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 16, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 127, 240, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 240, 127, 255, 240, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 240, 255, 127, 248, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 248, 127});
    std::shared_ptr<std::vector<uint8_t> const> bytes9 = std::make_shared<std::vector<uint8_t> const>(std::initializer_list<uint8_t>{65, 0, 127, 194, 128, 223, 191, 224, 160, 128, 237, 159, 191, 238, 128, 128, 239, 191, 189, 239, 191, 191, 240, 144, 128, 128, 244, 143, 191, 191});
    int32_t int32Min = core::Int::sub(-2147483647, 1);
    int64_t int64Min = core::Int64::sub(int64_t{-9223372036854775807}, int64_t{1});
    double two = 2.0;
    temper_globals::u8s.value = core::List::make<int32_t>(0, 1, 127, 128, 255);
    temper_globals::i8s.value = core::List::make<int32_t>(-128, -1, 0, 1, 127);
    temper_globals::u16s.value = core::List::make<int32_t>(0, 1, 4660, 32767, 32768, 65535);
    temper_globals::i16s.value = core::List::make<int32_t>(-32768, -1, 0, 1, 32767);
    temper_globals::i32s.value = core::List::make<int32_t>(int32Min, -1, 0, 1, 305419896, 2147483647);
    temper_globals::u32s.value = core::List::make<int64_t>(int64_t{0}, int64_t{1}, int64_t{305419896}, int64_t{2147483648}, int64_t{4294967295});
    temper_globals::i64s.value = core::List::make<int64_t>(int64Min, int64_t{-1}, int64_t{0}, int64_t{1}, int64_t{81985529216486895}, int64_t{9223372036854775807});
    temper_globals::f32s.value = core::List::make<double>(0.0, -0.0, 1.0, -1.5, 0.3333333333333333, (two - core::Float64::pow(two, -23.0)) * core::Float64::pow(two, 127.0), core::Float64::pow(two, -126.0), core::Float64::pow(two, -149.0), std::numeric_limits<double>::infinity(), -std::numeric_limits<double>::infinity(), std::numeric_limits<double>::quiet_NaN());
    temper_globals::f64s.value = core::List::make<double>(0.0, -0.0, 1.0, -1.5, 0.3333333333333333, (two - core::Float64::pow(two, -52.0)) * core::Float64::pow(two, 1023.0), core::Float64::pow(two, -1022.0), core::Float64::pow(two, -1074.0), std::numeric_limits<double>::infinity(), -std::numeric_limits<double>::infinity(), std::numeric_limits<double>::quiet_NaN());
    temper_globals::text.value = TEMPER_STR("A\000\u007F\u0080߿ࠀ퟿\uE000�\uFFFF𐀀\U0010FFFF", 30);
    auto fn = [](std::shared_ptr<std::vector<uint8_t>> b) -> void {
      {
        int32_t length = core::List::length<int32_t>(temper_globals::u8s.value);
        int32_t i = 0;
        while (i < length) {
          int32_t v = core::List::get<int32_t>(temper_globals::u8s.value, i);
          i = core::Int::add(i, 1);
          core::BytesBuilder::appendU8(b, v);
        }
      }
      {
        int32_t length = core::List::length<int32_t>(temper_globals::i8s.value);
        int32_t i = 0;
        while (i < length) {
          int32_t v = core::List::get<int32_t>(temper_globals::i8s.value, i);
          i = core::Int::add(i, 1);
          core::BytesBuilder::appendI8(b, v);
        }
      }
    };
    std::shared_ptr<std::vector<uint8_t> const> value2 = bytes_matrix_core_bodies::written(fn);
    std::shared_ptr<std::vector<uint8_t> const> value3 = bytes_matrix_core_bodies::written([](std::shared_ptr<std::vector<uint8_t>> b) -> void { { int32_t length = core::List::length<int32_t>(temper_globals::u16s.value); int32_t i = 0; while (i < length) { int32_t v = core::List::get<int32_t>(temper_globals::u16s.value, i); i = core::Int::add(i, 1); core::BytesBuilder::appendU16Be(b, v); core::BytesBuilder::appendU16Le(b, v); } } });
    std::shared_ptr<std::vector<uint8_t> const> value4 = bytes_matrix_core_bodies::written([](std::shared_ptr<std::vector<uint8_t>> b) -> void { { int32_t length = core::List::length<int32_t>(temper_globals::i16s.value); int32_t i = 0; while (i < length) { int32_t v = core::List::get<int32_t>(temper_globals::i16s.value, i); i = core::Int::add(i, 1); core::BytesBuilder::appendI16Be(b, v); core::BytesBuilder::appendI16Le(b, v); } } });
    std::shared_ptr<std::vector<uint8_t> const> value5 = bytes_matrix_core_bodies::written([](std::shared_ptr<std::vector<uint8_t>> b) -> void { { int32_t length = core::List::length<int32_t>(temper_globals::i32s.value); int32_t i = 0; while (i < length) { int32_t v = core::List::get<int32_t>(temper_globals::i32s.value, i); i = core::Int::add(i, 1); core::BytesBuilder::appendI32Be(b, v); core::BytesBuilder::appendI32Le(b, v); } } });
    std::shared_ptr<std::vector<uint8_t> const> value6 = bytes_matrix_core_bodies::written([](std::shared_ptr<std::vector<uint8_t>> b) -> void { { int32_t length = core::List::length<int64_t>(temper_globals::u32s.value); int32_t i = 0; while (i < length) { int64_t v = core::List::get<int64_t>(temper_globals::u32s.value, i); i = core::Int::add(i, 1); core::BytesBuilder::appendU32Be(b, v); core::BytesBuilder::appendU32Le(b, v); } } });
    std::shared_ptr<std::vector<uint8_t> const> value7 = bytes_matrix_core_bodies::written([](std::shared_ptr<std::vector<uint8_t>> b) -> void { { int32_t length = core::List::length<int64_t>(temper_globals::i64s.value); int32_t i = 0; while (i < length) { int64_t v = core::List::get<int64_t>(temper_globals::i64s.value, i); i = core::Int::add(i, 1); core::BytesBuilder::appendI64Be(b, v); core::BytesBuilder::appendI64Le(b, v); core::BytesBuilder::appendI64Be(b, v); core::BytesBuilder::appendI64Le(b, v); } } });
    std::shared_ptr<std::vector<uint8_t> const> value8 = bytes_matrix_core_bodies::written([](std::shared_ptr<std::vector<uint8_t>> b) -> void { { int32_t length = core::List::length<double>(temper_globals::f32s.value); int32_t i = 0; while (i < length) { double v = core::List::get<double>(temper_globals::f32s.value, i); i = core::Int::add(i, 1); bytes_matrix_core_bodies::bytesBuilderAppendF32Be(b, v); bytes_matrix_core_bodies::bytesBuilderAppendF32Le(b, v); } } });
    std::shared_ptr<std::vector<uint8_t> const> value9 = bytes_matrix_core_bodies::written([](std::shared_ptr<std::vector<uint8_t>> b) -> void { { int32_t length = core::List::length<double>(temper_globals::f64s.value); int32_t i = 0; while (i < length) { double v = core::List::get<double>(temper_globals::f64s.value, i); i = core::Int::add(i, 1); core::BytesBuilder::appendF64Be(b, v); core::BytesBuilder::appendF64Le(b, v); } } });
    std::shared_ptr<std::vector<std::shared_ptr<std::vector<uint8_t> const>>> groups = core::List::make<std::shared_ptr<std::vector<uint8_t> const>>(value2, value3, value4, value5, value6, value7, value8, value9, bytes_matrix_core_bodies::written([](std::shared_ptr<std::vector<uint8_t>> b) -> void { core::BytesBuilder::appendUtf8(b, temper_globals::text.value); }));
    {
      int32_t length = core::List::length<std::shared_ptr<std::vector<uint8_t> const>>(groups);
      int32_t i2 = 0;
      while (i2 < length) {
        std::shared_ptr<std::vector<uint8_t> const> g = core::List::get<std::shared_ptr<std::vector<uint8_t> const>>(groups, i2);
        i2 = core::Int::add(i2, 1);
        core::Console::log(console, bytes_matrix_core_bodies::toHex(g));
      }
    }
    std::shared_ptr<std::vector<std::shared_ptr<std::vector<uint8_t> const>>> goldens = core::List::make<std::shared_ptr<std::vector<uint8_t> const>>(bytes, bytes2, bytes3, bytes4, bytes5, bytes6, bytes7, bytes8, bytes9);
    bool same = true;
    {
      int32_t i = 0;
      while (i < core::List::length<std::shared_ptr<std::vector<uint8_t> const>>(groups)) {
        same = same && core::Bytes::eq(core::List::get<std::shared_ptr<std::vector<uint8_t> const>>(groups, i), core::List::get<std::shared_ptr<std::vector<uint8_t> const>>(goldens, i));
        i = core::Int::add(i, 1);
      }
    }
    core::Console::log(console, "same " + core::Boolean::toString(same));
    std::shared_ptr<std::string> line = core::StringBuilder::make();
    std::shared_ptr<std::vector<uint8_t> const> g0 = core::List::get<std::shared_ptr<std::vector<uint8_t> const>>(goldens, 0);
    {
      int32_t at = 0;
      while (at < 5) {
        core::StringBuilder::append(line, " " + std::to_string(core::Bytes::getU8(g0, at)));
        at = core::Int::add(at, 1);
      }
    }
    {
      int32_t at2 = 5;
      while (at2 < 10) {
        core::StringBuilder::append(line, " " + std::to_string(core::Bytes::getI8(g0, at2)));
        at2 = core::Int::add(at2, 1);
      }
    }
    core::Console::log(console, "u8 i8:" + core::StringBuilder::toString(line));
    std::shared_ptr<std::vector<uint8_t> const> g1 = core::List::get<std::shared_ptr<std::vector<uint8_t> const>>(goldens, 1);
    std::shared_ptr<std::string> u16Line = core::StringBuilder::make();
    {
      int32_t at3 = 0;
      while (at3 < core::Bytes::length(g1)) {
        int32_t u16Be = core::Bytes::getU16Be(g1, at3);
        core::StringBuilder::append(u16Line, " " + std::to_string(u16Be) + "/" + std::to_string(core::Bytes::getU16Le(g1, core::Int::add(at3, 2))));
        at3 = core::Int::add(at3, 4);
      }
    }
    core::Console::log(console, "u16:" + core::StringBuilder::toString(u16Line));
    std::shared_ptr<std::vector<uint8_t> const> g2 = core::List::get<std::shared_ptr<std::vector<uint8_t> const>>(goldens, 2);
    std::shared_ptr<std::string> i16Line = core::StringBuilder::make();
    {
      int32_t at4 = 0;
      while (at4 < core::Bytes::length(g2)) {
        int32_t i16Be = core::Bytes::getI16Be(g2, at4);
        core::StringBuilder::append(i16Line, " " + std::to_string(i16Be) + "/" + std::to_string(core::Bytes::getI16Le(g2, core::Int::add(at4, 2))));
        at4 = core::Int::add(at4, 4);
      }
    }
    core::Console::log(console, "i16:" + core::StringBuilder::toString(i16Line));
    std::shared_ptr<std::vector<uint8_t> const> g3 = core::List::get<std::shared_ptr<std::vector<uint8_t> const>>(goldens, 3);
    std::shared_ptr<std::string> i32Line = core::StringBuilder::make();
    {
      int32_t at5 = 0;
      while (at5 < core::Bytes::length(g3)) {
        int32_t i32Be = core::Bytes::getI32Be(g3, at5);
        core::StringBuilder::append(i32Line, " " + std::to_string(i32Be) + "/" + std::to_string(core::Bytes::getI32Le(g3, core::Int::add(at5, 4))));
        at5 = core::Int::add(at5, 8);
      }
    }
    core::Console::log(console, "i32:" + core::StringBuilder::toString(i32Line));
    std::shared_ptr<std::vector<uint8_t> const> g4 = core::List::get<std::shared_ptr<std::vector<uint8_t> const>>(goldens, 4);
    std::shared_ptr<std::string> u32Line = core::StringBuilder::make();
    {
      int32_t at6 = 0;
      while (at6 < core::Bytes::length(g4)) {
        int64_t u32Be = core::Bytes::getU32Be(g4, at6);
        core::StringBuilder::append(u32Line, " " + std::to_string(u32Be) + "/" + std::to_string(core::Bytes::getU32Le(g4, core::Int::add(at6, 4))));
        at6 = core::Int::add(at6, 8);
      }
    }
    core::Console::log(console, "u32:" + core::StringBuilder::toString(u32Line));
    std::shared_ptr<std::vector<uint8_t> const> g5 = core::List::get<std::shared_ptr<std::vector<uint8_t> const>>(goldens, 5);
    std::shared_ptr<std::string> i64Line = core::StringBuilder::make();
    {
      int32_t at7 = 0;
      while (at7 < core::Bytes::length(g5)) {
        int64_t i64Be = core::Bytes::getI64Be(g5, at7);
        int64_t i64Le = core::Bytes::getI64Le(g5, core::Int::add(at7, 8));
        int64_t u64BitsBe = core::Bytes::getI64Be(g5, core::Int::add(at7, 16));
        core::StringBuilder::append(i64Line, " " + std::to_string(i64Be) + "/" + std::to_string(i64Le) + "/" + std::to_string(u64BitsBe) + "/" + std::to_string(core::Bytes::getI64Le(g5, core::Int::add(at7, 24))));
        at7 = core::Int::add(at7, 32);
      }
    }
    core::Console::log(console, "i64 u64:" + core::StringBuilder::toString(i64Line));
    temper_globals::g6.value = core::List::get<std::shared_ptr<std::vector<uint8_t> const>>(goldens, 6);
    std::shared_ptr<std::vector<uint8_t> const> f32Back = bytes_matrix_core_bodies::written([](std::shared_ptr<std::vector<uint8_t>> b) -> void { { int32_t at = 0; while (at < core::Bytes::length(temper_globals::g6.value)) { bytes_matrix_core_bodies::bytesBuilderAppendF32Be(b, bytes_matrix_core_bodies::bytesGetF32Be(temper_globals::g6.value, at)); bytes_matrix_core_bodies::bytesBuilderAppendF32Le(b, bytes_matrix_core_bodies::bytesGetF32Le(temper_globals::g6.value, core::Int::add(at, 4))); at = core::Int::add(at, 8); } } });
    temper_globals::g7.value = core::List::get<std::shared_ptr<std::vector<uint8_t> const>>(goldens, 7);
    std::shared_ptr<std::vector<uint8_t> const> f64Back = bytes_matrix_core_bodies::written([](std::shared_ptr<std::vector<uint8_t>> b) -> void { { int32_t at = 0; while (at < core::Bytes::length(temper_globals::g7.value)) { core::BytesBuilder::appendF64Be(b, core::Bytes::getF64Be(temper_globals::g7.value, at)); core::BytesBuilder::appendF64Le(b, core::Bytes::getF64Le(temper_globals::g7.value, core::Int::add(at, 8))); at = core::Int::add(at, 16); } } });
    bool eq = core::Bytes::eq(f32Back, temper_globals::g6.value);
    core::Str string = core::Float64::toString(bytes_matrix_core_bodies::bytesGetF32Be(temper_globals::g6.value, 16));
    core::Str value10 = core::Float64::toString(bytes_matrix_core_bodies::bytesGetF32Le(temper_globals::g6.value, 28));
    bool boolean = core::Bytes::eq(f64Back, temper_globals::g7.value);
    core::Console::log(console, "f32 " + core::Boolean::toString(eq) + " " + string + " " + value10 + " f64 " + core::Boolean::toString(boolean) + " " + core::Float64::toString(core::Bytes::getF64Be(temper_globals::g7.value, 48)));
    core::Str decoded;
    try {
      decoded = bytes_matrix_core_bodies::stringFromUtf8(core::List::get<std::shared_ptr<std::vector<uint8_t> const>>(goldens, 8));
    } catch (core::TemperBubble const &) {
      decoded = TEMPER_STR("invalid");
    }
    std::shared_ptr<std::string> codes = core::StringBuilder::make();
    {
      int32_t i3 = core::String::begin();
      while (core::String::hasIndex(decoded, i3)) {
        int32_t c = core::String::get(decoded, i3);
        i3 = core::String::next(decoded, i3);
        core::StringBuilder::append(codes, " " + core::Int::toString(c, 16));
      }
    }
    core::Console::log(console, "utf-8 " + core::Boolean::toString(decoded == temper_globals::text.value) + ":" + core::StringBuilder::toString(codes));
    double largest32 = (two - core::Float64::pow(two, -23.0)) * core::Float64::pow(two, 127.0);
    temper_globals::edges.value = core::List::make<double>(0.3333333333333333, 1.0 + core::Float64::pow(two, -24.0), 1.0 + 3.0 * core::Float64::pow(two, -24.0), largest32 + core::Float64::pow(two, 102.0), largest32 + core::Float64::pow(two, 103.0), -0.0, std::numeric_limits<double>::infinity(), -std::numeric_limits<double>::infinity(), std::numeric_limits<double>::quiet_NaN());
    core::Console::log(console, bytes_matrix_core_bodies::toHex(bytes_matrix_core_bodies::written([](std::shared_ptr<std::vector<uint8_t>> b) -> void { { int32_t length = core::List::length<double>(temper_globals::edges.value); int32_t i = 0; while (i < length) { double x = core::List::get<double>(temper_globals::edges.value, i); i = core::Int::add(i, 1); core::BytesBuilder::appendI32Be(b, float64ToFloat32Bits(x)); } } })));
    core::Console::log(console, bytes_matrix_core_bodies::toHex(bytes_matrix_core_bodies::written([](std::shared_ptr<std::vector<uint8_t>> b) -> void { { int32_t length = core::List::length<double>(temper_globals::edges.value); int32_t i = 0; while (i < length) { double x = core::List::get<double>(temper_globals::edges.value, i); i = core::Int::add(i, 1); core::BytesBuilder::appendF64Be(b, float64RoundToFloat32(x)); } } })));
  });
}

}  // namespace bytes_matrix_core_bodies
