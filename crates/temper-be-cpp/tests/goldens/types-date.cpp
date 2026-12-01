// init.hpp
#pragma once

#include <std/temporal.hpp>

namespace date {

// Runs the module's top level, once. Exported functions, constructors,
// static functions, and accessors run it first, so calling it is
// optional.
void global_init_init();

}  // namespace date

// init.cpp
#include <date/init.hpp>

#include <temper-core/temper_panic.hpp>
#include <temper-core/nullable_param.hpp>
#include <temper-core/str.hpp>
#include <temper-core/list.hpp>
#include <temper-core/module_init.hpp>
#include <temper-core/int.hpp>
#include <temper-core/console.hpp>
#include <temper-core/date.hpp>
#include <cstdint>
#include <memory>
#include <string>
#include <vector>

namespace date {

namespace core = temper::core;

static std::shared_ptr<temper_std::Date> date(int32_t year, int32_t month, int32_t day) {
  {
    std::shared_ptr<temper_std::Date> subject = core::Date::fromYmd<temper_std::Date>(year, month, day);
    if (subject == nullptr) {
      core::panic();
    } else {
      return subject;
    }
  }
}

static core::Str check(int32_t year, int32_t month, int32_t day) {
  {
    std::shared_ptr<temper_std::Date> subject2 = core::Date::fromYmd<temper_std::Date>(year, month, day);
    core::NullableParam<core::Str> subject = subject2 == nullptr ? nullptr : core::NullableParam<core::Str>(core::Date::toString(subject2));
    if (subject == nullptr) {
      return TEMPER_STR("none");
    } else {
      return subject.value;
    }
  }
}

void global_init_init() {
  core::init_once([] {
    temper_std::global_init_temporal();
    std::shared_ptr<core::Console::Type> console = core::Console::get_console();
    std::shared_ptr<temper_std::Date> d = date(2023, 6, 29);
    core::Console::log(console, "year    = " + std::to_string(d->year) + "\nmonth   = " + std::to_string(d->month) + "\nday     = " + std::to_string(d->day) + "\nweekday = " + std::to_string(((core::Date::getDayOfWeek(d) + 6) % 7) + 1));
    core::Console::log(console, "ISO 8601: " + core::Date::toString(d));
    std::shared_ptr<temper_std::Date> yonksAgo = date(12, 11, 10);
    core::Console::log(console, "ISO 8601 yonks: " + core::Date::toString(yonksAgo));
    core::Console::log(console, "yonksAgo.year = " + std::to_string(yonksAgo->year));
    {
      std::shared_ptr<std::vector<int32_t>> list = core::List::make<int32_t>(1700, 1800, 1900, 2000, 2100, 2400);
      int32_t length = core::List::length<int32_t>(list);
      int32_t i = 0;
      while (i < length) {
        int32_t y = core::List::get<int32_t>(list, i);
        i = core::Int::add(i, 1);
        int32_t int32 = ((core::Date::getDayOfWeek(date(y, 1, 1)) + 6) % 7) + 1;
        core::Console::log(console, std::to_string(y) + ": Jan 1 weekday " + std::to_string(int32) + ", Mar 1 weekday " + std::to_string(((core::Date::getDayOfWeek(date(y, 3, 1)) + 6) % 7) + 1));
      }
    }
    core::Str string = check(2024, 2, 29);
    core::Str value = check(2023, 2, 29);
    core::Str value2 = check(1900, 2, 29);
    core::Str value3 = check(2023, 4, 31);
    core::Str value4 = check(2023, 13, 1);
    core::Str value5 = check(2023, 0, 1);
    core::Str value6 = check(2023, 1, 0);
    core::Console::log(console, string + " " + value + " " + value2 + " " + value3 + " " + value4 + " " + value5 + " " + value6 + " " + check(2023, 12, 31));
    core::Date::today<temper_std::Date>();
    std::shared_ptr<temper_std::Date> start = date(2010, 3, 21);
    int32_t firstYears = core::Date::yearsBetween(start, date(2012, 3, 20));
    core::Console::log(console, "First years between: " + std::to_string(firstYears));
    int32_t secondYears = core::Date::yearsBetween(start, date(2012, 3, 21));
    core::Console::log(console, "Second years between: " + std::to_string(secondYears));
    std::shared_ptr<temper_std::Date> subject = core::Date::fromIso<temper_std::Date>(TEMPER_STR("1596-03-31"));
    if (subject == nullptr) {
      core::panic();
    }
    std::shared_ptr<temper_std::Date> rdc = subject;
    core::Console::log(console, "Happy birthday, René: day=" + std::to_string(rdc->day) + ", month=" + std::to_string(rdc->month) + ", year=" + std::to_string(rdc->year));
  });
}

}  // namespace date
