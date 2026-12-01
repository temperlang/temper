// init.hpp
#pragma once

namespace callback_changes {

// Runs the module's top level, once. Exported functions, constructors,
// static functions, and accessors run it first, so calling it is
// optional.
void global_init_init();

}  // namespace callback_changes

// init.cpp
#include <callback-changes/init.hpp>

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

namespace callback_changes {

namespace core = temper::core;

namespace temper_globals {

static core::GlobalSlot<std::shared_ptr<std::vector<int32_t>>> f;
static core::GlobalSlot<int32_t> peeks;
static core::GlobalSlot<std::shared_ptr<std::vector<int32_t>>> t;
static core::GlobalSlot<std::shared_ptr<std::vector<int32_t>>> u;
static core::GlobalSlot<std::shared_ptr<std::vector<int32_t>>> s;

}  // namespace temper_globals

static core::Str show(std::shared_ptr<std::vector<int32_t>> const & ls) {
  return core::List::join(ls, TEMPER_STR(","), [](int32_t n) -> core::Str { return std::to_string(n); });
}

void global_init_init() {
  core::init_once([] {
    temper_globals::f.construct();
    temper_globals::peeks.construct();
    temper_globals::t.construct();
    temper_globals::u.construct();
    temper_globals::s.construct();
    std::shared_ptr<core::Console::Type> console = core::Console::get_console();
    std::shared_ptr<std::vector<int32_t>> b = core::List::toListBuilder<int32_t>(core::List::make<int32_t>(1, 2));
    core::ListBuilder::addAll<int32_t>(b, b);
    std::shared_ptr<std::vector<int32_t>> c = core::List::toListBuilder<int32_t>(core::List::make<int32_t>(1, 2));
    core::ListBuilder::addAll<int32_t>(c, c, 1);
    std::shared_ptr<std::vector<int32_t>> d = core::List::toListBuilder<int32_t>(core::List::make<int32_t>(1, 2, 3));
    std::shared_ptr<std::vector<int32_t>> removed = core::ListBuilder::splice<int32_t>(d, 1, 1, d);
    core::Str string = callback_changes::show(b);
    core::Str value = callback_changes::show(c);
    core::Str value2 = callback_changes::show(d);
    core::Console::log(console, "self " + string + " " + value + " " + value2 + " " + callback_changes::show(removed));
    std::shared_ptr<std::vector<int32_t>> e = core::List::toListBuilder<int32_t>(core::List::make<int32_t>(1, 2));
    std::shared_ptr<std::vector<int32_t>> kept = core::List::filter(e, [](int32_t n) -> bool { return n > 0; });
    core::ListBuilder::add<int32_t>(e, 3);
    core::Str value3 = callback_changes::show(kept);
    core::Console::log(console, "filter " + value3 + " " + callback_changes::show(e));
    temper_globals::f.value = core::List::toListBuilder<int32_t>(core::List::make<int32_t>(3, 1, 2));
    temper_globals::peeks.value = 0;
    auto fn2 = [](int32_t a, int32_t z) -> int32_t {
      temper_globals::peeks.value = core::Int::add(temper_globals::peeks.value, core::List::length<int32_t>(temper_globals::f.value));
      return core::Int::sub(a, z);
    };
    core::ListBuilder::sort(temper_globals::f.value, fn2);
    core::Console::log(console, "peeking " + callback_changes::show(temper_globals::f.value));
    temper_globals::t.value = core::List::toListBuilder<int32_t>(core::List::make<int32_t>(3, 1, 2));
    auto fn3 = [](int32_t a, int32_t z) -> int32_t {
      core::ListBuilder::set<int32_t>(temper_globals::t.value, 0, 99);
      return core::Int::sub(a, z);
    };
    core::ListBuilder::sort(temper_globals::t.value, fn3);
    temper_globals::u.value = core::List::toListBuilder<int32_t>(core::List::make<int32_t>(3, 1, 2));
    auto fn4 = [](int32_t a, int32_t z) -> int32_t {
      int32_t last = core::ListBuilder::removeLast<int32_t>(temper_globals::u.value);
      core::ListBuilder::add<int32_t>(temper_globals::u.value, core::Int::add(last, 10));
      return core::Int::sub(a, z);
    };
    core::ListBuilder::sort(temper_globals::u.value, fn4);
    core::Str value4 = callback_changes::show(temper_globals::t.value);
    core::Console::log(console, "same length " + value4 + " " + callback_changes::show(temper_globals::u.value));
    temper_globals::s.value = core::List::toListBuilder<int32_t>(core::List::make<int32_t>(3, 1, 2));
    auto fn5 = [](int32_t a, int32_t z) -> int32_t {
      if (core::List::length<int32_t>(temper_globals::s.value) < 40) {
        core::ListBuilder::add<int32_t>(temper_globals::s.value, 0);
      }
      return core::Int::sub(a, z);
    };
    core::ListBuilder::sort(temper_globals::s.value, fn5);
    core::Console::log(console, "sorted " + std::to_string(core::List::length<int32_t>(temper_globals::s.value)));
  });
}

}  // namespace callback_changes
