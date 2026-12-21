// init.hpp
#pragma once

#include <temper-core/any_value.hpp>
#include <temper-core/str.hpp>
#include <functional>
#include <memory>
#include <std/regex.hpp>

namespace callback_changes {

// Runs the module's top level, once. Exported functions, constructors,
// static functions, and accessors run it first, so calling it is
// optional.
void global_init_init();

struct Wrapped;
struct Keeps;
struct Keeper;
struct Kept;
struct Outer;
struct Holder;

using Hook = std::function<void()>;

struct Wrapped : public std::enable_shared_from_this<Wrapped> {
  temper::core::Str s;
  static std::shared_ptr<Wrapped> make(temper::core::Str const & s);
  temper::core::Str read(Hook const & cb) const;
  temper::core::Str get_s() const;
};

struct Keeps : public virtual temper::core::AnyValueBase {
  virtual temper::core::Str keep(temper::core::Str const & s, Hook const & cb) const = 0;
};

struct Keeper : public virtual Keeps {
  static std::shared_ptr<Keeper> make();
  temper::core::Str keep(temper::core::Str const & s, Hook const & cb) const override;
  static temper::core::Str kept(temper::core::Str const & s, Hook const & cb);
};

struct Kept : public std::enable_shared_from_this<Kept> {
  temper::core::Str s;
  static std::shared_ptr<Kept> make(temper::core::Str const & s, Hook const & cb);
  temper::core::Str get_s() const;
};

struct Outer : public std::enable_shared_from_this<Outer> {
  std::shared_ptr<Wrapped> inner;
  static std::shared_ptr<Outer> make(std::shared_ptr<Wrapped> const & inner);
  std::shared_ptr<Wrapped> get_inner() const;
};

struct Holder : public std::enable_shared_from_this<Holder> {
  Hook onPress;
  static std::shared_ptr<Holder> make(Hook const & onPress);
  void press() const;
  Hook get_onPress();
};

}  // namespace callback_changes

// init.cpp
#include <callback-changes/init.hpp>

#include <temper-core/pair.hpp>
#include <temper-core/list.hpp>
#include <temper-core/module_init.hpp>
#include <temper-core/casting.hpp>
#include <temper-core/boolean.hpp>
#include <temper-core/int.hpp>
#include <temper-core/console.hpp>
#include <temper-core/list_builder.hpp>
#include <temper-core/mapped.hpp>
#include <temper-core/map.hpp>
#include <temper-core/generator.hpp>
#include <cstdint>
#include <mutex>
#include <string>
#include <utility>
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
static core::GlobalSlot<std::shared_ptr<std::vector<core::Str>>> x;
static core::GlobalSlot<std::shared_ptr<std::vector<core::Str>>> y;
static core::GlobalSlot<std::shared_ptr<std::vector<core::Str>>> z;
static core::GlobalSlot<std::shared_ptr<std::vector<core::Str>>> jw;
static core::GlobalSlot<std::shared_ptr<std::vector<int32_t>>> nest;
static core::GlobalSlot<std::shared_ptr<core::SafeGenerator<core::Str>>> current;
static core::GlobalSlot<core::Str> spoken;
static core::GlobalSlot<std::shared_ptr<std::vector<core::Str>>> spokenList;
static core::GlobalSlot<std::shared_ptr<Wrapped>> wrapped;
static core::GlobalSlot<std::shared_ptr<Wrapped>> held;
static core::GlobalSlot<std::shared_ptr<Outer>> holding;
static core::GlobalSlot<Hook> hook;
static core::GlobalSlot<core::Str> hooked;
static core::GlobalSlot<std::shared_ptr<Holder>> holder;
static core::GlobalSlot<core::Str> pressed;
static core::GlobalSlot<std::shared_ptr<Wrapped>> wrappedToo;
static core::GlobalSlot<std::shared_ptr<core::Mapped::Ordered<core::Str, core::Str>>> mapped;
static core::GlobalSlot<core::Str> told;
static core::GlobalSlot<core::Str> toldStatic;
static core::GlobalSlot<std::shared_ptr<Outer>> chained;
static core::GlobalSlot<int32_t> count;
static core::GlobalSlot<core::Str> listed;
static core::GlobalSlot<core::Str> replaced;
static core::GlobalSlot<std::shared_ptr<std::vector<int32_t>>> t;
static core::GlobalSlot<std::shared_ptr<std::vector<int32_t>>> u;
static core::GlobalSlot<std::shared_ptr<std::vector<int32_t>>> s;

}  // namespace temper_globals

static std::mutex moduleMutex;

// Writes a variable that functions write, under the module's lock.
template <class T, class V>
static void store(T &variable, V &&value) {
  std::lock_guard<std::mutex> lock(moduleMutex);
  variable = std::forward<V>(value);
}

static core::Str show(std::shared_ptr<std::vector<int32_t>> const & ls) {
  return core::List::join(ls, TEMPER_STR(","), [](int32_t n) -> core::Str { return std::to_string(n); });
}

static std::shared_ptr<std::vector<core::Str>> words(int32_t n) {
  std::shared_ptr<std::vector<core::Str>> w = core::ListBuilder::make<core::Str>();
  {
    int32_t i = 0;
    while (i < n) {
      core::ListBuilder::add<core::Str>(w, "w" + std::to_string(i));
      i = core::Int::add(i, 1);
    }
  }
  return w;
}

static core::Str showWords(std::shared_ptr<std::vector<core::Str>> const & ls) {
  return core::List::join(ls, TEMPER_STR(","), [](core::Str s) -> core::Str { return s; });
}

template <class L>
static int32_t total(L ls) {
  return core::List::reduceFrom(ls, 0, [](int32_t sum, int32_t n) -> int32_t { return core::Int::add(sum, n); });
}

template <class M>
static int32_t totalValues(M m) {
  return core::List::reduceFrom(core::Mapped::toList<core::Str, int32_t>(m), 0, [](int32_t sum, std::shared_ptr<core::Pair<core::Str, int32_t>> e) -> int32_t { return core::Int::add(sum, e->value); });
}

template <class T>
static std::shared_ptr<core::SafeGenerator<T>> generated(std::function<std::shared_ptr<core::SafeGenerator<T>>()> const & make_) {
  return make_();
}

static std::shared_ptr<core::SafeGenerator<core::Str>> fresh() {
  auto fn = []() -> std::shared_ptr<core::SafeGenerator<core::Str>> {
    std::shared_ptr<int32_t> caseIndex = std::make_shared<int32_t>(0);
    std::shared_ptr<int32_t> i = std::make_shared<int32_t>(0);
    auto convertedCoroutine = [=](std::shared_ptr<core::SafeGenerator<core::Str>>) -> std::shared_ptr<core::GeneratorResult<core::Str>> {
      while (true) {
        int32_t caseIndexLocal = (*caseIndex);
        *caseIndex = -1;
        switch (caseIndexLocal) {
          case 0:
            *i = 0;
            *caseIndex = 1;
            break;
          case 1:
            if ((*i) < 1) {
              *caseIndex = 2;
            } else {
              *caseIndex = -1;
            }
            break;
          case 2:
            *caseIndex = 3;
            return core::ValueResult<core::Str>::make(callback_changes::showWords(words(1)));
          case 3:
            *i = core::Int::add((*i), 1);
            *caseIndex = 1;
            break;
          default:
            return core::doneResult();
        }
      }
    };
    return core::safe_adapt_generator_fn<core::Str>(convertedCoroutine);
  };
  return callback_changes::generated<core::Str>(fn);
}

static core::Str stepped(std::shared_ptr<core::SafeGenerator<core::Str>> const & g) {
  std::shared_ptr<std::vector<core::Str>> got = core::ListBuilder::make<core::Str>();
  std::shared_ptr<core::GeneratorResult<core::Str>> r = core::next(g);
  if (!r->is_done()) {
    core::ListBuilder::add<core::Str>(got, r->value());
  }
  if (core::List::isEmpty<core::Str>(got)) {
    return TEMPER_STR("done");
  } else {
    return core::List::get<core::Str>(got, 0);
  }
}

static core::Str keptText(core::Str const & s, Hook const & cb) {
  cb();
  return s;
}

static int32_t keptLength(std::shared_ptr<std::vector<core::Str>> const & ls, Hook const & cb) {
  cb();
  return core::List::length<core::Str>(ls);
}

std::shared_ptr<Wrapped> Wrapped::make(core::Str const & s) {
  std::shared_ptr<Wrapped> self = std::make_shared<Wrapped>();
  self->s = s;
  return self;
}

core::Str Wrapped::read(Hook const & cb) const {
  cb();
  return this->s;
}

core::Str Wrapped::get_s() const {
  return this->s;
}

static core::Str keptWrapped(std::shared_ptr<Wrapped> const & w, Hook const & cb) {
  cb();
  return w->s;
}

static core::Str keptMapped(std::shared_ptr<core::Mapped::Ordered<core::Str, core::Str>> const & m, Hook const & cb) {
  cb();
  return core::Mapped::getOr<core::Str, core::Str>(m, TEMPER_STR("a"), TEMPER_STR("none"));
}

static int32_t keptCount(int32_t n, Hook const & cb) {
  cb();
  return n;
}

std::shared_ptr<Keeper> Keeper::make() {
  std::shared_ptr<Keeper> self = std::make_shared<Keeper>();
  return self;
}

core::Str Keeper::keep(core::Str const & s, Hook const & cb) const {
  cb();
  return s;
}

core::Str Keeper::kept(core::Str const & s, Hook const & cb) {
  cb();
  return s;
}

std::shared_ptr<Kept> Kept::make(core::Str const & s, Hook const & cb) {
  std::shared_ptr<Kept> self = std::make_shared<Kept>();
  cb();
  self->s = s;
  return self;
}

core::Str Kept::get_s() const {
  return this->s;
}

std::shared_ptr<Outer> Outer::make(std::shared_ptr<Wrapped> const & inner) {
  std::shared_ptr<Outer> self = std::make_shared<Outer>();
  self->inner = inner;
  return self;
}

std::shared_ptr<Wrapped> Outer::get_inner() const {
  return this->inner;
}

static core::Str fromLocal() {
  std::shared_ptr<core::Str> mine = std::make_shared<core::Str>(callback_changes::showWords(words(2)));
  core::Str value2 = (*mine);
  core::Str a = callback_changes::keptText(value2, [=]() -> void { *mine = TEMPER_STR("p"); });
  core::Str value3 = (*mine);
  core::Str b = Keeper::make()->keep(value3, [=]() -> void { *mine = TEMPER_STR("q"); });
  core::Str value4 = (*mine);
  std::shared_ptr<Kept> c = Kept::make(value4, [=]() -> void { *mine = TEMPER_STR("r"); });
  return a + " " + b + " " + c->s + " " + (*mine);
}

static core::Str fromLocalReceiver() {
  std::shared_ptr<std::shared_ptr<Wrapped>> w = std::make_shared<std::shared_ptr<Wrapped>>(Wrapped::make(callback_changes::showWords(words(2))));
  std::shared_ptr<Wrapped> value2 = (*w);
  return value2->read([=]() -> void { *w = Wrapped::make(TEMPER_STR("y")); });
}

static Hook hookOf(core::Str const & s) {
  auto fn = [=]() -> void {
    store(temper_globals::hook.value, []() -> void {  });
    std::lock_guard<std::mutex> lock(moduleMutex);
    temper_globals::hooked.value = s;
  };
  return fn;
}

std::shared_ptr<Holder> Holder::make(Hook const & onPress) {
  std::shared_ptr<Holder> self = std::make_shared<Holder>();
  self->onPress = onPress;
  return self;
}

void Holder::press() const {
  Hook value2 = this->onPress;
  value2();
}

Hook Holder::get_onPress() {
  return this->onPress;
}

static Hook pressOf(core::Str const & s) {
  auto fn = [=]() -> void {
    temper_globals::holder.value->onPress = []() -> void {  };
    std::lock_guard<std::mutex> lock(moduleMutex);
    temper_globals::pressed.value = s;
  };
  return fn;
}

static core::Str fromNested() {
  std::shared_ptr<core::Str> mine = std::make_shared<core::Str>(callback_changes::showWords(words(2)));
  auto fn = [=]() -> core::Str {
    core::Str value2 = (*mine);
    return callback_changes::keptText(value2, [=]() -> void { *mine = TEMPER_STR("z"); });
  };
  std::function<core::Str()> outer = fn;
  return outer();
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
    temper_globals::x.construct();
    temper_globals::y.construct();
    temper_globals::z.construct();
    temper_globals::jw.construct();
    temper_globals::nest.construct();
    temper_globals::current.construct();
    temper_globals::spoken.construct();
    temper_globals::spokenList.construct();
    temper_globals::wrapped.construct();
    temper_globals::held.construct();
    temper_globals::holding.construct();
    temper_globals::hook.construct();
    temper_globals::hooked.construct();
    temper_globals::holder.construct();
    temper_globals::pressed.construct();
    temper_globals::wrappedToo.construct();
    temper_globals::mapped.construct();
    temper_globals::told.construct();
    temper_globals::toldStatic.construct();
    temper_globals::chained.construct();
    temper_globals::count.construct();
    temper_globals::listed.construct();
    temper_globals::replaced.construct();
    temper_globals::t.construct();
    temper_globals::u.construct();
    temper_globals::s.construct();
    temper_std::global_init_regex();
    std::shared_ptr<core::Console::Type> console = core::Console::get_console();
    std::shared_ptr<std::vector<int32_t>> b = core::List::toListBuilder<int32_t>(core::List::make<int32_t>(1, 2));
    core::ListBuilder::addAll<int32_t>(b, b);
    std::shared_ptr<std::vector<int32_t>> c = core::List::toListBuilder<int32_t>(core::List::make<int32_t>(1, 2));
    core::ListBuilder::addAll<int32_t>(c, c, 1);
    std::shared_ptr<std::vector<int32_t>> d = core::List::toListBuilder<int32_t>(core::List::make<int32_t>(1, 2, 3));
    std::shared_ptr<std::vector<int32_t>> removed = core::ListBuilder::splice<int32_t>(d, 1, 1, d);
    core::Str value2 = callback_changes::show(b);
    core::Str value3 = callback_changes::show(c);
    core::Str value4 = callback_changes::show(d);
    core::Console::log(console, "self " + value2 + " " + value3 + " " + value4 + " " + callback_changes::show(removed));
    std::shared_ptr<std::vector<int32_t>> e = core::List::toListBuilder<int32_t>(core::List::make<int32_t>(1, 2));
    std::shared_ptr<std::vector<int32_t>> kept = core::List::filter(e, [](int32_t n) -> bool { return n > 0; });
    core::ListBuilder::add<int32_t>(e, 3);
    core::Str value5 = callback_changes::show(kept);
    core::Console::log(console, "filter " + value5 + " " + callback_changes::show(e));
    temper_globals::f.value = core::List::toListBuilder<int32_t>(core::List::make<int32_t>(3, 1, 2));
    temper_globals::peeks.value = 0;
    auto fn2 = [](int32_t a, int32_t z2) -> int32_t {
      temper_globals::peeks.value = core::Int::add(temper_globals::peeks.value, core::List::length<int32_t>(temper_globals::f.value));
      return core::Int::sub(a, z2);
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
    temper_globals::w.value = words(3);
    auto fn4 = [](core::Str s2) -> core::Str {
      if (core::List::length<core::Str>(temper_globals::w.value) > 1) {
        core::ListBuilder::removeLast<core::Str>(temper_globals::w.value);
      }
      return s2;
    };
    std::shared_ptr<std::vector<core::Str>> shrunk = core::List::map(temper_globals::w.value, fn4);
    core::Console::log(console, "map shrinking " + callback_changes::showWords(shrunk));
    temper_globals::v.value = words(3);
    auto fn5 = [](core::Str acc, core::Str s2) -> core::Str {
      if (core::List::length<core::Str>(temper_globals::v.value) > 1) {
        core::ListBuilder::removeLast<core::Str>(temper_globals::v.value);
      }
      return acc + s2;
    };
    core::Str all = core::List::reduce(temper_globals::v.value, fn5);
    core::Console::log(console, "reduce shrinking " + all);
    temper_globals::h.value = core::List::toListBuilder<int32_t>(core::List::make<int32_t>(1, 2));
    auto fn6 = [](int32_t) -> bool {
      if (core::List::length<int32_t>(temper_globals::h.value) < 4) {
        core::ListBuilder::add<int32_t>(temper_globals::h.value, 9);
      }
      return true;
    };
    std::shared_ptr<std::vector<int32_t>> filtered = core::List::filter(temper_globals::h.value, fn6);
    core::Console::log(console, "filter growing " + callback_changes::show(filtered));
    temper_globals::j.value = core::List::toListBuilder<int32_t>(core::List::make<int32_t>(1, 2));
    auto fn7 = [](int32_t n) -> core::Str {
      if (core::List::length<int32_t>(temper_globals::j.value) < 4) {
        core::ListBuilder::add<int32_t>(temper_globals::j.value, 9);
      }
      return std::to_string(n);
    };
    core::Str joined = core::List::join(temper_globals::j.value, TEMPER_STR(","), fn7);
    core::Console::log(console, "join growing " + joined);
    temper_globals::k.value = core::List::toListBuilder<int32_t>(core::List::make<int32_t>(1, 2, 3));
    auto fn8 = [](int32_t n) -> int32_t {
      if (n == 1) {
        core::ListBuilder::set<int32_t>(temper_globals::k.value, 1, 7);
      }
      return n;
    };
    std::shared_ptr<std::vector<int32_t>> seen = core::List::map(temper_globals::k.value, fn8);
    core::Console::log(console, "map setting " + callback_changes::show(seen));
    temper_globals::r.value = core::List::toListBuilder<int32_t>(core::List::make<int32_t>(1, 2, 3, 4));
    auto fn9 = [](int32_t sum, int32_t n) -> int32_t {
      core::ListBuilder::removeLast<int32_t>(temper_globals::r.value);
      return core::Int::add(core::Int::mul(sum, 10), n);
    };
    int32_t fromIndex = core::List::reduceFromIndex(temper_globals::r.value, 0, 1, fn9);
    core::Console::log(console, "reduceFromIndex shrinking " + std::to_string(fromIndex));
    temper_globals::x.value = words(4);
    auto fn10 = [](core::Str s2) -> core::Str {
      if (s2 == TEMPER_STR("w1")) {
        core::ListBuilder::splice<core::Str>(temper_globals::x.value, 0, 1);
      }
      return s2;
    };
    std::shared_ptr<std::vector<core::Str>> skipping = core::List::map(temper_globals::x.value, fn10);
    core::Str value6 = callback_changes::showWords(skipping);
    core::Console::log(console, "map removing before " + value6 + " " + callback_changes::showWords(temper_globals::x.value));
    temper_globals::y.value = words(3);
    auto fn11 = [](core::Str s2) -> core::Str {
      core::ListBuilder::clear<core::Str>(temper_globals::y.value);
      return s2;
    };
    std::shared_ptr<std::vector<core::Str>> cleared = core::List::map(temper_globals::y.value, fn11);
    core::Str value7 = callback_changes::showWords(cleared);
    core::Console::log(console, "map clearing " + value7 + " " + std::to_string(core::List::length<core::Str>(temper_globals::y.value)));
    temper_globals::z.value = words(3);
    auto fn12 = [](core::Str) -> bool {
      if (core::List::length<core::Str>(temper_globals::z.value) > 1) {
        core::ListBuilder::removeLast<core::Str>(temper_globals::z.value);
      }
      return true;
    };
    std::shared_ptr<std::vector<core::Str>> fewer = core::List::filter(temper_globals::z.value, fn12);
    core::Console::log(console, "filter shrinking " + callback_changes::showWords(fewer));
    temper_globals::jw.value = words(2);
    auto fn13 = [](core::Str s2) -> core::Str {
      if (core::List::length<core::Str>(temper_globals::jw.value) < 4) {
        core::ListBuilder::add<core::Str>(temper_globals::jw.value, "x" + std::to_string(core::List::length<core::Str>(temper_globals::jw.value)));
      }
      return s2;
    };
    core::Str joinedWords = core::List::join(temper_globals::jw.value, TEMPER_STR(","), fn13);
    core::Console::log(console, "join growing words " + joinedWords);
    temper_globals::nest.value = core::List::toListBuilder<int32_t>(core::List::make<int32_t>(1, 2));
    auto fn14 = [](int32_t) -> core::Str {
      auto fn15 = [](int32_t m) -> core::Str {
        if (core::List::length<int32_t>(temper_globals::nest.value) < 5) {
          core::ListBuilder::add<int32_t>(temper_globals::nest.value, core::Int::mul(m, 10));
        }
        return std::to_string(m);
      };
      return core::List::join(temper_globals::nest.value, core::Str(), fn15);
    };
    std::shared_ptr<std::vector<core::Str>> outer = core::List::map(temper_globals::nest.value, fn14);
    core::Str value8 = callback_changes::showWords(outer);
    core::Console::log(console, "nested " + value8 + " " + callback_changes::show(temper_globals::nest.value));
    std::shared_ptr<core::Mapped::Ordered<core::Str, int32_t>> counts = core::Map::make<core::Str, int32_t>(core::List::make<std::shared_ptr<core::Pair<core::Str, int32_t>>>(core::PairFactory::make<core::Str, int32_t>(TEMPER_STR("a"), 1), core::PairFactory::make<core::Str, int32_t>(TEMPER_STR("b"), 2)));
    int32_t int32 = callback_changes::total<std::shared_ptr<std::vector<int32_t>>>(core::List::make<int32_t>(1, 2, 3));
    core::Console::log(console, "type parameters " + std::to_string(int32) + " " + std::to_string(callback_changes::totalValues<std::shared_ptr<core::Mapped::Ordered<core::Str, int32_t>>>(counts)));
    temper_globals::current.value = fresh();
    auto fn15 = []() -> std::shared_ptr<core::SafeGenerator<core::Str>> {
      std::shared_ptr<int32_t> caseIndex = std::make_shared<int32_t>(0);
      std::shared_ptr<int32_t> i = std::make_shared<int32_t>(0);
      auto convertedCoroutine = [=](std::shared_ptr<core::SafeGenerator<core::Str>>) -> std::shared_ptr<core::GeneratorResult<core::Str>> {
        while (true) {
          int32_t caseIndexLocal = (*caseIndex);
          *caseIndex = -1;
          switch (caseIndexLocal) {
            case 0:
              *i = 0;
              *caseIndex = 1;
              break;
            case 1:
              if ((*i) < 2) {
                *caseIndex = 2;
              } else {
                *caseIndex = -1;
              }
              break;
            case 2:
              if ((*i) == 1) {
                *caseIndex = 3;
              } else {
                *caseIndex = 5;
              }
              break;
            case 3:
              {
                temper_globals::current.value = fresh();
              }
              *caseIndex = 4;
              break;
            case 4:
              *i = core::Int::add((*i), 1);
              *caseIndex = 1;
              break;
            case 5:
              *caseIndex = 4;
              return core::ValueResult<core::Str>::make(TEMPER_STR("first"));
            default:
              return core::doneResult();
          }
        }
      };
      return core::safe_adapt_generator_fn<core::Str>(convertedCoroutine);
    };
    temper_globals::current.value = callback_changes::generated<core::Str>(fn15);
    std::shared_ptr<core::SafeGenerator<core::Str>> safeGenerator = temper_globals::current.value;
    core::Str firstStep = callback_changes::stepped(safeGenerator);
    std::shared_ptr<core::SafeGenerator<core::Str>> value9 = temper_globals::current.value;
    core::Str lastStep = callback_changes::stepped(value9);
    std::shared_ptr<core::SafeGenerator<core::Str>> value10 = temper_globals::current.value;
    core::Console::log(console, "generator reassigning " + firstStep + " " + lastStep + " " + callback_changes::stepped(value10));
    temper_globals::spoken.value = callback_changes::showWords(words(3));
    temper_globals::spokenList.value = core::List::toList<core::Str>(words(3));
    temper_globals::wrapped.value = Wrapped::make(callback_changes::showWords(words(2)));
    core::Str value11 = temper_globals::spoken.value;
    core::Str fromModule = callback_changes::keptText(value11, []() -> void { temper_globals::spoken.value = TEMPER_STR("x"); });
    std::shared_ptr<std::vector<core::Str>> value12 = temper_globals::spokenList.value;
    int32_t fromModuleList = callback_changes::keptLength(value12, []() -> void { temper_globals::spokenList.value = core::List::make<core::Str>(); });
    core::Str value13 = temper_globals::wrapped.value->s;
    core::Str fromField = callback_changes::keptText(value13, []() -> void { temper_globals::wrapped.value = Wrapped::make(TEMPER_STR("y")); });
    core::Str value14 = fromLocal();
    core::Console::log(console, "arguments " + fromModule + " " + std::to_string(fromModuleList) + " " + fromField + " " + value14 + " " + temper_globals::spoken.value);
    temper_globals::held.value = Wrapped::make(callback_changes::showWords(words(2)));
    temper_globals::holding.value = Outer::make(Wrapped::make(callback_changes::showWords(words(2))));
    std::shared_ptr<Wrapped> value15 = temper_globals::held.value;
    core::Str fromReceiver = value15->read([]() -> void { temper_globals::held.value = Wrapped::make(TEMPER_STR("y")); });
    std::shared_ptr<Wrapped> value16 = temper_globals::holding.value->inner;
    core::Str fromInner = value16->read([]() -> void { temper_globals::holding.value = Outer::make(Wrapped::make(TEMPER_STR("y"))); });
    temper_globals::hook.value = []() -> void {  };
    temper_globals::hooked.value = TEMPER_STR("none");
    temper_globals::hook.value = callback_changes::hookOf(callback_changes::showWords(words(2)));
    Hook value17 = temper_globals::hook.value;
    value17();
    temper_globals::holder.value = Holder::make([]() -> void {  });
    temper_globals::pressed.value = TEMPER_STR("none");
    temper_globals::holder.value->onPress = callback_changes::pressOf(callback_changes::showWords(words(2)));
    temper_globals::holder.value->press();
    core::Str value18 = fromLocalReceiver();
    core::Console::log(console, "receivers " + fromReceiver + " " + fromInner + " " + value18 + " " + temper_globals::hooked.value + " " + temper_globals::pressed.value);
    temper_globals::wrappedToo.value = Wrapped::make(callback_changes::showWords(words(2)));
    temper_globals::mapped.value = core::Map::make<core::Str, core::Str>(core::List::make<std::shared_ptr<core::Pair<core::Str, core::Str>>>(core::PairFactory::make<core::Str, core::Str>(TEMPER_STR("a"), callback_changes::showWords(words(2)))));
    temper_globals::told.value = callback_changes::showWords(words(2));
    temper_globals::toldStatic.value = callback_changes::showWords(words(2));
    temper_globals::chained.value = Outer::make(Wrapped::make(callback_changes::showWords(words(2))));
    temper_globals::count.value = 1;
    std::shared_ptr<Keeps> keeps = core::to_base<Keeps>(Keeper::make());
    std::shared_ptr<Wrapped> value19 = temper_globals::wrappedToo.value;
    core::Str fromObject = callback_changes::keptWrapped(value19, []() -> void { temper_globals::wrappedToo.value = Wrapped::make(TEMPER_STR("y")); });
    std::shared_ptr<core::Mapped::Ordered<core::Str, core::Str>> map = temper_globals::mapped.value;
    core::Str fromMap = callback_changes::keptMapped(map, []() -> void { temper_globals::mapped.value = core::Map::make<core::Str, core::Str>(core::List::make<std::shared_ptr<core::Pair<core::Str, core::Str>>>()); });
    core::Str value20 = temper_globals::told.value;
    core::Str fromInterface = keeps->keep(value20, []() -> void { temper_globals::told.value = TEMPER_STR("z"); });
    core::Str value21 = temper_globals::toldStatic.value;
    core::Str fromStatic = Keeper::kept(value21, []() -> void { temper_globals::toldStatic.value = TEMPER_STR("z"); });
    core::Str value22 = temper_globals::chained.value->inner->s;
    core::Str fromChain = callback_changes::keptText(value22, []() -> void { temper_globals::chained.value = Outer::make(Wrapped::make(TEMPER_STR("y"))); });
    auto fn28 = []() -> std::shared_ptr<core::SafeGenerator<core::Str>> {
      std::shared_ptr<int32_t> caseIndex = std::make_shared<int32_t>(0);
      std::shared_ptr<core::Str> g2 = std::make_shared<core::Str>(core::Str());
      std::shared_ptr<core::Str> got = std::make_shared<core::Str>(core::Str());
      std::shared_ptr<int32_t> i = std::make_shared<int32_t>(0);
      auto convertedCoroutine = [=](std::shared_ptr<core::SafeGenerator<core::Str>>) -> std::shared_ptr<core::GeneratorResult<core::Str>> {
        while (true) {
          int32_t caseIndexLocal = (*caseIndex);
          *caseIndex = -1;
          switch (caseIndexLocal) {
            case 0: {
              *g2 = callback_changes::showWords(words(2));
              core::Str value23 = (*g2);
              *got = callback_changes::keptText(value23, [=]() -> void { *g2 = TEMPER_STR("z"); });
              *i = 0;
              *caseIndex = 1;
              break;
            }
            case 1:
              if ((*i) < 1) {
                *caseIndex = 2;
              } else {
                *caseIndex = -1;
              }
              break;
            case 2:
              *caseIndex = 3;
              return core::ValueResult<core::Str>::make((*got));
            case 3:
              *i = core::Int::add((*i), 1);
              *caseIndex = 1;
              break;
            default:
              return core::doneResult();
          }
        }
      };
      return core::safe_adapt_generator_fn<core::Str>(convertedCoroutine);
    };
    core::Str fromGenerator = callback_changes::stepped(callback_changes::generated<core::Str>(fn28));
    int32_t fromCount = callback_changes::keptCount(temper_globals::count.value, []() -> void { temper_globals::count.value = 2; });
    bool going = true;
    temper_globals::listed.value = callback_changes::showWords(words(2));
    temper_globals::replaced.value = callback_changes::showWords(words(2));
    std::shared_ptr<temper_std::Regex> letterW = temper_std::CodePoints::make(TEMPER_STR("w"))->compiled();
    bool fromListItem = going && callback_changes::keptLength(core::List::make<core::Str>(temper_globals::listed.value), []() -> void { temper_globals::listed.value = TEMPER_STR("z"); }) == 1;
    core::Str string;
    if (going) {
      core::Str value24 = temper_globals::replaced.value;
      auto fn31 = [](std::shared_ptr<temper_std::Match>) -> core::Str {
        temper_globals::replaced.value = TEMPER_STR("z");
        return TEMPER_STR("W");
      };
      string = letterW->replace(value24, fn31);
    } else {
      string = TEMPER_STR("none");
    }
    core::Str fromRegex = string;
    core::Console::log(console, "more arguments " + fromObject + " " + fromMap + " " + fromInterface + " " + fromStatic + " " + fromChain + " " + fromGenerator + " " + fromNested() + " " + std::to_string(fromCount) + " " + core::Boolean::toString(fromListItem) + " " + fromRegex);
    temper_globals::t.value = core::List::toListBuilder<int32_t>(core::List::make<int32_t>(3, 1, 2));
    auto fn32 = [](int32_t a, int32_t z2) -> int32_t {
      core::ListBuilder::set<int32_t>(temper_globals::t.value, 0, 99);
      return core::Int::sub(a, z2);
    };
    core::ListBuilder::sort(temper_globals::t.value, fn32);
    temper_globals::u.value = core::List::toListBuilder<int32_t>(core::List::make<int32_t>(3, 1, 2));
    auto fn33 = [](int32_t a, int32_t z2) -> int32_t {
      int32_t last = core::ListBuilder::removeLast<int32_t>(temper_globals::u.value);
      core::ListBuilder::add<int32_t>(temper_globals::u.value, core::Int::add(last, 10));
      return core::Int::sub(a, z2);
    };
    core::ListBuilder::sort(temper_globals::u.value, fn33);
    core::Str value25 = callback_changes::show(temper_globals::t.value);
    core::Console::log(console, "same length " + value25 + " " + callback_changes::show(temper_globals::u.value));
    temper_globals::s.value = core::List::toListBuilder<int32_t>(core::List::make<int32_t>(3, 1, 2));
    auto fn34 = [](int32_t a, int32_t z2) -> int32_t {
      if (core::List::length<int32_t>(temper_globals::s.value) < 40) {
        core::ListBuilder::add<int32_t>(temper_globals::s.value, 0);
      }
      return core::Int::sub(a, z2);
    };
    core::ListBuilder::sort(temper_globals::s.value, fn34);
    core::Console::log(console, "sorted " + std::to_string(core::List::length<int32_t>(temper_globals::s.value)));
  });
}

}  // namespace callback_changes
