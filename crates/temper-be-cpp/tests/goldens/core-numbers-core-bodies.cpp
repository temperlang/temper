// init.hpp
#pragma once

namespace core_numbers_core_bodies {

// Runs the module's top level, once. Exported functions, constructors,
// static functions, and accessors run it first, so calling it is
// optional.
void global_init_init();

}  // namespace core_numbers_core_bodies

// init.cpp
#include <core-numbers-core-bodies/init.hpp>

#include <temper-core/str.hpp>
#include <temper-core/list.hpp>
#include <temper-core/module_init.hpp>
#include <temper-core/boolean.hpp>
#include <temper-core/int.hpp>
#include <temper-core/int64.hpp>
#include <temper-core/float64.hpp>
#include <temper-core/console.hpp>
#include <cstdint>
#include <limits>
#include <memory>
#include <string>
#include <vector>

namespace core_numbers_core_bodies {

namespace core = temper::core;

namespace temper_globals {

static core::GlobalSlot<std::shared_ptr<std::vector<int32_t>>> digits;

}  // namespace temper_globals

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

static double float64RoundToFloat32(double float64) {
  return float64FromFloat32Bits(float64ToFloat32Bits(float64));
}

static int32_t from(int32_t index) {
  return core::List::reduceFromIndex(temper_globals::digits.value, 100, index, [](int32_t s, int32_t n) -> int32_t { return core::Int::add(core::Int::mul(s, 10), n); });
}

static core::Str bitsHex(double x) {
  return core::Int64::toString(core::Float64::toBits(x), 16);
}

static bool backFromBits(double x) {
  return core::Float64::eq(core::Float64::fromBits(core::Float64::toBits(x)), x);
}

void global_init_init() {
  core::init_once([] {
    temper_globals::digits.construct();
    std::shared_ptr<core::Console::Type> console = core::Console::get_console();
    int32_t one = 1;
    int32_t big = core::Int::mul(2147483647, one);
    int32_t small = core::Int::mul(INT32_MIN, one);
    core::Console::log(console, std::to_string(core::Int::add(big, 1)) + " " + std::to_string(core::Int::sub(small, 1)) + " " + std::to_string(core::Int::add(one, 1)) + " " + std::to_string(core::Int::sub(one, 1)) + " " + std::to_string(core::Int::add(small, 1)) + " " + std::to_string(core::Int::sub(big, 1)));
    int64_t one64 = core::Int::toInt64(one);
    int64_t big64 = core::Int64::mul(int64_t{9223372036854775807}, one64);
    int64_t small64 = core::Int64::sub(core::Int64::neg(big64), one64);
    core::Console::log(console, std::to_string(core::Int64::add(big64, int64_t{1})) + " " + std::to_string(core::Int64::sub(small64, int64_t{1})) + " " + std::to_string(core::Int64::sub(one64, int64_t{1})));
    core::Console::log(console, std::to_string(core::Int64::mul(big64, core::Int64::add(one64, one64))) + " " + std::to_string(core::Int64::sub(small64, one64)) + " " + std::to_string(core::Int64::mul(small64, small64)));
    int32_t zero = core::Int::sub(one, one);
    int32_t signum = core::Int::signum(big);
    int32_t int32 = core::Int::signum(small);
    int32_t value = core::Int::signum(zero);
    int32_t value2 = core::Int::signum(one);
    int32_t value3 = core::Int::signum(core::Int::sub(zero, one));
    core::Console::log(console, std::to_string(signum) + " " + std::to_string(int32) + " " + std::to_string(value) + " " + std::to_string(value2) + " " + std::to_string(value3) + " " + std::to_string(core::Int::signum(core::Int::add(small, 1))));
    temper_globals::digits.value = core::List::make<int32_t>(1, 2, 3);
    int32_t value4 = from(0);
    int32_t value5 = from(1);
    int32_t value6 = from(3);
    core::Console::log(console, std::to_string(value4) + " " + std::to_string(value5) + " " + std::to_string(value6) + " " + std::to_string(from(7)));
    double inf = 1e308 * 10.0;
    double nan = inf - inf;
    double ninf = 0.0 - inf;
    core::Console::log(console, core::Boolean::toString(core::Float64::near(nan, nan)) + " " + core::Boolean::toString(core::Float64::near(inf, inf)) + " " + core::Boolean::toString(core::Float64::near(ninf, ninf)) + " " + core::Boolean::toString(core::Float64::near(nan, 1.0)) + " " + core::Boolean::toString(core::Float64::near(1.0, nan)));
    core::Console::log(console, core::Boolean::toString(core::Float64::near(inf, 1.0)) + " " + core::Boolean::toString(core::Float64::near(inf, ninf)) + " " + core::Boolean::toString(core::Float64::near(inf, 1.0, 0.0, 0.0)) + " " + core::Boolean::toString(core::Float64::near(inf, inf, 0.0, 0.0)) + " " + core::Boolean::toString(core::Float64::near(inf, 1.0, 1.0, inf)) + " " + core::Boolean::toString(core::Float64::near(1.0, ninf, 1.0, inf)));
    core::Console::log(console, core::Boolean::toString(core::Float64::near(1.0, 1.5, nan, 1.0)) + " " + core::Boolean::toString(core::Float64::near(1.0, 1.5, 1.0, nan)) + " " + core::Boolean::toString(core::Float64::near(1.0, 1.0, nan, nan)) + " " + core::Boolean::toString(core::Float64::near(-0.0, 0.0, 0.0, 0.0)));
    core::Console::log(console, core::Boolean::toString(core::Float64::near(1.0, 1.0 + 1e-10)) + " " + core::Boolean::toString(core::Float64::near(1.0, 1.1)) + " " + core::Boolean::toString(core::Float64::near(1.0, 1.1, 0.2)) + " " + core::Boolean::toString(core::Float64::near(0.0, 1e-300, 1e-9, 1e-12)));
    core::Console::log(console, core::Boolean::toString(core::Float64::eq(core::Float64::max(nan, 1.0), nan)) + " " + core::Boolean::toString(core::Float64::eq(core::Float64::max(1.0, nan), nan)) + " " + core::Boolean::toString(core::Float64::eq(core::Float64::min(nan, 1.0), nan)) + " " + core::Boolean::toString(core::Float64::eq(core::Float64::min(1.0, nan), nan)));
    std::shared_ptr<std::vector<double>> bitsOf = core::List::make<double>(1.5, -0.0, core::Float64::pow(2.0, -1074.0), inf);
    core::Console::log(console, core::List::join(bitsOf, TEMPER_STR(" "), [](double x) -> core::Str { return bitsHex(x); }));
    core::Console::log(console, core::List::join(bitsOf, TEMPER_STR(" "), [](double x) -> core::Str { return core::Boolean::toString(backFromBits(x)); }));
    double read32 = float64FromFloat32Bits(1051372203);
    double rounded32 = float64RoundToFloat32(0.3333333333333333);
    core::Str string = bitsHex(read32);
    core::Console::log(console, string + " " + bitsHex(rounded32));
    core::Console::log(console, bitsHex(nan));
    core::Console::log(console, std::to_string(core::List::reduceFromIndex(temper_globals::digits.value, 0, -1, [](int32_t s, int32_t) -> int32_t { return core::Int::add(s, 1); })));
  });
}

}  // namespace core_numbers_core_bodies
