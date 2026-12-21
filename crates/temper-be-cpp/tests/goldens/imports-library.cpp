// init.hpp
#pragma once

#include <cstdint>
#include <modules/core.hpp>
#include <modules/helpers.hpp>
#include <renamed/init.hpp>
#include <modules/init.hpp>

namespace imports_library {

// Runs the module's top level, once. Exported functions, constructors,
// static functions, and accessors run it first, so calling it is
// optional.
void global_init_init();

int32_t both(int32_t n);
int32_t viaRule(modules::Rule const & rule);

}  // namespace imports_library

// init.cpp
#include <imports-library/init.hpp>

#include <temper-core/str.hpp>
#include <temper-core/list.hpp>
#include <temper-core/module_init.hpp>
#include <temper-core/boolean.hpp>
#include <temper-core/int.hpp>
#include <temper-core/console.hpp>
#include <memory>
#include <string>
#include <vector>

namespace imports_library {

namespace core = temper::core;

namespace temper_globals {

static core::GlobalSlot<core::Str> spoken;

}  // namespace temper_globals

int32_t both(int32_t n) {
  global_init_init();
  int32_t int32 = modules::sum(n);
  return core::Int::add(core::Int::add(int32, modules::twice(n)), modules::temper_globals::base.value);
}

int32_t viaRule(modules::Rule const & rule) {
  global_init_init();
  return modules::applied(rule, 1);
}

void global_init_init() {
  core::init_once([] {
    temper_globals::spoken.construct();
    modules::global_init_core();
    modules::global_init_helpers();
    renamed::global_init_init();
    modules::global_init_init();
    std::shared_ptr<core::Console::Type> console = core::Console::get_console();
    core::Console::log(console, "both " + std::to_string(both(2)));
    std::shared_ptr<modules::Ratio> third = modules::Ratio::make(1, 3);
    core::Str value = "ratio " + core::Boolean::toString(third->eq(modules::Ratio::make(3, 9))) + " ";
    core::Str value2 = value;
    std::shared_ptr<modules::Ratio> left = modules::ratioOf(2, 6);
    bool boolean = left == nullptr ? false : left->eq(third);
    std::shared_ptr<modules::Ratio> left2 = modules::ratioOf(1, 0);
    core::Console::log(console, value2 + core::Boolean::toString(boolean) + " " + core::Boolean::toString(left2 == nullptr ? false : left2->eq(third)));
    int32_t ruledBy = imports_library::viaRule([](int32_t x) -> int32_t { return core::Int::mul(x, 5); });
    core::Console::log(console, "viaRule " + std::to_string(ruledBy));
    bool going = true;
    temper_globals::spoken.value = "spoken " + std::to_string(ruledBy);
    core::Str string;
    if (going) {
      core::Str value3 = temper_globals::spoken.value;
      string = modules::keptText(value3, []() -> void { temper_globals::spoken.value = TEMPER_STR("z"); });
    } else {
      string = TEMPER_STR("none");
    }
    core::Str keptThere = string;
    core::Console::log(console, "keptText " + keptThere + " " + temper_globals::spoken.value);
    modules::Rule added = modules::ruleOf(2);
    std::shared_ptr<std::vector<modules::Rule>> rules = core::List::make<modules::Rule>(added, modules::ruleOf(3));
    int32_t int32 = added(1);
    core::Console::log(console, "ruleOf " + std::to_string(int32) + " " + std::to_string(modules::applied(core::List::get<modules::Rule>(rules, 1), 1)));
    std::shared_ptr<renamed::Checked> checked = renamed::Checked::make(renamed::lambda(renamed::temper_globals::native.value));
    int32_t value4 = checked->delete_();
    core::Console::log(console, "renamed " + std::to_string(value4) + " " + std::to_string(checked->get_local()) + " " + std::to_string(checked->end));
    std::shared_ptr<renamed::Builtins> b = renamed::Builtins::make(4);
    int32_t value5 = b->get(1);
    int32_t value6 = b->set(3);
    int32_t value7 = b->map(5);
    core::Str value8 = b->format();
    int32_t value9 = b->get_int_();
    core::Console::log(console, "builtins " + std::to_string(b->hash) + " " + std::to_string(value5) + " " + std::to_string(value6) + " " + std::to_string(value7) + " " + value8 + " " + std::to_string(value9) + " " + std::to_string(b->later()));
    core::Console::log(console, b->print());
  });
}

}  // namespace imports_library
