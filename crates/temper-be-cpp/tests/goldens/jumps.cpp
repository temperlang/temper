// init.hpp
#pragma once

namespace jumps {

// Runs the module's top level, once. Exported functions, constructors,
// static functions, and accessors run it first, so calling it is
// optional.
void global_init_init();

}  // namespace jumps

// init.cpp
#include <jumps/init.hpp>

#include <temper-core/module_init.hpp>
#include <temper-core/int.hpp>
#include <temper-core/console.hpp>
#include <cstdint>
#include <memory>
#include <string>

namespace jumps {

namespace core = temper::core;

namespace temper_globals {

static core::GlobalSlot<std::shared_ptr<core::Console::Type>> console;

}  // namespace temper_globals

static int32_t search(int32_t n) {
  int32_t found = -1;
  int32_t i = 0;
  while (i < n) {
    int32_t j = 0;
    while (true) {
      if (j >= n) {
        break;
      }
      if (core::Int::mul(i, j) == 6) {
        found = core::Int::add(core::Int::mul(i, 10), j);
        goto outerEnd;
      }
      j = core::Int::add(j, 1);
    }
    i = core::Int::add(i, 1);
  }
  outerEnd:;
  return found;
}

static int32_t odds(int32_t n) {
  int32_t k = 0;
  int32_t sum = 0;
  do {
    k = core::Int::add(k, 1);
    if ((k & 1) == 0) {
      continue;
    }
    sum = core::Int::add(sum, k);
  } while (k < n);
  return sum;
}

static int32_t pick(int32_t n) {
  int32_t r = 0;
  switch (n) {
    case 1: {
      int32_t c = 3;
      core::Console::log(temper_globals::console.value, std::to_string(c));
      r = c;
      break;
    }
    case 2: {
      int32_t c = 4;
      core::Console::log(temper_globals::console.value, std::to_string(c));
      r = c;
      break;
    }
    default:
      break;
  }
  return r;
}

void global_init_init() {
  core::init_once([] {
    temper_globals::console.construct();
    temper_globals::console.value = core::Console::get_console();
    core::Console::log(temper_globals::console.value, std::to_string(search(5)));
    core::Console::log(temper_globals::console.value, std::to_string(odds(9)));
    int32_t int32 = pick(1);
    int32_t value = core::Int::add(int32, pick(2));
    int32_t sum = core::Int::add(value, pick(3));
    core::Console::log(temper_globals::console.value, std::to_string(sum));
  });
}

}  // namespace jumps
