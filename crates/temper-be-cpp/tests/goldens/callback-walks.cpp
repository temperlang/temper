// init.hpp
#pragma once

#include <memory>
#ifdef TEMPER_TESTS
#include <std/testing.hpp>
#endif

namespace callback_walks {

// Runs the module's top level, once. Exported functions, constructors,
// static functions, and accessors run it first, so calling it is
// optional.
void global_init_init();


#ifdef TEMPER_TESTS
// Tests, which `test.cpp` runs.
void reduceFromGrowing(std::shared_ptr<temper_std::Test> const & test);
void mapShrinking(std::shared_ptr<temper_std::Test> const & test);
void reduceShrinking(std::shared_ptr<temper_std::Test> const & test);
void filterGrowing(std::shared_ptr<temper_std::Test> const & test);
void joinGrowing(std::shared_ptr<temper_std::Test> const & test);
void forEachRemoving(std::shared_ptr<temper_std::Test> const & test);
void forEachAdding(std::shared_ptr<temper_std::Test> const & test);
void toListWithRemoving(std::shared_ptr<temper_std::Test> const & test);
#endif

}  // namespace callback_walks

// init.cpp
#include <callback-walks/init.hpp>

#include <temper-core/str.hpp>
#include <temper-core/list.hpp>
#include <temper-core/int.hpp>
#include <temper-core/list_builder.hpp>
#include <temper-core/mapped.hpp>
#include <temper-core/map_builder.hpp>
#include <temper-core/map.hpp>
#include <cstdint>
#include <string>
#include <vector>

namespace callback_walks {

namespace core = temper::core;

#ifdef TEMPER_TESTS
static std::shared_ptr<std::vector<core::Str>> words() {
  std::shared_ptr<std::vector<core::Str>> w = core::ListBuilder::make<core::Str>();
  {
    int32_t i = 0;
    while (i < 3) {
      core::ListBuilder::add<core::Str>(w, "w" + std::to_string(i));
      i = core::Int::add(i, 1);
    }
  }
  return w;
}

static std::shared_ptr<core::Mapped::Ordered<core::Str, int32_t>> letters() {
  std::shared_ptr<core::Mapped::Ordered<core::Str, int32_t>> m = core::Map::make<core::Str, int32_t>();
  core::MapBuilder::set<core::Str, int32_t>(m, "a" + std::to_string(1), 1);
  core::MapBuilder::set<core::Str, int32_t>(m, "b" + std::to_string(2), 2);
  core::MapBuilder::set<core::Str, int32_t>(m, "c" + std::to_string(3), 3);
  return m;
}
#endif  // TEMPER_TESTS

void global_init_init() {}

}  // namespace callback_walks

#ifdef TEMPER_TESTS

namespace callback_walks {

void reduceFromGrowing(std::shared_ptr<temper_std::Test> const & test) {
  std::shared_ptr<std::vector<int32_t>> g = core::List::toListBuilder<int32_t>(core::List::make<int32_t>(1, 2));
  auto fn = [=](int32_t sum, int32_t n) -> int32_t {
    if (core::List::length<int32_t>(g) < 4) {
      core::ListBuilder::add<int32_t>(g, 9);
    }
    return core::Int::add(core::Int::mul(sum, 10), n);
  };
  int32_t v = core::List::reduceFrom(g, 0, fn);
  test->assert_(v == 12, [=]() -> core::Str { return "saw " + std::to_string(v); });
}

void mapShrinking(std::shared_ptr<temper_std::Test> const & test) {
  std::shared_ptr<std::vector<core::Str>> w = words();
  auto fn = [=](core::Str s) -> core::Str {
    if (core::List::length<core::Str>(w) > 1) {
      core::ListBuilder::removeLast<core::Str>(w);
    }
    return s;
  };
  int32_t v = core::List::length<core::Str>(core::List::map(w, fn));
  test->assert_(v == 3, [=]() -> core::Str { return "saw " + std::to_string(v); });
}

void reduceShrinking(std::shared_ptr<temper_std::Test> const & test) {
  std::shared_ptr<std::vector<core::Str>> w = words();
  auto fn = [=](core::Str all, core::Str) -> core::Str {
    if (core::List::length<core::Str>(w) > 1) {
      core::ListBuilder::removeLast<core::Str>(w);
    }
    return all;
  };
  core::Str all2 = core::List::reduce(w, fn);
  int32_t v = all2.empty() ? 0 : 1;
  test->assert_(v == 1, [=]() -> core::Str { return "saw " + std::to_string(v); });
}

void filterGrowing(std::shared_ptr<temper_std::Test> const & test) {
  std::shared_ptr<std::vector<int32_t>> g = core::List::toListBuilder<int32_t>(core::List::make<int32_t>(1, 2));
  auto fn = [=](int32_t) -> bool {
    if (core::List::length<int32_t>(g) < 4) {
      core::ListBuilder::add<int32_t>(g, 9);
    }
    return true;
  };
  int32_t v = core::List::length<int32_t>(core::List::filter(g, fn));
  test->assert_(v == 2, [=]() -> core::Str { return "saw " + std::to_string(v); });
}

void joinGrowing(std::shared_ptr<temper_std::Test> const & test) {
  std::shared_ptr<std::vector<int32_t>> g = core::List::toListBuilder<int32_t>(core::List::make<int32_t>(1, 2));
  auto fn = [=](int32_t n) -> core::Str {
    if (core::List::length<int32_t>(g) < 4) {
      core::ListBuilder::add<int32_t>(g, 9);
    }
    return std::to_string(n);
  };
  core::Str joined = core::List::join(g, TEMPER_STR(","), fn);
  int32_t v = joined.empty() ? 0 : 1;
  test->assert_(v == 1, [=]() -> core::Str { return "saw " + std::to_string(v); });
}

void forEachRemoving(std::shared_ptr<temper_std::Test> const & test) {
  std::shared_ptr<core::Mapped::Ordered<core::Str, int32_t>> m = letters();
  std::shared_ptr<int32_t> v = std::make_shared<int32_t>(0);
  auto fn = [=](core::Str, int32_t n) -> void {
    if (core::Mapped::has<core::Str, int32_t>(m, TEMPER_STR("c3"))) {
      core::MapBuilder::remove<core::Str, int32_t>(m, TEMPER_STR("c3"));
    }
    *v = core::Int::add((*v), n);
  };
  core::Mapped::forEach(m, fn);
  test->assert_((*v) == 6, [=]() -> core::Str { return "saw " + std::to_string((*v)); });
}

void forEachAdding(std::shared_ptr<temper_std::Test> const & test) {
  std::shared_ptr<core::Mapped::Ordered<core::Str, int32_t>> m = letters();
  std::shared_ptr<int32_t> v = std::make_shared<int32_t>(0);
  auto fn = [=](core::Str, int32_t) -> void {
    *v = core::Int::add((*v), 1);
    if (core::Mapped::length<core::Str, int32_t>(m) < 30) {
      core::MapBuilder::set<core::Str, int32_t>(m, "k" + std::to_string(core::Mapped::length<core::Str, int32_t>(m)), 1);
    }
  };
  core::Mapped::forEach(m, fn);
  test->assert_((*v) == 3, [=]() -> core::Str { return "saw " + std::to_string((*v)); });
}

void toListWithRemoving(std::shared_ptr<temper_std::Test> const & test) {
  std::shared_ptr<core::Mapped::Ordered<core::Str, int32_t>> m = letters();
  auto fn = [=](core::Str, int32_t n) -> int32_t {
    if (core::Mapped::has<core::Str, int32_t>(m, TEMPER_STR("c3"))) {
      core::MapBuilder::remove<core::Str, int32_t>(m, TEMPER_STR("c3"));
    }
    return n;
  };
  int32_t v = core::List::length<int32_t>(core::Mapped::toListWith(m, fn));
  test->assert_(v == 3, [=]() -> core::Str { return "saw " + std::to_string(v); });
}

}  // namespace callback_walks

#endif  // TEMPER_TESTS

// main.cpp
#include "callback-walks/init.hpp"
#include "temper-core/stack_trace.hpp"

int main() {
  temper::core::install_stack_traces();
  callback_walks::global_init_init();
}

// test.cpp
#include "callback-walks/init.hpp"
#include "temper-core/test_main.hpp"
#include <temper-core/str.hpp>
#include <temper-core/base_types.hpp>
#include <string>

int main() {
  temper::core::install_stack_traces();
  callback_walks::global_init_init();
  temper_std::global_init_testing();
  return temper::core::run_tests({
      {"reduce from growing", [] {
        auto test = temper_std::Test::make();
        callback_walks::reduceFromGrowing(test);
        auto messages = test->messagesCombined();
        return temper::core::TestOutcome{
            test->get_passing(),
            temper::core::is_null(messages) ? std::string() : temper::core::Str(messages).str()};
      }},
      {"map shrinking", [] {
        auto test = temper_std::Test::make();
        callback_walks::mapShrinking(test);
        auto messages = test->messagesCombined();
        return temper::core::TestOutcome{
            test->get_passing(),
            temper::core::is_null(messages) ? std::string() : temper::core::Str(messages).str()};
      }},
      {"reduce shrinking", [] {
        auto test = temper_std::Test::make();
        callback_walks::reduceShrinking(test);
        auto messages = test->messagesCombined();
        return temper::core::TestOutcome{
            test->get_passing(),
            temper::core::is_null(messages) ? std::string() : temper::core::Str(messages).str()};
      }},
      {"filter growing", [] {
        auto test = temper_std::Test::make();
        callback_walks::filterGrowing(test);
        auto messages = test->messagesCombined();
        return temper::core::TestOutcome{
            test->get_passing(),
            temper::core::is_null(messages) ? std::string() : temper::core::Str(messages).str()};
      }},
      {"join growing", [] {
        auto test = temper_std::Test::make();
        callback_walks::joinGrowing(test);
        auto messages = test->messagesCombined();
        return temper::core::TestOutcome{
            test->get_passing(),
            temper::core::is_null(messages) ? std::string() : temper::core::Str(messages).str()};
      }},
      {"for each removing", [] {
        auto test = temper_std::Test::make();
        callback_walks::forEachRemoving(test);
        auto messages = test->messagesCombined();
        return temper::core::TestOutcome{
            test->get_passing(),
            temper::core::is_null(messages) ? std::string() : temper::core::Str(messages).str()};
      }},
      {"for each adding", [] {
        auto test = temper_std::Test::make();
        callback_walks::forEachAdding(test);
        auto messages = test->messagesCombined();
        return temper::core::TestOutcome{
            test->get_passing(),
            temper::core::is_null(messages) ? std::string() : temper::core::Str(messages).str()};
      }},
      {"to list with removing", [] {
        auto test = temper_std::Test::make();
        callback_walks::toListWithRemoving(test);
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
project(callback-walks LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 14)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)
find_package(Threads REQUIRED)

add_library(callback-walks init.cpp)
target_include_directories(callback-walks PUBLIC ${CMAKE_CURRENT_SOURCE_DIR}/..)
target_link_libraries(callback-walks PUBLIC Threads::Threads)

# Stack traces for the programs, not the library (temper-core/stack_trace.hpp).
include(${CMAKE_CURRENT_SOURCE_DIR}/../temper-core/stack_trace.cmake)
add_executable(callback-walks-main main.cpp)
target_link_libraries(callback-walks-main PRIVATE callback-walks)
temper_stack_traces(callback-walks-main)

if(EXISTS ${CMAKE_CURRENT_SOURCE_DIR}/../std/CMakeLists.txt)
  if(NOT TARGET std)
    add_subdirectory(${CMAKE_CURRENT_SOURCE_DIR}/../std ${CMAKE_CURRENT_BINARY_DIR}/std)
  endif()
  add_executable(callback-walks-test test.cpp init.cpp)
  target_compile_definitions(callback-walks-test PRIVATE TEMPER_TESTS)
  target_include_directories(callback-walks-test PRIVATE ${CMAKE_CURRENT_SOURCE_DIR}/..)
  target_link_libraries(callback-walks-test PRIVATE Threads::Threads std)
  temper_stack_traces(callback-walks-test)
endif()

