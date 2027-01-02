// init.hpp
#pragma once

#include <temper-core/str.hpp>
#include <cstdint>
#include <memory>
#include <modules/helpers.hpp>
#include <modules/core.hpp>
#include <renamed/init.hpp>
#include <modules/state.hpp>
#include <modules/init.hpp>

namespace imports_library {

// Runs the module's top level, once. Exported functions, constructors,
// static functions, and accessors run it first, so calling it is
// optional.
void global_init_init();

struct Barrel;
struct Drum;

struct Barrel : public virtual modules::Tank {
  temper::core::Str name;
  int32_t size;
  int32_t level;
  static std::shared_ptr<Barrel> make(temper::core::Str const & name, int32_t size, int32_t level);
  int32_t drain() override;
  temper::core::Str get_name() const override;
  int32_t get_size() const override;
  int32_t get_level() override;
  void set_level(int32_t value) override;
};

struct Drum : public virtual modules::Tank {
  int32_t held;
  static std::shared_ptr<Drum> make();
  temper::core::Str get_name() const override;
  int32_t get_size() const override;
  int32_t get_level() override;
  void set_level(int32_t newLevel) override;
  int32_t drain() override;
};

int32_t both(int32_t n);
int32_t viaRule(modules::Rule const & rule);

}  // namespace imports_library

// init.cpp
#include <imports-library/init.hpp>

#include <temper-core/list.hpp>
#include <temper-core/module_init.hpp>
#include <temper-core/casting.hpp>
#include <temper-core/boolean.hpp>
#include <temper-core/int.hpp>
#include <temper-core/console.hpp>
#include <string>
#include <vector>

namespace imports_library {

namespace core = temper::core;

int32_t both(int32_t n) {
  global_init_init();
  int32_t int32 = modules::sum(n);
  return core::Int::add(core::Int::add(int32, modules::twice(n)), modules::temper_globals::base.value);
}

int32_t viaRule(modules::Rule const & rule) {
  global_init_init();
  return modules::applied(rule, 1);
}

std::shared_ptr<Barrel> Barrel::make(core::Str const & name, int32_t size, int32_t level) {
  std::shared_ptr<Barrel> self = std::make_shared<Barrel>();
  self->name = name;
  self->size = size;
  self->level = level;
  return self;
}

int32_t Barrel::drain() {
  this->level = core::Int::sub(this->level, 1);
  return this->level;
}

core::Str Barrel::get_name() const {
  return this->name;
}

int32_t Barrel::get_size() const {
  return this->size;
}

int32_t Barrel::get_level() {
  return this->level;
}

void Barrel::set_level(int32_t value) {
  this->level = value;
}

std::shared_ptr<Drum> Drum::make() {
  std::shared_ptr<Drum> self = std::make_shared<Drum>();
  self->held = 0;
  return self;
}

core::Str Drum::get_name() const {
  return TEMPER_STR("d");
}

int32_t Drum::get_size() const {
  return 5;
}

int32_t Drum::get_level() {
  return this->held;
}

void Drum::set_level(int32_t newLevel) {
  this->held = newLevel;
}

int32_t Drum::drain() {
  return 0;
}

void global_init_init() {
  core::init_once([] {
    modules::global_init_helpers();
    modules::global_init_core();
    renamed::global_init_init();
    modules::global_init_state();
    modules::global_init_init();
    std::shared_ptr<core::Console::Type> console = core::Console::get_console();
    core::Console::log(console, "both " + std::to_string(both(2)));
    std::shared_ptr<modules::Ratio> third = modules::Ratio::make(1, 3);
    core::Str string = "ratio " + core::Boolean::toString(third->eq(modules::Ratio::make(3, 9))) + " ";
    core::Str value = string;
    std::shared_ptr<modules::Ratio> left = modules::ratioOf(2, 6);
    bool boolean = left == nullptr ? false : left->eq(third);
    std::shared_ptr<modules::Ratio> left2 = modules::ratioOf(1, 0);
    core::Console::log(console, value + core::Boolean::toString(boolean) + " " + core::Boolean::toString(left2 == nullptr ? false : left2->eq(third)));
    int32_t ruledBy = imports_library::viaRule([](int32_t x) -> int32_t { return core::Int::mul(x, 5); });
    core::Console::log(console, "viaRule " + std::to_string(ruledBy));
    modules::Rule added = modules::ruleOf(2);
    std::shared_ptr<std::vector<modules::Rule>> rules = core::List::make<modules::Rule>(added, modules::ruleOf(3));
    int32_t int32 = added(1);
    core::Console::log(console, "ruleOf " + std::to_string(int32) + " " + std::to_string(modules::applied(core::List::get<modules::Rule>(rules, 1), 1)));
    int32_t value2 = modules::filled(core::to_base<modules::Tank>(Barrel::make(TEMPER_STR("b"), 8, 0)));
    core::Console::log(console, "filled " + std::to_string(value2) + " " + std::to_string(modules::filled(core::to_base<modules::Tank>(Drum::make()))));
    std::shared_ptr<renamed::Checked> checked = renamed::Checked::make(renamed::lambda(renamed::temper_globals::native.value));
    int32_t value3 = checked->delete_();
    core::Console::log(console, "renamed " + std::to_string(value3) + " " + std::to_string(checked->get_local()) + " " + std::to_string(checked->end));
    std::shared_ptr<renamed::Builtins> b = renamed::Builtins::make(4);
    int32_t value4 = b->get(1);
    int32_t value5 = b->set(3);
    int32_t value6 = b->map(5);
    core::Str value7 = b->format();
    int32_t value8 = b->get_int_();
    core::Console::log(console, "builtins " + std::to_string(b->hash) + " " + std::to_string(value4) + " " + std::to_string(value5) + " " + std::to_string(value6) + " " + value7 + " " + std::to_string(value8) + " " + std::to_string(b->later()));
    core::Console::log(console, b->print());
    std::shared_ptr<modules::Spot> spread = modules::Spot::make(3, 4);
    std::shared_ptr<modules::Spot> far = modules::Spot::make(9, spread->y);
    core::Console::log(console, "spot far " + std::to_string(far->x) + " " + std::to_string(far->y));
  });
}

}  // namespace imports_library
