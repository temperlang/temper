// init.hpp
#pragma once

#include <temper-core/str.hpp>
#include <memory>

namespace nullable_type_args {

// Runs the module's top level, once. Exported functions, constructors,
// static functions, and accessors run it first, so calling it is
// optional.
void global_init_init();

struct Named;

struct Named : public std::enable_shared_from_this<Named> {
  temper::core::Str name;
  static std::shared_ptr<Named> make(temper::core::Str const & name);
  temper::core::Str get_name() const;
};

}  // namespace nullable_type_args

// init.cpp
#include <nullable-type-args/init.hpp>

#include <temper-core/any_value.hpp>
#include <temper-core/nullable_param.hpp>
#include <temper-core/pair.hpp>
#include <temper-core/module_init.hpp>
#include <temper-core/boolean.hpp>
#include <temper-core/console.hpp>
#include <cstdint>
#include <string>

namespace nullable_type_args {

namespace core = temper::core;

std::shared_ptr<Named> Named::make(core::Str const & name) {
  std::shared_ptr<Named> self = std::make_shared<Named>();
  self->name = name;
  return self;
}

core::Str Named::get_name() const {
  return this->name;
}

template <class A, class B>
static std::shared_ptr<core::Pair<A, core::Nullable<B>>> halfPair(A a) {
  return core::PairFactory::make<A, core::Nullable<B>>(a, nullptr);
}

void global_init_init() {
  core::init_once([] {
    std::shared_ptr<core::Console::Type> console = core::Console::get_console();
    std::shared_ptr<core::Pair<int32_t, std::shared_ptr<core::AnyValueBase>>> half = halfPair<int32_t, std::shared_ptr<core::AnyValueBase>>(8);
    std::shared_ptr<core::Pair<int32_t, std::shared_ptr<Named>>> halfMade = halfPair<int32_t, std::shared_ptr<Named>>(9);
    std::shared_ptr<core::Pair<int32_t, core::NullableParam<int32_t>>> halfInt = halfPair<int32_t, int32_t>(1);
    core::Str string = std::to_string(half->key) + " " + core::Boolean::toString(half->value == nullptr) + " " + core::Boolean::toString(halfMade->value == nullptr) + " ";
    core::NullableParam<int32_t> subject = halfInt->value;
    core::Console::log(console, string + std::to_string(subject == nullptr ? -1 : subject.value));
  });
}

}  // namespace nullable_type_args
