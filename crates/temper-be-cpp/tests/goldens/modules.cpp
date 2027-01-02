// helpers/deep.hpp
#pragma once

#include <temper-core/str.hpp>

namespace modules {

// Runs the module's top level, once. Exported functions, constructors,
// static functions, and accessors run it first, so calling it is
// optional.
void global_init_deep();

temper::core::Str greet(temper::core::Str const & who);

}  // namespace modules

// helpers/deep.cpp
#include <modules/helpers/deep.hpp>

namespace modules {

namespace core = temper::core;

core::Str greet(core::Str const & who) {
  return "hello, " + who + " from deep";
}

void global_init_deep() {}

}  // namespace modules

// helpers.hpp
#pragma once

#include <temper-core/any_value.hpp>
#include <temper-core/str.hpp>
#include <temper-core/module_init.hpp>
#include <cstdint>
#include <functional>
#include <memory>
#include <modules/helpers/deep.hpp>

namespace modules {

// Runs the module's top level, once. Exported functions, constructors,
// static functions, and accessors run it first, so calling it is
// optional.
void global_init_helpers();

struct Vessel;
struct Tank;

using Rule = std::function<int32_t(int32_t x)>;

struct Vessel : public virtual temper::core::AnyValueBase {
  virtual temper::core::Str get_name() const = 0;
};

struct Tank : public virtual Vessel {
  virtual int32_t get_size() const = 0;
  virtual int32_t get_level() = 0;
  virtual void set_level(int32_t value) = 0;
  virtual int32_t drain() const = 0;
};

// Storage, which the library reads and its init sets; read values
// through the accessors below.
namespace temper_globals {
extern temper::core::GlobalSlot<int32_t> base;
extern temper::core::GlobalSlot<int32_t> calls;
}  // namespace temper_globals

int32_t const & base();
// The module's functions write it, so this reads it under their
// lock and gives a copy.
int32_t calls();

int32_t twice(int32_t x);
int32_t intDoubled(int32_t x);
int32_t applied(Rule const & rule, int32_t x);
Rule ruleOf(int32_t k);
int32_t filled(std::shared_ptr<Tank> const & tank);
int32_t bump();

}  // namespace modules

// helpers.cpp
#include <modules/helpers.hpp>

#include <temper-core/int.hpp>
#include <temper-core/console.hpp>
#include <mutex>

namespace modules {

namespace core = temper::core;

namespace temper_globals {

core::GlobalSlot<int32_t> base;
core::GlobalSlot<int32_t> calls;

}  // namespace temper_globals

static std::mutex moduleMutex;

// Reads a variable that functions write, under the module's lock.
template <class T>
static T load(T const &variable) {
  std::lock_guard<std::mutex> lock(moduleMutex);
  return variable;
}

int32_t const & base() {
  global_init_helpers();
  return temper_globals::base.value;
}

int32_t calls() {
  global_init_helpers();
  return load(temper_globals::calls.value);
}

int32_t twice(int32_t x) {
  global_init_helpers();
  return core::Int::mul(x, 2);
}

int32_t intDoubled(int32_t x) {
  global_init_helpers();
  return twice(x);
}

int32_t applied(Rule const & rule, int32_t x) {
  global_init_helpers();
  return rule(x);
}

Rule ruleOf(int32_t k) {
  global_init_helpers();
  return [=](int32_t x) -> int32_t { return core::Int::add(x, k); };
}

int32_t filled(std::shared_ptr<Tank> const & tank) {
  global_init_helpers();
  tank->set_level(tank->get_size());
  return core::Int::add(tank->drain(), tank->get_level());
}

int32_t bump() {
  global_init_helpers();
  std::lock_guard<std::mutex> lock(moduleMutex);
  temper_globals::calls.value = core::Int::add(temper_globals::calls.value, 1);
  return temper_globals::calls.value;
}

void global_init_helpers() {
  core::init_once([] {
    temper_globals::base.construct();
    temper_globals::calls.construct();
    global_init_deep();
    std::shared_ptr<core::Console::Type> console = core::Console::get_console();
    temper_globals::base.value = 10;
    temper_globals::calls.value = 0;
    core::Console::log(console, modules::greet(TEMPER_STR("helpers")));
  });
}

}  // namespace modules

// core.hpp
#pragma once

#include <cstdint>
#include <memory>

namespace modules {

// Runs the module's top level, once. Exported functions, constructors,
// static functions, and accessors run it first, so calling it is
// optional.
void global_init_core();

struct Ratio;

struct Ratio : public std::enable_shared_from_this<Ratio> {
  int32_t n;
  int32_t d;
  static std::shared_ptr<Ratio> make(int32_t n, int32_t d);
  bool eq(std::shared_ptr<Ratio> const & other) const;
  int32_t get_n() const;
  int32_t get_d() const;
};

int32_t share(int32_t n, int32_t d);
std::shared_ptr<Ratio> ratioOf(int32_t n, int32_t d);

}  // namespace modules

// core.cpp
#include <modules/core.hpp>

#include <temper-core/temper_bubble.hpp>
#include <temper-core/int.hpp>

namespace modules {

namespace core = temper::core;

int32_t share(int32_t n, int32_t d) {
  try {
    return core::Int::div_wrap(n, d);
  } catch (core::TemperBubble const &) {
    return 0;
  }
}

std::shared_ptr<Ratio> Ratio::make(int32_t n, int32_t d) {
  std::shared_ptr<Ratio> self = std::make_shared<Ratio>();
  self->n = n;
  self->d = d;
  return self;
}

bool Ratio::eq(std::shared_ptr<Ratio> const & other) const {
  return core::Int::mul(this->n, other->d) == core::Int::mul(other->n, this->d);
}

int32_t Ratio::get_n() const {
  return this->n;
}

int32_t Ratio::get_d() const {
  return this->d;
}

std::shared_ptr<Ratio> ratioOf(int32_t n, int32_t d) {
  if (d == 0) {
    return nullptr;
  } else {
    return Ratio::make(n, d);
  }
}

void global_init_core() {}

}  // namespace modules

// state.hpp
#pragma once

#include <temper-core/nullable_param.hpp>
#include <temper-core/str.hpp>
#include <temper-core/module_init.hpp>
#include <cstdint>
#include <memory>

namespace modules {

// Runs the module's top level, once. Exported functions, constructors,
// static functions, and accessors run it first, so calling it is
// optional.
void global_init_state();

struct State;
struct Engine;
struct Parts;
struct Spot;
struct Tag;
template <class T>
struct Both;

struct State : public std::enable_shared_from_this<State> {
  int32_t id;
  static std::shared_ptr<State> make(int32_t id);
  int32_t get_id() const;
};

struct Engine : public std::enable_shared_from_this<Engine> {
  int32_t n;
  static std::shared_ptr<Engine> make(int32_t n);
  int32_t get_n() const;
};

struct Parts : public std::enable_shared_from_this<Parts> {
  int32_t count;
  static std::shared_ptr<Parts> make(int32_t count);
  int32_t get_count() const;
};

struct Spot : public std::enable_shared_from_this<Spot> {
  int32_t x;
  int32_t y;
  static std::shared_ptr<Spot> make(int32_t x, int32_t y);
  int32_t get_x() const;
  int32_t get_y() const;
};

struct Tag : public std::enable_shared_from_this<Tag> {
  temper::core::NullableParam<temper::core::Str> name;
  int32_t size;
  static std::shared_ptr<Tag> make(temper::core::NullableParam<temper::core::Str> name, temper::core::NullableParam<int32_t> size);
  static std::shared_ptr<Tag> make(temper::core::NullableParam<temper::core::Str> name);
  int32_t with(int32_t n) const;
  temper::core::NullableParam<temper::core::Str> get_name() const;
  int32_t get_size() const;
};

template <class T>
struct Both : public std::enable_shared_from_this<Both<T>> {
  T first;
  T second;
  static std::shared_ptr<Both<T>> make(T first, T second);
  T get_first() const;
  T get_second() const;
};

// Storage, which the library reads and its init sets; read values
// through the accessors below.
namespace temper_globals {
extern temper::core::GlobalSlot<int32_t> firstId;
}  // namespace temper_globals

int32_t const & firstId();

template <class T>
std::shared_ptr<Both<T>> Both<T>::make(T first, T second) {
  global_init_state();
  std::shared_ptr<Both<T>> self = std::make_shared<Both<T>>();
  self->first = first;
  self->second = second;
  return self;
}

template <class T>
T Both<T>::get_first() const {
  return this->first;
}

template <class T>
T Both<T>::get_second() const {
  return this->second;
}

}  // namespace modules

// state.cpp
#include <modules/state.hpp>

#include <temper-core/int.hpp>

namespace modules {

namespace core = temper::core;

namespace temper_globals {

core::GlobalSlot<int32_t> firstId;

}  // namespace temper_globals

int32_t const & firstId() {
  global_init_state();
  return temper_globals::firstId.value;
}

std::shared_ptr<State> State::make(int32_t id) {
  global_init_state();
  std::shared_ptr<State> self = std::make_shared<State>();
  self->id = id;
  return self;
}

int32_t State::get_id() const {
  return this->id;
}

std::shared_ptr<Engine> Engine::make(int32_t n) {
  global_init_state();
  std::shared_ptr<Engine> self = std::make_shared<Engine>();
  self->n = n;
  return self;
}

int32_t Engine::get_n() const {
  return this->n;
}

std::shared_ptr<Parts> Parts::make(int32_t count) {
  global_init_state();
  std::shared_ptr<Parts> self = std::make_shared<Parts>();
  self->count = count;
  return self;
}

int32_t Parts::get_count() const {
  return this->count;
}

std::shared_ptr<Spot> Spot::make(int32_t x, int32_t y) {
  global_init_state();
  std::shared_ptr<Spot> self = std::make_shared<Spot>();
  self->x = x;
  self->y = y;
  return self;
}

int32_t Spot::get_x() const {
  return this->x;
}

int32_t Spot::get_y() const {
  return this->y;
}

std::shared_ptr<Tag> Tag::make(core::NullableParam<core::Str> name, core::NullableParam<int32_t> size) {
  global_init_state();
  std::shared_ptr<Tag> self = std::make_shared<Tag>();
  int32_t size2 = size == nullptr ? 1 : size.value;
  self->name = name;
  self->size = size2;
  return self;
}

std::shared_ptr<Tag> Tag::make(core::NullableParam<core::Str> name) {
  return make(name, nullptr);
}

int32_t Tag::with(int32_t n) const {
  return core::Int::add(this->size, n);
}

core::NullableParam<core::Str> Tag::get_name() const {
  return this->name;
}

int32_t Tag::get_size() const {
  return this->size;
}

void global_init_state() {
  core::init_once([] {
    temper_globals::firstId.construct();
    temper_globals::firstId.value = 1;
  });
}

}  // namespace modules

// parts/regex.hpp
#pragma once

#include <cstdint>
#include <memory>
#include <std/regex.hpp>

namespace modules {

// Runs the module's top level, once. Exported functions, constructors,
// static functions, and accessors run it first, so calling it is
// optional.
void global_init_regex();

struct Wheel;

struct Wheel : public std::enable_shared_from_this<Wheel> {
  static std::shared_ptr<Wheel> make();
  int32_t spokes() const;
};

int32_t wheels();

}  // namespace modules

// parts/regex.cpp
#include <modules/parts/regex.hpp>

#include <temper-core/module_init.hpp>
#include <temper-core/casting.hpp>
#include <temper-core/int.hpp>

namespace modules {

namespace core = temper::core;

int32_t wheels() {
  global_init_regex();
  return 4;
}

std::shared_ptr<Wheel> Wheel::make() {
  global_init_regex();
  std::shared_ptr<Wheel> self = std::make_shared<Wheel>();
  return self;
}

int32_t Wheel::spokes() const {
  return core::Int::add(wheels(), temper_std::oneOrMore(core::to_base<temper_std::RegexNode>(temper_std::temper_globals::Dot.value))->min);
}

void global_init_regex() {
  core::init_once([] {
    temper_std::global_init_regex();
  });
}

}  // namespace modules

// machine.hpp
#pragma once

#include <temper-core/str.hpp>
#include <modules/state.hpp>
#include <modules/parts/regex.hpp>
#include <std/regex.hpp>

namespace modules {

// Runs the module's top level, once. Exported functions, constructors,
// static functions, and accessors run it first, so calling it is
// optional.
void global_init_machine();

temper::core::Str describe();

}  // namespace modules

// machine.cpp
#include <modules/machine.hpp>

#include <temper-core/module_init.hpp>
#include <temper-core/casting.hpp>
#include <temper-core/int.hpp>
#include <cstdint>
#include <memory>
#include <string>

namespace modules {

namespace core = temper::core;

core::Str describe() {
  global_init_machine();
  std::shared_ptr<State> state = State::make(temper_globals::firstId.value);
  std::shared_ptr<Engine> engine = Engine::make(wheels());
  int32_t least = temper_std::oneOrMore(core::to_base<temper_std::RegexNode>(temper_std::temper_globals::Dot.value))->min;
  std::shared_ptr<Parts> parts = Parts::make(core::Int::add(engine->n, least));
  return "state " + std::to_string(state->id) + " engine " + std::to_string(engine->n) + " parts " + std::to_string(parts->count);
}

void global_init_machine() {
  core::init_once([] {
    global_init_state();
    global_init_regex();
    temper_std::global_init_regex();
  });
}

}  // namespace modules

// garage.hpp
#pragma once

#include <temper-core/any_value.hpp>
#include <temper-core/str.hpp>
#include <cstdint>
#include <memory>
#include <modules/core.hpp>
#include <modules/state.hpp>

namespace modules {

// Runs the module's top level, once. Exported functions, constructors,
// static functions, and accessors run it first, so calling it is
// optional.
void global_init_garage();

struct Engine2;
struct Diesel;

struct Engine2 : public virtual temper::core::AnyValueBase {};

struct Diesel : public virtual Engine2 {
  int32_t n;
  static std::shared_ptr<Diesel> make(int32_t n);
  int32_t get_n() const;
};

temper::core::Str garage();

}  // namespace modules

// garage.cpp
#include <modules/garage.hpp>

#include <temper-core/module_init.hpp>
#include <temper-core/casting.hpp>
#include <temper-core/int.hpp>
#include <string>

namespace modules {

namespace core = temper::core;

std::shared_ptr<Diesel> Diesel::make(int32_t n) {
  std::shared_ptr<Diesel> self = std::make_shared<Diesel>();
  self->n = n;
  return self;
}

int32_t Diesel::get_n() const {
  return this->n;
}

static core::Str kind(std::shared_ptr<Engine2> const & engine) {
  if (dynamic_cast<Diesel const *>(engine.get()) != nullptr) {
    return "diesel " + std::to_string(core::checked_cast<Diesel>(engine)->n);
  } else {
    return TEMPER_STR("other");
  }
}

core::Str garage() {
  global_init_garage();
  std::shared_ptr<Ratio> parts = Ratio::make(1, 2);
  std::shared_ptr<State> state = State::make(3);
  return modules::kind(core::to_base<Engine2>(Diesel::make(core::Int::add(temper_globals::firstId.value, 1)))) + " parts " + std::to_string(parts->d) + " state " + std::to_string(state->id);
}

void global_init_garage() {
  core::init_once([] {
    global_init_core();
    global_init_state();
  });
}

}  // namespace modules

// init.hpp
#pragma once

#include <temper-core/str.hpp>
#include <cstdint>
#include <memory>
#include <modules/helpers/deep.hpp>
#include <modules/helpers.hpp>
#include <modules/core.hpp>
#include <modules/state.hpp>
#include <modules/parts/regex.hpp>
#include <modules/machine.hpp>
#include <modules/garage.hpp>

namespace modules {

// Runs the module's top level, once. Exported functions, constructors,
// static functions, and accessors run it first, so calling it is
// optional.
void global_init_init();

struct Engine3;

struct Engine3 : public std::enable_shared_from_this<Engine3> {
  temper::core::Str name;
  static std::shared_ptr<Engine3> make(temper::core::Str const & name);
  temper::core::Str get_name() const;
};

int32_t sum(int32_t n);
int32_t ruled(int32_t n);

}  // namespace modules

// init.cpp
#include <modules/init.hpp>

#include <temper-core/nullable_param.hpp>
#include <temper-core/module_init.hpp>
#include <temper-core/boolean.hpp>
#include <temper-core/int.hpp>
#include <temper-core/console.hpp>
#include <string>

namespace modules {

namespace core = temper::core;

namespace temper_globals {

static core::GlobalSlot<int32_t> base2;

}  // namespace temper_globals

std::shared_ptr<Engine3> Engine3::make(core::Str const & name) {
  std::shared_ptr<Engine3> self = std::make_shared<Engine3>();
  self->name = name;
  return self;
}

core::Str Engine3::get_name() const {
  return this->name;
}

int32_t sum(int32_t n) {
  global_init_init();
  return core::Int::add(core::Int::add(twice(n), temper_globals::base.value), temper_globals::base2.value);
}

int32_t ruled(int32_t n) {
  global_init_init();
  Rule rule = [](int32_t x) -> int32_t { return core::Int::add(x, 3); };
  return modules::applied(rule, n);
}

void global_init_init() {
  core::init_once([] {
    temper_globals::base2.construct();
    global_init_deep();
    global_init_helpers();
    global_init_core();
    global_init_state();
    global_init_regex();
    global_init_machine();
    global_init_garage();
    std::shared_ptr<core::Console::Type> console2 = core::Console::get_console();
    int32_t calls2 = temper_globals::calls.value;
    temper_globals::base2.value = 1;
    core::Console::log(console2, modules::greet(TEMPER_STR("modules")));
    core::Console::log(console2, "sum " + std::to_string(sum(3)));
    core::Console::log(console2, "share " + std::to_string(share(7, 2)) + " " + std::to_string(intDoubled(21)));
    core::Console::log(console2, Engine3::make(TEMPER_STR("own"))->name + ", " + describe());
    bump();
    bump();
    core::Console::log(console2, "calls " + std::to_string(calls2));
    core::Console::log(console2, "calls now " + std::to_string(bump()));
    core::Console::log(console2, "ruled " + std::to_string(ruled(4)));
    std::shared_ptr<Ratio> half = Ratio::make(1, 2);
    core::Str string = core::Boolean::toString(half->eq(Ratio::make(2, 4))) + " ";
    std::shared_ptr<Ratio> left = ratioOf(3, 6);
    std::shared_ptr<Ratio> left2 = half;
    std::shared_ptr<Ratio> right = ratioOf(1, 0);
    core::Console::log(console2, string + core::Boolean::toString(left == nullptr ? false : left->eq(half)) + " " + core::Boolean::toString(!(right == nullptr ? false : left2->eq(right))));
    std::shared_ptr<Spot> spread = Spot::make(1, 2);
    std::shared_ptr<Spot> moved = std::make_shared<Spot>(*spread);
    moved->y = 5;
    std::shared_ptr<Tag> spread2 = Tag::make(TEMPER_STR("t"));
    std::shared_ptr<Tag> tag = std::make_shared<Tag>(*spread2);
    tag->size = 3;
    std::shared_ptr<Both<core::NullableParam<core::Str>>> spread3 = Both<core::NullableParam<core::Str>>::make(nullptr, TEMPER_STR("b"));
    std::shared_ptr<Both<core::NullableParam<core::Str>>> both = std::make_shared<Both<core::NullableParam<core::Str>>>(*spread3);
    both->second = TEMPER_STR("c");
    core::NullableParam<core::Str> subject = tag->name;
    core::NullableParam<core::Str> subject2 = both->first;
    core::NullableParam<core::Str> subject3 = both->second;
    core::Str names = (subject == nullptr ? TEMPER_STR("-") : subject.value) + " " + (subject2 == nullptr ? TEMPER_STR("-") : subject2.value) + " " + (subject3 == nullptr ? TEMPER_STR("-") : subject3.value);
    core::Console::log(console2, "spot " + std::to_string(moved->x) + " " + std::to_string(moved->y) + " " + names + " " + std::to_string(tag->with(1)));
    core::Console::log(console2, garage());
    core::Console::log(console2, std::to_string(Wheel::make()->spokes()));
  });
}

}  // namespace modules

// client.hpp
#pragma once

#include <cstdint>
#include <modules/init.hpp>

namespace modules {

// Runs the module's top level, once. Exported functions, constructors,
// static functions, and accessors run it first, so calling it is
// optional.
void global_init_client();

int32_t sumTwice(int32_t n);

}  // namespace modules

// client.cpp
#include <modules/client.hpp>

#include <temper-core/module_init.hpp>
#include <temper-core/int.hpp>

namespace modules {

namespace core = temper::core;

int32_t sumTwice(int32_t n) {
  global_init_client();
  return core::Int::mul(sum(n), 2);
}

void global_init_client() {
  core::init_once([] {
    global_init_init();
  });
}

}  // namespace modules

// main.cpp
#include "modules/helpers/deep.hpp"
#include "modules/helpers.hpp"
#include "modules/core.hpp"
#include "modules/state.hpp"
#include "modules/parts/regex.hpp"
#include "modules/machine.hpp"
#include "modules/garage.hpp"
#include "modules/init.hpp"
#include "modules/client.hpp"

int main() {
  modules::global_init_deep();
  modules::global_init_helpers();
  modules::global_init_core();
  modules::global_init_state();
  modules::global_init_regex();
  modules::global_init_machine();
  modules::global_init_garage();
  modules::global_init_init();
  modules::global_init_client();
}

// CMakeLists.txt
# Generated by Temper.
cmake_minimum_required(VERSION 3.10)
project(modules LANGUAGES CXX)

set(CMAKE_CXX_STANDARD 14)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)
find_package(Threads REQUIRED)
if(NOT TARGET std)
  add_subdirectory(${CMAKE_CURRENT_SOURCE_DIR}/../std ${CMAKE_CURRENT_BINARY_DIR}/std)
endif()

add_library(modules helpers/deep.cpp helpers.cpp core.cpp state.cpp parts/regex.cpp machine.cpp garage.cpp init.cpp client.cpp)
target_include_directories(modules PUBLIC ${CMAKE_CURRENT_SOURCE_DIR}/..)
target_link_libraries(modules PUBLIC Threads::Threads std)

add_executable(modules-main main.cpp)
target_link_libraries(modules-main PRIVATE modules)

