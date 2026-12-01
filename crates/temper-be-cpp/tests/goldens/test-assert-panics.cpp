// init.hpp
#pragma once

#include <temper-core/any_value.hpp>
#include <memory>
#ifdef TEMPER_TESTS
#include <std/testing.hpp>
#endif

namespace test_assert_panics {

// Runs the module's top level, once. Exported functions, constructors,
// static functions, and accessors run it first, so calling it is
// optional.
void global_init_init();


#ifdef TEMPER_TESTS
struct Shape;
struct Square;
struct Circle;

struct Shape : public virtual temper::core::AnyValueBase {};

struct Square : public virtual Shape {
  static std::shared_ptr<Square> make();
};

struct Circle : public virtual Shape {
  static std::shared_ptr<Circle> make();
};

// Tests, which `test.cpp` runs.
void passesBefore(std::shared_ptr<temper_std::Test> const & test);
void passesWhenTheBlockPanics(std::shared_ptr<temper_std::Test> const & test);
void passesWhenDivisionByZeroOrACastPanics(std::shared_ptr<temper_std::Test> const & test);
void passesWhenBuiltinsBugsPanic(std::shared_ptr<temper_std::Test> const & test);
void failsWhenTheBlockReturns(std::shared_ptr<temper_std::Test> const & test);
void failsWithItsMessage(std::shared_ptr<temper_std::Test> const & test);
void goesOnAfterFailing(std::shared_ptr<temper_std::Test> const & test);
void nests(std::shared_ptr<temper_std::Test> const & test);
void keepsWhatTheBlockChanged(std::shared_ptr<temper_std::Test> const & test);
void failsOnAPanicAfterTheBlock(std::shared_ptr<temper_std::Test> const & test);
void endsOnAFailInTheBlock(std::shared_ptr<temper_std::Test> const & test);
void passesAfter(std::shared_ptr<temper_std::Test> const & test);
#endif

}  // namespace test_assert_panics

// init.cpp
#include <test-assert-panics/init.hpp>

#include <temper-core/temper_panic.hpp>
#include <temper-core/nullable_param.hpp>
#include <temper-core/pair.hpp>
#include <temper-core/str.hpp>
#include <temper-core/base_types.hpp>
#include <temper-core/list.hpp>
#include <temper-core/casting.hpp>
#include <temper-core/int.hpp>
#include <temper-core/int64.hpp>
#include <temper-core/string.hpp>
#include <temper-core/string_builder.hpp>
#include <temper-core/mapped.hpp>
#include <temper-core/map_builder.hpp>
#include <temper-core/map.hpp>
#include <cstdint>
#include <string>
#include <vector>

namespace test_assert_panics {

namespace core = temper::core;

#ifdef TEMPER_TESTS
static int32_t at(std::shared_ptr<std::vector<int32_t>> const & ls, int32_t i) {
  return core::List::get<int32_t>(ls, i);
}

std::shared_ptr<Square> Square::make() {
  std::shared_ptr<Square> self = std::make_shared<Square>();
  return self;
}

std::shared_ptr<Circle> Circle::make() {
  std::shared_ptr<Circle> self = std::make_shared<Circle>();
  return self;
}

static int32_t divide(int32_t a, int32_t b) {
  return core::Int::div_wrap(a, b);
}

static int64_t remainder(int64_t a, int64_t b) {
  return core::Int64::mod_wrap(a, b);
}

static std::shared_ptr<Square> squared(std::shared_ptr<Shape> const & s) {
  return core::checked_cast<Square>(s);
}

static int32_t codePoint(int32_t n) {
  return n;
}
#endif  // TEMPER_TESTS

void global_init_init() {}

}  // namespace test_assert_panics

#ifdef TEMPER_TESTS

namespace test_assert_panics {

void passesBefore(std::shared_ptr<temper_std::Test> const & test) {
  {
    int32_t actual = test_assert_panics::at(core::List::make<int32_t>(1, 2), 1);
    int32_t expected = 2;
    test->assert_(actual == expected, [=]() -> core::Str { return "expected at([1, 2], 1) == (" + std::to_string(expected) + ") not (" + std::to_string(actual) + ")"; });
  }
}

void passesWhenTheBlockPanics(std::shared_ptr<temper_std::Test> const & test) {
  test->assertPanics([]() -> void { test_assert_panics::at(core::List::make<int32_t>(1, 2), 5); });
  test->assertPanics([]() -> void { core::panic(); });
}

void passesWhenDivisionByZeroOrACastPanics(std::shared_ptr<temper_std::Test> const & test) {
  test->assertPanics([]() -> void { divide(1, 0); });
  test->assertPanics([]() -> void { remainder(int64_t{1}, int64_t{0}); });
  test->assertPanics([]() -> void { test_assert_panics::squared(core::to_base<Shape>(Circle::make())); });
  test_assert_panics::squared(core::to_base<Shape>(Square::make()));
  {
    int32_t actual = divide(-7, 2);
    int32_t expected = -3;
    test->assert_(actual == expected, [=]() -> core::Str { return "expected divide(-7, 2) == (" + std::to_string(expected) + ") not (" + std::to_string(actual) + ")"; });
  }
}

void passesWhenBuiltinsBugsPanic(std::shared_ptr<temper_std::Test> const & test) {
  test->assertPanics([]() -> void { core::String::fromCodepoint(codePoint(1114112)); });
  test->assertPanics([]() -> void { core::String::fromCodepoints(core::List::make<int32_t>(65, codePoint(55296))); });
  test->assertPanics([]() -> void { core::StringBuilder::appendCodepoint(core::StringBuilder::make(), codePoint(-1)); });
  std::shared_ptr<core::Mapped::Ordered<core::Str, int32_t>> m = core::Map::make<core::Str, int32_t>(core::List::make<std::shared_ptr<core::Pair<core::Str, int32_t>>>(core::PairFactory::make<core::Str, int32_t>(TEMPER_STR("a"), 1)));
  test->assertPanics([=]() -> void { core::Mapped::get<core::Str, int32_t>(m, TEMPER_STR("b")); });
  std::shared_ptr<core::Mapped::Ordered<core::Str, int32_t>> mb = core::Map::make<core::Str, int32_t>();
  test->assertPanics([=]() -> void { core::MapBuilder::remove<core::Str, int32_t>(mb, TEMPER_STR("b")); });
  core::NullableParam<core::Str> nothing = nullptr;
  test->assertPanics([=]() -> void { core::not_null(nothing); });
  {
    int32_t actual = core::Mapped::get<core::Str, int32_t>(m, TEMPER_STR("a"));
    int32_t expected = 1;
    test->assert_(actual == expected, [=]() -> core::Str { return "expected m[\"a\"] == (" + std::to_string(expected) + ") not (" + std::to_string(actual) + ")"; });
  }
  {
    int32_t actual = core::Mapped::getOr<core::Str, int32_t>(m, TEMPER_STR("b"), 7);
    int32_t expected = 7;
    test->assert_(actual == expected, [=]() -> core::Str { return "expected m.getOr(\"b\", 7) == (" + std::to_string(expected) + ") not (" + std::to_string(actual) + ")"; });
  }
  {
    core::Str actual = core::String::fromCodepoint(codePoint(65));
    core::Str expected = TEMPER_STR("A");
    test->assert_(actual == expected, [=]() -> core::Str { return "expected String.fromCodePoint(codePoint(0x41)) == (" + expected + ") not (" + actual + ")"; });
  }
}

void failsWhenTheBlockReturns(std::shared_ptr<temper_std::Test> const & test) {
  test->assertPanics([]() -> void { test_assert_panics::at(core::List::make<int32_t>(1, 2), 0); });
}

void failsWithItsMessage(std::shared_ptr<temper_std::Test> const & test) {
  test->assertPanics([]() -> void { test_assert_panics::at(core::List::make<int32_t>(1, 2), 1); }, TEMPER_STR("reading index 1 panics"));
}

void goesOnAfterFailing(std::shared_ptr<temper_std::Test> const & test) {
  test->assertPanics([]() -> void { test_assert_panics::at(core::List::make<int32_t>(1, 2), 0); });
  test->assert_(false, []() -> core::Str { return TEMPER_STR("went on"); });
}

void nests(std::shared_ptr<temper_std::Test> const & test) {
  auto fn = [=]() -> void {
    test->assertPanics([]() -> void { core::panic(); });
    test->assertPanics([]() -> void { test_assert_panics::at(core::List::make<int32_t>(1, 2), 0); }, TEMPER_STR("inner returns"));
    core::panic();
  };
  test->assertPanics(fn);
}

void keepsWhatTheBlockChanged(std::shared_ptr<temper_std::Test> const & test) {
  std::shared_ptr<int32_t> n = std::make_shared<int32_t>(0);
  auto fn = [=]() -> void {
    *n = core::Int::add((*n), 1);
    core::panic();
  };
  test->assertPanics(fn);
  test->assert_((*n) == 1, []() -> core::Str { return TEMPER_STR("lost the change"); });
}

void failsOnAPanicAfterTheBlock(std::shared_ptr<temper_std::Test> const & test) {
  test->assertPanics([]() -> void { core::panic(); });
  test_assert_panics::at(core::List::make<int32_t>(1, 2), 7);
}

void endsOnAFailInTheBlock(std::shared_ptr<temper_std::Test> const & test) {
  auto fn = [=]() -> void {
    test->fail(TEMPER_STR("failed inside"));
    core::panic();
  };
  test->assertPanics(fn);
  test->fail(TEMPER_STR("swallowed"));
  core::panic();
}

void passesAfter(std::shared_ptr<temper_std::Test> const & test) {
  {
    int32_t actual = test_assert_panics::at(core::List::make<int32_t>(1, 2), 0);
    int32_t expected = 1;
    test->assert_(actual == expected, [=]() -> core::Str { return "expected at([1, 2], 0) == (" + std::to_string(expected) + ") not (" + std::to_string(actual) + ")"; });
  }
}

}  // namespace test_assert_panics

#endif  // TEMPER_TESTS

// main.cpp
#include "test-assert-panics/init.hpp"
#include "temper-core/stack_trace.hpp"

int main() {
  temper::core::install_stack_traces();
  test_assert_panics::global_init_init();
}

// test.cpp
#include "test-assert-panics/init.hpp"
#include "temper-core/test_main.hpp"
#include <temper-core/str.hpp>
#include <temper-core/base_types.hpp>
#include <string>

int main() {
  temper::core::install_stack_traces();
  test_assert_panics::global_init_init();
  temper_std::global_init_testing();
  return temper::core::run_tests({
      {"passes before", [] {
        auto test = temper_std::Test::make();
        test_assert_panics::passesBefore(test);
        auto messages = test->messagesCombined();
        return temper::core::TestOutcome{
            test->get_passing(),
            temper::core::is_null(messages) ? std::string() : temper::core::Str(messages).str()};
      }},
      {"passes when the block panics", [] {
        auto test = temper_std::Test::make();
        test_assert_panics::passesWhenTheBlockPanics(test);
        auto messages = test->messagesCombined();
        return temper::core::TestOutcome{
            test->get_passing(),
            temper::core::is_null(messages) ? std::string() : temper::core::Str(messages).str()};
      }},
      {"passes when division by zero or a cast panics", [] {
        auto test = temper_std::Test::make();
        test_assert_panics::passesWhenDivisionByZeroOrACastPanics(test);
        auto messages = test->messagesCombined();
        return temper::core::TestOutcome{
            test->get_passing(),
            temper::core::is_null(messages) ? std::string() : temper::core::Str(messages).str()};
      }},
      {"passes when builtins' bugs panic", [] {
        auto test = temper_std::Test::make();
        test_assert_panics::passesWhenBuiltinsBugsPanic(test);
        auto messages = test->messagesCombined();
        return temper::core::TestOutcome{
            test->get_passing(),
            temper::core::is_null(messages) ? std::string() : temper::core::Str(messages).str()};
      }},
      {"fails when the block returns", [] {
        auto test = temper_std::Test::make();
        test_assert_panics::failsWhenTheBlockReturns(test);
        auto messages = test->messagesCombined();
        return temper::core::TestOutcome{
            test->get_passing(),
            temper::core::is_null(messages) ? std::string() : temper::core::Str(messages).str()};
      }},
      {"fails with its message", [] {
        auto test = temper_std::Test::make();
        test_assert_panics::failsWithItsMessage(test);
        auto messages = test->messagesCombined();
        return temper::core::TestOutcome{
            test->get_passing(),
            temper::core::is_null(messages) ? std::string() : temper::core::Str(messages).str()};
      }},
      {"goes on after failing", [] {
        auto test = temper_std::Test::make();
        test_assert_panics::goesOnAfterFailing(test);
        auto messages = test->messagesCombined();
        return temper::core::TestOutcome{
            test->get_passing(),
            temper::core::is_null(messages) ? std::string() : temper::core::Str(messages).str()};
      }},
      {"nests", [] {
        auto test = temper_std::Test::make();
        test_assert_panics::nests(test);
        auto messages = test->messagesCombined();
        return temper::core::TestOutcome{
            test->get_passing(),
            temper::core::is_null(messages) ? std::string() : temper::core::Str(messages).str()};
      }},
      {"keeps what the block changed", [] {
        auto test = temper_std::Test::make();
        test_assert_panics::keepsWhatTheBlockChanged(test);
        auto messages = test->messagesCombined();
        return temper::core::TestOutcome{
            test->get_passing(),
            temper::core::is_null(messages) ? std::string() : temper::core::Str(messages).str()};
      }},
      {"fails on a panic after the block", [] {
        auto test = temper_std::Test::make();
        test_assert_panics::failsOnAPanicAfterTheBlock(test);
        auto messages = test->messagesCombined();
        return temper::core::TestOutcome{
            test->get_passing(),
            temper::core::is_null(messages) ? std::string() : temper::core::Str(messages).str()};
      }},
      {"ends on a fail in the block", [] {
        auto test = temper_std::Test::make();
        test_assert_panics::endsOnAFailInTheBlock(test);
        auto messages = test->messagesCombined();
        return temper::core::TestOutcome{
            test->get_passing(),
            temper::core::is_null(messages) ? std::string() : temper::core::Str(messages).str()};
      }},
      {"passes after", [] {
        auto test = temper_std::Test::make();
        test_assert_panics::passesAfter(test);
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
project(test-assert-panics LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 14)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)
find_package(Threads REQUIRED)

add_library(test-assert-panics init.cpp)
target_include_directories(test-assert-panics PUBLIC ${CMAKE_CURRENT_SOURCE_DIR}/..)
target_link_libraries(test-assert-panics PUBLIC Threads::Threads)

# Stack traces for the programs, not the library (temper-core/stack_trace.hpp).
include(${CMAKE_CURRENT_SOURCE_DIR}/../temper-core/stack_trace.cmake)
add_executable(test-assert-panics-main main.cpp)
target_link_libraries(test-assert-panics-main PRIVATE test-assert-panics)
temper_stack_traces(test-assert-panics-main)

if(EXISTS ${CMAKE_CURRENT_SOURCE_DIR}/../std/CMakeLists.txt)
  if(NOT TARGET std)
    add_subdirectory(${CMAKE_CURRENT_SOURCE_DIR}/../std ${CMAKE_CURRENT_BINARY_DIR}/std)
  endif()
  add_executable(test-assert-panics-test test.cpp init.cpp)
  target_compile_definitions(test-assert-panics-test PRIVATE TEMPER_TESTS)
  target_include_directories(test-assert-panics-test PRIVATE ${CMAKE_CURRENT_SOURCE_DIR}/..)
  target_link_libraries(test-assert-panics-test PRIVATE Threads::Threads std)
  temper_stack_traces(test-assert-panics-test)
endif()

