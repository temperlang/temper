// init.hpp
#pragma once

#include <temper-core/any_value.hpp>
#include <temper-core/nullable_param.hpp>
#include <temper-core/str.hpp>
#include <cstdint>
#include <memory>

namespace flat_options {

// Runs the module's top level, once. Exported functions, constructors,
// static functions, and accessors run it first, so calling it is
// optional.
void global_init_init();

struct Named;
struct Titled;
struct Sized;
struct Crate;
struct Labeled;
struct Tin;
template <class T>
struct Box;
template <class V>
struct Cell;

struct Named : public std::enable_shared_from_this<Named> {
  temper::core::Str name;
  static std::shared_ptr<Named> make(temper::core::Str const & name);
  temper::core::Str get_name() const;
};

struct Titled : public virtual temper::core::AnyValueBase {
  virtual temper::core::Str title() const = 0;
};

struct Sized : public virtual temper::core::AnyValueBase {
  virtual int32_t size() const = 0;
};

struct Crate : public virtual Titled, public virtual Sized {
  static std::shared_ptr<Crate> make();
  temper::core::Str title() const override;
  int32_t size() const override;
};

struct Labeled : public virtual temper::core::AnyValueBase {
  virtual temper::core::Str toString() const = 0;
};

struct Tin : public virtual Sized, public virtual Labeled {
  static std::shared_ptr<Tin> make();
  int32_t size() const override;
  temper::core::Str toString() const override;
};

template <class T>
struct Box : public std::enable_shared_from_this<Box<T>> {
  T item;
  static std::shared_ptr<Box<T>> make(T item);
  T get() const;
  T get_item() const;
};

template <class V>
struct Cell : public std::enable_shared_from_this<Cell<V>> {
  temper::core::Nullable<V> held;
  static std::shared_ptr<Cell<V>> make(temper::core::Nullable<V> held);
  temper::core::Nullable<V> swap(temper::core::Nullable<V> v);
  temper::core::Nullable<V> get_held();
};

template <class T>
std::shared_ptr<Box<T>> Box<T>::make(T item) {
  global_init_init();
  std::shared_ptr<Box<T>> self = std::make_shared<Box<T>>();
  self->item = item;
  return self;
}

template <class T>
T Box<T>::get() const {
  return this->item;
}

template <class T>
T Box<T>::get_item() const {
  return this->item;
}

template <class V>
std::shared_ptr<Cell<V>> Cell<V>::make(temper::core::Nullable<V> held) {
  std::shared_ptr<Cell<V>> self = std::make_shared<Cell<V>>();
  self->held = held;
  return self;
}

template <class V>
temper::core::Nullable<V> Cell<V>::swap(temper::core::Nullable<V> v) {
  temper::core::Nullable<V> old = this->held;
  this->held = v;
  return old;
}

template <class V>
temper::core::Nullable<V> Cell<V>::get_held() {
  return this->held;
}

}  // namespace flat_options

// init.cpp
#include <flat-options/init.hpp>

#include <temper-core/base_types.hpp>
#include <temper-core/list.hpp>
#include <temper-core/module_init.hpp>
#include <temper-core/boolean.hpp>
#include <temper-core/int.hpp>
#include <temper-core/console.hpp>
#include <string>
#include <vector>

namespace flat_options {

namespace core = temper::core;

namespace temper_globals {

static core::GlobalSlot<std::shared_ptr<core::Console::Type>> console;

}  // namespace temper_globals

std::shared_ptr<Named> Named::make(core::Str const & name) {
  global_init_init();
  std::shared_ptr<Named> self = std::make_shared<Named>();
  self->name = name;
  return self;
}

core::Str Named::get_name() const {
  return this->name;
}

template <class U>
static core::Nullable<U> firstOrNull(std::shared_ptr<std::vector<U>> const & ls) {
  if (core::List::isEmpty<U>(ls)) {
    return nullptr;
  } else {
    return core::List::get<U>(ls, 0);
  }
}

template <class U>
static core::Str notNull(U u) {
  return core::Boolean::toString(true) + " " + core::Boolean::toString(false) + " " + u->name;
}

template <class U>
static core::Str nameOr(U u, U fallback) {
  return u->name + "/" + fallback->name;
}

template <class U>
static core::NullableParam<core::Str> nameOf(U u) {
  {
    return u->name;
  }
}

template <class U>
static core::Str nameOrElse(U u, core::Str const & fallback) {
  return u->name + "/" + fallback;
}

template <class U>
static core::Str heldName(U u) {
  core::Str name = u->name;
  bool empty = name.empty();
  return core::Boolean::toString(true) + " " + core::Boolean::toString(empty) + " " + u->name;
}

template <class U>
static core::Str keptName(U u, core::Str const & fallback) {
  core::NullableParam<core::Str> declared = u->name;
  core::NullableParam<core::Str> changing = u->name;
  if (fallback == TEMPER_STR("x")) {
    changing = nullptr;
  }
  core::Str first = declared == nullptr ? fallback : declared.value;
  core::NullableParam<core::Str> part = changing == nullptr ? core::NullableParam<core::Str>(fallback) : changing;
  return first + " " + (part == nullptr ? TEMPER_STR("null") : part.value);
}

static int32_t sumOr(int32_t i, int32_t j) {
  return core::Int::add(i, j);
}

static int32_t counted() {
  core::Console::log(temper_globals::console.value, TEMPER_STR("counted"));
  return 1;
}

static bool isCounted() {
  counted();
  return true;
}

template <class V>
static core::Nullable<V> eitherOr(core::Nullable<V> a, core::Nullable<V> b) {
  if (a != nullptr) {
    return a;
  } else {
    return b;
  }
}

template <class V>
static bool isNull(core::Nullable<V> x) {
  return x == nullptr;
}

template <class V>
static core::Nullable<V> orElse(core::Nullable<V> x, core::Nullable<V> y) {
  {
    if (x == nullptr) {
      return y;
    } else {
      return x;
    }
  }
}

template <class U, class T>
static U firstNonNull(std::shared_ptr<std::vector<core::Nullable<T>>> const & ls) {
  {
    int32_t length = core::List::length<core::Nullable<T>>(ls);
    int32_t i = 0;
    while (i < length) {
      core::Nullable<T> el = core::List::get<core::Nullable<T>>(ls, i);
      i = core::Int::add(i, 1);
      if (el != nullptr) {
        return core::value_of<T>(el);
      }
    }
  }
  core::panic();
}

std::shared_ptr<Crate> Crate::make() {
  global_init_init();
  std::shared_ptr<Crate> self = std::make_shared<Crate>();
  return self;
}

core::Str Crate::title() const {
  return TEMPER_STR("crate");
}

int32_t Crate::size() const {
  return 3;
}

template <class V>
static core::Str describe(core::Nullable<V> v) {
  if (v != nullptr) {
    return core::value_of<V>(v)->title() + ": " + std::to_string(core::value_of<V>(v)->size());
  } else {
    return TEMPER_STR("none");
  }
}

template <class W, class V>
static core::Str describeBoth(core::Nullable<V> v) {
  if (v != nullptr) {
    return core::value_of<V>(v)->title() + " " + std::to_string(core::value_of<V>(v)->size());
  } else {
    return TEMPER_STR("none");
  }
}

std::shared_ptr<Tin> Tin::make() {
  global_init_init();
  std::shared_ptr<Tin> self = std::make_shared<Tin>();
  return self;
}

int32_t Tin::size() const {
  return 1;
}

core::Str Tin::toString() const {
  return TEMPER_STR("tin");
}

template <class U>
static core::Str label(U u) {
  return u->toString();
}

template <class U, class W>
static core::Str labelVia(W w) {
  return w->toString();
}

template <class V>
static core::Str maybeLabel(core::Nullable<V> v) {
  return v == nullptr ? TEMPER_STR("null") : core::value_of<V>(v)->toString();
}

template <class T, class W, class X>
static std::shared_ptr<std::vector<T>> chain(T t, W w, X x) {
  return core::List::make<T>(t, w, x);
}

template <class X, class W, class T>
static std::shared_ptr<std::vector<T>> forward(X x, W w, T t) {
  return core::List::make<T>(t, w, x);
}

template <class S, class T, class W>
static int32_t sides(S s, T t, W w) {
  std::shared_ptr<std::vector<S>> ss = core::List::make<S>(s, w);
  std::shared_ptr<std::vector<T>> ts = core::List::make<T>(t, w);
  return core::Int::add(core::List::length<S>(ss), core::List::length<T>(ts));
}

static core::Str orNull(core::NullableParam<core::Str> w) {
  {
    if (w == nullptr) {
      return TEMPER_STR("null");
    } else {
      return w.value;
    }
  }
}

template <class T>
static std::shared_ptr<std::vector<T>> listOf2(T a, T b) {
  return core::List::make<T>(a, b);
}

template <class T>
static T lastOf(std::shared_ptr<std::vector<T>> const & ls) {
  T last = core::List::get<T>(ls, core::Int::sub(core::List::length<T>(ls), 1));
  return last;
}

template <class T>
static T identity(T t) {
  return t;
}

template <class T>
static T relay(T t) {
  return flat_options::identity<T>(flat_options::identity<T>(t));
}

template <class V>
static core::Nullable<V> withDefault(core::Nullable<V> x, core::Nullable<V> y) {
  core::Nullable<V> y2 = y == nullptr ? x : y;
  return y2;
}

template <class V>
static core::Nullable<V> withDefault(core::Nullable<V> x) {
  return withDefault<V>(x, nullptr);
}

template <class U>
static std::shared_ptr<std::vector<U>> pairWith(U x, core::Nullable<U> y) {
  U y2 = y == nullptr ? x : core::value_of<U>(y);
  return core::List::make<U>(x, y2);
}

template <class U>
static std::shared_ptr<std::vector<U>> pairWith(U x) {
  return pairWith<U>(x, nullptr);
}

static core::NullableParam<int32_t> eitherInt(core::NullableParam<int32_t> a, core::NullableParam<int32_t> b) {
  {
    if (a == nullptr) {
      return b;
    } else {
      return a;
    }
  }
}

void global_init_init() {
  core::init_once([] {
    temper_globals::console.construct();
    temper_globals::console.value = core::Console::get_console();
    core::NullableParam<core::Str> part = flat_options::firstOrNull<core::Str>(core::List::make<core::Str>());
    core::NullableParam<core::Str> part2 = flat_options::firstOrNull<core::Str>(core::List::make<core::Str>(TEMPER_STR("foo")));
    core::Console::log(temper_globals::console.value, (part == nullptr ? TEMPER_STR("null") : part.value) + " " + (part2 == nullptr ? TEMPER_STR("null") : part2.value));
    std::shared_ptr<std::vector<std::shared_ptr<Named>>> noNameds = core::List::make<std::shared_ptr<Named>>();
    std::shared_ptr<Named> oneNamed = flat_options::firstOrNull<std::shared_ptr<Named>>(core::List::make<std::shared_ptr<Named>>(Named::make(TEMPER_STR("n"))));
    std::shared_ptr<Named> subject2 = flat_options::firstOrNull<std::shared_ptr<Named>>(noNameds);
    core::NullableParam<core::Str> subject = subject2 == nullptr ? nullptr : core::NullableParam<core::Str>(subject2->name);
    core::NullableParam<core::Str> subject3 = oneNamed == nullptr ? nullptr : core::NullableParam<core::Str>(oneNamed->name);
    core::NullableParam<int32_t> subject4 = flat_options::firstOrNull<int32_t>(core::List::make<int32_t>(3));
    core::Console::log(temper_globals::console.value, (subject == nullptr ? TEMPER_STR("none") : subject.value) + " " + (subject3 == nullptr ? TEMPER_STR("none") : subject3.value) + " " + std::to_string(subject4 == nullptr ? -1 : subject4.value));
    core::Str string = flat_options::notNull<std::shared_ptr<Named>>(Named::make(TEMPER_STR("n"))) + " " + flat_options::nameOr<std::shared_ptr<Named>>(Named::make(TEMPER_STR("o")), Named::make(TEMPER_STR("p"))) + " ";
    core::NullableParam<core::Str> subject5 = flat_options::nameOf<std::shared_ptr<Named>>(Named::make(TEMPER_STR("q")));
    core::Console::log(temper_globals::console.value, string + (subject5 == nullptr ? TEMPER_STR("none") : subject5.value) + " " + flat_options::nameOrElse<std::shared_ptr<Named>>(Named::make(TEMPER_STR("r")), TEMPER_STR("s")));
    core::Console::log(temper_globals::console.value, flat_options::heldName<std::shared_ptr<Named>>(Named::make(TEMPER_STR("t"))) + " " + flat_options::keptName<std::shared_ptr<Named>>(Named::make(TEMPER_STR("v")), TEMPER_STR("v")) + " " + flat_options::keptName<std::shared_ptr<Named>>(Named::make(TEMPER_STR("w")), TEMPER_STR("x")));
    core::Console::log(temper_globals::console.value, std::to_string(sumOr(1, 2)) + " " + core::Boolean::toString(isCounted()));
    core::NullableParam<core::Str> part3 = flat_options::eitherOr<core::Str>(nullptr, TEMPER_STR("b"));
    core::NullableParam<core::Str> part4 = flat_options::eitherOr<core::Str>(TEMPER_STR("a"), TEMPER_STR("b"));
    core::NullableParam<int32_t> subject6 = flat_options::eitherOr<int32_t>(nullptr, nullptr);
    core::Console::log(temper_globals::console.value, (part3 == nullptr ? TEMPER_STR("null") : part3.value) + " " + (part4 == nullptr ? TEMPER_STR("null") : part4.value) + " " + std::to_string(subject6 == nullptr ? -1 : subject6.value));
    core::Console::log(temper_globals::console.value, core::Boolean::toString(flat_options::isNull<core::Str>(nullptr)) + " " + core::Boolean::toString(flat_options::isNull<core::Str>(TEMPER_STR("a"))) + " " + core::Boolean::toString(flat_options::isNull<core::Str>(TEMPER_STR("a"))));
    core::Console::log(temper_globals::console.value, core::Boolean::toString(flat_options::isNull<int32_t>(nullptr)) + " " + core::Boolean::toString(flat_options::isNull<int32_t>(1)) + " " + core::Boolean::toString(flat_options::isNull<int32_t>(1)));
    core::Console::log(temper_globals::console.value, core::Boolean::toString(flat_options::isNull<std::shared_ptr<Named>>(nullptr)) + " " + core::Boolean::toString(flat_options::isNull<std::shared_ptr<Named>>(Named::make(TEMPER_STR("n")))));
    core::NullableParam<core::Str> subject7 = flat_options::orElse<core::Str>(nullptr, TEMPER_STR("y"));
    core::NullableParam<core::Str> part5 = flat_options::orElse<core::Str>(TEMPER_STR("x"), TEMPER_STR("y"));
    core::NullableParam<int32_t> subject8 = flat_options::orElse<int32_t>(nullptr, 2);
    core::Console::log(temper_globals::console.value, (subject7 == nullptr ? TEMPER_STR("null") : subject7.value) + " " + (part5 == nullptr ? TEMPER_STR("null") : part5.value) + " " + std::to_string(subject8 == nullptr ? -1 : subject8.value));
    core::Console::log(temper_globals::console.value, "firstNonNull: " + flat_options::firstNonNull<core::Str, core::Str>(core::List::make<core::NullableParam<core::Str>>(nullptr, nullptr, TEMPER_STR("foo"), TEMPER_STR("bar"))));
    std::shared_ptr<std::vector<core::NullableParam<int32_t>>> maybeInts = core::List::make<core::NullableParam<int32_t>>(nullptr, 4);
    int32_t int32 = core::Int::add(flat_options::firstNonNull<int32_t, int32_t>(maybeInts), 1);
    core::Console::log(temper_globals::console.value, std::to_string(int32) + " " + flat_options::firstNonNull<std::shared_ptr<Named>, std::shared_ptr<Named>>(core::List::make<std::shared_ptr<Named>>(Named::make(TEMPER_STR("m"))))->name);
    core::Console::log(temper_globals::console.value, flat_options::describe<std::shared_ptr<Crate>>(Crate::make()) + " " + flat_options::describe<std::shared_ptr<Crate>>(nullptr) + " " + flat_options::describeBoth<std::shared_ptr<Crate>, std::shared_ptr<Crate>>(Crate::make()));
    core::Console::log(temper_globals::console.value, flat_options::label<std::shared_ptr<Tin>>(Tin::make()) + " " + flat_options::labelVia<std::shared_ptr<Tin>, std::shared_ptr<Tin>>(Tin::make()) + " " + flat_options::maybeLabel<std::shared_ptr<Tin>>(nullptr) + " " + flat_options::maybeLabel<std::shared_ptr<Tin>>(Tin::make()));
    core::NullableParam<int32_t> noInt = nullptr;
    std::shared_ptr<std::vector<core::NullableParam<int32_t>>> chained = flat_options::chain<core::NullableParam<int32_t>, core::NullableParam<int32_t>, core::NullableParam<int32_t>>(noInt, 1, 2);
    std::shared_ptr<std::vector<core::NullableParam<int32_t>>> forwards = flat_options::forward<core::NullableParam<int32_t>, core::NullableParam<int32_t>, core::NullableParam<int32_t>>(3, 4, noInt);
    int32_t written = flat_options::sides<core::NullableParam<int32_t>, core::NullableParam<int32_t>, core::NullableParam<int32_t>>(noInt, noInt, 5);
    int32_t inferred = flat_options::sides<core::NullableParam<int32_t>, core::NullableParam<int32_t>, core::NullableParam<int32_t>>(noInt, noInt, 6);
    int32_t nulled = flat_options::sides<core::NullableParam<int32_t>, core::NullableParam<int32_t>, core::NullableParam<int32_t>>(nullptr, noInt, 7);
    core::Str value = std::to_string(core::List::length<core::NullableParam<int32_t>>(chained)) + " ";
    core::NullableParam<int32_t> subject9 = core::List::get<core::NullableParam<int32_t>>(chained, 0);
    core::NullableParam<int32_t> subject10 = core::List::get<core::NullableParam<int32_t>>(forwards, 2);
    core::Console::log(temper_globals::console.value, value + std::to_string(subject9 == nullptr ? -1 : subject9.value) + " " + std::to_string(subject10 == nullptr ? -1 : subject10.value) + " " + std::to_string(written) + " " + std::to_string(inferred) + " " + std::to_string(nulled));
    std::shared_ptr<std::vector<core::NullableParam<core::Str>>> words = core::List::make<core::NullableParam<core::Str>>(TEMPER_STR("a"), nullptr, TEMPER_STR("c"));
    std::shared_ptr<std::vector<core::NullableParam<core::Str>>> marked = core::List::map(words, [](core::NullableParam<core::Str> w) -> core::NullableParam<core::Str> { if (w == nullptr) { return nullptr; } else { return w.value + "!"; } });
    core::Str shown = core::List::join(marked, TEMPER_STR(","), orNull);
    core::NullableParam<core::Str> noWord = nullptr;
    core::NullableParam<core::Str> lastWord = core::List::reduceFrom(words, noWord, [](core::NullableParam<core::Str> acc, core::NullableParam<core::Str> w) -> core::NullableParam<core::Str> { { if (w == nullptr) { return acc; } else { return w; } } });
    std::shared_ptr<std::vector<core::NullableParam<core::Str>>> present = core::List::filter(words, [](core::NullableParam<core::Str> w) -> bool { return w != nullptr; });
    int32_t value2 = core::List::length<core::NullableParam<core::Str>>(present);
    core::Console::log(temper_globals::console.value, shown + " " + (lastWord == nullptr ? TEMPER_STR("null") : lastWord.value) + " " + std::to_string(value2) + " " + flat_options::firstNonNull<core::Str, core::Str>(marked));
    std::shared_ptr<std::vector<core::NullableParam<core::Str>>> maybes = flat_options::listOf2<core::NullableParam<core::Str>>(nullptr, TEMPER_STR("a"));
    core::Str string2 = std::to_string(core::List::length<core::NullableParam<core::Str>>(maybes)) + " ";
    core::NullableParam<core::Str> subject11 = flat_options::lastOf<core::NullableParam<core::Str>>(maybes);
    core::NullableParam<int32_t> subject12 = flat_options::lastOf<core::NullableParam<int32_t>>(flat_options::listOf2<core::NullableParam<int32_t>>(1, nullptr));
    core::Console::log(temper_globals::console.value, string2 + (subject11 == nullptr ? TEMPER_STR("null") : subject11.value) + " " + std::to_string(subject12 == nullptr ? -1 : subject12.value) + " " + std::to_string(flat_options::lastOf<int32_t>(listOf2<int32_t>(2, 3))));
    std::shared_ptr<std::vector<std::shared_ptr<core::Empty>>> empties = flat_options::listOf2<std::shared_ptr<core::Empty>>(core::empty(), core::empty());
    std::shared_ptr<core::Empty> maybeEmpty = flat_options::eitherOr<std::shared_ptr<core::Empty>>(nullptr, core::empty());
    core::Console::log(temper_globals::console.value, std::to_string(core::List::length<std::shared_ptr<core::Empty>>(empties)) + " " + core::Boolean::toString(maybeEmpty != nullptr) + " " + core::Boolean::toString(flat_options::firstOrNull<std::shared_ptr<core::Empty>>(core::List::make<std::shared_ptr<core::Empty>>()) == nullptr) + " " + core::Boolean::toString(flat_options::isNull<std::shared_ptr<core::Empty>>(core::empty())));
    std::shared_ptr<std::vector<core::NullableParam<core::Str>>> firsts = flat_options::listOf2<core::NullableParam<core::Str>>(flat_options::firstOrNull<core::Str>(core::List::make<core::Str>(TEMPER_STR("p"))), flat_options::firstOrNull<core::Str>(core::List::make<core::Str>()));
    core::Str string3 = std::to_string(core::List::length<core::NullableParam<core::Str>>(firsts)) + " ";
    core::NullableParam<core::Str> subject13 = flat_options::relay<core::NullableParam<core::Str>>(core::List::get<core::NullableParam<core::Str>>(firsts, 0));
    core::NullableParam<core::Str> subject14 = flat_options::relay<core::NullableParam<core::Str>>(core::List::get<core::NullableParam<core::Str>>(firsts, 1));
    core::Console::log(temper_globals::console.value, string3 + (subject13 == nullptr ? TEMPER_STR("null") : subject13.value) + " " + (subject14 == nullptr ? TEMPER_STR("null") : subject14.value) + " " + core::Boolean::toString(core::List::get<core::NullableParam<core::Str>>(firsts, 1) == nullptr));
    core::NullableParam<core::Str> subject15 = flat_options::eitherOr<core::Str>(flat_options::firstOrNull<core::Str>(core::List::make<core::Str>()), flat_options::firstOrNull<core::Str>(core::List::make<core::Str>(TEMPER_STR("q"))));
    core::Console::log(temper_globals::console.value, subject15 == nullptr ? TEMPER_STR("null") : subject15.value);
    std::shared_ptr<Box<core::NullableParam<core::Str>>> boxed = Box<core::NullableParam<core::Str>>::make(nullptr);
    std::shared_ptr<Box<core::NullableParam<core::Str>>> innerBox = Box<core::NullableParam<core::Str>>::make(flat_options::firstOrNull<core::Str>(core::List::make<core::Str>(TEMPER_STR("r"))));
    std::shared_ptr<Box<std::shared_ptr<Box<core::NullableParam<core::Str>>>>> boxedBox = Box<std::shared_ptr<Box<core::NullableParam<core::Str>>>>::make(innerBox);
    core::NullableParam<core::Str> subject16 = boxed->get();
    core::NullableParam<core::Str> subject17 = boxedBox->get()->get();
    core::Console::log(temper_globals::console.value, (subject16 == nullptr ? TEMPER_STR("null") : subject16.value) + " " + (subject17 == nullptr ? TEMPER_STR("null") : subject17.value));
    core::NullableParam<core::Str> noString = nullptr;
    core::NullableParam<core::Str> subject18 = flat_options::withDefault<core::Str>(TEMPER_STR("a"), noString);
    core::NullableParam<core::Str> subject19 = flat_options::withDefault<core::Str>(TEMPER_STR("a"), TEMPER_STR("b"));
    core::NullableParam<core::Str> subject20 = flat_options::withDefault<core::Str>(TEMPER_STR("a"));
    core::Console::log(temper_globals::console.value, (subject18 == nullptr ? TEMPER_STR("null") : subject18.value) + " " + (subject19 == nullptr ? TEMPER_STR("null") : subject19.value) + " " + (subject20 == nullptr ? TEMPER_STR("null") : subject20.value));
    core::NullableParam<int32_t> subject21 = flat_options::withDefault<int32_t>(1, nullptr);
    core::NullableParam<core::Str> subject22 = flat_options::withDefault<core::Str>(TEMPER_STR("c"));
    core::Console::log(temper_globals::console.value, std::to_string(subject21 == nullptr ? -1 : subject21.value) + " " + (subject22 == nullptr ? TEMPER_STR("null") : subject22.value));
    std::shared_ptr<std::vector<core::Str>> dd = flat_options::pairWith<core::Str>(TEMPER_STR("d"));
    std::shared_ptr<std::vector<core::Str>> de = flat_options::pairWith<core::Str>(TEMPER_STR("d"), TEMPER_STR("e"));
    std::shared_ptr<std::vector<core::Str>> df = flat_options::pairWith<core::Str>(TEMPER_STR("f"), nullptr);
    core::Console::log(temper_globals::console.value, core::List::get<core::Str>(dd, 0) + core::List::get<core::Str>(dd, 1) + " " + core::List::get<core::Str>(de, 0) + core::List::get<core::Str>(de, 1) + " " + core::List::get<core::Str>(df, 0) + core::List::get<core::Str>(df, 1));
    std::shared_ptr<std::vector<std::shared_ptr<Cell<int32_t>>>> cells = core::List::make<std::shared_ptr<Cell<int32_t>>>(Cell<int32_t>::make(0), Cell<int32_t>::make(1));
    core::List::get<std::shared_ptr<Cell<int32_t>>>(cells, 0)->held = nullptr;
    core::NullableParam<int32_t> old = core::List::get<std::shared_ptr<Cell<int32_t>>>(cells, 1)->swap(nullptr);
    std::shared_ptr<std::vector<core::NullableParam<int32_t>>> heldNow = core::List::map(cells, [](std::shared_ptr<Cell<int32_t>> c) -> core::NullableParam<int32_t> { return c->held; });
    core::Str string4 = std::to_string(old == nullptr ? -1 : old.value) + " ";
    core::NullableParam<int32_t> subject23 = core::List::get<std::shared_ptr<Cell<int32_t>>>(cells, 1)->held;
    core::NullableParam<int32_t> subject24 = flat_options::eitherInt(nullptr, 3);
    core::NullableParam<int32_t> subject25 = flat_options::lastOf<core::NullableParam<int32_t>>(flat_options::listOf2<core::NullableParam<int32_t>>(2, nullptr));
    core::Console::log(temper_globals::console.value, string4 + std::to_string(subject23 == nullptr ? -1 : subject23.value) + " " + std::to_string(core::List::length<core::NullableParam<int32_t>>(heldNow)) + " " + std::to_string(subject24 == nullptr ? -1 : subject24.value) + " " + std::to_string(subject25 == nullptr ? -1 : subject25.value));
    std::shared_ptr<std::vector<core::NullableParam<core::Str>>> nothing = core::List::make<core::NullableParam<core::Str>>(nullptr);
    core::Console::log(temper_globals::console.value, TEMPER_STR("before"));
    core::Console::log(temper_globals::console.value, flat_options::firstNonNull<core::Str, core::Str>(nothing));
    core::Console::log(temper_globals::console.value, TEMPER_STR("after"));
  });
}

}  // namespace flat_options
