// init.hpp
#pragma once

#include <temper-core/nullable_param.hpp>
#include <temper-core/str.hpp>
#include <temper-core/expected.hpp>
#include <temper-core/failure.hpp>
#include <cstdint>
#include <functional>
#include <memory>
#include <vector>

namespace declared_errors {

// Runs the module's top level, once. Exported functions, constructors,
// static functions, and accessors run it first, so calling it is
// optional.
void global_init_init();

struct DeclaredErrorsError;
struct NotFound;
struct Lookups;
struct Unready;
struct SignError;
struct EmptyText;
struct BadSign;
struct ConfigError;
struct Retry;
struct Range;
struct Wrapped;
struct SyntaxProblem;
struct Unexpected;
struct Labeled;
struct Keyed;
struct Detailed;

using Step = std::function<int32_t(int32_t x)>;
using Stepper = std::function<int32_t(Step f)>;

struct DeclaredErrorsError : public virtual temper::core::Failure {};

struct NotFound : public virtual DeclaredErrorsError {
  temper::core::Str key;
  static std::shared_ptr<NotFound> make(temper::core::Str const & key);
  temper::core::Str get_message() const override;
  temper::core::Str get_key() const;
};

struct Lookups : public std::enable_shared_from_this<Lookups> {
  int32_t first;
  int32_t second;
  static temper::core::Expected<std::shared_ptr<Lookups>, std::shared_ptr<NotFound>> make(temper::core::Str const & key);
  int32_t get_first() const;
  int32_t get_second() const;
};

struct Unready : public std::enable_shared_from_this<Unready> {
  int32_t value;
  static temper::core::Expected<std::shared_ptr<Unready>, std::shared_ptr<NotFound>> make();
  int32_t get_value() const;
};

struct SignError : public virtual temper::core::Failure {};

struct EmptyText : public virtual SignError {
  static std::shared_ptr<EmptyText> make();
  temper::core::Str get_message() const override;
};

struct BadSign : public virtual SignError {
  temper::core::Str text;
  static std::shared_ptr<BadSign> make(temper::core::Str const & text);
  temper::core::Str get_message() const override;
  temper::core::Str get_text() const;
};

struct ConfigError : public virtual DeclaredErrorsError {
  temper::core::Str setting;
  static std::shared_ptr<ConfigError> make(temper::core::Str const & setting);
  temper::core::Str get_message() const override;
  temper::core::Str get_setting() const;
};

struct Retry : public virtual DeclaredErrorsError {
  int32_t status;
  bool again;
  static std::shared_ptr<Retry> make(int32_t status, bool again);
  temper::core::Str get_message() const override;
  int32_t get_status() const;
  bool get_again() const;
};

struct Range : public virtual DeclaredErrorsError {
  int32_t low;
  double high;
  temper::core::Str secret;
  temper::core::NullableParam<temper::core::Str> note;
  static std::shared_ptr<Range> make(int32_t low, double high, temper::core::Str const & secret);
  bool get_hasSecret() const;
  temper::core::Str get_message() const override;
  int32_t get_low() const;
  double get_high() const;
  temper::core::NullableParam<temper::core::Str> get_note() const;
};

struct Wrapped : public virtual DeclaredErrorsError {
  std::shared_ptr<NotFound> inner;
  std::shared_ptr<DeclaredErrorsError> any;
  std::shared_ptr<DeclaredErrorsError> maybe;
  std::shared_ptr<std::vector<int32_t>> all;
  static std::shared_ptr<Wrapped> make(std::shared_ptr<NotFound> const & inner, std::shared_ptr<DeclaredErrorsError> const & any, std::shared_ptr<DeclaredErrorsError> const & maybe, std::shared_ptr<std::vector<int32_t>> const & all);
  temper::core::Str get_message() const override;
  std::shared_ptr<NotFound> get_inner() const;
  std::shared_ptr<DeclaredErrorsError> get_any() const;
  std::shared_ptr<DeclaredErrorsError> get_maybe() const;
  std::shared_ptr<std::vector<int32_t>> get_all() const;
};

struct SyntaxProblem : public virtual DeclaredErrorsError {};

struct Unexpected : public virtual SyntaxProblem {
  int32_t offset;
  temper::core::Str message;
  static std::shared_ptr<Unexpected> make(int32_t offset, temper::core::Str const & message);
  int32_t get_offset() const;
  temper::core::Str get_message() const override;
};

struct Labeled : public virtual DeclaredErrorsError {
  int32_t code;
  static std::shared_ptr<Labeled> make(int32_t code);
  temper::core::Str toString() const;
  temper::core::Str get_message() const override;
  int32_t get_code() const;
};

struct Keyed : public std::enable_shared_from_this<Keyed> {
  temper::core::Str key;
  static std::shared_ptr<Keyed> make(temper::core::Str const & key);
  temper::core::Expected<int32_t, std::shared_ptr<NotFound>> deep(int32_t n) const;
  temper::core::Str get_key() const;
};

struct Detailed : public virtual DeclaredErrorsError {
  int32_t data;
  temper::core::Str source;
  temper::core::Str stackTrace;
  temper::core::Str helpLink;
  static std::shared_ptr<Detailed> make(int32_t data, temper::core::Str const & source, temper::core::Str const & stackTrace, temper::core::Str const & helpLink);
  temper::core::Str getCause() const;
  temper::core::Str get_message() const override;
  int32_t get_data() const;
  temper::core::Str get_source() const;
  temper::core::Str get_stackTrace() const;
  temper::core::Str get_helpLink() const;
};

}  // namespace declared_errors

// init.cpp
#include <declared-errors/init.hpp>

#include <temper-core/pair.hpp>
#include <temper-core/base_types.hpp>
#include <temper-core/list.hpp>
#include <temper-core/module_init.hpp>
#include <temper-core/casting.hpp>
#include <temper-core/boolean.hpp>
#include <temper-core/int.hpp>
#include <temper-core/float64.hpp>
#include <temper-core/console.hpp>
#include <temper-core/string.hpp>
#include <temper-core/mapped.hpp>
#include <temper-core/map.hpp>
#include <temper-core/generator.hpp>
#include <temper-core/promise.hpp>
#include <string>

namespace declared_errors {

namespace core = temper::core;

namespace temper_globals {

static core::GlobalSlot<std::shared_ptr<core::Console::Type>> console;
static core::GlobalSlot<std::shared_ptr<core::PromiseBuilder<int32_t>>> ready;
static core::GlobalSlot<std::shared_ptr<core::PromiseBuilder<int32_t>>> later;

}  // namespace temper_globals

std::shared_ptr<NotFound> NotFound::make(core::Str const & key) {
  std::shared_ptr<NotFound> self = std::make_shared<NotFound>();
  self->key = key;
  return self;
}

core::Str NotFound::get_message() const {
  return "not found (key: " + this->key + ")";
}

core::Str NotFound::get_key() const {
  return this->key;
}

static core::Expected<int32_t, std::shared_ptr<NotFound>> lookup(core::Str const & key) {
  if (key == TEMPER_STR("a")) {
    return 1;
  }
  if (key == TEMPER_STR("b")) {
    return 2;
  }
  return core::unexpected(NotFound::make(key));
}

static core::Expected<int32_t, std::shared_ptr<NotFound>> sum(core::Str const & a, core::Str const & b) {
  auto lookupResult = declared_errors::lookup(a);
  if (!lookupResult.has_value()) {
    return core::unexpected(lookupResult.error());
  }
  int32_t x = *lookupResult;
  auto lookupResult2 = declared_errors::lookup(b);
  if (!lookupResult2.has_value()) {
    return core::unexpected(lookupResult2.error());
  }
  int32_t y = *lookupResult2;
  return core::Int::add(x, y);
}

static core::Str shown(core::Str const & a, core::Str const & b) {
  int32_t total;
  std::shared_ptr<NotFound> caught = nullptr;
  core::NullableParam<int32_t> held = nullptr;
  auto sumResult = declared_errors::sum(a, b);
  if (sumResult.has_value()) {
    held = *sumResult;
  } else {
    std::shared_ptr<NotFound> failure = sumResult.error();
    caught = failure;
  }
  if (held == nullptr) {
    std::shared_ptr<NotFound> e = caught;
    return "no " + e->key;
  } else {
    total = held.value;
  }
  return std::to_string(total);
}

core::Expected<std::shared_ptr<Lookups>, std::shared_ptr<NotFound>> Lookups::make(core::Str const & key) {
  std::shared_ptr<Lookups> self = std::make_shared<Lookups>();
  auto lookupResult = declared_errors::lookup(TEMPER_STR("a"));
  if (!lookupResult.has_value()) {
    return core::unexpected(lookupResult.error());
  }
  self->first = *lookupResult;
  auto lookupResult2 = declared_errors::lookup(key);
  if (!lookupResult2.has_value()) {
    return core::unexpected(lookupResult2.error());
  }
  self->second = *lookupResult2;
  return self;
}

int32_t Lookups::get_first() const {
  return this->first;
}

int32_t Lookups::get_second() const {
  return this->second;
}

core::Expected<std::shared_ptr<Unready>, std::shared_ptr<NotFound>> Unready::make() {
  std::shared_ptr<Unready> self = std::make_shared<Unready>();
  auto lookupResult = declared_errors::lookup(TEMPER_STR("u"));
  if (!lookupResult.has_value()) {
    return core::unexpected(lookupResult.error());
  }
  self->value = *lookupResult;
  return self;
}

int32_t Unready::get_value() const {
  return this->value;
}

static core::Str made(core::Str const & key) {
  std::shared_ptr<Lookups> l;
  std::shared_ptr<NotFound> caught = nullptr;
  std::shared_ptr<Lookups> held = nullptr;
  auto lookupsResult = Lookups::make(key);
  if (lookupsResult.has_value()) {
    held = *lookupsResult;
  } else {
    std::shared_ptr<NotFound> failure = lookupsResult.error();
    caught = failure;
  }
  if (held == nullptr) {
    std::shared_ptr<NotFound> e = caught;
    return "no " + e->key;
  } else {
    l = held;
  }
  return std::to_string(l->first) + " " + std::to_string(l->second);
}

std::shared_ptr<EmptyText> EmptyText::make() {
  std::shared_ptr<EmptyText> self = std::make_shared<EmptyText>();
  return self;
}

core::Str EmptyText::get_message() const {
  return TEMPER_STR("empty text");
}

std::shared_ptr<BadSign> BadSign::make(core::Str const & text) {
  std::shared_ptr<BadSign> self = std::make_shared<BadSign>();
  self->text = text;
  return self;
}

core::Str BadSign::get_message() const {
  return "bad sign (text: " + this->text + ")";
}

core::Str BadSign::get_text() const {
  return this->text;
}

static core::Expected<int32_t, std::shared_ptr<BadSign>> sign(core::Str const & text) {
  {
    if (text == TEMPER_STR("+")) {
      return 1;
    } else if (text == TEMPER_STR("-")) {
      return -1;
    } else {
      return core::unexpected(BadSign::make(text));
    }
  }
}

static core::Expected<int32_t, std::shared_ptr<SignError>> parseSign(core::Str const & text) {
  if (text == core::Str()) {
    return core::unexpected(EmptyText::make());
  }
  auto signResult = declared_errors::sign(text);
  if (!signResult.has_value()) {
    return core::unexpected(signResult.error());
  }
  return *signResult;
}

static core::Str describe(std::shared_ptr<SignError> const & e) {
  {
    if (dynamic_cast<EmptyText const *>(e.get()) != nullptr) {
      return TEMPER_STR("empty");
    } else if (dynamic_cast<BadSign const *>(e.get()) != nullptr) {
      return "bad sign " + core::checked_cast<BadSign>(e)->text;
    } else {
      core::panic();
    }
  }
}

static core::Expected<int32_t, std::shared_ptr<NotFound>> rethrown(std::shared_ptr<NotFound> const & p) {
  return core::unexpected(p);
}

std::shared_ptr<ConfigError> ConfigError::make(core::Str const & setting) {
  std::shared_ptr<ConfigError> self = std::make_shared<ConfigError>();
  self->setting = setting;
  return self;
}

core::Str ConfigError::get_message() const {
  return "config error (setting: " + this->setting + ")";
}

core::Str ConfigError::get_setting() const {
  return this->setting;
}

static core::Expected<int32_t, std::shared_ptr<ConfigError>> setting(core::Str const & name) {
  auto lookupResult = declared_errors::lookup(name);
  if (lookupResult.has_value()) {
    return *lookupResult;
  } else {
    std::shared_ptr<NotFound> e = lookupResult.error();
    return core::unexpected(core::with_cause(ConfigError::make(name + ": missing " + e->key), e));
  }
}

static core::Expected<Stepper, std::shared_ptr<NotFound>> stepper(core::Str const & key) {
  auto lookupResult = declared_errors::lookup(key);
  if (!lookupResult.has_value()) {
    return core::unexpected(lookupResult.error());
  }
  return [](Step f) -> int32_t { return f(10); };
}

static int32_t once(Step const & f) {
  return f(1);
}

static int32_t twice(int32_t x) {
  return core::Int::mul(x, 2);
}

static core::Str pair(core::Str const & a, core::Str const & b) {
  auto lookupResult = declared_errors::lookup(a);
  if (lookupResult.has_value()) {
    int32_t x = *lookupResult;
    int32_t y;
    auto lookupResult2 = declared_errors::lookup(b);
    if (lookupResult2.has_value()) {
      y = *lookupResult2;
    } else {
      y = 0;
    }
    return std::to_string(x) + "+" + std::to_string(y);
  } else {
    std::shared_ptr<NotFound> e = lookupResult.error();
    return "outer " + e->key;
  }
}

static core::Expected<int32_t, std::shared_ptr<core::CoreError>> parsedAt(std::shared_ptr<core::Mapped::Ordered<core::Str, core::Str>> const & m, core::Str const & key) {
  auto Result = core::Mapped::get<core::Str, core::Str>(m, key);
  if (!Result.has_value()) {
    return core::unexpected(Result.error());
  }
  core::Str text = *Result;
  auto Result2 = core::String::toInt32(text);
  if (!Result2.has_value()) {
    return core::unexpected(Result2.error());
  }
  return *Result2;
}

static core::Str parsedOr(std::shared_ptr<core::Mapped::Ordered<core::Str, core::Str>> const & m, core::Str const & key) {
  auto parsedAtResult = declared_errors::parsedAt(m, key);
  if (parsedAtResult.has_value()) {
    return std::to_string(*parsedAtResult);
  } else {
    std::shared_ptr<core::CoreError> e = parsedAtResult.error();
    return dynamic_cast<core::MissingKey const *>(e.get()) != nullptr ? TEMPER_STR("missing") : TEMPER_STR("bad");
  }
}

std::shared_ptr<Retry> Retry::make(int32_t status, bool again) {
  std::shared_ptr<Retry> self = std::make_shared<Retry>();
  self->status = status;
  self->again = again;
  return self;
}

core::Str Retry::get_message() const {
  return "retry (status: " + std::to_string(this->status) + ", again: " + core::Boolean::toString(this->again) + ")";
}

int32_t Retry::get_status() const {
  return this->status;
}

bool Retry::get_again() const {
  return this->again;
}

std::shared_ptr<Range> Range::make(int32_t low, double high, core::Str const & secret) {
  std::shared_ptr<Range> self = std::make_shared<Range>();
  self->low = low;
  self->high = high;
  self->secret = secret;
  self->note = nullptr;
  return self;
}

bool Range::get_hasSecret() const {
  return !this->secret.empty();
}

core::Str Range::get_message() const {
  return "range (low: " + std::to_string(this->low) + ", high: " + core::Float64::toString(this->high) + ", note: " + (this->note == nullptr ? TEMPER_STR("null") : this->note.value) + ")";
}

int32_t Range::get_low() const {
  return this->low;
}

double Range::get_high() const {
  return this->high;
}

core::NullableParam<core::Str> Range::get_note() const {
  return this->note;
}

std::shared_ptr<Wrapped> Wrapped::make(std::shared_ptr<NotFound> const & inner, std::shared_ptr<DeclaredErrorsError> const & any, std::shared_ptr<DeclaredErrorsError> const & maybe, std::shared_ptr<std::vector<int32_t>> const & all) {
  std::shared_ptr<Wrapped> self = std::make_shared<Wrapped>();
  self->inner = inner;
  self->any = any;
  self->maybe = maybe;
  self->all = all;
  return self;
}

core::Str Wrapped::get_message() const {
  return "wrapped (inner: NotFound, any: " + (dynamic_cast<NotFound const *>(this->any.get()) != nullptr ? TEMPER_STR("NotFound") : dynamic_cast<ConfigError const *>(this->any.get()) != nullptr ? TEMPER_STR("ConfigError") : dynamic_cast<Retry const *>(this->any.get()) != nullptr ? TEMPER_STR("Retry") : dynamic_cast<Range const *>(this->any.get()) != nullptr ? TEMPER_STR("Range") : dynamic_cast<Wrapped const *>(this->any.get()) != nullptr ? TEMPER_STR("Wrapped") : dynamic_cast<Unexpected const *>(this->any.get()) != nullptr ? TEMPER_STR("Unexpected") : dynamic_cast<Labeled const *>(this->any.get()) != nullptr ? TEMPER_STR("Labeled") : dynamic_cast<Detailed const *>(this->any.get()) != nullptr ? TEMPER_STR("Detailed") : TEMPER_STR("DeclaredErrorsError")) + ", maybe: " + (this->maybe == nullptr ? TEMPER_STR("null") : dynamic_cast<NotFound const *>(this->maybe.get()) != nullptr ? TEMPER_STR("NotFound") : dynamic_cast<ConfigError const *>(this->maybe.get()) != nullptr ? TEMPER_STR("ConfigError") : dynamic_cast<Retry const *>(this->maybe.get()) != nullptr ? TEMPER_STR("Retry") : dynamic_cast<Range const *>(this->maybe.get()) != nullptr ? TEMPER_STR("Range") : dynamic_cast<Wrapped const *>(this->maybe.get()) != nullptr ? TEMPER_STR("Wrapped") : dynamic_cast<Unexpected const *>(this->maybe.get()) != nullptr ? TEMPER_STR("Unexpected") : dynamic_cast<Labeled const *>(this->maybe.get()) != nullptr ? TEMPER_STR("Labeled") : dynamic_cast<Detailed const *>(this->maybe.get()) != nullptr ? TEMPER_STR("Detailed") : TEMPER_STR("DeclaredErrorsError")) + ", all: List)";
}

std::shared_ptr<NotFound> Wrapped::get_inner() const {
  return this->inner;
}

std::shared_ptr<DeclaredErrorsError> Wrapped::get_any() const {
  return this->any;
}

std::shared_ptr<DeclaredErrorsError> Wrapped::get_maybe() const {
  return this->maybe;
}

std::shared_ptr<std::vector<int32_t>> Wrapped::get_all() const {
  return this->all;
}

std::shared_ptr<Unexpected> Unexpected::make(int32_t offset, core::Str const & message) {
  std::shared_ptr<Unexpected> self = std::make_shared<Unexpected>();
  self->offset = offset;
  self->message = message;
  return self;
}

int32_t Unexpected::get_offset() const {
  return this->offset;
}

core::Str Unexpected::get_message() const {
  return this->message;
}

std::shared_ptr<Labeled> Labeled::make(int32_t code) {
  std::shared_ptr<Labeled> self = std::make_shared<Labeled>();
  self->code = code;
  return self;
}

core::Str Labeled::toString() const {
  return "labeled " + std::to_string(this->code);
}

core::Str Labeled::get_message() const {
  return "labeled (code: " + std::to_string(this->code) + ")";
}

int32_t Labeled::get_code() const {
  return this->code;
}

static core::Expected<core::Str, std::shared_ptr<NotFound>> joined(std::shared_ptr<std::vector<core::Str>> const & keys) {
  struct AddGroup {
    std::shared_ptr<std::vector<core::Str>> keys;
    core::Expected<core::Str, std::shared_ptr<NotFound>> add(int32_t i) const {
      if (i >= core::List::length<core::Str>(keys)) {
        return core::Str();
      }
      auto lookupResult = declared_errors::lookup(core::List::get<core::Str>(keys, i));
      if (!lookupResult.has_value()) {
        return core::unexpected(lookupResult.error());
      }
      int32_t value2 = *lookupResult;
      auto result = add(core::Int::add(i, 1));
      if (!result.has_value()) {
        return core::unexpected(result.error());
      }
      return std::to_string(value2) + *result;
    }
  };
  AddGroup const add_group = AddGroup{keys};
  std::function<core::Expected<core::Str, std::shared_ptr<NotFound>>(int32_t)> add = [=](int32_t a0) -> core::Expected<core::Str, std::shared_ptr<NotFound>> { return add_group.add(a0); };
  return add(0);
}

static core::Expected<core::Str, std::shared_ptr<NotFound>> parity(int32_t n, core::Str const & key) {
  struct EvenGroup {
    core::Str key;
    core::Expected<int32_t, std::shared_ptr<NotFound>> even(int32_t k) const {
      if (k == 0) {
        return declared_errors::lookup(key);
      } else {
        return odd(core::Int::sub(k, 1));
      }
    }
    core::Expected<int32_t, std::shared_ptr<NotFound>> odd(int32_t k2) const {
      if (k2 == 0) {
        auto lookupResult = declared_errors::lookup(key);
        if (!lookupResult.has_value()) {
          return core::unexpected(lookupResult.error());
        }
        return core::Int::neg(*lookupResult);
      } else {
        return even(core::Int::sub(k2, 1));
      }
    }
  };
  EvenGroup const even_group = EvenGroup{key};
  std::function<core::Expected<int32_t, std::shared_ptr<NotFound>>(int32_t)> even = [=](int32_t a0) -> core::Expected<int32_t, std::shared_ptr<NotFound>> { return even_group.even(a0); };
  auto Result = core::List::tryMap(core::List::make<int32_t>(n, core::Int::add(n, 1)), even);
  if (!Result.has_value()) {
    return core::unexpected(Result.error());
  }
  std::shared_ptr<std::vector<int32_t>> both = *Result;
  return std::to_string(core::List::get<int32_t>(both, 0)) + "," + std::to_string(core::List::get<int32_t>(both, 1));
}

std::shared_ptr<Keyed> Keyed::make(core::Str const & key) {
  std::shared_ptr<Keyed> self = std::make_shared<Keyed>();
  self->key = key;
  return self;
}

core::Expected<int32_t, std::shared_ptr<NotFound>> Keyed::deep(int32_t n) const {
  std::shared_ptr<Keyed const> self = shared_from_this();
  struct DownGroup {
    std::shared_ptr<Keyed const> self;
    core::Expected<int32_t, std::shared_ptr<NotFound>> down(int32_t k) const {
      if (k <= 0) {
        return declared_errors::lookup(self->key);
      } else {
        auto result = up(core::Int::sub(k, 1));
        if (!result.has_value()) {
          return core::unexpected(result.error());
        }
        return core::Int::add(*result, 1);
      }
    }
    core::Expected<int32_t, std::shared_ptr<NotFound>> up(int32_t k2) const {
      return down(core::Int::sub(k2, 1));
    }
  };
  DownGroup const down_group = DownGroup{self};
  std::function<core::Expected<int32_t, std::shared_ptr<NotFound>>(int32_t)> down = [=](int32_t a0) -> core::Expected<int32_t, std::shared_ptr<NotFound>> { return down_group.down(a0); };
  return down(n);
}

core::Str Keyed::get_key() const {
  return this->key;
}

static core::Str parityOf(core::Str const & key) {
  auto parityResult = declared_errors::parity(3, key);
  if (parityResult.has_value()) {
    return *parityResult;
  } else {
    std::shared_ptr<NotFound> e = parityResult.error();
    return "no " + e->key;
  }
}

std::shared_ptr<Detailed> Detailed::make(int32_t data, core::Str const & source, core::Str const & stackTrace, core::Str const & helpLink) {
  std::shared_ptr<Detailed> self = std::make_shared<Detailed>();
  self->data = data;
  self->source = source;
  self->stackTrace = stackTrace;
  self->helpLink = helpLink;
  return self;
}

core::Str Detailed::getCause() const {
  return this->source + ":" + std::to_string(this->data);
}

core::Str Detailed::get_message() const {
  return "detailed (data: " + std::to_string(this->data) + ", source: " + this->source + ", stackTrace: " + this->stackTrace + ", helpLink: " + this->helpLink + ")";
}

int32_t Detailed::get_data() const {
  return this->data;
}

core::Str Detailed::get_source() const {
  return this->source;
}

core::Str Detailed::get_stackTrace() const {
  return this->stackTrace;
}

core::Str Detailed::get_helpLink() const {
  return this->helpLink;
}

static core::Expected<int32_t, std::shared_ptr<Detailed>> detailed() {
  return core::unexpected(Detailed::make(4, TEMPER_STR("src"), TEMPER_STR("trace"), TEMPER_STR("help")));
}

static core::Expected<int32_t, std::shared_ptr<NotFound>> noted(core::Str const & key) {
  core::Console::log(temper_globals::console.value, "looking up " + key);
  return declared_errors::lookup(key);
}

void global_init_init() {
  core::init_once([] {
    temper_globals::console.construct();
    temper_globals::ready.construct();
    temper_globals::later.construct();
    temper_globals::console.value = core::Console::get_console();
    int32_t found;
    auto lookupResult = declared_errors::lookup(TEMPER_STR("a"));
    if (lookupResult.has_value()) {
      found = *lookupResult;
    } else {
      found = -1;
    }
    int32_t missing;
    auto lookupResult2 = declared_errors::lookup(TEMPER_STR("z"));
    if (lookupResult2.has_value()) {
      missing = *lookupResult2;
    } else {
      missing = -1;
    }
    core::Console::log(temper_globals::console.value, std::to_string(found) + " " + std::to_string(missing));
    int32_t n;
    auto lookupResult3 = declared_errors::lookup(TEMPER_STR("q"));
    if (lookupResult3.has_value()) {
      n = *lookupResult3;
    } else {
      std::shared_ptr<NotFound> e = lookupResult3.error();
      core::Console::log(temper_globals::console.value, "not found: " + e->key);
      n = 0;
    }
    int32_t m;
    auto lookupResult4 = declared_errors::lookup(TEMPER_STR("b"));
    if (lookupResult4.has_value()) {
      m = *lookupResult4;
    } else {
      m = -1;
    }
    core::Console::log(temper_globals::console.value, std::to_string(n) + " " + std::to_string(m));
    core::Console::log(temper_globals::console.value, declared_errors::shown(TEMPER_STR("a"), TEMPER_STR("b")) + " " + declared_errors::shown(TEMPER_STR("a"), TEMPER_STR("x")) + " " + declared_errors::shown(TEMPER_STR("y"), TEMPER_STR("z")));
    std::shared_ptr<Unready> subject2;
    auto unreadyResult = Unready::make();
    if (unreadyResult.has_value()) {
      subject2 = *unreadyResult;
    } else {
      std::shared_ptr<NotFound> e2 = unreadyResult.error();
      core::Console::log(temper_globals::console.value, "unready: no " + e2->key);
      subject2 = nullptr;
    }
    core::NullableParam<int32_t> subject = subject2 == nullptr ? nullptr : core::NullableParam<int32_t>(subject2->value);
    int32_t unready = subject == nullptr ? -1 : subject.value;
    core::Console::log(temper_globals::console.value, declared_errors::made(TEMPER_STR("b")) + ", " + declared_errors::made(TEMPER_STR("x")) + ", " + std::to_string(unready));
    {
      std::shared_ptr<std::vector<core::Str>> list = core::List::make<core::Str>(TEMPER_STR("+"), TEMPER_STR("-"), core::Str(), TEMPER_STR("x"));
      int32_t length = core::List::length<core::Str>(list);
      int32_t i = 0;
      while (i < length) {
        core::Str t = core::List::get<core::Str>(list, i);
        i = core::Int::add(i, 1);
        int32_t s;
        std::shared_ptr<SignError> caught = nullptr;
        core::NullableParam<int32_t> held = nullptr;
        auto parseSignResult = declared_errors::parseSign(t);
        if (parseSignResult.has_value()) {
          held = *parseSignResult;
        } else {
          std::shared_ptr<SignError> failure = parseSignResult.error();
          caught = failure;
        }
        if (held == nullptr) {
          std::shared_ptr<SignError> e3 = caught;
          core::Console::log(temper_globals::console.value, declared_errors::describe(e3));
          continue;
        } else {
          s = held.value;
        }
        core::Console::log(temper_globals::console.value, std::to_string(s));
      }
    }
    int32_t code;
    auto parseSignResult2 = declared_errors::parseSign(TEMPER_STR("?"));
    if (parseSignResult2.has_value()) {
      code = *parseSignResult2;
    } else {
      std::shared_ptr<SignError> e4 = parseSignResult2.error();
      code = dynamic_cast<EmptyText const *>(e4.get()) != nullptr ? 0 : dynamic_cast<BadSign const *>(e4.get()) != nullptr ? 9 : core::panic<int32_t>();
    }
    core::Console::log(temper_globals::console.value, std::to_string(code));
    std::shared_ptr<NotFound> kept = NotFound::make(TEMPER_STR("none"));
    int32_t v;
    auto lookupResult5 = declared_errors::lookup(TEMPER_STR("k"));
    if (lookupResult5.has_value()) {
      v = *lookupResult5;
    } else {
      std::shared_ptr<NotFound> e5 = lookupResult5.error();
      kept = e5;
      v = -1;
    }
    std::shared_ptr<std::vector<std::shared_ptr<NotFound>>> problems = core::List::make<std::shared_ptr<NotFound>>(NotFound::make(TEMPER_STR("x")), kept);
    core::Console::log(temper_globals::console.value, std::to_string(v) + " " + core::List::join(problems, TEMPER_STR(","), [](std::shared_ptr<NotFound> p) -> core::Str { return p->key; }));
    int32_t w;
    auto rethrownResult = declared_errors::rethrown(kept);
    if (rethrownResult.has_value()) {
      w = *rethrownResult;
    } else {
      std::shared_ptr<NotFound> e6 = rethrownResult.error();
      core::Console::log(temper_globals::console.value, "again " + e6->key);
      w = 0;
    }
    static_cast<void>(w);
    int32_t port;
    auto settingResult = declared_errors::setting(TEMPER_STR("port"));
    if (settingResult.has_value()) {
      port = *settingResult;
    } else {
      std::shared_ptr<ConfigError> e7 = settingResult.error();
      core::Console::log(temper_globals::console.value, e7->setting);
      port = -1;
    }
    int32_t first;
    auto settingResult2 = declared_errors::setting(TEMPER_STR("a"));
    if (settingResult2.has_value()) {
      first = *settingResult2;
    } else {
      first = -1;
    }
    core::Console::log(temper_globals::console.value, std::to_string(port) + " " + std::to_string(first));
    Stepper value2;
    auto stepperResult = declared_errors::stepper(TEMPER_STR("z"));
    if (stepperResult.has_value()) {
      value2 = *stepperResult;
    } else {
      value2 = once;
    }
    int32_t called = value2([](int32_t x) -> int32_t { return core::Int::add(x, 1); });
    Stepper value3;
    auto stepperResult2 = declared_errors::stepper(TEMPER_STR("a"));
    if (stepperResult2.has_value()) {
      value3 = *stepperResult2;
    } else {
      value3 = once;
    }
    int32_t calledOrElse = value3([](int32_t x) -> int32_t { return core::Int::add(x, 1); });
    core::Str value4;
    auto lookupResult6 = declared_errors::lookup(TEMPER_STR("z"));
    if (lookupResult6.has_value()) {
      value4 = std::to_string(*lookupResult6);
    } else {
      value4 = core::Str();
    }
    bool empty = value4.empty();
    int32_t value5;
    auto lookupResult7 = declared_errors::lookup(TEMPER_STR("z"));
    if (lookupResult7.has_value()) {
      value5 = *lookupResult7;
    } else {
      value5 = 4;
    }
    int32_t argued = twice(value5);
    int32_t value6;
    auto lookupResult8 = declared_errors::lookup(TEMPER_STR("b"));
    if (lookupResult8.has_value()) {
      value6 = *lookupResult8;
    } else {
      value6 = 0;
    }
    int32_t value7 = value6;
    int32_t value8;
    auto lookupResult9 = declared_errors::lookup(TEMPER_STR("z"));
    if (lookupResult9.has_value()) {
      value8 = *lookupResult9;
    } else {
      value8 = 5;
    }
    int32_t summed = core::Int::add(value7, value8);
    core::Str string = std::to_string(called) + " " + std::to_string(calledOrElse) + " " + core::Boolean::toString(empty) + " " + std::to_string(argued) + " " + std::to_string(summed) + " <";
    core::Str value9;
    auto lookupResult10 = declared_errors::lookup(TEMPER_STR("z"));
    if (lookupResult10.has_value()) {
      value9 = std::to_string(*lookupResult10);
    } else {
      std::shared_ptr<NotFound> e8 = lookupResult10.error();
      value9 = e8->key;
    }
    core::Console::log(temper_globals::console.value, string + value9 + ">");
    core::Console::log(temper_globals::console.value, declared_errors::pair(TEMPER_STR("a"), TEMPER_STR("z")) + " " + declared_errors::pair(TEMPER_STR("z"), TEMPER_STR("a")));
    int32_t total = 0;
    {
      std::shared_ptr<std::vector<core::Str>> list2 = core::List::make<core::Str>(TEMPER_STR("a"), TEMPER_STR("b"), TEMPER_STR("c"), TEMPER_STR("a"));
      int32_t length2 = core::List::length<core::Str>(list2);
      int32_t i2 = 0;
      while (i2 < length2) {
        core::Str k = core::List::get<core::Str>(list2, i2);
        i2 = core::Int::add(i2, 1);
        int32_t int32 = total;
        int32_t t2;
        core::NullableParam<int32_t> held2 = nullptr;
        auto lookupResult11 = declared_errors::lookup(k);
        if (lookupResult11.has_value()) {
          held2 = *lookupResult11;
        }
        if (held2 == nullptr) {
          break;
        } else {
          t2 = held2.value;
        }
        total = core::Int::add(int32, t2);
      }
    }
    core::Console::log(temper_globals::console.value, std::to_string(total));
    std::shared_ptr<core::Mapped::Ordered<core::Str, core::Str>> digits = core::Map::make<core::Str, core::Str>(core::List::make<std::shared_ptr<core::Pair<core::Str, core::Str>>>(core::PairFactory::make<core::Str, core::Str>(TEMPER_STR("a"), TEMPER_STR("12")), core::PairFactory::make<core::Str, core::Str>(TEMPER_STR("b"), TEMPER_STR("x"))));
    core::Str value10 = declared_errors::parsedOr(digits, TEMPER_STR("a"));
    core::Str value11 = declared_errors::parsedOr(digits, TEMPER_STR("b"));
    core::Console::log(temper_globals::console.value, value10 + " " + value11 + " " + declared_errors::parsedOr(digits, TEMPER_STR("c")));
    core::Console::log(temper_globals::console.value, Retry::make(503, true)->get_message());
    std::shared_ptr<Range> range = Range::make(1, 3.0, TEMPER_STR("s"));
    core::Console::log(temper_globals::console.value, range->get_message() + ", secret " + core::Boolean::toString(range->get_hasSecret()));
    std::shared_ptr<Wrapped> wrapped = Wrapped::make(NotFound::make(TEMPER_STR("z")), core::to_base<DeclaredErrorsError>(Retry::make(1, false)), core::to_base<DeclaredErrorsError>(NotFound::make(TEMPER_STR("y"))), core::List::make<int32_t>(1));
    core::Str value12 = wrapped->get_message();
    core::Console::log(temper_globals::console.value, value12 + ", of " + wrapped->inner->key + " " + std::to_string(core::List::length<int32_t>(wrapped->all)));
    std::shared_ptr<Unexpected> unexpected = Unexpected::make(4, TEMPER_STR("unexpected `)`"));
    std::shared_ptr<DeclaredErrorsError> problem = core::to_base<DeclaredErrorsError>(unexpected);
    std::shared_ptr<core::Failure> anyError = core::to_base<core::Failure>(unexpected);
    core::Str value13 = problem->get_message();
    core::Console::log(temper_globals::console.value, unexpected->message + " at " + std::to_string(unexpected->offset) + "; " + value13 + "; " + anyError->get_message());
    std::shared_ptr<Labeled> labeled = Labeled::make(7);
    std::shared_ptr<DeclaredErrorsError> labeledError = core::to_base<DeclaredErrorsError>(labeled);
    core::Str value14 = labeled->get_message();
    core::Console::log(temper_globals::console.value, value14 + "; " + labeledError->get_message() + "; " + labeled->toString() + "; " + labeled->toString());
    core::Str value15;
    auto joinedResult = declared_errors::joined(core::List::make<core::Str>(TEMPER_STR("a"), TEMPER_STR("b"), TEMPER_STR("a")));
    if (joinedResult.has_value()) {
      value15 = *joinedResult;
    } else {
      value15 = TEMPER_STR("?");
    }
    core::Str value16 = value15;
    core::Str value17;
    auto joinedResult2 = declared_errors::joined(core::List::make<core::Str>(TEMPER_STR("a"), TEMPER_STR("q")));
    if (joinedResult2.has_value()) {
      value17 = *joinedResult2;
    } else {
      std::shared_ptr<NotFound> e9 = joinedResult2.error();
      value17 = "no " + e9->key;
    }
    core::Console::log(temper_globals::console.value, value16 + " " + value17);
    core::Str value18 = declared_errors::parityOf(TEMPER_STR("b"));
    core::Str string2 = value18 + " " + declared_errors::parityOf(TEMPER_STR("p")) + " ";
    core::Str value19 = string2;
    int32_t value20;
    auto deepResult = Keyed::make(TEMPER_STR("a"))->deep(4);
    if (deepResult.has_value()) {
      value20 = *deepResult;
    } else {
      value20 = -1;
    }
    core::Str value = value19 + std::to_string(value20) + " ";
    core::Str value21 = value;
    int32_t value22;
    auto deepResult2 = Keyed::make(TEMPER_STR("k"))->deep(4);
    if (deepResult2.has_value()) {
      value22 = *deepResult2;
    } else {
      value22 = -1;
    }
    core::Console::log(temper_globals::console.value, value21 + std::to_string(value22));
    int32_t details;
    auto detailedResult = detailed();
    if (detailedResult.has_value()) {
      details = *detailedResult;
    } else {
      std::shared_ptr<Detailed> e10 = detailedResult.error();
      core::Console::log(temper_globals::console.value, std::to_string(e10->data) + " " + e10->source + " " + e10->stackTrace + " " + e10->helpLink + " " + e10->getCause());
      details = 0;
    }
    static_cast<void>(details);
    auto notedResult = declared_errors::noted(TEMPER_STR("z"));
    auto notedResult2 = declared_errors::noted(TEMPER_STR("a"));
    if (!notedResult2.has_value()) {
      std::shared_ptr<NotFound> e11 = notedResult2.error();
      core::Console::log(temper_globals::console.value, "missing " + e11->key);
    }
    auto notedResult3 = declared_errors::noted(TEMPER_STR("y"));
    if (!notedResult3.has_value()) {
      std::shared_ptr<NotFound> e12 = notedResult3.error();
      core::Console::log(temper_globals::console.value, "missing " + e12->key);
    }
    temper_globals::ready.value = core::PromiseBuilderNs::make<int32_t>();
    temper_globals::later.value = core::PromiseBuilderNs::make<int32_t>();
    auto fn4 = []() -> std::shared_ptr<core::SafeGenerator<std::shared_ptr<core::Empty>>> {
      std::shared_ptr<int32_t> caseIndex = std::make_shared<int32_t>(0);
      std::shared_ptr<int32_t> before = std::make_shared<int32_t>(0);
      std::shared_ptr<int32_t> r = std::make_shared<int32_t>(0);
      std::shared_ptr<int32_t> m2 = std::make_shared<int32_t>(0);
      std::shared_ptr<int32_t> c = std::make_shared<int32_t>(0);
      std::shared_ptr<int32_t> around = std::make_shared<int32_t>(0);
      std::shared_ptr<int32_t> a = std::make_shared<int32_t>(0);
      std::shared_ptr<int32_t> waited = std::make_shared<int32_t>(0);
      std::shared_ptr<std::shared_ptr<core::Promise<int32_t>>> awaited = std::make_shared<std::shared_ptr<core::Promise<int32_t>>>(nullptr);
      std::shared_ptr<std::shared_ptr<core::Failure>> e14 = std::make_shared<std::shared_ptr<core::Failure>>(nullptr);
      std::shared_ptr<std::shared_ptr<core::Promise<int32_t>>> awaited2 = std::make_shared<std::shared_ptr<core::Promise<int32_t>>>(nullptr);
      std::shared_ptr<std::shared_ptr<NotFound>> e15 = std::make_shared<std::shared_ptr<NotFound>>(nullptr);
      std::shared_ptr<std::shared_ptr<core::Promise<int32_t>>> awaited3 = std::make_shared<std::shared_ptr<core::Promise<int32_t>>>(nullptr);
      auto convertedCoroutine = [=](std::shared_ptr<core::SafeGenerator<std::shared_ptr<core::Empty>>> generator) -> std::shared_ptr<core::GeneratorResult<std::shared_ptr<core::Empty>>> {
        while (true) {
          int32_t caseIndexLocal = (*caseIndex);
          *caseIndex = -1;
          switch (caseIndexLocal) {
            case 0: {
              auto lookupResult12 = declared_errors::lookup(TEMPER_STR("x"));
              if (lookupResult12.has_value()) {
                *before = *lookupResult12;
              } else {
                *before = -2;
              }
              auto notedResult4 = declared_errors::noted(TEMPER_STR("w"));
              *caseIndex = 3;
              break;
            }
            case 1:
              *r = -3;
              *caseIndex = 2;
              break;
            case 2: {
              auto lookupResult13 = declared_errors::lookup(TEMPER_STR("v"));
              if (lookupResult13.has_value()) {
                *m2 = *lookupResult13;
              } else {
                *m2 = -2;
              }
              auto lookupResult14 = declared_errors::lookup(TEMPER_STR("u"));
              if (lookupResult14.has_value()) {
                *c = *lookupResult14;
              } else {
                std::shared_ptr<NotFound> e3 = lookupResult14.error();
                core::Console::log(temper_globals::console.value, "async missing " + e3->key);
                *c = -1;
              }
              auto notedResult5 = declared_errors::noted(TEMPER_STR("t"));
              auto notedResult6 = declared_errors::noted(TEMPER_STR("s"));
              if (!notedResult6.has_value()) {
                std::shared_ptr<NotFound> e13 = notedResult6.error();
                core::Console::log(temper_globals::console.value, "async missing " + e13->key);
              }
              core::Console::log(temper_globals::console.value, "async " + std::to_string((*before)) + " " + std::to_string((*r)) + " " + std::to_string((*m2)) + " " + std::to_string((*c)));
              *caseIndex = 7;
              break;
            }
            case 3:
              *awaited = core::getpromise(temper_globals::ready.value);
              *caseIndex = 4;
              core::awake_upon((*awaited), generator);
              return core::ValueResult<std::shared_ptr<core::Empty>>::make(core::empty());
            case 4: {
              auto Result = core::get_promise_result_sync((*awaited));
              if (Result.has_value()) {
                *r = *Result;
              } else {
                *caseIndex = 1;
                continue;
              }
              *caseIndex = 2;
              break;
            }
            case 5:
              {
                if (dynamic_cast<NotFound const *>((*e14).get()) != nullptr) {
                  core::Console::log(temper_globals::console.value, "around missing " + core::checked_cast<NotFound>((*e14))->key);
                } else {
                  core::Console::log(temper_globals::console.value, TEMPER_STR("around other"));
                }
              }
              *around = -1;
              *caseIndex = 6;
              break;
            case 6: {
              auto lookupResult15 = declared_errors::lookup(TEMPER_STR("q"));
              if (lookupResult15.has_value()) {
                *waited = *lookupResult15;
              } else {
                std::shared_ptr<NotFound> failure = lookupResult15.error();
                *e15 = failure;
                *caseIndex = 9;
                continue;
              }
              *caseIndex = 10;
              break;
            }
            case 7:
              *awaited2 = core::getpromise(temper_globals::ready.value);
              *caseIndex = 8;
              core::awake_upon((*awaited2), generator);
              return core::ValueResult<std::shared_ptr<core::Empty>>::make(core::empty());
            case 8: {
              auto result = [&]() -> core::Expected<void, std::shared_ptr<core::Failure>> {
                auto Result2 = core::get_promise_result_sync((*awaited2));
                if (!Result2.has_value()) {
                  return core::unexpected(Result2.error());
                }
                *a = *Result2;
                auto lookupResult16 = declared_errors::lookup("r" + std::to_string((*a)));
                if (!lookupResult16.has_value()) {
                  return core::unexpected(lookupResult16.error());
                }
                *around = *lookupResult16;
                return {};
              }();
              if (!result.has_value()) {
                std::shared_ptr<core::Failure> failure = result.error();
                *e14 = failure;
                *caseIndex = 5;
                continue;
              }
              *caseIndex = 6;
              break;
            }
            case 9:
              core::Console::log(temper_globals::console.value, "waiting, missing " + (*e15)->key);
              *caseIndex = 12;
              break;
            case 10:
              core::Console::log(temper_globals::console.value, "async " + std::to_string((*around)) + " " + std::to_string((*waited)));
              return core::doneResult();
            case 11:
              *waited = -9;
              *caseIndex = 10;
              break;
            case 12:
              *awaited3 = core::getpromise(temper_globals::later.value);
              *caseIndex = 13;
              core::awake_upon((*awaited3), generator);
              return core::ValueResult<std::shared_ptr<core::Empty>>::make(core::empty());
            case 13: {
              auto Result3 = core::get_promise_result_sync((*awaited3));
              if (Result3.has_value()) {
                *waited = *Result3;
              } else {
                *caseIndex = 11;
                continue;
              }
              *caseIndex = 10;
              break;
            }
            default:
              return core::doneResult();
          }
        }
      };
      return core::safe_adapt_generator_fn<std::shared_ptr<core::Empty>>(convertedCoroutine);
    };
    core::async_run(fn4);
    core::complete(temper_globals::ready.value, 5);
    core::complete(temper_globals::later.value, 7);
  });
}

}  // namespace declared_errors
