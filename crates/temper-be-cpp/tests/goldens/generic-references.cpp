// init.hpp
#pragma once

#include <temper-core/nullable_param.hpp>
#include <temper-core/pair.hpp>
#include <temper-core/str.hpp>
#include <temper-core/base_types.hpp>
#include <temper-core/list.hpp>
#include <temper-core/expected.hpp>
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
struct Pack;
template <class T>
struct Cell;

template <class T>
using Same = std::function<T(T x)>;
using IntOp = std::function<int32_t(int32_t x)>;
using IntLift = std::function<int32_t(std::function<temper::core::Expected<int32_t, temper::core::Never>(int32_t)> f)>;

template <class T>
struct Box : public std::enable_shared_from_this<Box<T>> {
  T value;
  static std::shared_ptr<Box<T>> make(T value);
  template <class U>
  std::shared_ptr<temper::core::Pair<T, U>> pairWith(U other) const;
  template <class R>
  std::shared_ptr<Box<R>> mapped(std::function<temper::core::Expected<R, temper::core::Never>(T)> const & f) const;
  std::function<temper::core::Expected<T, temper::core::Never>(T)> selfMapper() const;
  template <class U>
  std::function<temper::core::Expected<std::shared_ptr<temper::core::Pair<T, U>>, temper::core::Never>(U)> pairer() const;
  T get_value();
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
  std::function<temper::core::Expected<T, temper::core::Never>(T)> f;
  static std::shared_ptr<Twin<T>> make(std::function<temper::core::Expected<T, temper::core::Never>(T)> const & f);
  std::function<temper::core::Expected<T, temper::core::Never>(T)> get_f() const;
};

template <class T>
struct Pack : public std::enable_shared_from_this<Pack<T>> {
  std::shared_ptr<std::vector<std::function<temper::core::Expected<T, temper::core::Never>(T)>>> fs;
  temper::core::NullableParam<std::function<temper::core::Expected<T, temper::core::Never>(T)>> last;
  static std::shared_ptr<Pack<T>> make(std::shared_ptr<std::vector<std::function<temper::core::Expected<T, temper::core::Never>(T)>>> const & fs, temper::core::NullableParam<std::function<temper::core::Expected<T, temper::core::Never>(T)>> last);
  std::shared_ptr<std::vector<std::function<temper::core::Expected<T, temper::core::Never>(T)>>> get_fs() const;
  temper::core::NullableParam<std::function<temper::core::Expected<T, temper::core::Never>(T)>> get_last();
};

template <class T>
struct Cell : public std::enable_shared_from_this<Cell<T>> {
  T value;
  static std::shared_ptr<Cell<T>> make(T value);
  T get_value();
};

template <class T>
T identity(T x) {
  global_init_init();
  return x;
}

template <class T>
bool isPresent(temper::core::Nullable<T> x) {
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
std::shared_ptr<Box<R>> Box<T>::mapped(std::function<temper::core::Expected<R, temper::core::Never>(T)> const & f) const {
  std::shared_ptr<Box<T> const> self = this->shared_from_this();
  return Box<R>::make(*f(self->value));
}

template <class T>
std::function<temper::core::Expected<T, temper::core::Never>(T)> Box<T>::selfMapper() const {
  return [](T item) -> temper::core::Expected<T, temper::core::Never> { return generic_references::identity<T>(item); };
}

template <class T>
template <class U>
std::function<temper::core::Expected<std::shared_ptr<temper::core::Pair<T, U>>, temper::core::Never>(U)> Box<T>::pairer() const {
  std::shared_ptr<Box<T> const> self = this->shared_from_this();
  return [=](U item) -> temper::core::Expected<std::shared_ptr<temper::core::Pair<T, U>>, temper::core::Never> { return self->template pairWith<U>(item); };
}

template <class T>
T Box<T>::get_value() {
  return this->value;
}

template <class T>
std::shared_ptr<Twin<T>> Twin<T>::make(std::function<temper::core::Expected<T, temper::core::Never>(T)> const & f) {
  std::shared_ptr<Twin<T>> self = std::make_shared<Twin<T>>();
  self->f = f;
  return self;
}

template <class T>
std::function<temper::core::Expected<T, temper::core::Never>(T)> Twin<T>::get_f() const {
  return this->f;
}

template <class T>
std::shared_ptr<Pack<T>> Pack<T>::make(std::shared_ptr<std::vector<std::function<temper::core::Expected<T, temper::core::Never>(T)>>> const & fs, temper::core::NullableParam<std::function<temper::core::Expected<T, temper::core::Never>(T)>> last) {
  std::shared_ptr<Pack<T>> self = std::make_shared<Pack<T>>();
  self->fs = fs;
  self->last = last;
  return self;
}

template <class T>
std::shared_ptr<std::vector<std::function<temper::core::Expected<T, temper::core::Never>(T)>>> Pack<T>::get_fs() const {
  return this->fs;
}

template <class T>
temper::core::NullableParam<std::function<temper::core::Expected<T, temper::core::Never>(T)>> Pack<T>::get_last() {
  return this->last;
}

template <class T>
std::shared_ptr<Cell<T>> Cell<T>::make(T value) {
  std::shared_ptr<Cell<T>> self = std::make_shared<Cell<T>>();
  self->value = value;
  return self;
}

template <class T>
T Cell<T>::get_value() {
  return this->value;
}

}  // namespace generic_references

// init.cpp
#include <generic-references/init.hpp>

#include <temper-core/module_init.hpp>
#include <temper-core/boolean.hpp>
#include <temper-core/int.hpp>
#include <temper-core/float64.hpp>
#include <temper-core/console.hpp>
#include <temper-core/mapped.hpp>
#include <temper-core/map.hpp>
#include <string>

namespace generic_references {

namespace core = temper::core;

namespace temper_globals {

static core::GlobalSlot<std::shared_ptr<core::Console::Type>> console;
static core::GlobalSlot<std::function<core::Expected<int32_t, core::Never>(int32_t)>> ofInt;

}  // namespace temper_globals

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
static T twice(std::function<core::Expected<T, core::Never>(T)> const & f, T x) {
  return *f(*f(x));
}

template <class T>
static std::function<core::Expected<T, core::Never>(T)> sameOf() {
  return [](T item) -> core::Expected<T, core::Never> { return generic_references::identity<T>(item); };
}

template <class T>
static std::shared_ptr<std::vector<T>> keepAll(std::shared_ptr<std::vector<T>> const & xs) {
  std::function<core::Expected<T, core::Never>(T)> f = [](T item) -> core::Expected<T, core::Never> { return generic_references::identity<T>(item); };
  return *core::List::tryMap(xs, f);
}

static int32_t orLess(core::NullableParam<std::function<core::Expected<int32_t, core::Never>(int32_t)>> f, int32_t x) {
  if (f != nullptr) {
    return *f.value(x);
  } else {
    return -1;
  }
}

static int32_t incr(int32_t n) {
  return core::Int::add(n, 1);
}

static int32_t lifted(std::function<core::Expected<int32_t, core::Never>(int32_t)> const & f, int32_t x) {
  return *f(x);
}

template <class T>
static core::NullableParam<std::function<core::Expected<T, core::Never>(T)>> maybeOf(bool keep) {
  if (keep) {
    return [](T item) -> core::Expected<T, core::Never> { return generic_references::identity<T>(item); };
  } else {
    return nullptr;
  }
}

template <class T>
static std::shared_ptr<std::vector<std::function<core::Expected<T, core::Never>(T)>>> allOf() {
  return core::List::make<std::function<core::Expected<T, core::Never>(T)>>([](T item) -> core::Expected<T, core::Never> { return generic_references::identity<T>(item); }, [](T item2) -> core::Expected<T, core::Never> { return generic_references::identity<T>(item2); });
}

static void nestedRoles() {
  std::function<core::Expected<int32_t, core::Never>(int32_t)> plus = incr;
  std::shared_ptr<std::vector<std::function<core::Expected<int32_t, core::Never>(int32_t)>>> ops = core::List::make<std::function<core::Expected<int32_t, core::Never>(int32_t)>>(plus, temper_globals::ofInt.value, incr);
  std::function<core::Expected<int32_t, core::Never>(int32_t)> first = core::List::get<std::function<core::Expected<int32_t, core::Never>(int32_t)>>(ops, 0);
  std::shared_ptr<core::Mapped::Ordered<core::Str, std::function<core::Expected<int32_t, core::Never>(int32_t)>>> byName = core::Map::make<core::Str, std::function<core::Expected<int32_t, core::Never>(int32_t)>>(core::List::make<std::shared_ptr<core::Pair<core::Str, std::function<core::Expected<int32_t, core::Never>(int32_t)>>>>(core::PairFactory::make<core::Str, std::function<core::Expected<int32_t, core::Never>(int32_t)>>(TEMPER_STR("plus"), plus), core::PairFactory::make<core::Str, std::function<core::Expected<int32_t, core::Never>(int32_t)>>(TEMPER_STR("same"), temper_globals::ofInt.value)));
  std::function<core::Expected<int32_t, core::Never>(int32_t)> fallback = core::Mapped::getOr<core::Str, std::function<core::Expected<int32_t, core::Never>(int32_t)>>(byName, TEMPER_STR("none"), plus);
  std::shared_ptr<std::vector<std::function<core::Expected<int32_t, core::Never>(int32_t)>>> fromList = allOf<int32_t>();
  core::NullableParam<std::function<core::Expected<int32_t, core::Never>(int32_t)>> maybeInt = maybeOf<int32_t>(true);
  core::NullableParam<std::function<core::Expected<int32_t, core::Never>(int32_t)>> noneInt = maybeOf<int32_t>(false);
  core::NullableParam<std::function<core::Expected<int32_t, core::Never>(int32_t)>> mine = plus;
  std::shared_ptr<Pack<int32_t>> pack = Pack<int32_t>::make(core::List::make<std::function<core::Expected<int32_t, core::Never>(int32_t)>>(plus), nullptr);
  pack->last = plus;
  std::shared_ptr<Box<std::function<core::Expected<int32_t, core::Never>(int32_t)>>> held = Box<std::function<core::Expected<int32_t, core::Never>(int32_t)>>::make(plus);
  std::shared_ptr<Cell<std::function<core::Expected<int32_t, core::Never>(int32_t)>>> cell = Cell<std::function<core::Expected<int32_t, core::Never>(int32_t)>>::make(temper_globals::ofInt.value);
  cell->value = plus;
  std::function<core::Expected<int32_t, core::Never>(std::function<core::Expected<int32_t, core::Never>(int32_t)>)> lift = [](std::function<core::Expected<int32_t, core::Never>(int32_t)> f) -> core::Expected<int32_t, core::Never> { return *f(30); };
  IntLift liftNamed = [](std::function<core::Expected<int32_t, core::Never>(int32_t)> f2) -> int32_t { return *f2(31); };
  std::function<core::Expected<std::function<core::Expected<int32_t, core::Never>(int32_t)>, core::Never>()> give = [=]() -> core::Expected<std::function<core::Expected<int32_t, core::Never>(int32_t)>, core::Never> { return plus; };
  std::shared_ptr<std::vector<int32_t>> ones = core::List::map(ops, [](std::function<core::Expected<int32_t, core::Never>(int32_t)> f3) -> int32_t { return *f3(1); });
  int32_t total = 0;
  {
    int32_t length = core::List::length<std::function<core::Expected<int32_t, core::Never>(int32_t)>>(ops);
    int32_t i = 0;
    while (i < length) {
      std::function<core::Expected<int32_t, core::Never>(int32_t)> f4 = core::List::get<std::function<core::Expected<int32_t, core::Never>(int32_t)>>(ops, i);
      i = core::Int::add(i, 1);
      total = core::Int::add(total, *f4(2));
    }
  }
  int32_t int32 = *core::List::get<std::function<core::Expected<int32_t, core::Never>(int32_t)>>(ops, 1)(20);
  int32_t value2 = *first(21);
  int32_t value3 = generic_references::lifted(core::List::get<std::function<core::Expected<int32_t, core::Never>(int32_t)>>(ops, 2), 22);
  int32_t value4 = *core::Mapped::getOr<core::Str, std::function<core::Expected<int32_t, core::Never>(int32_t)>>(byName, TEMPER_STR("plus"), temper_globals::ofInt.value)(23);
  int32_t value5 = *fallback(24);
  core::Console::log(temper_globals::console.value, "nested " + std::to_string(int32) + " " + std::to_string(value2) + " " + std::to_string(value3) + " " + std::to_string(value4) + " " + std::to_string(value5) + " " + std::to_string(*core::List::get<std::function<core::Expected<int32_t, core::Never>(int32_t)>>(fromList, 0)(25)));
  int32_t value6 = generic_references::orLess(maybeInt, 26);
  int32_t value7 = generic_references::orLess(noneInt, 27);
  int32_t value8 = generic_references::orLess(mine, 28);
  int32_t value9 = *core::List::get<std::function<core::Expected<int32_t, core::Never>(int32_t)>>(pack->fs, 0)(29);
  int32_t value10 = generic_references::orLess(pack->last, 30);
  int32_t value11 = *held->value(33);
  core::Console::log(temper_globals::console.value, "nested " + std::to_string(value6) + " " + std::to_string(value7) + " " + std::to_string(value8) + " " + std::to_string(value9) + " " + std::to_string(value10) + " " + std::to_string(value11) + " " + std::to_string(generic_references::lifted(held->value, 34)));
  int32_t value12 = *lift(plus);
  int32_t value13 = liftNamed(plus);
  int32_t value14 = *(*give())(32);
  core::Str listedJoin = core::List::join(ones, TEMPER_STR(","), [](int32_t n) -> core::Str { return std::to_string(n); });
  int32_t value15 = *cell->value(35);
  core::Console::log(temper_globals::console.value, "nested " + std::to_string(value12) + " " + std::to_string(value13) + " " + std::to_string(value14) + " " + listedJoin + " " + std::to_string(total) + " " + std::to_string(value15) + " " + std::to_string(*core::List::get<std::function<core::Expected<int32_t, core::Never>(int32_t)>>(generic_references::single<std::function<core::Expected<int32_t, core::Never>(int32_t)>>(plus), 0)(40)));
}

void global_init_init() {
  core::init_once([] {
    temper_globals::console.construct();
    temper_globals::ofInt.construct();
    temper_globals::console.value = core::Console::get_console();
    std::function<core::Expected<core::Str, core::Never>(core::Str)> m = [](core::Str item) -> core::Expected<core::Str, core::Never> { return generic_references::identity<core::Str>(item); };
    IntOp op = [](int32_t x) -> int32_t { return identity<int32_t>(x); };
    std::function<core::Expected<bool, core::Never>(int32_t)> present = [](int32_t item) -> core::Expected<bool, core::Never> { return generic_references::isPresent<int32_t>(item); };
    std::function<core::Expected<std::shared_ptr<core::Pair<core::Str, int32_t>>, core::Never>(core::Str, int32_t)> pairs2 = [](core::Str key, int32_t value) -> core::Expected<std::shared_ptr<core::Pair<core::Str, int32_t>>, core::Never> { return generic_references::pairOf<core::Str, int32_t>(key, value); };
    std::function<core::Expected<std::shared_ptr<std::vector<int32_t>>, core::Never>(int32_t)> one = [](int32_t item) -> core::Expected<std::shared_ptr<std::vector<int32_t>>, core::Never> { return single<int32_t>(item); };
    std::function<core::Expected<std::shared_ptr<std::vector<core::Str>>, core::Never>()> none = []() -> core::Expected<std::shared_ptr<std::vector<core::Str>>, core::Never> { return nothing<core::Str>(); };
    std::function<core::Expected<int32_t, core::Never>(int32_t)> explicit_ = [](int32_t item) -> core::Expected<int32_t, core::Never> { return identity<int32_t>(item); };
    core::NullableParam<std::function<core::Expected<int32_t, core::Never>(int32_t)>> maybe = [](int32_t item) -> core::Expected<int32_t, core::Never> { return identity<int32_t>(item); };
    core::Str string = *m(TEMPER_STR("a"));
    int32_t int32 = op(1);
    bool boolean = *present(2);
    core::Str value2 = (*pairs2(TEMPER_STR("k"), 3))->key;
    int32_t get = core::List::get<int32_t>(*one(4), 0);
    int32_t value3 = core::List::length<core::Str>(*none());
    int32_t value4 = *explicit_(5);
    core::Console::log(temper_globals::console.value, "lets " + string + " " + std::to_string(int32) + " " + core::Boolean::toString(boolean) + " " + value2 + " " + std::to_string(get) + " " + std::to_string(value3) + " " + std::to_string(value4) + " " + std::to_string(generic_references::orLess(maybe, 6)));
    std::shared_ptr<Holder> holder = Holder::make([](int32_t x) -> int32_t { return identity<int32_t>(x); }, [](core::Str x) -> core::Str { return generic_references::identity<core::Str>(x); });
    std::shared_ptr<std::vector<IntOp>> ops = core::List::make<IntOp>([](int32_t x) -> int32_t { return identity<int32_t>(x); }, op);
    int32_t value5 = generic_references::apply([](int32_t x) -> int32_t { return identity<int32_t>(x); }, 7);
    int32_t value6 = holder->op(8);
    core::Str value7 = holder->same(TEMPER_STR("h"));
    int32_t value8 = core::List::get<IntOp>(ops, 0)(9);
    int32_t value9 = *sameOf<int32_t>()(10);
    core::Console::log(temper_globals::console.value, "places " + std::to_string(value5) + " " + std::to_string(value6) + " " + value7 + " " + std::to_string(value8) + " " + std::to_string(value9) + " " + std::to_string(generic_references::twice<int32_t>([](int32_t item) -> core::Expected<int32_t, core::Never> { return identity<int32_t>(item); }, 11)));
    temper_globals::ofInt.value = sameOf<int32_t>();
    std::function<core::Expected<int32_t, core::Never>(int32_t)> boxed = Box<int32_t>::make(4)->selfMapper();
    std::shared_ptr<Twin<int32_t>> twin = Twin<int32_t>::make(temper_globals::ofInt.value);
    std::function<core::Expected<int32_t, core::Never>(int32_t)> fromField = twin->f;
    int32_t value10 = *temper_globals::ofInt.value(13);
    int32_t value11 = *boxed(14);
    int32_t value12 = *twin->f(15);
    int32_t value13 = *fromField(16);
    int32_t value14 = generic_references::twice<int32_t>(sameOf<int32_t>(), 17);
    core::Console::log(temper_globals::console.value, "instantiated " + std::to_string(value10) + " " + std::to_string(value11) + " " + std::to_string(value12) + " " + std::to_string(value13) + " " + std::to_string(value14) + " " + core::Float64::toString(*Box<double>::make(2.5)->selfMapper()(1.5)));
    std::shared_ptr<std::vector<int32_t>> ns = core::List::make<int32_t>(1, 2, 3);
    std::shared_ptr<std::vector<int32_t>> same = core::List::map(ns, [](int32_t item) -> int32_t { return identity<int32_t>(item); });
    std::shared_ptr<std::vector<core::Str>> kept = generic_references::keepAll<core::Str>(core::List::make<core::Str>(TEMPER_STR("x"), TEMPER_STR("y")));
    std::shared_ptr<std::vector<std::shared_ptr<Box<int32_t>>>> wrapped = core::List::map(ns, [](int32_t item) -> std::shared_ptr<Box<int32_t>> { return Boxes::wrap<int32_t>(item); });
    core::Str listedJoin = core::List::join(same, TEMPER_STR(","), [](int32_t n) -> core::Str { return std::to_string(n); });
    core::Str value15 = core::List::join(kept, TEMPER_STR(","), [](core::Str s2) -> core::Str { return s2; });
    core::Console::log(temper_globals::console.value, "generic calls " + listedJoin + " " + value15 + " " + std::to_string(core::List::get<std::shared_ptr<Box<int32_t>>>(wrapped, 2)->value));
    Same<core::Str> s = [](core::Str x) -> core::Str { return generic_references::identity<core::Str>(x); };
    std::function<core::Expected<core::Str, core::Never>(core::Str)> back = std::function<core::Expected<core::Str, core::Never>(core::Str)>([f = s](core::Str a0) -> core::Expected<core::Str, core::Never> { return f(a0); });
    Same<int32_t> direct = [](int32_t arg0) -> int32_t { return identity<int32_t>(arg0); };
    Same<bool> inferred = [](bool arg0) -> bool { return identity<bool>(arg0); };
    core::Str value16 = *back(TEMPER_STR("b"));
    int32_t value17 = direct(12);
    core::Console::log(temper_globals::console.value, "converted " + value16 + " " + std::to_string(value17) + " " + core::Boolean::toString(inferred(true)));
    std::function<core::Expected<std::shared_ptr<Box<int32_t>>, core::Never>(int32_t)> wrap = [](int32_t item) -> core::Expected<std::shared_ptr<Box<int32_t>>, core::Never> { return Boxes::wrap<int32_t>(item); };
    std::shared_ptr<Box<core::Str>> box = Box<core::Str>::make(TEMPER_STR("v"));
    std::shared_ptr<Box<core::Str>> receiver = box;
    std::function<core::Expected<std::shared_ptr<core::Pair<core::Str, int32_t>>, core::Never>(int32_t)> pairs = [=](int32_t item) -> core::Expected<std::shared_ptr<core::Pair<core::Str, int32_t>>, core::Never> { return receiver->pairWith<int32_t>(item); };
    std::function<core::Expected<std::shared_ptr<core::Pair<core::Str, bool>>, core::Never>(bool)> pairer = box->pairer<bool>();
    int32_t value18 = (*wrap(13))->value;
    core::Str value19 = (*pairs(15))->key;
    int32_t value20 = (*pairs(15))->value;
    core::Str value21 = box->mapped<core::Str>([](core::Str item) -> core::Expected<core::Str, core::Never> { return generic_references::identity<core::Str>(item); })->value;
    core::Str value22 = *box->selfMapper()(TEMPER_STR("w"));
    core::Console::log(temper_globals::console.value, "methods " + std::to_string(value18) + " " + std::to_string(Boxes::wrap<int32_t>(14)->value) + " " + value19 + std::to_string(value20) + " " + std::to_string(box->pairWith<int32_t>(16)->value) + " " + value21 + " " + value22 + " " + core::Boolean::toString((*pairer(true))->value));
    nestedRoles();
  });
}

}  // namespace generic_references
