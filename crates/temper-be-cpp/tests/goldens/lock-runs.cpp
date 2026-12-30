// init.hpp
#pragma once

#include <cstdint>

namespace lock_runs {

// Runs the module's top level, once. Exported functions, constructors,
// static functions, and accessors run it first, so calling it is
// optional.
void global_init_init();

int32_t h();
int32_t f();

}  // namespace lock_runs

// init.cpp
#include <lock-runs/init.hpp>

#include <temper-core/module_init.hpp>
#include <temper-core/int.hpp>
#include <temper-core/console.hpp>
#include <memory>
#include <mutex>
#include <string>

namespace lock_runs {

namespace core = temper::core;

namespace temper_globals {

static core::GlobalSlot<int32_t> count;

}  // namespace temper_globals

static std::mutex moduleMutex;

static int32_t g();

int32_t h() {
  global_init_init();
  {
    std::lock_guard<std::mutex> lock(moduleMutex);
    temper_globals::count.value = core::Int::add(temper_globals::count.value, 1);
  }
  int32_t y = 2;
  int32_t z = g();
  return core::Int::add(y, z);
}

int32_t f() {
  global_init_init();
  {
    std::lock_guard<std::mutex> lock(moduleMutex);
    temper_globals::count.value = core::Int::add(temper_globals::count.value, 1);
  }
  int32_t x = g();
  return x;
}

static int32_t g() {
  std::lock_guard<std::mutex> lock(moduleMutex);
  return temper_globals::count.value;
}

void global_init_init() {
  core::init_once([] {
    temper_globals::count.construct();
    std::shared_ptr<core::Console::Type> console = core::Console::get_console();
    temper_globals::count.value = 0;
    int32_t int32 = f();
    core::Console::log(console, std::to_string(int32) + " " + std::to_string(h()));
  });
}

}  // namespace lock_runs
