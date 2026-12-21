// init.hpp
#pragma once

#include <temper-core/any_value.hpp>
#include <temper-core/str.hpp>
#include <temper-core/casting.hpp>
#include <temper-core/int.hpp>
#include <cstdint>
#include <memory>
#include <vector>

namespace sealed_types {

// Runs the module's top level, once. Exported functions, constructors,
// static functions, and accessors run it first, so calling it is
// optional.
void global_init_init();

struct Expr;
struct Lit;
struct Num;
struct Str;
struct Add;
template <class T>
struct Tree;
template <class T>
struct Leaf;
template <class T>
struct Fork;
struct Pin;
struct Token;
struct Word;
struct Space;
struct Color;
struct Red;
struct Blue;
struct ColorEnum;

struct Expr : public virtual temper::core::AnyValueBase {};

struct Lit : public virtual Expr {
  virtual temper::core::Str get_text() const = 0;
};

struct Num : public virtual Lit {
  int32_t value;
  static std::shared_ptr<Num> make(int32_t value);
  temper::core::Str get_text() const override;
  int32_t get_value() const;
};

struct Str : public virtual Lit {
  temper::core::Str value;
  static std::shared_ptr<Str> make(temper::core::Str const & value);
  temper::core::Str get_text() const override;
  temper::core::Str get_value() const;
};

struct Add : public virtual Expr {
  std::shared_ptr<Expr> left;
  std::shared_ptr<Expr> right;
  static std::shared_ptr<Add> make(std::shared_ptr<Expr> const & left, std::shared_ptr<Expr> const & right);
  std::shared_ptr<Expr> get_left() const;
  std::shared_ptr<Expr> get_right() const;
};

template <class T>
struct Tree : public virtual temper::core::AnyValueBase {};

template <class T>
struct Leaf : public virtual Tree<T> {
  T value;
  static std::shared_ptr<Leaf<T>> make(T value);
  T get_value() const;
};

template <class T>
struct Fork : public virtual Tree<T> {
  std::shared_ptr<Tree<T>> left;
  std::shared_ptr<Tree<T>> right;
  static std::shared_ptr<Fork<T>> make(std::shared_ptr<Tree<T>> const & left, std::shared_ptr<Tree<T>> const & right);
  std::shared_ptr<Tree<T>> get_left() const;
  std::shared_ptr<Tree<T>> get_right() const;
};

struct Pin : public virtual Tree<int32_t> {
  int32_t at;
  static std::shared_ptr<Pin> make(int32_t at);
  int32_t get_at() const;
};

struct Token : public virtual temper::core::AnyValueBase {
  virtual temper::core::Str get_text() const = 0;
};

struct Word : public virtual Token {
  temper::core::Str text;
  static std::shared_ptr<Word> make(temper::core::Str const & text);
  temper::core::Str get_text() const override;
};

struct Space : public virtual Token {
  static std::shared_ptr<Space> make();
  temper::core::Str get_text() const override;
};

struct Color : public virtual temper::core::AnyValueBase {
  virtual temper::core::Str get_name() const = 0;
};

struct Red : public virtual Color {
  static std::shared_ptr<Red> make();
  temper::core::Str get_name() const override;
};

struct Blue : public virtual Color {
  static std::shared_ptr<Blue> make();
  temper::core::Str get_name() const override;
};

struct ColorEnum : public std::enable_shared_from_this<ColorEnum> {
  std::shared_ptr<std::vector<std::shared_ptr<Color>>> colors;
  static std::shared_ptr<ColorEnum> make(std::shared_ptr<std::vector<std::shared_ptr<Color>>> const & colors);
  std::shared_ptr<std::vector<std::shared_ptr<Color>>> get_colors() const;
};

temper::core::Str show(std::shared_ptr<Expr> const & e);
temper::core::Str litKind(std::shared_ptr<Lit> const & lit);
std::shared_ptr<std::vector<std::shared_ptr<Token>>> tokens();
std::shared_ptr<ColorEnum> colors();

template <class T>
std::shared_ptr<Leaf<T>> Leaf<T>::make(T value) {
  global_init_init();
  std::shared_ptr<Leaf<T>> self = std::make_shared<Leaf<T>>();
  self->value = value;
  return self;
}

template <class T>
T Leaf<T>::get_value() const {
  return this->value;
}

template <class T>
std::shared_ptr<Fork<T>> Fork<T>::make(std::shared_ptr<Tree<T>> const & left, std::shared_ptr<Tree<T>> const & right) {
  global_init_init();
  std::shared_ptr<Fork<T>> self = std::make_shared<Fork<T>>();
  self->left = left;
  self->right = right;
  return self;
}

template <class T>
std::shared_ptr<Tree<T>> Fork<T>::get_left() const {
  return this->left;
}

template <class T>
std::shared_ptr<Tree<T>> Fork<T>::get_right() const {
  return this->right;
}

template <class T>
int32_t leaves(std::shared_ptr<Tree<T>> const & tree) {
  global_init_init();
  int32_t int32;
  if (dynamic_cast<Leaf<T> const *>(tree.get()) != nullptr) {
    int32 = 1;
  } else {
    int32_t value;
    if (dynamic_cast<Fork<T> const *>(tree.get()) != nullptr) {
      value = temper::core::Int::add(sealed_types::leaves<T>(temper::core::checked_cast<Fork<T>>(tree)->left), sealed_types::leaves<T>(temper::core::checked_cast<Fork<T>>(tree)->right));
    } else {
      value = 0;
    }
    int32 = value;
  }
  int32_t count = int32;
  return count;
}

}  // namespace sealed_types

// init.cpp
#include <sealed-types/init.hpp>

#include <temper-core/base_types.hpp>
#include <temper-core/list.hpp>
#include <temper-core/module_init.hpp>
#include <temper-core/console.hpp>
#include <string>

namespace sealed_types {

namespace core = temper::core;

std::shared_ptr<Num> Num::make(int32_t value) {
  global_init_init();
  std::shared_ptr<Num> self = std::make_shared<Num>();
  self->value = value;
  return self;
}

core::Str Num::get_text() const {
  return std::to_string(this->value);
}

int32_t Num::get_value() const {
  return this->value;
}

std::shared_ptr<Str> Str::make(core::Str const & value) {
  global_init_init();
  std::shared_ptr<Str> self = std::make_shared<Str>();
  self->value = value;
  return self;
}

core::Str Str::get_text() const {
  return "'" + this->value + "'";
}

core::Str Str::get_value() const {
  return this->value;
}

std::shared_ptr<Add> Add::make(std::shared_ptr<Expr> const & left, std::shared_ptr<Expr> const & right) {
  global_init_init();
  std::shared_ptr<Add> self = std::make_shared<Add>();
  self->left = left;
  self->right = right;
  return self;
}

std::shared_ptr<Expr> Add::get_left() const {
  return this->left;
}

std::shared_ptr<Expr> Add::get_right() const {
  return this->right;
}

core::Str show(std::shared_ptr<Expr> const & e) {
  global_init_init();
  core::Str string;
  if (dynamic_cast<Lit const *>(e.get()) != nullptr) {
    string = core::checked_cast<Lit>(e)->get_text();
  } else {
    core::Str value;
    if (dynamic_cast<Add const *>(e.get()) != nullptr) {
      core::Str value2 = sealed_types::show(core::checked_cast<Add>(e)->left);
      value = "(" + value2 + " + " + sealed_types::show(core::checked_cast<Add>(e)->right) + ")";
    } else {
      value = core::panic<core::Str>();
    }
    string = value;
  }
  core::Str shown = string;
  return shown;
}

core::Str litKind(std::shared_ptr<Lit> const & lit) {
  global_init_init();
  core::Str kind = dynamic_cast<Num const *>(lit.get()) != nullptr ? TEMPER_STR("num") : dynamic_cast<Str const *>(lit.get()) != nullptr ? TEMPER_STR("str") : core::panic<core::Str>();
  return kind;
}

std::shared_ptr<Pin> Pin::make(int32_t at) {
  global_init_init();
  std::shared_ptr<Pin> self = std::make_shared<Pin>();
  self->at = at;
  return self;
}

int32_t Pin::get_at() const {
  return this->at;
}

std::shared_ptr<Word> Word::make(core::Str const & text) {
  global_init_init();
  std::shared_ptr<Word> self = std::make_shared<Word>();
  self->text = text;
  return self;
}

core::Str Word::get_text() const {
  return this->text;
}

std::shared_ptr<Space> Space::make() {
  std::shared_ptr<Space> self = std::make_shared<Space>();
  return self;
}

core::Str Space::get_text() const {
  return TEMPER_STR(" ");
}

std::shared_ptr<std::vector<std::shared_ptr<Token>>> tokens() {
  global_init_init();
  return core::List::make<std::shared_ptr<Token>>(core::to_base<Token>(Word::make(TEMPER_STR("a"))), core::to_base<Token>(Space::make()), core::to_base<Token>(Word::make(TEMPER_STR("b"))));
}

std::shared_ptr<Red> Red::make() {
  global_init_init();
  std::shared_ptr<Red> self = std::make_shared<Red>();
  return self;
}

core::Str Red::get_name() const {
  return TEMPER_STR("red");
}

std::shared_ptr<Blue> Blue::make() {
  global_init_init();
  std::shared_ptr<Blue> self = std::make_shared<Blue>();
  return self;
}

core::Str Blue::get_name() const {
  return TEMPER_STR("blue");
}

std::shared_ptr<ColorEnum> ColorEnum::make(std::shared_ptr<std::vector<std::shared_ptr<Color>>> const & colors) {
  global_init_init();
  std::shared_ptr<ColorEnum> self = std::make_shared<ColorEnum>();
  self->colors = colors;
  return self;
}

std::shared_ptr<std::vector<std::shared_ptr<Color>>> ColorEnum::get_colors() const {
  return this->colors;
}

std::shared_ptr<ColorEnum> colors() {
  global_init_init();
  return ColorEnum::make(core::List::make<std::shared_ptr<Color>>(core::to_base<Color>(Red::make()), core::to_base<Color>(Blue::make())));
}

static core::Str kindOf(std::shared_ptr<Expr> const & e) {
  if (dynamic_cast<Lit const *>(e.get()) != nullptr) {
    return TEMPER_STR("lit");
  } else {
    return TEMPER_STR("other");
  }
}

void global_init_init() {
  core::init_once([] {
    std::shared_ptr<core::Console::Type> console = core::Console::get_console();
    std::shared_ptr<Add> sum = Add::make(core::to_base<Expr>(Num::make(1)), core::to_base<Expr>(Add::make(core::to_base<Expr>(Str::make(TEMPER_STR("two"))), core::to_base<Expr>(Num::make(3)))));
    core::Console::log(console, sealed_types::show(core::to_base<Expr>(sum)));
    core::Str value2 = sealed_types::litKind(core::to_base<Lit>(Num::make(4)));
    core::Console::log(console, value2 + " " + sealed_types::litKind(core::to_base<Lit>(Str::make(TEMPER_STR("x")))));
    core::Console::log(console, sealed_types::kindOf(core::to_base<Expr>(Num::make(5))) + " " + sealed_types::kindOf(core::to_base<Expr>(sum)));
    std::shared_ptr<Fork<int32_t>> tree = Fork<int32_t>::make(core::to_base<Tree<int32_t>>(Leaf<int32_t>::make(1)), core::to_base<Tree<int32_t>>(Fork<int32_t>::make(core::to_base<Tree<int32_t>>(Pin::make(2)), core::to_base<Tree<int32_t>>(Leaf<int32_t>::make(3)))));
    core::Console::log(console, "leaves " + std::to_string(sealed_types::leaves<int32_t>(core::to_base<Tree<int32_t>>(tree))));
    core::Str text = core::Str();
    {
      std::shared_ptr<std::vector<std::shared_ptr<Token>>> list = tokens();
      int32_t length = core::List::length<std::shared_ptr<Token>>(list);
      int32_t i = 0;
      while (i < length) {
        std::shared_ptr<Token> t = core::List::get<std::shared_ptr<Token>>(list, i);
        i = core::Int::add(i, 1);
        text = text + t->get_text();
      }
    }
    core::Console::log(console, "tokens '" + text + "'");
    core::Str names = core::Str();
    {
      std::shared_ptr<std::vector<std::shared_ptr<Color>>> list2 = colors()->colors;
      int32_t length2 = core::List::length<std::shared_ptr<Color>>(list2);
      int32_t i2 = 0;
      while (i2 < length2) {
        std::shared_ptr<Color> c = core::List::get<std::shared_ptr<Color>>(list2, i2);
        i2 = core::Int::add(i2, 1);
        names = names + " " + c->get_name();
      }
    }
    core::Console::log(console, "colors" + names);
  });
}

}  // namespace sealed_types
