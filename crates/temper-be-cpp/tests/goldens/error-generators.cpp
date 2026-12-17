// init.hpp
#pragma once

#include <temper-core/str.hpp>
#include <temper-core/failure.hpp>
#include <cstdint>
#include <memory>

namespace error_generators {

// Runs the module's top level, once. Exported functions, constructors,
// static functions, and accessors run it first, so calling it is
// optional.
void global_init_init();

struct ErrorGeneratorsError;
struct TooBig;
struct Late;

struct ErrorGeneratorsError : public virtual temper::core::Failure {};

struct TooBig : public virtual ErrorGeneratorsError {
  int32_t n;
  static std::shared_ptr<TooBig> make(int32_t n);
  temper::core::Str get_message() const override;
  int32_t get_n() const;
};

struct Late : public virtual ErrorGeneratorsError {
  static std::shared_ptr<Late> make();
  temper::core::Str get_message() const override;
};

}  // namespace error_generators

// init.cpp
#include <error-generators/init.hpp>

#include <temper-core/base_types.hpp>
#include <temper-core/list.hpp>
#include <temper-core/module_init.hpp>
#include <temper-core/casting.hpp>
#include <temper-core/int.hpp>
#include <temper-core/console.hpp>
#include <temper-core/list_builder.hpp>
#include <temper-core/generator.hpp>
#include <temper-core/promise.hpp>
#include <temper-core/expected.hpp>
#include <functional>
#include <string>
#include <vector>

namespace error_generators {

namespace core = temper::core;

namespace temper_globals {

static core::GlobalSlot<std::shared_ptr<core::Console::Type>> console;
static core::GlobalSlot<std::shared_ptr<core::PromiseBuilder<int32_t>>> ready;

}  // namespace temper_globals

std::shared_ptr<TooBig> TooBig::make(int32_t n) {
  std::shared_ptr<TooBig> self = std::make_shared<TooBig>();
  self->n = n;
  return self;
}

core::Str TooBig::get_message() const {
  return "too big (n: " + std::to_string(this->n) + ")";
}

int32_t TooBig::get_n() const {
  return this->n;
}

template <class T>
static std::shared_ptr<core::Generator<T>> generated(std::function<core::Expected<std::shared_ptr<core::Generator<T>>, core::Never>()> const & make_) {
  return *make_();
}

template <class T>
static std::shared_ptr<core::SafeGenerator<T>> safely(std::function<core::Expected<std::shared_ptr<core::SafeGenerator<T>>, core::Never>()> const & make_) {
  return *make_();
}

static core::Str why(std::shared_ptr<core::Failure> const & e) {
  core::Str mine = dynamic_cast<TooBig const *>(e.get()) != nullptr ? core::Str("too big " + std::to_string(core::checked_cast<TooBig>(e)->n)) : e->get_message();
  std::shared_ptr<core::Failure> cause = e->get_cause();
  if (cause == nullptr) {
    return mine;
  } else {
    return mine + ": " + error_generators::why(cause);
  }
}

static core::Str take(std::shared_ptr<core::Generator<int32_t>> const & g, int32_t n) {
  std::shared_ptr<std::vector<core::Str>> taken = core::ListBuilder::make<core::Str>();
  while (core::List::length<core::Str>(taken) < n) {
    std::shared_ptr<core::GeneratorResult<int32_t>> r;
    bool failed = false;
    std::shared_ptr<core::BrokenGenerator> caught = nullptr;
    std::shared_ptr<core::GeneratorResult<int32_t>> held = nullptr;
    auto Result = core::next(g);
    if (Result.has_value()) {
      held = *Result;
    } else {
      std::shared_ptr<core::BrokenGenerator> failure = Result.error();
      caught = failure;
      failed = true;
    }
    if (failed) {
      std::shared_ptr<core::BrokenGenerator> e = caught;
      core::Str listedJoin = core::List::join(taken, TEMPER_STR(" "), [](core::Str s) -> core::Str { return s; });
      return listedJoin + " " + error_generators::why(core::to_base<core::Failure>(e));
    } else {
      r = held;
    }
    if (!r->is_done()) {
      core::ListBuilder::add<core::Str>(taken, std::to_string(r->value()));
    } else {
      core::ListBuilder::add<core::Str>(taken, TEMPER_STR("done"));
      break;
    }
  }
  return core::List::join(taken, TEMPER_STR(" "), [](core::Str s2) -> core::Str { return s2; });
}

static std::shared_ptr<core::Generator<int32_t>> upTo(int32_t limit) {
  auto fn = [=]() -> core::Expected<std::shared_ptr<core::Generator<int32_t>>, core::Never> {
    std::shared_ptr<int32_t> caseIndex = std::make_shared<int32_t>(0);
    std::shared_ptr<int32_t> i = std::make_shared<int32_t>(0);
    std::shared_ptr<std::shared_ptr<TooBig>> caught = std::make_shared<std::shared_ptr<TooBig>>(nullptr);
    auto convertedCoroutine = [=](std::shared_ptr<core::Generator<int32_t>>) -> core::Expected<std::shared_ptr<core::GeneratorResult<int32_t>>, std::shared_ptr<core::BrokenGenerator>> {
      while (true) {
        int32_t caseIndexLocal = (*caseIndex);
        *caseIndex = -1;
        switch (caseIndexLocal) {
          case 0:
            *i = 1;
            *caseIndex = 2;
            break;
          case 1: {
            std::shared_ptr<core::BrokenGenerator> brokenGenerator = core::BrokenGenerator::make();
            return core::unexpected(core::with_cause(brokenGenerator, (*caught)));
          }
          case 2: {
            auto result = [&]() -> core::Expected<void, std::shared_ptr<TooBig>> {
              if ((*i) > limit) {
                return core::unexpected(TooBig::make((*i)));
              }
              return {};
            }();
            if (!result.has_value()) {
              std::shared_ptr<TooBig> failure = result.error();
              *caught = failure;
              *caseIndex = 1;
              continue;
            }
            *caseIndex = 3;
            return core::ValueResult<int32_t>::make((*i));
          }
          case 3:
            *i = core::Int::add((*i), 1);
            *caseIndex = 2;
            break;
          default:
            return core::doneResult();
        }
      }
    };
    return core::adapt_generator_fn<int32_t>(convertedCoroutine);
  };
  return error_generators::generated<int32_t>(fn);
}

static core::Expected<int32_t, std::shared_ptr<TooBig>> checked(int32_t n, int32_t limit) {
  if (n > limit) {
    return core::unexpected(TooBig::make(n));
  }
  return n;
}

static std::shared_ptr<core::Generator<int32_t>> squares(int32_t limit) {
  auto fn = [=]() -> core::Expected<std::shared_ptr<core::Generator<int32_t>>, core::Never> {
    std::shared_ptr<int32_t> caseIndex = std::make_shared<int32_t>(0);
    std::shared_ptr<int32_t> i = std::make_shared<int32_t>(0);
    std::shared_ptr<std::shared_ptr<TooBig>> caught = std::make_shared<std::shared_ptr<TooBig>>(nullptr);
    std::shared_ptr<int32_t> t = std::make_shared<int32_t>(0);
    auto convertedCoroutine = [=](std::shared_ptr<core::Generator<int32_t>>) -> core::Expected<std::shared_ptr<core::GeneratorResult<int32_t>>, std::shared_ptr<core::BrokenGenerator>> {
      while (true) {
        int32_t caseIndexLocal = (*caseIndex);
        *caseIndex = -1;
        switch (caseIndexLocal) {
          case 0: {
            *caseIndex = 2;
            int32_t value;
            auto checkedResult = checked(50, limit);
            if (checkedResult.has_value()) {
              value = *checkedResult;
            } else {
              value = 0;
            }
            return core::ValueResult<int32_t>::make(value);
          }
          case 1: {
            std::shared_ptr<core::BrokenGenerator> brokenGenerator = core::BrokenGenerator::make();
            return core::unexpected(core::with_cause(brokenGenerator, (*caught)));
          }
          case 2:
            *i = 1;
            *caseIndex = 3;
            break;
          case 3: {
            auto checkedResult2 = checked(core::Int::mul((*i), (*i)), limit);
            if (checkedResult2.has_value()) {
              *t = *checkedResult2;
            } else {
              std::shared_ptr<TooBig> failure = checkedResult2.error();
              *caught = failure;
              *caseIndex = 1;
              continue;
            }
            *caseIndex = 4;
            return core::ValueResult<int32_t>::make((*t));
          }
          case 4:
            *i = core::Int::add((*i), 1);
            *caseIndex = 3;
            break;
          default:
            return core::doneResult();
        }
      }
    };
    return core::adapt_generator_fn<int32_t>(convertedCoroutine);
  };
  return error_generators::generated<int32_t>(fn);
}

static std::shared_ptr<core::SafeGenerator<int32_t>> count(int32_t n) {
  auto fn = [=]() -> core::Expected<std::shared_ptr<core::SafeGenerator<int32_t>>, core::Never> {
    std::shared_ptr<int32_t> caseIndex = std::make_shared<int32_t>(0);
    std::shared_ptr<int32_t> i = std::make_shared<int32_t>(0);
    auto convertedCoroutine = [=](std::shared_ptr<core::SafeGenerator<int32_t>>) -> std::shared_ptr<core::GeneratorResult<int32_t>> {
      while (true) {
        int32_t caseIndexLocal = (*caseIndex);
        *caseIndex = -1;
        switch (caseIndexLocal) {
          case 0:
            *i = 1;
            *caseIndex = 1;
            break;
          case 1:
            if ((*i) <= n) {
              *caseIndex = 2;
            } else {
              *caseIndex = -1;
            }
            break;
          case 2:
            *caseIndex = 3;
            return core::ValueResult<int32_t>::make((*i));
          case 3:
            *i = core::Int::add((*i), 1);
            *caseIndex = 1;
            break;
          default:
            return core::doneResult();
        }
      }
    };
    return core::safe_adapt_generator_fn<int32_t>(convertedCoroutine);
  };
  return error_generators::safely<int32_t>(fn);
}

static core::Str shown(std::shared_ptr<core::GeneratorResult<int32_t>> const & r) {
  if (!r->is_done()) {
    return std::to_string(r->value());
  } else {
    return TEMPER_STR("done");
  }
}

static core::Str firstTwo(std::shared_ptr<core::SafeGenerator<int32_t>> const & g) {
  core::Str a = error_generators::shown(core::next(g));
  core::Str b;
  auto Result = core::next(core::generator_of(g));
  if (Result.has_value()) {
    b = error_generators::shown(*Result);
  } else {
    b = TEMPER_STR("failed");
  }
  return a + " " + b;
}

static std::shared_ptr<core::Generator<int32_t>> doubled(std::shared_ptr<core::Generator<int32_t>> const & inner) {
  auto fn = [=]() -> core::Expected<std::shared_ptr<core::Generator<int32_t>>, core::Never> {
    std::shared_ptr<int32_t> caseIndex = std::make_shared<int32_t>(0);
    std::shared_ptr<std::shared_ptr<core::GeneratorResult<int32_t>>> r = std::make_shared<std::shared_ptr<core::GeneratorResult<int32_t>>>(nullptr);
    std::shared_ptr<std::shared_ptr<core::BrokenGenerator>> caught = std::make_shared<std::shared_ptr<core::BrokenGenerator>>(nullptr);
    auto convertedCoroutine = [=](std::shared_ptr<core::Generator<int32_t>>) -> core::Expected<std::shared_ptr<core::GeneratorResult<int32_t>>, std::shared_ptr<core::BrokenGenerator>> {
      while (true) {
        int32_t caseIndexLocal = (*caseIndex);
        *caseIndex = -1;
        switch (caseIndexLocal) {
          case 0:
            *caseIndex = 2;
            break;
          case 1: {
            std::shared_ptr<core::BrokenGenerator> brokenGenerator = core::BrokenGenerator::make();
            return core::unexpected(core::with_cause(brokenGenerator, (*caught)));
          }
          case 2: {
            auto Result = core::next(inner);
            if (Result.has_value()) {
              *r = *Result;
              if (!(*r)->is_done()) {
                *caseIndex = 3;
              } else {
                *caseIndex = -1;
              }
            } else {
              std::shared_ptr<core::BrokenGenerator> failure = Result.error();
              *caught = failure;
              *caseIndex = 1;
              continue;
            }
            break;
          }
          case 3:
            *caseIndex = 2;
            return core::ValueResult<int32_t>::make(core::Int::mul((*r)->value(), 2));
          default:
            return core::doneResult();
        }
      }
    };
    return core::adapt_generator_fn<int32_t>(convertedCoroutine);
  };
  return error_generators::generated<int32_t>(fn);
}

std::shared_ptr<Late> Late::make() {
  std::shared_ptr<Late> self = std::make_shared<Late>();
  return self;
}

core::Str Late::get_message() const {
  return TEMPER_STR("late");
}

static core::Expected<int32_t, std::shared_ptr<TooBig>> tooBig(int32_t n) {
  return core::unexpected(TooBig::make(n));
}

void global_init_init() {
  core::init_once([] {
    temper_globals::console.construct();
    temper_globals::ready.construct();
    temper_globals::console.value = core::Console::get_console();
    core::Console::log(temper_globals::console.value, error_generators::take(upTo(3), 9));
    std::shared_ptr<core::Generator<int32_t>> one = upTo(1);
    core::Console::log(temper_globals::console.value, error_generators::take(one, 9));
    core::Console::log(temper_globals::console.value, error_generators::take(one, 9));
    core::Console::log(temper_globals::console.value, error_generators::take(squares(10), 9));
    core::Console::log(temper_globals::console.value, error_generators::take(core::generator_of(count(2)), 9));
    auto fn = []() -> core::Expected<std::shared_ptr<core::Generator<int32_t>>, core::Never> {
      std::shared_ptr<int32_t> caseIndex = std::make_shared<int32_t>(0);
      auto convertedCoroutine = [=](std::shared_ptr<core::Generator<int32_t>>) -> core::Expected<std::shared_ptr<core::GeneratorResult<int32_t>>, std::shared_ptr<core::BrokenGenerator>> {
        int32_t caseIndexLocal = (*caseIndex);
        *caseIndex = -1;
        switch (caseIndexLocal) {
          case 0:
            *caseIndex = -1;
            return core::ValueResult<int32_t>::make(5);
          default:
            return core::doneResult();
        }
      };
      return core::adapt_generator_fn<int32_t>(convertedCoroutine);
    };
    core::Console::log(temper_globals::console.value, error_generators::take(error_generators::generated<int32_t>(fn), 9));
    core::Console::log(temper_globals::console.value, error_generators::firstTwo(count(1)));
    core::Console::log(temper_globals::console.value, error_generators::take(error_generators::doubled(upTo(2)), 9));
    core::Console::log(temper_globals::console.value, error_generators::take(error_generators::doubled(core::generator_of(count(2))), 9));
    temper_globals::ready.value = core::PromiseBuilderNs::make<int32_t>();
    auto fn2 = []() -> std::shared_ptr<core::SafeGenerator<std::shared_ptr<core::Empty>>> {
      std::shared_ptr<int32_t> caseIndex = std::make_shared<int32_t>(0);
      std::shared_ptr<std::shared_ptr<Late>> e2 = std::make_shared<std::shared_ptr<Late>>(nullptr);
      std::shared_ptr<std::shared_ptr<TooBig>> e = std::make_shared<std::shared_ptr<TooBig>>(nullptr);
      std::shared_ptr<std::shared_ptr<core::Promise<int32_t>>> awaited = std::make_shared<std::shared_ptr<core::Promise<int32_t>>>(nullptr);
      auto convertedCoroutine = [=](std::shared_ptr<core::SafeGenerator<std::shared_ptr<core::Empty>>> generator) -> std::shared_ptr<core::GeneratorResult<std::shared_ptr<core::Empty>>> {
        while (true) {
          int32_t caseIndexLocal = (*caseIndex);
          *caseIndex = -1;
          switch (caseIndexLocal) {
            case 0: {
              auto tooBigResult = tooBig(16);
              if (!tooBigResult.has_value()) {
                std::shared_ptr<TooBig> failure = tooBigResult.error();
                *e = failure;
                *caseIndex = 2;
                continue;
              }
              *caseIndex = -1;
              break;
            }
            case 1:
              core::Console::log(temper_globals::console.value, "awaited: " + error_generators::why(core::to_base<core::Failure>((*e2))));
              *caseIndex = -1;
              break;
            case 2:
              *awaited = core::getpromise(temper_globals::ready.value);
              *caseIndex = 4;
              core::awake_upon((*awaited), generator);
              return core::ValueResult<std::shared_ptr<core::Empty>>::make(core::empty());
            case 3: {
              auto result = [&]() -> core::Expected<void, std::shared_ptr<Late>> {
                return core::unexpected(core::with_cause(Late::make(), (*e)));
              }();
              if (!result.has_value()) {
                std::shared_ptr<Late> failure = result.error();
                *e2 = failure;
                *caseIndex = 1;
                continue;
              }
              break;
            }
            case 4: {
              auto Result = core::get_promise_result_sync((*awaited));
              if (!Result.has_value()) {
                *caseIndex = 3;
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
      return core::safe_adapt_generator_fn<std::shared_ptr<core::Empty>>(convertedCoroutine);
    };
    core::async_run(fn2);
    core::complete(temper_globals::ready.value, 1);
  });
}

}  // namespace error_generators
