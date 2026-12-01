// init.hpp
#pragma once

#include <temper-core/str.hpp>
#include <temper-core/promise.hpp>
#include <temper-core/expected.hpp>
#include <temper-core/failure.hpp>
#include <cstdint>
#include <functional>
#include <memory>

namespace host_exceptions_a_panic_in_a_generator_s_step {

// Runs the module's top level, once. Exported functions, constructors,
// static functions, and accessors run it first, so calling it is
// optional.
void global_init_init();

struct OopsError;
struct Oops;

struct OopsError : public virtual temper::core::Failure {};

struct Oops : public virtual OopsError {
  static std::shared_ptr<Oops> make();
  temper::core::Str get_message() const override;
};

temper::core::Expected<int32_t, std::shared_ptr<Oops>> hostFails(int32_t n);
int32_t specific(std::function<temper::core::Expected<int32_t, std::shared_ptr<Oops>>()> const & f);
std::shared_ptr<temper::core::Promise<int32_t>> hostBroken();

}  // namespace host_exceptions_a_panic_in_a_generator_s_step

// init.cpp
#include <host-exceptions-a-panic-in-a-generator-s-step/init.hpp>

#include <temper-core/list.hpp>
#include <temper-core/module_init.hpp>
#include <temper-core/boolean.hpp>
#include <temper-core/console.hpp>
#include <temper-core/generator.hpp>
#include <vector>
#include <temper-core/core.hpp>
#include "_connected.hpp"

namespace host_exceptions_a_panic_in_a_generator_s_step {

namespace core = temper::core;

std::shared_ptr<Oops> Oops::make() {
  global_init_init();
  std::shared_ptr<Oops> self = std::make_shared<Oops>();
  return self;
}

core::Str Oops::get_message() const {
  return TEMPER_STR("oops");
}

core::Expected<int32_t, std::shared_ptr<Oops>> hostFails(int32_t n) {
  global_init_init();
  return _connected::hostFails(n);
}

int32_t specific(std::function<core::Expected<int32_t, std::shared_ptr<Oops>>()> const & f) {
  global_init_init();
  auto result = f();
  if (result.has_value()) {
    return *result;
  } else {
    return -1;
  }
}

std::shared_ptr<core::Promise<int32_t>> hostBroken() {
  global_init_init();
  return _connected::hostBroken();
}

static std::shared_ptr<core::Generator<int32_t>> generated(std::function<std::shared_ptr<core::Generator<int32_t>>()> const & make_) {
  return make_();
}

void global_init_init() {
  core::init_once([] {
    std::shared_ptr<core::Console::Type> console = core::Console::get_console();
    core::Console::log(console, TEMPER_STR("before"));
    auto fn = []() -> std::shared_ptr<core::Generator<int32_t>> {
      std::shared_ptr<int32_t> caseIndex = std::make_shared<int32_t>(0);
      std::shared_ptr<std::shared_ptr<std::vector<int32_t>>> ls = std::make_shared<std::shared_ptr<std::vector<int32_t>>>(nullptr);
      std::shared_ptr<std::shared_ptr<Oops>> caught = std::make_shared<std::shared_ptr<Oops>>(nullptr);
      auto convertedCoroutine = [=](std::shared_ptr<core::Generator<int32_t>>) -> core::Expected<std::shared_ptr<core::GeneratorResult<int32_t>>, std::shared_ptr<core::BrokenGenerator>> {
        while (true) {
          int32_t caseIndexLocal = (*caseIndex);
          *caseIndex = -1;
          switch (caseIndexLocal) {
            case 0:
              *ls = core::List::make<int32_t>(1);
              *caseIndex = 4;
              break;
            case 1: {
              std::shared_ptr<core::BrokenGenerator> brokenGenerator = core::BrokenGenerator::make();
              return core::unexpected(core::with_cause(brokenGenerator, (*caught)));
            }
            case 2:
              *caseIndex = 3;
              return core::ValueResult<int32_t>::make(-1);
            case 3: {
              auto result = [&]() -> core::Expected<void, std::shared_ptr<Oops>> {
                return core::unexpected(Oops::make());
              }();
              if (!result.has_value()) {
                std::shared_ptr<Oops> failure = result.error();
                *caught = failure;
                *caseIndex = 1;
                continue;
              }
              break;
            }
            case 4:
              *caseIndex = 5;
              return core::ValueResult<int32_t>::make(core::List::get<int32_t>((*ls), 0));
            case 5:
              *caseIndex = 6;
              return core::ValueResult<int32_t>::make(core::List::get<int32_t>((*ls), 5));
            case 6: {
              auto result2 = [&]() -> core::Expected<void, std::shared_ptr<Oops>> {
                return core::unexpected(Oops::make());
              }();
              if (!result2.has_value()) {
                *caseIndex = 2;
                continue;
              }
              break;
            }
            default:
              return core::doneResult();
          }
        }
      };
      return core::adapt_generator_fn<int32_t>(convertedCoroutine);
    };
    std::shared_ptr<core::Generator<int32_t>> outOfBounds = host_exceptions_a_panic_in_a_generator_s_step::generated(fn);
    auto Result = core::next(outOfBounds);
    if (!Result.has_value()) {
    }
    std::shared_ptr<core::GeneratorResult<int32_t>> r;
    auto Result2 = core::next(outOfBounds);
    if (Result2.has_value()) {
      r = *Result2;
    } else {
      std::shared_ptr<core::BrokenGenerator> e = Result2.error();
      core::Console::log(console, "caught " + e->get_message());
      r = nullptr;
    }
    core::Console::log(console, "after " + core::Boolean::toString(r == nullptr));
  });
}

}  // namespace host_exceptions_a_panic_in_a_generator_s_step

// _connected.hpp: host code, as it is
// main.cpp
#include "host-exceptions-a-panic-in-a-generator-s-step/init.hpp"
#include "temper-core/stack_trace.hpp"

int main() {
  temper::core::install_stack_traces();
  host_exceptions_a_panic_in_a_generator_s_step::global_init_init();
}

// CMakeLists.txt
# Generated by Temper.
cmake_minimum_required(VERSION 3.10)
project(host-exceptions-a-panic-in-a-generator-s-step LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 14)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)
find_package(Threads REQUIRED)

add_library(host-exceptions-a-panic-in-a-generator-s-step init.cpp)
target_include_directories(host-exceptions-a-panic-in-a-generator-s-step PUBLIC ${CMAKE_CURRENT_SOURCE_DIR}/..)
target_link_libraries(host-exceptions-a-panic-in-a-generator-s-step PUBLIC Threads::Threads)

# Stack traces for the programs, not the library (temper-core/stack_trace.hpp).
include(${CMAKE_CURRENT_SOURCE_DIR}/../temper-core/stack_trace.cmake)
add_executable(host-exceptions-a-panic-in-a-generator-s-step-main main.cpp)
target_link_libraries(host-exceptions-a-panic-in-a-generator-s-step-main PRIVATE host-exceptions-a-panic-in-a-generator-s-step)
temper_stack_traces(host-exceptions-a-panic-in-a-generator-s-step-main)

