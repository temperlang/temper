// init.hpp
#pragma once

#include <temper-core/nullable_param.hpp>
#include <temper-core/str.hpp>
#include <temper-core/base_types.hpp>
#include <temper-core/list.hpp>
#include <temper-core/module_init.hpp>
#include <temper-core/generator.hpp>
#include <temper-core/promise.hpp>
#include <temper-core/expected.hpp>
#include <temper-core/failure.hpp>
#include <cstdint>
#include <functional>
#include <memory>
#include <vector>

namespace async_turns {

// Runs the module's top level, once. Exported functions, constructors,
// static functions, and accessors run it first, so calling it is
// optional.
void global_init_init();

struct HalveError;
struct Odd;
struct Scaled;
struct Counter;

using Tick = std::function<void(int32_t i)>;
using Risky = std::function<temper::core::Expected<int32_t, std::shared_ptr<Odd>>(int32_t n)>;
using Wide = std::function<int32_t(int32_t a1, int32_t a2, int32_t a3, int32_t a4, int32_t a5, int32_t a6, int32_t a7, int32_t a8, int32_t a9, int32_t a10, int32_t a11, int32_t a12, int32_t a13, int32_t a14, int32_t a15, int32_t a16, int32_t a17)>;
using Filtering = std::function<std::shared_ptr<std::vector<int32_t>>(std::shared_ptr<std::vector<int32_t>> items, std::function<temper::core::Expected<bool, temper::core::Never>(int32_t)> test)>;

struct HalveError : public virtual temper::core::Failure {};

struct Odd : public virtual HalveError {
  int32_t n;
  static std::shared_ptr<Odd> make(int32_t n);
  temper::core::Str get_message() const override;
  int32_t get_n();
};

struct Scaled : public std::enable_shared_from_this<Scaled> {
  int32_t factor;
  std::function<temper::core::Expected<int32_t, temper::core::Never>(int32_t)> adjust;
  static std::shared_ptr<Scaled> make(int32_t factor, std::function<int32_t(int32_t)> const & adjust);
  int32_t applied(std::function<int32_t(int32_t)> const & f) const;
  int32_t get_factor() const;
  std::function<temper::core::Expected<int32_t, temper::core::Never>(int32_t)> get_adjust() const;
};

struct Counter : public std::enable_shared_from_this<Counter> {
  int32_t n;
  static std::shared_ptr<Counter> make();
  void bump(temper::core::Str const & tag, int32_t times);
  int32_t get_n();
};

// Storage, which the library reads and its init sets; read values
// through the accessors below.
namespace temper_globals {
extern temper::core::GlobalSlot<Wide> wideSum;
}  // namespace temper_globals

Wide const & wideSum();

std::shared_ptr<temper::core::Promise<int32_t>> later(int32_t n);
std::shared_ptr<temper::core::SafeGenerator<std::shared_ptr<temper::core::Empty>>> ticks(int32_t n, Tick const & each);
std::shared_ptr<std::vector<int32_t>> passing(std::shared_ptr<std::vector<int32_t>> const & items, std::function<bool(int32_t)> const & test);
std::shared_ptr<std::vector<int32_t>> keptOr(std::shared_ptr<std::vector<int32_t>> const & items, temper::core::NullableParam<std::function<temper::core::Expected<bool, temper::core::Never>(int32_t)>> test);
std::shared_ptr<std::vector<int32_t>> orderedBy(std::shared_ptr<std::vector<int32_t>> const & items, std::function<int32_t(int32_t, int32_t)> const & order);
std::function<temper::core::Expected<bool, temper::core::Never>(int32_t)> above(int32_t n);
int32_t guarded(Risky const & f, int32_t n);
int32_t wideApplied(Wide const & f);
void eachOf(std::shared_ptr<std::vector<int32_t>> const & items, std::function<void(int32_t)> const & f);
std::shared_ptr<temper::core::SafeGenerator<int32_t>> fibonacci();
std::shared_ptr<temper::core::SafeGenerator<int32_t>> collatz(int32_t start);
temper::core::Expected<int32_t, std::shared_ptr<Odd>> halve(int32_t n);

template <class TIn, class TOut>
std::shared_ptr<std::vector<TOut>> mappedAll(std::shared_ptr<std::vector<TIn>> const & items, std::function<TOut(TIn)> const & f) {
  global_init_init();
  std::function<temper::core::Expected<TOut, temper::core::Never>(TIn)> f2 = std::function<temper::core::Expected<TOut, temper::core::Never>(TIn)>([f = f](TIn a0) -> temper::core::Expected<TOut, temper::core::Never> { return f(a0); });
  return *temper::core::List::tryMap(items, f2);
}

}  // namespace async_turns

// init.cpp
#include <async-turns/init.hpp>

#include <temper-core/int.hpp>
#include <temper-core/console.hpp>
#include <temper-core/list_builder.hpp>
#include <string>

namespace async_turns {

namespace core = temper::core;

namespace temper_globals {

static core::GlobalSlot<std::shared_ptr<core::Console::Type>> console;
core::GlobalSlot<Wide> wideSum;
static core::GlobalSlot<int32_t> total;
static core::GlobalSlot<std::shared_ptr<Counter>> c;
static core::GlobalSlot<std::shared_ptr<core::PromiseBuilder<int32_t>>> gateA;
static core::GlobalSlot<std::shared_ptr<core::PromiseBuilder<int32_t>>> gateB;

}  // namespace temper_globals

Wide const & wideSum() {
  global_init_init();
  return temper_globals::wideSum.value;
}

std::shared_ptr<core::Promise<int32_t>> later(int32_t n) {
  global_init_init();
  std::shared_ptr<core::PromiseBuilder<int32_t>> pb = core::PromiseBuilderNs::make<int32_t>();
  auto fn = [=]() -> std::shared_ptr<core::SafeGenerator<std::shared_ptr<core::Empty>>> {
    std::shared_ptr<int32_t> caseIndex = std::make_shared<int32_t>(0);
    auto convertedCoroutine = [=](std::shared_ptr<core::SafeGenerator<std::shared_ptr<core::Empty>>>) -> std::shared_ptr<core::GeneratorResult<std::shared_ptr<core::Empty>>> {
      int32_t caseIndexLocal = (*caseIndex);
      *caseIndex = -1;
      switch (caseIndexLocal) {
        case 0:
          core::complete(pb, core::Int::mul(n, 2));
          return core::doneResult();
        default:
          return core::doneResult();
      }
    };
    return core::safe_adapt_generator_fn<std::shared_ptr<core::Empty>>(convertedCoroutine);
  };
  core::async_run(fn);
  return core::getpromise(pb);
}

template <class T>
static std::shared_ptr<core::SafeGenerator<T>> generated(std::function<core::Expected<std::shared_ptr<core::SafeGenerator<T>>, core::Never>()> const & make_) {
  return *make_();
}

std::shared_ptr<core::SafeGenerator<std::shared_ptr<core::Empty>>> ticks(int32_t n, Tick const & each) {
  global_init_init();
  auto fn = [=]() -> core::Expected<std::shared_ptr<core::SafeGenerator<std::shared_ptr<core::Empty>>>, core::Never> {
    std::shared_ptr<int32_t> caseIndex = std::make_shared<int32_t>(0);
    std::shared_ptr<int32_t> i = std::make_shared<int32_t>(0);
    auto convertedCoroutine = [=](std::shared_ptr<core::SafeGenerator<std::shared_ptr<core::Empty>>>) -> std::shared_ptr<core::GeneratorResult<std::shared_ptr<core::Empty>>> {
      while (true) {
        int32_t caseIndexLocal = (*caseIndex);
        *caseIndex = -1;
        switch (caseIndexLocal) {
          case 0:
            *i = 0;
            *caseIndex = 1;
            break;
          case 1:
            if ((*i) < n) {
              *caseIndex = 2;
            } else {
              *caseIndex = -1;
            }
            break;
          case 2:
            each((*i));
            *caseIndex = 3;
            return core::ValueResult<std::shared_ptr<core::Empty>>::make(core::empty());
          case 3:
            *i = core::Int::add((*i), 1);
            *caseIndex = 1;
            break;
          default:
            return core::doneResult();
        }
      }
    };
    return core::safe_adapt_generator_fn<std::shared_ptr<core::Empty>>(convertedCoroutine);
  };
  return async_turns::generated<std::shared_ptr<core::Empty>>(fn);
}

std::shared_ptr<std::vector<int32_t>> passing(std::shared_ptr<std::vector<int32_t>> const & items, std::function<bool(int32_t)> const & test) {
  global_init_init();
  std::function<core::Expected<bool, core::Never>(int32_t)> test2 = std::function<core::Expected<bool, core::Never>(int32_t)>([f = test](int32_t a0) -> core::Expected<bool, core::Never> { return f(a0); });
  return *core::List::tryFilter(items, test2);
}

std::shared_ptr<std::vector<int32_t>> keptOr(std::shared_ptr<std::vector<int32_t>> const & items, core::NullableParam<std::function<core::Expected<bool, core::Never>(int32_t)>> test) {
  global_init_init();
  if (test != nullptr) {
    return *core::List::tryFilter(items, test.value);
  } else {
    return items;
  }
}

std::shared_ptr<std::vector<int32_t>> orderedBy(std::shared_ptr<std::vector<int32_t>> const & items, std::function<int32_t(int32_t, int32_t)> const & order) {
  global_init_init();
  std::function<core::Expected<int32_t, core::Never>(int32_t, int32_t)> order2 = std::function<core::Expected<int32_t, core::Never>(int32_t, int32_t)>([f = order](int32_t a0, int32_t a1) -> core::Expected<int32_t, core::Never> { return f(a0, a1); });
  return *core::List::trySorted(items, order2);
}

std::function<core::Expected<bool, core::Never>(int32_t)> above(int32_t n) {
  global_init_init();
  return [=](int32_t i) -> core::Expected<bool, core::Never> { return i > n; };
}

std::shared_ptr<Odd> Odd::make(int32_t n) {
  global_init_init();
  std::shared_ptr<Odd> self = std::make_shared<Odd>();
  self->n = n;
  return self;
}

core::Str Odd::get_message() const {
  return "odd (n: " + std::to_string(this->n) + ")";
}

int32_t Odd::get_n() {
  return this->n;
}

int32_t guarded(Risky const & f, int32_t n) {
  global_init_init();
  auto result = f(n);
  if (result.has_value()) {
    return *result;
  } else {
    return -1;
  }
}

int32_t wideApplied(Wide const & f) {
  global_init_init();
  return f(1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17);
}

void eachOf(std::shared_ptr<std::vector<int32_t>> const & items, std::function<void(int32_t)> const & f) {
  global_init_init();
  std::function<core::Expected<void, core::Never>(int32_t)> f2 = std::function<core::Expected<void, core::Never>(int32_t)>([f = f](int32_t a0) -> core::Expected<void, core::Never> { f(a0); return {}; });
  {
    int32_t length = core::List::length<int32_t>(items);
    int32_t i = 0;
    while (i < length) {
      int32_t item = core::List::get<int32_t>(items, i);
      i = core::Int::add(i, 1);
      f2(item);
    }
  }
}

std::shared_ptr<Scaled> Scaled::make(int32_t factor, std::function<int32_t(int32_t)> const & adjust) {
  global_init_init();
  std::shared_ptr<Scaled> self = std::make_shared<Scaled>();
  std::function<core::Expected<int32_t, core::Never>(int32_t)> adjust2 = std::function<core::Expected<int32_t, core::Never>(int32_t)>([f = adjust](int32_t a0) -> core::Expected<int32_t, core::Never> { return f(a0); });
  self->factor = factor;
  self->adjust = adjust2;
  return self;
}

int32_t Scaled::applied(std::function<int32_t(int32_t)> const & f) const {
  std::function<core::Expected<int32_t, core::Never>(int32_t)> f2 = std::function<core::Expected<int32_t, core::Never>(int32_t)>([f = f](int32_t a0) -> core::Expected<int32_t, core::Never> { return f(a0); });
  std::function<core::Expected<int32_t, core::Never>(int32_t)> a = this->adjust;
  return *a(*f2(this->factor));
}

int32_t Scaled::get_factor() const {
  return this->factor;
}

std::function<core::Expected<int32_t, core::Never>(int32_t)> Scaled::get_adjust() const {
  return this->adjust;
}

static std::shared_ptr<std::vector<int32_t>> filteredBy(Filtering const & f, std::function<core::Expected<bool, core::Never>(int32_t)> const & test) {
  return f(core::List::make<int32_t>(1, 2, 3), test);
}

template <class T>
static std::shared_ptr<core::SafeGenerator<T>> startedAt(int32_t start, std::function<core::Expected<std::shared_ptr<core::SafeGenerator<T>>, core::Never>(int32_t)> const & make_) {
  return *make_(start);
}

std::shared_ptr<core::SafeGenerator<int32_t>> fibonacci() {
  global_init_init();
  auto fn = []() -> core::Expected<std::shared_ptr<core::SafeGenerator<int32_t>>, core::Never> {
    std::shared_ptr<int32_t> caseIndex = std::make_shared<int32_t>(0);
    std::shared_ptr<int32_t> a = std::make_shared<int32_t>(0);
    std::shared_ptr<int32_t> b = std::make_shared<int32_t>(0);
    std::shared_ptr<int32_t> next = std::make_shared<int32_t>(0);
    auto convertedCoroutine = [=](std::shared_ptr<core::SafeGenerator<int32_t>>) -> std::shared_ptr<core::GeneratorResult<int32_t>> {
      while (true) {
        int32_t caseIndexLocal = (*caseIndex);
        *caseIndex = -1;
        switch (caseIndexLocal) {
          case 0:
            *a = 0;
            *b = 1;
            *caseIndex = 1;
            break;
          case 1:
            *caseIndex = 2;
            return core::ValueResult<int32_t>::make((*a));
          case 2:
            *next = core::Int::add((*a), (*b));
            *a = (*b);
            *b = (*next);
            *caseIndex = 1;
            break;
          default:
            return core::doneResult();
        }
      }
    };
    return core::safe_adapt_generator_fn<int32_t>(convertedCoroutine);
  };
  return async_turns::generated<int32_t>(fn);
}

std::shared_ptr<core::SafeGenerator<int32_t>> collatz(int32_t start) {
  global_init_init();
  auto fn = [](int32_t first) -> core::Expected<std::shared_ptr<core::SafeGenerator<int32_t>>, core::Never> {
    std::shared_ptr<int32_t> caseIndex = std::make_shared<int32_t>(0);
    std::shared_ptr<int32_t> n = std::make_shared<int32_t>(0);
    auto convertedCoroutine = [=](std::shared_ptr<core::SafeGenerator<int32_t>>) -> std::shared_ptr<core::GeneratorResult<int32_t>> {
      while (true) {
        int32_t caseIndexLocal = (*caseIndex);
        *caseIndex = -1;
        switch (caseIndexLocal) {
          case 0:
            *n = first;
            *caseIndex = 1;
            break;
          case 1:
            *caseIndex = 2;
            return core::ValueResult<int32_t>::make((*n));
          case 2:
            if ((*n) == 1) {
              {
                *caseIndex = -1;
                continue;
              }
            }
            if ((*n) % 2 == 0) {
              *n = (*n) / 2;
            } else {
              *n = core::Int::add(core::Int::mul(3, (*n)), 1);
            }
            *caseIndex = 1;
            break;
          default:
            return core::doneResult();
        }
      }
    };
    return core::safe_adapt_generator_fn<int32_t>(convertedCoroutine);
  };
  return async_turns::startedAt<int32_t>(start, fn);
}

static std::shared_ptr<std::vector<int32_t>> take(std::shared_ptr<core::SafeGenerator<int32_t>> const & g, int32_t n) {
  std::shared_ptr<std::vector<int32_t>> taken = core::ListBuilder::make<int32_t>();
  while (core::List::length<int32_t>(taken) < n) {
    std::shared_ptr<core::GeneratorResult<int32_t>> r = core::next(g);
    if (!r->is_done()) {
      core::ListBuilder::add<int32_t>(taken, r->value());
    } else {
      break;
    }
  }
  return core::List::toList<int32_t>(taken);
}

static core::Str shown(std::shared_ptr<std::vector<int32_t>> const & ints) {
  return core::List::join(ints, TEMPER_STR(" "), [](int32_t i) -> core::Str { return std::to_string(i); });
}

std::shared_ptr<Counter> Counter::make() {
  std::shared_ptr<Counter> self = std::make_shared<Counter>();
  self->n = 0;
  return self;
}

void Counter::bump(core::Str const & tag, int32_t times) {
  core::Console::log(temper_globals::console.value, tag + " start");
  {
    int32_t i = 0;
    while (i < times) {
      int32_t before = this->n;
      this->n = core::Int::add(before, 1);
      i = core::Int::add(i, 1);
    }
  }
  core::Console::log(temper_globals::console.value, tag + " done n=" + std::to_string(this->n));
}

int32_t Counter::get_n() {
  return this->n;
}

core::Expected<int32_t, std::shared_ptr<Odd>> halve(int32_t n) {
  global_init_init();
  if (n % 2 != 0) {
    return core::unexpected(Odd::make(n));
  }
  return n / 2;
}

void global_init_init() {
  core::init_once([] {
    temper_globals::console.construct();
    temper_globals::wideSum.construct();
    temper_globals::total.construct();
    temper_globals::c.construct();
    temper_globals::gateA.construct();
    temper_globals::gateB.construct();
    temper_globals::console.value = core::Console::get_console();
    std::shared_ptr<core::SafeGenerator<std::shared_ptr<core::Empty>>> t = async_turns::ticks(2, [](int32_t i) -> void { core::Console::log(temper_globals::console.value, "tick " + std::to_string(i)); });
    core::next(t);
    core::next(t);
    core::next(t);
    std::shared_ptr<std::vector<int32_t>> passed = async_turns::passing(core::List::make<int32_t>(1, 2, 3), [](int32_t i) -> bool { return i != 2; });
    core::Console::log(temper_globals::console.value, "passing " + std::to_string(core::List::length<int32_t>(passed)));
    temper_globals::wideSum.value = [](int32_t a1, int32_t a2, int32_t a3, int32_t a4, int32_t a5, int32_t a6, int32_t a7, int32_t a8, int32_t a9, int32_t a10, int32_t a11, int32_t a12, int32_t a13, int32_t a14, int32_t a15, int32_t a16, int32_t a17) -> int32_t { return core::Int::add(core::Int::add(core::Int::add(core::Int::add(core::Int::add(core::Int::add(core::Int::add(core::Int::add(core::Int::add(core::Int::add(core::Int::add(core::Int::add(core::Int::add(core::Int::add(core::Int::add(core::Int::add(a1, a2), a3), a4), a5), a6), a7), a8), a9), a10), a11), a12), a13), a14), a15), a16), a17); };
    Risky risky = [](int32_t n) -> core::Expected<int32_t, std::shared_ptr<Odd>> { if (n > 0) { return core::Int::mul(n, 2); } else { return core::unexpected(Odd::make(n)); } };
    std::shared_ptr<std::vector<int32_t>> down = async_turns::orderedBy(core::List::make<int32_t>(2, 3, 1), [](int32_t a, int32_t b) -> int32_t { return core::Int::sub(b, a); });
    std::shared_ptr<std::vector<core::Str>> tagged = async_turns::mappedAll<int32_t, core::Str>(core::List::make<int32_t>(1, 2), [](int32_t i) -> core::Str { return "#" + std::to_string(i); });
    int32_t int32 = core::List::length<int32_t>(async_turns::keptOr(core::List::make<int32_t>(1, 2, 3), nullptr));
    int32_t value = core::List::length<int32_t>(async_turns::keptOr(core::List::make<int32_t>(1, 2, 3), above(1)));
    int32_t get = core::List::get<int32_t>(down, 0);
    core::Str string = core::List::get<core::Str>(tagged, 1);
    int32_t value2 = async_turns::guarded(risky, 0);
    int32_t value3 = async_turns::guarded(risky, 4);
    core::Console::log(temper_globals::console.value, "shapes " + std::to_string(int32) + " " + std::to_string(value) + " " + std::to_string(get) + " " + string + " " + std::to_string(value2) + " " + std::to_string(value3) + " " + std::to_string(async_turns::wideApplied(temper_globals::wideSum.value)));
    std::function<core::Expected<bool, core::Never>(int32_t)> big = above(1);
    temper_globals::total.value = 0;
    async_turns::eachOf(async_turns::filteredBy([](std::shared_ptr<std::vector<int32_t>> a, std::function<core::Expected<bool, core::Never>(int32_t)> a2) -> std::shared_ptr<std::vector<int32_t>> { return async_turns::passing(a, std::function<bool(int32_t)>([f = a2](int32_t a0) -> bool { return *f(a0); })); }, big), [](int32_t i) -> void { temper_globals::total.value = core::Int::add(temper_globals::total.value, i); });
    std::shared_ptr<Scaled> scaled = Scaled::make(3, [](int32_t n) -> int32_t { return core::Int::add(n, 1); });
    int32_t value4 = scaled->applied([](int32_t n) -> int32_t { return core::Int::mul(n, 2); });
    core::Console::log(temper_globals::console.value, "plain " + std::to_string(value4) + " " + std::to_string(temper_globals::total.value));
    core::Console::log(temper_globals::console.value, "fibonacci " + async_turns::shown(async_turns::take(fibonacci(), 10)));
    core::Console::log(temper_globals::console.value, "collatz " + async_turns::shown(async_turns::take(collatz(6), 100)));
    std::shared_ptr<core::SafeGenerator<int32_t>> fib = fibonacci();
    async_turns::take(fib, 5);
    core::Console::log(temper_globals::console.value, "then " + async_turns::shown(async_turns::take(fib, 3)));
    temper_globals::c.value = Counter::make();
    temper_globals::gateA.value = core::PromiseBuilderNs::make<int32_t>();
    temper_globals::gateB.value = core::PromiseBuilderNs::make<int32_t>();
    auto fn10 = []() -> std::shared_ptr<core::SafeGenerator<std::shared_ptr<core::Empty>>> {
      std::shared_ptr<int32_t> caseIndex = std::make_shared<int32_t>(0);
      std::shared_ptr<int32_t> k = std::make_shared<int32_t>(0);
      std::shared_ptr<std::shared_ptr<core::Promise<int32_t>>> awaited = std::make_shared<std::shared_ptr<core::Promise<int32_t>>>(nullptr);
      auto convertedCoroutine = [=](std::shared_ptr<core::SafeGenerator<std::shared_ptr<core::Empty>>> generator) -> std::shared_ptr<core::GeneratorResult<std::shared_ptr<core::Empty>>> {
        while (true) {
          int32_t caseIndexLocal = (*caseIndex);
          *caseIndex = -1;
          switch (caseIndexLocal) {
            case 0:
              temper_globals::c.value->bump(TEMPER_STR("A"), 10000);
              *caseIndex = 3;
              break;
            case 1:
              *k = -1;
              *caseIndex = 2;
              break;
            case 2:
              temper_globals::c.value->bump("A" + std::to_string((*k)), 10000);
              return core::doneResult();
            case 3:
              *awaited = core::getpromise(temper_globals::gateA.value);
              *caseIndex = 4;
              core::awake_upon((*awaited), generator);
              return core::ValueResult<std::shared_ptr<core::Empty>>::make(core::empty());
            case 4: {
              auto Result = core::get_promise_result_sync((*awaited));
              if (Result.has_value()) {
                *k = *Result;
              } else {
                *caseIndex = 1;
                continue;
              }
              *caseIndex = 2;
              break;
            }
            default:
              return core::doneResult();
          }
        }
      };
      return core::safe_adapt_generator_fn<std::shared_ptr<core::Empty>>(convertedCoroutine);
    };
    core::async_run(fn10);
    auto fn11 = []() -> std::shared_ptr<core::SafeGenerator<std::shared_ptr<core::Empty>>> {
      std::shared_ptr<int32_t> caseIndex = std::make_shared<int32_t>(0);
      std::shared_ptr<int32_t> k = std::make_shared<int32_t>(0);
      std::shared_ptr<std::shared_ptr<core::Promise<int32_t>>> awaited = std::make_shared<std::shared_ptr<core::Promise<int32_t>>>(nullptr);
      auto convertedCoroutine = [=](std::shared_ptr<core::SafeGenerator<std::shared_ptr<core::Empty>>> generator) -> std::shared_ptr<core::GeneratorResult<std::shared_ptr<core::Empty>>> {
        while (true) {
          int32_t caseIndexLocal = (*caseIndex);
          *caseIndex = -1;
          switch (caseIndexLocal) {
            case 0:
              temper_globals::c.value->bump(TEMPER_STR("B"), 10000);
              *caseIndex = 3;
              break;
            case 1:
              *k = -1;
              *caseIndex = 2;
              break;
            case 2:
              temper_globals::c.value->bump("B" + std::to_string((*k)), 10000);
              return core::doneResult();
            case 3:
              *awaited = core::getpromise(temper_globals::gateB.value);
              *caseIndex = 4;
              core::awake_upon((*awaited), generator);
              return core::ValueResult<std::shared_ptr<core::Empty>>::make(core::empty());
            case 4: {
              auto Result2 = core::get_promise_result_sync((*awaited));
              if (Result2.has_value()) {
                *k = *Result2;
              } else {
                *caseIndex = 1;
                continue;
              }
              *caseIndex = 2;
              break;
            }
            default:
              return core::doneResult();
          }
        }
      };
      return core::safe_adapt_generator_fn<std::shared_ptr<core::Empty>>(convertedCoroutine);
    };
    core::async_run(fn11);
    auto fn12 = []() -> std::shared_ptr<core::SafeGenerator<std::shared_ptr<core::Empty>>> {
      std::shared_ptr<int32_t> caseIndex = std::make_shared<int32_t>(0);
      auto convertedCoroutine = [=](std::shared_ptr<core::SafeGenerator<std::shared_ptr<core::Empty>>>) -> std::shared_ptr<core::GeneratorResult<std::shared_ptr<core::Empty>>> {
        int32_t caseIndexLocal = (*caseIndex);
        *caseIndex = -1;
        switch (caseIndexLocal) {
          case 0:
            core::Console::log(temper_globals::console.value, TEMPER_STR("opener: calling complete"));
            core::complete(temper_globals::gateA.value, 1);
            core::complete(temper_globals::gateB.value, 2);
            core::Console::log(temper_globals::console.value, TEMPER_STR("opener: complete returned"));
            return core::doneResult();
          default:
            return core::doneResult();
        }
      };
      return core::safe_adapt_generator_fn<std::shared_ptr<core::Empty>>(convertedCoroutine);
    };
    core::async_run(fn12);
  });
}

}  // namespace async_turns
