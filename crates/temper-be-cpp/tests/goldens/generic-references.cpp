// init.hpp
#pragma once

#include <temper-core/nullable_param.hpp>
#include <temper-core/pair.hpp>
#include <temper-core/str.hpp>
#include <temper-core/list.hpp>
#include <cstdint>
#include <functional>
#include <memory>
#include <vector>

namespace generic_references {

// Runs the module's top level, once. Exported functions, constructors,
// static functions, and accessors run it first, so calling it is
// optional.
void global_init_init();

template <class T>
struct Box;
struct Boxes;
struct Holder;
template <class T>
struct Twin;

template <class T>
using Same = std::function<T(T)>;
using IntOp = std::function<int32_t(int32_t)>;

template <class T>
struct Box : public std::enable_shared_from_this<Box<T>> {
  T value;
  static std::shared_ptr<Box<T>> make(T value);
  template <class U>
  std::shared_ptr<temper::core::Pair<T, U>> pairWith(U other) const;
  template <class R>
  std::shared_ptr<Box<R>> mapped(std::function<R(T)> const & f) const;
  std::function<T(T)> selfMapper() const;
  template <class U>
  std::function<std::shared_ptr<temper::core::Pair<T, U>>(U)> pairer() const;
  T get_value() const;
};

struct Boxes : public std::enable_shared_from_this<Boxes> {
  static std::shared_ptr<Boxes> make();
  template <class U>
  static std::shared_ptr<Box<U>> wrap(U x);
};

struct Holder : public std::enable_shared_from_this<Holder> {
  IntOp op;
  Same<temper::core::Str> same;
  static std::shared_ptr<Holder> make(IntOp const & op, Same<temper::core::Str> const & same);
  IntOp get_op() const;
  Same<temper::core::Str> get_same() const;
};

template <class T>
struct Twin : public std::enable_shared_from_this<Twin<T>> {
  std::function<T(T)> f;
  static std::shared_ptr<Twin<T>> make(std::function<T(T)> const & f);
  std::function<T(T)> get_f() const;
};

template <class T>
T identity(T x) {
  global_init_init();
  return x;
}

template <class T>
bool isPresent(temper::core::NullableParam<T> x) {
  global_init_init();
  return x != nullptr;
}

template <class T>
std::shared_ptr<std::vector<T>> single(T x) {
  global_init_init();
  return temper::core::List::make<T>(x);
}

template <class T>
std::shared_ptr<std::vector<T>> nothing() {
  global_init_init();
  return temper::core::List::make<T>();
}

template <class T>
std::shared_ptr<Box<T>> Box<T>::make(T value) {
  std::shared_ptr<Box<T>> self = std::make_shared<Box<T>>();
  self->value = value;
  return self;
}

template <class T>
template <class U>
std::shared_ptr<temper::core::Pair<T, U>> Box<T>::pairWith(U other) const {
  return temper::core::PairFactory::make<T, U>(this->value, other);
}

template <class T>
template <class R>
std::shared_ptr<Box<R>> Box<T>::mapped(std::function<R(T)> const & f) const {
  std::shared_ptr<Box<T> const> self = this->shared_from_this();
  return Box<R>::make(f(self->value));
}

template <class T>
std::function<T(T)> Box<T>::selfMapper() const {
  return [](T item) -> T { return generic_references::identity<T>(item); };
}

template <class T>
template <class U>
std::function<std::shared_ptr<temper::core::Pair<T, U>>(U)> Box<T>::pairer() const {
  std::shared_ptr<Box<T> const> self = this->shared_from_this();
  return [=](U item) -> std::shared_ptr<temper::core::Pair<T, U>> { return self->template pairWith<U>(item); };
}

template <class T>
T Box<T>::get_value() const {
  return this->value;
}

template <class T>
std::shared_ptr<Twin<T>> Twin<T>::make(std::function<T(T)> const & f) {
  std::shared_ptr<Twin<T>> self = std::make_shared<Twin<T>>();
  self->f = f;
  return self;
}

template <class T>
std::function<T(T)> Twin<T>::get_f() const {
  return this->f;
}

}  // namespace generic_references

// init.cpp
#include <generic-references/init.hpp>

#include <temper-core/module_init.hpp>
#include <temper-core/boolean.hpp>
#include <temper-core/float64.hpp>
#include <temper-core/console.hpp>
#include <string>

namespace generic_references {

namespace core = temper::core;

template <class A, class B>
static std::shared_ptr<core::Pair<A, B>> pairOf(A a, B b) {
  return core::PairFactory::make<A, B>(a, b);
}

std::shared_ptr<Boxes> Boxes::make() {
  std::shared_ptr<Boxes> self = std::make_shared<Boxes>();
  return self;
}

template <class U>
std::shared_ptr<Box<U>> Boxes::wrap(U x) {
  return Box<U>::make(x);
}

std::shared_ptr<Holder> Holder::make(IntOp const & op, Same<core::Str> const & same) {
  std::shared_ptr<Holder> self = std::make_shared<Holder>();
  self->op = op;
  self->same = same;
  return self;
}

IntOp Holder::get_op() const {
  return this->op;
}

Same<core::Str> Holder::get_same() const {
  return this->same;
}

static int32_t apply(IntOp const & f, int32_t x) {
  return f(x);
}

template <class T>
static T twice(std::function<T(T)> const & f, T x) {
  return f(f(x));
}

template <class T>
static std::function<T(T)> sameOf() {
  return [](T item) -> T { return generic_references::identity<T>(item); };
}

template <class T>
static std::shared_ptr<std::vector<T>> keepAll(std::shared_ptr<std::vector<T>> const & xs) {
  std::function<T(T)> f = [](T item) -> T { return generic_references::identity<T>(item); };
  return core::List::map(xs, f);
}

static int32_t orLess(core::NullableParam<std::function<int32_t(int32_t)>> f, int32_t x) {
  if (f != nullptr) {
    return f.value(x);
  } else {
    return -1;
  }
}

void global_init_init() {
  core::init_once([] {
    std::shared_ptr<core::Console::Type> console = core::Console::get_console();
    std::function<core::Str(core::Str)> m = [](core::Str item) -> core::Str { return generic_references::identity<core::Str>(item); };
    IntOp op = [](int32_t x) -> int32_t { return identity<int32_t>(x); };
    std::function<bool(int32_t)> present = [](int32_t item) -> bool { return generic_references::isPresent<int32_t>(item); };
    std::function<std::shared_ptr<core::Pair<core::Str, int32_t>>(core::Str, int32_t)> pairs2 = [](core::Str key, int32_t value) -> std::shared_ptr<core::Pair<core::Str, int32_t>> { return generic_references::pairOf<core::Str, int32_t>(key, value); };
    std::function<std::shared_ptr<std::vector<int32_t>>(int32_t)> one = [](int32_t item) -> std::shared_ptr<std::vector<int32_t>> { return single<int32_t>(item); };
    std::function<std::shared_ptr<std::vector<core::Str>>()> none = []() -> std::shared_ptr<std::vector<core::Str>> { return nothing<core::Str>(); };
    std::function<int32_t(int32_t)> explicit_ = [](int32_t item) -> int32_t { return identity<int32_t>(item); };
    core::NullableParam<std::function<int32_t(int32_t)>> maybe = [](int32_t item) -> int32_t { return identity<int32_t>(item); };
    core::Str string = m(TEMPER_STR("a"));
    int32_t int32 = op(1);
    bool boolean = present(2);
    core::Str value2 = pairs2(TEMPER_STR("k"), 3)->key;
    int32_t get = core::List::get<int32_t>(one(4), 0);
    int32_t length = core::List::length<core::Str>(none());
    int32_t value3 = explicit_(5);
    core::Console::log(console, "lets " + string + " " + std::to_string(int32) + " " + core::Boolean::toString(boolean) + " " + value2 + " " + std::to_string(get) + " " + std::to_string(length) + " " + std::to_string(value3) + " " + std::to_string(generic_references::orLess(maybe, 6)));
    std::shared_ptr<Holder> holder = Holder::make([](int32_t x) -> int32_t { return identity<int32_t>(x); }, [](core::Str x) -> core::Str { return generic_references::identity<core::Str>(x); });
    std::shared_ptr<std::vector<IntOp>> ops = core::List::make<IntOp>([](int32_t x) -> int32_t { return identity<int32_t>(x); }, op);
    int32_t value4 = generic_references::apply([](int32_t x) -> int32_t { return identity<int32_t>(x); }, 7);
    int32_t value5 = holder->op(8);
    core::Str value6 = holder->same(TEMPER_STR("h"));
    int32_t value7 = core::List::get<IntOp>(ops, 0)(9);
    int32_t value8 = sameOf<int32_t>()(10);
    core::Console::log(console, "places " + std::to_string(value4) + " " + std::to_string(value5) + " " + value6 + " " + std::to_string(value7) + " " + std::to_string(value8) + " " + std::to_string(generic_references::twice<int32_t>([](int32_t item) -> int32_t { return identity<int32_t>(item); }, 11)));
    std::function<int32_t(int32_t)> ofInt = sameOf<int32_t>();
    std::function<int32_t(int32_t)> boxed = Box<int32_t>::make(4)->selfMapper();
    std::shared_ptr<Twin<int32_t>> twin = Twin<int32_t>::make(ofInt);
    std::function<int32_t(int32_t)> fromField = twin->f;
    int32_t value9 = ofInt(13);
    int32_t value10 = boxed(14);
    int32_t value11 = twin->f(15);
    int32_t value12 = fromField(16);
    int32_t value13 = generic_references::twice<int32_t>(sameOf<int32_t>(), 17);
    core::Console::log(console, "instantiated " + std::to_string(value9) + " " + std::to_string(value10) + " " + std::to_string(value11) + " " + std::to_string(value12) + " " + std::to_string(value13) + " " + core::Float64::toString(Box<double>::make(2.5)->selfMapper()(1.5)));
    std::shared_ptr<std::vector<int32_t>> ns = core::List::make<int32_t>(1, 2, 3);
    std::shared_ptr<std::vector<int32_t>> same = core::List::map(ns, [](int32_t item) -> int32_t { return identity<int32_t>(item); });
    std::shared_ptr<std::vector<core::Str>> kept = generic_references::keepAll<core::Str>(core::List::make<core::Str>(TEMPER_STR("x"), TEMPER_STR("y")));
    std::shared_ptr<std::vector<std::shared_ptr<Box<int32_t>>>> wrapped = core::List::map(ns, [](int32_t item) -> std::shared_ptr<Box<int32_t>> { return Boxes::wrap<int32_t>(item); });
    core::Str join = core::List::join(same, TEMPER_STR(","), [](int32_t n) -> core::Str { return std::to_string(n); });
    core::Str value14 = core::List::join(kept, TEMPER_STR(","), [](core::Str s2) -> core::Str { return s2; });
    core::Console::log(console, "generic calls " + join + " " + value14 + " " + std::to_string(core::List::get<std::shared_ptr<Box<int32_t>>>(wrapped, 2)->value));
    Same<core::Str> s = [](core::Str x) -> core::Str { return generic_references::identity<core::Str>(x); };
    std::function<core::Str(core::Str)> back = s;
    Same<int32_t> direct = [](int32_t arg0) -> int32_t { return identity<int32_t>(arg0); };
    Same<bool> inferred = [](bool arg0) -> bool { return identity<bool>(arg0); };
    core::Str value15 = back(TEMPER_STR("b"));
    int32_t value16 = direct(12);
    core::Console::log(console, "converted " + value15 + " " + std::to_string(value16) + " " + core::Boolean::toString(inferred(true)));
    std::function<std::shared_ptr<Box<int32_t>>(int32_t)> wrap = [](int32_t item) -> std::shared_ptr<Box<int32_t>> { return Boxes::wrap<int32_t>(item); };
    std::shared_ptr<Box<core::Str>> box = Box<core::Str>::make(TEMPER_STR("v"));
    std::shared_ptr<Box<core::Str>> receiver = box;
    std::function<std::shared_ptr<core::Pair<core::Str, int32_t>>(int32_t)> pairs = [=](int32_t item) -> std::shared_ptr<core::Pair<core::Str, int32_t>> { return receiver->pairWith<int32_t>(item); };
    std::function<std::shared_ptr<core::Pair<core::Str, bool>>(bool)> pairer = box->pairer<bool>();
    int32_t value17 = wrap(13)->value;
    core::Str value18 = pairs(15)->key;
    int32_t value19 = pairs(15)->value;
    core::Str value20 = box->mapped<core::Str>([](core::Str item) -> core::Str { return generic_references::identity<core::Str>(item); })->value;
    core::Str value21 = box->selfMapper()(TEMPER_STR("w"));
    core::Console::log(console, "methods " + std::to_string(value17) + " " + std::to_string(Boxes::wrap<int32_t>(14)->value) + " " + value18 + std::to_string(value19) + " " + std::to_string(box->pairWith<int32_t>(16)->value) + " " + value20 + " " + value21 + " " + core::Boolean::toString(pairer(true)->value));
  });
}

}  // namespace generic_references
