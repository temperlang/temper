// init.hpp
#pragma once

#include <temper-core/any_value.hpp>
#include <temper-core/nullable_param.hpp>
#include <temper-core/str.hpp>
#include <temper-core/module_init.hpp>
#include <cstdint>
#include <memory>

namespace spreads {

// Runs the module's top level, once. Exported functions, constructors,
// static functions, and accessors run it first, so calling it is
// optional.
void global_init_init();

struct Sized;
struct Box;
template <class T>
struct Two;
struct Step;
struct Shape;
struct Circle;
struct Square;
struct Dial;
struct Mark;
struct Counted;

struct Sized : public virtual temper::core::AnyValueBase {
  virtual int32_t area() const = 0;
};

struct Box : public virtual Sized {
  int32_t w;
  int32_t h;
  temper::core::NullableParam<temper::core::Str> label;
  static std::shared_ptr<Box> make(int32_t w, int32_t h, temper::core::NullableParam<temper::core::Str> label);
  static std::shared_ptr<Box> make(int32_t w, int32_t h);
  int32_t area() const override;
  temper::core::Str toString() const;
  int32_t get_w() const;
  int32_t get_h() const;
  temper::core::NullableParam<temper::core::Str> get_label() const;
};

template <class T>
struct Two : public std::enable_shared_from_this<Two<T>> {
  T first;
  T second;
  static std::shared_ptr<Two<T>> make(T first, T second);
  T get_first() const;
  T get_second() const;
};

struct Step : public std::enable_shared_from_this<Step> {
  int32_t n;
  temper::core::Str tag;
  static std::shared_ptr<Step> make(int32_t n, temper::core::Str const & tag);
  std::shared_ptr<Step> next() const;
  int32_t get_n() const;
  temper::core::Str get_tag() const;
};

struct Shape : public virtual temper::core::AnyValueBase {};

struct Circle : public virtual Shape {
  int32_t r;
  static std::shared_ptr<Circle> make(int32_t r);
  int32_t get_r() const;
};

struct Square : public virtual Shape {
  int32_t side;
  static std::shared_ptr<Square> make(int32_t side);
  int32_t get_side() const;
};

struct Dial : public std::enable_shared_from_this<Dial> {
  int32_t level;
  temper::core::NullableParam<temper::core::Str> note;
  int32_t twice;
  static std::shared_ptr<Dial> make(temper::core::NullableParam<int32_t> level, temper::core::NullableParam<temper::core::Str> note, temper::core::NullableParam<int32_t> twice);
  static std::shared_ptr<Dial> make(temper::core::NullableParam<int32_t> level, temper::core::NullableParam<temper::core::Str> note);
  static std::shared_ptr<Dial> make(temper::core::NullableParam<int32_t> level);
  static std::shared_ptr<Dial> make();
  int32_t get_level();
  temper::core::NullableParam<temper::core::Str> get_note() const;
  int32_t get_twice() const;
};

struct Mark : public std::enable_shared_from_this<Mark> {
  temper::core::NullableParam<temper::core::Str> note;
  int32_t size;
  static std::shared_ptr<Mark> make(temper::core::NullableParam<temper::core::Str> note, temper::core::NullableParam<int32_t> size);
  static std::shared_ptr<Mark> make(temper::core::NullableParam<temper::core::Str> note);
  static std::shared_ptr<Mark> make();
  temper::core::NullableParam<temper::core::Str> get_note() const;
  int32_t get_size() const;
};

struct Counted : public std::enable_shared_from_this<Counted> {
 private:
  struct temper_statics {
    static temper::core::GlobalSlot<int32_t> zero;
    static temper::core::GlobalSlot<temper::core::Str> label;
  };
  friend void global_init_init();

 public:
  int32_t n;
  temper::core::Str tag;
  static int32_t const & zero();
  static temper::core::Str const & label();
  static std::shared_ptr<Counted> make(int32_t n, temper::core::Str const & tag);
  static std::shared_ptr<Counted> one();
  int32_t get_n() const;
  temper::core::Str get_tag() const;
};

template <class T>
std::shared_ptr<Two<T>> Two<T>::make(T first, T second) {
  std::shared_ptr<Two<T>> self = std::make_shared<Two<T>>();
  self->first = first;
  self->second = second;
  return self;
}

template <class T>
T Two<T>::get_first() const {
  return this->first;
}

template <class T>
T Two<T>::get_second() const {
  return this->second;
}

}  // namespace spreads

// init.cpp
#include <spreads/init.hpp>

#include <temper-core/temper_bubble.hpp>
#include <temper-core/base_types.hpp>
#include <temper-core/casting.hpp>
#include <temper-core/boolean.hpp>
#include <temper-core/int.hpp>
#include <temper-core/console.hpp>
#include <temper-core/generator.hpp>
#include <temper-core/promise.hpp>
#include <functional>
#include <mutex>
#include <string>
#include <utility>

namespace spreads {

namespace core = temper::core;

namespace temper_globals {

static core::GlobalSlot<std::shared_ptr<core::Console::Type>> console;
static core::GlobalSlot<std::shared_ptr<Box>> a;
static core::GlobalSlot<std::shared_ptr<Box>> u;
static core::GlobalSlot<std::shared_ptr<core::PromiseBuilder<int32_t>>> gate;

}  // namespace temper_globals

static std::mutex moduleMutex;

// Writes a variable that functions write, under the module's lock.
template <class T, class V>
static void store(T &variable, V &&value) {
  std::lock_guard<std::mutex> lock(moduleMutex);
  variable = std::forward<V>(value);
}

std::shared_ptr<Box> Box::make(int32_t w, int32_t h, core::NullableParam<core::Str> label) {
  std::shared_ptr<Box> self = std::make_shared<Box>();
  self->w = w;
  self->h = h;
  self->label = label;
  return self;
}

std::shared_ptr<Box> Box::make(int32_t w, int32_t h) {
  return make(w, h, nullptr);
}

int32_t Box::area() const {
  return core::Int::mul(this->w, this->h);
}

core::Str Box::toString() const {
  core::NullableParam<core::Str> subject = this->label;
  return (subject == nullptr ? TEMPER_STR("box") : subject.value) + " " + std::to_string(this->w) + "x" + std::to_string(this->h);
}

int32_t Box::get_w() const {
  return this->w;
}

int32_t Box::get_h() const {
  return this->h;
}

core::NullableParam<core::Str> Box::get_label() const {
  return this->label;
}

static std::shared_ptr<Box> grown(std::shared_ptr<Box> const & b) {
  std::shared_ptr<Box> box = std::make_shared<Box>(*b);
  box->w = core::Int::add(b->w, 1);
  return box;
}

static int32_t areaOf(std::shared_ptr<Sized> const & s) {
  return s->area();
}

static int32_t said(core::Str const & s, int32_t n) {
  core::Console::log(temper_globals::console.value, s);
  return n;
}

static core::Str both(int32_t x, std::shared_ptr<Box> const & b) {
  return std::to_string(x) + " " + b->toString();
}

static int32_t widths(std::shared_ptr<Box> const & b, int32_t n) {
  std::shared_ptr<Box> t = b;
  {
    int32_t i = 0;
    while (i < n) {
      std::shared_ptr<Box> spread4 = t;
      std::shared_ptr<Box> box = std::make_shared<Box>(*spread4);
      box->w = t->h;
      box->h = core::Int::add(t->w, 1);
      t = box;
      i = core::Int::add(i, 1);
    }
  }
  while (true) {
    std::shared_ptr<Box> spread5 = t;
    std::shared_ptr<Box> box2 = std::make_shared<Box>(*spread5);
    box2->h = 1;
    if (box2->area() >= 9) {
      break;
    }
    std::shared_ptr<Box> spread2 = t;
    std::shared_ptr<Box> box3 = std::make_shared<Box>(*spread2);
    box3->w = core::Int::add(t->w, 1);
    t = box3;
  }
  {
    int32_t i = 0;
    while (i < 2) {
      std::shared_ptr<Box> spread6 = t;
      int32_t arg = spreads::said(TEMPER_STR("h"), t->w);
      int32_t arg2 = spreads::said(TEMPER_STR("w"), t->h);
      core::NullableParam<core::Str> arg3 = spread6->label;
      t = Box::make(arg2, arg, arg3);
      i = core::Int::add(i, 1);
    }
  }
  if (t->w > 0) {
    std::shared_ptr<Box> b2 = std::make_shared<Box>(*b);
    b2->label = TEMPER_STR("inner");
    core::Console::log(temper_globals::console.value, b2->toString());
  }
  return t->w;
}

std::shared_ptr<Step> Step::make(int32_t n, core::Str const & tag) {
  std::shared_ptr<Step> self = std::make_shared<Step>();
  self->n = n;
  self->tag = tag;
  return self;
}

std::shared_ptr<Step> Step::next() const {
  std::shared_ptr<Step const> self = shared_from_this();
  std::shared_ptr<Step> step = std::make_shared<Step>(*self);
  step->n = core::Int::add(self->n, 1);
  return step;
}

int32_t Step::get_n() const {
  return this->n;
}

core::Str Step::get_tag() const {
  return this->tag;
}

template <class T>
static std::shared_ptr<Two<T>> swapped(std::shared_ptr<Two<T>> const & t) {
  {
    std::shared_ptr<Two<T>> spread = t;
    return Two<T>::make(t->second, t->first);
  }
}

std::shared_ptr<Circle> Circle::make(int32_t r) {
  std::shared_ptr<Circle> self = std::make_shared<Circle>();
  self->r = r;
  return self;
}

int32_t Circle::get_r() const {
  return this->r;
}

std::shared_ptr<Square> Square::make(int32_t side) {
  std::shared_ptr<Square> self = std::make_shared<Square>();
  self->side = side;
  return self;
}

int32_t Square::get_side() const {
  return this->side;
}

static std::shared_ptr<Shape> doubled(std::shared_ptr<Shape> const & x) {
  std::shared_ptr<Shape> shape;
  if (dynamic_cast<Circle const *>(x.get()) != nullptr) {
    std::shared_ptr<Circle> spread4 = core::checked_cast<Circle>(x);
    shape = core::to_base<Shape>(Circle::make(core::Int::mul(core::checked_cast<Circle>(x)->r, 2)));
  } else {
    std::shared_ptr<Square> square;
    if (dynamic_cast<Square const *>(x.get()) != nullptr) {
      std::shared_ptr<Square> spread5 = core::checked_cast<Square>(x);
      square = Square::make(core::Int::mul(core::checked_cast<Square>(x)->side, 2));
    } else {
      square = core::panic<std::shared_ptr<Square>>();
    }
    shape = core::to_base<Shape>(square);
  }
  std::shared_ptr<Shape> made = shape;
  return made;
}

static int32_t size(std::shared_ptr<Shape> const & x) {
  int32_t n = dynamic_cast<Circle const *>(x.get()) != nullptr ? core::checked_cast<Circle>(x)->r : dynamic_cast<Square const *>(x.get()) != nullptr ? core::checked_cast<Square>(x)->side : core::panic<int32_t>();
  return n;
}

static std::shared_ptr<Box> picked(bool c) {
  if (c) {
    std::shared_ptr<Box> box = std::make_shared<Box>(*temper_globals::a.value);
    box->w = 9;
    return box;
  } else {
    return temper_globals::a.value;
  }
}

static std::shared_ptr<Box> applied(std::function<std::shared_ptr<Box>(int32_t)> const & f) {
  return f(4);
}

std::shared_ptr<Dial> Dial::make(core::NullableParam<int32_t> level, core::NullableParam<core::Str> note, core::NullableParam<int32_t> twice) {
  std::shared_ptr<Dial> self = std::make_shared<Dial>();
  int32_t level2 = level == nullptr ? 5 : level.value;
  core::NullableParam<core::Str> note2 = note == nullptr ? core::NullableParam<core::Str>(TEMPER_STR("n")) : note;
  int32_t twice2 = twice == nullptr ? core::Int::mul(level2, 2) : twice.value;
  self->level = level2;
  self->note = note2;
  self->twice = twice2;
  return self;
}

std::shared_ptr<Dial> Dial::make(core::NullableParam<int32_t> level, core::NullableParam<core::Str> note) {
  return make(level, note, nullptr);
}

std::shared_ptr<Dial> Dial::make(core::NullableParam<int32_t> level) {
  return make(level, nullptr, nullptr);
}

std::shared_ptr<Dial> Dial::make() {
  return make(nullptr, nullptr, nullptr);
}

int32_t Dial::get_level() {
  return this->level;
}

core::NullableParam<core::Str> Dial::get_note() const {
  return this->note;
}

int32_t Dial::get_twice() const {
  return this->twice;
}

std::shared_ptr<Mark> Mark::make(core::NullableParam<core::Str> note, core::NullableParam<int32_t> size) {
  std::shared_ptr<Mark> self = std::make_shared<Mark>();
  core::NullableParam<core::Str> note2 = note == nullptr ? core::NullableParam<core::Str>(TEMPER_STR("n")) : note;
  int32_t size2 = size == nullptr ? 2 : size.value;
  self->note = note2;
  self->size = size2;
  return self;
}

std::shared_ptr<Mark> Mark::make(core::NullableParam<core::Str> note) {
  return make(note, nullptr);
}

std::shared_ptr<Mark> Mark::make() {
  return make(nullptr, nullptr);
}

core::NullableParam<core::Str> Mark::get_note() const {
  return this->note;
}

int32_t Mark::get_size() const {
  return this->size;
}

core::GlobalSlot<int32_t> Counted::temper_statics::zero;

int32_t const & Counted::zero() {
  global_init_init();
  return Counted::temper_statics::zero.value;
}

core::GlobalSlot<core::Str> Counted::temper_statics::label;

core::Str const & Counted::label() {
  global_init_init();
  return Counted::temper_statics::label.value;
}

std::shared_ptr<Counted> Counted::make(int32_t n, core::Str const & tag) {
  std::shared_ptr<Counted> self = std::make_shared<Counted>();
  self->n = n;
  self->tag = tag;
  return self;
}

std::shared_ptr<Counted> Counted::one() {
  return Counted::make(1, Counted::temper_statics::label.value);
}

int32_t Counted::get_n() const {
  return this->n;
}

core::Str Counted::get_tag() const {
  return this->tag;
}

static int32_t moved() {
  store(temper_globals::u.value, Box::make(7, 7));
  return 0;
}

static int32_t checked(std::shared_ptr<Box> const & maybe, std::shared_ptr<core::AnyValueBase> const & any) {
  int32_t n = 0;
  if (maybe != nullptr) {
    std::shared_ptr<Box> spread4 = maybe;
    std::shared_ptr<Box> box = std::make_shared<Box>(*spread4);
    box->w = 1;
    n = core::Int::add(n, box->h);
  }
  if (dynamic_cast<Box const *>(any.get()) != nullptr) {
    std::shared_ptr<Box> spread5 = core::checked_cast<Box>(any);
    std::shared_ptr<Box> box2 = std::make_shared<Box>(*spread5);
    box2->h = 2;
    n = core::Int::add(n, box2->w);
  }
  return n;
}

static int32_t positive(int32_t n) {
  if (n < 0) {
    core::bubble();
  }
  return n;
}

static std::shared_ptr<Box> sized(std::shared_ptr<Box> const & b, int32_t n) {
  std::shared_ptr<Box> box = std::make_shared<Box>(*b);
  box->w = positive(n);
  return box;
}

static int32_t jumped(bool c, std::shared_ptr<Box> const & b) {
  std::shared_ptr<Box> x;
  if (c) {
    x = b;
  } else {
    return 0;
  }
  std::shared_ptr<Box> y = std::make_shared<Box>(*x);
  y->w = 5;
  std::shared_ptr<Box> spread;
  if (c) {
    spread = b;
  } else {
    return 1;
  }
  std::shared_ptr<Box> z = std::make_shared<Box>(*spread);
  z->h = 6;
  return core::Int::add(y->area(), z->area());
}

static int32_t looped(int32_t n) {
  int32_t sum = 0;
  {
    int32_t i = 0;
    while (i < n) {
      std::shared_ptr<Box> x;
      if (i < 2) {
        x = temper_globals::a.value;
      } else {
        break;
      }
      std::shared_ptr<Box> spread;
      if (i < 2) {
        spread = temper_globals::a.value;
      } else {
        break;
      }
      std::shared_ptr<Box> y = std::make_shared<Box>(*spread);
      y->h = i;
      std::shared_ptr<Box> box = std::make_shared<Box>(*x);
      box->w = i;
      sum = core::Int::add(sum, core::Int::add(box->area(), y->area()));
      i = core::Int::add(i, 1);
    }
  }
  return sum;
}

static int32_t rescued(std::shared_ptr<Box> const & b, int32_t n) {
  std::shared_ptr<Box> x;
  std::shared_ptr<Box> held = nullptr;
  try {
    held = spreads::sized(b, n);
  } catch (core::TemperBubble const &) {
  }
  if (held == nullptr) {
    return 0;
  } else {
    x = held;
  }
  std::shared_ptr<Box> box = std::make_shared<Box>(*x);
  box->h = 2;
  return box->area();
}

void global_init_init() {
  core::init_once([] {
    temper_globals::console.construct();
    temper_globals::a.construct();
    temper_globals::u.construct();
    temper_globals::gate.construct();
    Counted::temper_statics::zero.construct();
    Counted::temper_statics::label.construct();
    temper_globals::console.value = core::Console::get_console();
    temper_globals::a.value = Box::make(2, 3);
    std::shared_ptr<Box> b = spreads::grown(temper_globals::a.value);
    core::Console::log(temper_globals::console.value, temper_globals::a.value->toString() + " " + b->toString() + " " + std::to_string(spreads::areaOf(core::to_base<Sized>(b))));
    std::shared_ptr<Box> box = std::make_shared<Box>(*b);
    box->label = TEMPER_STR("named");
    core::Console::log(temper_globals::console.value, box->toString());
    bool boolean = temper_globals::a.value->w > 1;
    if (boolean) {
      std::shared_ptr<Box> box2 = std::make_shared<Box>(*temper_globals::a.value);
      box2->w = 10;
      boolean = box2->area() > 20;
    }
    bool wide = boolean;
    std::shared_ptr<Two<int32_t>> p = Two<int32_t>::make(1, 2);
    std::shared_ptr<Two<int32_t>> q = std::make_shared<Two<int32_t>>(*p);
    q->second = 5;
    core::Console::log(temper_globals::console.value, core::Boolean::toString(wide) + " " + std::to_string(q->first) + " " + std::to_string(q->second));
    std::shared_ptr<Box> spread = std::make_shared<Box>(*temper_globals::a.value);
    spread->w = 7;
    std::shared_ptr<Box> nested = std::make_shared<Box>(*spread);
    nested->h = 8;
    int32_t int32 = spreads::said(TEMPER_STR("one"), 1);
    std::shared_ptr<Box> box3 = std::make_shared<Box>(*temper_globals::a.value);
    box3->h = spreads::said(TEMPER_STR("two"), 2);
    core::Console::log(temper_globals::console.value, spreads::both(int32, box3));
    bool value = temper_globals::a.value->w > 5;
    if (!value) {
      std::shared_ptr<Box> box4 = std::make_shared<Box>(*temper_globals::a.value);
      box4->w = spreads::said(TEMPER_STR("three"), 3);
      value = box4->w == 3;
    }
    core::Console::log(temper_globals::console.value, nested->toString() + " " + core::Boolean::toString(value));
    core::Console::log(temper_globals::console.value, std::to_string(spreads::widths(temper_globals::a.value, 3)));
    std::shared_ptr<Step> s = Step::make(1, TEMPER_STR("s"))->next()->next();
    std::shared_ptr<Two<int32_t>> same = std::make_shared<Two<int32_t>>(*q);
    std::shared_ptr<Two<core::Str>> words = Two<core::Str>::make(TEMPER_STR("a"), TEMPER_STR("b"));
    std::shared_ptr<Two<core::Str>> flipped = spreads::swapped<core::Str>(words);
    core::Console::log(temper_globals::console.value, std::to_string(s->n) + " " + s->tag + " " + std::to_string(same->first) + std::to_string(same->second) + " " + flipped->first + flipped->second);
    int32_t value2 = spreads::size(spreads::doubled(core::to_base<Shape>(Circle::make(3))));
    core::Console::log(temper_globals::console.value, std::to_string(value2) + " " + std::to_string(spreads::size(spreads::doubled(core::to_base<Shape>(Square::make(5))))));
    auto fn = [](int32_t n) -> std::shared_ptr<Box> {
      std::shared_ptr<Box> box5 = std::make_shared<Box>(*temper_globals::a.value);
      box5->h = n;
      return box5;
    };
    std::shared_ptr<Box> made = spreads::applied(fn);
    core::Console::log(temper_globals::console.value, picked(true)->toString() + " " + picked(false)->toString() + " " + made->toString());
    std::shared_ptr<Dial> dial = Dial::make(1, nullptr);
    dial->level = 4;
    std::shared_ptr<Dial> turned = Dial::make(dial->level, TEMPER_STR("m"), dial->twice);
    std::shared_ptr<Mark> mark = Mark::make(nullptr);
    std::shared_ptr<Mark> bigger = std::make_shared<Mark>(*mark);
    bigger->size = 3;
    core::Str string = std::to_string(turned->level) + " ";
    core::NullableParam<core::Str> subject = turned->note;
    core::NullableParam<core::Str> subject2 = bigger->note;
    core::Console::log(temper_globals::console.value, string + (subject == nullptr ? TEMPER_STR("-") : subject.value) + " " + std::to_string(turned->twice) + " " + (subject2 == nullptr ? TEMPER_STR("-") : subject2.value) + " " + std::to_string(bigger->size));
    Counted::temper_statics::zero.value = 0;
    Counted::temper_statics::label.value = TEMPER_STR("c");
    std::shared_ptr<Counted> spread2 = Counted::one();
    std::shared_ptr<Counted> counted = std::make_shared<Counted>(*spread2);
    counted->n = Counted::temper_statics::zero.value;
    core::Console::log(temper_globals::console.value, std::to_string(counted->n) + " " + counted->tag + " " + Counted::temper_statics::label.value + " " + std::to_string(Counted::one()->n));
    temper_globals::u.value = Box::make(1, 1);
    std::shared_ptr<Box> spread3 = temper_globals::u.value;
    std::shared_ptr<Box> kept = std::make_shared<Box>(*spread3);
    kept->w = moved();
    core::Console::log(temper_globals::console.value, kept->toString() + " " + temper_globals::u.value->toString() + " " + std::to_string(spreads::checked(temper_globals::a.value, core::to_base<core::AnyValueBase>(b))));
    std::shared_ptr<Box> caught = std::make_shared<Box>(*temper_globals::a.value);
    int32_t value3;
    try {
      value3 = positive(-1);
    } catch (core::TemperBubble const &) {
      value3 = 0;
    }
    caught->w = value3;
    int32_t value4;
    try {
      value4 = positive(5);
    } catch (core::TemperBubble const &) {
      value4 = -1;
    }
    caught->h = value4;
    core::Str string2 = caught->toString() + " ";
    core::Str value5;
    try {
      value5 = spreads::sized(temper_globals::a.value, 4)->toString();
    } catch (core::TemperBubble const &) {
      value5 = TEMPER_STR("-");
    }
    core::Console::log(temper_globals::console.value, string2 + value5);
    core::Str value6;
    try {
      spreads::sized(temper_globals::a.value, -1);
      value6 = TEMPER_STR("sized");
    } catch (core::TemperBubble const &) {
      value6 = TEMPER_STR("bubbled");
    }
    core::Console::log(temper_globals::console.value, value6);
    core::Console::log(temper_globals::console.value, std::to_string(spreads::jumped(true, temper_globals::a.value)) + " " + std::to_string(spreads::jumped(false, temper_globals::a.value)) + " " + std::to_string(looped(5)));
    core::Console::log(temper_globals::console.value, std::to_string(spreads::rescued(temper_globals::a.value, 4)) + " " + std::to_string(spreads::rescued(temper_globals::a.value, -1)));
    temper_globals::gate.value = core::PromiseBuilderNs::make<int32_t>();
    auto fn2 = []() -> std::shared_ptr<core::SafeGenerator<std::shared_ptr<core::Empty>>> {
      std::shared_ptr<int32_t> caseIndex = std::make_shared<int32_t>(0);
      std::shared_ptr<std::shared_ptr<Box>> later = std::make_shared<std::shared_ptr<Box>>(nullptr);
      std::shared_ptr<int32_t> arg = std::make_shared<int32_t>(0);
      std::shared_ptr<int32_t> arg2 = std::make_shared<int32_t>(0);
      std::shared_ptr<std::shared_ptr<core::Promise<int32_t>>> awaited = std::make_shared<std::shared_ptr<core::Promise<int32_t>>>(nullptr);
      auto convertedCoroutine = [=](std::shared_ptr<core::SafeGenerator<std::shared_ptr<core::Empty>>> generator) -> std::shared_ptr<core::GeneratorResult<std::shared_ptr<core::Empty>>> {
        while (true) {
          int32_t caseIndexLocal = (*caseIndex);
          *caseIndex = -1;
          switch (caseIndexLocal) {
            case 0:
              *arg = temper_globals::a.value->w;
              *caseIndex = 3;
              break;
            case 1:
              *arg2 = -1;
              *caseIndex = 2;
              break;
            case 2:
              *later = Box::make((*arg), (*arg2), TEMPER_STR("later"));
              core::Console::log(temper_globals::console.value, (*later)->toString());
              return core::doneResult();
            case 3:
              try {
                *awaited = core::getpromise(temper_globals::gate.value);
                *caseIndex = 4;
                core::awake_upon((*awaited), generator);
                return core::ValueResult<std::shared_ptr<core::Empty>>::make(core::empty());
              } catch (core::TemperBubble const &) {
                *caseIndex = 1;
              }
              break;
            case 4:
              try {
                *arg2 = core::get_promise_result_sync((*awaited));
                *caseIndex = 2;
              } catch (core::TemperBubble const &) {
                *caseIndex = 1;
              }
              break;
            default:
              return core::doneResult();
          }
        }
      };
      return core::safe_adapt_generator_fn<std::shared_ptr<core::Empty>>(convertedCoroutine);
    };
    core::async_run(fn2);
    core::complete(temper_globals::gate.value, 6);
  });
}

}  // namespace spreads
