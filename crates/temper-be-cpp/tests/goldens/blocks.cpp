// init.hpp
#pragma once

namespace blocks {

// Runs the module's top level, once. Exported functions, constructors,
// static functions, and accessors run it first, so calling it is
// optional.
void global_init_init();

}  // namespace blocks

// init.cpp
#include <blocks/init.hpp>

#include <temper-core/str.hpp>
#include <temper-core/list.hpp>
#include <temper-core/module_init.hpp>
#include <temper-core/int.hpp>
#include <temper-core/console.hpp>
#include <temper-core/list_builder.hpp>
#include <cstdint>
#include <memory>
#include <string>
#include <vector>

namespace blocks {

namespace core = temper::core;

namespace temper_globals {

static core::GlobalSlot<std::shared_ptr<core::Console::Type>> console;

}  // namespace temper_globals

static int32_t helper() {
  return 1;
}

static int32_t shadowed() {
  int32_t t = 0;
  {
    int32_t helper2 = 5;
    t = core::Int::add(t, helper2);
  }
  return core::Int::add(t, helper());
}

static core::Str redeclared() {
  core::Str s = core::Str();
  {
    int32_t x = 1;
    s = s + std::to_string(core::Int::add(x, 1));
  }
  {
    core::Str x = TEMPER_STR("a");
    s = s + x + "b";
  }
  return s;
}

static int32_t scoped(int32_t n) {
  int32_t t = 0;
  {
    int32_t doubled = core::Int::mul(n, 2);
    t = core::Int::add(t, doubled);
  }
  int32_t i = 0;
  while (i < n) {
    t = core::Int::add(t, i);
    i = core::Int::add(i, 1);
  }
  t = core::Int::add(t, 1);
  return t;
}

static std::shared_ptr<std::vector<int32_t>> counts() {
  return core::List::make<int32_t>(1, 2, 3);
}

static int32_t held() {
  int32_t t = 0;
  {
    std::shared_ptr<std::vector<int32_t>> list = counts();
    int32_t length = core::List::length<int32_t>(list);
    int32_t i = 0;
    while (i < length) {
      int32_t c = core::List::get<int32_t>(list, i);
      i = core::Int::add(i, 1);
      t = core::Int::add(t, c);
    }
  }
  {
    std::shared_ptr<std::vector<int32_t>> b = core::ListBuilder::make<int32_t>();
    while (core::List::length<int32_t>(b) < 3) {
      t = core::Int::add(t, 1);
      core::ListBuilder::add<int32_t>(b, t);
    }
  }
  {
    std::shared_ptr<std::vector<int32_t>> list = counts();
    int32_t length = core::List::length<int32_t>(list);
    int32_t i = 0;
    while (i < length) {
      {
        int32_t c = core::List::get<int32_t>(list, i);
        i = core::Int::add(i, 1);
        {
          std::shared_ptr<std::vector<int32_t>> list2 = counts();
          int32_t length2 = core::List::length<int32_t>(list2);
          int32_t i2 = 0;
          while (i2 < length2) {
            int32_t d = core::List::get<int32_t>(list2, i2);
            i2 = core::Int::add(i2, 1);
            if (d > c) {
              goto outerNext;
            }
            if (c == 3) {
              goto outerEnd;
            }
            t = core::Int::add(t, d);
          }
        }
      }
      outerNext:;
    }
    outerEnd:;
  }
  return t;
}

static int32_t chain(int32_t n) {
  int32_t d;
  if (n == 0) {
    d = 10;
  } else if (n == 1) {
    d = 11;
  } else {
    d = 12;
  }
  return core::Int::add(d, n);
}

static int32_t again(int32_t n) {
  int32_t d;
  if (n > 0) {
    d = n;
  } else {
    d = core::Int::neg(n);
  }
  d = core::Int::add(d, 1);
  return d;
}

static int32_t partial(int32_t n) {
  int32_t total = 0;
  int32_t d;
  if (n > 0) {
    d = n;
    total = core::Int::add(total, d);
  } else {
    core::Console::log(temper_globals::console.value, TEMPER_STR("none"));
  }
  return total;
}

static int32_t unset(int32_t n) {
  int32_t d;
  static_cast<void>(d);
  if (n > 0) {
    d = core::Int::mul(n, 2);
  } else {
    core::Console::log(temper_globals::console.value, TEMPER_STR("unset"));
  }
  return n;
}

void global_init_init() {
  core::init_once([] {
    temper_globals::console.construct();
    temper_globals::console.value = core::Console::get_console();
    core::Console::log(temper_globals::console.value, "shadowed " + std::to_string(shadowed()));
    core::Console::log(temper_globals::console.value, "redeclared " + redeclared());
    core::Console::log(temper_globals::console.value, "scoped " + std::to_string(scoped(3)));
    core::Console::log(temper_globals::console.value, "held " + std::to_string(held()));
    core::Console::log(temper_globals::console.value, "chain " + std::to_string(chain(0)) + " " + std::to_string(chain(1)) + " " + std::to_string(chain(2)));
    core::Console::log(temper_globals::console.value, "again " + std::to_string(again(2)) + " " + std::to_string(again(-3)));
    int32_t int32 = partial(2);
    core::Console::log(temper_globals::console.value, "partial " + std::to_string(int32) + " " + std::to_string(partial(0)));
    int32_t value = unset(3);
    core::Console::log(temper_globals::console.value, "unset " + std::to_string(value) + " " + std::to_string(unset(0)));
  });
}

}  // namespace blocks
