// init.hpp
#pragma once

#include <temper-core/str.hpp>
#include <temper-core/failure.hpp>
#include <cstdint>
#include <memory>

namespace panic_causes_panic_in_orelse_whose_body_throws_and_jumps {

// Runs the module's top level, once. Exported functions, constructors,
// static functions, and accessors run it first, so calling it is
// optional.
void global_init_init();

struct Problem;
struct NotPositive;

struct Problem : public virtual temper::core::Failure {};

struct NotPositive : public virtual Problem {
  int32_t n;
  static std::shared_ptr<NotPositive> make(int32_t n);
  temper::core::Str get_message() const override;
  int32_t get_n() const;
};

}  // namespace panic_causes_panic_in_orelse_whose_body_throws_and_jumps

// init.cpp
#include <panic-causes-panic-in-orelse-whose-body-throws-and-jumps/init.hpp>

#include <temper-core/list.hpp>
#include <temper-core/module_init.hpp>
#include <temper-core/int.hpp>
#include <temper-core/console.hpp>
#include <string>
#include <vector>

namespace panic_causes_panic_in_orelse_whose_body_throws_and_jumps {

namespace core = temper::core;

namespace temper_globals {

static core::GlobalSlot<std::shared_ptr<core::Console::Type>> console;

}  // namespace temper_globals

std::shared_ptr<NotPositive> NotPositive::make(int32_t n) {
  std::shared_ptr<NotPositive> self = std::make_shared<NotPositive>();
  self->n = n;
  return self;
}

core::Str NotPositive::get_message() const {
  return "not positive (n: " + std::to_string(this->n) + ")";
}

int32_t NotPositive::get_n() const {
  return this->n;
}

static int32_t noisy(int32_t n) {
  core::Console::log(temper_globals::console.value, "made " + std::to_string(n));
  return n;
}

static int32_t first(std::shared_ptr<std::vector<int32_t>> const & ns) {
  int32_t found = 0;
  {
    int32_t i = 0;
    while (i < core::List::length<int32_t>(ns)) {
      int32_t n = core::List::get<int32_t>(ns, i);
      std::shared_ptr<NotPositive> failure;
      {
        if (n <= 0) {
          failure = NotPositive::make(noisy(n));
          goto caught;
        }
        if (found > 0) {
          break;
        }
        found = n;
      }
      goto handled;
      caught:;
      {
        core::panic_caused_by(failure);
      }
      handled:;
      i = core::Int::add(i, 1);
    }
  }
  return found;
}

void global_init_init() {
  core::init_once([] {
    temper_globals::console.construct();
    temper_globals::console.value = core::Console::get_console();
    core::Console::log(temper_globals::console.value, TEMPER_STR("before"));
    core::Console::log(temper_globals::console.value, "after " + std::to_string(panic_causes_panic_in_orelse_whose_body_throws_and_jumps::first(core::List::make<int32_t>(1, -2))));
  });
}

}  // namespace panic_causes_panic_in_orelse_whose_body_throws_and_jumps
