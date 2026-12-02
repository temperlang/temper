// init.hpp
#pragma once

#include <temper-core/str.hpp>
#include <temper-core/failure.hpp>
#include <cstdint>
#include <memory>

namespace panic_causes_uncaught_error_rethrown {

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

}  // namespace panic_causes_uncaught_error_rethrown

// init.cpp
#include <panic-causes-uncaught-error-rethrown/init.hpp>

#include <temper-core/module_init.hpp>
#include <temper-core/console.hpp>
#include <temper-core/expected.hpp>
#include <string>

namespace panic_causes_uncaught_error_rethrown {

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

static core::Expected<int32_t, std::shared_ptr<NotPositive>> zero() {
  return core::unexpected(NotPositive::make(0));
}

static core::Expected<int32_t, std::shared_ptr<NotPositive>> again(int32_t n) {
  auto positiveResult = positive(n);
  if (positiveResult.has_value()) {
    return *positiveResult;
  } else {
    std::shared_ptr<NotPositive> e = positiveResult.error();
    auto zeroResult = zero();
    if (zeroResult.has_value()) {
      return *zeroResult;
    } else {
      return core::unexpected(e);
    }
  }
}

static core::Expected<int32_t, std::shared_ptr<NotPositive>> twice(int32_t n) {
  auto againResult = again(n);
  if (againResult.has_value()) {
    return *againResult;
  } else {
    std::shared_ptr<NotPositive> e = againResult.error();
    return core::unexpected(e);
  }
}

void global_init_init() {
  core::init_once([] {
    std::shared_ptr<core::Console::Type> console = core::Console::get_console();
    core::Console::log(console, TEMPER_STR("before"));
    auto twiceResult = twice(-1);
    if (!twiceResult.has_value()) {
      core::uncaught_failure(twiceResult.error());
    }
    core::Console::log(console, TEMPER_STR("after"));
  });
}

}  // namespace panic_causes_uncaught_error_rethrown
