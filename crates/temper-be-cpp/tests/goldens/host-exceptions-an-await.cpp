// init.hpp
#pragma once

#include <temper-core/str.hpp>
#include <temper-core/promise.hpp>
#include <temper-core/expected.hpp>
#include <temper-core/failure.hpp>
#include <cstdint>
#include <functional>
#include <memory>

namespace host_exceptions_an_await {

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

}  // namespace host_exceptions_an_await

// init.cpp
#include <host-exceptions-an-await/init.hpp>

#include <temper-core/nullable_param.hpp>
#include <temper-core/base_types.hpp>
#include <temper-core/module_init.hpp>
#include <temper-core/casting.hpp>
#include <temper-core/console.hpp>
#include <temper-core/generator.hpp>
#include <string>
#include <temper-core/core.hpp>
#include "_connected.hpp"

namespace host_exceptions_an_await {

namespace core = temper::core;

namespace temper_globals {

static core::GlobalSlot<std::shared_ptr<core::Console::Type>> console;

}  // namespace temper_globals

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

static core::Str caused(std::shared_ptr<core::Failure> const & e) {
  {
    std::shared_ptr<core::Failure> subject2 = e->get_cause();
    core::NullableParam<core::Str> subject = subject2 == nullptr ? nullptr : core::NullableParam<core::Str>(subject2->get_message());
    if (subject == nullptr) {
      return TEMPER_STR("nothing");
    } else {
      return subject.value;
    }
  }
}

void global_init_init() {
  core::init_once([] {
    temper_globals::console.construct();
    temper_globals::console.value = core::Console::get_console();
    core::Console::log(temper_globals::console.value, TEMPER_STR("before"));
    auto fn = []() -> std::shared_ptr<core::SafeGenerator<std::shared_ptr<core::Empty>>> {
      std::shared_ptr<int32_t> caseIndex = std::make_shared<int32_t>(0);
      std::shared_ptr<std::shared_ptr<core::Promise<int32_t>>> p = std::make_shared<std::shared_ptr<core::Promise<int32_t>>>(nullptr);
      std::shared_ptr<int32_t> first = std::make_shared<int32_t>(0);
      std::shared_ptr<int32_t> again = std::make_shared<int32_t>(0);
      std::shared_ptr<std::shared_ptr<core::PromiseBuilder<int32_t>>> ours = std::make_shared<std::shared_ptr<core::PromiseBuilder<int32_t>>>(nullptr);
      std::shared_ptr<int32_t> o = std::make_shared<int32_t>(0);
      std::shared_ptr<int32_t> m = std::make_shared<int32_t>(0);
      std::shared_ptr<std::shared_ptr<core::BrokenPromise>> e = std::make_shared<std::shared_ptr<core::BrokenPromise>>(nullptr);
      std::shared_ptr<std::shared_ptr<core::Promise<int32_t>>> awaited = std::make_shared<std::shared_ptr<core::Promise<int32_t>>>(nullptr);
      std::shared_ptr<std::shared_ptr<core::BrokenPromise>> e2 = std::make_shared<std::shared_ptr<core::BrokenPromise>>(nullptr);
      std::shared_ptr<std::shared_ptr<core::Promise<int32_t>>> awaited2 = std::make_shared<std::shared_ptr<core::Promise<int32_t>>>(nullptr);
      std::shared_ptr<std::shared_ptr<core::BrokenPromise>> e3 = std::make_shared<std::shared_ptr<core::BrokenPromise>>(nullptr);
      std::shared_ptr<std::shared_ptr<core::Promise<int32_t>>> awaited3 = std::make_shared<std::shared_ptr<core::Promise<int32_t>>>(nullptr);
      auto convertedCoroutine = [=](std::shared_ptr<core::SafeGenerator<std::shared_ptr<core::Empty>>> generator) -> std::shared_ptr<core::GeneratorResult<std::shared_ptr<core::Empty>>> {
        while (true) {
          int32_t caseIndexLocal = (*caseIndex);
          *caseIndex = -1;
          switch (caseIndexLocal) {
            case 0:
              *p = hostBroken();
              *caseIndex = 3;
              break;
            case 1:
              core::Console::log(temper_globals::console.value, "first caused by " + host_exceptions_an_await::caused(core::to_base<core::Failure>((*e))));
              *first = -1;
              *caseIndex = 2;
              break;
            case 2:
              *awaited2 = (*p);
              *caseIndex = 7;
              core::awake_upon((*awaited2), generator);
              return core::ValueResult<std::shared_ptr<core::Empty>>::make(core::empty());
            case 3:
              *awaited = (*p);
              *caseIndex = 4;
              core::awake_upon((*awaited), generator);
              return core::ValueResult<std::shared_ptr<core::Empty>>::make(core::empty());
            case 4: {
              auto Result = core::get_promise_result_sync((*awaited));
              if (Result.has_value()) {
                *first = *Result;
              } else {
                std::shared_ptr<core::BrokenPromise> failure = Result.error();
                *e = failure;
                *caseIndex = 1;
                continue;
              }
              *caseIndex = 2;
              break;
            }
            case 5:
              core::Console::log(temper_globals::console.value, "again caused by " + host_exceptions_an_await::caused(core::to_base<core::Failure>((*e2))));
              *again = -2;
              *caseIndex = 6;
              break;
            case 6:
              core::Console::log(temper_globals::console.value, "after " + std::to_string((*first)) + " " + std::to_string((*again)));
              *ours = core::PromiseBuilderNs::make<int32_t>();
              core::breakpromise((*ours));
              *caseIndex = 10;
              break;
            case 7: {
              auto Result2 = core::get_promise_result_sync((*awaited2));
              if (Result2.has_value()) {
                *again = *Result2;
              } else {
                std::shared_ptr<core::BrokenPromise> failure = Result2.error();
                *e2 = failure;
                *caseIndex = 5;
                continue;
              }
              *caseIndex = 6;
              break;
            }
            case 8:
              core::Console::log(temper_globals::console.value, "ours caused by " + host_exceptions_an_await::caused(core::to_base<core::Failure>((*e3))));
              *o = -3;
              *caseIndex = 9;
              break;
            case 9: {
              core::Console::log(temper_globals::console.value, "after " + std::to_string((*o)));
              auto hostFailsResult = hostFails(1);
              if (hostFailsResult.has_value()) {
                *m = *hostFailsResult;
              } else {
                *m = -4;
              }
              core::Console::log(temper_globals::console.value, "after " + std::to_string((*m)));
              return core::doneResult();
            }
            case 10:
              *awaited3 = core::getpromise((*ours));
              *caseIndex = 11;
              core::awake_upon((*awaited3), generator);
              return core::ValueResult<std::shared_ptr<core::Empty>>::make(core::empty());
            case 11: {
              auto Result3 = core::get_promise_result_sync((*awaited3));
              if (Result3.has_value()) {
                *o = *Result3;
              } else {
                std::shared_ptr<core::BrokenPromise> failure = Result3.error();
                *e3 = failure;
                *caseIndex = 8;
                continue;
              }
              *caseIndex = 9;
              break;
            }
            default:
              return core::doneResult();
          }
        }
      };
      return core::safe_adapt_generator_fn<std::shared_ptr<core::Empty>>(convertedCoroutine);
    };
    core::async_run(fn);
  });
}

}  // namespace host_exceptions_an_await

// _connected.hpp: host code, as it is
// main.cpp
#include "host-exceptions-an-await/init.hpp"
#include "temper-core/stack_trace.hpp"

int main() {
  temper::core::install_stack_traces();
  host_exceptions_an_await::global_init_init();
}

// CMakeLists.txt
# Generated by Temper.
cmake_minimum_required(VERSION 3.10)
project(host-exceptions-an-await LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 14)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)
find_package(Threads REQUIRED)

add_library(host-exceptions-an-await init.cpp)
target_include_directories(host-exceptions-an-await PUBLIC ${CMAKE_CURRENT_SOURCE_DIR}/..)
target_link_libraries(host-exceptions-an-await PUBLIC Threads::Threads)

# Stack traces for the programs, not the library (temper-core/stack_trace.hpp).
include(${CMAKE_CURRENT_SOURCE_DIR}/../temper-core/stack_trace.cmake)
add_executable(host-exceptions-an-await-main main.cpp)
target_link_libraries(host-exceptions-an-await-main PRIVATE host-exceptions-an-await)
temper_stack_traces(host-exceptions-an-await-main)

