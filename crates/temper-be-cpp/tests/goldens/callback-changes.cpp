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
static core::GlobalSlot<std::shared_ptr<std::vector<int32_t>>> g;
static core::GlobalSlot<std::shared_ptr<std::vector<core::Str>>> w;
static core::GlobalSlot<std::shared_ptr<std::vector<core::Str>>> v;
static core::GlobalSlot<std::shared_ptr<std::vector<int32_t>>> h;
static core::GlobalSlot<std::shared_ptr<std::vector<int32_t>>> j;
static core::GlobalSlot<std::shared_ptr<std::vector<int32_t>>> k;
static core::GlobalSlot<std::shared_ptr<std::vector<int32_t>>> r;
static core::GlobalSlot<std::shared_ptr<std::vector<int32_t>>> t;
static core::GlobalSlot<std::shared_ptr<std::vector<int32_t>>> u;
static core::GlobalSlot<std::shared_ptr<std::vector<int32_t>>> s;

}  // namespace temper_globals

static core::Str show(std::shared_ptr<std::vector<int32_t>> const & ls) {
  return core::List::join(ls, TEMPER_STR(","), [](int32_t n) -> core::Str { return std::to_string(n); });
}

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

void global_init_init() {
  core::init_once([] {
    temper_globals::f.construct();
    temper_globals::peeks.construct();
    temper_globals::g.construct();
    temper_globals::w.construct();
    temper_globals::v.construct();
    temper_globals::h.construct();
    temper_globals::j.construct();
    temper_globals::k.construct();
    temper_globals::r.construct();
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
    temper_globals::g.value = core::List::toListBuilder<int32_t>(core::List::make<int32_t>(1, 2));
    auto fn3 = [](int32_t sum, int32_t n) -> int32_t {
      if (core::List::length<int32_t>(temper_globals::g.value) < 4) {
        core::ListBuilder::add<int32_t>(temper_globals::g.value, 9);
      }
      return core::Int::add(core::Int::mul(sum, 10), n);
    };
    int32_t grown = core::List::reduceFrom(temper_globals::g.value, 0, fn3);
    core::Console::log(console, "reduceFrom growing " + std::to_string(grown));
    temper_globals::w.value = words();
    auto fn4 = [](core::Str s2) -> core::Str {
      if (core::List::length<core::Str>(temper_globals::w.value) > 1) {
        core::ListBuilder::removeLast<core::Str>(temper_globals::w.value);
      }
      return s2;
    };
    std::shared_ptr<std::vector<core::Str>> shrunk = core::List::map(temper_globals::w.value, fn4);
    core::Console::log(console, "map shrinking " + core::List::join(shrunk, TEMPER_STR(","), [](core::Str s2) -> core::Str { return s2; }));
    temper_globals::v.value = words();
    auto fn6 = [](core::Str acc, core::Str s2) -> core::Str {
      if (core::List::length<core::Str>(temper_globals::v.value) > 1) {
        core::ListBuilder::removeLast<core::Str>(temper_globals::v.value);
      }
      return acc + s2;
    };
    core::Str all = core::List::reduce(temper_globals::v.value, fn6);
    core::Console::log(console, "reduce shrinking " + all);
    temper_globals::h.value = core::List::toListBuilder<int32_t>(core::List::make<int32_t>(1, 2));
    auto fn7 = [](int32_t) -> bool {
      if (core::List::length<int32_t>(temper_globals::h.value) < 4) {
        core::ListBuilder::add<int32_t>(temper_globals::h.value, 9);
      }
      return true;
    };
    std::shared_ptr<std::vector<int32_t>> filtered = core::List::filter(temper_globals::h.value, fn7);
    core::Console::log(console, "filter growing " + callback_changes::show(filtered));
    temper_globals::j.value = core::List::toListBuilder<int32_t>(core::List::make<int32_t>(1, 2));
    auto fn8 = [](int32_t n) -> core::Str {
      if (core::List::length<int32_t>(temper_globals::j.value) < 4) {
        core::ListBuilder::add<int32_t>(temper_globals::j.value, 9);
      }
      return std::to_string(n);
    };
    core::Str joined = core::List::join(temper_globals::j.value, TEMPER_STR(","), fn8);
    core::Console::log(console, "join growing " + joined);
    temper_globals::k.value = core::List::toListBuilder<int32_t>(core::List::make<int32_t>(1, 2, 3));
    auto fn9 = [](int32_t n) -> int32_t {
      if (n == 1) {
        core::ListBuilder::set<int32_t>(temper_globals::k.value, 1, 7);
      }
      return n;
    };
    std::shared_ptr<std::vector<int32_t>> seen = core::List::map(temper_globals::k.value, fn9);
    core::Console::log(console, "map setting " + callback_changes::show(seen));
    temper_globals::r.value = core::List::toListBuilder<int32_t>(core::List::make<int32_t>(1, 2, 3, 4));
    auto fn10 = [](int32_t sum, int32_t n) -> int32_t {
      core::ListBuilder::removeLast<int32_t>(temper_globals::r.value);
      return core::Int::add(core::Int::mul(sum, 10), n);
    };
    int32_t fromIndex = core::List::reduceFromIndex(temper_globals::r.value, 0, 1, fn10);
    core::Console::log(console, "reduceFromIndex shrinking " + std::to_string(fromIndex));
    temper_globals::t.value = core::List::toListBuilder<int32_t>(core::List::make<int32_t>(3, 1, 2));
    auto fn11 = [](int32_t a, int32_t z) -> int32_t {
      core::ListBuilder::set<int32_t>(temper_globals::t.value, 0, 99);
      return core::Int::sub(a, z);
    };
    core::ListBuilder::sort(temper_globals::t.value, fn11);
    temper_globals::u.value = core::List::toListBuilder<int32_t>(core::List::make<int32_t>(3, 1, 2));
    auto fn12 = [](int32_t a, int32_t z) -> int32_t {
      int32_t last = core::ListBuilder::removeLast<int32_t>(temper_globals::u.value);
      core::ListBuilder::add<int32_t>(temper_globals::u.value, core::Int::add(last, 10));
      return core::Int::sub(a, z);
    };
    core::ListBuilder::sort(temper_globals::u.value, fn12);
    core::Str value4 = callback_changes::show(temper_globals::t.value);
    core::Console::log(console, "same length " + value4 + " " + callback_changes::show(temper_globals::u.value));
    temper_globals::s.value = core::List::toListBuilder<int32_t>(core::List::make<int32_t>(3, 1, 2));
    auto fn13 = [](int32_t a, int32_t z) -> int32_t {
      if (core::List::length<int32_t>(temper_globals::s.value) < 40) {
        core::ListBuilder::add<int32_t>(temper_globals::s.value, 0);
      }
      return core::Int::sub(a, z);
    };
    core::ListBuilder::sort(temper_globals::s.value, fn13);
    core::Console::log(console, "sorted " + std::to_string(core::List::length<int32_t>(temper_globals::s.value)));
  });
}

}  // namespace callback_changes
