// init.hpp
#pragma once

#include <temper-core/str.hpp>
#include <temper-core/expected.hpp>
#include <temper-core/failure.hpp>
#include <cstdint>
#include <memory>
#include <vector>

namespace error_jumps {

// Runs the module's top level, once. Exported functions, constructors,
// static functions, and accessors run it first, so calling it is
// optional.
void global_init_init();

struct ErrorJumpsError;
struct NotFound;
struct TooBig;

struct ErrorJumpsError : public virtual temper::core::Failure {};

struct NotFound : public virtual ErrorJumpsError {
  temper::core::Str key;
  static std::shared_ptr<NotFound> make(temper::core::Str const & key);
  temper::core::Str get_message() const override;
  temper::core::Str get_key() const;
};

struct TooBig : public virtual ErrorJumpsError {
  int32_t n;
  static std::shared_ptr<TooBig> make(int32_t n);
  temper::core::Str get_message() const override;
  int32_t get_n() const;
};

temper::core::Expected<int32_t, std::shared_ptr<NotFound>> lookup(temper::core::Str const & key);
temper::core::Str scan(std::shared_ptr<std::vector<temper::core::Str>> const & keys);

}  // namespace error_jumps

// init.cpp
#include <error-jumps/init.hpp>

#include <temper-core/nullable_param.hpp>
#include <temper-core/base_types.hpp>
#include <temper-core/list.hpp>
#include <temper-core/module_init.hpp>
#include <temper-core/int.hpp>
#include <temper-core/console.hpp>
#include <temper-core/list_builder.hpp>
#include <temper-core/generator.hpp>
#include <temper-core/promise.hpp>
#include <functional>
#include <string>

namespace error_jumps {

namespace core = temper::core;

namespace temper_globals {

static core::GlobalSlot<std::shared_ptr<core::Console::Type>> console;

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

core::Str scan(std::shared_ptr<std::vector<core::Str>> const & keys) {
  global_init_init();
  core::Str out = core::Str();
  {
    int32_t length = core::List::length<core::Str>(keys);
    int32_t i = 0;
    while (i < length) {
      core::Str k = core::List::get<core::Str>(keys, i);
      i = core::Int::add(i, 1);
      std::shared_ptr<NotFound> e;
      {
        if (k == TEMPER_STR("stop")) {
          break;
        }
        auto lookupResult = error_jumps::lookup(k);
        if (!lookupResult.has_value()) {
          e = lookupResult.error();
          goto caught3;
        }
        out = out + std::to_string(*lookupResult);
      }
      goto handled;
      caught3:;
      {
        out = out + "!" + e->key;
      }
      handled:;
    }
  }
  return out;
}

static int32_t found(core::Str const & k) {
  std::shared_ptr<NotFound> failure3;
  {
    auto lookupResult = error_jumps::lookup(k);
    if (!lookupResult.has_value()) {
      failure3 = lookupResult.error();
      goto caught3;
    }
    if (*lookupResult == 1) {
      return 10;
    }
  }
  goto handled;
  caught3:;
  {
    core::Console::log(temper_globals::console.value, "no " + k);
  }
  handled:;
  return 0;
}

static core::Str noisy(core::Str const & k) {
  core::Console::log(temper_globals::console.value, "made " + k);
  return k;
}

static core::Str skim(std::shared_ptr<std::vector<core::Str>> const & keys) {
  core::Str out = core::Str();
  {
    int32_t i = 0;
    while (i < core::List::length<core::Str>(keys)) {
      core::Str k = core::List::get<core::Str>(keys, i);
      std::shared_ptr<NotFound> failure3;
      {
        if (k == TEMPER_STR("z")) {
          failure3 = NotFound::make(error_jumps::noisy(k));
          goto caught3;
        }
        if (k == TEMPER_STR("stop")) {
          break;
        }
        std::shared_ptr<NotFound> failure4;
        {
          if (k == TEMPER_STR("y")) {
            failure4 = NotFound::make(error_jumps::noisy(k));
            goto caught4;
          }
          if (k == TEMPER_STR("skip")) {
            {
              i = core::Int::add(i, 1);
              continue;
            }
          }
        }
        goto handled2;
        caught4:;
        {
          out = out + "!";
        }
        handled2:;
        out = out + k;
      }
      goto handled;
      caught3:;
      {
        core::Console::log(temper_globals::console.value, TEMPER_STR("fallback"));
      }
      handled:;
      i = core::Int::add(i, 1);
    }
  }
  return out;
}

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

static core::Expected<int32_t, std::shared_ptr<TooBig>> checked(int32_t n) {
  if (n > 2) {
    return core::unexpected(TooBig::make(n));
  }
  return n;
}

static std::shared_ptr<core::Generator<int32_t>> generated(std::function<core::Expected<std::shared_ptr<core::Generator<int32_t>>, core::Never>()> const & make_) {
  return *make_();
}

static std::shared_ptr<core::Promise<int32_t>> resolved(int32_t n) {
  std::shared_ptr<core::PromiseBuilder<int32_t>> b = core::PromiseBuilderNs::make<int32_t>();
  core::complete(b, n);
  return core::getpromise(b);
}

static std::shared_ptr<core::Promise<int32_t>> broken() {
  std::shared_ptr<core::PromiseBuilder<int32_t>> b = core::PromiseBuilderNs::make<int32_t>();
  core::breakpromise(b);
  return core::getpromise(b);
}

void global_init_init() {
  core::init_once([] {
    temper_globals::console.construct();
    temper_globals::console.value = core::Console::get_console();
    core::Console::log(temper_globals::console.value, error_jumps::scan(core::List::make<core::Str>(TEMPER_STR("a"), TEMPER_STR("x"), TEMPER_STR("stop"), TEMPER_STR("a"))));
    int32_t int32 = error_jumps::found(TEMPER_STR("x"));
    core::Console::log(temper_globals::console.value, std::to_string(int32) + " " + std::to_string(error_jumps::found(TEMPER_STR("a"))));
    core::Console::log(temper_globals::console.value, error_jumps::skim(core::List::make<core::Str>(TEMPER_STR("a"), TEMPER_STR("z"), TEMPER_STR("y"), TEMPER_STR("skip"), TEMPER_STR("b"), TEMPER_STR("stop"), TEMPER_STR("c"))));
    auto fn = []() -> core::Expected<std::shared_ptr<core::Generator<int32_t>>, core::Never> {
      std::shared_ptr<int32_t> caseIndex = std::make_shared<int32_t>(0);
      std::shared_ptr<int32_t> i = std::make_shared<int32_t>(0);
      std::shared_ptr<std::shared_ptr<TooBig>> e = std::make_shared<std::shared_ptr<TooBig>>(nullptr);
      std::shared_ptr<int32_t> t = std::make_shared<int32_t>(0);
      auto convertedCoroutine = [=](std::shared_ptr<core::Generator<int32_t>>) -> core::Expected<std::shared_ptr<core::GeneratorResult<int32_t>>, std::shared_ptr<core::BrokenGenerator>> {
        while (true) {
          int32_t caseIndexLocal = (*caseIndex);
          *caseIndex = -1;
          switch (caseIndexLocal) {
            case 0:
              *i = 1;
              *caseIndex = 1;
              break;
            case 1:
              if ((*i) < 5) {
                *caseIndex = 2;
              } else {
                *caseIndex = -1;
              }
              break;
            case 2:
              *caseIndex = 5;
              return core::ValueResult<int32_t>::make(core::Int::mul((*i), 10));
            case 3:
              *caseIndex = 4;
              return core::ValueResult<int32_t>::make(core::Int::neg((*e)->n));
            case 4:
              *i = core::Int::add((*i), 1);
              *caseIndex = 1;
              break;
            case 5: {
              auto checkedResult = checked((*i));
              if (checkedResult.has_value()) {
                *t = *checkedResult;
              } else {
                std::shared_ptr<TooBig> failure = checkedResult.error();
                *e = failure;
                *caseIndex = 3;
                continue;
              }
              *caseIndex = 4;
              return core::ValueResult<int32_t>::make((*t));
            }
            default:
              return core::doneResult();
          }
        }
      };
      return core::adapt_generator_fn<int32_t>(convertedCoroutine);
    };
    std::shared_ptr<core::Generator<int32_t>> caught = error_jumps::generated(fn);
    std::shared_ptr<std::vector<core::Str>> taken = core::ListBuilder::make<core::Str>();
    while (true) {
      std::shared_ptr<core::GeneratorResult<int32_t>> r;
      bool failed = false;
      std::shared_ptr<core::GeneratorResult<int32_t>> held = nullptr;
      auto Result = core::next(caught);
      if (Result.has_value()) {
        held = *Result;
      } else {
        failed = true;
      }
      if (failed) {
        break;
      } else {
        r = held;
      }
      if (!r->is_done()) {
        core::ListBuilder::add<core::Str>(taken, std::to_string(r->value()));
      } else {
        break;
      }
    }
    core::Console::log(temper_globals::console.value, core::List::join(taken, TEMPER_STR(" "), [](core::Str s) -> core::Str { return s; }));
    auto fn3 = []() -> core::Expected<std::shared_ptr<core::Generator<int32_t>>, core::Never> {
      std::shared_ptr<int32_t> caseIndex = std::make_shared<int32_t>(0);
      std::shared_ptr<std::shared_ptr<TooBig>> caught2 = std::make_shared<std::shared_ptr<TooBig>>(nullptr);
      std::shared_ptr<std::shared_ptr<TooBig>> e2 = std::make_shared<std::shared_ptr<TooBig>>(nullptr);
      std::shared_ptr<std::shared_ptr<TooBig>> e = std::make_shared<std::shared_ptr<TooBig>>(nullptr);
      std::shared_ptr<int32_t> t = std::make_shared<int32_t>(0);
      std::shared_ptr<int32_t> t2 = std::make_shared<int32_t>(0);
      std::shared_ptr<int32_t> t3 = std::make_shared<int32_t>(0);
      auto convertedCoroutine = [=](std::shared_ptr<core::Generator<int32_t>>) -> core::Expected<std::shared_ptr<core::GeneratorResult<int32_t>>, std::shared_ptr<core::BrokenGenerator>> {
        while (true) {
          int32_t caseIndexLocal = (*caseIndex);
          *caseIndex = -1;
          switch (caseIndexLocal) {
            case 0:
              *caseIndex = 4;
              return core::ValueResult<int32_t>::make(1);
            case 1: {
              std::shared_ptr<core::BrokenGenerator> brokenGenerator = core::BrokenGenerator::make();
              return core::unexpected(core::with_cause(brokenGenerator, (*caught2)));
            }
            case 2:
              *caseIndex = 3;
              return core::ValueResult<int32_t>::make(core::Int::mul((*e2)->n, 100));
            case 3: {
              auto checkedResult2 = checked(7);
              if (checkedResult2.has_value()) {
                *t3 = *checkedResult2;
              } else {
                std::shared_ptr<TooBig> failure = checkedResult2.error();
                *caught2 = failure;
                *caseIndex = 1;
                continue;
              }
              *caseIndex = -1;
              return core::ValueResult<int32_t>::make((*t3));
            }
            case 4: {
              auto checkedResult3 = checked(5);
              if (checkedResult3.has_value()) {
                *t = *checkedResult3;
              } else {
                std::shared_ptr<TooBig> failure = checkedResult3.error();
                *e = failure;
                *caseIndex = 5;
                continue;
              }
              *caseIndex = 6;
              return core::ValueResult<int32_t>::make((*t));
            }
            case 5:
              *caseIndex = 7;
              return core::ValueResult<int32_t>::make(core::Int::neg((*e)->n));
            case 6:
              *caseIndex = 3;
              return core::ValueResult<int32_t>::make(99);
            case 7: {
              auto checkedResult4 = checked(core::Int::add((*e)->n, 1));
              if (checkedResult4.has_value()) {
                *t2 = *checkedResult4;
              } else {
                std::shared_ptr<TooBig> failure = checkedResult4.error();
                *e2 = failure;
                *caseIndex = 2;
                continue;
              }
              *caseIndex = 6;
              return core::ValueResult<int32_t>::make((*t2));
            }
            default:
              return core::doneResult();
          }
        }
      };
      return core::adapt_generator_fn<int32_t>(convertedCoroutine);
    };
    std::shared_ptr<core::Generator<int32_t>> nested = error_jumps::generated(fn3);
    std::shared_ptr<std::vector<core::Str>> got = core::ListBuilder::make<core::Str>();
    while (true) {
      std::shared_ptr<core::GeneratorResult<int32_t>> r2;
      bool failed2 = false;
      std::shared_ptr<core::BrokenGenerator> caught2 = nullptr;
      std::shared_ptr<core::GeneratorResult<int32_t>> held2 = nullptr;
      auto Result2 = core::next(nested);
      if (Result2.has_value()) {
        held2 = *Result2;
      } else {
        std::shared_ptr<core::BrokenGenerator> failure = Result2.error();
        caught2 = failure;
        failed2 = true;
      }
      if (failed2) {
        std::shared_ptr<core::BrokenGenerator> e = caught2;
        std::shared_ptr<core::Failure> subject2 = e->get_cause();
        core::NullableParam<core::Str> subject = subject2 == nullptr ? nullptr : core::NullableParam<core::Str>(subject2->get_message());
        core::ListBuilder::add<core::Str>(got, "broken by " + (subject == nullptr ? TEMPER_STR("nothing") : subject.value));
        break;
      } else {
        r2 = held2;
      }
      if (!r2->is_done()) {
        core::ListBuilder::add<core::Str>(got, std::to_string(r2->value()));
      } else {
        break;
      }
    }
    core::Console::log(temper_globals::console.value, core::List::join(got, TEMPER_STR(" "), [](core::Str s) -> core::Str { return s; }));
    auto fn5 = []() -> core::Expected<std::shared_ptr<core::Generator<int32_t>>, core::Never> {
      std::shared_ptr<int32_t> caseIndex = std::make_shared<int32_t>(0);
      std::shared_ptr<int32_t> i = std::make_shared<int32_t>(0);
      std::shared_ptr<int32_t> v = std::make_shared<int32_t>(0);
      std::shared_ptr<std::shared_ptr<TooBig>> caught2 = std::make_shared<std::shared_ptr<TooBig>>(nullptr);
      std::shared_ptr<core::NullableParam<int32_t>> held = std::make_shared<core::NullableParam<int32_t>>(nullptr);
      std::shared_ptr<std::shared_ptr<TooBig>> e = std::make_shared<std::shared_ptr<TooBig>>(nullptr);
      auto convertedCoroutine = [=](std::shared_ptr<core::Generator<int32_t>>) -> core::Expected<std::shared_ptr<core::GeneratorResult<int32_t>>, std::shared_ptr<core::BrokenGenerator>> {
        while (true) {
          int32_t caseIndexLocal = (*caseIndex);
          *caseIndex = -1;
          switch (caseIndexLocal) {
            case 0:
              *i = 1;
              *caseIndex = 1;
              break;
            case 1:
              if ((*i) < 9) {
                *caseIndex = 2;
              } else {
                *caseIndex = 3;
              }
              break;
            case 2: {
              {
              }
              *caught2 = nullptr;
              *held = nullptr;
              auto checkedResult5 = checked((*i));
              if (checkedResult5.has_value()) {
                *held = *checkedResult5;
              } else {
                std::shared_ptr<TooBig> failure = checkedResult5.error();
                *caught2 = failure;
              }
              if ((*held) == nullptr) {
                *caseIndex = 4;
              } else {
                *caseIndex = 6;
              }
              break;
            }
            case 3:
              *caseIndex = -1;
              return core::ValueResult<int32_t>::make(100);
            case 4:
              *e = (*caught2);
              *caseIndex = 7;
              return core::ValueResult<int32_t>::make(core::Int::neg((*e)->n));
            case 5:
              *caseIndex = 8;
              return core::ValueResult<int32_t>::make((*v));
            case 6:
              {
                *v = (*held).value;
              }
              *caseIndex = 5;
              break;
            case 7:
              if ((*e)->n == 3) {
                {
                  *i = core::Int::add((*i), 1);
                  {
                    *caseIndex = 1;
                    continue;
                  }
                }
              }
              *caseIndex = 3;
              break;
            case 8:
              *i = core::Int::add((*i), 1);
              *caseIndex = 1;
              break;
            default:
              return core::doneResult();
          }
        }
      };
      return core::adapt_generator_fn<int32_t>(convertedCoroutine);
    };
    std::shared_ptr<core::Generator<int32_t>> leaving = error_jumps::generated(fn5);
    std::shared_ptr<std::vector<core::Str>> left = core::ListBuilder::make<core::Str>();
    while (true) {
      std::shared_ptr<core::GeneratorResult<int32_t>> r3;
      bool failed3 = false;
      std::shared_ptr<core::GeneratorResult<int32_t>> held3 = nullptr;
      auto Result3 = core::next(leaving);
      if (Result3.has_value()) {
        held3 = *Result3;
      } else {
        failed3 = true;
      }
      if (failed3) {
        break;
      } else {
        r3 = held3;
      }
      if (!r3->is_done()) {
        core::ListBuilder::add<core::Str>(left, std::to_string(r3->value()));
      } else {
        break;
      }
    }
    core::Console::log(temper_globals::console.value, core::List::join(left, TEMPER_STR(" "), [](core::Str s) -> core::Str { return s; }));
    auto fn7 = []() -> std::shared_ptr<core::SafeGenerator<std::shared_ptr<core::Empty>>> {
      std::shared_ptr<int32_t> caseIndex = std::make_shared<int32_t>(0);
      std::shared_ptr<int32_t> a = std::make_shared<int32_t>(0);
      std::shared_ptr<int32_t> b = std::make_shared<int32_t>(0);
      std::shared_ptr<int32_t> inner = std::make_shared<int32_t>(0);
      std::shared_ptr<int32_t> d = std::make_shared<int32_t>(0);
      std::shared_ptr<int32_t> x = std::make_shared<int32_t>(0);
      std::shared_ptr<core::Str> c = std::make_shared<core::Str>(core::Str());
      std::shared_ptr<int32_t> i = std::make_shared<int32_t>(0);
      std::shared_ptr<int32_t> got2 = std::make_shared<int32_t>(0);
      std::shared_ptr<int32_t> n = std::make_shared<int32_t>(0);
      std::shared_ptr<core::Str> left2 = std::make_shared<core::Str>(core::Str());
      std::shared_ptr<int32_t> i2 = std::make_shared<int32_t>(0);
      std::shared_ptr<int32_t> v = std::make_shared<int32_t>(0);
      std::shared_ptr<std::shared_ptr<TooBig>> caught2 = std::make_shared<std::shared_ptr<TooBig>>(nullptr);
      std::shared_ptr<core::NullableParam<int32_t>> held = std::make_shared<core::NullableParam<int32_t>>(nullptr);
      std::shared_ptr<std::shared_ptr<TooBig>> big = std::make_shared<std::shared_ptr<TooBig>>(nullptr);
      std::shared_ptr<int32_t> m = std::make_shared<int32_t>(0);
      std::shared_ptr<std::shared_ptr<TooBig>> e = std::make_shared<std::shared_ptr<TooBig>>(nullptr);
      std::shared_ptr<int32_t> t = std::make_shared<int32_t>(0);
      std::shared_ptr<std::shared_ptr<core::Promise<int32_t>>> awaited = std::make_shared<std::shared_ptr<core::Promise<int32_t>>>(nullptr);
      std::shared_ptr<int32_t> t2 = std::make_shared<int32_t>(0);
      std::shared_ptr<std::shared_ptr<core::Promise<int32_t>>> awaited2 = std::make_shared<std::shared_ptr<core::Promise<int32_t>>>(nullptr);
      std::shared_ptr<std::shared_ptr<TooBig>> e2 = std::make_shared<std::shared_ptr<TooBig>>(nullptr);
      std::shared_ptr<std::shared_ptr<core::Promise<int32_t>>> awaited3 = std::make_shared<std::shared_ptr<core::Promise<int32_t>>>(nullptr);
      std::shared_ptr<std::shared_ptr<core::Promise<int32_t>>> awaited4 = std::make_shared<std::shared_ptr<core::Promise<int32_t>>>(nullptr);
      std::shared_ptr<int32_t> t3 = std::make_shared<int32_t>(0);
      std::shared_ptr<std::shared_ptr<core::Promise<int32_t>>> awaited5 = std::make_shared<std::shared_ptr<core::Promise<int32_t>>>(nullptr);
      std::shared_ptr<std::shared_ptr<core::Promise<int32_t>>> awaited6 = std::make_shared<std::shared_ptr<core::Promise<int32_t>>>(nullptr);
      std::shared_ptr<int32_t> t4 = std::make_shared<int32_t>(0);
      std::shared_ptr<std::shared_ptr<core::Promise<int32_t>>> awaited7 = std::make_shared<std::shared_ptr<core::Promise<int32_t>>>(nullptr);
      std::shared_ptr<std::shared_ptr<TooBig>> e3 = std::make_shared<std::shared_ptr<TooBig>>(nullptr);
      std::shared_ptr<std::shared_ptr<core::Promise<int32_t>>> awaited8 = std::make_shared<std::shared_ptr<core::Promise<int32_t>>>(nullptr);
      std::shared_ptr<std::shared_ptr<core::Promise<int32_t>>> awaited9 = std::make_shared<std::shared_ptr<core::Promise<int32_t>>>(nullptr);
      std::shared_ptr<std::shared_ptr<TooBig>> failure = std::make_shared<std::shared_ptr<TooBig>>(nullptr);
      std::shared_ptr<int32_t> t5 = std::make_shared<int32_t>(0);
      std::shared_ptr<std::shared_ptr<core::Promise<int32_t>>> awaited10 = std::make_shared<std::shared_ptr<core::Promise<int32_t>>>(nullptr);
      std::shared_ptr<std::shared_ptr<core::Promise<int32_t>>> awaited11 = std::make_shared<std::shared_ptr<core::Promise<int32_t>>>(nullptr);
      auto convertedCoroutine = [=](std::shared_ptr<core::SafeGenerator<std::shared_ptr<core::Empty>>> generator) -> std::shared_ptr<core::GeneratorResult<std::shared_ptr<core::Empty>>> {
        while (true) {
          int32_t caseIndexLocal = (*caseIndex);
          *caseIndex = -1;
          switch (caseIndexLocal) {
            case 0:
              *awaited = resolved(3);
              *caseIndex = 5;
              core::awake_upon((*awaited), generator);
              return core::ValueResult<std::shared_ptr<core::Empty>>::make(core::empty());
            case 1:
              *awaited2 = resolved(100);
              *caseIndex = 8;
              core::awake_upon((*awaited2), generator);
              return core::ValueResult<std::shared_ptr<core::Empty>>::make(core::empty());
            case 2:
              *awaited3 = broken();
              *caseIndex = 13;
              core::awake_upon((*awaited3), generator);
              return core::ValueResult<std::shared_ptr<core::Empty>>::make(core::empty());
            case 3:
              *t = 0;
              *caseIndex = 4;
              break;
            case 4: {
              auto checkedResult6 = checked((*t));
              if (checkedResult6.has_value()) {
                *a = *checkedResult6;
              } else {
                std::shared_ptr<TooBig> failure2 = checkedResult6.error();
                *e = failure2;
                *caseIndex = 1;
                continue;
              }
              *caseIndex = 2;
              break;
            }
            case 5: {
              auto Result4 = core::get_promise_result_sync((*awaited));
              if (Result4.has_value()) {
                *t = *Result4;
              } else {
                *caseIndex = 3;
                continue;
              }
              *caseIndex = 4;
              break;
            }
            case 6:
              *t2 = 0;
              *caseIndex = 7;
              break;
            case 7:
              *a = core::Int::add((*t2), (*e)->n);
              *caseIndex = 2;
              break;
            case 8: {
              auto Result5 = core::get_promise_result_sync((*awaited2));
              if (Result5.has_value()) {
                *t2 = *Result5;
              } else {
                *caseIndex = 6;
                continue;
              }
              *caseIndex = 7;
              break;
            }
            case 9:
              *b = core::Int::neg((*e2)->n);
              *caseIndex = 10;
              break;
            case 10:
              *awaited6 = resolved(1);
              *caseIndex = 21;
              core::awake_upon((*awaited6), generator);
              return core::ValueResult<std::shared_ptr<core::Empty>>::make(core::empty());
            case 11:
              *awaited4 = resolved(7);
              *caseIndex = 15;
              core::awake_upon((*awaited4), generator);
              return core::ValueResult<std::shared_ptr<core::Empty>>::make(core::empty());
            case 12:
              *awaited5 = resolved(1);
              *caseIndex = 18;
              core::awake_upon((*awaited5), generator);
              return core::ValueResult<std::shared_ptr<core::Empty>>::make(core::empty());
            case 13: {
              auto Result6 = core::get_promise_result_sync((*awaited3));
              if (Result6.has_value()) {
                *inner = *Result6;
              } else {
                *caseIndex = 11;
                continue;
              }
              *caseIndex = 12;
              break;
            }
            case 14:
              *inner = 0;
              *caseIndex = 12;
              break;
            case 15: {
              auto Result7 = core::get_promise_result_sync((*awaited4));
              if (Result7.has_value()) {
                *inner = *Result7;
              } else {
                *caseIndex = 14;
                continue;
              }
              *caseIndex = 12;
              break;
            }
            case 16:
              *t3 = 0;
              *caseIndex = 17;
              break;
            case 17: {
              auto checkedResult7 = checked(core::Int::add((*inner), (*t3)));
              if (checkedResult7.has_value()) {
                *b = *checkedResult7;
              } else {
                std::shared_ptr<TooBig> failure2 = checkedResult7.error();
                *e2 = failure2;
                *caseIndex = 9;
                continue;
              }
              *caseIndex = 10;
              break;
            }
            case 18: {
              auto Result8 = core::get_promise_result_sync((*awaited5));
              if (Result8.has_value()) {
                *t3 = *Result8;
              } else {
                *caseIndex = 16;
                continue;
              }
              *caseIndex = 17;
              break;
            }
            case 19:
              *d = -1;
              *caseIndex = 20;
              break;
            case 20:
              *c = core::Str();
              *i = 1;
              *caseIndex = 23;
              break;
            case 21: {
              auto Result9 = core::get_promise_result_sync((*awaited6));
              if (Result9.has_value()) {
                *x = *Result9;
                *awaited7 = broken();
              } else {
                *caseIndex = 19;
                continue;
              }
              *caseIndex = 22;
              core::awake_upon((*awaited7), generator);
              return core::ValueResult<std::shared_ptr<core::Empty>>::make(core::empty());
            }
            case 22: {
              auto Result10 = core::get_promise_result_sync((*awaited7));
              if (Result10.has_value()) {
                *t4 = *Result10;
                *d = core::Int::add((*x), (*t4));
              } else {
                *caseIndex = 19;
                continue;
              }
              *caseIndex = 20;
              break;
            }
            case 23:
              if ((*i) < 5) {
                *caseIndex = 24;
              } else {
                *caseIndex = 25;
              }
              break;
            case 24:
              *awaited8 = resolved((*i));
              *caseIndex = 30;
              core::awake_upon((*awaited8), generator);
              return core::ValueResult<std::shared_ptr<core::Empty>>::make(core::empty());
            case 25:
              core::Console::log(temper_globals::console.value, std::to_string((*a)) + " " + std::to_string((*b)) + " " + std::to_string((*d)) + (*c));
              *left2 = core::Str();
              *i2 = 1;
              *caseIndex = 37;
              break;
            case 26:
              *awaited9 = resolved(core::Int::neg((*e3)->n));
              *caseIndex = 36;
              core::awake_upon((*awaited9), generator);
              return core::ValueResult<std::shared_ptr<core::Empty>>::make(core::empty());
            case 27:
              *i = core::Int::add((*i), 1);
              *caseIndex = 23;
              break;
            case 28:
              *got2 = 0;
              *caseIndex = 29;
              break;
            case 29:
              if ((*got2) == 2) {
                *caseIndex = 31;
              } else {
                *caseIndex = 32;
              }
              break;
            case 30: {
              auto Result11 = core::get_promise_result_sync((*awaited8));
              if (Result11.has_value()) {
                *got2 = *Result11;
              } else {
                *caseIndex = 28;
                continue;
              }
              *caseIndex = 29;
              break;
            }
            case 31:
              *i = core::Int::add((*i), 1);
              *caseIndex = 23;
              break;
            case 32:
              if ((*got2) == 4) {
                *caseIndex = 25;
              } else {
                *caseIndex = 33;
              }
              break;
            case 33: {
              auto result = [&]() -> core::Expected<void, std::shared_ptr<TooBig>> {
                auto checkedResult8 = checked((*got2));
                if (!checkedResult8.has_value()) {
                  return core::unexpected(checkedResult8.error());
                }
                *c = (*c) + " " + std::to_string(*checkedResult8);
                return {};
              }();
              if (!result.has_value()) {
                std::shared_ptr<TooBig> failure2 = result.error();
                *e3 = failure2;
                *caseIndex = 26;
                continue;
              }
              *caseIndex = 27;
              break;
            }
            case 34:
              *n = 0;
              *caseIndex = 35;
              break;
            case 35:
              *c = (*c) + " " + std::to_string((*n));
              *caseIndex = 27;
              break;
            case 36: {
              auto Result12 = core::get_promise_result_sync((*awaited9));
              if (Result12.has_value()) {
                *n = *Result12;
              } else {
                *caseIndex = 34;
                continue;
              }
              *caseIndex = 35;
              break;
            }
            case 37:
              if ((*i2) < 9) {
                *caseIndex = 38;
              } else {
                *caseIndex = 39;
              }
              break;
            case 38:
              {
              }
              *caught2 = nullptr;
              *held = nullptr;
              *caseIndex = 42;
              break;
            case 39:
              core::Console::log(temper_globals::console.value, "left" + (*left2));
              return core::doneResult();
            case 40:
              *caught2 = (*failure);
              *caseIndex = 41;
              break;
            case 41:
              if ((*held) == nullptr) {
                *caseIndex = 46;
              } else {
                *caseIndex = 48;
              }
              break;
            case 42:
              *awaited10 = resolved((*i2));
              *caseIndex = 45;
              core::awake_upon((*awaited10), generator);
              return core::ValueResult<std::shared_ptr<core::Empty>>::make(core::empty());
            case 43:
              *t5 = 0;
              *caseIndex = 44;
              break;
            case 44: {
              auto checkedResult9 = checked((*t5));
              if (checkedResult9.has_value()) {
                *held = *checkedResult9;
              } else {
                std::shared_ptr<TooBig> failure2 = checkedResult9.error();
                *failure = failure2;
                *caseIndex = 40;
                continue;
              }
              *caseIndex = 41;
              break;
            }
            case 45: {
              auto Result13 = core::get_promise_result_sync((*awaited10));
              if (Result13.has_value()) {
                *t5 = *Result13;
              } else {
                *caseIndex = 43;
                continue;
              }
              *caseIndex = 44;
              break;
            }
            case 46:
              *big = (*caught2);
              *caseIndex = 51;
              break;
            case 47:
              *left2 = (*left2) + " " + std::to_string((*v));
              *i2 = core::Int::add((*i2), 1);
              *caseIndex = 37;
              break;
            case 48:
              {
                *v = (*held).value;
              }
              *caseIndex = 47;
              break;
            case 49:
              *m = 0;
              *caseIndex = 50;
              break;
            case 50:
              *left2 = (*left2) + " !" + std::to_string((*m));
              if ((*m) == 3) {
                {
                  *i2 = core::Int::add((*i2), 1);
                  {
                    *caseIndex = 37;
                    continue;
                  }
                }
              }
              *caseIndex = 39;
              break;
            case 51:
              *awaited11 = resolved((*big)->n);
              *caseIndex = 52;
              core::awake_upon((*awaited11), generator);
              return core::ValueResult<std::shared_ptr<core::Empty>>::make(core::empty());
            case 52: {
              auto Result14 = core::get_promise_result_sync((*awaited11));
              if (Result14.has_value()) {
                *m = *Result14;
              } else {
                *caseIndex = 49;
                continue;
              }
              *caseIndex = 50;
              break;
            }
            default:
              return core::doneResult();
          }
        }
      };
      return core::safe_adapt_generator_fn<std::shared_ptr<core::Empty>>(convertedCoroutine);
    };
    core::async_run(fn7);
  });
}

}  // namespace error_jumps
