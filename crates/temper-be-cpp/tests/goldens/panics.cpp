// init.hpp
#pragma once

#include <std/regex.hpp>
#include <std/temporal.hpp>
#include <std/json.hpp>

namespace panics {

// Runs the module's top level, once. Exported functions, constructors,
// static functions, and accessors run it first, so calling it is
// optional.
void global_init_init();

}  // namespace panics

// init.cpp
#include <panics/init.hpp>

#include <temper-core/temper_panic.hpp>
#include <temper-core/nullable_param.hpp>
#include <temper-core/str.hpp>
#include <temper-core/list.hpp>
#include <temper-core/module_init.hpp>
#include <temper-core/casting.hpp>
#include <temper-core/boolean.hpp>
#include <temper-core/int64.hpp>
#include <temper-core/float64.hpp>
#include <temper-core/console.hpp>
#include <temper-core/string.hpp>
#include <temper-core/date.hpp>
#include <cstdint>
#include <memory>
#include <string>

namespace panics {

namespace core = temper::core;

static core::NullableParam<int32_t> positive(int32_t n) {
  if (n > 0) {
    return nullptr;
  }
  return n;
}

static int32_t explode(int32_t n) {
  if (n > 0) {
    core::panic();
  }
  return n;
}

void global_init_init() {
  core::init_once([] {
    temper_std::global_init_regex();
    temper_std::global_init_temporal();
    temper_std::global_init_json();
    std::shared_ptr<core::Console::Type> console = core::Console::get_console();
    core::NullableParam<int32_t> subject = positive(0);
    int32_t zero = subject == nullptr ? -1 : subject.value;
    core::NullableParam<int32_t> subject2 = positive(1);
    int32_t a = subject2 == nullptr ? -1 : subject2.value;
    core::NullableParam<int32_t> subject3 = core::String::toInt32(TEMPER_STR("nope"));
    int32_t e = subject3 == nullptr ? -5 : subject3.value;
    core::NullableParam<double> subject4 = core::String::toFloat64(TEMPER_STR("x"));
    double f = subject4 == nullptr ? -6.0 : subject4.value;
    std::shared_ptr<temper_std::Regex> digits = temper_std::Repeat::make(core::to_base<temper_std::RegexNode>(temper_std::CodeSet::make(core::List::make<std::shared_ptr<temper_std::CodePart>>(core::to_base<temper_std::CodePart>(temper_std::CodeRange::make(48, 57))), false)), 1, nullptr, false)->compiled();
    std::shared_ptr<temper_std::Match> subject7 = digits->find(TEMPER_STR("none"));
    std::shared_ptr<temper_std::Group> subject6 = subject7 == nullptr ? nullptr : subject7->full;
    core::NullableParam<core::Str> subject5 = subject6 == nullptr ? nullptr : core::NullableParam<core::Str>(subject6->value);
    core::Str h = subject5 == nullptr ? TEMPER_STR("no digits") : subject5.value;
    core::Console::log(console, std::to_string(zero) + " " + std::to_string(a) + " " + std::to_string(e) + " " + core::Boolean::toString(core::Float64::eq(f, -6.0)) + " " + h);
    core::NullableParam<int64_t> subject8 = core::String::toInt64(TEMPER_STR("zz"));
    int64_t k = subject8 == nullptr ? int64_t{-7} : subject8.value;
    core::NullableParam<int32_t> subject9 = core::String::toInt32(TEMPER_STR("99999999999"));
    int32_t l = subject9 == nullptr ? -8 : subject9.value;
    core::NullableParam<int32_t> subject10 = core::Float64::toInt32(1e20);
    int32_t m = subject10 == nullptr ? -9 : subject10.value;
    core::NullableParam<int32_t> subject11 = core::Int64::toInt32(int64_t{5000000000});
    int32_t n = subject11 == nullptr ? -10 : subject11.value;
    std::shared_ptr<temper_std::Date> subject13 = core::Date::fromIso<temper_std::Date>(TEMPER_STR("2023-13-01"));
    core::NullableParam<core::Str> subject12 = subject13 == nullptr ? nullptr : core::NullableParam<core::Str>(core::Date::toString(subject13));
    core::Str t = subject12 == nullptr ? TEMPER_STR("bad date") : subject12.value;
    core::Str u = temper_std::parseJson(TEMPER_STR("[1,")) == nullptr ? TEMPER_STR("bad json") : TEMPER_STR("parsed");
    core::Console::log(console, std::to_string(k) + " " + std::to_string(l) + " " + std::to_string(m) + " " + std::to_string(n) + " " + t + " " + u);
    core::Console::log(console, TEMPER_STR("panicking"));
    int32_t p = explode(1);
    core::Console::log(console, "after the panic " + std::to_string(p));
  });
}

}  // namespace panics
