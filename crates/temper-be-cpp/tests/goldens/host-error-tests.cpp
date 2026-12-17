// init.hpp
#pragma once

#include <temper-core/str.hpp>
#include <temper-core/expected.hpp>
#include <temper-core/failure.hpp>
#include <cstdint>
#include <memory>
#ifdef TEMPER_TESTS
#include <std/testing.hpp>
#endif

namespace host_error_tests {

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
void hostFailsTest();


#ifdef TEMPER_TESTS
// Tests, which `test.cpp` runs.
void hostErrorsArePanics(std::shared_ptr<temper_std::Test> const & test);
void hostTestFailureIsNoPanic(std::shared_ptr<temper_std::Test> const & test);
void declaredTypeHandler(std::shared_ptr<temper_std::Test> const & test);
void parseErrorHandler(std::shared_ptr<temper_std::Test> const & test);
void severalLibrariesHandler(std::shared_ptr<temper_std::Test> const & test);
void genericCallHandler(std::shared_ptr<temper_std::Test> const & test);
void generatorStep(std::shared_ptr<temper_std::Test> const & test);
#endif

}  // namespace host_error_tests

// init.cpp
#include <host-error-tests/init.hpp>

#include <temper-core/base_types.hpp>
#include <temper-core/list.hpp>
#include <temper-core/module_init.hpp>
#include <temper-core/boolean.hpp>
#include <temper-core/int.hpp>
#include <temper-core/console.hpp>
#include <temper-core/string.hpp>
#include <temper-core/generator.hpp>
#include <functional>
#include <string>
#include <vector>
#include <temper-core/core.hpp>
#include "_connected.hpp"

namespace host_error_tests {

namespace core = temper::core;

#ifdef TEMPER_TESTS
namespace temper_globals {

static core::GlobalSlot<std::shared_ptr<core::Console::Type>> console;

}  // namespace temper_globals
#endif  // TEMPER_TESTS

std::shared_ptr<Oops> Oops::make() {
  std::shared_ptr<Oops> self = std::make_shared<Oops>();
  return self;
}

core::Str Oops::get_message() const {
  return TEMPER_STR("oops");
}

core::Expected<int32_t, std::shared_ptr<Oops>> hostFails(int32_t n) {
  return _connected::hostFails(n);
}

void hostFailsTest() {
  _connected::hostFailsTest();
}

#ifdef TEMPER_TESTS
static int32_t specific(std::function<core::Expected<int32_t, std::shared_ptr<Oops>>()> const & f) {
  auto result = f();
  if (result.has_value()) {
    return *result;
  } else {
    return -1;
  }
}

static core::Expected<int32_t, std::shared_ptr<core::ParseError>> parsed(core::Str const & text) {
  auto Result = core::String::toInt32(text);
  if (!Result.has_value()) {
    return core::unexpected(Result.error());
  }
  int32_t n = *Result;
  int32_t h;
  auto hostFailsResult = hostFails(1);
  if (hostFailsResult.has_value()) {
    h = *hostFailsResult;
  } else {
    core::panic_caused_by(hostFailsResult.error());
  }
  return core::Int::add(n, h);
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
    auto Result = core::String::toInt32(t);
    if (!Result.has_value()) {
      return core::unexpected(Result.error());
    }
    auto checkedResult = checked(*Result);
    if (!checkedResult.has_value()) {
      return core::unexpected(checkedResult.error());
    }
    return *checkedResult;
  };
  auto Result2 = core::List::tryMap(texts, fn);
  if (Result2.has_value()) {
    counts = *Result2;
  } else {
    counts = core::List::make<int32_t>();
  }
  return "[" + core::List::join(counts, TEMPER_STR(","), [](int32_t n) -> core::Str { return std::to_string(n); }) + "]";
}

static std::shared_ptr<core::Generator<int32_t>> generated(std::function<core::Expected<std::shared_ptr<core::Generator<int32_t>>, core::Never>()> const & make_) {
  return *make_();
}

static std::shared_ptr<core::Generator<int32_t>> steps(bool host) {
  auto fn = [=]() -> core::Expected<std::shared_ptr<core::Generator<int32_t>>, core::Never> {
    std::shared_ptr<int32_t> caseIndex = std::make_shared<int32_t>(0);
    std::shared_ptr<std::shared_ptr<Oops>> caught = std::make_shared<std::shared_ptr<Oops>>(nullptr);
    auto convertedCoroutine = [=](std::shared_ptr<core::Generator<int32_t>>) -> core::Expected<std::shared_ptr<core::GeneratorResult<int32_t>>, std::shared_ptr<core::BrokenGenerator>> {
      while (true) {
        int32_t caseIndexLocal = (*caseIndex);
        *caseIndex = -1;
        switch (caseIndexLocal) {
          case 0:
            *caseIndex = 4;
            return core::ValueResult<int32_t>::make(0);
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
          case 4: {
            auto result2 = [&]() -> core::Expected<void, std::shared_ptr<Oops>> {
              if (host) {
                auto hostFailsResult = hostFails(1);
                if (!hostFailsResult.has_value()) {
                  return core::unexpected(hostFailsResult.error());
                }
              }
              return {};
            }();
            if (!result2.has_value()) {
              *caseIndex = 2;
              continue;
            }
            *caseIndex = 3;
            break;
          }
          default:
            return core::doneResult();
        }
      }
    };
    return core::adapt_generator_fn<int32_t>(convertedCoroutine);
  };
  return host_error_tests::generated(fn);
}

static core::Str stepped(std::shared_ptr<core::Generator<int32_t>> const & g) {
  auto Result = core::next(g);
  bool failed = false;
  std::shared_ptr<core::BrokenGenerator> caught = nullptr;
  auto Result2 = core::next(g);
  if (!Result2.has_value()) {
    std::shared_ptr<core::BrokenGenerator> failure = Result2.error();
    caught = failure;
    failed = true;
  }
  if (failed) {
    {
      std::shared_ptr<core::BrokenGenerator> e = caught;
      core::Str string = e->get_message() + ", caused by an Oops: ";
      core::Str value = string;
      std::shared_ptr<core::Failure> it = e->get_cause();
      return value + core::Boolean::toString(it != nullptr && dynamic_cast<Oops const *>(it.get()) != nullptr);
    }
  }
  return TEMPER_STR("no error");
}
#endif  // TEMPER_TESTS

void global_init_init() {
  core::init_once([] {
#ifdef TEMPER_TESTS
    temper_globals::console.construct();
    temper_globals::console.value = core::Console::get_console();
#endif  // TEMPER_TESTS
  });
}

}  // namespace host_error_tests

#ifdef TEMPER_TESTS

namespace host_error_tests {

void hostErrorsArePanics(std::shared_ptr<temper_std::Test> const & test) {
  auto fn = [=]() -> void {
    int32_t r;
    auto hostFailsResult = hostFails(1);
    if (hostFailsResult.has_value()) {
      r = *hostFailsResult;
    } else {
      r = -1;
    }
    test->assert_(r != -1, []() -> core::Expected<core::Str, core::Never> { return TEMPER_STR("expected r != -1"); });
  };
  test->assertPanics(fn, TEMPER_STR("host error 1"));
  auto fn3 = [=]() -> void {
    int32_t r;
    auto hostFailsResult2 = hostFails(2);
    if (hostFailsResult2.has_value()) {
      r = *hostFailsResult2;
    } else {
      r = -1;
    }
    test->assert_(r != -1, []() -> core::Expected<core::Str, core::Never> { return TEMPER_STR("expected r != -1"); });
  };
  test->assertPanics(fn3, TEMPER_STR("host error 2"));
  auto fn4 = [=]() -> void {
    int32_t r;
    auto hostFailsResult3 = hostFails(3);
    if (hostFailsResult3.has_value()) {
      r = *hostFailsResult3;
    } else {
      r = -1;
    }
    test->assert_(r != -1, []() -> core::Expected<core::Str, core::Never> { return TEMPER_STR("expected r != -1"); });
  };
  test->assertPanics(fn4, TEMPER_STR("host error 3"));
}

void hostTestFailureIsNoPanic(std::shared_ptr<temper_std::Test> const & test) {
  test->assertPanics([]() -> void { hostFailsTest(); });
}

void declaredTypeHandler(std::shared_ptr<temper_std::Test> const & test) {
  int32_t h = host_error_tests::specific([]() -> core::Expected<int32_t, std::shared_ptr<Oops>> { return hostFails(1); });
  test->assert_(h != -1, []() -> core::Expected<core::Str, core::Never> { return TEMPER_STR("caught"); });
}

void parseErrorHandler(std::shared_ptr<temper_std::Test> const & test) {
  int32_t v;
  auto parsedResult = host_error_tests::parsed(TEMPER_STR("1"));
  if (parsedResult.has_value()) {
    v = *parsedResult;
  } else {
    v = -1;
  }
  test->assert_(v != -1, []() -> core::Expected<core::Str, core::Never> { return TEMPER_STR("caught"); });
}

void severalLibrariesHandler(std::shared_ptr<temper_std::Test> const & test) {
  int32_t j;
  auto result = [&]() -> core::Expected<int32_t, std::shared_ptr<core::Failure>> {
    auto Result = core::String::toInt32(TEMPER_STR("2"));
    if (!Result.has_value()) {
      return core::unexpected(Result.error());
    }
    int32_t int32 = *Result;
    auto hostFailsResult = hostFails(1);
    if (!hostFailsResult.has_value()) {
      return core::unexpected(hostFailsResult.error());
    }
    return core::Int::add(int32, *hostFailsResult);
  }();
  if (result.has_value()) {
    j = *result;
  } else {
    std::shared_ptr<core::Failure> e = result.error();
    core::Console::log(temper_globals::console.value, "caught " + e->get_message());
    j = -1;
  }
  test->assert_(j != -1, []() -> core::Expected<core::Str, core::Never> { return TEMPER_STR("caught"); });
}

void genericCallHandler(std::shared_ptr<temper_std::Test> const & test) {
  core::Str value = host_error_tests::counted(core::List::make<core::Str>(TEMPER_STR("0"), TEMPER_STR("1")));
  core::Str value2 = host_error_tests::counted(core::List::make<core::Str>(TEMPER_STR("0"), TEMPER_STR("x")));
  core::Str all = value + " " + value2 + " " + host_error_tests::counted(core::List::make<core::Str>(TEMPER_STR("0"), TEMPER_STR("9")));
  test->assert_(all == TEMPER_STR("[0,1] [] []"), [=]() -> core::Expected<core::Str, core::Never> { return all; });
  std::shared_ptr<std::vector<int32_t>> h;
  auto fn2 = [](core::Str t) -> core::Expected<int32_t, std::shared_ptr<core::Failure>> {
    auto Result = core::String::toInt32(t);
    if (!Result.has_value()) {
      return core::unexpected(Result.error());
    }
    int32_t int32 = *Result;
    auto hostFailsResult = hostFails(1);
    if (!hostFailsResult.has_value()) {
      return core::unexpected(hostFailsResult.error());
    }
    return core::Int::add(int32, *hostFailsResult);
  };
  auto Result2 = core::List::tryMap(core::List::make<core::Str>(TEMPER_STR("0")), fn2);
  if (Result2.has_value()) {
    h = *Result2;
  } else {
    h = core::List::make<int32_t>(-1);
  }
  test->assert_(core::List::get<int32_t>(h, 0) != -1, []() -> core::Expected<core::Str, core::Never> { return TEMPER_STR("caught"); });
}

void generatorStep(std::shared_ptr<temper_std::Test> const & test) {
  core::Str ours = host_error_tests::stepped(steps(false));
  core::Str want = TEMPER_STR("broken generator, caused by an Oops: true");
  test->assert_(ours == want, [=]() -> core::Expected<core::Str, core::Never> { return ours; });
  core::Str theirs = host_error_tests::stepped(steps(true));
  test->assert_(theirs == core::Str(), [=]() -> core::Expected<core::Str, core::Never> { return "caught: " + theirs; });
}

}  // namespace host_error_tests

#endif  // TEMPER_TESTS

// _connected.hpp: host code, as it is
// main.cpp
#include "host-error-tests/init.hpp"
#include "temper-core/stack_trace.hpp"

int main() {
  temper::core::install_stack_traces();
  host_error_tests::global_init_init();
}

// test.cpp
#include "host-error-tests/init.hpp"
#include "temper-core/test_main.hpp"
#include <temper-core/str.hpp>
#include <temper-core/base_types.hpp>
#include <string>

int main() {
  temper::core::install_stack_traces();
  host_error_tests::global_init_init();
  temper_std::global_init_testing();
  return temper::core::run_tests({
      {"host errors are panics", [] {
        auto test = temper_std::Test::make();
        host_error_tests::hostErrorsArePanics(test);
        auto messages = test->messagesCombined();
        return temper::core::TestOutcome{
            test->get_passing(),
            temper::core::is_null(messages) ? std::string() : temper::core::Str(messages).str()};
      }},
      {"host test failure is no panic", [] {
        auto test = temper_std::Test::make();
        host_error_tests::hostTestFailureIsNoPanic(test);
        auto messages = test->messagesCombined();
        return temper::core::TestOutcome{
            test->get_passing(),
            temper::core::is_null(messages) ? std::string() : temper::core::Str(messages).str()};
      }},
      {"declared type handler", [] {
        auto test = temper_std::Test::make();
        host_error_tests::declaredTypeHandler(test);
        auto messages = test->messagesCombined();
        return temper::core::TestOutcome{
            test->get_passing(),
            temper::core::is_null(messages) ? std::string() : temper::core::Str(messages).str()};
      }},
      {"parse error handler", [] {
        auto test = temper_std::Test::make();
        host_error_tests::parseErrorHandler(test);
        auto messages = test->messagesCombined();
        return temper::core::TestOutcome{
            test->get_passing(),
            temper::core::is_null(messages) ? std::string() : temper::core::Str(messages).str()};
      }},
      {"several libraries handler", [] {
        auto test = temper_std::Test::make();
        host_error_tests::severalLibrariesHandler(test);
        auto messages = test->messagesCombined();
        return temper::core::TestOutcome{
            test->get_passing(),
            temper::core::is_null(messages) ? std::string() : temper::core::Str(messages).str()};
      }},
      {"generic call handler", [] {
        auto test = temper_std::Test::make();
        host_error_tests::genericCallHandler(test);
        auto messages = test->messagesCombined();
        return temper::core::TestOutcome{
            test->get_passing(),
            temper::core::is_null(messages) ? std::string() : temper::core::Str(messages).str()};
      }},
      {"generator step", [] {
        auto test = temper_std::Test::make();
        host_error_tests::generatorStep(test);
        auto messages = test->messagesCombined();
        return temper::core::TestOutcome{
            test->get_passing(),
            temper::core::is_null(messages) ? std::string() : temper::core::Str(messages).str()};
      }},
  });
}

// CMakeLists.txt
# Generated by Temper.
cmake_minimum_required(VERSION 3.10)
project(host-error-tests LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 14)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)
find_package(Threads REQUIRED)

add_library(host-error-tests init.cpp)
target_include_directories(host-error-tests PUBLIC ${CMAKE_CURRENT_SOURCE_DIR}/..)
target_link_libraries(host-error-tests PUBLIC Threads::Threads)

# Stack traces for the programs, not the library (temper-core/stack_trace.hpp).
include(${CMAKE_CURRENT_SOURCE_DIR}/../temper-core/stack_trace.cmake)
add_executable(host-error-tests-main main.cpp)
target_link_libraries(host-error-tests-main PRIVATE host-error-tests)
temper_stack_traces(host-error-tests-main)

if(EXISTS ${CMAKE_CURRENT_SOURCE_DIR}/../std/CMakeLists.txt)
  if(NOT TARGET std)
    add_subdirectory(${CMAKE_CURRENT_SOURCE_DIR}/../std ${CMAKE_CURRENT_BINARY_DIR}/std)
  endif()
  add_executable(host-error-tests-test test.cpp init.cpp)
  target_compile_definitions(host-error-tests-test PRIVATE TEMPER_TESTS)
  target_include_directories(host-error-tests-test PRIVATE ${CMAKE_CURRENT_SOURCE_DIR}/..)
  target_link_libraries(host-error-tests-test PRIVATE Threads::Threads std)
  temper_stack_traces(host-error-tests-test)
endif()

