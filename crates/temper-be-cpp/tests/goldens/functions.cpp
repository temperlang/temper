// init.hpp
#pragma once

#include <temper-core/any_value.hpp>
#include <temper-core/nullable_param.hpp>
#include <temper-core/str.hpp>
#include <cstdint>
#include <functional>
#include <memory>

namespace functions_program {

// Runs the module's top level, once. Exported functions, constructors,
// static functions, and accessors run it first, so calling it is
// optional.
void global_init_init();

struct Scaler;
struct Button;
struct Countdown;
struct Gate;
struct Tally;
struct Climber;
struct Named;
struct Dog;
struct TagBox;

using Counter = std::function<int32_t()>;
using IntOp = std::function<int32_t(int32_t x)>;
using Step = std::function<int32_t(int32_t n)>;
template <class A, class B>
using Mapping = std::function<B(A a)>;
using IntOrder = std::function<int32_t(int32_t a, int32_t b)>;
using MaybeInt = std::function<temper::core::NullableParam<int32_t>(int32_t n)>;
using Pred = std::function<bool(int32_t x)>;
using IntCheck = std::function<bool(int32_t n)>;
template <class A, class B>
using Flip = std::function<A(B b)>;
template <class T>
using Tagged = std::function<int32_t(int32_t x)>;
template <class T>
using Namer = std::function<temper::core::Str(T x)>;

struct Scaler : public std::enable_shared_from_this<Scaler> {
  static std::shared_ptr<Scaler> make();
  static int32_t triple(int32_t x);
};

struct Button : public std::enable_shared_from_this<Button> {
  temper::core::Str label;
  Counter onPress;
  static std::shared_ptr<Button> make(temper::core::Str const & label, Counter const & onPress);
  temper::core::Str press() const;
  temper::core::Str get_label() const;
  Counter get_onPress() const;
};

struct Countdown : public std::enable_shared_from_this<Countdown> {
  int32_t left;
  static std::shared_ptr<Countdown> make(int32_t left);
  Counter stepper();
  int32_t get_left();
};

struct Gate : public std::enable_shared_from_this<Gate> {
  temper::core::NullableParam<IntOp> check;
  static std::shared_ptr<Gate> make();
  bool allows(int32_t n) const;
  int32_t passed(int32_t n) const;
  temper::core::NullableParam<IntOp> get_check();
};

struct Tally : public std::enable_shared_from_this<Tally> {
  int32_t n;
  static std::shared_ptr<Tally> make(int32_t n);
  int32_t get() const;
  int32_t get_n() const;
};

struct Climber : public std::enable_shared_from_this<Climber> {
  int32_t limit;
  static std::shared_ptr<Climber> make(int32_t limit);
  int32_t scaled(int32_t x) const;
  temper::core::Str evens() const;
  int32_t odds(int32_t from) const;
  int32_t ping(int32_t k) const;
  int32_t get_limit() const;
};

struct Named : public virtual temper::core::AnyValueBase {
  virtual temper::core::Str get_name() const = 0;
};

struct Dog : public virtual Named {
  temper::core::Str name;
  static std::shared_ptr<Dog> make(temper::core::Str const & name);
  temper::core::Str get_name() const override;
};

struct TagBox : public std::enable_shared_from_this<TagBox> {
  static std::shared_ptr<TagBox> make();
  template <class T>
  int32_t run(Tagged<T> const & t) const;
};

int32_t halfOf(int32_t x);

}  // namespace functions_program

// init.cpp
#include <functions-program/init.hpp>

#include <temper-core/pair.hpp>
#include <temper-core/base_types.hpp>
#include <temper-core/list.hpp>
#include <temper-core/module_init.hpp>
#include <temper-core/compare.hpp>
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
#include <mutex>
#include <string>
#include <utility>
#include <vector>

namespace functions_program {

namespace core = temper::core;

namespace temper_globals {

static core::GlobalSlot<std::shared_ptr<core::Console::Type>> console;
static core::GlobalSlot<std::shared_ptr<std::vector<int32_t>>> ns;
static core::GlobalSlot<std::shared_ptr<core::Mapped::Ordered<core::Str, int32_t>>> named;
static core::GlobalSlot<core::Str> seen;
static core::GlobalSlot<int32_t> consumed;
static core::GlobalSlot<std::shared_ptr<Tally>> tallyNow;
static core::GlobalSlot<int32_t> tallies;
static core::GlobalSlot<std::function<bool(int32_t)>> selfCalled;
static core::GlobalSlot<std::function<bool(int32_t)>> oddAtTop;
static core::GlobalSlot<std::function<bool(int32_t)>> evenAtTop;
static core::GlobalSlot<int32_t> voided;

}  // namespace temper_globals

static std::mutex moduleMutex;

// Reads a variable that functions write, under the module's lock.
template <class T>
static T load(T const &variable) {
  std::lock_guard<std::mutex> lock(moduleMutex);
  return variable;
}

// Writes a variable that functions write, under the module's lock.
template <class T, class V>
static void store(T &variable, V &&value) {
  std::lock_guard<std::mutex> lock(moduleMutex);
  variable = std::forward<V>(value);
}

static Counter makeCounter(int32_t start) {
  std::shared_ptr<int32_t> count = std::make_shared<int32_t>(start);
  auto fn = [=]() -> int32_t {
    *count = core::Int::add((*count), 1);
    return (*count);
  };
  return fn;
}

static IntOp twice(IntOp const & f) {
  return [=](int32_t x) -> int32_t { return f(f(x)); };
}

static int32_t applyTo(IntOp const & f, int32_t x) {
  return f(x);
}

static int32_t addOne(int32_t x) {
  return core::Int::add(x, 1);
}

std::shared_ptr<Scaler> Scaler::make() {
  std::shared_ptr<Scaler> self = std::make_shared<Scaler>();
  return self;
}

int32_t Scaler::triple(int32_t x) {
  return core::Int::mul(x, 3);
}

std::shared_ptr<Button> Button::make(core::Str const & label, Counter const & onPress) {
  std::shared_ptr<Button> self = std::make_shared<Button>();
  self->label = label;
  self->onPress = onPress;
  return self;
}

core::Str Button::press() const {
  return this->label + " " + std::to_string(this->onPress());
}

core::Str Button::get_label() const {
  return this->label;
}

Counter Button::get_onPress() const {
  return this->onPress;
}

static void drive(int32_t steps, std::function<std::shared_ptr<core::SafeGenerator<std::shared_ptr<core::Empty>>>()> const & body) {
  std::shared_ptr<core::SafeGenerator<std::shared_ptr<core::Empty>>> g = body();
  {
    int32_t s = 0;
    while (s < steps) {
      core::next(g);
      s = core::Int::add(s, 1);
    }
  }
}

static int32_t sumFrom(std::shared_ptr<std::vector<int32_t>> const & xs, int32_t least) {
  int32_t sum = 0;
  {
    int32_t length = core::List::length<int32_t>(xs);
    int32_t i = 0;
    while (i < length) {
      int32_t x = core::List::get<int32_t>(xs, i);
      i = core::Int::add(i, 1);
      if (x < least) {
        continue;
      }
      sum = core::Int::add(sum, x);
    }
  }
  return sum;
}

static int32_t doubles(core::Str const & s) {
  int32_t n = 0;
  int32_t end = core::String::end(s);
  {
    int32_t i = core::String::begin();
    int32_t prev = i;
    while (core::Compare::cmp(i, end) < 0) {
      if (core::Compare::cmp(prev, i) < 0 && core::String::get(s, prev) == core::String::get(s, i)) {
        n = core::Int::add(n, 1);
      }
      prev = i;
      i = core::String::next(s, i);
    }
  }
  return n;
}

static int32_t climb(int32_t x) {
  int32_t d;
  if (x == 0) {
    struct DownGroup {
      int32_t x;
      int32_t down(int32_t n) const {
        if (n <= x) {
          return 0;
        } else {
          return core::Int::add(down(core::Int::sub(n, 1)), 1);
        }
      }
    };
    DownGroup const down_group = DownGroup{x};
    std::function<int32_t(int32_t)> down = [=](int32_t a0) -> int32_t { return down_group.down(a0); };
    d = down(3);
  } else {
    return -1;
  }
  d = core::Int::add(d, 1);
  {
    if (d == 4) {
      int32_t top = core::Int::add(d, 1);
      struct UpGroup {
        int32_t top;
        int32_t up(int32_t n) const {
          if (n >= top) {
            return n;
          } else {
            return up(core::Int::add(n, 1));
          }
        }
      };
      UpGroup const up_group = UpGroup{top};
      std::function<int32_t(int32_t)> up = [=](int32_t a0) -> int32_t { return up_group.up(a0); };
      return up(d);
    } else {
      return d;
    }
  }
}

static IntOp parity(int32_t limit) {
  std::shared_ptr<int32_t> calls = std::make_shared<int32_t>(0);
  struct IsEvenGroup {
    std::shared_ptr<int32_t> calls;
    bool isEven(int32_t n) const {
      *calls = core::Int::add((*calls), 1);
      if (n == 0) {
        return true;
      } else {
        return isOdd(core::Int::sub(n, 1));
      }
    }
    bool isOdd(int32_t n2) const {
      if (n2 != 0) {
        return isEven(core::Int::sub(n2, 1));
      } else {
        return false;
      }
    }
  };
  IsEvenGroup const isEven_group = IsEvenGroup{calls};
  std::function<bool(int32_t)> isEven = [=](int32_t a0) -> bool { return isEven_group.isEven(a0); };
  return [=](int32_t n3) -> int32_t { if (n3 <= limit && isEven(n3)) { return (*calls); } else { return core::Int::neg((*calls)); } };
}

static Counter escaping(int32_t seed) {
  std::shared_ptr<int32_t> v = std::make_shared<int32_t>(seed);
  struct PingGroup {
    std::shared_ptr<int32_t> v;
    Counter ping(int32_t n) const {
      if (n <= 0) {
        auto fn2 = [=, v = v, ping_group = *this]() -> int32_t {
          *v = core::Int::add((*v), 1);
          return ping_group.pong((*v));
        };
        return fn2;
      } else {
        return ping(core::Int::sub(n, 1));
      }
    }
    int32_t pong(int32_t k) const {
      *v = core::Int::add((*v), 1);
      return core::Int::mul(k, 2);
    }
  };
  PingGroup const ping_group = PingGroup{v};
  std::function<Counter(int32_t)> ping = [=](int32_t a0) -> Counter { return ping_group.ping(a0); };
  return ping(3);
}

std::shared_ptr<Countdown> Countdown::make(int32_t left) {
  std::shared_ptr<Countdown> self = std::make_shared<Countdown>();
  self->left = left;
  return self;
}

Counter Countdown::stepper() {
  std::shared_ptr<Countdown> self = shared_from_this();
  struct DownGroup {
    std::shared_ptr<Countdown> self;
    int32_t down(int32_t n) const {
      if (n <= 0) {
        return self->left;
      } else {
        self->left = core::Int::sub(self->left, 1);
        return down(core::Int::sub(n, 1));
      }
    }
  };
  DownGroup const down_group = DownGroup{self};
  std::function<int32_t(int32_t)> down = [=](int32_t a0) -> int32_t { return down_group.down(a0); };
  return [=]() -> int32_t { return down(2); };
}

int32_t Countdown::get_left() {
  return this->left;
}

std::shared_ptr<Gate> Gate::make() {
  std::shared_ptr<Gate> self = std::make_shared<Gate>();
  self->check = nullptr;
  return self;
}

bool Gate::allows(int32_t n) const {
  core::NullableParam<IntOp> c = this->check;
  if (c == nullptr) {
    return true;
  } else {
    return c.value(n) > 0;
  }
}

int32_t Gate::passed(int32_t n) const {
  core::NullableParam<IntOp> c = this->check;
  if (c != nullptr) {
    return c.value(n);
  } else {
    return n;
  }
}

core::NullableParam<IntOp> Gate::get_check() {
  return this->check;
}

static bool stringIsPalindrome(core::Str const & s) {
  int32_t i = core::String::begin();
  int32_t j = core::String::end(s);
  while (core::Compare::cmp(i, j) < 0) {
    j = core::String::prev(s, j);
    if (core::String::get(s, i) != core::String::get(s, j)) {
      return false;
    }
    i = core::String::next(s, i);
  }
  return true;
}

static int32_t intOrZero(core::NullableParam<int32_t> n) {
  {
    if (n == nullptr) {
      return 0;
    } else {
      return n.value;
    }
  }
}

template <class T>
static T listFirstOr(std::shared_ptr<std::vector<T>> const & ls, T d) {
  if (core::List::isEmpty<T>(ls)) {
    return d;
  } else {
    return core::List::get<T>(ls, 0);
  }
}

static core::Str stringPadded(core::Str const & s, int32_t n, core::NullableParam<core::Str> fill) {
  core::Str fill2 = fill == nullptr ? TEMPER_STR(".") : fill.value;
  core::Str out = s;
  {
    int32_t i = 0;
    while (i < n) {
      out = out + fill2;
      i = core::Int::add(i, 1);
    }
  }
  return out;
}

static core::Str stringPadded(core::Str const & s, int32_t n) {
  return stringPadded(s, n, nullptr);
}

static core::Str gatePassed(std::shared_ptr<Gate> const & g, core::Str const & s) {
  return s + " " + core::Boolean::toString(g->allows(1));
}

template <class T, class O>
static O listFirstThrough(std::shared_ptr<std::vector<T>> const & ls, std::function<O(T)> const & f) {
  return f(core::List::get<T>(ls, 0));
}

static std::shared_ptr<std::vector<int32_t>> kept(std::shared_ptr<std::vector<int32_t>> const & xs, std::function<bool(int32_t)> const & keep) {
  return core::List::filter(xs, keep);
}

static std::shared_ptr<std::vector<int32_t>> ordered(std::shared_ptr<std::vector<int32_t>> const & xs, std::function<int32_t(int32_t, int32_t)> const & order) {
  return core::List::sorted(xs, order);
}

static int32_t summed(std::shared_ptr<std::vector<int32_t>> const & xs, std::function<int32_t(int32_t, int32_t)> const & add) {
  return core::List::reduceFrom(xs, 0, add);
}

static std::shared_ptr<std::vector<core::Str>> shown(std::shared_ptr<core::Mapped::Ordered<core::Str, int32_t>> const & m, std::function<core::Str(core::Str, int32_t)> const & show) {
  return core::Mapped::toListWith(m, show);
}

static void visited(std::shared_ptr<core::Mapped::Ordered<core::Str, int32_t>> const & m, std::function<void(core::Str, int32_t)> const & see) {
  core::Mapped::forEach(m, see);
}

static int32_t backwards(int32_t a, int32_t b) {
  return core::Int::sub(b, a);
}

static int32_t orZero(core::NullableParam<int32_t> n) {
  {
    if (n == nullptr) {
      return 0;
    } else {
      return n.value;
    }
  }
}

static int32_t orLess(MaybeInt const & m, int32_t n) {
  {
    core::NullableParam<int32_t> subject = m(n);
    if (subject == nullptr) {
      return -1;
    } else {
      return subject.value;
    }
  }
}

static std::shared_ptr<std::vector<double>> scaleAll(std::shared_ptr<std::vector<double>> const & xs, std::function<double(double)> const & f) {
  return core::List::map(xs, f);
}

static std::shared_ptr<std::vector<int32_t>> sizeAll(std::shared_ptr<std::vector<core::Str>> const & xs, std::function<int32_t(core::Str)> const & f) {
  return core::List::map(xs, f);
}

static std::shared_ptr<std::vector<core::Str>> nameAll(std::shared_ptr<std::vector<int32_t>> const & xs, std::function<core::Str(int32_t)> const & f) {
  return core::List::map(xs, f);
}

static std::shared_ptr<std::vector<double>> halveAll(std::shared_ptr<std::vector<int32_t>> const & xs, std::function<double(int32_t)> const & f) {
  return core::List::map(xs, f);
}

template <class T>
static T mapTwice(std::function<T(T)> const & f, T x) {
  return f(f(x));
}

static std::function<double(double)> scaler(double k) {
  return [=](double x) -> double { return x * k; };
}

static int32_t bumpWith(int32_t n, core::NullableParam<std::function<int32_t(int32_t)>> f) {
  std::function<int32_t(int32_t)> f2 = f == nullptr ? addOne : f.value;
  return f2(n);
}

static int32_t bumpWith(int32_t n) {
  return bumpWith(n, nullptr);
}

static std::function<bool(double)> orNever(core::NullableParam<std::function<bool(double)>> maybe) {
  {
    if (maybe == nullptr) {
      return [](double) -> bool { return false; };
    } else {
      return maybe.value;
    }
  }
}

static void primitiveRoles() {
  std::function<int32_t(int32_t)> incr = addOne;
  std::function<double(double)> doubleIt = scaler(2.0);
  std::function<int64_t(int64_t)> wide = [](int64_t n) -> int64_t { return core::Int64::mul(n, int64_t{3}); };
  std::function<bool(double)> tiny = [](double x) -> bool { return core::Float64::lt(x, 1.0); };
  std::function<int32_t()> three = []() -> int32_t { return 3; };
  std::function<double()> half = []() -> double { return 0.5; };
  std::function<bool()> yes = []() -> bool { return true; };
  std::shared_ptr<int32_t> tally = std::make_shared<int32_t>(0);
  std::function<void(int32_t)> count = [=](int32_t n2) -> void { *tally = core::Int::add((*tally), n2); };
  std::function<double(double, double)> times = [](double a, double x2) -> double { return a * x2; };
  std::function<int32_t(core::Str, int32_t)> keyed = [](core::Str, int32_t v) -> int32_t { return core::Int::mul(v, 10); };
  std::shared_ptr<core::Str> notes = std::make_shared<core::Str>(core::Str());
  std::function<void(core::Str, int32_t)> note = [=](core::Str k2, int32_t v2) -> void { *notes = (*notes) + k2 + std::to_string(v2); };
  std::shared_ptr<std::vector<double>> floats = core::List::make<double>(0.5, 1.5, 2.0);
  {
    int32_t length = core::List::length<int32_t>(temper_globals::ns.value);
    int32_t i = 0;
    while (i < length) {
      int32_t item = core::List::get<int32_t>(temper_globals::ns.value, i);
      i = core::Int::add(i, 1);
      count(item);
    }
  }
  core::Mapped::forEach(temper_globals::named.value, note);
  std::shared_ptr<std::vector<double>> scaled = functions_program::scaleAll(floats, doubleIt);
  std::shared_ptr<std::vector<int32_t>> sizes = functions_program::sizeAll(core::List::make<core::Str>(TEMPER_STR("ab"), TEMPER_STR("c")), [](core::Str s) -> int32_t { if (s == TEMPER_STR("c")) { return 1; } else { return 2; } });
  std::shared_ptr<std::vector<core::Str>> names = functions_program::nameAll(core::List::make<int32_t>(1, 2), [](int32_t n3) -> core::Str { return "n" + std::to_string(n3); });
  std::shared_ptr<std::vector<double>> halves = functions_program::halveAll(core::List::make<int32_t>(1, 3), [](int32_t n4) -> double { return core::Int::toFloat64(n4) * 0.5; });
  core::Str string = core::Float64::toString(core::List::get<double>(scaled, 2));
  int32_t int32 = core::List::get<int32_t>(sizes, 0);
  core::Str value = core::List::get<core::Str>(names, 1);
  core::Str value2 = core::Float64::toString(core::List::get<double>(halves, 1));
  int32_t value3 = functions_program::mapTwice<int32_t>(incr, 3);
  core::Str value4 = core::Float64::toString(functions_program::mapTwice<double>(doubleIt, 1.5));
  int32_t value5 = functions_program::applyTo(incr, 1);
  core::Console::log(temper_globals::console.value, "primitive " + string + " " + std::to_string(int32) + " " + value + " " + value2 + " " + std::to_string(value3) + " " + value4 + " " + std::to_string(value5) + " " + std::to_string(wide(int64_t{2})));
  int32_t value6 = core::List::length<double>(core::List::filter(floats, tiny));
  int32_t value7 = three();
  core::Str value8 = core::Float64::toString(half());
  bool boolean = yes();
  int32_t value9 = (*tally);
  core::Str value10 = core::Float64::toString(core::List::reduceFrom(floats, 1.0, times));
  int32_t value11 = core::List::get<int32_t>(core::Mapped::toListWith(temper_globals::named.value, keyed), 1);
  core::Console::log(temper_globals::console.value, "primitive " + std::to_string(value6) + " " + std::to_string(value7) + " " + value8 + " " + core::Boolean::toString(boolean) + " " + std::to_string(value9) + " " + value10 + " " + std::to_string(value11) + " " + (*notes));
  std::shared_ptr<std::vector<std::function<double(double)>>> scalers = core::List::make<std::function<double(double)>>(doubleIt, scaler(3.0));
  core::NullableParam<std::function<bool(double)>> maybeTiny = tiny;
  std::function<bool(double)> tinyAgain = functions_program::orNever(maybeTiny);
  std::shared_ptr<std::vector<double>> kept = core::List::filter(floats, maybeTiny == nullptr ? [](double) -> bool { return true; } : maybeTiny.value);
  core::Str value12 = core::Float64::toString(core::List::get<std::function<double(double)>>(scalers, 1)(2.0));
  core::Str value13 = core::Float64::toString(core::List::get<double>(functions_program::scaleAll(floats, core::List::get<std::function<double(double)>>(scalers, 0)), 1));
  int32_t value14 = functions_program::bumpWith(1);
  int32_t value15 = functions_program::bumpWith(2, incr);
  bool value16 = tinyAgain(0.5);
  int32_t value17 = core::List::length<double>(core::List::filter(floats, tinyAgain));
  bool value18 = functions_program::orNever(nullptr)(0.5);
  core::Console::log(temper_globals::console.value, "held " + value12 + " " + value13 + " " + std::to_string(value14) + " " + std::to_string(value15) + " " + core::Boolean::toString(value16) + " " + std::to_string(value17) + " " + core::Boolean::toString(value18) + " " + std::to_string(core::List::length<double>(kept)));
  std::shared_ptr<std::vector<std::function<bool(double)>>> checks = core::List::make<std::function<bool(double)>>(maybeTiny == nullptr ? [](double) -> bool { return true; } : maybeTiny.value, tiny);
  std::shared_ptr<std::vector<std::function<int32_t(int32_t)>>> bumps = core::List::make<std::function<int32_t(int32_t)>>([](int32_t x5) -> int32_t { return core::Int::add(x5, 1); });
  bool value19 = core::List::get<std::function<bool(double)>>(checks, 0)(0.5);
  int32_t value20 = core::List::length<double>(core::List::filter(floats, core::List::get<std::function<bool(double)>>(checks, 1)));
  core::Console::log(temper_globals::console.value, "listed " + core::Boolean::toString(value19) + " " + std::to_string(value20) + " " + std::to_string(core::List::get<std::function<int32_t(int32_t)>>(bumps, 0)(2)));
}

template <class T>
static T applied(std::function<T(T)> const & f, T x) {
  return f(x);
}

static bool tinyOrNot(core::NullableParam<std::function<bool(double)>> p) {
  if (p != nullptr) {
    return p.value(0.5);
  } else {
    return false;
  }
}

std::shared_ptr<Tally> Tally::make(int32_t n) {
  std::shared_ptr<Tally> self = std::make_shared<Tally>();
  self->n = n;
  return self;
}

int32_t Tally::get() const {
  return this->n;
}

int32_t Tally::get_n() const {
  return this->n;
}

static void retally() {
  store(temper_globals::tallyNow.value, Tally::make(2));
}

static std::shared_ptr<Tally> nextTally() {
  {
    std::lock_guard<std::mutex> lock(moduleMutex);
    temper_globals::tallies.value = core::Int::add(temper_globals::tallies.value, 1);
  }
  return Tally::make(core::Int::mul(load(temper_globals::tallies.value), 10));
}

static core::Str boundLocal() {
  std::shared_ptr<Tally> t = Tally::make(3);
  std::shared_ptr<Tally> receiver = t;
  Counter g = [=]() -> int32_t { return receiver->get(); };
  t = Tally::make(4);
  return std::to_string(g()) + " " + std::to_string(t->get());
}

static int32_t factorialOf(int32_t n) {
  if (n <= 1) {
    return 1;
  } else {
    return core::Int::mul(n, factorialOf(core::Int::sub(n, 1)));
  }
}

int32_t halfOf(int32_t x) {
  global_init_init();
  return x / 2;
}

static int32_t untypedLocal() {
  std::function<int32_t(int32_t)> thrice = [](int32_t x) -> int32_t { return core::Int::mul(x, 3); };
  struct CountDownGroup {
    int32_t countDown(int32_t n) const {
      if (n <= 0) {
        return 0;
      } else {
        return core::Int::add(countDown(core::Int::sub(n, 1)), 2);
      }
    }
  };
  CountDownGroup const countDown_group = CountDownGroup{};
  std::function<int32_t(int32_t)> countDown = [=](int32_t a0) -> int32_t { return countDown_group.countDown(a0); };
  int32_t int32 = thrice(2);
  int32_t value = core::Int::add(int32, functions_program::applyTo(thrice, 3));
  return core::Int::add(value, countDown(2));
}

static int32_t solvedLocal() {
  std::shared_ptr<std::vector<int32_t>> doubled = core::List::map(core::List::make<int32_t>(1, 2, 3), [](int32_t n) -> int32_t { return core::Int::mul(n, 2); });
  return core::List::get<int32_t>(doubled, 2);
}

static core::Str selfReferring() {
  int32_t step = 2;
  struct EvenlyGroup {
    int32_t step;
    bool evenly(int32_t n) const {
      return n == 0 || (n > 0 && evenly(core::Int::sub(n, step)));
    }
  };
  EvenlyGroup const evenly_group = EvenlyGroup{step};
  std::function<bool(int32_t)> evenly = [=](int32_t a0) -> bool { return evenly_group.evenly(a0); };
  struct SizesGroup {
    core::Str sizes(int32_t n2) const {
      if (n2 <= 0) {
        return TEMPER_STR(".");
      } else {
        return std::to_string(n2) + sizes(core::Int::sub(n2, 1));
      }
    }
  };
  SizesGroup const sizes_group = SizesGroup{};
  std::function<core::Str(int32_t)> sizes = [=](int32_t a0) -> core::Str { return sizes_group.sizes(a0); };
  struct PassedGroup {
    int32_t passed(int32_t x) const {
      if (x <= 1) {
        return x;
      } else {
        return functions_program::applyTo([passed_group = *this](int32_t a0) -> int32_t { return passed_group.passed(a0); }, core::Int::sub(x, 2));
      }
    }
  };
  PassedGroup const passed_group = PassedGroup{};
  std::function<int32_t(int32_t)> passed = [=](int32_t a0) -> int32_t { return passed_group.passed(a0); };
  bool boolean = evenly(6);
  bool value = evenly(3);
  core::Str string = sizes(3);
  return core::Boolean::toString(boolean) + " " + core::Boolean::toString(value) + " " + string + " " + std::to_string(passed(7));
}

static IntCheck checkOf(core::NullableParam<std::function<bool(int32_t)>> maybe) {
  return maybe == nullptr ? [](int32_t n) -> bool { return n > 5; } : maybe.value;
}

template <class T>
static T same(T x) {
  return x;
}

static bool pickedHere(bool c) {
  IntCheck held = c ? [](int32_t n) -> bool { return n < 0; } : [](int32_t n2) -> bool { return n2 > 0; };
  return held(-1);
}

std::shared_ptr<Climber> Climber::make(int32_t limit) {
  std::shared_ptr<Climber> self = std::make_shared<Climber>();
  self->limit = limit;
  return self;
}

int32_t Climber::scaled(int32_t x) const {
  return core::Int::mul(x, this->limit);
}

core::Str Climber::evens() const {
  std::shared_ptr<Climber const> self = shared_from_this();
  struct DescendGroup {
    std::shared_ptr<Climber const> self;
    int32_t descend(int32_t n) const {
      if (n <= self->limit) {
        return 0;
      } else {
        return core::Int::add(descend(core::Int::sub(n, 2)), 1);
      }
    }
  };
  DescendGroup const descend_group = DescendGroup{self};
  std::function<int32_t(int32_t)> descend = [=](int32_t a0) -> int32_t { return descend_group.descend(a0); };
  int32_t int32 = descend(10);
  return std::to_string(int32) + " " + core::List::join(core::List::map(core::List::make<int32_t>(5, 7), descend), TEMPER_STR(","), [](int32_t n2) -> core::Str { return std::to_string(n2); });
}

int32_t Climber::odds(int32_t from) const {
  std::shared_ptr<Climber const> self = shared_from_this();
  struct AscendGroup {
    std::shared_ptr<Climber const> self;
    int32_t ascend(int32_t n) const {
      if (n >= self->limit) {
        return n;
      } else {
        return ascend(core::Int::add(n, 2));
      }
    }
  };
  AscendGroup const ascend_group = AscendGroup{self};
  std::function<int32_t(int32_t)> ascend = [=](int32_t a0) -> int32_t { return ascend_group.ascend(a0); };
  return ascend(from);
}

int32_t Climber::ping(int32_t k) const {
  std::shared_ptr<Climber const> self = shared_from_this();
  struct PingedGroup {
    std::shared_ptr<Climber const> self;
    int32_t pinged(int32_t j) const {
      if (j <= 0) {
        return self->limit;
      } else {
        return ponged(core::Int::sub(j, 1));
      }
    }
    int32_t ponged(int32_t j2) const {
      int32_t int32 = pinged(core::Int::sub(j2, 1));
      return core::Int::add(int32, core::List::get<int32_t>(core::List::map(core::List::make<int32_t>(1), [=, self = self](int32_t x) -> int32_t { return self->scaled(x); }), 0));
    }
  };
  PingedGroup const pinged_group = PingedGroup{self};
  std::function<int32_t(int32_t)> pinged = [=](int32_t a0) -> int32_t { return pinged_group.pinged(a0); };
  return pinged(k);
}

int32_t Climber::get_limit() const {
  return this->limit;
}

static int32_t bumpedBy(int32_t n) {
  std::lock_guard<std::mutex> lock(moduleMutex);
  temper_globals::voided.value = core::Int::add(temper_globals::voided.value, n);
  return n;
}

std::shared_ptr<Dog> Dog::make(core::Str const & name) {
  std::shared_ptr<Dog> self = std::make_shared<Dog>();
  self->name = name;
  return self;
}

core::Str Dog::get_name() const {
  return this->name;
}

static int32_t flipped(Flip<int32_t, core::Str> const & f) {
  return f(TEMPER_STR("abc"));
}

template <class T>
static int32_t tagged(Tagged<T> const & t) {
  return t(1);
}

template <class T>
static core::Str nameWith(Namer<T> const & n, T x) {
  return n(x) + "/" + x->get_name();
}

std::shared_ptr<TagBox> TagBox::make() {
  std::shared_ptr<TagBox> self = std::make_shared<TagBox>();
  return self;
}

template <class T>
int32_t TagBox::run(Tagged<T> const & t) const {
  return t(2);
}

static void specialized() {
  std::shared_ptr<std::vector<int64_t>> longs = core::List::make<int64_t>(int64_t{1}, int64_t{2}, int64_t{3});
  std::shared_ptr<std::vector<double>> halves = core::List::make<double>(0.5, 1.5);
  std::shared_ptr<std::vector<int32_t>> counts = core::List::make<int32_t>(3, 1, 2);
  std::shared_ptr<core::Mapped::Ordered<core::Str, double>> byFloat = core::Map::make<core::Str, double>(core::List::make<std::shared_ptr<core::Pair<core::Str, double>>>(core::PairFactory::make<core::Str, double>(TEMPER_STR("a"), 1.5), core::PairFactory::make<core::Str, double>(TEMPER_STR("b"), 2.5)));
  std::shared_ptr<core::Mapped::Ordered<core::Str, int64_t>> byLong = core::Map::make<core::Str, int64_t>(core::List::make<std::shared_ptr<core::Pair<core::Str, int64_t>>>(core::PairFactory::make<core::Str, int64_t>(TEMPER_STR("a"), int64_t{1})));
  std::shared_ptr<core::Mapped::Ordered<int32_t, int32_t>> byInt = core::Map::make<int32_t, int32_t>(core::List::make<std::shared_ptr<core::Pair<int32_t, int32_t>>>(core::PairFactory::make<int32_t, int32_t>(1, 2)));
  std::function<double(double, double)> addD = [](double a, double x) -> double { return a + x; };
  std::function<int32_t(int32_t, int32_t)> addI = [](int32_t a2, int32_t x2) -> int32_t { return core::Int::add(a2, x2); };
  std::function<int64_t(int64_t, int64_t)> addL = [](int64_t a3, int64_t x3) -> int64_t { return core::Int64::add(a3, x3); };
  std::function<int32_t(int64_t, int64_t)> downL = [](int64_t a4, int64_t b) -> int32_t { if (a4 < b) { return 1; } else if (a4 > b) { return -1; } else { return 0; } };
  core::Str string = core::Float64::toString(core::List::reduceFrom(halves, 1.0, addD));
  int32_t listedReduceFrom = core::List::reduceFrom(counts, 0, addI);
  int64_t reduce = core::List::reduce(longs, addL);
  core::Str value = core::Float64::toString(addD(1.0, 2.0));
  int32_t int32 = addI(1, 2);
  int64_t int64 = addL(int64_t{1}, int64_t{2});
  int64_t value2 = core::List::get<int64_t>(core::List::sorted(longs, downL), 0);
  core::Console::log(temper_globals::console.value, "accumulated " + string + " " + std::to_string(listedReduceFrom) + " " + std::to_string(reduce) + " " + value + " " + std::to_string(int32) + " " + std::to_string(int64) + " " + std::to_string(value2) + " " + std::to_string(downL(int64_t{1}, int64_t{2})));
  std::shared_ptr<core::Str> sunk = std::make_shared<core::Str>(core::Str());
  std::function<void(double)> sinkD = [=](double x4) -> void { *sunk = (*sunk) + " d" + core::Float64::toString(x4); };
  std::function<void(int32_t)> sinkI = [=](int32_t x5) -> void { *sunk = (*sunk) + " i" + std::to_string(x5); };
  std::function<void(int64_t)> sinkL = [=](int64_t x6) -> void { *sunk = (*sunk) + " l" + std::to_string(x6); };
  std::function<void(core::Str, double)> seeD = [=](core::Str k, double v) -> void { *sunk = (*sunk) + " " + k + core::Float64::toString(v); };
  std::function<void(int32_t, int32_t)> seeI = [=](int32_t k2, int32_t v2) -> void { *sunk = (*sunk) + " " + std::to_string(k2) + ":" + std::to_string(v2); };
  std::function<void(core::Str, int64_t)> seeL = [=](core::Str k3, int64_t v3) -> void { *sunk = (*sunk) + " " + k3 + std::to_string(v3); };
  {
    int32_t length = core::List::length<double>(halves);
    int32_t i = 0;
    while (i < length) {
      double item = core::List::get<double>(halves, i);
      i = core::Int::add(i, 1);
      sinkD(item);
    }
  }
  {
    int32_t length = core::List::length<int32_t>(counts);
    int32_t i = 0;
    while (i < length) {
      int32_t item = core::List::get<int32_t>(counts, i);
      i = core::Int::add(i, 1);
      sinkI(item);
    }
  }
  {
    int32_t length = core::List::length<int64_t>(longs);
    int32_t i = 0;
    while (i < length) {
      int64_t item = core::List::get<int64_t>(longs, i);
      i = core::Int::add(i, 1);
      sinkL(item);
    }
  }
  core::Mapped::forEach(byFloat, seeD);
  core::Mapped::forEach(byInt, seeI);
  core::Mapped::forEach(byLong, seeL);
  sinkD(9.5);
  sinkI(9);
  sinkL(int64_t{9});
  seeD(TEMPER_STR("z"), 0.5);
  seeI(7, 8);
  seeL(TEMPER_STR("y"), int64_t{4});
  core::Console::log(temper_globals::console.value, "consumed" + (*sunk));
  std::function<double(double, double)> mixD = [](double k4, double v4) -> double { return k4 * v4; };
  std::function<int32_t(int32_t, int32_t)> mixI = [](int32_t k5, int32_t v5) -> int32_t { return core::Int::add(k5, v5); };
  std::function<int64_t(int64_t, int64_t)> mixL = [](int64_t k6, int64_t v6) -> int64_t { return core::Int64::sub(k6, v6); };
  std::function<double(core::Str, double)> toD = [](core::Str, double v7) -> double { return v7 * 2.0; };
  std::function<int32_t(core::Str, int64_t)> toI = [](core::Str, int64_t) -> int32_t { return 7; };
  std::function<int64_t(core::Str, int64_t)> toL = [](core::Str, int64_t v9) -> int64_t { return core::Int64::add(v9, int64_t{1}); };
  core::Str value3 = core::Float64::toString(mixD(2.0, 1.5));
  int32_t value4 = mixI(1, 2);
  int64_t value5 = mixL(int64_t{5}, int64_t{2});
  int32_t value6 = core::List::get<int32_t>(core::Mapped::toListWith(byInt, mixI), 0);
  core::Str value7 = core::Float64::toString(core::List::get<double>(core::Mapped::toListWith(byFloat, toD), 1));
  int32_t value8 = core::List::get<int32_t>(core::Mapped::toListWith(byLong, toI), 0);
  int64_t value9 = core::List::get<int64_t>(core::Mapped::toListWith(byLong, toL), 0);
  core::Str value10 = core::Float64::toString(toD(TEMPER_STR("k"), 1.0));
  int32_t value11 = toI(TEMPER_STR("k"), int64_t{1});
  core::Console::log(temper_globals::console.value, "entries " + value3 + " " + std::to_string(value4) + " " + std::to_string(value5) + " " + std::to_string(value6) + " " + value7 + " " + std::to_string(value8) + " " + std::to_string(value9) + " " + value10 + " " + std::to_string(value11) + " " + std::to_string(toL(TEMPER_STR("k"), int64_t{1})));
  std::function<double(double)> mDD = [](double x7) -> double { return x7 * 2.0; };
  std::function<int32_t(double)> mDI = [](double x8) -> int32_t { if (core::Float64::gt(x8, 1.0)) { return 1; } else { return 0; } };
  std::function<int64_t(double)> mDL = [](double) -> int64_t { return int64_t{2}; };
  std::function<double(int32_t)> mID = [](int32_t x10) -> double { return core::Int::toFloat64(x10) * 0.25; };
  std::function<int32_t(int32_t)> mII = [](int32_t x11) -> int32_t { return core::Int::mul(x11, 10); };
  std::function<int64_t(int32_t)> mIL = [](int32_t x12) -> int64_t { return core::Int::toInt64(x12); };
  std::function<double(int64_t)> mLD = [](int64_t) -> double { return 0.25; };
  std::function<int32_t(int64_t)> mLI = [](int64_t) -> int32_t { return 4; };
  std::function<int64_t(int64_t)> mLL = [](int64_t x15) -> int64_t { return core::Int64::mul(x15, int64_t{3}); };
  std::function<core::Str(double)> mDO = [](double x16) -> core::Str { return "d" + core::Float64::toString(x16); };
  std::function<core::Str(int32_t)> mIO = [](int32_t x17) -> core::Str { return "i" + std::to_string(x17); };
  std::function<core::Str(int64_t)> mLO = [](int64_t x18) -> core::Str { return "l" + std::to_string(x18); };
  std::function<double(core::Str)> mOD = [](core::Str) -> double { return 1.0; };
  std::function<int32_t(core::Str)> mOI = [](core::Str) -> int32_t { return 5; };
  std::function<int64_t(core::Str)> mOL = [](core::Str) -> int64_t { return int64_t{9}; };
  core::Str value12 = core::Float64::toString(core::List::get<double>(core::List::map(halves, mDD), 1));
  int32_t value13 = core::List::get<int32_t>(core::List::map(halves, mDI), 1);
  int64_t value14 = core::List::get<int64_t>(core::List::map(halves, mDL), 0);
  core::Str value15 = core::Float64::toString(core::List::get<double>(core::List::map(counts, mID), 0));
  int32_t value16 = core::List::get<int32_t>(core::List::map(counts, mII), 1);
  int64_t value17 = core::List::get<int64_t>(core::List::map(counts, mIL), 2);
  core::Str value18 = core::Float64::toString(core::List::get<double>(core::List::map(longs, mLD), 0));
  int32_t value19 = core::List::get<int32_t>(core::List::map(longs, mLI), 0);
  core::Console::log(temper_globals::console.value, "mapped " + value12 + " " + std::to_string(value13) + " " + std::to_string(value14) + " " + value15 + " " + std::to_string(value16) + " " + std::to_string(value17) + " " + value18 + " " + std::to_string(value19) + " " + std::to_string(core::List::get<int64_t>(core::List::map(longs, mLL), 2)));
  core::Str value20 = core::List::get<core::Str>(core::List::map(halves, mDO), 0);
  core::Str value21 = core::List::get<core::Str>(core::List::map(counts, mIO), 0);
  core::Str value22 = core::List::get<core::Str>(core::List::map(longs, mLO), 0);
  core::Str value23 = core::Float64::toString(core::List::get<double>(core::List::map(core::List::make<core::Str>(TEMPER_STR("s")), mOD), 0));
  int32_t value24 = core::List::get<int32_t>(core::List::map(core::List::make<core::Str>(TEMPER_STR("s")), mOI), 0);
  core::Console::log(temper_globals::console.value, "mapped " + value20 + " " + value21 + " " + value22 + " " + value23 + " " + std::to_string(value24) + " " + std::to_string(core::List::get<int64_t>(core::List::map(core::List::make<core::Str>(TEMPER_STR("s")), mOL), 0)));
  core::Str value25 = core::Float64::toString(mDD(1.0));
  int32_t value26 = mDI(0.5);
  int64_t value27 = mDL(0.5);
  core::Str value28 = core::Float64::toString(mID(2));
  int32_t value29 = mII(2);
  int64_t value30 = mIL(2);
  core::Str value31 = core::Float64::toString(mLD(int64_t{1}));
  int32_t value32 = mLI(int64_t{1});
  int64_t value33 = mLL(int64_t{2});
  core::Str value34 = mDO(1.5);
  core::Str value35 = mIO(2);
  core::Str value36 = mLO(int64_t{3});
  core::Str value37 = core::Float64::toString(mOD(TEMPER_STR("s")));
  int32_t value38 = mOI(TEMPER_STR("s"));
  core::Console::log(temper_globals::console.value, "mapped " + value25 + " " + std::to_string(value26) + " " + std::to_string(value27) + " " + value28 + " " + std::to_string(value29) + " " + std::to_string(value30) + " " + value31 + " " + std::to_string(value32) + " " + std::to_string(value33) + " " + value34 + " " + value35 + " " + value36 + " " + value37 + " " + std::to_string(value38) + " " + std::to_string(mOL(TEMPER_STR("s"))));
  std::function<bool(double)> pD = [](double x19) -> bool { return core::Float64::lt(x19, 1.0); };
  std::function<bool(int32_t)> pI = [](int32_t x20) -> bool { return x20 > 1; };
  std::function<bool(int64_t)> pL = [](int64_t n) -> bool { return n > int64_t{1}; };
  std::function<bool()> sB = []() -> bool { return true; };
  std::function<double()> sD = []() -> double { return 0.5; };
  std::function<int32_t()> sI = []() -> int32_t { return 3; };
  std::function<int64_t()> sL = []() -> int64_t { return int64_t{7}; };
  core::NullableParam<std::function<bool(int64_t)>> maybeL = pL;
  core::NullableParam<std::function<bool(int64_t)>> noL = nullptr;
  int32_t value39 = core::List::length<double>(core::List::filter(halves, pD));
  int32_t value40 = core::List::length<int32_t>(core::List::filter(counts, pI));
  int32_t value41 = core::List::length<int64_t>(core::List::filter(longs, pL));
  bool boolean = pD(0.5);
  bool value42 = pI(1);
  bool value43 = pL(int64_t{2});
  bool value44 = sB();
  core::Str value45 = core::Float64::toString(sD());
  int32_t value46 = sI();
  int64_t value47 = sL();
  int32_t value48 = core::List::length<int64_t>(core::List::filter(longs, maybeL == nullptr ? [](int64_t) -> bool { return true; } : maybeL.value));
  core::Console::log(temper_globals::console.value, "tested " + std::to_string(value39) + " " + std::to_string(value40) + " " + std::to_string(value41) + " " + core::Boolean::toString(boolean) + " " + core::Boolean::toString(value42) + " " + core::Boolean::toString(value43) + " " + core::Boolean::toString(value44) + " " + value45 + " " + std::to_string(value46) + " " + std::to_string(value47) + " " + std::to_string(value48) + " " + std::to_string(core::List::length<int64_t>(core::List::filter(longs, noL == nullptr ? [](int64_t) -> bool { return true; } : noL.value))));
}

void global_init_init() {
  core::init_once([] {
    temper_globals::console.construct();
    temper_globals::ns.construct();
    temper_globals::named.construct();
    temper_globals::seen.construct();
    temper_globals::consumed.construct();
    temper_globals::tallyNow.construct();
    temper_globals::tallies.construct();
    temper_globals::selfCalled.construct();
    temper_globals::oddAtTop.construct();
    temper_globals::evenAtTop.construct();
    temper_globals::voided.construct();
    temper_globals::console.value = core::Console::get_console();
    Counter counter = makeCounter(10);
    counter();
    core::Console::log(temper_globals::console.value, "count " + std::to_string(counter()));
    Counter other = makeCounter(0);
    int32_t int32 = other();
    core::Console::log(temper_globals::console.value, "other " + std::to_string(int32) + " count " + std::to_string(counter()));
    IntOp addTwo = functions_program::twice(addOne);
    int32_t value = addTwo(5);
    core::Console::log(temper_globals::console.value, "twice " + std::to_string(value) + " " + std::to_string(functions_program::applyTo(addOne, 1)));
    int32_t value2 = functions_program::applyTo(Scaler::triple, 4);
    core::Console::log(temper_globals::console.value, "triple " + std::to_string(value2) + " " + std::to_string(functions_program::twice(Scaler::triple)(2)));
    temper_globals::ns.value = core::List::make<int32_t>(5, 2, 8, 1, 4);
    std::shared_ptr<std::vector<int32_t>> doubled = core::List::map(temper_globals::ns.value, [](int32_t n) -> int32_t { return core::Int::mul(n, 2); });
    std::shared_ptr<std::vector<int32_t>> big = core::List::filter(doubled, [](int32_t n) -> bool { return n > 4; });
    core::Console::log(temper_globals::console.value, core::List::join(big, TEMPER_STR(", "), [](int32_t n) -> core::Str { return std::to_string(n); }));
    std::shared_ptr<std::vector<int32_t>> order = core::List::sorted(temper_globals::ns.value, [](int32_t a, int32_t b) -> int32_t { return core::Int::sub(a, b); });
    core::Console::log(temper_globals::console.value, core::List::join(order, TEMPER_STR(" "), [](int32_t n) -> core::Str { return std::to_string(n); }));
    int32_t total = 0;
    {
      int32_t length = core::List::length<int32_t>(temper_globals::ns.value);
      int32_t i2 = 0;
      while (i2 < length) {
        int32_t n = core::List::get<int32_t>(temper_globals::ns.value, i2);
        i2 = core::Int::add(i2, 1);
        total = core::Int::add(total, n);
      }
    }
    core::Console::log(temper_globals::console.value, "total " + std::to_string(total));
    std::shared_ptr<Button> button = Button::make(TEMPER_STR("hits"), makeCounter(0));
    button->press();
    core::Console::log(temper_globals::console.value, button->press());
    std::shared_ptr<std::vector<Counter>> makers = core::ListBuilder::make<Counter>();
    {
      int32_t i = 0;
      while (i < 3) {
        int32_t k = core::Int::mul(i, 10);
        core::ListBuilder::add<Counter>(makers, [=]() -> int32_t { return k; });
        i = core::Int::add(i, 1);
      }
    }
    core::Console::log(temper_globals::console.value, core::List::join(makers, TEMPER_STR(" "), [](Counter c) -> core::Str { return std::to_string(c()); }));
    auto fn8 = []() -> std::shared_ptr<core::SafeGenerator<std::shared_ptr<core::Empty>>> {
      std::shared_ptr<int32_t> caseIndex = std::make_shared<int32_t>(0);
      std::shared_ptr<std::shared_ptr<std::vector<Counter>>> fs = std::make_shared<std::shared_ptr<std::vector<Counter>>>(nullptr);
      std::shared_ptr<int32_t> i = std::make_shared<int32_t>(0);
      std::shared_ptr<int32_t> j = std::make_shared<int32_t>(0);
      auto convertedCoroutine = [=](std::shared_ptr<core::SafeGenerator<std::shared_ptr<core::Empty>>>) -> std::shared_ptr<core::GeneratorResult<std::shared_ptr<core::Empty>>> {
        while (true) {
          int32_t caseIndexLocal = (*caseIndex);
          *caseIndex = -1;
          switch (caseIndexLocal) {
            case 0:
              *fs = core::ListBuilder::make<Counter>();
              *i = 0;
              *caseIndex = 1;
              break;
            case 1:
              if ((*i) < 3) {
                *caseIndex = 2;
              } else {
                *caseIndex = 3;
              }
              break;
            case 2: {
              *j = core::Int::mul((*i), 10);
              std::shared_ptr<std::vector<Counter>> listBuilder = (*fs);
              int32_t j22 = (*j);
              core::ListBuilder::add<Counter>(listBuilder, [=]() -> int32_t { return j22; });
              *caseIndex = 4;
              return core::ValueResult<std::shared_ptr<core::Empty>>::make(core::empty());
            }
            case 3:
              core::Console::log(temper_globals::console.value, core::List::join((*fs), TEMPER_STR(" "), [](Counter c) -> core::Str { return std::to_string(c()); }));
              *caseIndex = -1;
              return core::ValueResult<std::shared_ptr<core::Empty>>::make(core::empty());
            case 4: {
              std::shared_ptr<std::vector<Counter>> value3 = (*fs);
              int32_t j2 = (*j);
              core::ListBuilder::add<Counter>(value3, [=]() -> int32_t { return core::Int::add(j2, 1); });
              *i = core::Int::add((*i), 1);
              *caseIndex = 1;
              break;
            }
            default:
              return core::doneResult();
          }
        }
      };
      return core::safe_adapt_generator_fn<std::shared_ptr<core::Empty>>(convertedCoroutine);
    };
    functions_program::drive(5, fn8);
    core::Console::log(temper_globals::console.value, "sum " + std::to_string(functions_program::sumFrom(temper_globals::ns.value, 4)) + " doubles " + std::to_string(functions_program::doubles(TEMPER_STR("bookkeeper"))));
    int32_t value4 = climb(0);
    core::Console::log(temper_globals::console.value, "climb " + std::to_string(value4) + " " + std::to_string(climb(1)));
    IntOp even = parity(10);
    Counter esc = escaping(4);
    esc();
    Counter step = Countdown::make(9)->stepper();
    step();
    int32_t value5 = even(4);
    int32_t value6 = even(3);
    int32_t value7 = esc();
    core::Console::log(temper_globals::console.value, "escaped " + std::to_string(value5) + " " + std::to_string(value6) + " " + std::to_string(value7) + " " + std::to_string(step()));
    std::shared_ptr<Gate> gate = Gate::make();
    bool boolean = gate->allows(0);
    core::Console::log(temper_globals::console.value, "gate " + core::Boolean::toString(boolean) + " " + std::to_string(gate->passed(4)));
    gate->check = [](int32_t x) -> int32_t { return core::Int::sub(x, 1); };
    bool value8 = gate->allows(1);
    bool value9 = gate->allows(2);
    core::Console::log(temper_globals::console.value, "gate " + core::Boolean::toString(value8) + " " + core::Boolean::toString(value9) + " " + std::to_string(gate->passed(4)));
    core::NullableParam<int32_t> none = gate->allows(0) ? core::NullableParam<int32_t>(3) : nullptr;
    core::Console::log(temper_globals::console.value, core::Boolean::toString(functions_program::stringIsPalindrome(TEMPER_STR("step on no pets"))) + " " + core::Boolean::toString(functions_program::stringIsPalindrome(TEMPER_STR("steps"))));
    core::Console::log(temper_globals::console.value, std::to_string(functions_program::intOrZero(none)) + " " + std::to_string(functions_program::listFirstOr<int32_t>(core::List::make<int32_t>(4, 5), 0)) + " " + functions_program::listFirstOr<core::Str>(core::List::make<core::Str>(TEMPER_STR("x")), TEMPER_STR("-")));
    core::Console::log(temper_globals::console.value, functions_program::stringPadded(TEMPER_STR("ab"), 2) + " " + functions_program::stringPadded(TEMPER_STR("ab"), 1, TEMPER_STR("*")));
    int32_t value10 = gate->passed(4);
    core::Console::log(temper_globals::console.value, std::to_string(value10) + " " + functions_program::gatePassed(gate, TEMPER_STR("gate")));
    std::shared_ptr<std::vector<core::Str>> tags = core::List::map(temper_globals::ns.value, [](int32_t n) -> core::Str { return "<" + std::to_string(n) + ">"; });
    core::Str digits = core::List::reduceFrom(temper_globals::ns.value, core::Str(), [](core::Str s, int32_t n) -> core::Str { return s + std::to_string(n); });
    temper_globals::named.value = core::Map::make<core::Str, int32_t>(core::List::make<std::shared_ptr<core::Pair<core::Str, int32_t>>>(core::PairFactory::make<core::Str, int32_t>(TEMPER_STR("a"), 1), core::PairFactory::make<core::Str, int32_t>(TEMPER_STR("b"), 2)));
    std::shared_ptr<std::vector<core::Str>> entries = core::Mapped::toListWith(temper_globals::named.value, [](core::Str k, int32_t v) -> core::Str { return k + "=" + std::to_string(v); });
    core::Str string = core::List::get<core::Str>(tags, 0);
    core::Str value11 = core::List::get<core::Str>(tags, 4);
    core::Console::log(temper_globals::console.value, string + value11 + " " + digits + " " + core::List::join(entries, TEMPER_STR(","), [](core::Str e) -> core::Str { return e; }));
    core::Str hashed = functions_program::listFirstThrough<int32_t, core::Str>(core::List::make<int32_t>(3), [](int32_t n) -> core::Str { return "#" + std::to_string(n); });
    int32_t bumped = functions_program::listFirstThrough<int32_t, int32_t>(core::List::make<int32_t>(3), [](int32_t n) -> int32_t { return core::Int::add(n, 1); });
    core::Console::log(temper_globals::console.value, hashed + " " + std::to_string(bumped) + " " + std::to_string(functions_program::listFirstOr<int32_t>(core::List::make<int32_t>(4, 5), 0)));
    Step viaStep = addTwo;
    IntOp backToOp = viaStep;
    Step stepRef = addOne;
    Mapping<int32_t, int32_t> mapping = stepRef;
    Mapping<int32_t, int32_t> explicit_ = viaStep;
    int32_t value12 = viaStep(1);
    int32_t value13 = backToOp(2);
    int32_t value14 = functions_program::applyTo(stepRef, 4);
    int32_t value15 = mapping(5);
    core::Console::log(temper_globals::console.value, "converted " + std::to_string(value12) + " " + std::to_string(value13) + " " + std::to_string(value14) + " " + std::to_string(value15) + " " + std::to_string(explicit_(6)));
    std::shared_ptr<std::vector<int32_t>> odd = functions_program::kept(temper_globals::ns.value, [](int32_t n) -> bool { return n % 2 == 1; });
    std::shared_ptr<std::vector<int32_t>> down = functions_program::ordered(temper_globals::ns.value, [](int32_t a, int32_t b) -> int32_t { return core::Int::sub(b, a); });
    int32_t sum = functions_program::summed(temper_globals::ns.value, [](int32_t a, int32_t n) -> int32_t { return core::Int::add(a, n); });
    std::shared_ptr<std::vector<core::Str>> pairs = functions_program::shown(temper_globals::named.value, [](core::Str k, int32_t v) -> core::Str { return k + std::to_string(v); });
    std::function<int32_t(int32_t, int32_t)> reversed = backwards;
    IntOrder viaOrder = reversed;
    std::shared_ptr<std::vector<int32_t>> back = functions_program::ordered(temper_globals::ns.value, viaOrder);
    IntOp widened = [](int32_t x) -> int32_t { return functions_program::orZero(x); };
    MaybeInt maybeRef = [](int32_t n) -> core::NullableParam<int32_t> { return addOne(n); };
    IntOp f = widened;
    MaybeInt maybeVal = [=](int32_t n) -> core::NullableParam<int32_t> { return f(n); };
    temper_globals::seen.value = core::Str();
    functions_program::visited(temper_globals::named.value, [](core::Str k, int32_t) -> void { temper_globals::seen.value = temper_globals::seen.value + k; });
    core::Str join = core::List::join(odd, TEMPER_STR(","), [](int32_t n) -> core::Str { return std::to_string(n); });
    int32_t value16 = core::List::get<int32_t>(down, 0);
    core::Str value17 = core::List::join(pairs, TEMPER_STR(","), [](core::Str e) -> core::Str { return e; });
    core::Str value18 = temper_globals::seen.value;
    int32_t value19 = viaOrder(1, 2);
    core::Console::log(temper_globals::console.value, "roles " + join + " " + std::to_string(value16) + " " + std::to_string(sum) + " " + value17 + " " + value18 + " " + std::to_string(value19) + " " + std::to_string(core::List::get<int32_t>(back, 0)));
    int32_t value20 = functions_program::orLess(maybeRef, 1);
    core::Console::log(temper_globals::console.value, "adapted " + std::to_string(functions_program::orZero(4)) + " " + std::to_string(value20) + " " + std::to_string(functions_program::orLess(maybeVal, 2)));
    primitiveRoles();
    Pred positive = [](int32_t x) -> bool { return x > 0; };
    IntOp doubler = [](int32_t x) -> int32_t { return core::Int::mul(x, 2); };
    temper_globals::consumed.value = 0;
    std::function<void(int32_t)> consume = [](int32_t n) -> void { temper_globals::consumed.value = core::Int::add(temper_globals::consumed.value, n); };
    core::NullableParam<IntOp> maybeDouble = positive(1) ? core::NullableParam<IntOp>(doubler) : nullptr;
    if (maybeDouble != nullptr) {
      bool value21 = positive(2);
      int32_t value22 = doubler(3);
      int32_t value23 = maybeDouble.value(4);
      core::Console::log(temper_globals::console.value, "module " + core::Boolean::toString(value21) + " " + std::to_string(value22) + " " + std::to_string(value23) + " " + std::to_string(maybeDouble.value(5)));
    }
    consume(1);
    consume(2);
    std::function<core::Str(int32_t)> shownAs = [](int32_t n) -> core::Str { return "n" + std::to_string(n); };
    std::function<int32_t(int32_t)> plusOne = addOne;
    std::function<int32_t(int32_t, int32_t)> cmp = [](int32_t a, int32_t b) -> int32_t { return core::Int::sub(a, b); };
    bool value24 = positive(-1);
    int32_t value25 = doubler(6);
    int32_t value26 = temper_globals::consumed.value;
    core::Str value27 = shownAs(7);
    int32_t value28 = functions_program::applied<int32_t>(plusOne, 8);
    int32_t value29 = plusOne(9);
    int32_t value30 = cmp(1, 2);
    core::Console::log(temper_globals::console.value, "applied " + core::Boolean::toString(value24) + " " + std::to_string(value25) + " " + std::to_string(value26) + " " + value27 + " " + std::to_string(value28) + " " + std::to_string(value29) + " " + std::to_string(value30) + " " + core::Boolean::toString(functions_program::tinyOrNot([](double x) -> bool { return core::Float64::lt(x, 1.0); })));
    temper_globals::tallyNow.value = Tally::make(1);
    std::shared_ptr<Tally> receiver = temper_globals::tallyNow.value;
    Counter boundEarly = [=]() -> int32_t { return receiver->get(); };
    temper_globals::tallies.value = 0;
    std::shared_ptr<Tally> receiver2 = nextTally();
    Counter fromNext = [=]() -> int32_t { return receiver2->get(); };
    retally();
    int32_t value31 = boundEarly();
    std::shared_ptr<Tally> value32 = temper_globals::tallyNow.value;
    int32_t value33 = value32->get();
    core::Str value34 = boundLocal();
    int32_t value35 = temper_globals::tallies.value;
    int32_t value36 = fromNext();
    int32_t value37 = fromNext();
    core::Console::log(temper_globals::console.value, "bound " + std::to_string(value31) + " " + std::to_string(value33) + " " + value34 + " " + std::to_string(value35) + " " + std::to_string(value36) + " " + std::to_string(value37) + " " + std::to_string(temper_globals::tallies.value));
    int32_t earlyFactorial = factorialOf(5);
    int32_t value38 = functions_program::applyTo(halfOf, 7);
    int32_t value39 = functions_program::twice(factorialOf)(3);
    core::Console::log(temper_globals::console.value, "declared " + std::to_string(earlyFactorial) + " " + std::to_string(halfOf(9)) + " " + std::to_string(value38) + " " + std::to_string(value39) + " " + std::to_string(untypedLocal()));
    std::shared_ptr<std::vector<core::Str>> solvedShown = core::List::map(core::List::make<int32_t>(1, 22), [](int32_t n) -> core::Str { return std::to_string(n); });
    std::shared_ptr<std::vector<core::Str>> marked = core::List::map(core::List::make<int32_t>(3, 4), [](int32_t x) -> core::Str { return std::to_string(x) + "!"; });
    core::Str value40 = core::List::get<core::Str>(solvedShown, 1);
    int32_t value41 = solvedLocal();
    core::Console::log(temper_globals::console.value, "solved " + value40 + " " + std::to_string(value41) + " " + core::List::get<core::Str>(marked, 0));
    temper_globals::selfCalled.value = [](int32_t n) -> bool { return n <= 0 || !temper_globals::selfCalled.value(core::Int::sub(n, 1)); };
    temper_globals::oddAtTop.value = [](int32_t n) -> bool { return n != 0 && temper_globals::evenAtTop.value(core::Int::sub(n, 1)); };
    temper_globals::evenAtTop.value = [](int32_t n) -> bool { return n == 0 || temper_globals::oddAtTop.value(core::Int::sub(n, 1)); };
    bool value42 = temper_globals::selfCalled.value(4);
    bool value43 = temper_globals::selfCalled.value(3);
    bool value44 = temper_globals::evenAtTop.value(4);
    bool value45 = temper_globals::oddAtTop.value(3);
    core::Console::log(temper_globals::console.value, "itself " + core::Boolean::toString(value42) + " " + core::Boolean::toString(value43) + " " + core::Boolean::toString(value44) + " " + core::Boolean::toString(value45) + " " + selfReferring());
    IntCheck picked = functions_program::checkOf(nullptr)(6) ? [](int32_t n) -> bool { return n < 0; } : [](int32_t n) -> bool { return n > 0; };
    IntOp sameLiteral = functions_program::same<IntOp>([](int32_t x) -> int32_t { return core::Int::add(x, 2); });
    IntOp sameRef = functions_program::same<IntOp>(addOne);
    bool value46 = functions_program::checkOf(nullptr)(6);
    bool value47 = functions_program::checkOf(temper_globals::selfCalled.value)(3);
    bool value48 = picked(-1);
    int32_t value49 = sameLiteral(1);
    int32_t value50 = sameRef(1);
    core::Console::log(temper_globals::console.value, "branches " + core::Boolean::toString(value46) + " " + core::Boolean::toString(value47) + " " + core::Boolean::toString(value48) + " " + std::to_string(value49) + " " + std::to_string(value50) + " " + core::Boolean::toString(pickedHere(false)));
    std::shared_ptr<Climber> climber = Climber::make(3);
    core::Str value51 = climber->evens();
    int32_t value52 = climber->odds(1);
    core::Console::log(temper_globals::console.value, "this " + value51 + " " + std::to_string(value52) + " " + std::to_string(climber->ping(3)));
    temper_globals::voided.value = 0;
    auto fn42 = [](int32_t n) -> void {
      std::lock_guard<std::mutex> lock(moduleMutex);
      temper_globals::voided.value = core::Int::add(temper_globals::voided.value, n);
    };
    std::function<void(int32_t)> pureLast = fn42;
    std::function<void(core::Str)> compared = [](core::Str) -> void {  };
    std::function<void(core::Str, int32_t)> emptyKey = [](core::Str, int32_t) -> void {  };
    std::function<void(int32_t)> calledLast = [](int32_t n) -> void { bumpedBy(n); };
    std::function<void(int32_t)> shortCut = [](int32_t n) -> void { if (n > 0) { bumpedBy(n); } };
    std::function<void(int32_t)> branchedLast = [](int32_t n) -> void { if (n > 0) { bumpedBy(n); } };
    pureLast(1);
    compared(TEMPER_STR("x"));
    emptyKey(core::Str(), 1);
    calledLast(10);
    shortCut(-1);
    shortCut(100);
    branchedLast(1000);
    {
      std::shared_ptr<std::vector<int32_t>> list = core::List::make<int32_t>(1, 2);
      int32_t length2 = core::List::length<int32_t>(list);
      int32_t i3 = 0;
      while (i3 < length2) {
        int32_t n2 = core::List::get<int32_t>(list, i3);
        static_cast<void>(n2);
        i3 = core::Int::add(i3, 1);
      }
    }
    {
      std::shared_ptr<std::vector<int32_t>> list2 = core::List::make<int32_t>(20000, 0);
      int32_t length3 = core::List::length<int32_t>(list2);
      int32_t i4 = 0;
      while (i4 < length3) {
        int32_t n3 = core::List::get<int32_t>(list2, i4);
        i4 = core::Int::add(i4, 1);
        bumpedBy(n3);
      }
    }
    core::Console::log(temper_globals::console.value, "voided " + std::to_string(temper_globals::voided.value));
    std::shared_ptr<core::AnyValueBase> anyPositive = core::any_box(positive);
    std::shared_ptr<std::vector<std::shared_ptr<core::AnyValueBase>>> mixed = core::List::make<std::shared_ptr<core::AnyValueBase>>(core::any_box(positive), core::any_box(1), core::any_box(TEMPER_STR("two")), core::any_box(doubler));
    std::shared_ptr<core::Mapped::Ordered<core::Str, std::shared_ptr<core::AnyValueBase>>> anyMap = core::Map::make<core::Str, std::shared_ptr<core::AnyValueBase>>(core::List::make<std::shared_ptr<core::Pair<core::Str, std::shared_ptr<core::AnyValueBase>>>>(core::PairFactory::make<core::Str, std::shared_ptr<core::AnyValueBase>>(TEMPER_STR("p"), anyPositive)));
    std::shared_ptr<core::AnyValueBase> maybeAny = core::any_box(maybeDouble);
    core::NullableParam<int32_t> maybeInt = positive(2) ? core::NullableParam<int32_t>(3) : nullptr;
    std::shared_ptr<core::AnyValueBase> maybeAnyInt = core::any_box(maybeInt);
    core::Console::log(temper_globals::console.value, "any " + std::to_string(core::List::length<std::shared_ptr<core::AnyValueBase>>(mixed)) + " " + std::to_string(core::Mapped::length<core::Str, std::shared_ptr<core::AnyValueBase>>(anyMap)) + " " + core::Boolean::toString(maybeAny != nullptr) + " " + core::Boolean::toString(maybeAnyInt != nullptr));
    Flip<int32_t, core::Str> flip = [](core::Str s) -> int32_t { if (s == TEMPER_STR("abc")) { return 3; } else { return 0; } };
    Tagged<bool> tag = [](int32_t x) -> int32_t { return core::Int::add(x, 1); };
    Namer<std::shared_ptr<Dog>> namer = [](std::shared_ptr<Dog> d) -> core::Str { return "<" + d->name + ">"; };
    Flip<core::Str, int32_t> shownInt = [](int32_t i) -> core::Str { return std::to_string(i); };
    int32_t value53 = functions_program::flipped(flip);
    int32_t value54 = functions_program::tagged<bool>(tag);
    int32_t value55 = functions_program::tagged<core::Str>([](int32_t x) -> int32_t { return core::Int::mul(x, 5); });
    int32_t value56 = TagBox::make()->run<bool>(tag);
    core::Str value57 = functions_program::nameWith<std::shared_ptr<Dog>>(namer, Dog::make(TEMPER_STR("rex")));
    core::Console::log(temper_globals::console.value, "shapes " + std::to_string(value53) + " " + std::to_string(value54) + " " + std::to_string(value55) + " " + std::to_string(value56) + " " + value57 + " " + shownInt(5));
    specialized();
  });
}

}  // namespace functions_program
