// init.hpp
#pragma once

#include <temper-core/nullable_param.hpp>
#include <temper-core/str.hpp>
#include <cstdint>
#include <memory>

namespace trailing_quest {

// Runs the module's top level, once. Exported functions, constructors,
// static functions, and accessors run it first, so calling it is
// optional.
void global_init_init();

struct Box;

struct Box : public std::enable_shared_from_this<Box> {
  temper::core::Str label;
  std::shared_ptr<Box> inner;
  static std::shared_ptr<Box> make(temper::core::Str const & label, std::shared_ptr<Box> const & inner);
  temper::core::NullableParam<int32_t> get_depth() const;
  int32_t labelLength() const;
  temper::core::Str get_label() const;
  std::shared_ptr<Box> get_inner() const;
};

}  // namespace trailing_quest

// init.cpp
#include <trailing-quest/init.hpp>

#include <temper-core/list.hpp>
#include <temper-core/module_init.hpp>
#include <temper-core/boolean.hpp>
#include <temper-core/int.hpp>
#include <temper-core/console.hpp>
#include <temper-core/string.hpp>
#include <temper-core/list_builder.hpp>
#include <functional>
#include <string>
#include <vector>

namespace trailing_quest {

namespace core = temper::core;

std::shared_ptr<Box> Box::make(core::Str const & label, std::shared_ptr<Box> const & inner) {
  std::shared_ptr<Box> self = std::make_shared<Box>();
  self->label = label;
  self->inner = inner;
  return self;
}

core::NullableParam<int32_t> Box::get_depth() const {
  std::shared_ptr<Box const> self = shared_from_this();
  std::shared_ptr<Box> t;
  std::shared_ptr<Box> subject = self->inner;
  if (subject == nullptr) {
    return nullptr;
  } else {
    t = subject;
  }
  return core::Int::add(t->labelLength(), 1);
}

int32_t Box::labelLength() const {
  return core::String::countBetween(this->label, core::String::begin(), core::String::end(this->label));
}

core::Str Box::get_label() const {
  return this->label;
}

std::shared_ptr<Box> Box::get_inner() const {
  return this->inner;
}

static core::NullableParam<int32_t> parse(core::Str const & s) {
  return core::String::toInt32(s);
}

static core::NullableParam<int32_t> sum(core::Str const & a, core::Str const & b) {
  int32_t t;
  core::NullableParam<int32_t> subject = trailing_quest::parse(a);
  if (subject == nullptr) {
    return nullptr;
  } else {
    t = subject.value;
  }
  int32_t int32 = t;
  int32_t t2;
  core::NullableParam<int32_t> subject2 = trailing_quest::parse(b);
  if (subject2 == nullptr) {
    return nullptr;
  } else {
    t2 = subject2.value;
  }
  return core::Int::add(int32, t2);
}

static core::NullableParam<core::Str> innerLabel(std::shared_ptr<Box> const & box) {
  core::Str t;
  std::shared_ptr<Box> subject2 = box == nullptr ? nullptr : box->inner;
  core::NullableParam<core::Str> subject = subject2 == nullptr ? nullptr : core::NullableParam<core::Str>(subject2->label);
  if (subject == nullptr) {
    return nullptr;
  } else {
    t = subject.value;
  }
  return "[" + t + "]";
}

static std::shared_ptr<std::vector<int32_t>> firstDigits(std::shared_ptr<std::vector<core::Str>> const & texts) {
  std::shared_ptr<std::vector<int32_t>> out = core::ListBuilder::make<int32_t>();
  {
    int32_t length = core::List::length<core::Str>(texts);
    int32_t i = 0;
    while (i < length) {
      core::Str text = core::List::get<core::Str>(texts, i);
      i = core::Int::add(i, 1);
      int32_t t;
      core::NullableParam<int32_t> subject = trailing_quest::parse(text);
      if (subject == nullptr) {
        return nullptr;
      } else {
        t = subject.value;
      }
      core::ListBuilder::add<int32_t>(out, t);
    }
  }
  return core::List::toList<int32_t>(out);
}

static core::Str applied(core::Str const & s, std::function<core::NullableParam<int32_t>(core::NullableParam<int32_t>)> const & f) {
  core::NullableParam<int32_t> subject = f(trailing_quest::parse(s));
  return std::to_string(subject == nullptr ? -1 : subject.value);
}

static core::Str show(core::NullableParam<int32_t> x) {
  return std::to_string(x == nullptr ? -1 : x.value);
}

static core::NullableParam<int32_t> double_(core::NullableParam<int32_t> x) {
  int32_t t;
  if (x == nullptr) {
    return nullptr;
  } else {
    t = x.value;
  }
  return core::Int::mul(t, 2);
}

void global_init_init() {
  core::init_once([] {
    std::shared_ptr<core::Console::Type> console = core::Console::get_console();
    core::Str string = trailing_quest::show(trailing_quest::sum(TEMPER_STR("1"), TEMPER_STR("2")));
    core::Str value = trailing_quest::show(trailing_quest::sum(TEMPER_STR("1"), TEMPER_STR("x")));
    core::Console::log(console, "sum: " + string + " " + value + " " + trailing_quest::show(trailing_quest::sum(TEMPER_STR("y"), TEMPER_STR("2"))));
    std::shared_ptr<Box> box = Box::make(TEMPER_STR("outer"), Box::make(TEMPER_STR("in"), nullptr));
    core::NullableParam<core::Str> subject = trailing_quest::innerLabel(box);
    core::NullableParam<core::Str> subject2 = trailing_quest::innerLabel(box->inner);
    core::NullableParam<core::Str> subject3 = trailing_quest::innerLabel(nullptr);
    core::Console::log(console, "inner: " + (subject == nullptr ? TEMPER_STR("none") : subject.value) + " " + (subject2 == nullptr ? TEMPER_STR("none") : subject2.value) + " " + (subject3 == nullptr ? TEMPER_STR("none") : subject3.value));
    core::Console::log(console, "depth: " + trailing_quest::show(box->get_depth()) + " " + trailing_quest::show(Box::make(TEMPER_STR("leaf"), nullptr)->get_depth()));
    std::shared_ptr<std::vector<int32_t>> subject4 = trailing_quest::firstDigits(core::List::make<core::Str>(TEMPER_STR("1"), TEMPER_STR("2")));
    int32_t int32 = core::List::length<int32_t>(subject4 == nullptr ? core::List::make<int32_t>() : subject4);
    core::Console::log(console, "digits: " + std::to_string(int32) + " " + core::Boolean::toString(trailing_quest::firstDigits(core::List::make<core::Str>(TEMPER_STR("1"), TEMPER_STR("z"))) == nullptr));
    core::Str value2 = trailing_quest::applied(TEMPER_STR("4"), double_);
    core::Console::log(console, "literal: " + value2 + " " + trailing_quest::applied(TEMPER_STR("w"), double_));
  });
}

}  // namespace trailing_quest
