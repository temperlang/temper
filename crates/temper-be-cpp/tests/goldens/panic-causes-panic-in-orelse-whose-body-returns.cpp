// init.hpp
#pragma once

#include <temper-core/str.hpp>
#include <temper-core/failure.hpp>
#include <cstdint>
#include <memory>

namespace panic_causes_panic_in_orelse_whose_body_returns {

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

}  // namespace panic_causes_panic_in_orelse_whose_body_returns

// init.cpp
#include <panic-causes-panic-in-orelse-whose-body-returns/init.hpp>

#include <temper-core/module_init.hpp>
#include <temper-core/console.hpp>
#include <temper-core/expected.hpp>
#include <string>

namespace panic_causes_panic_in_orelse_whose_body_returns {

namespace core = temper::core;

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

static core::Expected<int32_t, std::shared_ptr<NotPositive>> positive(int32_t n) {
  if (n <= 0) {
    return core::unexpected(NotPositive::make(n));
  }
  return n;
}

static int32_t checked(int32_t n) {
  auto positiveResult = positive(n);
  if (positiveResult.has_value()) {
    int32_t p = *positiveResult;
    if (p == 1) {
      return 0;
    }
  } else {
    core::panic_caused_by(positiveResult.error());
  }
  return n;
}

void global_init_init() {
  core::init_once([] {
    std::shared_ptr<core::Console::Type> console = core::Console::get_console();
    core::Console::log(console, TEMPER_STR("before"));
    core::Console::log(console, "after " + std::to_string(checked(-1)));
  });
}

}  // namespace panic_causes_panic_in_orelse_whose_body_returns
