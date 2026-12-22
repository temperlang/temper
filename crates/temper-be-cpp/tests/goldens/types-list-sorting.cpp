// init.hpp
#pragma once

#include <temper-core/str.hpp>
#include <cstdint>
#include <memory>

namespace sorting {

// Runs the module's top level, once. Exported functions, constructors,
// static functions, and accessors run it first, so calling it is
// optional.
void global_init_init();

struct Entry;
struct Item;
struct Random;

struct Entry : public std::enable_shared_from_this<Entry> {
  int32_t id;
  int32_t group;
  static std::shared_ptr<Entry> make(int32_t id, int32_t group);
  temper::core::Str toString() const;
  int32_t get_id() const;
  int32_t get_group() const;
};

struct Item : public std::enable_shared_from_this<Item> {
  int32_t key;
  int32_t index;
  static std::shared_ptr<Item> make(int32_t key, int32_t index);
  int32_t get_key() const;
  int32_t get_index() const;
};

struct Random : public std::enable_shared_from_this<Random> {
  int64_t seed;
  static std::shared_ptr<Random> make(int64_t seed);
  int32_t next(int32_t limit);
  int64_t get_state() const;
};

}  // namespace sorting

// init.cpp
#include <sorting/init.hpp>

#include <temper-core/temper_bubble.hpp>
#include <temper-core/base_types.hpp>
#include <temper-core/list.hpp>
#include <temper-core/module_init.hpp>
#include <temper-core/int.hpp>
#include <temper-core/int64.hpp>
#include <temper-core/float64.hpp>
#include <temper-core/console.hpp>
#include <temper-core/list_builder.hpp>
#include <algorithm>
#include <functional>
#include <string>
#include <vector>

namespace sorting {

namespace core = temper::core;

namespace temper_globals {

static core::GlobalSlot<std::shared_ptr<core::Console::Type>> console;
static core::GlobalSlot<std::shared_ptr<std::vector<core::Str>>> shapeNames;
static core::GlobalSlot<std::shared_ptr<Random>> random;

}  // namespace temper_globals

std::shared_ptr<Entry> Entry::make(int32_t id, int32_t group) {
  std::shared_ptr<Entry> self = std::make_shared<Entry>();
  self->id = id;
  self->group = group;
  return self;
}

core::Str Entry::toString() const {
  return "{ id: " + std::to_string(this->id) + ", group: " + std::to_string(this->group) + " }";
}

int32_t Entry::get_id() const {
  return this->id;
}

int32_t Entry::get_group() const {
  return this->group;
}

static void mungeInts(std::shared_ptr<std::vector<int32_t>> const & ints) {
  std::shared_ptr<std::vector<int32_t>> builder = core::List::toListBuilder<int32_t>(ints);
  core::ListBuilder::sort(builder, [](int32_t a, int32_t b) -> int32_t { return core::Int::sub(a, b); });
  core::Console::log(temper_globals::console.value, core::List::join(core::List::sorted(ints, [](int32_t a2, int32_t b2) -> int32_t { return core::Int::sub(a2, b2); }), TEMPER_STR(", "), [](int32_t a3) -> core::Str { return std::to_string(a3); }));
  core::Console::log(temper_globals::console.value, core::List::join(builder, TEMPER_STR(", "), [](int32_t a4) -> core::Str { return std::to_string(a4); }));
}

static void mungeFloats(std::shared_ptr<std::vector<double>> const & floats) {
  std::shared_ptr<std::vector<double>> builder = core::List::toListBuilder<double>(floats);
  std::function<int32_t(double, double)> compareFloats = [](double a, double b) -> int32_t { return core::Float64::toInt32Unsafe(core::Float64::sign(a - b)); };
  core::ListBuilder::sort(builder, compareFloats);
  core::Console::log(temper_globals::console.value, core::List::join(core::List::sorted(floats, compareFloats), TEMPER_STR(", "), [](double a2) -> core::Str { return core::Float64::toString(a2); }));
  core::Console::log(temper_globals::console.value, core::List::join(builder, TEMPER_STR(", "), [](double a3) -> core::Str { return core::Float64::toString(a3); }));
}

std::shared_ptr<Item> Item::make(int32_t key, int32_t index) {
  std::shared_ptr<Item> self = std::make_shared<Item>();
  self->key = key;
  self->index = index;
  return self;
}

int32_t Item::get_key() const {
  return this->key;
}

int32_t Item::get_index() const {
  return this->index;
}

std::shared_ptr<Random> Random::make(int64_t seed) {
  std::shared_ptr<Random> self = std::make_shared<Random>();
  self->seed = seed;
  return self;
}

int32_t Random::next(int32_t limit) {
  this->seed = core::Int64::mul(this->seed, int64_t{16807}) % int64_t{2147483647};
  int64_t value;
  try {
    int64_t int64 = this->seed;
    value = core::Int64::mod_wrap(int64, core::Int::toInt64(limit));
  } catch (core::TemperBubble const &) {
    core::panic();
  }
  return core::Int64::toInt32Unsafe(value);
}

int64_t Random::get_state() const {
  return this->seed;
}

static int32_t shapeKey(core::Str const & name, int32_t n, int32_t i, std::shared_ptr<Random> const & random) {
  int32_t key = name == TEMPER_STR("descending_big") ? (i == core::Int::sub(n, 1) ? n : core::Int::sub(core::Int::sub(n, 1), i)) : name == TEMPER_STR("descending_rest") ? (i < core::Int::mul(2, n) / 3 ? core::Int::sub(core::Int::sub(n, 1), i) : random->next(core::Int::add(n, 1))) : name == TEMPER_STR("dups") ? random->next(4) : name == TEMPER_STR("equal") ? 7 : name == TEMPER_STR("nearly") ? (n > 1 && i == core::Int::sub(n, 1) ? 0 : core::Int::add(i, 1)) : name == TEMPER_STR("random") ? random->next(core::Int::add(n, 1)) : name == TEMPER_STR("reversed") ? core::Int::sub(core::Int::sub(n, 1), i) : name == TEMPER_STR("reversed_dups") ? core::Int::sub(core::Int::sub(n, 1), i) / 3 : name == TEMPER_STR("sawtooth") ? core::Int::add(i, 1) % 5 : name == TEMPER_STR("sorted") ? core::Int::add(i, 1) : name == TEMPER_STR("sorted_tail") ? (i >= core::Int::sub(n, 3) ? random->next(core::Int::add(n, 1)) : core::Int::add(i, 1)) : name == TEMPER_STR("swapped") ? (i == core::Int::sub(n / 2, 1) ? core::Int::add(i, 2) : i == n / 2 && i > 0 ? i : core::Int::add(i, 1)) : core::panic<int32_t>();
  return key;
}

static std::shared_ptr<std::vector<std::shared_ptr<Item>>> shapeItems(core::Str const & name, int32_t n, std::shared_ptr<Random> const & random) {
  std::shared_ptr<std::vector<std::shared_ptr<Item>>> items = core::ListBuilder::make<std::shared_ptr<Item>>();
  {
    int32_t i = 0;
    while (i < n) {
      core::ListBuilder::add<std::shared_ptr<Item>>(items, Item::make(sorting::shapeKey(name, n, i, random), i));
      i = core::Int::add(i, 1);
    }
  }
  return core::List::toList<std::shared_ptr<Item>>(items);
}

static std::shared_ptr<std::vector<std::shared_ptr<Item>>> reference(std::shared_ptr<std::vector<std::shared_ptr<Item>>> const & items) {
  int32_t most = 0;
  {
    int32_t length = core::List::length<std::shared_ptr<Item>>(items);
    int32_t i = 0;
    while (i < length) {
      std::shared_ptr<Item> item = core::List::get<std::shared_ptr<Item>>(items, i);
      i = core::Int::add(i, 1);
      most = std::max(most, item->key);
    }
  }
  std::shared_ptr<std::vector<int32_t>> starts = core::ListBuilder::make<int32_t>();
  {
    int32_t k = 0;
    while (k <= core::Int::add(most, 1)) {
      core::ListBuilder::add<int32_t>(starts, 0);
      k = core::Int::add(k, 1);
    }
  }
  {
    int32_t length = core::List::length<std::shared_ptr<Item>>(items);
    int32_t i = 0;
    while (i < length) {
      std::shared_ptr<Item> item = core::List::get<std::shared_ptr<Item>>(items, i);
      i = core::Int::add(i, 1);
      core::ListBuilder::set<int32_t>(starts, core::Int::add(item->key, 1), core::Int::add(core::List::get<int32_t>(starts, core::Int::add(item->key, 1)), 1));
    }
  }
  {
    int32_t k = 1;
    while (k <= core::Int::add(most, 1)) {
      core::ListBuilder::set<int32_t>(starts, k, core::Int::add(core::List::get<int32_t>(starts, k), core::List::get<int32_t>(starts, core::Int::sub(k, 1))));
      k = core::Int::add(k, 1);
    }
  }
  std::shared_ptr<std::vector<std::shared_ptr<Item>>> out = core::List::toListBuilder<std::shared_ptr<Item>>(items);
  {
    int32_t length = core::List::length<std::shared_ptr<Item>>(items);
    int32_t i = 0;
    while (i < length) {
      std::shared_ptr<Item> item = core::List::get<std::shared_ptr<Item>>(items, i);
      i = core::Int::add(i, 1);
      core::ListBuilder::set<std::shared_ptr<Item>>(out, core::List::get<int32_t>(starts, item->key), item);
      core::ListBuilder::set<int32_t>(starts, item->key, core::Int::add(core::List::get<int32_t>(starts, item->key), 1));
    }
  }
  return core::List::toList<std::shared_ptr<Item>>(out);
}

static bool sameOrder(std::shared_ptr<std::vector<std::shared_ptr<Item>>> const & got, std::shared_ptr<std::vector<std::shared_ptr<Item>>> const & want) {
  if (core::List::length<std::shared_ptr<Item>>(got) != core::List::length<std::shared_ptr<Item>>(want)) {
    return false;
  }
  {
    int32_t i = 0;
    while (i < core::List::length<std::shared_ptr<Item>>(want)) {
      if (core::List::get<std::shared_ptr<Item>>(got, i)->index != core::List::get<std::shared_ptr<Item>>(want, i)->index) {
        return false;
      }
      i = core::Int::add(i, 1);
    }
  }
  return true;
}

static bool checkSorts(core::Str const & what, std::shared_ptr<std::vector<std::shared_ptr<Item>>> const & items, std::function<int32_t(std::shared_ptr<Item>, std::shared_ptr<Item>)> const & compare) {
  std::shared_ptr<std::vector<std::shared_ptr<Item>>> want = sorting::reference(items);
  std::shared_ptr<std::vector<std::shared_ptr<Item>>> builder = core::List::toListBuilder<std::shared_ptr<Item>>(items);
  bool ok = true;
  if (!sorting::sameOrder(core::List::sorted(items, compare), want)) {
    core::Console::log(temper_globals::console.value, what + ": List sorted differs");
    ok = false;
  }
  if (!sorting::sameOrder(core::List::sorted(builder, compare), want)) {
    core::Console::log(temper_globals::console.value, what + ": ListBuilder sorted differs");
    ok = false;
  }
  if (!sorting::sameOrder(builder, items)) {
    core::Console::log(temper_globals::console.value, what + ": sorted changed its input");
    ok = false;
  }
  core::ListBuilder::sort(builder, compare);
  if (!sorting::sameOrder(builder, want)) {
    core::Console::log(temper_globals::console.value, what + ": ListBuilder sort differs");
    ok = false;
  }
  return ok;
}

static void bySign(core::Str const & label, std::function<int32_t(std::shared_ptr<Item>, std::shared_ptr<Item>)> const & compare) {
  bool ok = true;
  {
    int32_t length = core::List::length<core::Str>(temper_globals::shapeNames.value);
    int32_t i = 0;
    while (i < length) {
      core::Str name = core::List::get<core::Str>(temper_globals::shapeNames.value, i);
      i = core::Int::add(i, 1);
      {
        std::shared_ptr<std::vector<int32_t>> list = core::List::make<int32_t>(2, 13, 100, 1000);
        int32_t length2 = core::List::length<int32_t>(list);
        int32_t i2 = 0;
        while (i2 < length2) {
          int32_t n = core::List::get<int32_t>(list, i2);
          i2 = core::Int::add(i2, 1);
          if (!sorting::checkSorts(name + " " + std::to_string(n) + " by " + label, sorting::shapeItems(name, n, temper_globals::random.value), compare)) {
            ok = false;
          }
        }
      }
    }
  }
  if (ok) {
    core::Console::log(temper_globals::console.value, "by " + label + " ok");
  }
}

static int32_t millionsApart(std::shared_ptr<Item> const & a, std::shared_ptr<Item> const & b) {
  return core::Int::mul(core::Int::sub(a->key, b->key), 1000000);
}

void global_init_init() {
  core::init_once([] {
    temper_globals::console.construct();
    temper_globals::shapeNames.construct();
    temper_globals::random.construct();
    temper_globals::console.value = core::Console::get_console();
    std::shared_ptr<std::vector<std::shared_ptr<Entry>>> entries = core::List::toListBuilder<std::shared_ptr<Entry>>(core::List::make<std::shared_ptr<Entry>>(Entry::make(0, 0), Entry::make(1, 1), Entry::make(2, 2), Entry::make(3, 0), Entry::make(4, 1), Entry::make(5, 2), Entry::make(6, 0), Entry::make(7, 1), Entry::make(8, 2)));
    std::shared_ptr<std::vector<std::shared_ptr<Entry>>> sortedEntries = core::List::sorted(entries, [](std::shared_ptr<Entry> a, std::shared_ptr<Entry> b) -> int32_t { return core::Int::sub(a->group, b->group); });
    core::Console::log(temper_globals::console.value, core::List::join(sortedEntries, TEMPER_STR("\n"), [](std::shared_ptr<Entry> a) -> core::Str { return a->toString(); }));
    core::Console::log(temper_globals::console.value, core::List::get<std::shared_ptr<Entry>>(entries, 1)->toString());
    core::ListBuilder::sort(entries, [](std::shared_ptr<Entry> a, std::shared_ptr<Entry> b) -> int32_t { return core::Int::sub(a->group, b->group); });
    core::Console::log(temper_globals::console.value, core::List::join(entries, TEMPER_STR("\n"), [](std::shared_ptr<Entry> a) -> core::Str { return a->toString(); }));
    sorting::mungeInts(core::List::make<int32_t>(2, 1));
    sorting::mungeFloats(core::List::make<double>(3.4, 1.2));
    std::shared_ptr<Random> first = Random::make(int64_t{1172});
    std::shared_ptr<std::vector<int32_t>> firstValues = core::ListBuilder::make<int32_t>();
    {
      int32_t i = 0;
      while (i < 5) {
        core::ListBuilder::add<int32_t>(firstValues, first->next(1000));
        i = core::Int::add(i, 1);
      }
    }
    core::Console::log(temper_globals::console.value, "prng " + core::List::join(firstValues, TEMPER_STR(", "), [](int32_t a) -> core::Str { return std::to_string(a); }));
    temper_globals::shapeNames.value = core::List::make<core::Str>(TEMPER_STR("descending_big"), TEMPER_STR("descending_rest"), TEMPER_STR("dups"), TEMPER_STR("equal"), TEMPER_STR("nearly"), TEMPER_STR("random"), TEMPER_STR("reversed"), TEMPER_STR("reversed_dups"), TEMPER_STR("sawtooth"), TEMPER_STR("sorted"), TEMPER_STR("sorted_tail"), TEMPER_STR("swapped"));
    std::shared_ptr<std::vector<int32_t>> sizes = core::ListBuilder::make<int32_t>();
    {
      int32_t n = 0;
      while (n <= 40) {
        core::ListBuilder::add<int32_t>(sizes, n);
        n = core::Int::add(n, 1);
      }
    }
    core::ListBuilder::addAll<int32_t>(sizes, core::List::make<int32_t>(63, 64, 65, 100, 257, 1000, 3001));
    temper_globals::random.value = Random::make(int64_t{1172});
    {
      int32_t length = core::List::length<core::Str>(temper_globals::shapeNames.value);
      int32_t i2 = 0;
      while (i2 < length) {
        core::Str name = core::List::get<core::Str>(temper_globals::shapeNames.value, i2);
        i2 = core::Int::add(i2, 1);
        int32_t passed = 0;
        {
          std::shared_ptr<std::vector<int32_t>> list = core::List::toList<int32_t>(sizes);
          int32_t length2 = core::List::length<int32_t>(list);
          int32_t i3 = 0;
          while (i3 < length2) {
            int32_t n2 = core::List::get<int32_t>(list, i3);
            i3 = core::Int::add(i3, 1);
            bool ok = sorting::checkSorts(name + " " + std::to_string(n2), sorting::shapeItems(name, n2, temper_globals::random.value), [](std::shared_ptr<Item> a, std::shared_ptr<Item> b) -> int32_t { return core::Int::sub(a->key, b->key); });
            if (ok) {
              passed = core::Int::add(passed, 1);
            }
          }
        }
        core::Console::log(temper_globals::console.value, name + ": " + std::to_string(passed) + " sizes ok");
      }
    }
    sorting::bySign(TEMPER_STR("Int difference * 1"), [](std::shared_ptr<Item> a, std::shared_ptr<Item> b) -> int32_t { return core::Int::sub(a->key, b->key); });
    sorting::bySign(TEMPER_STR("Int difference * 1000000"), millionsApart);
    auto fn8 = [](std::shared_ptr<Item> a, std::shared_ptr<Item> b) -> int32_t {
      double float64 = core::Int::toFloat64(a->key);
      return core::Float64::toInt32Unsafe(core::Float64::sign((float64 - core::Int::toFloat64(b->key)) * 0.25));
    };
    sorting::bySign(TEMPER_STR("Float64 difference * 0.25"), fn8);
    core::Console::log(temper_globals::console.value, "prng ends at " + std::to_string(temper_globals::random.value->get_state()));
  });
}

}  // namespace sorting
