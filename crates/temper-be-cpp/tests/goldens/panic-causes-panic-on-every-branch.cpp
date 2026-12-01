// init.hpp
#pragma once

namespace panic_causes_panic_on_every_branch {

// Runs the module's top level, once. Exported functions, constructors,
// static functions, and accessors run it first, so calling it is
// optional.
void global_init_init();

}  // namespace panic_causes_panic_on_every_branch

// init.cpp
#include <panic-causes-panic-on-every-branch/init.hpp>

#include <temper-core/temper_panic.hpp>
#include <temper-core/nullable_param.hpp>
#include <temper-core/str.hpp>
#include <temper-core/module_init.hpp>
#include <temper-core/console.hpp>
#include <cstdint>
#include <memory>

namespace panic_causes_panic_on_every_branch {

namespace core = temper::core;

static core::NullableParam<int32_t> positive(int32_t n) {
  if (n <= 0) {
    return nullptr;
  }
  return n;
}

void global_init_init() {
  core::init_once([] {
    std::shared_ptr<core::Console::Type> console = core::Console::get_console();
    core::Console::log(console, TEMPER_STR("before"));
    core::NullableParam<int32_t> subject = positive(1);
    int32_t k = subject == nullptr ? 0 : subject.value;
    if (k > 0) {
      core::panic();
    } else {
      {
        core::NullableParam<int32_t> subject2 = positive(-1);
        if (subject2 == nullptr) {
          core::panic();
        }
      }
      core::panic();
    }
  });
}

}  // namespace panic_causes_panic_on_every_branch
