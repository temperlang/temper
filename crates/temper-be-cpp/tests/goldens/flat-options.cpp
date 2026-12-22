// init.hpp
#pragma once

#include <temper-core/any_value.hpp>
#include <temper-core/nullable_param.hpp>
#include <temper-core/str.hpp>
#include <cstdint>
#include <functional>
#include <memory>

namespace flat_options {

// Runs the module's top level, once. Exported functions, constructors,
// static functions, and accessors run it first, so calling it is
// optional.
void global_init_init();

struct Named;
template <class U>
struct Keep;
struct Titled;
struct Sized;
struct Crate;
struct Labeled;
struct Tin;
template <class T>
struct Box;
template <class V>
struct Cell;
template <class T>
struct Holder;
template <class W>
struct C5;
template <class V>
struct Source;
struct Fixed;
template <class W>
struct Passing;
struct Picker;
template <class T>
struct Slot;
struct IntSlot;

template <class V>
using Pick = std::function<temper::core::Nullable<V>(temper::core::Nullable<V> a, temper::core::Nullable<V> b)>;

struct Named : public std::enable_shared_from_this<Named> {
  temper::core::Str name;
  static std::shared_ptr<Named> make(temper::core::Str const & name);
  temper::core::Str get_name() const;
};

template <class U>
struct Keep : public std::enable_shared_from_this<Keep<U>> {
  U u;
  static std::shared_ptr<Keep<U>> make(U u);
  bool has() const;
  U or_(U o) const;
  U get_u() const;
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
struct Holder : public virtual temper::core::AnyValueBase {
  virtual T get() const = 0;
};

template <class W>
struct C5 : public virtual Holder<temper::core::Nullable<W>> {
  temper::core::Nullable<W> w;
  static std::shared_ptr<C5<W>> make(temper::core::Nullable<W> w);
  temper::core::Nullable<W> get() const override;
  temper::core::Nullable<W> get_w() const;
};

template <class V>
struct Source : public virtual temper::core::AnyValueBase {
  virtual temper::core::Nullable<V> get() const = 0;
  virtual temper::core::Str put(temper::core::Nullable<V> v) const;
};

struct Fixed : public virtual Source<std::shared_ptr<Named>> {
  std::shared_ptr<Named> held;
  static std::shared_ptr<Fixed> make(std::shared_ptr<Named> const & held);
  std::shared_ptr<Named> get() const override;
};

template <class W>
struct Passing : public virtual Source<W> {
  temper::core::Nullable<W> held;
  static std::shared_ptr<Passing<W>> make(temper::core::Nullable<W> held);
  temper::core::Nullable<W> get() const override;
};

struct Picker : public std::enable_shared_from_this<Picker> {
  static std::shared_ptr<Picker> make();
  template <class V>
  temper::core::Nullable<V> pick(temper::core::Nullable<V> a, temper::core::Nullable<V> b) const;
};

template <class T>
struct Slot : public virtual temper::core::AnyValueBase {
  virtual T get_value() = 0;
  virtual void set_value(T v) = 0;
};

struct IntSlot : public virtual Slot<temper::core::NullableParam<int32_t>> {
  temper::core::NullableParam<int32_t> v;
  static std::shared_ptr<IntSlot> make(temper::core::NullableParam<int32_t> v);
  temper::core::NullableParam<int32_t> get_value() override;
  void set_value(temper::core::NullableParam<int32_t> x) override;
};

template <class U>
std::shared_ptr<Keep<U>> Keep<U>::make(U u) {
  global_init_init();
  std::shared_ptr<Keep<U>> self = std::make_shared<Keep<U>>();
  self->u = u;
  return self;
}

template <class U>
bool Keep<U>::has() const {
  return true;
}

template <class U>
U Keep<U>::or_(U) const {
  {
    return this->u;
  }
}

template <class U>
U Keep<U>::get_u() const {
  return this->u;
}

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

template <class W>
std::shared_ptr<C5<W>> C5<W>::make(temper::core::Nullable<W> w) {
  std::shared_ptr<C5<W>> self = std::make_shared<C5<W>>();
  self->w = w;
  return self;
}

template <class W>
temper::core::Nullable<W> C5<W>::get() const {
  return this->w;
}

template <class W>
temper::core::Nullable<W> C5<W>::get_w() const {
  return this->w;
}

template <class V>
temper::core::Str Source<V>::put(temper::core::Nullable<V> v) const {
  if (v != nullptr) {
    return temper::core::value_of<V>(v)->name;
  } else {
    return TEMPER_STR("none");
  }
}

template <class W>
std::shared_ptr<Passing<W>> Passing<W>::make(temper::core::Nullable<W> held) {
  global_init_init();
  std::shared_ptr<Passing<W>> self = std::make_shared<Passing<W>>();
  self->held = held;
  return self;
}

template <class W>
temper::core::Nullable<W> Passing<W>::get() const {
  return this->held;
}

}  // namespace flat_options

// init.cpp
#include <flat-options/init.hpp>

#include <temper-core/temper_bubble.hpp>
#include <temper-core/pair.hpp>
#include <temper-core/base_types.hpp>
#include <temper-core/list.hpp>
#include <temper-core/module_init.hpp>
#include <temper-core/casting.hpp>
#include <temper-core/boolean.hpp>
#include <temper-core/int.hpp>
#include <temper-core/int64.hpp>
#include <temper-core/float64.hpp>
#include <temper-core/console.hpp>
#include <temper-core/string.hpp>
#include <temper-core/list_builder.hpp>
#include <temper-core/mapped.hpp>
#include <temper-core/map.hpp>
#include <temper-core/generator.hpp>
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
static core::Str notNull(U) {
  return core::Boolean::toString(true) + " " + core::Boolean::toString(false);
}

template <class U>
static core::Str nameOr(U u, U) {
  return u->name;
}

template <class U>
static core::NullableParam<core::Str> nameOf(U u) {
  {
    return u->name;
  }
}

template <class U>
static core::Str nameOrElse(U u, core::Str const &) {
  return u->name;
}

template <class U>
static core::Str branched(U u) {
  core::Str s = u->name;
  {
    s = s + ".";
  }
  {
    s = s + "!";
  }
  while (true) {
    return s + "~";
  }
}

template <class U>
static core::Str checked(U, U) {
  return core::Boolean::toString(true) + " " + core::Boolean::toString(false) + " " + core::Boolean::toString(false);
}

template <class U>
static core::Str heldName(U u) {
  core::Str name = u->name;
  core::NullableParam<bool> empty = name.empty();
  return core::Boolean::toString(true) + " " + core::Boolean::toString(empty == nullptr || empty.value) + " " + u->name;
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

static core::Str guarded(core::Str const & s) {
  return s;
}

static int32_t sumOr(int32_t i, int32_t) {
  {
    return i;
  }
}

static int32_t counted() {
  core::Console::log(temper_globals::console.value, TEMPER_STR("counted"));
  return 1;
}

static bool isCounted() {
  counted();
  return true;
}

static bool yes() {
  core::Console::log(temper_globals::console.value, TEMPER_STR("yes"));
  return true;
}

static bool no() {
  core::Console::log(temper_globals::console.value, TEMPER_STR("no"));
  return false;
}

static bool orCounted() {
  if (yes()) {
    return true;
  } else {
    counted();
    return true;
  }
}

static bool andCounted() {
  if (no()) {
    counted();
    return false;
  } else {
    return false;
  }
}

static int32_t countedPast(int32_t n) {
  int32_t i = 0;
  while (true) {
    counted();
    i = core::Int::add(i, 1);
    if (i > n) {
      return core::Int::mul(i, 2);
    }
  }
}

static core::Str indexed(core::Str const & s, int32_t si) {
  int32_t sio = si;
  static_cast<void>(sio);
  return core::Boolean::toString(false) + " " + core::Boolean::toString(true) + " " + std::to_string(core::String::countBetween(s, si, core::String::end(s)));
}

static core::Str reads(std::shared_ptr<Named> const &, int32_t, int64_t, double, bool) {
  return core::Boolean::toString(false) + " " + core::Boolean::toString(false) + " " + core::Boolean::toString(true) + " " + core::Boolean::toString(false) + " " + core::Boolean::toString(true) + " " + core::Boolean::toString(false) + " " + core::Boolean::toString(true) + " " + core::Boolean::toString(false);
}

static int32_t looped(int32_t, double) {
  int32_t n = 0;
  n = core::Int::add(n, 2);
  counted();
  counted();
  return n;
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

template <class A, class B>
static core::Str throughA(B b) {
  return b->title() + " " + std::to_string(b->size());
}

template <class W, class V>
static core::Str after(core::Nullable<V> v) {
  if (v != nullptr) {
    return std::to_string(core::value_of<V>(v)->size()) + " " + core::value_of<V>(v)->title();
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
static std::shared_ptr<core::SafeGenerator<T>> generated(std::function<std::shared_ptr<core::SafeGenerator<T>>()> const & make_) {
  return make_();
}

static std::shared_ptr<core::SafeGenerator<core::NullableParam<core::Str>>> maybeWords() {
  auto fn = []() -> std::shared_ptr<core::SafeGenerator<core::NullableParam<core::Str>>> {
    std::shared_ptr<int32_t> caseIndex = std::make_shared<int32_t>(0);
    std::shared_ptr<std::shared_ptr<std::vector<core::NullableParam<core::Str>>>> words = std::make_shared<std::shared_ptr<std::vector<core::NullableParam<core::Str>>>>(nullptr);
    std::shared_ptr<int32_t> i = std::make_shared<int32_t>(0);
    auto convertedCoroutine = [=](std::shared_ptr<core::SafeGenerator<core::NullableParam<core::Str>>>) -> std::shared_ptr<core::GeneratorResult<core::NullableParam<core::Str>>> {
      while (true) {
        int32_t caseIndexLocal = (*caseIndex);
        *caseIndex = -1;
        switch (caseIndexLocal) {
          case 0:
            *words = core::List::make<core::NullableParam<core::Str>>(nullptr, TEMPER_STR("a"));
            *i = 0;
            *caseIndex = 1;
            break;
          case 1:
            if ((*i) < core::List::length<core::NullableParam<core::Str>>((*words))) {
              *caseIndex = 2;
            } else {
              *caseIndex = -1;
            }
            break;
          case 2:
            *caseIndex = 3;
            return core::ValueResult<core::NullableParam<core::Str>>::make(core::List::get<core::NullableParam<core::Str>>((*words), (*i)));
          case 3:
            *i = core::Int::add((*i), 1);
            *caseIndex = 1;
            break;
          default:
            return core::doneResult();
        }
      }
    };
    return core::safe_adapt_generator_fn<core::NullableParam<core::Str>>(convertedCoroutine);
  };
  return flat_options::generated<core::NullableParam<core::Str>>(fn);
}

static core::Str stepped(std::shared_ptr<core::GeneratorResult<core::NullableParam<core::Str>>> const & r) {
  if (!r->is_done()) {
    {
      core::NullableParam<core::Str> subject = r->value();
      if (subject == nullptr) {
        return TEMPER_STR("null");
      } else {
        return subject.value;
      }
    }
  } else {
    return TEMPER_STR("done");
  }
}

template <class U>
static U loud(U u, core::Str const & what) {
  core::Console::log(temper_globals::console.value, what);
  return u;
}

template <class U>
static core::Str folded(U u) {
  flat_options::loud<U>(u, TEMPER_STR("subject"));
  bool a = true;
  core::Str b = u->name;
  U subject = flat_options::loud<U>(u, TEMPER_STR("chain"));
  core::Str c = subject->name;
  return core::Boolean::toString(a) + " " + b + " " + c;
}

template <class U>
static core::Str shownLoud(U u, bool b) {
  core::Str string = core::Boolean::toString(b) + " ";
  U subject = flat_options::loud<U>(u, TEMPER_STR("shown"));
  return string + subject->name;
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

template <class U>
static U maybeWith(U x, core::Nullable<U> y) {
  {
    if (y == nullptr) {
      return x;
    } else {
      return core::value_of<U>(y);
    }
  }
}

template <class U>
static U maybeWith(U x) {
  return maybeWith<U>(x, nullptr);
}

template <class U>
static U ignoring(U x, core::Nullable<U>) {
  return x;
}

template <class U>
static U ignoring(U x) {
  return ignoring<U>(x, nullptr);
}

static core::NullableParam<int32_t> maybeInt(int32_t n) {
  if (n > 0) {
    return n;
  } else {
    return nullptr;
  }
}

static core::NullableParam<int32_t> logged(core::NullableParam<int32_t> i, core::Str const & what) {
  core::Console::log(temper_globals::console.value, what);
  return i;
}

static core::Str radixed(int32_t n) {
  core::NullableParam<int32_t> int32 = maybeInt(n);
  return int32 == nullptr ? core::Str(std::to_string(5)) : core::Int::toString(5, int32.value);
}

static std::shared_ptr<std::vector<int32_t>> maybeList(int32_t n) {
  if (n > 0) {
    return core::List::make<int32_t>(8);
  } else {
    return nullptr;
  }
}

static core::Str added(int32_t n) {
  std::shared_ptr<std::vector<int32_t>> b = core::ListBuilder::make<int32_t>();
  core::ListBuilder::add<int32_t>(b, 1);
  core::ListBuilder::add<int32_t>(b, 2);
  {
    core::NullableParam<int32_t> int32 = maybeInt(n);
    if (int32 == nullptr) {
      core::ListBuilder::add<int32_t>(b, 9);
    } else {
      core::ListBuilder::add<int32_t>(b, 9, int32.value);
    }
  }
  {
    core::NullableParam<int32_t> subject = flat_options::logged(7, TEMPER_STR("value"));
    int32_t int32 = subject == nullptr ? 0 : subject.value;
    core::NullableParam<int32_t> value = flat_options::logged(nullptr, TEMPER_STR("at"));
    if (value == nullptr) {
      core::ListBuilder::add<int32_t>(b, int32);
    } else {
      core::ListBuilder::add<int32_t>(b, int32, value.value);
    }
  }
  core::ListBuilder::splice<int32_t>(b, 1, 0, maybeList(n));
  return core::List::join(core::List::toList<int32_t>(b), TEMPER_STR(","), [](int32_t i) -> core::Str { return std::to_string(i); });
}

static core::Str spliced(int32_t at, int32_t count, int32_t adding) {
  std::shared_ptr<std::vector<int32_t>> b = core::ListBuilder::make<int32_t>();
  core::ListBuilder::add<int32_t>(b, 1);
  core::ListBuilder::add<int32_t>(b, 2);
  core::ListBuilder::add<int32_t>(b, 3);
  std::shared_ptr<std::vector<int32_t>> removed = core::ListBuilder::splice<int32_t>(b, maybeInt(at), maybeInt(count), maybeList(adding));
  core::Str joined = core::List::join(core::List::toList<int32_t>(b), TEMPER_STR(","), [](int32_t i) -> core::Str { return std::to_string(i); });
  return joined + "/" + std::to_string(core::List::length<int32_t>(removed));
}

static core::NullableParam<int32_t> maybeStart(core::Str const & s, int32_t n) {
  if (n > 0) {
    return core::String::next(s, core::String::begin());
  } else {
    return nullptr;
  }
}

static core::NullableParam<double> maybeTolerance(int32_t n) {
  if (n > 0) {
    return 0.1;
  } else {
    return nullptr;
  }
}

static core::NullableParam<core::Str> maybeName(int32_t n) {
  if (n > 0) {
    return TEMPER_STR("flat");
  } else {
    return nullptr;
  }
}

static core::Str others(int32_t n) {
  core::NullableParam<core::Str> name = maybeName(n);
  core::Console::log(core::Console::get_console(name), "named " + (name == nullptr ? TEMPER_STR("none") : name.value));
  std::shared_ptr<std::vector<int32_t>> b = core::ListBuilder::make<int32_t>();
  core::ListBuilder::add<int32_t>(b, 1);
  {
    std::shared_ptr<std::vector<int32_t>> listed = core::List::make<int32_t>(5, 6);
    core::NullableParam<int32_t> maybeInt3 = maybeInt(n);
    if (maybeInt3 == nullptr) {
      core::ListBuilder::addAll<int32_t>(b, listed);
    } else {
      core::ListBuilder::addAll<int32_t>(b, listed, maybeInt3.value);
    }
  }
  int64_t big = core::Int::toInt64(255);
  core::NullableParam<int32_t> maybeInt2 = maybeInt(core::Int::mul(n, 16));
  core::Str r64 = maybeInt2 == nullptr ? core::Str(std::to_string(big)) : core::Int64::toString(big, maybeInt2.value);
  int32_t p32;
  try {
    core::NullableParam<int32_t> value = maybeInt(core::Int::mul(n, 2));
    p32 = value == nullptr ? core::String::toInt32(TEMPER_STR("11")) : core::String::toInt32(TEMPER_STR("11"), value.value);
  } catch (core::TemperBubble const &) {
    p32 = -1;
  }
  int64_t p64;
  try {
    core::NullableParam<int32_t> int32 = maybeInt(core::Int::mul(n, 2));
    p64 = int32 == nullptr ? core::String::toInt64(TEMPER_STR("11")) : core::String::toInt64(TEMPER_STR("11"), int32.value);
  } catch (core::TemperBubble const &) {
    p64 = big;
  }
  core::Str s = TEMPER_STR("abab");
  core::NullableParam<int32_t> stringIndex = flat_options::maybeStart(s, n);
  int32_t found = stringIndex == nullptr ? core::String::indexOf(s, TEMPER_STR("a")) : core::String::indexOf(s, TEMPER_STR("a"), stringIndex.value);
  int32_t at = core::String::isStringIndex(found) ? core::String::countBetween(s, core::String::begin(), found) : -1;
  bool near = core::Float64::near(1.0, 1.05, maybeTolerance(n), maybeTolerance(core::Int::sub(n, 1)));
  return core::List::join(core::List::toList<int32_t>(b), TEMPER_STR(","), [](int32_t i) -> core::Str { return std::to_string(i); }) + " " + r64 + " " + std::to_string(p32) + " " + std::to_string(p64) + " " + std::to_string(at) + " " + core::Boolean::toString(near);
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

template <class V>
static core::Nullable<V> lookup(std::shared_ptr<core::Mapped::Ordered<core::Str, core::Nullable<V>>> const & m, core::Str const & k, core::Nullable<V> fallback) {
  return core::Mapped::getOr<core::Str, core::Nullable<V>>(m, k, fallback);
}

template <class V>
static core::Nullable<V> picked(Pick<V> const & p, core::Nullable<V> a, core::Nullable<V> b) {
  return p(a, b);
}

template <class W>
static core::Str nameHeld(std::shared_ptr<Holder<core::Nullable<W>>> const & h) {
  {
    core::Nullable<W> subject2 = h->get();
    core::NullableParam<core::Str> subject = subject2 == nullptr ? nullptr : core::NullableParam<core::Str>(core::value_of<W>(subject2)->name);
    if (subject == nullptr) {
      return TEMPER_STR("none");
    } else {
      return subject.value;
    }
  }
}

std::shared_ptr<Fixed> Fixed::make(std::shared_ptr<Named> const & held) {
  global_init_init();
  std::shared_ptr<Fixed> self = std::make_shared<Fixed>();
  self->held = held;
  return self;
}

std::shared_ptr<Named> Fixed::get() const {
  return this->held;
}

std::shared_ptr<Picker> Picker::make() {
  std::shared_ptr<Picker> self = std::make_shared<Picker>();
  return self;
}

template <class V>
core::Nullable<V> Picker::pick(core::Nullable<V> a, core::Nullable<V> b) const {
  if (a != nullptr) {
    return a;
  } else {
    return b;
  }
}

template <class V>
static core::Str sourceName(std::shared_ptr<Source<V>> const & s) {
  {
    core::Nullable<V> subject2 = s->get();
    core::NullableParam<core::Str> subject = subject2 == nullptr ? nullptr : core::NullableParam<core::Str>(core::value_of<V>(subject2)->name);
    if (subject == nullptr) {
      return TEMPER_STR("none");
    } else {
      return subject.value;
    }
  }
}

template <class U, class W>
static core::Nullable<U> upFormal(core::Nullable<W> w) {
  return w;
}

template <class V, class W>
static core::Nullable<V> upNullableFormal(core::Nullable<W> w) {
  return w;
}

template <class W, class U>
static std::shared_ptr<Titled> upTitled(core::Nullable<U> u) {
  return u;
}

std::shared_ptr<IntSlot> IntSlot::make(core::NullableParam<int32_t> v) {
  std::shared_ptr<IntSlot> self = std::make_shared<IntSlot>();
  self->v = v;
  return self;
}

core::NullableParam<int32_t> IntSlot::get_value() {
  return this->v;
}

void IntSlot::set_value(core::NullableParam<int32_t> x) {
  this->v = x;
}

static void setSeven(std::shared_ptr<Slot<core::NullableParam<int32_t>>> const & s) {
  s->set_value(7);
}

template <class U>
static std::function<core::Nullable<U>(U)> same(std::function<core::Nullable<U>(U)> const & f) {
  return f;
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
    core::Console::log(temper_globals::console.value, flat_options::branched<std::shared_ptr<Named>>(Named::make(TEMPER_STR("b"))));
    core::Console::log(temper_globals::console.value, core::Boolean::toString(Keep<int32_t>::make(1)->has()) + " " + std::to_string(Keep<int32_t>::make(1)->or_(2)) + " " + checked<int32_t>(1, 2) + " " + checked<bool>(true, false) + " " + checked<double>(1.5, 2.5));
    core::Console::log(temper_globals::console.value, flat_options::heldName<std::shared_ptr<Named>>(Named::make(TEMPER_STR("t"))) + " " + flat_options::keptName<std::shared_ptr<Named>>(Named::make(TEMPER_STR("v")), TEMPER_STR("v")) + " " + flat_options::keptName<std::shared_ptr<Named>>(Named::make(TEMPER_STR("w")), TEMPER_STR("x")));
    bool boolean = isCounted();
    bool value2 = orCounted();
    bool value3 = andCounted();
    core::Console::log(temper_globals::console.value, flat_options::guarded(TEMPER_STR("g")) + " " + std::to_string(sumOr(1, 2)) + " " + core::Boolean::toString(boolean) + " " + core::Boolean::toString(value2) + " " + core::Boolean::toString(value3) + " " + std::to_string(countedPast(1)));
    core::Console::log(temper_globals::console.value, flat_options::indexed(TEMPER_STR("ab"), core::String::begin()) + " " + flat_options::reads(Named::make(TEMPER_STR("r")), 1, int64_t{2}, 2.5, true) + " " + std::to_string(looped(1, 1.5)));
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
    int32_t value4 = core::Int::add(flat_options::firstNonNull<int32_t, int32_t>(maybeInts), 1);
    core::Console::log(temper_globals::console.value, std::to_string(value4) + " " + flat_options::firstNonNull<std::shared_ptr<Named>, std::shared_ptr<Named>>(core::List::make<std::shared_ptr<Named>>(Named::make(TEMPER_STR("m"))))->name);
    core::Console::log(temper_globals::console.value, flat_options::describe<std::shared_ptr<Crate>>(Crate::make()) + " " + flat_options::describe<std::shared_ptr<Crate>>(nullptr) + " " + flat_options::describeBoth<std::shared_ptr<Crate>, std::shared_ptr<Crate>>(Crate::make()));
    core::Console::log(temper_globals::console.value, flat_options::throughA<std::shared_ptr<Crate>, std::shared_ptr<Crate>>(Crate::make()) + " " + flat_options::after<std::shared_ptr<Crate>, std::shared_ptr<Crate>>(Crate::make()) + " " + flat_options::after<std::shared_ptr<Crate>, std::shared_ptr<Crate>>(nullptr));
    core::Console::log(temper_globals::console.value, flat_options::label<std::shared_ptr<Tin>>(Tin::make()) + " " + flat_options::labelVia<std::shared_ptr<Tin>, std::shared_ptr<Tin>>(Tin::make()) + " " + flat_options::maybeLabel<std::shared_ptr<Tin>>(nullptr) + " " + flat_options::maybeLabel<std::shared_ptr<Tin>>(Tin::make()));
    core::NullableParam<int32_t> noInt = nullptr;
    std::shared_ptr<std::vector<core::NullableParam<int32_t>>> chained = flat_options::chain<core::NullableParam<int32_t>, core::NullableParam<int32_t>, core::NullableParam<int32_t>>(noInt, 1, 2);
    std::shared_ptr<std::vector<core::NullableParam<int32_t>>> forwards = flat_options::forward<core::NullableParam<int32_t>, core::NullableParam<int32_t>, core::NullableParam<int32_t>>(3, 4, noInt);
    int32_t written = flat_options::sides<core::NullableParam<int32_t>, core::NullableParam<int32_t>, core::NullableParam<int32_t>>(noInt, noInt, 5);
    int32_t inferred = flat_options::sides<core::NullableParam<int32_t>, core::NullableParam<int32_t>, core::NullableParam<int32_t>>(noInt, noInt, 6);
    int32_t nulled = flat_options::sides<core::NullableParam<int32_t>, core::NullableParam<int32_t>, core::NullableParam<int32_t>>(nullptr, noInt, 7);
    core::Str string2 = std::to_string(core::List::length<core::NullableParam<int32_t>>(chained)) + " ";
    core::NullableParam<int32_t> subject9 = core::List::get<core::NullableParam<int32_t>>(chained, 0);
    core::NullableParam<int32_t> subject10 = core::List::get<core::NullableParam<int32_t>>(forwards, 2);
    core::Console::log(temper_globals::console.value, string2 + std::to_string(subject9 == nullptr ? -1 : subject9.value) + " " + std::to_string(subject10 == nullptr ? -1 : subject10.value) + " " + std::to_string(written) + " " + std::to_string(inferred) + " " + std::to_string(nulled));
    std::shared_ptr<std::vector<core::NullableParam<core::Str>>> words = core::List::make<core::NullableParam<core::Str>>(TEMPER_STR("a"), nullptr, TEMPER_STR("c"));
    std::shared_ptr<std::vector<core::NullableParam<core::Str>>> marked = core::List::map(words, [](core::NullableParam<core::Str> w) -> core::NullableParam<core::Str> { if (w == nullptr) { return nullptr; } else { return w.value + "!"; } });
    core::Str shown = core::List::join(marked, TEMPER_STR(","), orNull);
    core::NullableParam<core::Str> noWord = nullptr;
    core::NullableParam<core::Str> lastWord = core::List::reduceFrom(words, noWord, [](core::NullableParam<core::Str> acc, core::NullableParam<core::Str> w) -> core::NullableParam<core::Str> { { if (w == nullptr) { return acc; } else { return w; } } });
    std::shared_ptr<std::vector<core::NullableParam<core::Str>>> present = core::List::filter(words, [](core::NullableParam<core::Str> w) -> bool { return w != nullptr; });
    int32_t value5 = core::List::length<core::NullableParam<core::Str>>(present);
    core::Console::log(temper_globals::console.value, shown + " " + (lastWord == nullptr ? TEMPER_STR("null") : lastWord.value) + " " + std::to_string(value5) + " " + flat_options::firstNonNull<core::Str, core::Str>(marked));
    std::shared_ptr<core::SafeGenerator<core::NullableParam<core::Str>>> steps = maybeWords();
    core::Str step1 = flat_options::stepped(core::next(steps));
    core::Str step2 = flat_options::stepped(core::next(steps));
    core::Str step3 = flat_options::stepped(core::next(steps));
    core::Console::log(temper_globals::console.value, step1 + " " + step2 + " " + step3);
    core::Console::log(temper_globals::console.value, flat_options::folded<std::shared_ptr<Named>>(Named::make(TEMPER_STR("n"))));
    core::Console::log(temper_globals::console.value, flat_options::shownLoud<std::shared_ptr<Named>>(Named::make(TEMPER_STR("s")), true));
    std::shared_ptr<std::vector<core::NullableParam<core::Str>>> maybes = flat_options::listOf2<core::NullableParam<core::Str>>(nullptr, TEMPER_STR("a"));
    core::Str string3 = std::to_string(core::List::length<core::NullableParam<core::Str>>(maybes)) + " ";
    core::NullableParam<core::Str> subject11 = flat_options::lastOf<core::NullableParam<core::Str>>(maybes);
    core::NullableParam<int32_t> subject12 = flat_options::lastOf<core::NullableParam<int32_t>>(flat_options::listOf2<core::NullableParam<int32_t>>(1, nullptr));
    core::Console::log(temper_globals::console.value, string3 + (subject11 == nullptr ? TEMPER_STR("null") : subject11.value) + " " + std::to_string(subject12 == nullptr ? -1 : subject12.value) + " " + std::to_string(flat_options::lastOf<int32_t>(listOf2<int32_t>(2, 3))));
    std::shared_ptr<std::vector<std::shared_ptr<core::Empty>>> empties = flat_options::listOf2<std::shared_ptr<core::Empty>>(core::empty(), core::empty());
    std::shared_ptr<core::Empty> maybeEmpty = flat_options::eitherOr<std::shared_ptr<core::Empty>>(nullptr, core::empty());
    core::Console::log(temper_globals::console.value, std::to_string(core::List::length<std::shared_ptr<core::Empty>>(empties)) + " " + core::Boolean::toString(maybeEmpty != nullptr) + " " + core::Boolean::toString(flat_options::firstOrNull<std::shared_ptr<core::Empty>>(core::List::make<std::shared_ptr<core::Empty>>()) == nullptr) + " " + core::Boolean::toString(flat_options::isNull<std::shared_ptr<core::Empty>>(core::empty())));
    std::shared_ptr<std::vector<core::NullableParam<core::Str>>> firsts = flat_options::listOf2<core::NullableParam<core::Str>>(flat_options::firstOrNull<core::Str>(core::List::make<core::Str>(TEMPER_STR("p"))), flat_options::firstOrNull<core::Str>(core::List::make<core::Str>()));
    core::Str string4 = std::to_string(core::List::length<core::NullableParam<core::Str>>(firsts)) + " ";
    core::NullableParam<core::Str> subject13 = flat_options::relay<core::NullableParam<core::Str>>(core::List::get<core::NullableParam<core::Str>>(firsts, 0));
    core::NullableParam<core::Str> subject14 = flat_options::relay<core::NullableParam<core::Str>>(core::List::get<core::NullableParam<core::Str>>(firsts, 1));
    core::Console::log(temper_globals::console.value, string4 + (subject13 == nullptr ? TEMPER_STR("null") : subject13.value) + " " + (subject14 == nullptr ? TEMPER_STR("null") : subject14.value) + " " + core::Boolean::toString(core::List::get<core::NullableParam<core::Str>>(firsts, 1) == nullptr));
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
    std::shared_ptr<std::vector<core::Str>> dg = flat_options::pairWith<core::Str>(TEMPER_STR("f"), noString);
    core::Str string5 = core::List::get<core::Str>(dd, 0) + core::List::get<core::Str>(dd, 1) + " " + core::List::get<core::Str>(de, 0) + core::List::get<core::Str>(de, 1) + " " + core::List::get<core::Str>(df, 0) + core::List::get<core::Str>(df, 1) + " " + core::List::get<core::Str>(dg, 0) + core::List::get<core::Str>(dg, 1) + " ";
    core::NullableParam<core::Str> subject23 = flat_options::withDefault<core::Str>(TEMPER_STR("v"), noString);
    core::Console::log(temper_globals::console.value, string5 + (subject23 == nullptr ? TEMPER_STR("null") : subject23.value));
    core::Console::log(temper_globals::console.value, flat_options::maybeWith<core::Str>(TEMPER_STR("g")) + " " + flat_options::maybeWith<core::Str>(TEMPER_STR("g"), TEMPER_STR("h")) + " " + std::to_string(flat_options::maybeWith<int32_t>(1, nullptr)) + " " + flat_options::ignoring<core::Str>(TEMPER_STR("i")) + " " + std::to_string(flat_options::ignoring<int32_t>(2, 3)));
    core::Str string6 = radixed(0) + " " + radixed(2) + " ";
    core::NullableParam<int32_t> subject24 = flat_options::logged(5, TEMPER_STR("receiver"));
    int32_t int32 = subject24 == nullptr ? 0 : subject24.value;
    core::NullableParam<int32_t> value = flat_options::logged(nullptr, TEMPER_STR("radix"));
    core::Console::log(temper_globals::console.value, string6 + (value == nullptr ? core::Str(std::to_string(int32)) : core::Int::toString(int32, value.value)));
    core::Str value6 = added(0);
    core::Console::log(temper_globals::console.value, value6 + " " + added(1));
    core::Str value7 = spliced(1, -1, 1);
    core::Str value8 = spliced(-1, 1, 1);
    core::Str value9 = spliced(1, 1, -1);
    core::Console::log(temper_globals::console.value, value7 + " " + value8 + " " + value9 + " " + spliced(2, 0, 1));
    core::Str value10 = others(0);
    core::Console::log(temper_globals::console.value, value10 + " " + others(1));
    std::shared_ptr<std::vector<std::shared_ptr<Cell<int32_t>>>> cells = core::List::make<std::shared_ptr<Cell<int32_t>>>(Cell<int32_t>::make(nullptr), Cell<int32_t>::make(1));
    core::List::get<std::shared_ptr<Cell<int32_t>>>(cells, 0)->held = nullptr;
    core::NullableParam<int32_t> old = core::List::get<std::shared_ptr<Cell<int32_t>>>(cells, 1)->swap(nullptr);
    std::shared_ptr<std::vector<core::NullableParam<int32_t>>> heldNow = core::List::map(cells, [](std::shared_ptr<Cell<int32_t>> c) -> core::NullableParam<int32_t> { return c->held; });
    core::Str string7 = std::to_string(old == nullptr ? -1 : old.value) + " ";
    core::NullableParam<int32_t> subject25 = core::List::get<std::shared_ptr<Cell<int32_t>>>(cells, 1)->held;
    core::NullableParam<int32_t> subject26 = flat_options::eitherInt(nullptr, 3);
    core::NullableParam<int32_t> subject27 = flat_options::lastOf<core::NullableParam<int32_t>>(flat_options::listOf2<core::NullableParam<int32_t>>(2, nullptr));
    core::Console::log(temper_globals::console.value, string7 + std::to_string(subject25 == nullptr ? -1 : subject25.value) + " " + std::to_string(core::List::length<core::NullableParam<int32_t>>(heldNow)) + " " + std::to_string(subject26 == nullptr ? -1 : subject26.value) + " " + std::to_string(subject27 == nullptr ? -1 : subject27.value));
    std::shared_ptr<core::Mapped::Ordered<core::Str, core::NullableParam<core::Str>>> byKey = core::Map::make<core::Str, core::NullableParam<core::Str>>(core::List::make<std::shared_ptr<core::Pair<core::Str, core::NullableParam<core::Str>>>>(core::PairFactory::make<core::Str, core::NullableParam<core::Str>>(TEMPER_STR("a"), nullptr), core::PairFactory::make<core::Str, core::NullableParam<core::Str>>(TEMPER_STR("b"), TEMPER_STR("x"))));
    core::NullableParam<core::Str> fromA = flat_options::lookup<core::Str>(byKey, TEMPER_STR("a"), TEMPER_STR("f"));
    core::NullableParam<core::Str> fromB = flat_options::lookup<core::Str>(byKey, TEMPER_STR("b"), nullptr);
    core::NullableParam<core::Str> fromC = flat_options::lookup<core::Str>(byKey, TEMPER_STR("c"), TEMPER_STR("f"));
    Pick<core::Str> firstOf = [](core::NullableParam<core::Str> a, core::NullableParam<core::Str> b) -> core::NullableParam<core::Str> { { if (a == nullptr) { return b; } else { return a; } } };
    core::NullableParam<core::Str> picked1 = flat_options::picked<core::Str>(firstOf, nullptr, TEMPER_STR("y"));
    core::NullableParam<core::Str> picked2 = flat_options::picked<core::Str>(firstOf, TEMPER_STR("z"), nullptr);
    core::NullableParam<core::Str> picked3 = flat_options::picked<core::Str>(firstOf, nullptr, nullptr);
    core::NullableParam<core::Str> part6 = fromA;
    core::NullableParam<core::Str> part7 = fromB;
    core::NullableParam<core::Str> part8 = fromC;
    core::NullableParam<core::Str> part9 = picked1;
    core::NullableParam<core::Str> part10 = picked2;
    core::NullableParam<core::Str> part11 = picked3;
    core::Console::log(temper_globals::console.value, (part6 == nullptr ? TEMPER_STR("null") : part6.value) + " " + (part7 == nullptr ? TEMPER_STR("null") : part7.value) + " " + (part8 == nullptr ? TEMPER_STR("null") : part8.value) + " " + (part9 == nullptr ? TEMPER_STR("null") : part9.value) + " " + (part10 == nullptr ? TEMPER_STR("null") : part10.value) + " " + (part11 == nullptr ? TEMPER_STR("null") : part11.value));
    core::Console::log(temper_globals::console.value, flat_options::nameHeld<std::shared_ptr<Named>>(core::to_base<Holder<std::shared_ptr<Named>>>(C5<std::shared_ptr<Named>>::make(nullptr))) + " " + flat_options::nameHeld<std::shared_ptr<Named>>(core::to_base<Holder<std::shared_ptr<Named>>>(C5<std::shared_ptr<Named>>::make(Named::make(TEMPER_STR("w"))))) + " " + flat_options::nameHeld<std::shared_ptr<Named>>(core::to_base<Holder<std::shared_ptr<Named>>>(C5<std::shared_ptr<Named>>::make(Named::make(TEMPER_STR("v"))))));
    std::shared_ptr<Source<std::shared_ptr<Named>>> fixedNone = core::to_base<Source<std::shared_ptr<Named>>>(Fixed::make(nullptr));
    std::shared_ptr<Source<std::shared_ptr<Named>>> fixedA = core::to_base<Source<std::shared_ptr<Named>>>(Fixed::make(Named::make(TEMPER_STR("a"))));
    core::Console::log(temper_globals::console.value, flat_options::sourceName<std::shared_ptr<Named>>(fixedNone) + " " + flat_options::sourceName<std::shared_ptr<Named>>(fixedA) + " " + fixedNone->put(nullptr) + " " + fixedA->put(Named::make(TEMPER_STR("b"))));
    std::shared_ptr<Picker> picker = Picker::make();
    core::Str string8 = flat_options::sourceName<std::shared_ptr<Named>>(core::to_base<Source<std::shared_ptr<Named>>>(Passing<std::shared_ptr<Named>>::make(nullptr))) + " " + flat_options::sourceName<std::shared_ptr<Named>>(core::to_base<Source<std::shared_ptr<Named>>>(Passing<std::shared_ptr<Named>>::make(Named::make(TEMPER_STR("c"))))) + " ";
    core::NullableParam<int32_t> subject28 = picker->pick<int32_t>(nullptr, 1);
    core::NullableParam<core::Str> part12 = picker->pick<core::Str>(TEMPER_STR("d"), TEMPER_STR("e"));
    core::Console::log(temper_globals::console.value, string8 + std::to_string(subject28 == nullptr ? -1 : subject28.value) + " " + (part12 == nullptr ? TEMPER_STR("null") : part12.value));
    std::shared_ptr<Titled> noTitled = flat_options::upTitled<std::shared_ptr<Crate>, std::shared_ptr<Crate>>(nullptr);
    std::shared_ptr<Titled> titled = flat_options::upTitled<std::shared_ptr<Crate>, std::shared_ptr<Crate>>(Crate::make());
    core::NullableParam<int32_t> subject29 = flat_options::upFormal<int32_t, int32_t>(nullptr);
    core::NullableParam<int32_t> subject30 = flat_options::upFormal<int32_t, int32_t>(2);
    core::NullableParam<int32_t> subject31 = flat_options::upNullableFormal<int32_t, int32_t>(nullptr);
    core::NullableParam<int32_t> subject32 = flat_options::upNullableFormal<int32_t, int32_t>(3);
    core::NullableParam<core::Str> subject33 = titled == nullptr ? nullptr : core::NullableParam<core::Str>(titled->title());
    core::Console::log(temper_globals::console.value, std::to_string(subject29 == nullptr ? -1 : subject29.value) + " " + std::to_string(subject30 == nullptr ? -1 : subject30.value) + " " + std::to_string(subject31 == nullptr ? -1 : subject31.value) + " " + std::to_string(subject32 == nullptr ? -1 : subject32.value) + " " + core::Boolean::toString(noTitled == nullptr) + " " + (subject33 == nullptr ? TEMPER_STR("-") : subject33.value));
    std::shared_ptr<Slot<core::NullableParam<int32_t>>> slot = core::to_base<Slot<core::NullableParam<int32_t>>>(IntSlot::make(1));
    core::NullableParam<int32_t> nextInt = slot->get_value() == nullptr ? core::NullableParam<int32_t>(1) : nullptr;
    slot->set_value(nextInt);
    core::NullableParam<int32_t> subject34 = slot->get_value();
    int32_t slotted = subject34 == nullptr ? -1 : subject34.value;
    flat_options::setSeven(slot);
    std::function<core::NullableParam<core::Str>(core::Str)> shout = [](core::Str s) -> core::NullableParam<core::Str> { if (s.empty()) { return nullptr; } else { return s + "!"; } };
    {
      int32_t i = 0;
      while (i < 200000) {
        shout = flat_options::same<core::Str>(shout);
        i = core::Int::add(i, 1);
      }
    }
    core::Str string9 = std::to_string(slotted) + " ";
    core::NullableParam<int32_t> subject35 = slot->get_value();
    int32_t value11 = subject35 == nullptr ? -1 : subject35.value;
    core::NullableParam<core::Str> subject36 = shout(TEMPER_STR("a"));
    core::Str value12 = subject36 == nullptr ? TEMPER_STR("null") : subject36.value;
    core::NullableParam<core::Str> subject37 = shout(core::Str());
    core::Console::log(temper_globals::console.value, string9 + std::to_string(value11) + " " + value12 + " " + (subject37 == nullptr ? TEMPER_STR("null") : subject37.value));
    std::shared_ptr<std::vector<core::NullableParam<core::Str>>> nothing = core::List::make<core::NullableParam<core::Str>>(nullptr);
    core::Console::log(temper_globals::console.value, TEMPER_STR("before"));
    core::Console::log(temper_globals::console.value, flat_options::firstNonNull<core::Str, core::Str>(nothing));
    core::Console::log(temper_globals::console.value, TEMPER_STR("after"));
  });
}

}  // namespace flat_options
