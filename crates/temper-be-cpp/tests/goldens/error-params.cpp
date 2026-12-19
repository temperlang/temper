// init.hpp
#pragma once

#include <temper-core/str.hpp>
#include <temper-core/expected.hpp>
#include <temper-core/failure.hpp>
#include <cstdint>
#include <functional>
#include <memory>
#include <std/regex.hpp>

namespace error_params {

// Runs the module's top level, once. Exported functions, constructors,
// static functions, and accessors run it first, so calling it is
// optional.
void global_init_init();

struct ErrorParamsError;
struct Missing;
struct Unknown;
template <class E>
struct Holder;

template <class E>
using Step = std::function<temper::core::Expected<int32_t, E>(int32_t x)>;
using PlainStep = std::function<int32_t(int32_t x)>;

struct ErrorParamsError : public virtual temper::core::Failure {};

struct Missing : public virtual ErrorParamsError {
  temper::core::Str key;
  static std::shared_ptr<Missing> make(temper::core::Str const & key);
  temper::core::Str get_message() const override;
  temper::core::Str get_key() const;
};

struct Unknown : public virtual ErrorParamsError {
  temper::core::Str word;
  static std::shared_ptr<Unknown> make(temper::core::Str const & word);
  temper::core::Str get_message() const override;
  temper::core::Str get_word() const;
};

template <class E>
struct Holder : public std::enable_shared_from_this<Holder<E>> {
  int32_t n;
  static temper::core::Expected<std::shared_ptr<Holder<E>>, E> make(std::function<temper::core::Expected<int32_t, E>(temper::core::Str)> const & f, temper::core::Str const & key);
  int32_t get_n() const;
};

template <class E>
temper::core::Expected<std::shared_ptr<Holder<E>>, E> Holder<E>::make(std::function<temper::core::Expected<int32_t, E>(temper::core::Str)> const & f, temper::core::Str const & key) {
  std::shared_ptr<Holder<E>> self = std::make_shared<Holder<E>>();
  auto result = f(key);
  if (!result.has_value()) {
    return temper::core::unexpected(result.error());
  }
  self->n = *result;
  return self;
}

template <class E>
int32_t Holder<E>::get_n() const {
  return this->n;
}

}  // namespace error_params

// init.cpp
#include <error-params/init.hpp>

#include <temper-core/nullable_param.hpp>
#include <temper-core/pair.hpp>
#include <temper-core/base_types.hpp>
#include <temper-core/list.hpp>
#include <temper-core/module_init.hpp>
#include <temper-core/casting.hpp>
#include <temper-core/int.hpp>
#include <temper-core/console.hpp>
#include <temper-core/string.hpp>
#include <temper-core/list_builder.hpp>
#include <temper-core/mapped.hpp>
#include <temper-core/map.hpp>
#include <string>
#include <vector>

namespace error_params {

namespace core = temper::core;

namespace temper_globals {

static core::GlobalSlot<std::shared_ptr<core::Console::Type>> console;
static core::GlobalSlot<std::shared_ptr<std::vector<core::Str>>> ks;
static core::GlobalSlot<std::shared_ptr<core::Mapped::Ordered<core::Str, int32_t>>> m;

}  // namespace temper_globals

std::shared_ptr<Missing> Missing::make(core::Str const & key) {
  std::shared_ptr<Missing> self = std::make_shared<Missing>();
  self->key = key;
  return self;
}

core::Str Missing::get_message() const {
  return "missing (key: " + this->key + ")";
}

core::Str Missing::get_key() const {
  return this->key;
}

static core::Expected<int32_t, std::shared_ptr<Missing>> find(core::Str const & key) {
  if (key == TEMPER_STR("one")) {
    return 1;
  }
  if (key == TEMPER_STR("two")) {
    return 2;
  }
  return core::unexpected(Missing::make(key));
}

template <class T, class R, class E>
static core::Expected<std::shared_ptr<std::vector<R>>, E> mapAll(std::shared_ptr<std::vector<T>> const & xs, std::function<core::Expected<R, E>(T)> const & f) {
  std::shared_ptr<std::vector<R>> out = core::ListBuilder::make<R>();
  {
    int32_t length = core::List::length<T>(xs);
    int32_t i = 0;
    while (i < length) {
      T x = core::List::get<T>(xs, i);
      i = core::Int::add(i, 1);
      auto result = f(x);
      if (!result.has_value()) {
        return core::unexpected(result.error());
      }
      core::ListBuilder::add<R>(out, *result);
    }
  }
  return core::List::toList<R>(out);
}

static core::Expected<std::shared_ptr<std::vector<int32_t>>, std::shared_ptr<Missing>> found(std::shared_ptr<std::vector<core::Str>> const & keys) {
  return error_params::mapAll<core::Str, int32_t, std::shared_ptr<Missing>>(keys, [](core::Str k) -> core::Expected<int32_t, std::shared_ptr<Missing>> { return error_params::find(k); });
}

static core::Str shown(std::shared_ptr<std::vector<core::Str>> const & keys) {
  std::shared_ptr<std::vector<int32_t>> ns;
  std::shared_ptr<Missing> caught = nullptr;
  std::shared_ptr<std::vector<int32_t>> held = nullptr;
  auto foundResult = error_params::found(keys);
  if (foundResult.has_value()) {
    held = *foundResult;
  } else {
    std::shared_ptr<Missing> failure = foundResult.error();
    caught = failure;
  }
  if (held == nullptr) {
    std::shared_ptr<Missing> e = caught;
    return "missing " + e->key;
  } else {
    ns = held;
  }
  return core::List::join(ns, TEMPER_STR(","), [](int32_t n) -> core::Str { return std::to_string(n); });
}

static core::Expected<int32_t, std::shared_ptr<Missing>> applied(std::function<core::Expected<int32_t, std::shared_ptr<Missing>>(int32_t)> const & f, int32_t n) {
  return f(n);
}

template <class E>
static core::Expected<int32_t, E> both(std::function<core::Expected<int32_t, E>(core::Str)> const & a, std::function<core::Expected<int32_t, E>(core::Str)> const & b, core::Str const & key) {
  auto result = a(key);
  if (!result.has_value()) {
    return core::unexpected(result.error());
  }
  int32_t int32 = *result;
  auto result2 = b(key);
  if (!result2.has_value()) {
    return core::unexpected(result2.error());
  }
  return core::Int::add(int32, *result2);
}

std::shared_ptr<Unknown> Unknown::make(core::Str const & word) {
  std::shared_ptr<Unknown> self = std::make_shared<Unknown>();
  self->word = word;
  return self;
}

core::Str Unknown::get_message() const {
  return "unknown (word: " + this->word + ")";
}

core::Str Unknown::get_word() const {
  return this->word;
}

static core::Expected<int32_t, std::shared_ptr<Unknown>> word(core::Str const & key) {
  if (key == TEMPER_STR("ten")) {
    return 10;
  }
  return core::unexpected(Unknown::make(key));
}

static core::Str either(core::Str const & key) {
  int32_t n;
  std::shared_ptr<ErrorParamsError> caught = nullptr;
  core::NullableParam<int32_t> held = nullptr;
  auto fn = [](core::Str item) -> core::Expected<int32_t, std::shared_ptr<ErrorParamsError>> {
    auto findResult = error_params::find(item);
    if (!findResult.has_value()) {
      return core::unexpected(findResult.error());
    }
    return *findResult;
  };
  auto fn2 = [](core::Str item2) -> core::Expected<int32_t, std::shared_ptr<ErrorParamsError>> {
    auto wordResult = error_params::word(item2);
    if (!wordResult.has_value()) {
      return core::unexpected(wordResult.error());
    }
    return *wordResult;
  };
  auto bothResult = error_params::both<std::shared_ptr<ErrorParamsError>>(fn, fn2, key);
  if (bothResult.has_value()) {
    held = *bothResult;
  } else {
    std::shared_ptr<ErrorParamsError> failure = bothResult.error();
    caught = failure;
  }
  if (held == nullptr) {
    std::shared_ptr<ErrorParamsError> e = caught;
    return dynamic_cast<Missing const *>(e.get()) != nullptr ? core::Str("no " + core::checked_cast<Missing>(e)->key) : dynamic_cast<Unknown const *>(e.get()) != nullptr ? core::Str("unknown " + core::checked_cast<Unknown>(e)->word) : core::panic<core::Str>();
  } else {
    n = held.value;
  }
  return std::to_string(n);
}

static core::Expected<core::Str, std::shared_ptr<Missing>> parts(std::shared_ptr<std::vector<core::Str>> const & keys) {
  auto fn = [](core::Str k) -> core::Expected<bool, std::shared_ptr<Missing>> {
    auto findResult = error_params::find(k);
    if (!findResult.has_value()) {
      return core::unexpected(findResult.error());
    }
    return *findResult > 1;
  };
  auto Result = core::List::tryFilter(keys, fn);
  if (!Result.has_value()) {
    return core::unexpected(Result.error());
  }
  std::shared_ptr<std::vector<core::Str>> found = *Result;
  auto fn2 = [](int32_t n, core::Str k2) -> core::Expected<int32_t, std::shared_ptr<Missing>> {
    auto findResult2 = error_params::find(k2);
    if (!findResult2.has_value()) {
      return core::unexpected(findResult2.error());
    }
    return core::Int::add(n, *findResult2);
  };
  auto Result2 = core::List::tryReduceFrom(keys, 0, fn2);
  if (!Result2.has_value()) {
    return core::unexpected(Result2.error());
  }
  int32_t total = *Result2;
  core::Str listedJoin = core::List::join(found, TEMPER_STR(","), [](core::Str k3) -> core::Str { return k3; });
  auto fn4 = [](core::Str k4) -> core::Expected<core::Str, std::shared_ptr<Missing>> {
    auto findResult3 = error_params::find(k4);
    if (!findResult3.has_value()) {
      return core::unexpected(findResult3.error());
    }
    return std::to_string(*findResult3);
  };
  auto Result3 = core::List::tryJoin(keys, TEMPER_STR("+"), fn4);
  if (!Result3.has_value()) {
    return core::unexpected(Result3.error());
  }
  return listedJoin + " " + std::to_string(total) + " " + *Result3;
}

static core::Expected<core::Str, std::shared_ptr<Missing>> reduced() {
  auto fn = [](core::Str a, core::Str b) -> core::Expected<core::Str, std::shared_ptr<Missing>> {
    auto findResult = error_params::find(b);
    if (!findResult.has_value()) {
      return core::unexpected(findResult.error());
    }
    if (*findResult > 0) {
      return a + b;
    } else {
      return a;
    }
  };
  return core::List::tryReduce(temper_globals::ks.value, fn);
}

static core::Expected<std::shared_ptr<std::vector<core::Str>>, std::shared_ptr<Missing>> sortedByKey() {
  auto fn = [](core::Str a, core::Str b) -> core::Expected<int32_t, std::shared_ptr<Missing>> {
    auto findResult = error_params::find(a);
    if (!findResult.has_value()) {
      return core::unexpected(findResult.error());
    }
    int32_t int32 = *findResult;
    auto findResult2 = error_params::find(b);
    if (!findResult2.has_value()) {
      return core::unexpected(findResult2.error());
    }
    return core::Int::sub(int32, *findResult2);
  };
  return core::List::trySorted(temper_globals::ks.value, fn);
}

static core::Expected<void, std::shared_ptr<Missing>> sortedHere() {
  std::shared_ptr<std::vector<core::Str>> b = core::ListBuilder::make<core::Str>();
  core::ListBuilder::addAll<core::Str>(b, temper_globals::ks.value);
  auto fn = [](core::Str x, core::Str y) -> core::Expected<int32_t, std::shared_ptr<Missing>> {
    auto findResult = error_params::find(y);
    if (!findResult.has_value()) {
      return core::unexpected(findResult.error());
    }
    int32_t int32 = *findResult;
    auto findResult2 = error_params::find(x);
    if (!findResult2.has_value()) {
      return core::unexpected(findResult2.error());
    }
    return core::Int::sub(int32, *findResult2);
  };
  auto Result = core::ListBuilder::trySort(b, fn);
  if (!Result.has_value()) {
    return core::unexpected(Result.error());
  }
  return {};
}

static core::Expected<void, std::shared_ptr<Missing>> each() {
  {
    int32_t length = core::List::length<core::Str>(temper_globals::ks.value);
    int32_t i = 0;
    while (i < length) {
      core::Str k = core::List::get<core::Str>(temper_globals::ks.value, i);
      i = core::Int::add(i, 1);
      auto findResult = error_params::find(k);
      if (!findResult.has_value()) {
        return core::unexpected(findResult.error());
      }
      core::Console::log(temper_globals::console.value, "each " + std::to_string(*findResult));
    }
  }
  return {};
}

static core::Expected<void, std::shared_ptr<Missing>> codes() {
  {
    core::Str string = TEMPER_STR("ox");
    int32_t i = core::String::begin();
    while (core::String::hasIndex(string, i)) {
      int32_t c = core::String::get(string, i);
      i = core::String::next(string, i);
      auto findResult = error_params::find(c == 111 ? TEMPER_STR("one") : TEMPER_STR("six"));
      if (!findResult.has_value()) {
        return core::unexpected(findResult.error());
      }
      core::Console::log(temper_globals::console.value, "code " + std::to_string(*findResult));
    }
  }
  return {};
}

static core::Expected<void, std::shared_ptr<Missing>> entries() {
  core::Mapped::forEach(temper_globals::m.value, [](core::Str k, int32_t v) -> void { core::Console::log(temper_globals::console.value, "entry " + k + " " + std::to_string(v)); });
  auto fn2 = [](core::Str k2, int32_t v2) -> core::Expected<void, std::shared_ptr<Missing>> {
    auto findResult = error_params::find(k2);
    if (!findResult.has_value()) {
      return core::unexpected(findResult.error());
    }
    core::Console::log(temper_globals::console.value, "entry " + std::to_string(*findResult) + " " + std::to_string(v2));
    return {};
  };
  auto Result = core::Mapped::tryForEach(temper_globals::m.value, fn2);
  if (!Result.has_value()) {
    return core::unexpected(Result.error());
  }
  return {};
}

static core::Expected<std::shared_ptr<std::vector<int32_t>>, std::shared_ptr<Missing>> listed() {
  auto fn = [](core::Str k, int32_t v) -> core::Expected<int32_t, std::shared_ptr<Missing>> {
    auto findResult = error_params::find(k);
    if (!findResult.has_value()) {
      return core::unexpected(findResult.error());
    }
    return core::Int::add(*findResult, v);
  };
  return core::Mapped::tryToListWith(temper_globals::m.value, fn);
}

static core::Expected<std::shared_ptr<std::vector<int32_t>>, std::shared_ptr<Missing>> built() {
  auto fn = [](core::Str k, int32_t v) -> core::Expected<int32_t, std::shared_ptr<Missing>> {
    auto findResult = error_params::find(k);
    if (!findResult.has_value()) {
      return core::unexpected(findResult.error());
    }
    return core::Int::add(*findResult, v);
  };
  auto Result = core::Mapped::tryToListWith(temper_globals::m.value, fn);
  if (!Result.has_value()) {
    return core::unexpected(Result.error());
  }
  return core::List::toListBuilder<int32_t>(*Result);
}

static core::Expected<std::shared_ptr<Holder<std::shared_ptr<Missing>>>, std::shared_ptr<Missing>> holding(core::Str const & key) {
  return Holder<std::shared_ptr<Missing>>::make(find, key);
}

template <class T, class E>
static core::Expected<std::shared_ptr<std::vector<T>>, E> mapTwice(std::shared_ptr<std::vector<T>> const & xs, std::function<core::Expected<T, E>(T)> const & f) {
  auto mapAllResult = error_params::mapAll<T, T, E>(xs, f);
  if (!mapAllResult.has_value()) {
    return core::unexpected(mapAllResult.error());
  }
  std::shared_ptr<std::vector<T>> once = *mapAllResult;
  return core::List::tryMap(once, f);
}

static core::Expected<int32_t, std::shared_ptr<Missing>> upToTwo(int32_t n) {
  if (n > 2) {
    return core::unexpected(Missing::make(std::to_string(n)));
  }
  return core::Int::add(n, 1);
}

template <class E>
static core::Expected<int32_t, E> runSteps(std::shared_ptr<std::vector<Step<E>>> const & steps, int32_t x) {
  int32_t t = 0;
  {
    int32_t length = core::List::length<Step<E>>(steps);
    int32_t i = 0;
    while (i < length) {
      Step<E> s = core::List::get<Step<E>>(steps, i);
      i = core::Int::add(i, 1);
      auto result = s(x);
      if (!result.has_value()) {
        return core::unexpected(result.error());
      }
      t = core::Int::add(t, *result);
    }
  }
  return t;
}

template <class E>
static void addStep(std::shared_ptr<std::vector<Step<E>>> const & steps, Step<E> const & f) {
  core::ListBuilder::add<Step<E>>(steps, f);
}

static int32_t applyPlain(PlainStep const & f, int32_t x) {
  return f(x);
}

static int32_t plusOne(int32_t n) {
  return core::Int::add(n, 1);
}

static core::Expected<core::Str, std::shared_ptr<Missing>> keyed(core::Str const & text) {
  std::shared_ptr<temper_std::Regex> regex = temper_std::Regex::make(core::to_base<temper_std::RegexNode>(temper_std::Repeat::make(core::to_base<temper_std::RegexNode>(temper_std::CodeSet::make(core::List::make<std::shared_ptr<temper_std::CodePart>>(core::to_base<temper_std::CodePart>(temper_std::CodeRange::make(97, 122))), false)), 1, nullptr, false)));
  auto fn = [](std::shared_ptr<temper_std::Match> m) -> core::Expected<core::Str, std::shared_ptr<Missing>> {
    core::Console::log(temper_globals::console.value, "seen " + m->full->value);
    auto findResult = error_params::find(m->full->value);
    if (!findResult.has_value()) {
      return core::unexpected(findResult.error());
    }
    return std::to_string(*findResult);
  };
  return regex->replace<std::shared_ptr<Missing>>(text, fn);
}

static core::Str bracketed(std::shared_ptr<temper_std::Match> const & m) {
  return "<" + m->full->value + ">";
}

void global_init_init() {
  core::init_once([] {
    temper_globals::console.construct();
    temper_globals::ks.construct();
    temper_globals::m.construct();
    temper_std::global_init_regex();
    temper_globals::console.value = core::Console::get_console();
    std::shared_ptr<std::vector<int32_t>> doubled = *error_params::mapAll<int32_t, int32_t, core::Never>(core::List::make<int32_t>(1, 2, 3), [](int32_t n) -> core::Expected<int32_t, core::Never> { return core::Int::mul(n, 2); });
    std::function<core::Expected<int32_t, core::Never>(int32_t)> safe = [](int32_t n) -> core::Expected<int32_t, core::Never> { return core::Int::add(n, 1); };
    core::Str listedJoin = core::List::join(doubled, TEMPER_STR(","), [](int32_t n) -> core::Str { return std::to_string(n); });
    core::Console::log(temper_globals::console.value, listedJoin + " " + std::to_string(*safe(1)));
    std::shared_ptr<std::vector<int32_t>> named;
    auto mapAllResult = error_params::mapAll<core::Str, int32_t, std::shared_ptr<Missing>>(core::List::make<core::Str>(TEMPER_STR("two"), TEMPER_STR("one")), find);
    if (mapAllResult.has_value()) {
      named = *mapAllResult;
    } else {
      named = core::List::make<int32_t>();
    }
    core::Str value2 = error_params::shown(core::List::make<core::Str>(TEMPER_STR("one"), TEMPER_STR("two")));
    core::Str value3 = error_params::shown(core::List::make<core::Str>(TEMPER_STR("one"), TEMPER_STR("six"), TEMPER_STR("ten")));
    core::Console::log(temper_globals::console.value, value2 + " " + value3 + " " + std::to_string(core::List::length<int32_t>(named)));
    int32_t six;
    auto appliedResult = error_params::applied([](int32_t n) -> core::Expected<int32_t, std::shared_ptr<Missing>> { return core::Int::mul(n, 3); }, 2);
    if (appliedResult.has_value()) {
      six = *appliedResult;
    } else {
      six = -1;
    }
    core::Console::log(temper_globals::console.value, std::to_string(six));
    int32_t twelve;
    auto bothResult = error_params::both<std::shared_ptr<Missing>>(find, [](core::Str) -> core::Expected<int32_t, std::shared_ptr<Missing>> { return 10; }, TEMPER_STR("two"));
    if (bothResult.has_value()) {
      twelve = *bothResult;
    } else {
      twelve = -1;
    }
    int32_t lost;
    auto bothResult2 = error_params::both<std::shared_ptr<Missing>>(find, find, TEMPER_STR("six"));
    if (bothResult2.has_value()) {
      lost = *bothResult2;
    } else {
      std::shared_ptr<Missing> e = bothResult2.error();
      core::Console::log(temper_globals::console.value, "lost " + e->key);
      lost = -1;
    }
    core::Console::log(temper_globals::console.value, std::to_string(twelve) + " " + std::to_string(lost));
    core::Str value4 = error_params::either(TEMPER_STR("one"));
    core::Console::log(temper_globals::console.value, value4 + " " + error_params::either(TEMPER_STR("ten")));
    core::Str value5;
    auto partsResult = error_params::parts(core::List::make<core::Str>(TEMPER_STR("one"), TEMPER_STR("two")));
    if (partsResult.has_value()) {
      value5 = *partsResult;
    } else {
      value5 = TEMPER_STR("?");
    }
    core::Console::log(temper_globals::console.value, value5);
    core::Str value6;
    auto partsResult2 = error_params::parts(core::List::make<core::Str>(TEMPER_STR("one"), TEMPER_STR("six")));
    if (partsResult2.has_value()) {
      value6 = *partsResult2;
    } else {
      std::shared_ptr<Missing> e2 = partsResult2.error();
      value6 = "missing " + e2->key;
    }
    core::Console::log(temper_globals::console.value, value6);
    core::Console::log(temper_globals::console.value, core::List::join(core::List::sorted(core::List::make<int32_t>(3, 1, 2), [](int32_t a, int32_t b) -> int32_t { return core::Int::sub(a, b); }), TEMPER_STR(","), [](int32_t n) -> core::Str { return std::to_string(n); }));
    temper_globals::ks.value = core::List::make<core::Str>(TEMPER_STR("one"), TEMPER_STR("two"), TEMPER_STR("six"));
    temper_globals::m.value = core::Map::make<core::Str, int32_t>(core::List::make<std::shared_ptr<core::Pair<core::Str, int32_t>>>(core::PairFactory::make<core::Str, int32_t>(TEMPER_STR("one"), 1), core::PairFactory::make<core::Str, int32_t>(TEMPER_STR("six"), 2)));
    std::shared_ptr<std::vector<int32_t>> safeBuilt = core::List::toListBuilder<int32_t>(core::Mapped::toListWith(temper_globals::m.value, [](core::Str, int32_t v) -> int32_t { return core::Int::mul(v, 10); }));
    core::ListBuilder::add<int32_t>(safeBuilt, 30);
    core::Str value7;
    auto reducedResult = reduced();
    if (reducedResult.has_value()) {
      value7 = *reducedResult;
    } else {
      value7 = TEMPER_STR("r");
    }
    core::Str value8 = value7;
    int32_t value9;
    auto sortedByKeyResult = sortedByKey();
    if (sortedByKeyResult.has_value()) {
      value9 = core::List::length<core::Str>(*sortedByKeyResult);
    } else {
      value9 = -1;
    }
    core::Console::log(temper_globals::console.value, value8 + " " + std::to_string(value9));
    auto sortedHereResult = sortedHere();
    if (!sortedHereResult.has_value()) {
      core::Console::log(temper_globals::console.value, TEMPER_STR("sort failed"));
    }
    auto eachResult = each();
    if (!eachResult.has_value()) {
      core::Console::log(temper_globals::console.value, TEMPER_STR("each failed"));
    }
    auto codesResult = codes();
    if (!codesResult.has_value()) {
      core::Console::log(temper_globals::console.value, TEMPER_STR("codes failed"));
    }
    auto entriesResult = entries();
    if (!entriesResult.has_value()) {
      core::Console::log(temper_globals::console.value, TEMPER_STR("entries failed"));
    }
    int32_t value10;
    auto listedResult = listed();
    if (listedResult.has_value()) {
      value10 = core::List::length<int32_t>(*listedResult);
    } else {
      value10 = -2;
    }
    core::Str string = std::to_string(value10) + " ";
    core::Str value11 = string;
    int32_t value12;
    auto builtResult = built();
    if (builtResult.has_value()) {
      value12 = core::List::length<int32_t>(*builtResult);
    } else {
      value12 = -3;
    }
    int32_t int32 = value12;
    core::Console::log(temper_globals::console.value, value11 + std::to_string(int32) + " " + core::List::join(safeBuilt, TEMPER_STR(","), [](int32_t n) -> core::Str { return std::to_string(n); }));
    std::shared_ptr<Holder<core::Never>> held = *Holder<core::Never>::make([](core::Str) -> core::Expected<int32_t, core::Never> { return 4; }, TEMPER_STR("four"));
    std::shared_ptr<Holder<std::shared_ptr<Missing>>> heldTwo;
    auto holdingResult = error_params::holding(TEMPER_STR("two"));
    if (holdingResult.has_value()) {
      heldTwo = *holdingResult;
    } else {
      heldTwo = nullptr;
    }
    std::shared_ptr<Holder<std::shared_ptr<Missing>>> heldSix;
    auto holdingResult2 = error_params::holding(TEMPER_STR("six"));
    if (holdingResult2.has_value()) {
      heldSix = *holdingResult2;
    } else {
      std::shared_ptr<Missing> e3 = holdingResult2.error();
      core::Console::log(temper_globals::console.value, "missing " + e3->key);
      heldSix = nullptr;
    }
    core::Str string2 = std::to_string(held->n) + " ";
    core::NullableParam<int32_t> subject = heldTwo == nullptr ? nullptr : core::NullableParam<int32_t>(heldTwo->n);
    core::Str value = string2 + std::to_string(subject == nullptr ? -1 : subject.value) + " ";
    core::NullableParam<int32_t> subject2 = heldSix == nullptr ? nullptr : core::NullableParam<int32_t>(heldSix->n);
    core::Console::log(temper_globals::console.value, value + std::to_string(subject2 == nullptr ? -1 : subject2.value));
    std::shared_ptr<std::vector<int32_t>> bumped = *core::List::tryMap(core::List::make<int32_t>(1, 2), safe);
    std::shared_ptr<std::vector<int32_t>> twice = *error_params::mapTwice<int32_t, core::Never>(core::List::make<int32_t>(1, 2), safe);
    std::shared_ptr<std::vector<int32_t>> failed;
    auto mapTwiceResult = error_params::mapTwice<int32_t, std::shared_ptr<Missing>>(core::List::make<int32_t>(1, 2), upToTwo);
    if (mapTwiceResult.has_value()) {
      failed = *mapTwiceResult;
    } else {
      std::shared_ptr<Missing> e4 = mapTwiceResult.error();
      core::Console::log(temper_globals::console.value, "missing " + e4->key);
      failed = core::List::make<int32_t>();
    }
    core::Str value13 = core::List::join(bumped, TEMPER_STR(","), [](int32_t n) -> core::Str { return std::to_string(n); });
    core::Str value14 = core::List::join(twice, TEMPER_STR(","), [](int32_t n) -> core::Str { return std::to_string(n); });
    core::Console::log(temper_globals::console.value, value13 + " " + value14 + " " + std::to_string(core::List::length<int32_t>(failed)));
    std::shared_ptr<std::vector<Step<core::Never>>> stepList = core::List::make<Step<core::Never>>(plusOne, [](int32_t n) -> core::Expected<int32_t, core::Never> { return core::Int::mul(n, 2); });
    std::shared_ptr<std::vector<Step<core::Never>>> stepBuilder = core::ListBuilder::make<Step<core::Never>>();
    core::ListBuilder::add<Step<core::Never>>(stepBuilder, plusOne);
    error_params::addStep<core::Never>(stepBuilder, [](int32_t n) -> core::Expected<int32_t, core::Never> { return core::Int::mul(n, 10); });
    int32_t value15 = *error_params::runSteps<core::Never>(stepList, 3);
    int32_t value16 = *error_params::runSteps<core::Never>(core::List::toList<Step<core::Never>>(stepBuilder), 1);
    core::Console::log(temper_globals::console.value, "steps " + std::to_string(value15) + " " + std::to_string(value16) + " " + std::to_string(core::List::length<Step<core::Never>>(stepBuilder)));
    std::shared_ptr<std::vector<Step<std::shared_ptr<Missing>>>> failingSteps = core::ListBuilder::make<Step<std::shared_ptr<Missing>>>();
    auto fn15 = [](int32_t n) -> core::Expected<int32_t, std::shared_ptr<Missing>> {
      auto findResult = error_params::find(TEMPER_STR("three"));
      if (!findResult.has_value()) {
        return core::unexpected(findResult.error());
      }
      return core::Int::add(*findResult, n);
    };
    error_params::addStep<std::shared_ptr<Missing>>(failingSteps, fn15);
    int32_t stepsFailed;
    auto runStepsResult = error_params::runSteps<std::shared_ptr<Missing>>(core::List::toList<Step<std::shared_ptr<Missing>>>(failingSteps), 0);
    if (runStepsResult.has_value()) {
      stepsFailed = *runStepsResult;
    } else {
      std::shared_ptr<Missing> e5 = runStepsResult.error();
      core::Console::log(temper_globals::console.value, "missing " + e5->key);
      stepsFailed = -1;
    }
    PlainStep firstPlain = std::function<int32_t(int32_t)>([f = core::List::get<Step<core::Never>>(stepBuilder, 0)](int32_t a0) -> int32_t { return *f(a0); });
    Step<core::Never> backToStep = std::function<core::Expected<int32_t, core::Never>(int32_t)>([f = firstPlain](int32_t a0) -> core::Expected<int32_t, core::Never> { return f(a0); });
    std::function<core::Expected<int32_t, core::Never>(int32_t)> asMapper = std::function<core::Expected<int32_t, core::Never>(int32_t)>([f = firstPlain](int32_t a0) -> core::Expected<int32_t, core::Never> { return f(a0); });
    std::shared_ptr<std::vector<int32_t>> mappedOnce = core::List::map(core::List::make<int32_t>(1, 2), firstPlain);
    std::shared_ptr<std::vector<int32_t>> mappedKept = *core::List::tryMap(core::List::make<int32_t>(3), asMapper);
    PlainStep mapperPlain = std::function<int32_t(int32_t)>([f = asMapper](int32_t a0) -> int32_t { return *f(a0); });
    int32_t value17 = firstPlain(1);
    int32_t value18 = error_params::applyPlain(firstPlain, 2);
    int32_t value19 = *backToStep(3);
    core::Console::log(temper_globals::console.value, "converted " + std::to_string(value17) + " " + std::to_string(value18) + " " + std::to_string(value19) + " " + std::to_string(*error_params::runSteps<core::Never>(core::List::make<Step<core::Never>>(backToStep, std::function<core::Expected<int32_t, core::Never>(int32_t)>([f = firstPlain](int32_t a0) -> core::Expected<int32_t, core::Never> { return f(a0); })), 0)) + " " + std::to_string(stepsFailed));
    core::Str value20 = core::List::join(mappedOnce, TEMPER_STR(","), [](int32_t n) -> core::Str { return std::to_string(n); });
    int32_t get = core::List::get<int32_t>(mappedKept, 0);
    core::Console::log(temper_globals::console.value, "mapped " + value20 + " " + std::to_string(get) + " " + std::to_string(error_params::applyPlain(mapperPlain, 5)));
    core::Str allKeyed;
    auto keyedResult = error_params::keyed(TEMPER_STR("one+two"));
    if (keyedResult.has_value()) {
      allKeyed = *keyedResult;
    } else {
      allKeyed = TEMPER_STR("?");
    }
    core::Str noneKeyed;
    auto keyedResult2 = error_params::keyed(TEMPER_STR("one+six+ten"));
    if (keyedResult2.has_value()) {
      noneKeyed = *keyedResult2;
    } else {
      std::shared_ptr<Missing> e6 = keyedResult2.error();
      noneKeyed = "missing " + e6->key;
    }
    core::Str plain = *temper_std::Regex::make(core::to_base<temper_std::RegexNode>(temper_std::CodePoints::make(TEMPER_STR("o"))))->replace<core::Never>(TEMPER_STR("two"), [](std::shared_ptr<temper_std::Match>) -> core::Expected<core::Str, core::Never> { return TEMPER_STR("0"); });
    core::Console::log(temper_globals::console.value, allKeyed + " " + noneKeyed + " " + plain + " " + *temper_std::Regex::make(core::to_base<temper_std::RegexNode>(temper_std::CodePoints::make(TEMPER_STR("w"))))->replace<core::Never>(TEMPER_STR("two"), bracketed));
  });
}

}  // namespace error_params
