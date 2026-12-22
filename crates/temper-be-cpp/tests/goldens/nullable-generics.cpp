// init.hpp
#pragma once

#include <temper-core/any_value.hpp>
#include <temper-core/nullable_param.hpp>
#include <temper-core/pair.hpp>
#include <temper-core/str.hpp>
#include <temper-core/list.hpp>
#include <temper-core/int.hpp>
#include <temper-core/list_builder.hpp>
#include <temper-core/mapped.hpp>
#include <cstdint>
#include <functional>
#include <memory>
#include <vector>

namespace nullable_generics {

// Runs the module's top level, once. Exported functions, constructors,
// static functions, and accessors run it first, so calling it is
// optional.
void global_init_init();

template <class T>
struct Slot;
struct Named;
template <class T>
struct Box;
template <class T>
struct Holder;
template <class V>
struct Mid;
template <class T>
struct Valued;
template <class T>
struct Sink;
template <class U>
struct Held;
template <class U>
struct Deep;
struct IntBox;
template <class U>
struct Shelf;
template <class U>
struct Empty;
struct IntCell;
struct IntSink;
template <class T>
struct Pile;
template <class T>
struct Labeled;
template <class T>
struct Holds;
template <class U>
struct Pod;
template <class U>
struct Perch;
template <class V>
struct Cell;

using IntMaybe = std::function<temper::core::NullableParam<int32_t>(int32_t i)>;
using OnMaybe = std::function<temper::core::NullableParam<int32_t>(IntMaybe f)>;
template <class T>
using Mixed = std::function<temper::core::NullableParam<int32_t>(temper::core::Nullable<T> x)>;
using MaybeMaker = std::function<temper::core::NullableParam<IntMaybe>(int32_t i)>;
using OnMaybeOr = std::function<temper::core::NullableParam<int32_t>(temper::core::NullableParam<IntMaybe> f)>;
template <class T>
using Make = std::function<T(int32_t i)>;
template <class T>
using OnOr = std::function<temper::core::NullableParam<int32_t>(T f)>;
template <class R>
using Making = std::function<R()>;

template <class T>
struct Slot : public std::enable_shared_from_this<Slot<T>> {
  T value;
  static std::shared_ptr<Slot<T>> make(T value);
  temper::core::Nullable<T> kept(bool keep) const;
  T get_value() const;
};

struct Named : public std::enable_shared_from_this<Named> {
  temper::core::Str name;
  static std::shared_ptr<Named> make(temper::core::Str const & name);
  temper::core::Str get_name() const;
};

template <class T>
struct Box : public std::enable_shared_from_this<Box<T>> {
  T item;
  static std::shared_ptr<Box<T>> make(T item);
  std::shared_ptr<std::vector<temper::core::Nullable<T>>> all() const;
  T get_item() const;
};

template <class T>
struct Holder : public virtual temper::core::AnyValueBase {
  virtual T get() const = 0;
  virtual temper::core::Str name() const;
};

template <class V>
struct Mid : public virtual Holder<V> {};

template <class T>
struct Valued : public virtual temper::core::AnyValueBase {
  virtual T get_value() const = 0;
};

template <class T>
struct Sink : public virtual temper::core::AnyValueBase {
  virtual void put(T x) = 0;
};

template <class U>
struct Held : public virtual Holder<temper::core::Nullable<U>> {
  U item;
  static std::shared_ptr<Held<U>> make(U item);
  temper::core::Nullable<U> get() const override;
  U get_item() const;
};

template <class U>
struct Deep : public virtual Mid<temper::core::Nullable<U>> {
  U item;
  static std::shared_ptr<Deep<U>> make(U item);
  temper::core::Nullable<U> get() const override;
  U get_item() const;
};

struct IntBox : public virtual Holder<temper::core::NullableParam<int32_t>> {
  int32_t item;
  static std::shared_ptr<IntBox> make(int32_t item);
  temper::core::NullableParam<int32_t> get() const override;
  int32_t get_item() const;
};

template <class U>
struct Shelf : public virtual Holder<temper::core::Nullable<U>> {
  U item;
  static std::shared_ptr<Shelf<U>> make(U item);
  temper::core::Nullable<U> get() const override;
  U get_item() const;
};

template <class U>
struct Empty : public virtual Holder<temper::core::Nullable<U>> {
  static std::shared_ptr<Empty<U>> make();
  temper::core::Nullable<U> get() const override;
};

struct IntCell : public virtual Valued<temper::core::NullableParam<int32_t>> {
  temper::core::NullableParam<int32_t> value;
  static std::shared_ptr<IntCell> make(temper::core::NullableParam<int32_t> value);
  temper::core::NullableParam<int32_t> get_value() const override;
};

struct IntSink : public virtual Sink<temper::core::NullableParam<int32_t>> {
  temper::core::NullableParam<int32_t> last;
  static std::shared_ptr<IntSink> make();
  void put(temper::core::NullableParam<int32_t> x) override;
  temper::core::NullableParam<int32_t> get_last();
};

template <class T>
struct Pile : public virtual temper::core::AnyValueBase {
  virtual std::shared_ptr<std::vector<temper::core::Nullable<T>>> all() const = 0;
};

template <class T>
struct Labeled : public virtual Pile<T> {
  T top;
  T label;
  static std::shared_ptr<Labeled<T>> make(T top, T label);
  std::shared_ptr<std::vector<temper::core::Nullable<T>>> all() const override;
  T get_top() const;
  T get_label() const;
};

template <class T>
struct Holds : public std::enable_shared_from_this<Holds<T>> {
  std::function<temper::core::Nullable<T>(T)> f;
  static std::shared_ptr<Holds<T>> make(std::function<temper::core::Nullable<T>(T)> const & f);
  std::function<temper::core::Nullable<T>(T)> get_f() const;
};

template <class U>
struct Pod : public std::enable_shared_from_this<Pod<U>> {
  U item;
  temper::core::Nullable<U> spare;
  static std::shared_ptr<Pod<U>> make(U item, temper::core::Nullable<U> spare);
  U get_item() const;
  temper::core::Nullable<U> get_spare() const;
};

template <class U>
struct Perch : public std::enable_shared_from_this<Perch<U>> {
  temper::core::Nullable<U> held;
  static std::shared_ptr<Perch<U>> make(temper::core::Nullable<U> held);
  temper::core::Nullable<U> get_held();
};

template <class V>
struct Cell : public std::enable_shared_from_this<Cell<V>> {
  temper::core::Nullable<V> held;
  static std::shared_ptr<Cell<V>> make(temper::core::Nullable<V> held);
  temper::core::Nullable<V> get_held();
};

void fill(std::shared_ptr<std::vector<temper::core::NullableParam<int32_t>>> const & b);
int32_t total(std::shared_ptr<temper::core::Mapped::Ordered<temper::core::Str, temper::core::NullableParam<int32_t>>> const & m);
int32_t applyOr(int32_t x, IntMaybe const & f);
int32_t mapIntOr(int32_t x, std::function<temper::core::NullableParam<int32_t>(int32_t)> const & f);
int32_t applyAll(int32_t x, std::shared_ptr<std::vector<IntMaybe>> const & fs);
temper::core::NullableParam<IntMaybe> makeMaybe(int32_t i);
int32_t callOr(temper::core::NullableParam<IntMaybe> f, int32_t x);
bool firstIsNull(std::shared_ptr<std::vector<int32_t>> const & ls);
bool anyNull(std::shared_ptr<std::vector<int32_t>> const & ls);
int32_t countNulls(std::shared_ptr<std::vector<int32_t>> const & ls);
bool madeNull(Making<int32_t> const & m);

template <class T>
temper::core::Nullable<T> firstOrNull(std::shared_ptr<std::vector<T>> const & ls) {
  global_init_init();
  if (temper::core::List::isEmpty<T>(ls)) {
    return nullptr;
  } else {
    return temper::core::List::get<T>(ls, 0);
  }
}

template <class T>
std::shared_ptr<Slot<T>> Slot<T>::make(T value) {
  global_init_init();
  std::shared_ptr<Slot<T>> self = std::make_shared<Slot<T>>();
  self->value = value;
  return self;
}

template <class T>
temper::core::Nullable<T> Slot<T>::kept(bool keep) const {
  if (keep) {
    return this->value;
  } else {
    return nullptr;
  }
}

template <class T>
T Slot<T>::get_value() const {
  return this->value;
}

template <class T>
T withDefault(T x, temper::core::Nullable<T> y) {
  global_init_init();
  T y2 = y == nullptr ? x : temper::core::value_of<T>(y);
  return y2;
}

template <class T>
T withDefault(T x) {
  return withDefault<T>(x, nullptr);
}

template <class T>
T pick(T x, std::shared_ptr<std::vector<temper::core::Nullable<T>>> const & ls) {
  global_init_init();
  {
    temper::core::Nullable<T> subject = temper::core::List::get<temper::core::Nullable<T>>(ls, 0);
    if (subject == nullptr) {
      return x;
    } else {
      return temper::core::value_of<T>(subject);
    }
  }
}

template <class T>
T tryMap(T x, std::function<temper::core::Nullable<T>(T)> const & f) {
  global_init_init();
  {
    temper::core::Nullable<T> subject = f(x);
    if (subject == nullptr) {
      return x;
    } else {
      return temper::core::value_of<T>(subject);
    }
  }
}

template <class T>
std::shared_ptr<Box<T>> Box<T>::make(T item) {
  global_init_init();
  std::shared_ptr<Box<T>> self = std::make_shared<Box<T>>();
  self->item = item;
  return self;
}

template <class T>
std::shared_ptr<std::vector<temper::core::Nullable<T>>> Box<T>::all() const {
  return temper::core::List::make<temper::core::Nullable<T>>(this->item, nullptr);
}

template <class T>
T Box<T>::get_item() const {
  return this->item;
}

template <class TA, class TB>
std::shared_ptr<temper::core::Pair<TA, temper::core::Nullable<TB>>> pairUp(TA a, TB b) {
  global_init_init();
  return temper::core::PairFactory::make<TA, temper::core::Nullable<TB>>(a, b);
}

template <class T>
std::shared_ptr<std::vector<T>> compact(std::shared_ptr<std::vector<temper::core::Nullable<T>>> const & ls) {
  global_init_init();
  std::shared_ptr<std::vector<T>> b = temper::core::ListBuilder::make<T>();
  {
    int32_t length = temper::core::List::length<temper::core::Nullable<T>>(ls);
    int32_t i = 0;
    while (i < length) {
      temper::core::Nullable<T> x = temper::core::List::get<temper::core::Nullable<T>>(ls, i);
      i = temper::core::Int::add(i, 1);
      if (x != nullptr) {
        temper::core::ListBuilder::add<T>(b, temper::core::value_of<T>(x));
      }
    }
  }
  return temper::core::List::toList<T>(b);
}

template <class T>
temper::core::Str Holder<T>::name() const {
  return TEMPER_STR("h");
}

template <class U>
std::shared_ptr<Held<U>> Held<U>::make(U item) {
  std::shared_ptr<Held<U>> self = std::make_shared<Held<U>>();
  self->item = item;
  return self;
}

template <class U>
temper::core::Nullable<U> Held<U>::get() const {
  return this->item;
}

template <class U>
U Held<U>::get_item() const {
  return this->item;
}

template <class U>
std::shared_ptr<Deep<U>> Deep<U>::make(U item) {
  std::shared_ptr<Deep<U>> self = std::make_shared<Deep<U>>();
  self->item = item;
  return self;
}

template <class U>
temper::core::Nullable<U> Deep<U>::get() const {
  return this->item;
}

template <class U>
U Deep<U>::get_item() const {
  return this->item;
}

template <class U>
std::shared_ptr<Shelf<U>> Shelf<U>::make(U item) {
  std::shared_ptr<Shelf<U>> self = std::make_shared<Shelf<U>>();
  self->item = item;
  return self;
}

template <class U>
temper::core::Nullable<U> Shelf<U>::get() const {
  return this->item;
}

template <class U>
U Shelf<U>::get_item() const {
  return this->item;
}

template <class U>
std::shared_ptr<Empty<U>> Empty<U>::make() {
  std::shared_ptr<Empty<U>> self = std::make_shared<Empty<U>>();
  return self;
}

template <class U>
temper::core::Nullable<U> Empty<U>::get() const {
  return nullptr;
}

template <class T>
std::shared_ptr<Labeled<T>> Labeled<T>::make(T top, T label) {
  global_init_init();
  std::shared_ptr<Labeled<T>> self = std::make_shared<Labeled<T>>();
  self->top = top;
  self->label = label;
  return self;
}

template <class T>
std::shared_ptr<std::vector<temper::core::Nullable<T>>> Labeled<T>::all() const {
  return temper::core::List::make<temper::core::Nullable<T>>(this->top, nullptr);
}

template <class T>
T Labeled<T>::get_top() const {
  return this->top;
}

template <class T>
T Labeled<T>::get_label() const {
  return this->label;
}

template <class T>
int32_t present(std::shared_ptr<Pile<T>> const & p) {
  global_init_init();
  return temper::core::List::length<T>(nullable_generics::compact<T>(p->all()));
}

template <class T>
std::function<temper::core::Nullable<T>(T)> maker(T x, bool keep) {
  global_init_init();
  if (keep) {
    return [=](T) -> temper::core::Nullable<T> { return x; };
  } else {
    return [](T) -> temper::core::Nullable<T> { return nullptr; };
  }
}

template <class T>
std::shared_ptr<Holds<T>> Holds<T>::make(std::function<temper::core::Nullable<T>(T)> const & f) {
  std::shared_ptr<Holds<T>> self = std::make_shared<Holds<T>>();
  self->f = f;
  return self;
}

template <class T>
std::function<temper::core::Nullable<T>(T)> Holds<T>::get_f() const {
  return this->f;
}

template <class T>
int32_t applyMixed(temper::core::Nullable<T> x, std::shared_ptr<std::vector<Mixed<T>>> const & fs) {
  global_init_init();
  int32_t sum = 0;
  {
    int32_t length = temper::core::List::length<Mixed<T>>(fs);
    int32_t i = 0;
    while (i < length) {
      Mixed<T> f = temper::core::List::get<Mixed<T>>(fs, i);
      i = temper::core::Int::add(i, 1);
      temper::core::NullableParam<int32_t> subject = f(x);
      sum = temper::core::Int::add(sum, subject == nullptr ? -1 : subject.value);
    }
  }
  return sum;
}

template <class U>
std::shared_ptr<Pod<U>> Pod<U>::make(U item, temper::core::Nullable<U> spare) {
  std::shared_ptr<Pod<U>> self = std::make_shared<Pod<U>>();
  self->item = item;
  self->spare = spare;
  return self;
}

template <class U>
U Pod<U>::get_item() const {
  return this->item;
}

template <class U>
temper::core::Nullable<U> Pod<U>::get_spare() const {
  return this->spare;
}

template <class U>
std::shared_ptr<Perch<U>> Perch<U>::make(temper::core::Nullable<U> held) {
  std::shared_ptr<Perch<U>> self = std::make_shared<Perch<U>>();
  self->held = held;
  return self;
}

template <class U>
temper::core::Nullable<U> Perch<U>::get_held() {
  return this->held;
}

template <class V>
temper::core::Nullable<V> eitherOr(temper::core::Nullable<V> a, temper::core::Nullable<V> b) {
  global_init_init();
  if (a != nullptr) {
    return a;
  } else {
    return b;
  }
}

template <class V>
std::shared_ptr<Cell<V>> Cell<V>::make(temper::core::Nullable<V> held) {
  global_init_init();
  std::shared_ptr<Cell<V>> self = std::make_shared<Cell<V>>();
  self->held = held;
  return self;
}

template <class V>
temper::core::Nullable<V> Cell<V>::get_held() {
  return this->held;
}

}  // namespace nullable_generics

// init.cpp
#include <nullable-generics/init.hpp>

#include <temper-core/temper_bubble.hpp>
#include <temper-core/base_types.hpp>
#include <temper-core/module_init.hpp>
#include <temper-core/casting.hpp>
#include <temper-core/boolean.hpp>
#include <temper-core/console.hpp>
#include <temper-core/map_builder.hpp>
#include <temper-core/map.hpp>
#include <string>

namespace nullable_generics {

namespace core = temper::core;

std::shared_ptr<Named> Named::make(core::Str const & name) {
  global_init_init();
  std::shared_ptr<Named> self = std::make_shared<Named>();
  self->name = name;
  return self;
}

core::Str Named::get_name() const {
  return this->name;
}

template <class A, class B>
static std::shared_ptr<core::Pair<A, core::Nullable<B>>> halfNamed(A a) {
  return core::PairFactory::make<A, core::Nullable<B>>(a, nullptr);
}

template <class T>
static T known(core::Nullable<T> x) {
  return core::not_null(x);
}

static core::NullableParam<int32_t> positive(int32_t n) {
  if (n > 0) {
    return n;
  } else {
    return nullptr;
  }
}

void fill(std::shared_ptr<std::vector<core::NullableParam<int32_t>>> const & b) {
  global_init_init();
  core::ListBuilder::add<core::NullableParam<int32_t>>(b, nullptr);
  core::ListBuilder::add<core::NullableParam<int32_t>>(b, 7);
}

int32_t total(std::shared_ptr<core::Mapped::Ordered<core::Str, core::NullableParam<int32_t>>> const & m) {
  global_init_init();
  std::shared_ptr<int32_t> n = std::make_shared<int32_t>(0);
  core::Mapped::forEach(m, [=](core::Str, core::NullableParam<int32_t> v) -> void { if (v != nullptr) { *n = core::Int::add((*n), v.value); } });
  return (*n);
}

template <class W>
static int32_t size(std::shared_ptr<Box<W>> const & b) {
  return core::List::length<core::Nullable<W>>(b->all());
}

template <class W>
static W relay(W w) {
  return nullable_generics::pick<W>(w, core::List::make<core::Nullable<W>>(nullptr));
}

static core::NullableParam<int32_t> halve(int32_t i) {
  if (i % 2 == 0) {
    return i / 2;
  } else {
    return nullptr;
  }
}

static core::NullableParam<core::Str> dropS(core::Str const & s) {
  if (s == TEMPER_STR("s")) {
    return nullptr;
  } else {
    return s;
  }
}

std::shared_ptr<IntBox> IntBox::make(int32_t item) {
  std::shared_ptr<IntBox> self = std::make_shared<IntBox>();
  self->item = item;
  return self;
}

core::NullableParam<int32_t> IntBox::get() const {
  return this->item;
}

int32_t IntBox::get_item() const {
  return this->item;
}

std::shared_ptr<IntCell> IntCell::make(core::NullableParam<int32_t> value) {
  std::shared_ptr<IntCell> self = std::make_shared<IntCell>();
  self->value = value;
  return self;
}

core::NullableParam<int32_t> IntCell::get_value() const {
  return this->value;
}

std::shared_ptr<IntSink> IntSink::make() {
  std::shared_ptr<IntSink> self = std::make_shared<IntSink>();
  self->last = 0;
  return self;
}

void IntSink::put(core::NullableParam<int32_t> x) {
  this->last = x;
}

core::NullableParam<int32_t> IntSink::get_last() {
  return this->last;
}

static int32_t take(std::shared_ptr<Holder<core::NullableParam<int32_t>>> const & h) {
  {
    core::NullableParam<int32_t> subject = h->get();
    if (subject == nullptr) {
      return 0;
    } else {
      return subject.value;
    }
  }
}

static std::shared_ptr<Holder<core::NullableParam<int32_t>>> mk() {
  return core::to_base<Holder<core::NullableParam<int32_t>>>(Held<int32_t>::make(3));
}

template <class W>
static std::shared_ptr<Holder<core::Nullable<W>>> up(std::shared_ptr<Held<W>> const & b) {
  return core::to_base<Holder<core::Nullable<W>>>(b);
}

static core::Str shown(std::shared_ptr<Holder<core::NullableParam<int32_t>>> const & h) {
  core::NullableParam<int32_t> subject = h->get();
  return std::to_string(subject == nullptr ? -1 : subject.value);
}

int32_t applyOr(int32_t x, IntMaybe const & f) {
  global_init_init();
  {
    core::NullableParam<int32_t> subject = f(x);
    if (subject == nullptr) {
      return -1;
    } else {
      return subject.value;
    }
  }
}

int32_t mapIntOr(int32_t x, std::function<core::NullableParam<int32_t>(int32_t)> const & f) {
  global_init_init();
  {
    core::NullableParam<int32_t> subject = f(x);
    if (subject == nullptr) {
      return -1;
    } else {
      return subject.value;
    }
  }
}

int32_t applyAll(int32_t x, std::shared_ptr<std::vector<IntMaybe>> const & fs) {
  global_init_init();
  int32_t sum = 0;
  {
    int32_t length = core::List::length<IntMaybe>(fs);
    int32_t i = 0;
    while (i < length) {
      IntMaybe f = core::List::get<IntMaybe>(fs, i);
      i = core::Int::add(i, 1);
      core::NullableParam<int32_t> subject = f(x);
      sum = core::Int::add(sum, subject == nullptr ? -1 : subject.value);
    }
  }
  return sum;
}

static core::NullableParam<int32_t> halveOr(int32_t i) {
  if (i % 2 == 0) {
    return i / 2;
  } else {
    return nullptr;
  }
}

static core::NullableParam<int32_t> sized(core::NullableParam<core::Str> s) {
  if (s == nullptr) {
    return nullptr;
  } else {
    return 1;
  }
}

template <class U>
static core::Nullable<U> firstOf(std::shared_ptr<std::vector<core::Nullable<U>>> const & ls) {
  return core::List::get<core::Nullable<U>>(ls, 0);
}

template <class U>
static U same(U x) {
  return x;
}

template <class U>
static int32_t callWith(std::function<int32_t(core::Nullable<U>)> const & f, core::Nullable<U> x) {
  return f(x);
}

core::NullableParam<IntMaybe> makeMaybe(int32_t i) {
  global_init_init();
  if (i > 0) {
    return halveOr;
  } else {
    return nullptr;
  }
}

static core::NullableParam<int32_t> onMaybeOr(core::NullableParam<IntMaybe> f) {
  if (f != nullptr) {
    return f.value(10);
  } else {
    return nullptr;
  }
}

int32_t callOr(core::NullableParam<IntMaybe> f, int32_t x) {
  global_init_init();
  if (f == nullptr) {
    return -2;
  }
  {
    core::NullableParam<int32_t> subject = f.value(x);
    if (subject == nullptr) {
      return -1;
    } else {
      return subject.value;
    }
  }
}

static int32_t makeOr(core::NullableParam<MaybeMaker> f, int32_t i, int32_t x) {
  if (f != nullptr) {
    return nullable_generics::callOr(f.value(i), x);
  } else {
    return -3;
  }
}

static int32_t onOr(core::NullableParam<OnMaybeOr> f, core::NullableParam<IntMaybe> g) {
  if (f == nullptr) {
    return -4;
  }
  {
    core::NullableParam<int32_t> subject = f.value(g);
    if (subject == nullptr) {
      return -1;
    } else {
      return subject.value;
    }
  }
}

static int32_t callSix(core::NullableParam<IntMaybe> g) {
  return nullable_generics::callOr(g, 6);
}

static int32_t makeFour(core::NullableParam<MaybeMaker> g) {
  return nullable_generics::makeOr(g, 1, 4);
}

static int32_t mapOr(core::NullableParam<Make<core::NullableParam<int32_t>>> f, int32_t x) {
  if (f == nullptr) {
    return -2;
  }
  {
    core::NullableParam<int32_t> subject = f.value(x);
    if (subject == nullptr) {
      return -1;
    } else {
      return subject.value;
    }
  }
}

static core::NullableParam<Make<core::NullableParam<int32_t>>> makeMapper(int32_t i) {
  if (i > 0) {
    return halveOr;
  } else {
    return nullptr;
  }
}

static int32_t makeMapOr(core::NullableParam<Make<core::NullableParam<Make<core::NullableParam<int32_t>>>>> f, int32_t i, int32_t x) {
  if (f != nullptr) {
    return nullable_generics::mapOr(f.value(i), x);
  } else {
    return -3;
  }
}

static core::NullableParam<int32_t> onMapper(core::NullableParam<Make<core::NullableParam<int32_t>>> f) {
  if (f != nullptr) {
    return f.value(10);
  } else {
    return nullptr;
  }
}

static int32_t onMapOr(core::NullableParam<OnOr<core::NullableParam<Make<core::NullableParam<int32_t>>>>> f, core::NullableParam<Make<core::NullableParam<int32_t>>> g) {
  if (f == nullptr) {
    return -4;
  }
  {
    core::NullableParam<int32_t> subject = f.value(g);
    if (subject == nullptr) {
      return -1;
    } else {
      return subject.value;
    }
  }
}

static int32_t mapSix(core::NullableParam<Make<core::NullableParam<int32_t>>> g) {
  return nullable_generics::mapOr(g, 6);
}

static core::NullableParam<core::Str> heldNow(std::shared_ptr<Cell<core::Str>> const & c) {
  return c->held;
}

bool firstIsNull(std::shared_ptr<std::vector<int32_t>> const & ls) {
  global_init_init();
  core::List::get<int32_t>(ls, 0);
  return false;
}

template <class T>
static bool someOf(std::shared_ptr<std::vector<T>> const & ls, std::function<bool(T)> const & p) {
  {
    int32_t i = 0;
    while (i < core::List::length<T>(ls)) {
      if (p(core::List::get<T>(ls, i))) {
        return true;
      }
      i = core::Int::add(i, 1);
    }
  }
  return false;
}

bool anyNull(std::shared_ptr<std::vector<int32_t>> const & ls) {
  global_init_init();
  return nullable_generics::someOf<int32_t>(ls, [](int32_t) -> bool { return false; });
}

int32_t countNulls(std::shared_ptr<std::vector<int32_t>> const & ls) {
  global_init_init();
  return core::List::length<int32_t>(core::List::filter(ls, [](int32_t) -> bool { return false; }));
}

bool madeNull(Making<int32_t> const & m) {
  global_init_init();
  m();
  return false;
}

void global_init_init() {
  core::init_once([] {
    std::shared_ptr<core::Console::Type> console = core::Console::get_console();
    std::shared_ptr<std::vector<core::Str>> strings = core::List::make<core::Str>(TEMPER_STR("a"), TEMPER_STR("b"));
    std::shared_ptr<std::vector<core::Str>> noStrings = core::List::make<core::Str>();
    std::shared_ptr<std::vector<int32_t>> ints = core::List::make<int32_t>(1, 2);
    core::NullableParam<core::Str> a = nullable_generics::firstOrNull<core::Str>(strings);
    core::NullableParam<core::Str> b = nullable_generics::firstOrNull<core::Str>(noStrings);
    core::NullableParam<int32_t> c = nullable_generics::firstOrNull<int32_t>(ints);
    core::Console::log(console, core::Boolean::toString(a == nullptr) + " " + core::Boolean::toString(b == nullptr) + " " + core::Boolean::toString(c == nullptr));
    core::NullableParam<core::Str> subject = nullable_generics::firstOrNull<core::Str>(core::List::make<core::Str>(TEMPER_STR("x")));
    core::Console::log(console, subject == nullptr ? TEMPER_STR("none") : subject.value);
    core::NullableParam<int32_t> subject2 = nullable_generics::firstOrNull<int32_t>(core::List::slice<int32_t>(ints, 1, 2));
    int32_t int32 = subject2 == nullptr ? -1 : subject2.value;
    core::NullableParam<int32_t> subject3 = nullable_generics::firstOrNull<int32_t>(core::List::make<int32_t>(3));
    core::Console::log(console, std::to_string(int32) + " " + std::to_string(subject3 == nullptr ? -1 : subject3.value));
    std::shared_ptr<Slot<core::Str>> slot = Slot<core::Str>::make(TEMPER_STR("s"));
    core::Console::log(console, core::Boolean::toString(slot->kept(true) == nullptr) + " " + core::Boolean::toString(slot->kept(false) == nullptr));
    core::NullableParam<core::Str> subject4 = Slot<core::Str>::make(TEMPER_STR("s"))->kept(true);
    core::Console::log(console, subject4 == nullptr ? TEMPER_STR("none") : subject4.value);
    std::shared_ptr<std::vector<std::shared_ptr<Named>>> nameds = core::List::make<std::shared_ptr<Named>>(Named::make(TEMPER_STR("m")));
    std::shared_ptr<std::vector<std::shared_ptr<Named>>> noNameds = core::List::make<std::shared_ptr<Named>>();
    std::shared_ptr<Named> n = nullable_generics::firstOrNull<std::shared_ptr<Named>>(core::List::make<std::shared_ptr<Named>>(Named::make(TEMPER_STR("n"))));
    core::Str string = core::Boolean::toString(nullable_generics::firstOrNull<std::shared_ptr<Named>>(nameds) == nullptr) + " " + core::Boolean::toString(nullable_generics::firstOrNull<std::shared_ptr<Named>>(noNameds) == nullptr) + " ";
    core::NullableParam<core::Str> subject5 = n == nullptr ? nullptr : core::NullableParam<core::Str>(n->name);
    core::Console::log(console, string + (subject5 == nullptr ? TEMPER_STR("none") : subject5.value));
    std::shared_ptr<Named> subject7 = nullable_generics::firstOrNull<std::shared_ptr<Named>>(noNameds);
    core::NullableParam<core::Str> subject6 = subject7 == nullptr ? nullptr : core::NullableParam<core::Str>(subject7->name);
    core::Console::log(console, subject6 == nullptr ? TEMPER_STR("none") : subject6.value);
    core::Console::log(console, nullable_generics::withDefault<core::Str>(TEMPER_STR("a"), TEMPER_STR("b")));
    core::Console::log(console, nullable_generics::withDefault<core::Str>(TEMPER_STR("a")));
    core::Console::log(console, std::to_string(nullable_generics::withDefault<int32_t>(1)) + " " + nullable_generics::withDefault<core::Str>(TEMPER_STR("c")) + " " + std::to_string(nullable_generics::withDefault<int32_t>(4, 5)));
    std::shared_ptr<core::Pair<int32_t, std::shared_ptr<Named>>> halfThree = halfNamed<int32_t, std::shared_ptr<Named>>(3);
    std::shared_ptr<core::Pair<int32_t, std::shared_ptr<Named>>> halfMade = halfNamed<int32_t, std::shared_ptr<Named>>(9);
    core::Console::log(console, std::to_string(halfThree->key) + " " + core::Boolean::toString(halfThree->value == nullptr) + " " + core::Boolean::toString(halfMade->value == nullptr));
    std::shared_ptr<Named> got;
    try {
      got = nullable_generics::known<std::shared_ptr<Named>>(halfThree->value);
    } catch (core::TemperBubble const &) {
      got = Named::make(TEMPER_STR("bubbled"));
    }
    int32_t minus;
    try {
      minus = nullable_generics::known<int32_t>(positive(0));
    } catch (core::TemperBubble const &) {
      minus = -1;
    }
    core::Console::log(console, nullable_generics::known<std::shared_ptr<Named>>(Named::make(TEMPER_STR("n")))->name + " " + got->name + " " + std::to_string(nullable_generics::known<int32_t>(2)) + " " + std::to_string(minus));
    std::shared_ptr<std::vector<core::NullableParam<int32_t>>> someInts = core::List::make<core::NullableParam<int32_t>>(nullptr, 2);
    std::shared_ptr<std::vector<core::NullableParam<core::Str>>> someStrs = core::List::make<core::NullableParam<core::Str>>(TEMPER_STR("a"), nullptr);
    core::Console::log(console, std::to_string(nullable_generics::pick<int32_t>(1, someInts)) + " " + nullable_generics::pick<core::Str>(TEMPER_STR("b"), someStrs) + " " + std::to_string(relay<int32_t>(6)) + " " + nullable_generics::relay<core::Str>(TEMPER_STR("r")));
    int32_t value2 = nullable_generics::tryMap<int32_t>(8, halve);
    int32_t value3 = nullable_generics::tryMap<int32_t>(3, halve);
    core::Str value4 = nullable_generics::tryMap<core::Str>(TEMPER_STR("s"), dropS);
    core::Console::log(console, std::to_string(value2) + " " + std::to_string(value3) + " " + value4 + " " + nullable_generics::tryMap<core::Str>(TEMPER_STR("t"), [](core::Str s) -> core::NullableParam<core::Str> { return s + "!"; }));
    std::shared_ptr<Box<int32_t>> box = Box<int32_t>::make(4);
    std::shared_ptr<std::vector<core::NullableParam<int32_t>>> all = box->all();
    core::Str value = std::to_string(core::List::length<core::NullableParam<int32_t>>(all)) + " ";
    core::NullableParam<int32_t> subject8 = core::List::get<core::NullableParam<int32_t>>(all, 0);
    core::NullableParam<int32_t> subject9 = core::List::get<core::NullableParam<int32_t>>(all, 1);
    core::Console::log(console, value + std::to_string(subject8 == nullptr ? -1 : subject8.value) + " " + std::to_string(subject9 == nullptr ? -1 : subject9.value) + " " + std::to_string(nullable_generics::size<core::Str>(Box<core::Str>::make(TEMPER_STR("s")))) + " " + std::to_string(nullable_generics::size<int32_t>(box)));
    std::shared_ptr<core::Pair<int32_t, core::NullableParam<core::Str>>> pair = nullable_generics::pairUp<int32_t, core::Str>(1, TEMPER_STR("x"));
    core::Str string2 = std::to_string(pair->key) + " ";
    core::NullableParam<core::Str> subject10 = pair->value;
    core::NullableParam<int32_t> subject11 = nullable_generics::pairUp<core::Str, int32_t>(TEMPER_STR("k"), 2)->value;
    core::Console::log(console, string2 + (subject10 == nullptr ? TEMPER_STR("none") : subject10.value) + " " + std::to_string(subject11 == nullptr ? -1 : subject11.value));
    std::shared_ptr<std::vector<core::NullableParam<int32_t>>> built = core::ListBuilder::make<core::NullableParam<int32_t>>();
    core::ListBuilder::add<core::NullableParam<int32_t>>(built, 1);
    nullable_generics::fill(built);
    std::shared_ptr<core::Mapped::Ordered<core::Str, core::NullableParam<int32_t>>> counts = core::Map::make<core::Str, core::NullableParam<int32_t>>(core::List::make<std::shared_ptr<core::Pair<core::Str, core::NullableParam<int32_t>>>>(core::PairFactory::make<core::Str, core::NullableParam<int32_t>>(TEMPER_STR("a"), nullptr), core::PairFactory::make<core::Str, core::NullableParam<int32_t>>(TEMPER_STR("b"), 3)));
    core::NullableParam<int32_t> subject12 = core::List::get<core::NullableParam<int32_t>>(built, 1);
    int32_t second = subject12 == nullptr ? -1 : subject12.value;
    core::NullableParam<int32_t> subject13 = core::List::get<core::NullableParam<int32_t>>(built, 2);
    int32_t third = subject13 == nullptr ? -1 : subject13.value;
    core::NullableParam<int32_t> subject14 = core::Mapped::getOr<core::Str, core::NullableParam<int32_t>>(counts, TEMPER_STR("a"), -1);
    int32_t gotA = subject14 == nullptr ? -2 : subject14.value;
    int32_t value5 = core::List::length<int32_t>(nullable_generics::compact<int32_t>(someInts));
    core::Str value6 = core::List::get<core::Str>(nullable_generics::compact<core::Str>(someStrs), 0);
    int32_t value7 = core::List::length<core::NullableParam<int32_t>>(built);
    int32_t value8 = core::List::length<int32_t>(nullable_generics::compact<int32_t>(core::List::toList<core::NullableParam<int32_t>>(built)));
    core::Console::log(console, std::to_string(value5) + " " + value6 + " " + std::to_string(value7) + " " + std::to_string(second) + " " + std::to_string(third) + " " + std::to_string(value8) + " " + std::to_string(nullable_generics::total(counts)) + " " + std::to_string(gotA));
    std::shared_ptr<Holder<core::NullableParam<int32_t>>> held = core::to_base<Holder<core::NullableParam<int32_t>>>(Held<int32_t>::make(1));
    std::shared_ptr<std::vector<std::shared_ptr<Holder<core::NullableParam<int32_t>>>>> holders = core::List::make<std::shared_ptr<Holder<core::NullableParam<int32_t>>>>(core::to_base<Holder<core::NullableParam<int32_t>>>(Held<int32_t>::make(4)), core::to_base<Holder<core::NullableParam<int32_t>>>(IntBox::make(5)), core::to_base<Holder<core::NullableParam<int32_t>>>(Empty<int32_t>::make()), core::to_base<Holder<core::NullableParam<int32_t>>>(Deep<int32_t>::make(6)));
    std::shared_ptr<Mid<core::NullableParam<int32_t>>> mid = core::to_base<Mid<core::NullableParam<int32_t>>>(Deep<int32_t>::make(7));
    std::shared_ptr<Holder<core::NullableParam<int32_t>>> deep = core::to_base<Holder<core::NullableParam<int32_t>>>(Deep<int32_t>::make(8));
    std::shared_ptr<Holder<core::NullableParam<int32_t>>> nine = core::to_base<Holder<core::NullableParam<int32_t>>>(Held<int32_t>::make(9));
    core::NullableParam<int32_t> subject15 = held->get();
    int32_t fromHeld = subject15 == nullptr ? 0 : subject15.value;
    core::NullableParam<int32_t> subject16 = mk()->get();
    int32_t fromMk = subject16 == nullptr ? 0 : subject16.value;
    core::NullableParam<int32_t> subject17 = mid->get();
    int32_t fromMid = subject17 == nullptr ? 0 : subject17.value;
    core::NullableParam<int32_t> subject18 = deep->get();
    int32_t fromDeep = subject18 == nullptr ? 0 : subject18.value;
    core::Console::log(console, std::to_string(fromHeld) + " " + std::to_string(nullable_generics::take(core::to_base<Holder<core::NullableParam<int32_t>>>(Held<int32_t>::make(2)))) + " " + std::to_string(fromMk) + " " + core::List::join(holders, TEMPER_STR(","), shown) + " " + std::to_string(fromMid) + " " + std::to_string(fromDeep) + " " + nine->name());
    std::shared_ptr<Holder<std::shared_ptr<Named>>> shelved = core::to_base<Holder<std::shared_ptr<Named>>>(Shelf<std::shared_ptr<Named>>::make(Named::make(TEMPER_STR("sh"))));
    std::shared_ptr<Holder<core::NullableParam<core::Str>>> upped = nullable_generics::up<core::Str>(Held<core::Str>::make(TEMPER_STR("w")));
    std::shared_ptr<Valued<core::NullableParam<int32_t>>> valued = core::to_base<Valued<core::NullableParam<int32_t>>>(IntCell::make(nullptr));
    std::shared_ptr<IntSink> sink = IntSink::make();
    std::shared_ptr<Sink<core::NullableParam<int32_t>>> asSink = core::to_base<Sink<core::NullableParam<int32_t>>>(sink);
    asSink->put(nullptr);
    bool wasNull = sink->last == nullptr;
    asSink->put(5);
    std::shared_ptr<Pile<int32_t>> stack = core::to_base<Pile<int32_t>>(Labeled<int32_t>::make(1, 2));
    std::shared_ptr<Named> subject20 = shelved->get();
    core::NullableParam<core::Str> subject19 = subject20 == nullptr ? nullptr : core::NullableParam<core::Str>(subject20->name);
    core::Str shelf = subject19 == nullptr ? TEMPER_STR("none") : subject19.value;
    core::NullableParam<core::Str> subject21 = upped->get();
    core::Str uppedOr = subject21 == nullptr ? TEMPER_STR("none") : subject21.value;
    core::NullableParam<int32_t> subject22 = valued->get_value();
    int32_t valuedOr = subject22 == nullptr ? -1 : subject22.value;
    core::NullableParam<int32_t> subject23 = sink->last;
    int32_t lastOr = subject23 == nullptr ? -1 : subject23.value;
    core::NullableParam<int32_t> subject24 = core::List::get<core::NullableParam<int32_t>>(stack->all(), 0);
    int32_t top = subject24 == nullptr ? -1 : subject24.value;
    core::NullableParam<int32_t> subject25 = core::List::get<core::NullableParam<int32_t>>(stack->all(), 1);
    int32_t below = subject25 == nullptr ? -1 : subject25.value;
    core::Console::log(console, shelf + " " + uppedOr + " " + std::to_string(valuedOr) + " " + core::Boolean::toString(wasNull) + " " + std::to_string(lastOr));
    core::Console::log(console, std::to_string(top) + " " + std::to_string(below) + " " + std::to_string(nullable_generics::present<int32_t>(stack)));
    std::function<core::NullableParam<int32_t>(int32_t)> keeps = maker<int32_t>(5, true);
    std::function<core::NullableParam<int32_t>(int32_t)> drops = maker<int32_t>(5, false);
    std::function<core::NullableParam<int32_t>(int32_t)> holdsF = Holds<int32_t>::make(halveOr)->f;
    std::shared_ptr<std::vector<IntMaybe>> maybes = core::List::make<IntMaybe>(halveOr, keeps);
    IntMaybe firstMaybe = core::List::get<IntMaybe>(maybes, 0);
    IntMaybe secondMaybe = core::List::get<IntMaybe>(maybes, 1);
    OnMaybe onMaybe = [](IntMaybe f) -> core::NullableParam<int32_t> { return f(4); };
    core::NullableParam<int32_t> subject26 = holdsF(6);
    int32_t fromHeld6 = subject26 == nullptr ? -1 : subject26.value;
    core::NullableParam<int32_t> subject27 = holdsF(7);
    int32_t fromHeld7 = subject27 == nullptr ? -1 : subject27.value;
    core::NullableParam<int32_t> subject28 = firstMaybe(3);
    int32_t fromFirst = subject28 == nullptr ? -1 : subject28.value;
    core::NullableParam<int32_t> subject29 = secondMaybe(0);
    int32_t fromSecond = subject29 == nullptr ? -1 : subject29.value;
    core::NullableParam<int32_t> subject30 = onMaybe(halveOr);
    int32_t fromOn = subject30 == nullptr ? -1 : subject30.value;
    int32_t applied = nullable_generics::applyOr(3, halveOr);
    int32_t value9 = nullable_generics::applyOr(1, keeps);
    core::Console::log(console, std::to_string(value9) + " " + std::to_string(nullable_generics::applyOr(1, drops)) + " " + std::to_string(fromHeld6) + " " + std::to_string(fromHeld7));
    int32_t value10 = nullable_generics::mapIntOr(6, halveOr);
    core::Console::log(console, std::to_string(fromFirst) + " " + std::to_string(fromSecond) + " " + std::to_string(fromOn) + " " + std::to_string(applied) + " " + std::to_string(value10) + " " + std::to_string(nullable_generics::mapIntOr(5, halveOr)));
    std::shared_ptr<std::vector<Mixed<core::Str>>> mixeds = core::List::make<Mixed<core::Str>>(sized, [](core::NullableParam<core::Str>) -> core::NullableParam<int32_t> { return nullptr; });
    Mixed<core::Str> firstMixed = core::List::get<Mixed<core::Str>>(mixeds, 0);
    int32_t value11 = nullable_generics::applyAll(4, maybes);
    int32_t value12 = nullable_generics::applyAll(3, maybes);
    int32_t value13 = nullable_generics::applyMixed<core::Str>(TEMPER_STR("a"), mixeds);
    core::Str string3 = std::to_string(value11) + " " + std::to_string(value12) + " " + std::to_string(value13) + " " + std::to_string(nullable_generics::applyMixed<core::Str>(nullptr, mixeds)) + " ";
    core::Str value14 = string3;
    core::NullableParam<int32_t> subject31 = firstMixed(TEMPER_STR("b"));
    core::Console::log(console, value14 + std::to_string(subject31 == nullptr ? -1 : subject31.value));
    core::NullableParam<IntMaybe> m2 = nullable_generics::firstOf<IntMaybe>(core::List::make<core::NullableParam<IntMaybe>>(halveOr, nullptr));
    core::NullableParam<IntMaybe> m2none = nullable_generics::firstOf<IntMaybe>(core::List::make<core::NullableParam<IntMaybe>>(nullptr, halveOr));
    int32_t value15 = nullable_generics::callOr(m2, 8);
    int32_t value16 = nullable_generics::callOr(m2, 5);
    core::Console::log(console, std::to_string(value15) + " " + std::to_string(value16) + " " + std::to_string(nullable_generics::callOr(m2none, 8)));
    MaybeMaker m3 = nullable_generics::same<MaybeMaker>(makeMaybe);
    std::shared_ptr<Pod<MaybeMaker>> cell = Pod<MaybeMaker>::make(makeMaybe, nullptr);
    MaybeMaker fromCell = cell->item;
    core::NullableParam<MaybeMaker> spare = cell->spare;
    int32_t value17 = nullable_generics::callOr(m3(1), 6);
    int32_t value18 = nullable_generics::callOr(m3(1), 5);
    int32_t value19 = nullable_generics::callOr(m3(0), 6);
    int32_t value20 = nullable_generics::makeOr(fromCell, 1, 4);
    core::Console::log(console, std::to_string(value17) + " " + std::to_string(value18) + " " + std::to_string(value19) + " " + std::to_string(value20) + " " + std::to_string(nullable_generics::makeOr(spare, 1, 4)));
    core::NullableParam<MaybeMaker> m4 = nullable_generics::firstOf<MaybeMaker>(core::List::make<core::NullableParam<MaybeMaker>>(makeMaybe, nullptr));
    core::NullableParam<MaybeMaker> m4none = nullable_generics::firstOf<MaybeMaker>(core::List::make<core::NullableParam<MaybeMaker>>(nullptr));
    int32_t value21 = nullable_generics::makeOr(m4, 1, 2);
    int32_t value22 = nullable_generics::makeOr(m4, 1, 3);
    int32_t value23 = nullable_generics::makeOr(m4, 0, 2);
    core::Console::log(console, std::to_string(value21) + " " + std::to_string(value22) + " " + std::to_string(value23) + " " + std::to_string(nullable_generics::makeOr(m4none, 1, 2)));
    OnMaybeOr p3 = nullable_generics::same<OnMaybeOr>(onMaybeOr);
    core::NullableParam<OnMaybeOr> p4 = nullable_generics::firstOf<OnMaybeOr>(core::List::make<core::NullableParam<OnMaybeOr>>(onMaybeOr));
    core::NullableParam<int32_t> subject32 = p3(halveOr);
    int32_t value24 = subject32 == nullptr ? -1 : subject32.value;
    core::NullableParam<int32_t> subject33 = p3(nullptr);
    int32_t value25 = subject33 == nullptr ? -1 : subject33.value;
    int32_t value26 = nullable_generics::onOr(p4, halveOr);
    int32_t value27 = nullable_generics::onOr(p4, nullptr);
    core::Console::log(console, std::to_string(value24) + " " + std::to_string(value25) + " " + std::to_string(value26) + " " + std::to_string(value27) + " " + std::to_string(nullable_generics::onOr(nullable_generics::firstOf<OnMaybeOr>(core::List::make<core::NullableParam<OnMaybeOr>>(nullptr)), halveOr)));
    int32_t w2 = nullable_generics::callWith<IntMaybe>(callSix, halveOr);
    int32_t w2none = nullable_generics::callWith<IntMaybe>(callSix, nullptr);
    int32_t w4 = nullable_generics::callWith<MaybeMaker>(makeFour, makeMaybe);
    int32_t w4none = nullable_generics::callWith<MaybeMaker>(makeFour, nullptr);
    core::Console::log(console, std::to_string(w2) + " " + std::to_string(w2none) + " " + std::to_string(w4) + " " + std::to_string(w4none));
    std::shared_ptr<std::vector<MaybeMaker>> makers = core::List::make<MaybeMaker>(makeMaybe);
    std::shared_ptr<std::vector<core::NullableParam<OnMaybeOr>>> ors = core::List::make<core::NullableParam<OnMaybeOr>>(onMaybeOr, nullptr);
    MaybeMaker maker0 = core::List::get<MaybeMaker>(makers, 0);
    int32_t value28 = nullable_generics::callOr(maker0(2), 8);
    int32_t value29 = nullable_generics::makeOr(core::List::get<MaybeMaker>(makers, 0), 0, 8);
    int32_t value30 = nullable_generics::onOr(core::List::get<core::NullableParam<OnMaybeOr>>(ors, 0), halveOr);
    core::Console::log(console, std::to_string(value28) + " " + std::to_string(value29) + " " + std::to_string(value30) + " " + std::to_string(nullable_generics::onOr(core::List::get<core::NullableParam<OnMaybeOr>>(ors, 1), halveOr)));
    std::shared_ptr<std::vector<core::NullableParam<Make<core::NullableParam<int32_t>>>>> halves = core::List::make<core::NullableParam<Make<core::NullableParam<int32_t>>>>(halveOr, nullptr);
    std::shared_ptr<std::vector<core::NullableParam<Make<core::NullableParam<int32_t>>>>> nullFirst = core::List::make<core::NullableParam<Make<core::NullableParam<int32_t>>>>(nullptr, halveOr);
    core::NullableParam<Make<core::NullableParam<int32_t>>> g2 = nullable_generics::firstOf<Make<core::NullableParam<int32_t>>>(halves);
    core::NullableParam<Make<core::NullableParam<int32_t>>> g2none = nullable_generics::firstOf<Make<core::NullableParam<int32_t>>>(nullFirst);
    int32_t value31 = nullable_generics::mapOr(g2, 8);
    int32_t value32 = nullable_generics::mapOr(g2, 5);
    core::Console::log(console, std::to_string(value31) + " " + std::to_string(value32) + " " + std::to_string(nullable_generics::mapOr(g2none, 8)));
    std::shared_ptr<std::vector<core::NullableParam<Make<core::NullableParam<Make<core::NullableParam<int32_t>>>>>>> makers2 = core::List::make<core::NullableParam<Make<core::NullableParam<Make<core::NullableParam<int32_t>>>>>>(makeMapper, nullptr);
    Make<core::NullableParam<Make<core::NullableParam<int32_t>>>> g3 = nullable_generics::same<Make<core::NullableParam<Make<core::NullableParam<int32_t>>>>>(makeMapper);
    core::NullableParam<Make<core::NullableParam<Make<core::NullableParam<int32_t>>>>> g4 = nullable_generics::firstOf<Make<core::NullableParam<Make<core::NullableParam<int32_t>>>>>(makers2);
    core::NullableParam<Make<core::NullableParam<Make<core::NullableParam<int32_t>>>>> g4none = nullable_generics::firstOf<Make<core::NullableParam<Make<core::NullableParam<int32_t>>>>>(core::List::make<core::NullableParam<Make<core::NullableParam<Make<core::NullableParam<int32_t>>>>>>(nullptr));
    int32_t value33 = nullable_generics::mapOr(g3(1), 6);
    int32_t value34 = nullable_generics::mapOr(g3(0), 6);
    int32_t value35 = nullable_generics::makeMapOr(g4, 1, 2);
    int32_t value36 = nullable_generics::makeMapOr(g4, 0, 2);
    core::Console::log(console, std::to_string(value33) + " " + std::to_string(value34) + " " + std::to_string(value35) + " " + std::to_string(value36) + " " + std::to_string(nullable_generics::makeMapOr(g4none, 1, 2)));
    std::shared_ptr<std::vector<core::NullableParam<OnOr<core::NullableParam<Make<core::NullableParam<int32_t>>>>>>> onMappers = core::List::make<core::NullableParam<OnOr<core::NullableParam<Make<core::NullableParam<int32_t>>>>>>(onMapper);
    core::NullableParam<OnOr<core::NullableParam<Make<core::NullableParam<int32_t>>>>> q5 = nullable_generics::firstOf<OnOr<core::NullableParam<Make<core::NullableParam<int32_t>>>>>(onMappers);
    int32_t w2m = nullable_generics::callWith<Make<core::NullableParam<int32_t>>>(mapSix, halveOr);
    int32_t w2mNone = nullable_generics::callWith<Make<core::NullableParam<int32_t>>>(mapSix, nullptr);
    int32_t value37 = nullable_generics::onMapOr(q5, halveOr);
    core::Console::log(console, std::to_string(value37) + " " + std::to_string(nullable_generics::onMapOr(q5, nullptr)) + " " + std::to_string(w2m) + " " + std::to_string(w2mNone));
    std::shared_ptr<std::vector<core::NullableParam<IntMaybe>>> bag = core::ListBuilder::make<core::NullableParam<IntMaybe>>();
    core::ListBuilder::add<core::NullableParam<IntMaybe>>(bag, nullptr);
    core::ListBuilder::add<core::NullableParam<IntMaybe>>(bag, halveOr);
    core::ListBuilder::set<core::NullableParam<IntMaybe>>(bag, 0, makeMaybe(1));
    core::ListBuilder::add<core::NullableParam<IntMaybe>>(bag, makeMaybe(0));
    core::NullableParam<MaybeMaker> someMaker = makeMaybe;
    std::shared_ptr<core::Mapped::Ordered<core::Str, core::NullableParam<MaybeMaker>>> byName = core::Map::make<core::Str, core::NullableParam<MaybeMaker>>(core::List::make<std::shared_ptr<core::Pair<core::Str, core::NullableParam<MaybeMaker>>>>(core::PairFactory::make<core::Str, core::NullableParam<MaybeMaker>>(TEMPER_STR("m"), someMaker), core::PairFactory::make<core::Str, core::NullableParam<MaybeMaker>>(TEMPER_STR("n"), nullptr)));
    std::shared_ptr<core::Mapped::Ordered<core::Str, core::NullableParam<OnMaybeOr>>> onBuilder = core::Map::make<core::Str, core::NullableParam<OnMaybeOr>>();
    core::MapBuilder::set<core::Str, core::NullableParam<OnMaybeOr>>(onBuilder, TEMPER_STR("o"), onMaybeOr);
    core::MapBuilder::set<core::Str, core::NullableParam<OnMaybeOr>>(onBuilder, TEMPER_STR("p"), nullptr);
    std::shared_ptr<Perch<MaybeMaker>> perch = Perch<MaybeMaker>::make(makeMaybe);
    perch->held = nullptr;
    int32_t wasEmpty = nullable_generics::makeOr(perch->held, 1, 4);
    perch->held = makeMaybe;
    std::shared_ptr<std::vector<core::NullableParam<IntMaybe>>> bagged = core::List::toList<core::NullableParam<IntMaybe>>(bag);
    int32_t value38 = nullable_generics::callOr(core::List::get<core::NullableParam<IntMaybe>>(bag, 0), 6);
    int32_t value39 = nullable_generics::callOr(core::List::get<core::NullableParam<IntMaybe>>(bag, 1), 7);
    int32_t value40 = nullable_generics::callOr(core::List::get<core::NullableParam<IntMaybe>>(bagged, 2), 6);
    core::Console::log(console, std::to_string(value38) + " " + std::to_string(value39) + " " + std::to_string(value40) + " " + std::to_string(core::List::length<core::NullableParam<IntMaybe>>(bag)));
    int32_t value41 = nullable_generics::makeOr(core::Mapped::getOr<core::Str, core::NullableParam<MaybeMaker>>(byName, TEMPER_STR("m"), nullptr), 1, 2);
    int32_t value42 = nullable_generics::makeOr(core::Mapped::getOr<core::Str, core::NullableParam<MaybeMaker>>(byName, TEMPER_STR("m"), nullptr), 0, 2);
    core::Console::log(console, std::to_string(value41) + " " + std::to_string(value42) + " " + std::to_string(nullable_generics::makeOr(core::Mapped::getOr<core::Str, core::NullableParam<MaybeMaker>>(byName, TEMPER_STR("n"), nullptr), 1, 2)));
    int32_t value43 = nullable_generics::onOr(core::Mapped::getOr<core::Str, core::NullableParam<OnMaybeOr>>(onBuilder, TEMPER_STR("o"), nullptr), halveOr);
    int32_t value44 = nullable_generics::onOr(core::Mapped::getOr<core::Str, core::NullableParam<OnMaybeOr>>(onBuilder, TEMPER_STR("o"), nullptr), nullptr);
    int32_t value45 = nullable_generics::onOr(core::Mapped::getOr<core::Str, core::NullableParam<OnMaybeOr>>(onBuilder, TEMPER_STR("p"), nullptr), halveOr);
    core::Console::log(console, std::to_string(value43) + " " + std::to_string(value44) + " " + std::to_string(value45) + " " + std::to_string(wasEmpty) + " " + std::to_string(nullable_generics::makeOr(perch->held, 1, 8)));
    std::shared_ptr<std::vector<core::NullableParam<Make<core::NullableParam<int32_t>>>>> mbag = core::ListBuilder::make<core::NullableParam<Make<core::NullableParam<int32_t>>>>();
    core::ListBuilder::add<core::NullableParam<Make<core::NullableParam<int32_t>>>>(mbag, nullptr);
    core::ListBuilder::add<core::NullableParam<Make<core::NullableParam<int32_t>>>>(mbag, halveOr);
    core::ListBuilder::set<core::NullableParam<Make<core::NullableParam<int32_t>>>>(mbag, 0, makeMapper(1));
    std::shared_ptr<core::Mapped::Ordered<core::Str, core::NullableParam<Make<core::NullableParam<int32_t>>>>> byKey = core::Map::make<core::Str, core::NullableParam<Make<core::NullableParam<int32_t>>>>(core::List::make<std::shared_ptr<core::Pair<core::Str, core::NullableParam<Make<core::NullableParam<int32_t>>>>>>(core::PairFactory::make<core::Str, core::NullableParam<Make<core::NullableParam<int32_t>>>>(TEMPER_STR("h"), makeMapper(1)), core::PairFactory::make<core::Str, core::NullableParam<Make<core::NullableParam<int32_t>>>>(TEMPER_STR("n"), nullptr)));
    int32_t value46 = nullable_generics::mapOr(core::List::get<core::NullableParam<Make<core::NullableParam<int32_t>>>>(mbag, 0), 6);
    int32_t value47 = nullable_generics::mapOr(core::List::get<core::NullableParam<Make<core::NullableParam<int32_t>>>>(mbag, 1), 7);
    int32_t value48 = core::List::length<core::NullableParam<Make<core::NullableParam<int32_t>>>>(mbag);
    int32_t value49 = nullable_generics::mapOr(core::Mapped::getOr<core::Str, core::NullableParam<Make<core::NullableParam<int32_t>>>>(byKey, TEMPER_STR("h"), nullptr), 4);
    core::Console::log(console, std::to_string(value46) + " " + std::to_string(value47) + " " + std::to_string(value48) + " " + std::to_string(value49) + " " + std::to_string(nullable_generics::mapOr(core::Mapped::getOr<core::Str, core::NullableParam<Make<core::NullableParam<int32_t>>>>(byKey, TEMPER_STR("n"), nullptr), 4)));
    core::NullableParam<core::Str> noString = nullptr;
    std::shared_ptr<Cell<core::Str>> stored = Cell<core::Str>::make(nullptr);
    core::NullableParam<core::Str> wasHeld = stored->held;
    stored->held = TEMPER_STR("c");
    core::NullableParam<core::Str> part = nullable_generics::eitherOr<core::Str>(noString, TEMPER_STR("b"));
    core::NullableParam<core::Str> part2 = nullable_generics::eitherOr<core::Str>(TEMPER_STR("a"), TEMPER_STR("b"));
    core::NullableParam<core::Str> part3 = nullable_generics::eitherOr<core::Str>(noString, noString);
    core::NullableParam<core::Str> part4 = wasHeld;
    core::NullableParam<core::Str> part5 = nullable_generics::heldNow(stored);
    core::Console::log(console, (part == nullptr ? TEMPER_STR("null") : part.value) + " " + (part2 == nullptr ? TEMPER_STR("null") : part2.value) + " " + (part3 == nullptr ? TEMPER_STR("null") : part3.value) + " " + (part4 == nullptr ? TEMPER_STR("null") : part4.value) + " " + (part5 == nullptr ? TEMPER_STR("null") : part5.value));
    std::shared_ptr<std::vector<int32_t>> some = core::List::make<int32_t>(3, 1, 2);
    bool boolean = nullable_generics::firstIsNull(some);
    bool value50 = nullable_generics::anyNull(some);
    int32_t value51 = nullable_generics::countNulls(some);
    core::Console::log(console, core::Boolean::toString(boolean) + " " + core::Boolean::toString(value50) + " " + std::to_string(value51) + " " + core::Boolean::toString(nullable_generics::madeNull([]() -> int32_t { return 1; })));
  });
}

}  // namespace nullable_generics
