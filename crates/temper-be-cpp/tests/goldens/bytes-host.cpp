// init.hpp
#pragma once

#include <temper-core/any_value.hpp>
#include <temper-core/str.hpp>
#include <cstdint>
#include <memory>
#include <vector>

namespace bytes_host {

// Runs the module's top level, once. Exported functions, constructors,
// static functions, and accessors run it first, so calling it is
// optional.
void global_init_init();

struct Box;
struct Packet;
struct Sink;

struct Box : public std::enable_shared_from_this<Box> {
  std::shared_ptr<std::vector<uint8_t> const> stored;
  static std::shared_ptr<Box> make(std::shared_ptr<std::vector<uint8_t> const> data);
  std::shared_ptr<std::vector<uint8_t> const> get_bytes() const;
  temper::core::Str hex() const;
};

struct Packet : public std::enable_shared_from_this<Packet> {
  std::shared_ptr<std::vector<uint8_t> const> payload;
  static std::shared_ptr<Packet> make(std::shared_ptr<std::vector<uint8_t> const> payload);
  std::shared_ptr<std::vector<uint8_t> const> get_payload() const;
};

struct Sink : public virtual temper::core::AnyValueBase {
  virtual void take(std::shared_ptr<std::vector<uint8_t> const> const & data) const = 0;
};

void keep(std::shared_ptr<std::vector<uint8_t> const> const & data);
void keepMaybe(std::shared_ptr<std::vector<uint8_t> const> const & data);
std::shared_ptr<std::vector<uint8_t> const> held();
std::shared_ptr<std::vector<uint8_t> const> heldIf(bool present);
temper::core::Str heldHex();
std::shared_ptr<std::vector<uint8_t> const> same(std::shared_ptr<std::vector<uint8_t> const> const & data);
temper::core::Str decoded(std::shared_ptr<std::vector<uint8_t> const> const & data);
void keepAll(std::shared_ptr<std::vector<std::shared_ptr<std::vector<uint8_t> const>>> const & parts);
temper::core::Str keptAllHex();
void feed(std::shared_ptr<Sink> const & sink);

}  // namespace bytes_host

// init.cpp
#include <bytes-host/init.hpp>

#include <temper-core/temper_bubble.hpp>
#include <temper-core/base_types.hpp>
#include <temper-core/list.hpp>
#include <temper-core/module_init.hpp>
#include <temper-core/int.hpp>
#include <temper-core/console.hpp>
#include <temper-core/string_builder.hpp>
#include <temper-core/bytes.hpp>
#include <functional>
#include <initializer_list>
#include <mutex>
#include <string>
#include <utility>

namespace bytes_host {

namespace core = temper::core;

namespace temper_globals {

static core::GlobalSlot<std::shared_ptr<std::vector<uint8_t> const>> kept;
static core::GlobalSlot<std::shared_ptr<std::vector<std::shared_ptr<std::vector<uint8_t> const>>>> keptList;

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

static int32_t utf8SequenceLength(std::shared_ptr<std::vector<uint8_t> const> const & bytes, int32_t at) {
  int32_t lead = core::Bytes::get(bytes, at);
  if (lead < 128) {
    return 1;
  }
  int32_t length;
  int32_t low = 128;
  int32_t high = 191;
  if (194 <= lead && lead <= 223) {
    length = 2;
  } else if (224 <= lead && lead <= 239) {
    length = 3;
    if (lead == 224) {
      low = 160;
    } else if (lead == 237) {
      high = 159;
    }
  } else if (240 <= lead && lead <= 244) {
    length = 4;
    if (lead == 240) {
      low = 144;
    } else if (lead == 244) {
      high = 143;
    }
  } else {
    return -1;
  }
  int32_t available = core::Int::sub(core::Bytes::length(bytes), at);
  if (available < 2) {
    return -1;
  }
  int32_t second = core::Bytes::get(bytes, core::Int::add(at, 1));
  if (second < low || second > high) {
    return -1;
  }
  if (length == 2) {
    return 2;
  }
  if (available < 3) {
    return -2;
  }
  int32_t third = core::Bytes::get(bytes, core::Int::add(at, 2));
  if (third < 128 || third > 191) {
    return -2;
  }
  if (length == 3) {
    return 3;
  }
  if (available < 4) {
    return -3;
  }
  int32_t fourth = core::Bytes::get(bytes, core::Int::add(at, 3));
  if (fourth < 128 || fourth > 191) {
    return -3;
  }
  return 4;
}

static int32_t utf8ValidUntil(std::shared_ptr<std::vector<uint8_t> const> const & bytes, int32_t begin) {
  int32_t end = core::Bytes::length(bytes);
  int32_t at = begin;
  while (at < end) {
    if (core::Bytes::get(bytes, at) < 128) {
      at = core::Int::add(at, 1);
    } else {
      int32_t length = bytes_host::utf8SequenceLength(bytes, at);
      if (length < 0) {
        return at;
      }
      at = core::Int::add(at, length);
    }
  }
  return end;
}

static core::Str stringFromUtf8(std::shared_ptr<std::vector<uint8_t> const> const & bytes) {
  int32_t end = core::Bytes::length(bytes);
  if (bytes_host::utf8ValidUntil(bytes, 0) < end) {
    core::bubble();
  }
  return core::Bytes::fromValidUtf8(bytes, 0, end);
}

static core::Str stringFromUtf8Lossy(std::shared_ptr<std::vector<uint8_t> const> const & bytes) {
  int32_t end = core::Bytes::length(bytes);
  int32_t bad = bytes_host::utf8ValidUntil(bytes, 0);
  if (bad == end) {
    return core::Bytes::fromValidUtf8(bytes, 0, end);
  }
  std::shared_ptr<std::string> out = core::StringBuilder::make();
  int32_t at = 0;
  while (bad < end) {
    core::StringBuilder::append(out, core::Bytes::fromValidUtf8(bytes, at, bad));
    core::StringBuilder::append(out, TEMPER_STR("�"));
    at = core::Int::sub(bad, bytes_host::utf8SequenceLength(bytes, bad));
    bad = bytes_host::utf8ValidUntil(bytes, at);
  }
  core::StringBuilder::append(out, core::Bytes::fromValidUtf8(bytes, at, end));
  return core::StringBuilder::toString(out);
}

static core::Str toHex(std::shared_ptr<std::vector<uint8_t> const> const & b) {
  std::shared_ptr<std::string> out = core::StringBuilder::make();
  {
    int32_t i = 0;
    while (i < core::Bytes::length(b)) {
      int32_t v = core::Bytes::get(b, i);
      if (v < 16) {
        core::StringBuilder::append(out, TEMPER_STR("0"));
      }
      core::StringBuilder::append(out, core::Int::toString(v, 16));
      i = core::Int::add(i, 1);
    }
  }
  return core::StringBuilder::toString(out);
}

static void keepInner(std::shared_ptr<std::vector<uint8_t> const> const & data) {
  std::lock_guard<std::mutex> lock(moduleMutex);
  temper_globals::kept.value = data;
}

void keep(std::shared_ptr<std::vector<uint8_t> const> const & data) {
  global_init_init();
  bytes_host::keepInner(core::Bytes::fromHost(data));
}

static void keepMaybeInner(std::shared_ptr<std::vector<uint8_t> const> const & data) {
  if (data != nullptr) {
    store(temper_globals::kept.value, data);
  }
}

void keepMaybe(std::shared_ptr<std::vector<uint8_t> const> const & data) {
  global_init_init();
  bytes_host::keepMaybeInner(data == nullptr ? nullptr : core::Bytes::fromHost(data));
}

std::shared_ptr<std::vector<uint8_t> const> held() {
  global_init_init();
  std::lock_guard<std::mutex> lock(moduleMutex);
  return temper_globals::kept.value;
}

std::shared_ptr<std::vector<uint8_t> const> heldIf(bool present) {
  global_init_init();
  if (present) {
    return load(temper_globals::kept.value);
  } else {
    return nullptr;
  }
}

core::Str heldHex() {
  global_init_init();
  return bytes_host::toHex(load(temper_globals::kept.value));
}

std::shared_ptr<Box> Box::make(std::shared_ptr<std::vector<uint8_t> const> data) {
  global_init_init();
  std::shared_ptr<Box> self = std::make_shared<Box>();
  data = core::Bytes::fromHost(data);
  self->stored = data;
  return self;
}

std::shared_ptr<std::vector<uint8_t> const> Box::get_bytes() const {
  return this->stored;
}

core::Str Box::hex() const {
  std::shared_ptr<Box const> self = shared_from_this();
  return bytes_host::toHex(self->stored);
}

std::shared_ptr<std::vector<uint8_t> const> same(std::shared_ptr<std::vector<uint8_t> const> const & data) {
  global_init_init();
  return data;
}

core::Str decoded(std::shared_ptr<std::vector<uint8_t> const> const & data) {
  global_init_init();
  core::Str strict;
  try {
    strict = bytes_host::stringFromUtf8(data);
  } catch (core::TemperBubble const &) {
    strict = TEMPER_STR("invalid");
  }
  return strict + " " + bytes_host::stringFromUtf8Lossy(data);
}

static void keepAllInner(std::shared_ptr<std::vector<std::shared_ptr<std::vector<uint8_t> const>>> const & parts) {
  std::lock_guard<std::mutex> lock(moduleMutex);
  temper_globals::keptList.value = parts;
}

void keepAll(std::shared_ptr<std::vector<std::shared_ptr<std::vector<uint8_t> const>>> const & parts) {
  global_init_init();
  bytes_host::keepAllInner(core::List::map(parts, [](std::shared_ptr<std::vector<uint8_t> const> element) -> std::shared_ptr<std::vector<uint8_t> const> { return core::Bytes::fromHost(element); }));
}

core::Str keptAllHex() {
  global_init_init();
  return core::List::join(load(temper_globals::keptList.value), TEMPER_STR(","), [](std::shared_ptr<std::vector<uint8_t> const> b) -> core::Str { return bytes_host::toHex(b); });
}

std::shared_ptr<Packet> Packet::make(std::shared_ptr<std::vector<uint8_t> const> payload) {
  global_init_init();
  std::shared_ptr<Packet> self = std::make_shared<Packet>();
  payload = core::Bytes::fromHost(payload);
  self->payload = payload;
  return self;
}

std::shared_ptr<std::vector<uint8_t> const> Packet::get_payload() const {
  return this->payload;
}

void feed(std::shared_ptr<Sink> const & sink) {
  global_init_init();
  sink->take(load(temper_globals::kept.value));
}

static int32_t counted(int32_t one) {
  std::shared_ptr<int32_t> n = std::make_shared<int32_t>(0);
  auto fn = [=]() -> int32_t {
    *n = core::Int::add((*n), 1);
    return (*n);
  };
  std::function<int32_t()> next = fn;
  int32_t int32 = (*n);
  int32_t value;
  try {
    value = core::Int::div_wrap(next(), one);
  } catch (core::TemperBubble const &) {
    value = 0;
  }
  return core::Int::add(int32, value);
}

static int32_t thrown() {
  std::shared_ptr<int32_t> n = std::make_shared<int32_t>(0);
  auto fn = [=]() -> int32_t {
    *n = core::Int::add((*n), 1);
    return (*n);
  };
  std::function<int32_t()> next = fn;
  int32_t int32 = (*n);
  int32_t value;
  try {
    value = next();
  } catch (core::TemperBubble const &) {
    value = 0;
  }
  return core::Int::add(int32, value);
}

void global_init_init() {
  core::init_once([] {
    temper_globals::kept.construct();
    temper_globals::keptList.construct();
    std::shared_ptr<core::Console::Type> console = core::Console::get_console();
    std::shared_ptr<std::vector<uint8_t> const> bytes = std::make_shared<std::vector<uint8_t> const>(std::initializer_list<uint8_t>{1, 2});
    temper_globals::kept.value = core::BytesBuilder::toBytes(core::BytesBuilder::make());
    temper_globals::keptList.value = core::List::make<std::shared_ptr<std::vector<uint8_t> const>>();
    bytes_host::keepInner(bytes);
    std::shared_ptr<Box> box = Box::make(held());
    core::Str value = heldHex();
    core::Str string = value + " " + box->hex() + " ";
    std::shared_ptr<std::vector<uint8_t> const> subject = heldIf(true);
    core::Console::log(console, string + std::to_string(core::Bytes::length(subject == nullptr ? box->get_bytes() : subject)));
    core::Console::log(console, std::to_string(counted(1)));
    core::Console::log(console, std::to_string(thrown()));
  });
}

}  // namespace bytes_host
