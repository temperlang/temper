// init.hpp
#pragma once

#include <temper-core/nullable_param.hpp>
#include <temper-core/str.hpp>
#include <temper-core/expected.hpp>
#include <temper-core/failure.hpp>
#include <cstdint>
#include <memory>

namespace error_causes {

// Runs the module's top level, once. Exported functions, constructors,
// static functions, and accessors run it first, so calling it is
// optional.
void global_init_init();

struct ErrorCausesError;
struct NotFound;
struct Wrapped;
struct Retry;
struct First;
struct Second;

struct ErrorCausesError : public virtual temper::core::Failure {};

struct NotFound : public virtual ErrorCausesError {
  temper::core::Str key;
  static std::shared_ptr<NotFound> make(temper::core::Str const & key);
  temper::core::Str get_message() const override;
  temper::core::Str get_key() const;
};

struct Wrapped : public virtual ErrorCausesError {
  temper::core::Str label;
  std::shared_ptr<Wrapped> first;
  static std::shared_ptr<Wrapped> make(temper::core::Str const & label, std::shared_ptr<Wrapped> const & first);
  temper::core::Str get_message() const override;
  temper::core::Str get_label() const;
  std::shared_ptr<Wrapped> get_first() const;
};

struct Retry : public virtual ErrorCausesError {
  temper::core::Str reason;
  int32_t tries;
  static std::shared_ptr<Retry> make(temper::core::Str const & cause, temper::core::NullableParam<int32_t> tries);
  static std::shared_ptr<Retry> make(temper::core::Str const & cause);
  temper::core::Str get_message() const override;
  temper::core::Str get_reason() const;
  int32_t get_tries() const;
};

struct First : public virtual ErrorCausesError {
  int32_t n;
  static std::shared_ptr<First> make(int32_t n);
  temper::core::Str get_message() const override;
  int32_t get_n() const;
};

struct Second : public virtual ErrorCausesError {
  static std::shared_ptr<Second> make();
  temper::core::Str get_message() const override;
};

temper::core::Expected<int32_t, std::shared_ptr<NotFound>> lookup(temper::core::Str const & key);
temper::core::Expected<int32_t, std::shared_ptr<Wrapped>> wrapLookup(temper::core::Str const & name);
temper::core::Expected<int32_t, std::shared_ptr<Retry>> retried(temper::core::Str const & name, int32_t n);

}  // namespace error_causes

// init.cpp
#include <error-causes/init.hpp>

#include <temper-core/base_types.hpp>
#include <temper-core/list.hpp>
#include <temper-core/module_init.hpp>
#include <temper-core/casting.hpp>
#include <temper-core/int.hpp>
#include <temper-core/console.hpp>
#include <temper-core/generator.hpp>
#include <functional>
#include <string>
#include <vector>

namespace error_causes {

namespace core = temper::core;

namespace temper_globals {

static core::GlobalSlot<std::shared_ptr<core::Console::Type>> console;
static core::GlobalSlot<std::shared_ptr<First>> kept;
static core::GlobalSlot<std::shared_ptr<First>> fresh;

}  // namespace temper_globals

std::shared_ptr<NotFound> NotFound::make(core::Str const & key) {
  global_init_init();
  std::shared_ptr<NotFound> self = std::make_shared<NotFound>();
  self->key = key;
  return self;
}

core::Str NotFound::get_message() const {
  return "not found (key: " + this->key + ")";
}

core::Str NotFound::get_key() const {
  return this->key;
}

core::Expected<int32_t, std::shared_ptr<NotFound>> lookup(core::Str const & key) {
  global_init_init();
  if (key == TEMPER_STR("a")) {
    return 1;
  }
  return core::unexpected(NotFound::make(key));
}

std::shared_ptr<Wrapped> Wrapped::make(core::Str const & label, std::shared_ptr<Wrapped> const & first) {
  global_init_init();
  std::shared_ptr<Wrapped> self = std::make_shared<Wrapped>();
  self->label = label;
  self->first = first;
  return self;
}

core::Str Wrapped::get_message() const {
  return "wrapped (label: " + this->label + ", first: " + (this->first == nullptr ? TEMPER_STR("null") : TEMPER_STR("Wrapped")) + ")";
}

core::Str Wrapped::get_label() const {
  return this->label;
}

std::shared_ptr<Wrapped> Wrapped::get_first() const {
  return this->first;
}

core::Expected<int32_t, std::shared_ptr<Wrapped>> wrapLookup(core::Str const & name) {
  global_init_init();
  auto lookupResult = error_causes::lookup(name);
  if (lookupResult.has_value()) {
    return *lookupResult;
  } else {
    std::shared_ptr<NotFound> failure = lookupResult.error();
    return core::unexpected(core::with_cause(Wrapped::make(TEMPER_STR("outer"), Wrapped::make(TEMPER_STR("inner"), nullptr)), failure));
  }
}

std::shared_ptr<Retry> Retry::make(core::Str const & cause, core::NullableParam<int32_t> tries) {
  global_init_init();
  std::shared_ptr<Retry> self = std::make_shared<Retry>();
  int32_t tries2 = tries == nullptr ? 1 : tries.value;
  self->reason = "retry " + cause;
  self->tries = tries2;
  return self;
}

std::shared_ptr<Retry> Retry::make(core::Str const & cause) {
  return make(cause, nullptr);
}

core::Str Retry::get_message() const {
  return "retry (reason: " + this->reason + ", tries: " + std::to_string(this->tries) + ")";
}

core::Str Retry::get_reason() const {
  return this->reason;
}

int32_t Retry::get_tries() const {
  return this->tries;
}

core::Expected<int32_t, std::shared_ptr<Retry>> retried(core::Str const & name, int32_t n) {
  global_init_init();
  auto lookupResult = error_causes::lookup(name);
  if (lookupResult.has_value()) {
    return *lookupResult;
  } else {
    std::shared_ptr<NotFound> failure = lookupResult.error();
    if (n > 1) {
      return core::unexpected(core::with_cause(Retry::make(name, n), failure));
    }
    return core::unexpected(core::with_cause(Retry::make(name), failure));
  }
}

static core::Str firstCause(core::Str const & name) {
  auto wrapLookupResult = error_causes::wrapLookup(name);
  if (wrapLookupResult.has_value()) {
    return std::to_string(*wrapLookupResult);
  } else {
    std::shared_ptr<Wrapped> e = wrapLookupResult.error();
    std::shared_ptr<Wrapped> first = e->first;
    core::Str inner = first != nullptr && first->get_cause() == nullptr ? TEMPER_STR("none") : TEMPER_STR("some");
    core::Str value = e->label + " ";
    std::shared_ptr<core::Failure> subject2 = e->get_cause();
    core::NullableParam<core::Str> subject = subject2 == nullptr ? nullptr : core::NullableParam<core::Str>(subject2->get_message());
    core::Str string = value + (subject == nullptr ? TEMPER_STR("none") : subject.value) + ", ";
    core::NullableParam<core::Str> subject3 = first == nullptr ? nullptr : core::NullableParam<core::Str>(first->label);
    return string + (subject3 == nullptr ? TEMPER_STR("-") : subject3.value) + " " + inner;
  }
}

static core::Str retryCause(core::Str const & name, int32_t n) {
  auto retriedResult = error_causes::retried(name, n);
  if (retriedResult.has_value()) {
    return std::to_string(*retriedResult);
  } else {
    std::shared_ptr<Retry> e = retriedResult.error();
    core::Str string = e->reason + " " + std::to_string(e->tries) + " ";
    std::shared_ptr<core::Failure> subject2 = e->get_cause();
    core::NullableParam<core::Str> subject = subject2 == nullptr ? nullptr : core::NullableParam<core::Str>(subject2->get_message());
    return string + (subject == nullptr ? TEMPER_STR("none") : subject.value);
  }
}

std::shared_ptr<First> First::make(int32_t n) {
  std::shared_ptr<First> self = std::make_shared<First>();
  self->n = n;
  return self;
}

core::Str First::get_message() const {
  return "first (n: " + std::to_string(this->n) + ")";
}

int32_t First::get_n() const {
  return this->n;
}

std::shared_ptr<Second> Second::make() {
  std::shared_ptr<Second> self = std::make_shared<Second>();
  return self;
}

core::Str Second::get_message() const {
  return TEMPER_STR("second");
}

static core::Expected<int32_t, std::shared_ptr<First>> first(int32_t n) {
  return core::unexpected(First::make(n));
}

static core::Expected<int32_t, std::shared_ptr<Second>> second() {
  return core::unexpected(Second::make());
}

static core::Expected<int32_t, std::shared_ptr<First>> again() {
  auto firstResult = first(1);
  if (firstResult.has_value()) {
    return *firstResult;
  } else {
    std::shared_ptr<First> e = firstResult.error();
    return core::unexpected(e);
  }
}

static core::Expected<int32_t, std::shared_ptr<ErrorCausesError>> wrapped() {
  auto firstResult = first(2);
  if (firstResult.has_value()) {
    return *firstResult;
  } else {
    std::shared_ptr<First> e = firstResult.error();
    return core::unexpected(core::with_cause(Second::make(), e));
  }
}

static core::Expected<int32_t, std::shared_ptr<Second>> called() {
  auto firstResult = first(3);
  if (firstResult.has_value()) {
    return *firstResult;
  } else {
    return second();
  }
}

static core::Expected<int32_t, std::shared_ptr<ErrorCausesError>> twice() {
  auto wrappedResult = wrapped();
  if (wrappedResult.has_value()) {
    return *wrappedResult;
  } else {
    std::shared_ptr<ErrorCausesError> e = wrappedResult.error();
    return core::unexpected(e);
  }
}

static core::Expected<int32_t, std::shared_ptr<ErrorCausesError>> rewrapped() {
  auto wrappedResult = wrapped();
  if (wrappedResult.has_value()) {
    return *wrappedResult;
  } else {
    std::shared_ptr<ErrorCausesError> e = wrappedResult.error();
    return core::unexpected(core::with_cause(First::make(4), e));
  }
}

static core::Expected<int32_t, std::shared_ptr<First>> thrownBefore() {
  auto firstResult = first(6);
  if (firstResult.has_value()) {
    return *firstResult;
  } else {
    return core::unexpected(temper_globals::kept.value);
  }
}

static core::Expected<int32_t, std::shared_ptr<First>> madeBefore(int32_t n) {
  auto firstResult = first(n);
  if (firstResult.has_value()) {
    return *firstResult;
  } else {
    return core::unexpected(temper_globals::fresh.value);
  }
}

static core::Str chain(std::shared_ptr<core::Failure> const & e) {
  std::shared_ptr<core::Failure> c = e->get_cause();
  if (c == nullptr) {
    return e->get_message();
  } else {
    core::Str value2 = e->get_message();
    return value2 + " <- " + error_causes::chain(c);
  }
}

static int32_t report(core::Str const & name, std::shared_ptr<core::Failure> const & e) {
  core::Console::log(temper_globals::console.value, name + ": " + error_causes::chain(e));
  return 0;
}

static core::Expected<int32_t, std::shared_ptr<ErrorCausesError>> looped(std::shared_ptr<std::vector<int32_t>> const & ns) {
  auto firstResult = first(10);
  if (firstResult.has_value()) {
    return *firstResult;
  } else {
    std::shared_ptr<First> e = firstResult.error();
    {
      int32_t length = core::List::length<int32_t>(ns);
      int32_t i = 0;
      while (i < length) {
        int32_t n = core::List::get<int32_t>(ns, i);
        i = core::Int::add(i, 1);
        if (n > 12) {
          return core::unexpected(core::with_cause(First::make(n), e));
        }
      }
    }
    return 0;
  }
}

static core::Expected<int32_t, std::shared_ptr<ErrorCausesError>> nested() {
  auto firstResult = first(11);
  if (firstResult.has_value()) {
    return *firstResult;
  } else {
    auto secondResult = second();
    if (secondResult.has_value()) {
      return *secondResult;
    } else {
      std::shared_ptr<Second> f = secondResult.error();
      return core::unexpected(core::with_cause(First::make(12), f));
    }
  }
}

static core::Expected<int32_t, std::shared_ptr<ErrorCausesError>> after() {
  auto firstResult = first(13);
  if (firstResult.has_value()) {
    return *firstResult;
  } else {
    std::shared_ptr<First> e = firstResult.error();
    auto secondResult = second();
    return core::unexpected(core::with_cause(Second::make(), e));
  }
}

static core::Expected<int32_t, std::shared_ptr<Second>> calling(std::function<core::Expected<int32_t, std::shared_ptr<Second>>()> const & f) {
  return f();
}

static core::Expected<int32_t, std::shared_ptr<ErrorCausesError>> literal() {
  auto firstResult = first(14);
  if (firstResult.has_value()) {
    return *firstResult;
  } else {
    auto callingResult = error_causes::calling([]() -> core::Expected<int32_t, std::shared_ptr<Second>> { return core::unexpected(Second::make()); });
    if (!callingResult.has_value()) {
      return core::unexpected(callingResult.error());
    }
    return *callingResult;
  }
}

static std::shared_ptr<core::SafeGenerator<int32_t>> made(std::function<core::Expected<std::shared_ptr<core::SafeGenerator<int32_t>>, core::Never>()> const & make_) {
  return *make_();
}

void global_init_init() {
  core::init_once([] {
    temper_globals::console.construct();
    temper_globals::kept.construct();
    temper_globals::fresh.construct();
    temper_globals::console.value = core::Console::get_console();
    core::Console::log(temper_globals::console.value, error_causes::firstCause(TEMPER_STR("x")));
    core::Str value2 = error_causes::retryCause(TEMPER_STR("y"), 1);
    core::Console::log(temper_globals::console.value, value2 + "; " + error_causes::retryCause(TEMPER_STR("z"), 3));
    temper_globals::kept.value = First::make(0);
    auto firstResult = first(5);
    if (!firstResult.has_value()) {
      std::shared_ptr<First> e = firstResult.error();
      temper_globals::kept.value = e;
    }
    temper_globals::fresh.value = First::make(7);
    auto againResult = again();
    if (!againResult.has_value()) {
      std::shared_ptr<First> e2 = againResult.error();
      error_causes::report(TEMPER_STR("again"), core::to_base<core::Failure>(e2));
    }
    auto wrappedResult = wrapped();
    if (!wrappedResult.has_value()) {
      std::shared_ptr<ErrorCausesError> e3 = wrappedResult.error();
      error_causes::report(TEMPER_STR("wrapped"), core::to_base<core::Failure>(e3));
    }
    auto calledResult = called();
    if (!calledResult.has_value()) {
      std::shared_ptr<Second> e4 = calledResult.error();
      error_causes::report(TEMPER_STR("called"), core::to_base<core::Failure>(e4));
    }
    auto twiceResult = twice();
    if (!twiceResult.has_value()) {
      std::shared_ptr<ErrorCausesError> e5 = twiceResult.error();
      error_causes::report(TEMPER_STR("twice"), core::to_base<core::Failure>(e5));
    }
    auto rewrappedResult = rewrapped();
    if (!rewrappedResult.has_value()) {
      std::shared_ptr<ErrorCausesError> e6 = rewrappedResult.error();
      error_causes::report(TEMPER_STR("rewrapped"), core::to_base<core::Failure>(e6));
    }
    auto thrownBeforeResult = thrownBefore();
    if (!thrownBeforeResult.has_value()) {
      std::shared_ptr<First> e7 = thrownBeforeResult.error();
      error_causes::report(TEMPER_STR("thrown before"), core::to_base<core::Failure>(e7));
    }
    auto madeBeforeResult = madeBefore(8);
    if (!madeBeforeResult.has_value()) {
      std::shared_ptr<First> e8 = madeBeforeResult.error();
      error_causes::report(TEMPER_STR("made before"), core::to_base<core::Failure>(e8));
    }
    auto madeBeforeResult2 = madeBefore(9);
    if (!madeBeforeResult2.has_value()) {
      std::shared_ptr<First> e9 = madeBeforeResult2.error();
      error_causes::report(TEMPER_STR("made before"), core::to_base<core::Failure>(e9));
    }
    auto loopedResult = error_causes::looped(core::List::make<int32_t>(15));
    if (!loopedResult.has_value()) {
      std::shared_ptr<ErrorCausesError> e10 = loopedResult.error();
      error_causes::report(TEMPER_STR("looped"), core::to_base<core::Failure>(e10));
    }
    auto nestedResult = nested();
    if (!nestedResult.has_value()) {
      std::shared_ptr<ErrorCausesError> e11 = nestedResult.error();
      error_causes::report(TEMPER_STR("nested"), core::to_base<core::Failure>(e11));
    }
    auto afterResult = after();
    if (!afterResult.has_value()) {
      std::shared_ptr<ErrorCausesError> e12 = afterResult.error();
      error_causes::report(TEMPER_STR("after"), core::to_base<core::Failure>(e12));
    }
    auto literalResult = literal();
    if (!literalResult.has_value()) {
      std::shared_ptr<ErrorCausesError> e13 = literalResult.error();
      error_causes::report(TEMPER_STR("literal"), core::to_base<core::Failure>(e13));
    }
    auto fn = []() -> core::Expected<std::shared_ptr<core::SafeGenerator<int32_t>>, core::Never> {
      std::shared_ptr<int32_t> caseIndex = std::make_shared<int32_t>(0);
      std::shared_ptr<std::shared_ptr<Second>> e15 = std::make_shared<std::shared_ptr<Second>>(nullptr);
      std::shared_ptr<std::shared_ptr<First>> e14 = std::make_shared<std::shared_ptr<First>>(nullptr);
      auto convertedCoroutine = [=](std::shared_ptr<core::SafeGenerator<int32_t>>) -> std::shared_ptr<core::GeneratorResult<int32_t>> {
        while (true) {
          int32_t caseIndexLocal = (*caseIndex);
          *caseIndex = -1;
          switch (caseIndexLocal) {
            case 0: {
              auto firstResult2 = first(17);
              if (!firstResult2.has_value()) {
                std::shared_ptr<First> failure = firstResult2.error();
                *e14 = failure;
                *caseIndex = 2;
                continue;
              }
              *caseIndex = -1;
              break;
            }
            case 1:
              error_causes::report(TEMPER_STR("yielded"), core::to_base<core::Failure>((*e15)));
              *caseIndex = -1;
              break;
            case 2:
              *caseIndex = 3;
              return core::ValueResult<int32_t>::make(1);
            case 3: {
              auto result = [&]() -> core::Expected<void, std::shared_ptr<Second>> {
                return core::unexpected(core::with_cause(Second::make(), (*e14)));
              }();
              if (!result.has_value()) {
                std::shared_ptr<Second> failure = result.error();
                *e15 = failure;
                *caseIndex = 1;
                continue;
              }
              break;
            }
            default:
              return core::doneResult();
          }
        }
      };
      return core::safe_adapt_generator_fn<int32_t>(convertedCoroutine);
    };
    std::shared_ptr<core::SafeGenerator<int32_t>> g = error_causes::made(fn);
    core::next(g);
    core::next(g);
  });
}

}  // namespace error_causes
