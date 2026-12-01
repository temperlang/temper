// init.hpp
#pragma once

#include <temper-core/str.hpp>
#include <temper-core/promise.hpp>
#include <temper-core/expected.hpp>
#include <temper-core/failure.hpp>
#include <cstdint>
#include <functional>
#include <memory>
#include <count-errors/init.hpp>

namespace host_exceptions_a_generic_call_s_handler_of_several_libraries {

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

}  // namespace host_exceptions_a_generic_call_s_handler_of_several_libraries

// init.cpp
#include <host-exceptions-a-generic-call-s-handler-of-several-libraries/init.hpp>

#include <temper-core/list.hpp>
#include <temper-core/module_init.hpp>
#include <temper-core/int.hpp>
#include <temper-core/console.hpp>
#include <string>
#include <vector>
#include <temper-core/core.hpp>
#include "_connected.hpp"

namespace host_exceptions_a_generic_call_s_handler_of_several_libraries {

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

static core::Expected<int32_t, std::shared_ptr<Oops>> checked(int32_t n) {
  if (n > 1) {
    return core::unexpected(Oops::make());
  }
  return n;
}

static core::Str counted(std::shared_ptr<std::vector<core::Str>> const & texts) {
  std::shared_ptr<std::vector<int32_t>> counts;
  auto fn = [](core::Str t) -> core::Expected<int32_t, std::shared_ptr<core::Failure>> {
    auto parseCountResult = count_errors::parseCount(t);
    if (!parseCountResult.has_value()) {
      return core::unexpected(parseCountResult.error());
    }
    auto checkedResult = checked(*parseCountResult);
    if (!checkedResult.has_value()) {
      return core::unexpected(checkedResult.error());
    }
    return *checkedResult;
  };
  auto Result = core::List::tryMap(texts, fn);
  if (Result.has_value()) {
    counts = *Result;
  } else {
    std::shared_ptr<core::Failure> e = Result.error();
    core::Console::log(temper_globals::console.value, "caught " + e->get_message());
    counts = core::List::make<int32_t>();
  }
  return "[" + core::List::join(counts, TEMPER_STR(","), [](int32_t n) -> core::Str { return std::to_string(n); }) + "]";
}

void global_init_init() {
  core::init_once([] {
    temper_globals::console.construct();
    count_errors::global_init_init();
    temper_globals::console.value = core::Console::get_console();
    core::Console::log(temper_globals::console.value, TEMPER_STR("before"));
    core::Console::log(temper_globals::console.value, "counted " + host_exceptions_a_generic_call_s_handler_of_several_libraries::counted(core::List::make<core::Str>(TEMPER_STR("zero"), TEMPER_STR("zero"))));
    core::Console::log(temper_globals::console.value, "counted " + host_exceptions_a_generic_call_s_handler_of_several_libraries::counted(core::List::make<core::Str>(TEMPER_STR("zero"), TEMPER_STR("nine"))));
    core::Console::log(temper_globals::console.value, "counted " + host_exceptions_a_generic_call_s_handler_of_several_libraries::counted(core::List::make<core::Str>(TEMPER_STR("two"))));
    std::shared_ptr<std::vector<int32_t>> h;
    auto fn = [](core::Str t) -> core::Expected<int32_t, std::shared_ptr<core::Failure>> {
      auto parseCountResult = count_errors::parseCount(t);
      if (!parseCountResult.has_value()) {
        return core::unexpected(parseCountResult.error());
      }
      int32_t int32 = *parseCountResult;
      auto hostFailsResult = hostFails(1);
      if (!hostFailsResult.has_value()) {
        return core::unexpected(hostFailsResult.error());
      }
      return core::Int::add(int32, *hostFailsResult);
    };
    auto Result = core::List::tryMap(core::List::make<core::Str>(TEMPER_STR("zero")), fn);
    if (Result.has_value()) {
      h = *Result;
    } else {
      h = core::List::make<int32_t>(-1);
    }
    core::Console::log(temper_globals::console.value, "after " + std::to_string(core::List::get<int32_t>(h, 0)));
  });
}

}  // namespace host_exceptions_a_generic_call_s_handler_of_several_libraries

// _connected.hpp: host code, as it is
// main.cpp
#include "host-exceptions-a-generic-call-s-handler-of-several-libraries/init.hpp"
#include "temper-core/stack_trace.hpp"

int main() {
  temper::core::install_stack_traces();
  host_exceptions_a_generic_call_s_handler_of_several_libraries::global_init_init();
}

// CMakeLists.txt
# Generated by Temper.
cmake_minimum_required(VERSION 3.10)
project(host-exceptions-a-generic-call-s-handler-of-several-libraries LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 14)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)
find_package(Threads REQUIRED)
if(NOT TARGET count-errors)
  add_subdirectory(${CMAKE_CURRENT_SOURCE_DIR}/../count-errors ${CMAKE_CURRENT_BINARY_DIR}/count-errors)
endif()

add_library(host-exceptions-a-generic-call-s-handler-of-several-libraries init.cpp)
target_include_directories(host-exceptions-a-generic-call-s-handler-of-several-libraries PUBLIC ${CMAKE_CURRENT_SOURCE_DIR}/..)
target_link_libraries(host-exceptions-a-generic-call-s-handler-of-several-libraries PUBLIC Threads::Threads count-errors)

# Stack traces for the programs, not the library (temper-core/stack_trace.hpp).
include(${CMAKE_CURRENT_SOURCE_DIR}/../temper-core/stack_trace.cmake)
add_executable(host-exceptions-a-generic-call-s-handler-of-several-libraries-main main.cpp)
target_link_libraries(host-exceptions-a-generic-call-s-handler-of-several-libraries-main PRIVATE host-exceptions-a-generic-call-s-handler-of-several-libraries)
temper_stack_traces(host-exceptions-a-generic-call-s-handler-of-several-libraries-main)

