// init.hpp
#pragma once

namespace async {

// Runs the module's top level, once. Exported functions, constructors,
// static functions, and accessors run it first, so calling it is
// optional.
void global_init_init();

}  // namespace async

// init.cpp
#include <async/init.hpp>

#include <temper-core/str.hpp>
#include <temper-core/base_types.hpp>
#include <temper-core/module_init.hpp>
#include <temper-core/console.hpp>
#include <temper-core/generator.hpp>
#include <temper-core/promise.hpp>
#include <cstdint>
#include <memory>

namespace async {

namespace core = temper::core;

namespace temper_globals {

static core::GlobalSlot<std::shared_ptr<core::Console::Type>> console;

}  // namespace temper_globals

void global_init_init() {
  core::init_once([] {
    temper_globals::console.construct();
    temper_globals::console.value = core::Console::get_console();
    auto fn = []() -> std::shared_ptr<core::SafeGenerator<std::shared_ptr<core::Empty>>> {
      std::shared_ptr<int32_t> caseIndex2 = std::make_shared<int32_t>(0);
      std::shared_ptr<std::shared_ptr<core::PromiseBuilder<core::Str>>> b = std::make_shared<std::shared_ptr<core::PromiseBuilder<core::Str>>>(nullptr);
      std::shared_ptr<std::shared_ptr<core::PromiseBuilder<core::Str>>> b2 = std::make_shared<std::shared_ptr<core::PromiseBuilder<core::Str>>>(nullptr);
      std::shared_ptr<std::shared_ptr<core::PromiseBuilder<core::Str>>> b3 = std::make_shared<std::shared_ptr<core::PromiseBuilder<core::Str>>>(nullptr);
      std::shared_ptr<std::shared_ptr<core::PromiseBuilder<std::shared_ptr<core::Empty>>>> a = std::make_shared<std::shared_ptr<core::PromiseBuilder<std::shared_ptr<core::Empty>>>>(nullptr);
      std::shared_ptr<std::shared_ptr<core::PromiseBuilder<std::shared_ptr<core::Empty>>>> b4 = std::make_shared<std::shared_ptr<core::PromiseBuilder<std::shared_ptr<core::Empty>>>>(nullptr);
      std::shared_ptr<std::shared_ptr<core::PromiseBuilder<core::Str>>> b5 = std::make_shared<std::shared_ptr<core::PromiseBuilder<core::Str>>>(nullptr);
      std::shared_ptr<core::Str> t = std::make_shared<core::Str>(core::Str());
      std::shared_ptr<std::shared_ptr<core::Promise<core::Str>>> awaited2 = std::make_shared<std::shared_ptr<core::Promise<core::Str>>>(nullptr);
      std::shared_ptr<core::Str> t2 = std::make_shared<core::Str>(core::Str());
      std::shared_ptr<std::shared_ptr<core::Promise<core::Str>>> awaited3 = std::make_shared<std::shared_ptr<core::Promise<core::Str>>>(nullptr);
      std::shared_ptr<core::Str> t3 = std::make_shared<core::Str>(core::Str());
      std::shared_ptr<std::shared_ptr<core::Promise<core::Str>>> awaited4 = std::make_shared<std::shared_ptr<core::Promise<core::Str>>>(nullptr);
      std::shared_ptr<core::Str> t4 = std::make_shared<core::Str>(core::Str());
      std::shared_ptr<std::shared_ptr<core::Promise<core::Str>>> awaited5 = std::make_shared<std::shared_ptr<core::Promise<core::Str>>>(nullptr);
      std::shared_ptr<std::shared_ptr<core::Promise<std::shared_ptr<core::Empty>>>> awaited6 = std::make_shared<std::shared_ptr<core::Promise<std::shared_ptr<core::Empty>>>>(nullptr);
      std::shared_ptr<core::Str> t5 = std::make_shared<core::Str>(core::Str());
      std::shared_ptr<std::shared_ptr<core::Promise<core::Str>>> awaited7 = std::make_shared<std::shared_ptr<core::Promise<core::Str>>>(nullptr);
      auto convertedCoroutine2 = [=](std::shared_ptr<core::SafeGenerator<std::shared_ptr<core::Empty>>> generator2) -> std::shared_ptr<core::GeneratorResult<std::shared_ptr<core::Empty>>> {
        int32_t caseIndexLocal2 = (*caseIndex2);
        *caseIndex2 = -1;
        switch (caseIndexLocal2) {
          case 0:
            *b = core::PromiseBuilderNs::make<core::Str>();
            core::complete((*b), TEMPER_STR("Completed synchronously"));
            *awaited2 = core::getpromise((*b));
            *caseIndex2 = 1;
            core::awake_upon((*awaited2), generator2);
            return core::ValueResult<std::shared_ptr<core::Empty>>::make(core::empty());
          case 1: {
            *t = core::get_promise_result_sync((*awaited2));
            core::Console::log(temper_globals::console.value, (*t));
            *b2 = core::PromiseBuilderNs::make<core::Str>();
            auto fn2 = [=]() -> std::shared_ptr<core::SafeGenerator<std::shared_ptr<core::Empty>>> {
              std::shared_ptr<int32_t> caseIndex = std::make_shared<int32_t>(0);
              auto convertedCoroutine = [=](std::shared_ptr<core::SafeGenerator<std::shared_ptr<core::Empty>>>) -> std::shared_ptr<core::GeneratorResult<std::shared_ptr<core::Empty>>> {
                int32_t caseIndexLocal = (*caseIndex);
                *caseIndex = -1;
                switch (caseIndexLocal) {
                  case 0:
                    core::complete((*b2), TEMPER_STR("Completed asynchronously"));
                    return core::doneResult();
                  default:
                    return core::doneResult();
                }
              };
              return core::safe_adapt_generator_fn<std::shared_ptr<core::Empty>>(convertedCoroutine);
            };
            core::async_run(fn2);
            *awaited3 = core::getpromise((*b2));
            *caseIndex2 = 2;
            core::awake_upon((*awaited3), generator2);
            return core::ValueResult<std::shared_ptr<core::Empty>>::make(core::empty());
          }
          case 2:
            *t2 = core::get_promise_result_sync((*awaited3));
            core::Console::log(temper_globals::console.value, (*t2));
            *b3 = core::PromiseBuilderNs::make<core::Str>();
            core::complete((*b3), TEMPER_STR("Worth doing twice"));
            *awaited4 = core::getpromise((*b3));
            *caseIndex2 = 3;
            core::awake_upon((*awaited4), generator2);
            return core::ValueResult<std::shared_ptr<core::Empty>>::make(core::empty());
          case 3:
            *t3 = core::get_promise_result_sync((*awaited4));
            core::Console::log(temper_globals::console.value, (*t3));
            *awaited5 = core::getpromise((*b3));
            *caseIndex2 = 4;
            core::awake_upon((*awaited5), generator2);
            return core::ValueResult<std::shared_ptr<core::Empty>>::make(core::empty());
          case 4: {
            *t4 = core::get_promise_result_sync((*awaited5));
            core::Console::log(temper_globals::console.value, (*t4));
            *a = core::PromiseBuilderNs::make<std::shared_ptr<core::Empty>>();
            *b4 = core::PromiseBuilderNs::make<std::shared_ptr<core::Empty>>();
            auto fn2 = [=]() -> std::shared_ptr<core::SafeGenerator<std::shared_ptr<core::Empty>>> {
              std::shared_ptr<int32_t> caseIndex = std::make_shared<int32_t>(0);
              std::shared_ptr<std::shared_ptr<core::Promise<std::shared_ptr<core::Empty>>>> awaited = std::make_shared<std::shared_ptr<core::Promise<std::shared_ptr<core::Empty>>>>(nullptr);
              auto convertedCoroutine = [=](std::shared_ptr<core::SafeGenerator<std::shared_ptr<core::Empty>>> generator) -> std::shared_ptr<core::GeneratorResult<std::shared_ptr<core::Empty>>> {
                int32_t caseIndexLocal = (*caseIndex);
                *caseIndex = -1;
                switch (caseIndexLocal) {
                  case 0:
                    *awaited = core::getpromise((*b4));
                    *caseIndex = 1;
                    core::awake_upon((*awaited), generator);
                    return core::ValueResult<std::shared_ptr<core::Empty>>::make(core::empty());
                  case 1:
                    core::get_promise_result_sync((*awaited));
                    core::Console::log(temper_globals::console.value, TEMPER_STR("After"));
                    core::complete((*a), core::empty());
                    return core::doneResult();
                  default:
                    return core::doneResult();
                }
              };
              return core::safe_adapt_generator_fn<std::shared_ptr<core::Empty>>(convertedCoroutine);
            };
            core::async_run(fn2);
            auto fn3 = [=]() -> std::shared_ptr<core::SafeGenerator<std::shared_ptr<core::Empty>>> {
              std::shared_ptr<int32_t> caseIndex = std::make_shared<int32_t>(0);
              auto convertedCoroutine = [=](std::shared_ptr<core::SafeGenerator<std::shared_ptr<core::Empty>>>) -> std::shared_ptr<core::GeneratorResult<std::shared_ptr<core::Empty>>> {
                int32_t caseIndexLocal = (*caseIndex);
                *caseIndex = -1;
                switch (caseIndexLocal) {
                  case 0:
                    core::Console::log(temper_globals::console.value, TEMPER_STR("Before"));
                    core::complete((*b4), core::empty());
                    return core::doneResult();
                  default:
                    return core::doneResult();
                }
              };
              return core::safe_adapt_generator_fn<std::shared_ptr<core::Empty>>(convertedCoroutine);
            };
            core::async_run(fn3);
            *awaited6 = core::getpromise((*a));
            *caseIndex2 = 5;
            core::awake_upon((*awaited6), generator2);
            return core::ValueResult<std::shared_ptr<core::Empty>>::make(core::empty());
          }
          case 5:
            core::get_promise_result_sync((*awaited6));
            core::Console::log(temper_globals::console.value, TEMPER_STR("What is your favourite colour?"));
            *b5 = core::PromiseBuilderNs::make<core::Str>();
            core::complete((*b5), TEMPER_STR("Blue"));
            core::complete((*b5), TEMPER_STR("No, yell..."));
            *awaited7 = core::getpromise((*b5));
            *caseIndex2 = 6;
            core::awake_upon((*awaited7), generator2);
            return core::ValueResult<std::shared_ptr<core::Empty>>::make(core::empty());
          case 6:
            *t5 = core::get_promise_result_sync((*awaited7));
            core::Console::log(temper_globals::console.value, (*t5));
            return core::doneResult();
          default:
            return core::doneResult();
        }
      };
      return core::safe_adapt_generator_fn<std::shared_ptr<core::Empty>>(convertedCoroutine2);
    };
    core::async_run(fn);
  });
}

}  // namespace async
