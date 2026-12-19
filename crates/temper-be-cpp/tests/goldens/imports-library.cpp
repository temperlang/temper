// init.hpp
#pragma once

#include <temper-core/str.hpp>
#include <temper-core/base_types.hpp>
#include <temper-core/expected.hpp>
#include <cstdint>
#include <functional>
#include <memory>
#include <modules/init.hpp>
#include <modules/core.hpp>
#include <modules/helpers.hpp>
#include <renamed/init.hpp>

namespace imports_library {

// Runs the module's top level, once. Exported functions, constructors,
// static functions, and accessors run it first, so calling it is
// optional.
void global_init_init();

struct Joined;
struct Chained;
struct Plain;
struct OnlySteps;

struct Joined : public virtual modules::Applies, public virtual modules::On<std::function<temper::core::Expected<temper::core::Str, temper::core::Never>(temper::core::Str)>> {
  temper::core::Str s;
  static std::shared_ptr<Joined> make(temper::core::Str const & s);
  temper::core::Str apply(std::function<temper::core::Str(temper::core::Str)> const & f) const override;
  temper::core::Str apply(std::function<temper::core::Expected<temper::core::Str, temper::core::Never>(temper::core::Str)> f) const override;
  temper::core::Str get_s() const;
};

struct Chained : public virtual modules::Again, public virtual modules::Applies {
  temper::core::Str s;
  static std::shared_ptr<Chained> make(temper::core::Str const & s);
  temper::core::Str apply(std::function<temper::core::Str(temper::core::Str)> const & f) const override;
  temper::core::Str apply(std::function<temper::core::Expected<temper::core::Str, temper::core::Never>(temper::core::Str)> f) const override;
  temper::core::Str get_s() const;
};

struct Plain : public virtual modules::Plainly {
  temper::core::Str s;
  static std::shared_ptr<Plain> make(temper::core::Str const & s);
  temper::core::Str apply(std::function<temper::core::Expected<temper::core::Str, temper::core::Never>(temper::core::Str)> f) const override;
  temper::core::Str get_s() const;
};

struct OnlySteps : public virtual modules::Steps {
  temper::core::Str s;
  static std::shared_ptr<OnlySteps> make(temper::core::Str const & s);
  temper::core::Str apply(std::function<temper::core::Str(temper::core::Str)> const & f) const override;
  temper::core::Str get_s() const;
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

std::shared_ptr<Joined> Joined::make(core::Str const & s) {
  global_init_init();
  std::shared_ptr<Joined> self = std::make_shared<Joined>();
  self->s = s;
  return self;
}

core::Str Joined::apply(std::function<core::Str(core::Str)> const & f) const {
  std::function<core::Expected<core::Str, core::Never>(core::Str)> f2 = std::function<core::Expected<core::Str, core::Never>(core::Str)>([f = f](core::Str a0) -> core::Expected<core::Str, core::Never> { return f(a0); });
  return *f2(this->s) + "j";
}

core::Str Joined::apply(std::function<core::Expected<core::Str, core::Never>(core::Str)> f) const {
  return this->apply(std::function<core::Str(core::Str)>([f = f](core::Str a0) -> core::Str { return *f(a0); }));
}

core::Str Joined::get_s() const {
  return this->s;
}

std::shared_ptr<Chained> Chained::make(core::Str const & s) {
  global_init_init();
  std::shared_ptr<Chained> self = std::make_shared<Chained>();
  self->s = s;
  return self;
}

core::Str Chained::apply(std::function<core::Str(core::Str)> const & f) const {
  std::function<core::Expected<core::Str, core::Never>(core::Str)> f2 = std::function<core::Expected<core::Str, core::Never>(core::Str)>([f = f](core::Str a0) -> core::Expected<core::Str, core::Never> { return f(a0); });
  return *f2(this->s) + "c";
}

core::Str Chained::apply(std::function<core::Expected<core::Str, core::Never>(core::Str)> f) const {
  return this->apply(std::function<core::Str(core::Str)>([f = f](core::Str a0) -> core::Str { return *f(a0); }));
}

core::Str Chained::get_s() const {
  return this->s;
}

std::shared_ptr<Plain> Plain::make(core::Str const & s) {
  global_init_init();
  std::shared_ptr<Plain> self = std::make_shared<Plain>();
  self->s = s;
  return self;
}

core::Str Plain::apply(std::function<core::Expected<core::Str, core::Never>(core::Str)> f) const {
  return *f(this->s) + "p";
}

core::Str Plain::get_s() const {
  return this->s;
}

std::shared_ptr<OnlySteps> OnlySteps::make(core::Str const & s) {
  global_init_init();
  std::shared_ptr<OnlySteps> self = std::make_shared<OnlySteps>();
  self->s = s;
  return self;
}

core::Str OnlySteps::apply(std::function<core::Str(core::Str)> const & f) const {
  std::function<core::Expected<core::Str, core::Never>(core::Str)> f2 = std::function<core::Expected<core::Str, core::Never>(core::Str)>([f = f](core::Str a0) -> core::Expected<core::Str, core::Never> { return f(a0); });
  return *f2(this->s) + "o";
}

core::Str OnlySteps::get_s() const {
  return this->s;
}

void global_init_init() {
  core::init_once([] {
    modules::global_init_init();
    modules::global_init_core();
    modules::global_init_helpers();
    renamed::global_init_init();
    std::shared_ptr<core::Console::Type> console = core::Console::get_console();
    core::Console::log(console, "both " + std::to_string(both(2)));
    std::shared_ptr<modules::Ratio> third = modules::Ratio::make(1, 3);
    core::Str value = "ratio " + core::Boolean::toString(third->eq(modules::Ratio::make(3, 9))) + " ";
    core::Str value2 = value;
    std::shared_ptr<modules::Ratio> left = modules::ratioOf(2, 6);
    core::Str string = value2 + core::Boolean::toString(left == nullptr ? false : left->eq(third)) + " ";
    core::Str value3 = string;
    std::shared_ptr<modules::Ratio> left2 = modules::ratioOf(1, 0);
    core::Console::log(console, value3 + core::Boolean::toString(left2 == nullptr ? false : left2->eq(third)));
    int32_t ruledBy = imports_library::viaRule([](int32_t x) -> int32_t { return core::Int::mul(x, 5); });
    core::Console::log(console, "viaRule " + std::to_string(ruledBy));
    modules::Rule added = modules::ruleOf(2);
    std::shared_ptr<std::vector<modules::Rule>> rules = core::List::make<modules::Rule>(added, modules::ruleOf(3));
    int32_t int32 = added(1);
    core::Console::log(console, "ruleOf " + std::to_string(int32) + " " + std::to_string(modules::applied(core::List::get<modules::Rule>(rules, 1), 1)));
    std::function<core::Expected<core::Str, core::Never>(core::Str)> doubled = [](core::Str x) -> core::Expected<core::Str, core::Never> { return x + "d"; };
    std::shared_ptr<Joined> joined = Joined::make(TEMPER_STR("b"));
    core::Str fived = joined->apply(std::function<core::Str(core::Str)>([](core::Str x) -> core::Str { return x + "5"; }));
    core::Str value4 = modules::viaApplies(core::to_base<modules::Applies>(joined));
    core::Str value5 = modules::viaOn<std::function<core::Expected<core::Str, core::Never>(core::Str)>>(core::to_base<modules::On<std::function<core::Expected<core::Str, core::Never>(core::Str)>>>(joined), doubled);
    core::Console::log(console, "joined " + value4 + " " + value5 + " " + joined->apply(std::function<core::Str(core::Str)>([f = doubled](core::Str a0) -> core::Str { return *f(a0); })) + " " + fived);
    std::shared_ptr<Chained> chained = Chained::make(TEMPER_STR("c"));
    core::Str value6 = modules::viaAgain(core::to_base<modules::Again>(chained));
    core::Str value7 = modules::viaApplies(core::to_base<modules::Applies>(chained));
    core::Str value8 = modules::viaOn<std::function<core::Expected<core::Str, core::Never>(core::Str)>>(core::to_base<modules::On<std::function<core::Expected<core::Str, core::Never>(core::Str)>>>(chained), doubled);
    core::Console::log(console, "chained " + value6 + " " + value7 + " " + value8 + " " + chained->apply(std::function<core::Str(core::Str)>([f = doubled](core::Str a0) -> core::Str { return *f(a0); })));
    std::shared_ptr<Plain> plain = Plain::make(TEMPER_STR("p"));
    core::Str value9 = modules::viaPlainly(core::to_base<modules::Plainly>(plain));
    core::Str value10 = modules::viaOn<std::function<core::Expected<core::Str, core::Never>(core::Str)>>(core::to_base<modules::On<std::function<core::Expected<core::Str, core::Never>(core::Str)>>>(plain), doubled);
    core::Console::log(console, "plainly " + value9 + " " + value10 + " " + plain->apply(doubled));
    std::shared_ptr<OnlySteps> onlySteps = OnlySteps::make(TEMPER_STR("o"));
    core::Str value11 = modules::viaSteps(core::to_base<modules::Steps>(onlySteps));
    core::Console::log(console, "steps " + value11 + " " + onlySteps->apply(std::function<core::Str(core::Str)>([f = doubled](core::Str a0) -> core::Str { return *f(a0); })));
    std::shared_ptr<renamed::Checked> checked = renamed::Checked::make(renamed::lambda(renamed::temper_globals::native.value));
    int32_t value12 = checked->delete_();
    core::Console::log(console, "renamed " + std::to_string(value12) + " " + std::to_string(checked->get_local()) + " " + std::to_string(checked->end));
    std::shared_ptr<renamed::Builtins> b = renamed::Builtins::make(4);
    int32_t value13 = b->get(1);
    int32_t value14 = b->set(3);
    int32_t value15 = b->map(5);
    core::Str value16 = b->format();
    int32_t value17 = b->get_int_();
    core::Console::log(console, "builtins " + std::to_string(b->hash) + " " + std::to_string(value13) + " " + std::to_string(value14) + " " + std::to_string(value15) + " " + value16 + " " + std::to_string(value17) + " " + std::to_string(b->later()));
    core::Console::log(console, b->print());
  });
}

}  // namespace imports_library
