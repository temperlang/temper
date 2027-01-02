// init.hpp
#pragma once

#include <temper-core/str.hpp>
#include <cstdint>
#include <functional>
#include <memory>

namespace async_jumps {

// Runs the module's top level, once. Exported functions, constructors,
// static functions, and accessors run it first, so calling it is
// optional.
void global_init_init();

struct Meter;
struct Gauge;

using Step = std::function<void()>;

struct Meter : public std::enable_shared_from_this<Meter> {
  temper::core::Str name;
  int32_t total;
  static std::shared_ptr<Meter> make(temper::core::Str const & name);
  void add(int32_t n);
  int32_t get_total();
};

struct Gauge : public std::enable_shared_from_this<Gauge> {
  int32_t level;
  static std::shared_ptr<Gauge> make(int32_t level);
  void fill(int32_t n);
  int32_t get_level();
};

}  // namespace async_jumps

// init.cpp
#include <async-jumps/init.hpp>

#include <temper-core/temper_bubble.hpp>
#include <temper-core/nullable_param.hpp>
#include <temper-core/base_types.hpp>
#include <temper-core/list.hpp>
#include <temper-core/module_init.hpp>
#include <temper-core/int.hpp>
#include <temper-core/console.hpp>
#include <temper-core/generator.hpp>
#include <temper-core/promise.hpp>
#include <string>
#include <vector>

namespace async_jumps {

namespace core = temper::core;

namespace temper_globals {

static core::GlobalSlot<std::shared_ptr<core::Console::Type>> console;

}  // namespace temper_globals

static std::shared_ptr<core::Promise<int32_t>> soon(int32_t n) {
  std::shared_ptr<core::PromiseBuilder<int32_t>> pb = core::PromiseBuilderNs::make<int32_t>();
  auto fn = [=]() -> std::shared_ptr<core::SafeGenerator<std::shared_ptr<core::Empty>>> {
    std::shared_ptr<int32_t> caseIndex = std::make_shared<int32_t>(0);
    auto convertedCoroutine = [=](std::shared_ptr<core::SafeGenerator<std::shared_ptr<core::Empty>>>) -> std::shared_ptr<core::GeneratorResult<std::shared_ptr<core::Empty>>> {
      int32_t caseIndexLocal = (*caseIndex);
      *caseIndex = -1;
      switch (caseIndexLocal) {
        case 0:
          if (n < 0) {
            core::breakpromise(pb);
          } else {
            core::complete(pb, core::Int::mul(n, 2));
          }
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

static void returning(int32_t n) {
  auto fn = [=]() -> std::shared_ptr<core::SafeGenerator<std::shared_ptr<core::Empty>>> {
    std::shared_ptr<int32_t> caseIndex = std::make_shared<int32_t>(0);
    std::shared_ptr<int32_t> got = std::make_shared<int32_t>(0);
    std::shared_ptr<core::NullableParam<int32_t>> held = std::make_shared<core::NullableParam<int32_t>>(nullptr);
    std::shared_ptr<std::shared_ptr<core::Promise<int32_t>>> awaited = std::make_shared<std::shared_ptr<core::Promise<int32_t>>>(nullptr);
    auto convertedCoroutine = [=](std::shared_ptr<core::SafeGenerator<std::shared_ptr<core::Empty>>> generator) -> std::shared_ptr<core::GeneratorResult<std::shared_ptr<core::Empty>>> {
      while (true) {
        int32_t caseIndexLocal = (*caseIndex);
        *caseIndex = -1;
        switch (caseIndexLocal) {
          case 0:
            *held = nullptr;
            *caseIndex = 2;
            break;
          case 1:
            if ((*held) == nullptr) {
              core::Console::log(temper_globals::console.value, "returning " + std::to_string(n) + ": broken");
              return core::doneResult();
            } else {
              *got = (*held).value;
            }
            core::Console::log(temper_globals::console.value, "returning " + std::to_string(n) + ": got " + std::to_string((*got)));
            return core::doneResult();
          case 2:
            try {
              *awaited = soon(n);
              *caseIndex = 3;
              core::awake_upon((*awaited), generator);
              return core::ValueResult<std::shared_ptr<core::Empty>>::make(core::empty());
            } catch (core::TemperBubble const &) {
              *caseIndex = 1;
            }
            break;
          case 3:
            try {
              *held = core::get_promise_result_sync((*awaited));
              *caseIndex = 1;
            } catch (core::TemperBubble const &) {
              *caseIndex = 1;
            }
            break;
          default:
            return core::doneResult();
        }
      }
    };
    return core::safe_adapt_generator_fn<std::shared_ptr<core::Empty>>(convertedCoroutine);
  };
  core::async_run(fn);
}

static void branching(int32_t n) {
  auto fn = [=]() -> std::shared_ptr<core::SafeGenerator<std::shared_ptr<core::Empty>>> {
    std::shared_ptr<int32_t> caseIndex = std::make_shared<int32_t>(0);
    std::shared_ptr<int32_t> first = std::make_shared<int32_t>(0);
    std::shared_ptr<core::Str> size = std::make_shared<core::Str>(core::Str());
    std::shared_ptr<std::shared_ptr<core::Promise<int32_t>>> awaited = std::make_shared<std::shared_ptr<core::Promise<int32_t>>>(nullptr);
    auto convertedCoroutine = [=](std::shared_ptr<core::SafeGenerator<std::shared_ptr<core::Empty>>> generator) -> std::shared_ptr<core::GeneratorResult<std::shared_ptr<core::Empty>>> {
      while (true) {
        int32_t caseIndexLocal = (*caseIndex);
        *caseIndex = -1;
        switch (caseIndexLocal) {
          case 0:
            try {
              *awaited = soon(1);
              *caseIndex = 3;
              core::awake_upon((*awaited), generator);
              return core::ValueResult<std::shared_ptr<core::Empty>>::make(core::empty());
            } catch (core::TemperBubble const &) {
              *caseIndex = 1;
            }
            break;
          case 1:
            *first = -1;
            *caseIndex = 2;
            break;
          case 2:
            if (n > (*first)) {
              core::Console::log(temper_globals::console.value, "branching " + std::to_string(n) + ": big");
              return core::doneResult();
            } else {
              *size = TEMPER_STR("small");
            }
            core::Console::log(temper_globals::console.value, "branching " + std::to_string(n) + ": " + (*size));
            return core::doneResult();
          case 3:
            try {
              *first = core::get_promise_result_sync((*awaited));
              *caseIndex = 2;
            } catch (core::TemperBubble const &) {
              *caseIndex = 1;
            }
            break;
          default:
            return core::doneResult();
        }
      }
    };
    return core::safe_adapt_generator_fn<std::shared_ptr<core::Empty>>(convertedCoroutine);
  };
  core::async_run(fn);
}

static void bubbling(int32_t n) {
  auto fn = [=]() -> std::shared_ptr<core::SafeGenerator<std::shared_ptr<core::Empty>>> {
    std::shared_ptr<int32_t> caseIndex = std::make_shared<int32_t>(0);
    std::shared_ptr<int32_t> got = std::make_shared<int32_t>(0);
    std::shared_ptr<std::shared_ptr<core::Promise<int32_t>>> awaited = std::make_shared<std::shared_ptr<core::Promise<int32_t>>>(nullptr);
    auto convertedCoroutine = [=](std::shared_ptr<core::SafeGenerator<std::shared_ptr<core::Empty>>> generator) -> std::shared_ptr<core::GeneratorResult<std::shared_ptr<core::Empty>>> {
      while (true) {
        int32_t caseIndexLocal = (*caseIndex);
        *caseIndex = -1;
        switch (caseIndexLocal) {
          case 0:
            try {
              *awaited = soon(n);
              *caseIndex = 4;
              core::awake_upon((*awaited), generator);
              return core::ValueResult<std::shared_ptr<core::Empty>>::make(core::empty());
            } catch (core::TemperBubble const &) {
              *caseIndex = 2;
            }
            break;
          case 1:
            core::Console::log(temper_globals::console.value, "bubbling " + std::to_string(n) + ": caught");
            *caseIndex = -1;
            break;
          case 2:
            try {
              core::Console::log(temper_globals::console.value, "bubbling " + std::to_string(n) + ": broken");
              core::bubble();
            } catch (core::TemperBubble const &) {
              *caseIndex = 1;
            }
            break;
          case 3:
            try {
              core::Console::log(temper_globals::console.value, "bubbling " + std::to_string(n) + ": got " + std::to_string((*got)));
              *caseIndex = -1;
            } catch (core::TemperBubble const &) {
              *caseIndex = 1;
            }
            break;
          case 4:
            try {
              *got = core::get_promise_result_sync((*awaited));
              *caseIndex = 3;
            } catch (core::TemperBubble const &) {
              *caseIndex = 2;
            }
            break;
          default:
            return core::doneResult();
        }
      }
    };
    return core::safe_adapt_generator_fn<std::shared_ptr<core::Empty>>(convertedCoroutine);
  };
  core::async_run(fn);
}

static core::Str shown(core::NullableParam<int32_t> n) {
  if (n == nullptr) {
    return TEMPER_STR("none");
  } else {
    return std::to_string(n.value);
  }
}

static void panicking(int32_t n) {
  auto fn = [=]() -> std::shared_ptr<core::SafeGenerator<std::shared_ptr<core::Empty>>> {
    std::shared_ptr<int32_t> caseIndex = std::make_shared<int32_t>(0);
    std::shared_ptr<core::NullableParam<int32_t>> got = std::make_shared<core::NullableParam<int32_t>>(nullptr);
    std::shared_ptr<std::shared_ptr<core::Promise<int32_t>>> awaited = std::make_shared<std::shared_ptr<core::Promise<int32_t>>>(nullptr);
    auto convertedCoroutine = [=](std::shared_ptr<core::SafeGenerator<std::shared_ptr<core::Empty>>> generator) -> std::shared_ptr<core::GeneratorResult<std::shared_ptr<core::Empty>>> {
      while (true) {
        int32_t caseIndexLocal = (*caseIndex);
        *caseIndex = -1;
        switch (caseIndexLocal) {
          case 0:
            try {
              *awaited = soon(n);
              *caseIndex = 3;
              core::awake_upon((*awaited), generator);
              return core::ValueResult<std::shared_ptr<core::Empty>>::make(core::empty());
            } catch (core::TemperBubble const &) {
              *caseIndex = 1;
            }
            break;
          case 1:
            core::Console::log(temper_globals::console.value, TEMPER_STR("unreached"));
            core::panic();
          case 2:
            core::Console::log(temper_globals::console.value, "panicking " + std::to_string(n) + ": got " + async_jumps::shown((*got)));
            return core::doneResult();
          case 3:
            try {
              *got = core::get_promise_result_sync((*awaited));
              *caseIndex = 2;
            } catch (core::TemperBubble const &) {
              *caseIndex = 1;
            }
            break;
          default:
            return core::doneResult();
        }
      }
    };
    return core::safe_adapt_generator_fn<std::shared_ptr<core::Empty>>(convertedCoroutine);
  };
  core::async_run(fn);
}

static void summing(int32_t last) {
  auto fn = [=]() -> std::shared_ptr<core::SafeGenerator<std::shared_ptr<core::Empty>>> {
    std::shared_ptr<int32_t> caseIndex = std::make_shared<int32_t>(0);
    std::shared_ptr<int32_t> sum = std::make_shared<int32_t>(0);
    std::shared_ptr<int32_t> i = std::make_shared<int32_t>(0);
    std::shared_ptr<int32_t> got = std::make_shared<int32_t>(0);
    std::shared_ptr<int32_t> got2 = std::make_shared<int32_t>(0);
    std::shared_ptr<std::shared_ptr<core::Promise<int32_t>>> awaited = std::make_shared<std::shared_ptr<core::Promise<int32_t>>>(nullptr);
    std::shared_ptr<std::shared_ptr<core::Promise<int32_t>>> awaited2 = std::make_shared<std::shared_ptr<core::Promise<int32_t>>>(nullptr);
    auto convertedCoroutine = [=](std::shared_ptr<core::SafeGenerator<std::shared_ptr<core::Empty>>> generator) -> std::shared_ptr<core::GeneratorResult<std::shared_ptr<core::Empty>>> {
      while (true) {
        int32_t caseIndexLocal = (*caseIndex);
        *caseIndex = -1;
        switch (caseIndexLocal) {
          case 0:
            *sum = 0;
            *caseIndex = 3;
            break;
          case 1:
            *sum = core::Int::neg((*sum));
            *caseIndex = 2;
            break;
          case 2:
            core::Console::log(temper_globals::console.value, "summing to " + std::to_string(last) + ": " + std::to_string((*sum)));
            return core::doneResult();
          case 3:
            try {
              *i = 3;
              *caseIndex = 4;
            } catch (core::TemperBubble const &) {
              *caseIndex = 1;
            }
            break;
          case 4:
            try {
              if ((*i) >= last) {
                *caseIndex = 5;
              } else {
                *caseIndex = 6;
              }
            } catch (core::TemperBubble const &) {
              *caseIndex = 1;
            }
            break;
          case 5:
            try {
              *awaited = soon((*i));
              *caseIndex = 7;
              core::awake_upon((*awaited), generator);
              return core::ValueResult<std::shared_ptr<core::Empty>>::make(core::empty());
            } catch (core::TemperBubble const &) {
              *caseIndex = 1;
            }
            break;
          case 6:
            try {
              if ((*sum) > 11) {
                *caseIndex = 8;
              } else {
                *caseIndex = 9;
              }
            } catch (core::TemperBubble const &) {
              *caseIndex = 1;
            }
            break;
          case 7:
            try {
              *got = core::get_promise_result_sync((*awaited));
              *sum = core::Int::add((*sum), (*got));
              *i = core::Int::sub((*i), 1);
              *caseIndex = 4;
            } catch (core::TemperBubble const &) {
              *caseIndex = 1;
            }
            break;
          case 8:
            try {
              *awaited2 = soon(50);
              *caseIndex = 10;
              core::awake_upon((*awaited2), generator);
              return core::ValueResult<std::shared_ptr<core::Empty>>::make(core::empty());
            } catch (core::TemperBubble const &) {
              *caseIndex = 1;
            }
            break;
          case 9:
            try {
              *caseIndex = 2;
            } catch (core::TemperBubble const &) {
              *caseIndex = 1;
            }
            break;
          case 10:
            try {
              *got2 = core::get_promise_result_sync((*awaited2));
              *sum = core::Int::add((*sum), (*got2));
              *caseIndex = 9;
            } catch (core::TemperBubble const &) {
              *caseIndex = 1;
            }
            break;
          default:
            return core::doneResult();
        }
      }
    };
    return core::safe_adapt_generator_fn<std::shared_ptr<core::Empty>>(convertedCoroutine);
  };
  core::async_run(fn);
}

std::shared_ptr<Meter> Meter::make(core::Str const & name) {
  std::shared_ptr<Meter> self = std::make_shared<Meter>();
  self->name = name;
  self->total = 0;
  return self;
}

void Meter::add(int32_t n) {
  std::shared_ptr<Meter> self = shared_from_this();
  auto fn = [=]() -> std::shared_ptr<core::SafeGenerator<std::shared_ptr<core::Empty>>> {
    std::shared_ptr<int32_t> caseIndex = std::make_shared<int32_t>(0);
    std::shared_ptr<int32_t> got = std::make_shared<int32_t>(0);
    std::shared_ptr<std::shared_ptr<core::Promise<int32_t>>> awaited = std::make_shared<std::shared_ptr<core::Promise<int32_t>>>(nullptr);
    auto convertedCoroutine = [=](std::shared_ptr<core::SafeGenerator<std::shared_ptr<core::Empty>>> generator) -> std::shared_ptr<core::GeneratorResult<std::shared_ptr<core::Empty>>> {
      while (true) {
        int32_t caseIndexLocal = (*caseIndex);
        *caseIndex = -1;
        switch (caseIndexLocal) {
          case 0:
            try {
              *awaited = soon(n);
              *caseIndex = 3;
              core::awake_upon((*awaited), generator);
              return core::ValueResult<std::shared_ptr<core::Empty>>::make(core::empty());
            } catch (core::TemperBubble const &) {
              *caseIndex = 1;
            }
            break;
          case 1:
            *got = 0;
            *caseIndex = 2;
            break;
          case 2:
            self->total = core::Int::add(self->total, (*got));
            core::Console::log(temper_globals::console.value, self->name + " " + std::to_string(self->total));
            return core::doneResult();
          case 3:
            try {
              *got = core::get_promise_result_sync((*awaited));
              *caseIndex = 2;
            } catch (core::TemperBubble const &) {
              *caseIndex = 1;
            }
            break;
          default:
            return core::doneResult();
        }
      }
    };
    return core::safe_adapt_generator_fn<std::shared_ptr<core::Empty>>(convertedCoroutine);
  };
  core::async_run(fn);
}

int32_t Meter::get_total() {
  return this->total;
}

std::shared_ptr<Gauge> Gauge::make(int32_t level) {
  std::shared_ptr<Gauge> self = std::make_shared<Gauge>();
  self->level = level;
  return self;
}

void Gauge::fill(int32_t n) {
  std::shared_ptr<Gauge> self = shared_from_this();
  auto fn = [=]() -> std::shared_ptr<core::SafeGenerator<std::shared_ptr<core::Empty>>> {
    std::shared_ptr<int32_t> caseIndex = std::make_shared<int32_t>(0);
    std::shared_ptr<int32_t> t = std::make_shared<int32_t>(0);
    std::shared_ptr<std::shared_ptr<core::Promise<int32_t>>> awaited = std::make_shared<std::shared_ptr<core::Promise<int32_t>>>(nullptr);
    auto convertedCoroutine = [=](std::shared_ptr<core::SafeGenerator<std::shared_ptr<core::Empty>>> generator) -> std::shared_ptr<core::GeneratorResult<std::shared_ptr<core::Empty>>> {
      while (true) {
        int32_t caseIndexLocal = (*caseIndex);
        *caseIndex = -1;
        switch (caseIndexLocal) {
          case 0:
            try {
              *awaited = soon(n);
              *caseIndex = 3;
              core::awake_upon((*awaited), generator);
              return core::ValueResult<std::shared_ptr<core::Empty>>::make(core::empty());
            } catch (core::TemperBubble const &) {
              *caseIndex = 1;
            }
            break;
          case 1:
            *t = -1;
            *caseIndex = 2;
            break;
          case 2:
            self->level = (*t);
            core::Console::log(temper_globals::console.value, "gauge " + std::to_string(self->level));
            return core::doneResult();
          case 3:
            try {
              *t = core::get_promise_result_sync((*awaited));
              *caseIndex = 2;
            } catch (core::TemperBubble const &) {
              *caseIndex = 1;
            }
            break;
          default:
            return core::doneResult();
        }
      }
    };
    return core::safe_adapt_generator_fn<std::shared_ptr<core::Empty>>(convertedCoroutine);
  };
  core::async_run(fn);
}

int32_t Gauge::get_level() {
  return this->level;
}

static std::shared_ptr<core::Promise<int32_t>> pause() {
  return soon(1);
}

void global_init_init() {
  core::init_once([] {
    temper_globals::console.construct();
    temper_globals::console.value = core::Console::get_console();
    auto fn = []() -> std::shared_ptr<core::SafeGenerator<std::shared_ptr<core::Empty>>> {
      std::shared_ptr<int32_t> caseIndex = std::make_shared<int32_t>(0);
      std::shared_ptr<std::shared_ptr<std::vector<Step>>> steps = std::make_shared<std::shared_ptr<std::vector<Step>>>(nullptr);
      std::shared_ptr<int32_t> turns = std::make_shared<int32_t>(0);
      std::shared_ptr<int32_t> i = std::make_shared<int32_t>(0);
      std::shared_ptr<int32_t> j = std::make_shared<int32_t>(0);
      std::shared_ptr<int32_t> more = std::make_shared<int32_t>(0);
      std::shared_ptr<std::shared_ptr<core::Promise<int32_t>>> awaited = std::make_shared<std::shared_ptr<core::Promise<int32_t>>>(nullptr);
      auto convertedCoroutine = [=](std::shared_ptr<core::SafeGenerator<std::shared_ptr<core::Empty>>> generator) -> std::shared_ptr<core::GeneratorResult<std::shared_ptr<core::Empty>>> {
        while (true) {
          int32_t caseIndexLocal = (*caseIndex);
          *caseIndex = -1;
          switch (caseIndexLocal) {
            case 0:
              *steps = core::List::make<Step>([]() -> void { returning(1); }, []() -> void { returning(-1); }, []() -> void { branching(1); }, []() -> void { branching(3); }, []() -> void { bubbling(1); }, []() -> void { bubbling(-1); }, []() -> void { panicking(1); }, []() -> void { summing(1); }, []() -> void { summing(-1); }, []() -> void { Meter::make(TEMPER_STR("meter"))->add(4); }, []() -> void { Gauge::make(0)->fill(6); });
              *turns = 0;
              *i = 0;
              *caseIndex = 1;
              break;
            case 1:
              if ((*i) < core::List::length<Step>((*steps))) {
                *caseIndex = 2;
              } else {
                *caseIndex = 3;
              }
              break;
            case 2:
              core::List::get<Step>((*steps), (*i))();
              *j = 0;
              *caseIndex = 4;
              break;
            case 3:
              core::Console::log(temper_globals::console.value, "after " + std::to_string((*turns)) + " turns");
              return core::doneResult();
            case 4:
              if ((*j) < 12) {
                *caseIndex = 5;
              } else {
                *caseIndex = 6;
              }
              break;
            case 5:
              try {
                *awaited = pause();
                *caseIndex = 9;
                core::awake_upon((*awaited), generator);
                return core::ValueResult<std::shared_ptr<core::Empty>>::make(core::empty());
              } catch (core::TemperBubble const &) {
                *caseIndex = 7;
              }
              break;
            case 6:
              *i = core::Int::add((*i), 1);
              *caseIndex = 1;
              break;
            case 7:
              *more = 0;
              *caseIndex = 8;
              break;
            case 8:
              *turns = core::Int::add((*turns), (*more));
              *j = core::Int::add((*j), 1);
              *caseIndex = 4;
              break;
            case 9:
              try {
                *more = core::get_promise_result_sync((*awaited));
                *caseIndex = 8;
              } catch (core::TemperBubble const &) {
                *caseIndex = 7;
              }
              break;
            default:
              return core::doneResult();
          }
        }
      };
      return core::safe_adapt_generator_fn<std::shared_ptr<core::Empty>>(convertedCoroutine);
    };
    core::async_run(fn);
  });
}

}  // namespace async_jumps
