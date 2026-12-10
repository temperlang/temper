// init.hpp
#pragma once

#include <temper-core/module_init.hpp>
#include <cstdint>
#include <memory>
#include <vector>

namespace layouts {

// Runs the module's top level, once. Exported functions, constructors,
// static functions, and accessors run it first, so calling it is
// optional.
void global_init_init();

struct Ints;
struct Wide;
struct Point;
struct Shape;
struct Marker;
struct Ihdr;
struct WasmPreamble;
struct After;
struct Before;
struct Padded;

struct Ints : public std::enable_shared_from_this<Ints> {
 private:
  struct temper_statics {
    static temper::core::GlobalSlot<int32_t> byteSize;
  };
  friend void global_init_init();

 public:
  int32_t a;
  int32_t b;
  int32_t c;
  int32_t d;
  int32_t e;
  int32_t f;
  int64_t g;
  int64_t h;
  static int32_t const & byteSize();
  static std::shared_ptr<Ints> make(int32_t a, int32_t b, int32_t c, int32_t d, int32_t e, int32_t f, int64_t g, int64_t h);
  static void encodeTo(std::shared_ptr<Ints> const & value, std::shared_ptr<std::vector<uint8_t>> const & out);
  static std::shared_ptr<Ints> decode(std::shared_ptr<std::vector<uint8_t> const> const & bytes, int32_t offset);
  static std::shared_ptr<Ints> decodeExact(std::shared_ptr<std::vector<uint8_t> const> const & bytes);
  std::shared_ptr<std::vector<uint8_t> const> encode();
  static void truncated();
  static void extraBytes();
  int32_t get_a() const;
  int32_t get_b() const;
  int32_t get_c() const;
  int32_t get_d() const;
  int32_t get_e() const;
  int32_t get_f() const;
  int64_t get_g() const;
  int64_t get_h() const;
};

struct Wide : public std::enable_shared_from_this<Wide> {
 private:
  struct temper_statics {
    static temper::core::GlobalSlot<int32_t> byteSize;
  };
  friend void global_init_init();

 public:
  int64_t a;
  int64_t b;
  double c;
  double d;
  std::shared_ptr<std::vector<double>> e;
  static int32_t const & byteSize();
  static std::shared_ptr<Wide> make(int64_t a, int64_t b, double c, double d, std::shared_ptr<std::vector<double>> const & e);
  static void encodeTo(std::shared_ptr<Wide> const & value, std::shared_ptr<std::vector<uint8_t>> const & out);
  static std::shared_ptr<Wide> decode(std::shared_ptr<std::vector<uint8_t> const> const & bytes, int32_t offset);
  static std::shared_ptr<Wide> decodeExact(std::shared_ptr<std::vector<uint8_t> const> const & bytes);
  std::shared_ptr<std::vector<uint8_t> const> encode();
  static void truncated();
  static void extraBytes();
  int64_t get_a() const;
  int64_t get_b() const;
  double get_c() const;
  double get_d() const;
  std::shared_ptr<std::vector<double>> get_e() const;
};

struct Point : public std::enable_shared_from_this<Point> {
 private:
  struct temper_statics {
    static temper::core::GlobalSlot<int32_t> byteSize;
  };
  friend void global_init_init();

 public:
  int32_t x;
  int32_t y;
  static int32_t const & byteSize();
  static std::shared_ptr<Point> make(int32_t x, int32_t y);
  static void encodeTo(std::shared_ptr<Point> const & value, std::shared_ptr<std::vector<uint8_t>> const & out);
  static std::shared_ptr<Point> decode(std::shared_ptr<std::vector<uint8_t> const> const & bytes, int32_t offset);
  static std::shared_ptr<Point> decodeExact(std::shared_ptr<std::vector<uint8_t> const> const & bytes);
  std::shared_ptr<std::vector<uint8_t> const> encode();
  static void truncated();
  static void extraBytes();
  int32_t get_x() const;
  int32_t get_y() const;
};

struct Shape : public std::enable_shared_from_this<Shape> {
 private:
  struct temper_statics {
    static temper::core::GlobalSlot<int32_t> byteSize;
  };
  friend void global_init_init();

 public:
  bool closed;
  int32_t id;
  std::shared_ptr<Point> origin;
  std::shared_ptr<std::vector<std::shared_ptr<Point>>> corners;
  std::shared_ptr<std::vector<uint8_t> const> tag;
  std::shared_ptr<std::vector<int32_t>> weights;
  std::shared_ptr<std::vector<bool>> flags;
  static int32_t const & byteSize();
  static std::shared_ptr<Shape> make(bool closed, int32_t id, std::shared_ptr<Point> const & origin, std::shared_ptr<std::vector<std::shared_ptr<Point>>> const & corners, std::shared_ptr<std::vector<uint8_t> const> const & tag, std::shared_ptr<std::vector<int32_t>> const & weights, std::shared_ptr<std::vector<bool>> const & flags);
  static void encodeTo(std::shared_ptr<Shape> const & value, std::shared_ptr<std::vector<uint8_t>> const & out);
  static std::shared_ptr<Shape> decode(std::shared_ptr<std::vector<uint8_t> const> const & bytes, int32_t offset);
  static std::shared_ptr<Shape> decodeExact(std::shared_ptr<std::vector<uint8_t> const> const & bytes);
  std::shared_ptr<std::vector<uint8_t> const> encode();
  static void truncated();
  static void extraBytes();
  static void badBoolean();
  static void badPadding();
  bool get_closed() const;
  int32_t get_id() const;
  std::shared_ptr<Point> get_origin() const;
  std::shared_ptr<std::vector<std::shared_ptr<Point>>> get_corners() const;
  std::shared_ptr<std::vector<uint8_t> const> get_tag() const;
  std::shared_ptr<std::vector<int32_t>> get_weights() const;
  std::shared_ptr<std::vector<bool>> get_flags() const;
};

struct Marker : public std::enable_shared_from_this<Marker> {
 private:
  struct temper_statics {
    static temper::core::GlobalSlot<int32_t> byteSize;
  };
  friend void global_init_init();

 public:
  static int32_t const & byteSize();
  static std::shared_ptr<Marker> make();
  static void encodeTo(std::shared_ptr<Marker> const & value, std::shared_ptr<std::vector<uint8_t>> const & out);
  static std::shared_ptr<Marker> decode(std::shared_ptr<std::vector<uint8_t> const> const & bytes, int32_t offset);
  static std::shared_ptr<Marker> decodeExact(std::shared_ptr<std::vector<uint8_t> const> const & bytes);
  std::shared_ptr<std::vector<uint8_t> const> encode();
  static void truncated();
  static void extraBytes();
};

struct Ihdr : public std::enable_shared_from_this<Ihdr> {
 private:
  struct temper_statics {
    static temper::core::GlobalSlot<int32_t> byteSize;
  };
  friend void global_init_init();

 public:
  int64_t width;
  int64_t height;
  int32_t bitDepth;
  int32_t colorType;
  int32_t compressionMethod;
  int32_t filterMethod;
  int32_t interlaceMethod;
  static int32_t const & byteSize();
  static std::shared_ptr<Ihdr> make(int64_t width, int64_t height, int32_t bitDepth, int32_t colorType, int32_t compressionMethod, int32_t filterMethod, int32_t interlaceMethod);
  static void encodeTo(std::shared_ptr<Ihdr> const & value, std::shared_ptr<std::vector<uint8_t>> const & out);
  static std::shared_ptr<Ihdr> decode(std::shared_ptr<std::vector<uint8_t> const> const & bytes, int32_t offset);
  static std::shared_ptr<Ihdr> decodeExact(std::shared_ptr<std::vector<uint8_t> const> const & bytes);
  std::shared_ptr<std::vector<uint8_t> const> encode();
  static void truncated();
  static void extraBytes();
  int64_t get_width() const;
  int64_t get_height() const;
  int32_t get_bitDepth() const;
  int32_t get_colorType() const;
  int32_t get_compressionMethod() const;
  int32_t get_filterMethod() const;
  int32_t get_interlaceMethod() const;
};

struct WasmPreamble : public std::enable_shared_from_this<WasmPreamble> {
 private:
  struct temper_statics {
    static temper::core::GlobalSlot<int32_t> byteSize;
  };
  friend void global_init_init();

 public:
  std::shared_ptr<std::vector<uint8_t> const> magic;
  int64_t version;
  static int32_t const & byteSize();
  static std::shared_ptr<WasmPreamble> make(std::shared_ptr<std::vector<uint8_t> const> const & magic, int64_t version);
  static void encodeTo(std::shared_ptr<WasmPreamble> const & value, std::shared_ptr<std::vector<uint8_t>> const & out);
  static std::shared_ptr<WasmPreamble> decode(std::shared_ptr<std::vector<uint8_t> const> const & bytes, int32_t offset);
  static std::shared_ptr<WasmPreamble> decodeExact(std::shared_ptr<std::vector<uint8_t> const> const & bytes);
  std::shared_ptr<std::vector<uint8_t> const> encode();
  static void truncated();
  static void extraBytes();
  std::shared_ptr<std::vector<uint8_t> const> get_magic() const;
  int64_t get_version() const;
};

struct After : public std::enable_shared_from_this<After> {
 private:
  struct temper_statics {
    static temper::core::GlobalSlot<int32_t> byteSize;
  };
  friend void global_init_init();

 public:
  int32_t n;
  static int32_t const & byteSize();
  static std::shared_ptr<After> make(int32_t n);
  static void encodeTo(std::shared_ptr<After> const & value, std::shared_ptr<std::vector<uint8_t>> const & out);
  static std::shared_ptr<After> decode(std::shared_ptr<std::vector<uint8_t> const> const & bytes, int32_t offset);
  static std::shared_ptr<After> decodeExact(std::shared_ptr<std::vector<uint8_t> const> const & bytes);
  std::shared_ptr<std::vector<uint8_t> const> encode();
  static void truncated();
  static void extraBytes();
  int32_t get_n() const;
};

struct Before : public std::enable_shared_from_this<Before> {
 private:
  struct temper_statics {
    static temper::core::GlobalSlot<int32_t> byteSize;
  };
  friend void global_init_init();

 public:
  int32_t tag;
  std::shared_ptr<After> after;
  static int32_t const & byteSize();
  static std::shared_ptr<Before> make(int32_t tag, std::shared_ptr<After> const & after);
  static void encodeTo(std::shared_ptr<Before> const & value, std::shared_ptr<std::vector<uint8_t>> const & out);
  static std::shared_ptr<Before> decode(std::shared_ptr<std::vector<uint8_t> const> const & bytes, int32_t offset);
  static std::shared_ptr<Before> decodeExact(std::shared_ptr<std::vector<uint8_t> const> const & bytes);
  std::shared_ptr<std::vector<uint8_t> const> encode();
  static void truncated();
  static void extraBytes();
  int32_t get_tag() const;
  std::shared_ptr<After> get_after() const;
};

struct Padded : public std::enable_shared_from_this<Padded> {
 private:
  struct temper_statics {
    static temper::core::GlobalSlot<int32_t> byteSize;
  };
  friend void global_init_init();

 public:
  std::shared_ptr<std::vector<bool>> flags;
  static int32_t const & byteSize();
  static std::shared_ptr<Padded> make(std::shared_ptr<std::vector<bool>> const & flags);
  static void encodeTo(std::shared_ptr<Padded> const & value, std::shared_ptr<std::vector<uint8_t>> const & out);
  static std::shared_ptr<Padded> decode(std::shared_ptr<std::vector<uint8_t> const> const & bytes, int32_t offset);
  static std::shared_ptr<Padded> decodeExact(std::shared_ptr<std::vector<uint8_t> const> const & bytes);
  std::shared_ptr<std::vector<uint8_t> const> encode();
  static void truncated();
  static void extraBytes();
  static void badBoolean();
  static void badPadding();
  std::shared_ptr<std::vector<bool>> get_flags() const;
};

}  // namespace layouts

// init.cpp
#include <layouts/init.hpp>

#include <temper-core/temper_bubble.hpp>
#include <temper-core/str.hpp>
#include <temper-core/base_types.hpp>
#include <temper-core/list.hpp>
#include <temper-core/boolean.hpp>
#include <temper-core/int.hpp>
#include <temper-core/int64.hpp>
#include <temper-core/float64.hpp>
#include <temper-core/console.hpp>
#include <temper-core/string_builder.hpp>
#include <temper-core/bytes.hpp>
#include <temper-core/list_builder.hpp>
#include <limits>
#include <string>

namespace layouts {

namespace core = temper::core;

namespace temper_globals {

static core::GlobalSlot<std::shared_ptr<std::vector<uint8_t> const>> shapeBytes;
static core::GlobalSlot<std::shared_ptr<std::vector<uint8_t> const>> wasmMagic;
static core::GlobalSlot<std::shared_ptr<std::vector<uint8_t> const>> paddedBytes;

}  // namespace temper_globals

static double float64FromFloat32Bits(int32_t bits) {
  int32_t exponent = (bits >> 23) & 255;
  double fraction = core::Int::toFloat64(bits & 8388607);
  double magnitude = std::numeric_limits<double>::infinity();
  if (exponent == 255 && !core::Float64::eq(fraction, 0.0)) {
    return std::numeric_limits<double>::quiet_NaN();
  }
  if (exponent != 255) {
    double p1 = 2.0;
    double p2 = p1 * p1;
    double p4 = p2 * p2;
    double p8 = p4 * p4;
    double p16 = p8 * p8;
    double p32 = p16 * p16;
    double p64 = p32 * p32;
    double p128 = p64 * p64;
    double h1 = 0.5;
    double h4 = h1 * h1 * h1 * h1;
    double h16 = h4 * h4 * h4 * h4;
    double h128 = h16 * h16 * h16 * h16 * h16 * h16 * h16 * h16;
    int32_t scale = exponent;
    magnitude = fraction;
    if (exponent != 0) {
      magnitude = fraction + p16 * p4 * p2 * p1;
      scale = core::Int::sub(scale, 1);
    }
    magnitude = magnitude * (h128 * h16 * h4 * h1);
    if (scale >= 128) {
      magnitude = magnitude * p128;
      scale = core::Int::sub(scale, 128);
    }
    if (scale >= 64) {
      magnitude = magnitude * p64;
      scale = core::Int::sub(scale, 64);
    }
    if (scale >= 32) {
      magnitude = magnitude * p32;
      scale = core::Int::sub(scale, 32);
    }
    if (scale >= 16) {
      magnitude = magnitude * p16;
      scale = core::Int::sub(scale, 16);
    }
    if (scale >= 8) {
      magnitude = magnitude * p8;
      scale = core::Int::sub(scale, 8);
    }
    if (scale >= 4) {
      magnitude = magnitude * p4;
      scale = core::Int::sub(scale, 4);
    }
    if (scale >= 2) {
      magnitude = magnitude * p2;
      scale = core::Int::sub(scale, 2);
    }
    if (scale >= 1) {
      magnitude = magnitude * p1;
    }
  }
  if (bits < 0) {
    return -magnitude;
  } else {
    return magnitude;
  }
}

static int32_t float64ToFloat32Bits(double float64) {
  if (core::Float64::eq(float64, std::numeric_limits<double>::quiet_NaN())) {
    return 2143289344;
  }
  int32_t sign = 0;
  double a = float64;
  if (core::Float64::lt(a, 0.0)) {
    sign = core::Int::sub(-2147483647, 1);
    a = -a;
  }
  double p1 = 2.0;
  double p2 = p1 * p1;
  double p4 = p2 * p2;
  double p8 = p4 * p4;
  double p16 = p8 * p8;
  double p32 = p16 * p16;
  double p64 = p32 * p32;
  double p128 = p64 * p64;
  if (core::Float64::ge(a, p128)) {
    return sign | 2139095040;
  }
  double whole = p32 * p16 * p4;
  if (core::Float64::lt(a * p128, p2)) {
    double units = a * p128 * p16 * p4 * p1;
    return sign | core::Float64::toInt32Unsafe(units + whole - whole);
  }
  double h1 = 0.5;
  double h2 = h1 * h1;
  double h4 = h2 * h2;
  double h8 = h4 * h4;
  double h16 = h8 * h8;
  double h32 = h16 * h16;
  double h64 = h32 * h32;
  double h128 = h64 * h64;
  double m = a * p128 * h2;
  double exponent = -126.0;
  if (core::Float64::ge(m, p128)) {
    m = m * h128;
    exponent = exponent + 128.0;
  }
  if (core::Float64::ge(m, p64)) {
    m = m * h64;
    exponent = exponent + 64.0;
  }
  if (core::Float64::ge(m, p32)) {
    m = m * h32;
    exponent = exponent + 32.0;
  }
  if (core::Float64::ge(m, p16)) {
    m = m * h16;
    exponent = exponent + 16.0;
  }
  if (core::Float64::ge(m, p8)) {
    m = m * h8;
    exponent = exponent + 8.0;
  }
  if (core::Float64::ge(m, p4)) {
    m = m * h4;
    exponent = exponent + 4.0;
  }
  if (core::Float64::ge(m, p2)) {
    m = m * h2;
    exponent = exponent + 2.0;
  }
  if (core::Float64::ge(m, p1)) {
    m = m * h1;
    exponent = exponent + 1.0;
  }
  double unit = p16 * p4 * p2 * p1;
  double significand = m * unit + whole - whole;
  return sign | core::Float64::toInt32Unsafe((exponent + 126.0) * unit + significand);
}

static double float64RoundToFloat32(double float64) {
  return float64FromFloat32Bits(float64ToFloat32Bits(float64));
}

static void bytesBuilderAppendF32Le(std::shared_ptr<std::vector<uint8_t>> const & bytesBuilder, double value) {
  core::BytesBuilder::appendI32Le(bytesBuilder, float64ToFloat32Bits(value));
}

static void bytesBuilderAppendF32Be(std::shared_ptr<std::vector<uint8_t>> const & bytesBuilder, double value) {
  core::BytesBuilder::appendI32Be(bytesBuilder, float64ToFloat32Bits(value));
}

static double bytesGetF32Le(std::shared_ptr<std::vector<uint8_t> const> const & bytes, int32_t offset) {
  return float64FromFloat32Bits(core::Bytes::getI32Le(bytes, offset));
}

static double bytesGetF32Be(std::shared_ptr<std::vector<uint8_t> const> const & bytes, int32_t offset) {
  return float64FromFloat32Bits(core::Bytes::getI32Be(bytes, offset));
}

static core::Str hex(std::shared_ptr<std::vector<uint8_t> const> const & b) {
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

static std::shared_ptr<std::vector<uint8_t> const> bytesOf(std::shared_ptr<std::vector<int32_t>> const & values) {
  std::shared_ptr<std::vector<uint8_t>> b = core::BytesBuilder::make();
  {
    int32_t length = core::List::length<int32_t>(values);
    int32_t i = 0;
    while (i < length) {
      int32_t v = core::List::get<int32_t>(values, i);
      i = core::Int::add(i, 1);
      core::BytesBuilder::appendU8(b, v);
    }
  }
  return core::BytesBuilder::toBytes(b);
}

core::GlobalSlot<int32_t> Ints::temper_statics::byteSize;

int32_t const & Ints::byteSize() {
  global_init_init();
  return Ints::temper_statics::byteSize.value;
}

std::shared_ptr<Ints> Ints::make(int32_t a, int32_t b, int32_t c, int32_t d, int32_t e, int32_t f, int64_t g, int64_t h) {
  std::shared_ptr<Ints> self = std::make_shared<Ints>();
  if (a < 0 || a > 255) {
    core::panic("value " + std::to_string(a) + " out of range for u8");
  }
  self->a = a;
  if (b < -128 || b > 127) {
    core::panic("value " + std::to_string(b) + " out of range for i8");
  }
  self->b = b;
  if (c < 0 || c > 65535) {
    core::panic("value " + std::to_string(c) + " out of range for u16");
  }
  self->c = c;
  if (d < -32768 || d > 32767) {
    core::panic("value " + std::to_string(d) + " out of range for i16");
  }
  self->d = d;
  self->e = e;
  self->f = f;
  if (g < int64_t{0} || g > int64_t{4294967295}) {
    core::panic("value " + std::to_string(g) + " out of range for u32");
  }
  self->g = g;
  if (h < int64_t{0} || h > int64_t{4294967295}) {
    core::panic("value " + std::to_string(h) + " out of range for u32");
  }
  self->h = h;
  return self;
}

void Ints::encodeTo(std::shared_ptr<Ints> const & value, std::shared_ptr<std::vector<uint8_t>> const & out) {
  core::BytesBuilder::appendU8(out, value->a);
  core::BytesBuilder::appendI8(out, value->b);
  core::BytesBuilder::appendU16Be(out, value->c);
  core::BytesBuilder::appendI16Le(out, value->d);
  core::BytesBuilder::appendI32Be(out, value->e);
  core::BytesBuilder::appendI32Le(out, value->f);
  core::BytesBuilder::appendU32Be(out, value->g);
  core::BytesBuilder::appendU32Le(out, value->h);
}

std::shared_ptr<Ints> Ints::decode(std::shared_ptr<std::vector<uint8_t> const> const & bytes, int32_t offset) {
  if (offset < 0) {
    core::panic("index " + std::to_string(offset) + " out of bounds for length " + std::to_string(core::Bytes::length(bytes)));
  }
  if (core::Int::sub(core::Bytes::length(bytes), offset) < 22) {
    Ints::truncated();
  }
  int32_t a2 = core::Bytes::getU8(bytes, offset);
  int32_t b2 = core::Bytes::getI8(bytes, core::Int::add(offset, 1));
  int32_t c2 = core::Bytes::getU16Be(bytes, core::Int::add(offset, 2));
  int32_t d2 = core::Bytes::getI16Le(bytes, core::Int::add(offset, 4));
  int32_t e2 = core::Bytes::getI32Be(bytes, core::Int::add(offset, 6));
  int32_t f2 = core::Bytes::getI32Le(bytes, core::Int::add(offset, 10));
  int64_t g2 = core::Bytes::getU32Be(bytes, core::Int::add(offset, 14));
  int64_t h2 = core::Bytes::getU32Le(bytes, core::Int::add(offset, 18));
  return Ints::make(a2, b2, c2, d2, e2, f2, g2, h2);
}

std::shared_ptr<Ints> Ints::decodeExact(std::shared_ptr<std::vector<uint8_t> const> const & bytes) {
  if (core::Bytes::length(bytes) > 22) {
    Ints::extraBytes();
  }
  return Ints::decode(bytes, 0);
}

std::shared_ptr<std::vector<uint8_t> const> Ints::encode() {
  std::shared_ptr<Ints> self = shared_from_this();
  std::shared_ptr<std::vector<uint8_t>> out = core::BytesBuilder::make();
  Ints::encodeTo(self, out);
  return core::BytesBuilder::toBytes(out);
}

void Ints::truncated() {
  core::bubble();
}

void Ints::extraBytes() {
  core::bubble();
}

int32_t Ints::get_a() const {
  return this->a;
}

int32_t Ints::get_b() const {
  return this->b;
}

int32_t Ints::get_c() const {
  return this->c;
}

int32_t Ints::get_d() const {
  return this->d;
}

int32_t Ints::get_e() const {
  return this->e;
}

int32_t Ints::get_f() const {
  return this->f;
}

int64_t Ints::get_g() const {
  return this->g;
}

int64_t Ints::get_h() const {
  return this->h;
}

core::GlobalSlot<int32_t> Wide::temper_statics::byteSize;

int32_t const & Wide::byteSize() {
  global_init_init();
  return Wide::temper_statics::byteSize.value;
}

std::shared_ptr<Wide> Wide::make(int64_t a, int64_t b, double c, double d, std::shared_ptr<std::vector<double>> const & e) {
  std::shared_ptr<Wide> self = std::make_shared<Wide>();
  self->a = a;
  self->b = b;
  double rounded = float64RoundToFloat32(c);
  if (core::Float64::gt(rounded, 3.4028234663852886e38) && core::Float64::lt(c, rounded)) {
    core::panic("value " + core::Float64::toString(c) + " out of range for f32");
  }
  if (core::Float64::lt(rounded, -3.4028234663852886e38) && core::Float64::gt(c, rounded)) {
    core::panic("value " + core::Float64::toString(c) + " out of range for f32");
  }
  self->c = rounded;
  self->d = d;
  if (core::List::length<double>(e) != 2) {
    core::panic("Wide.e needs length 2, not " + std::to_string(core::List::length<double>(e)));
  }
  {
    int32_t length = core::List::length<double>(e);
    int32_t i = 0;
    while (i < length) {
      double e2_2 = core::List::get<double>(e, i);
      i = core::Int::add(i, 1);
      double rounded2 = float64RoundToFloat32(e2_2);
      if (core::Float64::gt(rounded2, 3.4028234663852886e38) && core::Float64::lt(e2_2, rounded2)) {
        core::panic("value " + core::Float64::toString(e2_2) + " out of range for f32");
      }
      if (core::Float64::lt(rounded2, -3.4028234663852886e38) && core::Float64::gt(e2_2, rounded2)) {
        core::panic("value " + core::Float64::toString(e2_2) + " out of range for f32");
      }
    }
  }
  self->e = core::List::map(e, [](double e2) -> double { return float64RoundToFloat32(e2); });
  return self;
}

void Wide::encodeTo(std::shared_ptr<Wide> const & value, std::shared_ptr<std::vector<uint8_t>> const & out) {
  core::BytesBuilder::appendI64Le(out, value->a);
  core::BytesBuilder::appendI64Le(out, value->b);
  layouts::bytesBuilderAppendF32Le(out, value->c);
  core::BytesBuilder::appendF64Be(out, value->d);
  {
    std::shared_ptr<std::vector<double>> list = value->e;
    int32_t length = core::List::length<double>(list);
    int32_t i = 0;
    while (i < length) {
      double e2 = core::List::get<double>(list, i);
      i = core::Int::add(i, 1);
      layouts::bytesBuilderAppendF32Be(out, e2);
    }
  }
}

std::shared_ptr<Wide> Wide::decode(std::shared_ptr<std::vector<uint8_t> const> const & bytes, int32_t offset) {
  if (offset < 0) {
    core::panic("index " + std::to_string(offset) + " out of bounds for length " + std::to_string(core::Bytes::length(bytes)));
  }
  if (core::Int::sub(core::Bytes::length(bytes), offset) < 36) {
    Wide::truncated();
  }
  int64_t a2 = core::Bytes::getI64Le(bytes, offset);
  int64_t b2 = core::Bytes::getI64Le(bytes, core::Int::add(offset, 8));
  double c2 = layouts::bytesGetF32Le(bytes, core::Int::add(offset, 16));
  double d2 = core::Bytes::getF64Be(bytes, core::Int::add(offset, 20));
  std::shared_ptr<std::vector<double>> eBuilder = core::ListBuilder::make<double>();
  {
    int32_t i2 = 0;
    while (i2 < 2) {
      double item = layouts::bytesGetF32Be(bytes, core::Int::add(core::Int::add(offset, 28), core::Int::mul(i2, 4)));
      core::ListBuilder::add<double>(eBuilder, item);
      i2 = core::Int::add(i2, 1);
    }
  }
  std::shared_ptr<std::vector<double>> e2 = core::List::toList<double>(eBuilder);
  return Wide::make(a2, b2, c2, d2, e2);
}

std::shared_ptr<Wide> Wide::decodeExact(std::shared_ptr<std::vector<uint8_t> const> const & bytes) {
  if (core::Bytes::length(bytes) > 36) {
    Wide::extraBytes();
  }
  return Wide::decode(bytes, 0);
}

std::shared_ptr<std::vector<uint8_t> const> Wide::encode() {
  std::shared_ptr<Wide> self = shared_from_this();
  std::shared_ptr<std::vector<uint8_t>> out = core::BytesBuilder::make();
  Wide::encodeTo(self, out);
  return core::BytesBuilder::toBytes(out);
}

void Wide::truncated() {
  core::bubble();
}

void Wide::extraBytes() {
  core::bubble();
}

int64_t Wide::get_a() const {
  return this->a;
}

int64_t Wide::get_b() const {
  return this->b;
}

double Wide::get_c() const {
  return this->c;
}

double Wide::get_d() const {
  return this->d;
}

std::shared_ptr<std::vector<double>> Wide::get_e() const {
  return this->e;
}

core::GlobalSlot<int32_t> Point::temper_statics::byteSize;

int32_t const & Point::byteSize() {
  global_init_init();
  return Point::temper_statics::byteSize.value;
}

std::shared_ptr<Point> Point::make(int32_t x, int32_t y) {
  std::shared_ptr<Point> self = std::make_shared<Point>();
  if (x < -32768 || x > 32767) {
    core::panic("value " + std::to_string(x) + " out of range for i16");
  }
  self->x = x;
  if (y < -32768 || y > 32767) {
    core::panic("value " + std::to_string(y) + " out of range for i16");
  }
  self->y = y;
  return self;
}

void Point::encodeTo(std::shared_ptr<Point> const & value, std::shared_ptr<std::vector<uint8_t>> const & out) {
  core::BytesBuilder::appendI16Le(out, value->x);
  core::BytesBuilder::appendI16Le(out, value->y);
}

std::shared_ptr<Point> Point::decode(std::shared_ptr<std::vector<uint8_t> const> const & bytes, int32_t offset) {
  if (offset < 0) {
    core::panic("index " + std::to_string(offset) + " out of bounds for length " + std::to_string(core::Bytes::length(bytes)));
  }
  if (core::Int::sub(core::Bytes::length(bytes), offset) < 4) {
    Point::truncated();
  }
  int32_t x2 = core::Bytes::getI16Le(bytes, offset);
  int32_t y2 = core::Bytes::getI16Le(bytes, core::Int::add(offset, 2));
  return Point::make(x2, y2);
}

std::shared_ptr<Point> Point::decodeExact(std::shared_ptr<std::vector<uint8_t> const> const & bytes) {
  if (core::Bytes::length(bytes) > 4) {
    Point::extraBytes();
  }
  return Point::decode(bytes, 0);
}

std::shared_ptr<std::vector<uint8_t> const> Point::encode() {
  std::shared_ptr<Point> self = shared_from_this();
  std::shared_ptr<std::vector<uint8_t>> out = core::BytesBuilder::make();
  Point::encodeTo(self, out);
  return core::BytesBuilder::toBytes(out);
}

void Point::truncated() {
  core::bubble();
}

void Point::extraBytes() {
  core::bubble();
}

int32_t Point::get_x() const {
  return this->x;
}

int32_t Point::get_y() const {
  return this->y;
}

core::GlobalSlot<int32_t> Shape::temper_statics::byteSize;

int32_t const & Shape::byteSize() {
  global_init_init();
  return Shape::temper_statics::byteSize.value;
}

std::shared_ptr<Shape> Shape::make(bool closed, int32_t id, std::shared_ptr<Point> const & origin, std::shared_ptr<std::vector<std::shared_ptr<Point>>> const & corners, std::shared_ptr<std::vector<uint8_t> const> const & tag, std::shared_ptr<std::vector<int32_t>> const & weights, std::shared_ptr<std::vector<bool>> const & flags) {
  std::shared_ptr<Shape> self = std::make_shared<Shape>();
  self->closed = closed;
  if (id < 0 || id > 65535) {
    core::panic("value " + std::to_string(id) + " out of range for u16");
  }
  self->id = id;
  self->origin = origin;
  if (core::List::length<std::shared_ptr<Point>>(corners) != 2) {
    core::panic("Shape.corners needs length 2, not " + std::to_string(core::List::length<std::shared_ptr<Point>>(corners)));
  }
  self->corners = corners;
  if (core::Bytes::length(tag) != 3) {
    core::panic("Shape.tag needs length 3, not " + std::to_string(core::Bytes::length(tag)));
  }
  self->tag = tag;
  if (core::List::length<int32_t>(weights) != 3) {
    core::panic("Shape.weights needs length 3, not " + std::to_string(core::List::length<int32_t>(weights)));
  }
  {
    int32_t length = core::List::length<int32_t>(weights);
    int32_t i = 0;
    while (i < length) {
      int32_t e2 = core::List::get<int32_t>(weights, i);
      i = core::Int::add(i, 1);
      if (e2 < 0 || e2 > 65535) {
        core::panic("value " + std::to_string(e2) + " out of range for u16");
      }
    }
  }
  self->weights = weights;
  if (core::List::length<bool>(flags) != 2) {
    core::panic("Shape.flags needs length 2, not " + std::to_string(core::List::length<bool>(flags)));
  }
  self->flags = flags;
  return self;
}

void Shape::encodeTo(std::shared_ptr<Shape> const & value, std::shared_ptr<std::vector<uint8_t>> const & out) {
  core::BytesBuilder::appendU8(out, value->closed ? 1 : 0);
  {
    int32_t i = 0;
    while (i < 2) {
      core::BytesBuilder::appendU8(out, 0);
      i = core::Int::add(i, 1);
    }
  }
  core::BytesBuilder::appendU16Be(out, value->id);
  core::BytesBuilder::appendU8(out, 0);
  Point::encodeTo(value->origin, out);
  {
    std::shared_ptr<std::vector<std::shared_ptr<Point>>> list = value->corners;
    int32_t length = core::List::length<std::shared_ptr<Point>>(list);
    int32_t i = 0;
    while (i < length) {
      std::shared_ptr<Point> e = core::List::get<std::shared_ptr<Point>>(list, i);
      i = core::Int::add(i, 1);
      Point::encodeTo(e, out);
    }
  }
  core::BytesBuilder::append(out, value->tag);
  {
    std::shared_ptr<std::vector<int32_t>> list = value->weights;
    int32_t length = core::List::length<int32_t>(list);
    int32_t i = 0;
    while (i < length) {
      int32_t e2 = core::List::get<int32_t>(list, i);
      i = core::Int::add(i, 1);
      core::BytesBuilder::appendU16Le(out, e2);
    }
  }
  {
    std::shared_ptr<std::vector<bool>> list = value->flags;
    int32_t length = core::List::length<bool>(list);
    int32_t i = 0;
    while (i < length) {
      bool e3 = core::List::get<bool>(list, i);
      i = core::Int::add(i, 1);
      core::BytesBuilder::appendU8(out, e3 ? 1 : 0);
    }
  }
  core::BytesBuilder::appendU8(out, 0);
}

std::shared_ptr<Shape> Shape::decode(std::shared_ptr<std::vector<uint8_t> const> const & bytes, int32_t offset) {
  if (offset < 0) {
    core::panic("index " + std::to_string(offset) + " out of bounds for length " + std::to_string(core::Bytes::length(bytes)));
  }
  if (core::Int::sub(core::Bytes::length(bytes), offset) < Shape::temper_statics::byteSize.value) {
    Shape::truncated();
  }
  int32_t byte = core::Bytes::getU8(bytes, offset);
  if (byte > 1) {
    Shape::badBoolean();
  }
  bool closed2 = byte == 1;
  int32_t id2 = core::Bytes::getU16Be(bytes, core::Int::add(offset, 3));
  if (core::Bytes::getU8(bytes, core::Int::add(offset, 5)) != 0) {
    Shape::badPadding();
  }
  std::shared_ptr<Point> origin2 = Point::decode(bytes, core::Int::add(offset, 6));
  std::shared_ptr<std::vector<std::shared_ptr<Point>>> cornersBuilder = core::ListBuilder::make<std::shared_ptr<Point>>();
  {
    int32_t i2 = 0;
    while (i2 < 2) {
      std::shared_ptr<Point> item = Point::decode(bytes, core::Int::add(core::Int::add(core::Int::add(offset, 6), Point::byteSize()), core::Int::mul(i2, Point::byteSize())));
      core::ListBuilder::add<std::shared_ptr<Point>>(cornersBuilder, item);
      i2 = core::Int::add(i2, 1);
    }
  }
  std::shared_ptr<std::vector<std::shared_ptr<Point>>> corners2 = core::List::toList<std::shared_ptr<Point>>(cornersBuilder);
  std::shared_ptr<std::vector<uint8_t> const> tag2 = core::Bytes::slice(bytes, core::Int::add(core::Int::add(offset, 6), core::Int::mul(Point::byteSize(), 3)), core::Int::add(core::Int::add(core::Int::add(offset, 6), core::Int::mul(Point::byteSize(), 3)), 3));
  std::shared_ptr<std::vector<int32_t>> weightsBuilder = core::ListBuilder::make<int32_t>();
  {
    int32_t i3 = 0;
    while (i3 < 3) {
      int32_t item2 = core::Bytes::getU16Le(bytes, core::Int::add(core::Int::add(core::Int::add(offset, 9), core::Int::mul(Point::byteSize(), 3)), core::Int::mul(i3, 2)));
      core::ListBuilder::add<int32_t>(weightsBuilder, item2);
      i3 = core::Int::add(i3, 1);
    }
  }
  std::shared_ptr<std::vector<int32_t>> weights2 = core::List::toList<int32_t>(weightsBuilder);
  std::shared_ptr<std::vector<bool>> flagsBuilder = core::ListBuilder::make<bool>();
  {
    int32_t i4 = 0;
    while (i4 < 2) {
      int32_t byte2 = core::Bytes::getU8(bytes, core::Int::add(core::Int::add(core::Int::add(offset, 15), core::Int::mul(Point::byteSize(), 3)), core::Int::mul(i4, 1)));
      if (byte2 > 1) {
        Shape::badBoolean();
      }
      bool item3 = byte2 == 1;
      core::ListBuilder::add<bool>(flagsBuilder, item3);
      i4 = core::Int::add(i4, 1);
    }
  }
  std::shared_ptr<std::vector<bool>> flags2 = core::List::toList<bool>(flagsBuilder);
  if (core::Bytes::getU8(bytes, core::Int::add(core::Int::add(offset, 17), core::Int::mul(Point::byteSize(), 3))) != 0) {
    Shape::badPadding();
  }
  return Shape::make(closed2, id2, origin2, corners2, tag2, weights2, flags2);
}

std::shared_ptr<Shape> Shape::decodeExact(std::shared_ptr<std::vector<uint8_t> const> const & bytes) {
  if (core::Bytes::length(bytes) > Shape::temper_statics::byteSize.value) {
    Shape::extraBytes();
  }
  return Shape::decode(bytes, 0);
}

std::shared_ptr<std::vector<uint8_t> const> Shape::encode() {
  std::shared_ptr<Shape> self = shared_from_this();
  std::shared_ptr<std::vector<uint8_t>> out = core::BytesBuilder::make();
  Shape::encodeTo(self, out);
  return core::BytesBuilder::toBytes(out);
}

void Shape::truncated() {
  core::bubble();
}

void Shape::extraBytes() {
  core::bubble();
}

void Shape::badBoolean() {
  core::bubble();
}

void Shape::badPadding() {
  core::bubble();
}

bool Shape::get_closed() const {
  return this->closed;
}

int32_t Shape::get_id() const {
  return this->id;
}

std::shared_ptr<Point> Shape::get_origin() const {
  return this->origin;
}

std::shared_ptr<std::vector<std::shared_ptr<Point>>> Shape::get_corners() const {
  return this->corners;
}

std::shared_ptr<std::vector<uint8_t> const> Shape::get_tag() const {
  return this->tag;
}

std::shared_ptr<std::vector<int32_t>> Shape::get_weights() const {
  return this->weights;
}

std::shared_ptr<std::vector<bool>> Shape::get_flags() const {
  return this->flags;
}

static core::Str tryShape(std::shared_ptr<std::vector<uint8_t> const> const & b) {
  std::shared_ptr<Shape> decoded;
  try {
    decoded = Shape::decode(b, 0);
  } catch (core::TemperBubble const &) {
    decoded = nullptr;
  }
  if (decoded == nullptr) {
    return TEMPER_STR("failed");
  } else {
    return layouts::hex(decoded->encode());
  }
}

static std::shared_ptr<std::vector<uint8_t> const> changed(int32_t at, int32_t value) {
  std::shared_ptr<std::vector<uint8_t>> b = core::BytesBuilder::make();
  core::BytesBuilder::append(b, temper_globals::shapeBytes.value);
  core::BytesBuilder::setU8(b, at, value);
  return core::BytesBuilder::toBytes(b);
}

core::GlobalSlot<int32_t> Marker::temper_statics::byteSize;

int32_t const & Marker::byteSize() {
  global_init_init();
  return Marker::temper_statics::byteSize.value;
}

std::shared_ptr<Marker> Marker::make() {
  std::shared_ptr<Marker> self = std::make_shared<Marker>();
  return self;
}

void Marker::encodeTo(std::shared_ptr<Marker> const &, std::shared_ptr<std::vector<uint8_t>> const &) {
}

std::shared_ptr<Marker> Marker::decode(std::shared_ptr<std::vector<uint8_t> const> const & bytes, int32_t offset) {
  if (offset < 0) {
    core::panic("index " + std::to_string(offset) + " out of bounds for length " + std::to_string(core::Bytes::length(bytes)));
  }
  if (core::Int::sub(core::Bytes::length(bytes), offset) < 0) {
    Marker::truncated();
  }
  return Marker::make();
}

std::shared_ptr<Marker> Marker::decodeExact(std::shared_ptr<std::vector<uint8_t> const> const & bytes) {
  if (core::Bytes::length(bytes) > 0) {
    Marker::extraBytes();
  }
  return Marker::decode(bytes, 0);
}

std::shared_ptr<std::vector<uint8_t> const> Marker::encode() {
  std::shared_ptr<Marker> self = shared_from_this();
  std::shared_ptr<std::vector<uint8_t>> out = core::BytesBuilder::make();
  Marker::encodeTo(self, out);
  return core::BytesBuilder::toBytes(out);
}

void Marker::truncated() {
  core::bubble();
}

void Marker::extraBytes() {
  core::bubble();
}

core::GlobalSlot<int32_t> Ihdr::temper_statics::byteSize;

int32_t const & Ihdr::byteSize() {
  global_init_init();
  return Ihdr::temper_statics::byteSize.value;
}

std::shared_ptr<Ihdr> Ihdr::make(int64_t width, int64_t height, int32_t bitDepth, int32_t colorType, int32_t compressionMethod, int32_t filterMethod, int32_t interlaceMethod) {
  std::shared_ptr<Ihdr> self = std::make_shared<Ihdr>();
  if (width < int64_t{0} || width > int64_t{4294967295}) {
    core::panic("value " + std::to_string(width) + " out of range for u32");
  }
  self->width = width;
  if (height < int64_t{0} || height > int64_t{4294967295}) {
    core::panic("value " + std::to_string(height) + " out of range for u32");
  }
  self->height = height;
  if (bitDepth < 0 || bitDepth > 255) {
    core::panic("value " + std::to_string(bitDepth) + " out of range for u8");
  }
  self->bitDepth = bitDepth;
  if (colorType < 0 || colorType > 255) {
    core::panic("value " + std::to_string(colorType) + " out of range for u8");
  }
  self->colorType = colorType;
  if (compressionMethod < 0 || compressionMethod > 255) {
    core::panic("value " + std::to_string(compressionMethod) + " out of range for u8");
  }
  self->compressionMethod = compressionMethod;
  if (filterMethod < 0 || filterMethod > 255) {
    core::panic("value " + std::to_string(filterMethod) + " out of range for u8");
  }
  self->filterMethod = filterMethod;
  if (interlaceMethod < 0 || interlaceMethod > 255) {
    core::panic("value " + std::to_string(interlaceMethod) + " out of range for u8");
  }
  self->interlaceMethod = interlaceMethod;
  return self;
}

void Ihdr::encodeTo(std::shared_ptr<Ihdr> const & value, std::shared_ptr<std::vector<uint8_t>> const & out) {
  core::BytesBuilder::appendU32Be(out, value->width);
  core::BytesBuilder::appendU32Be(out, value->height);
  core::BytesBuilder::appendU8(out, value->bitDepth);
  core::BytesBuilder::appendU8(out, value->colorType);
  core::BytesBuilder::appendU8(out, value->compressionMethod);
  core::BytesBuilder::appendU8(out, value->filterMethod);
  core::BytesBuilder::appendU8(out, value->interlaceMethod);
}

std::shared_ptr<Ihdr> Ihdr::decode(std::shared_ptr<std::vector<uint8_t> const> const & bytes, int32_t offset) {
  if (offset < 0) {
    core::panic("index " + std::to_string(offset) + " out of bounds for length " + std::to_string(core::Bytes::length(bytes)));
  }
  if (core::Int::sub(core::Bytes::length(bytes), offset) < 13) {
    Ihdr::truncated();
  }
  int64_t width2 = core::Bytes::getU32Be(bytes, offset);
  int64_t height2 = core::Bytes::getU32Be(bytes, core::Int::add(offset, 4));
  int32_t bitDepth2 = core::Bytes::getU8(bytes, core::Int::add(offset, 8));
  int32_t colorType2 = core::Bytes::getU8(bytes, core::Int::add(offset, 9));
  int32_t compressionMethod2 = core::Bytes::getU8(bytes, core::Int::add(offset, 10));
  int32_t filterMethod2 = core::Bytes::getU8(bytes, core::Int::add(offset, 11));
  int32_t interlaceMethod2 = core::Bytes::getU8(bytes, core::Int::add(offset, 12));
  return Ihdr::make(width2, height2, bitDepth2, colorType2, compressionMethod2, filterMethod2, interlaceMethod2);
}

std::shared_ptr<Ihdr> Ihdr::decodeExact(std::shared_ptr<std::vector<uint8_t> const> const & bytes) {
  if (core::Bytes::length(bytes) > 13) {
    Ihdr::extraBytes();
  }
  return Ihdr::decode(bytes, 0);
}

std::shared_ptr<std::vector<uint8_t> const> Ihdr::encode() {
  std::shared_ptr<Ihdr> self = shared_from_this();
  std::shared_ptr<std::vector<uint8_t>> out = core::BytesBuilder::make();
  Ihdr::encodeTo(self, out);
  return core::BytesBuilder::toBytes(out);
}

void Ihdr::truncated() {
  core::bubble();
}

void Ihdr::extraBytes() {
  core::bubble();
}

int64_t Ihdr::get_width() const {
  return this->width;
}

int64_t Ihdr::get_height() const {
  return this->height;
}

int32_t Ihdr::get_bitDepth() const {
  return this->bitDepth;
}

int32_t Ihdr::get_colorType() const {
  return this->colorType;
}

int32_t Ihdr::get_compressionMethod() const {
  return this->compressionMethod;
}

int32_t Ihdr::get_filterMethod() const {
  return this->filterMethod;
}

int32_t Ihdr::get_interlaceMethod() const {
  return this->interlaceMethod;
}

static std::shared_ptr<std::vector<uint8_t> const> ihdrByHand(std::shared_ptr<Ihdr> const & h) {
  std::shared_ptr<std::vector<uint8_t>> out = core::BytesBuilder::make();
  core::BytesBuilder::appendU32Be(out, h->width);
  core::BytesBuilder::appendU32Be(out, h->height);
  core::BytesBuilder::appendU8(out, h->bitDepth);
  core::BytesBuilder::appendU8(out, h->colorType);
  core::BytesBuilder::appendU8(out, h->compressionMethod);
  core::BytesBuilder::appendU8(out, h->filterMethod);
  core::BytesBuilder::appendU8(out, h->interlaceMethod);
  return core::BytesBuilder::toBytes(out);
}

core::GlobalSlot<int32_t> WasmPreamble::temper_statics::byteSize;

int32_t const & WasmPreamble::byteSize() {
  global_init_init();
  return WasmPreamble::temper_statics::byteSize.value;
}

std::shared_ptr<WasmPreamble> WasmPreamble::make(std::shared_ptr<std::vector<uint8_t> const> const & magic, int64_t version) {
  std::shared_ptr<WasmPreamble> self = std::make_shared<WasmPreamble>();
  if (core::Bytes::length(magic) != 4) {
    core::panic("WasmPreamble.magic needs length 4, not " + std::to_string(core::Bytes::length(magic)));
  }
  self->magic = magic;
  if (version < int64_t{0} || version > int64_t{4294967295}) {
    core::panic("value " + std::to_string(version) + " out of range for u32");
  }
  self->version = version;
  return self;
}

void WasmPreamble::encodeTo(std::shared_ptr<WasmPreamble> const & value, std::shared_ptr<std::vector<uint8_t>> const & out) {
  core::BytesBuilder::append(out, value->magic);
  core::BytesBuilder::appendU32Le(out, value->version);
}

std::shared_ptr<WasmPreamble> WasmPreamble::decode(std::shared_ptr<std::vector<uint8_t> const> const & bytes, int32_t offset) {
  if (offset < 0) {
    core::panic("index " + std::to_string(offset) + " out of bounds for length " + std::to_string(core::Bytes::length(bytes)));
  }
  if (core::Int::sub(core::Bytes::length(bytes), offset) < 8) {
    WasmPreamble::truncated();
  }
  std::shared_ptr<std::vector<uint8_t> const> magic2 = core::Bytes::slice(bytes, offset, core::Int::add(offset, 4));
  int64_t version2 = core::Bytes::getU32Le(bytes, core::Int::add(offset, 4));
  return WasmPreamble::make(magic2, version2);
}

std::shared_ptr<WasmPreamble> WasmPreamble::decodeExact(std::shared_ptr<std::vector<uint8_t> const> const & bytes) {
  if (core::Bytes::length(bytes) > 8) {
    WasmPreamble::extraBytes();
  }
  return WasmPreamble::decode(bytes, 0);
}

std::shared_ptr<std::vector<uint8_t> const> WasmPreamble::encode() {
  std::shared_ptr<WasmPreamble> self = shared_from_this();
  std::shared_ptr<std::vector<uint8_t>> out = core::BytesBuilder::make();
  WasmPreamble::encodeTo(self, out);
  return core::BytesBuilder::toBytes(out);
}

void WasmPreamble::truncated() {
  core::bubble();
}

void WasmPreamble::extraBytes() {
  core::bubble();
}

std::shared_ptr<std::vector<uint8_t> const> WasmPreamble::get_magic() const {
  return this->magic;
}

int64_t WasmPreamble::get_version() const {
  return this->version;
}

static bool isWasm(std::shared_ptr<std::vector<uint8_t> const> const & b) {
  if (core::Bytes::length(b) >= WasmPreamble::byteSize()) {
    std::shared_ptr<WasmPreamble> value2;
    try {
      value2 = WasmPreamble::decode(b, 0);
    } catch (core::TemperBubble const &) {
      core::panic();
    }
    return core::Bytes::eq(value2->magic, temper_globals::wasmMagic.value);
  } else {
    return false;
  }
}

core::GlobalSlot<int32_t> After::temper_statics::byteSize;

int32_t const & After::byteSize() {
  global_init_init();
  return After::temper_statics::byteSize.value;
}

std::shared_ptr<After> After::make(int32_t n) {
  std::shared_ptr<After> self = std::make_shared<After>();
  if (n < 0 || n > 65535) {
    core::panic("value " + std::to_string(n) + " out of range for u16");
  }
  self->n = n;
  return self;
}

void After::encodeTo(std::shared_ptr<After> const & value, std::shared_ptr<std::vector<uint8_t>> const & out) {
  core::BytesBuilder::appendU16Be(out, value->n);
}

std::shared_ptr<After> After::decode(std::shared_ptr<std::vector<uint8_t> const> const & bytes, int32_t offset) {
  if (offset < 0) {
    core::panic("index " + std::to_string(offset) + " out of bounds for length " + std::to_string(core::Bytes::length(bytes)));
  }
  if (core::Int::sub(core::Bytes::length(bytes), offset) < 2) {
    After::truncated();
  }
  int32_t n2 = core::Bytes::getU16Be(bytes, offset);
  return After::make(n2);
}

std::shared_ptr<After> After::decodeExact(std::shared_ptr<std::vector<uint8_t> const> const & bytes) {
  if (core::Bytes::length(bytes) > 2) {
    After::extraBytes();
  }
  return After::decode(bytes, 0);
}

std::shared_ptr<std::vector<uint8_t> const> After::encode() {
  std::shared_ptr<After> self = shared_from_this();
  std::shared_ptr<std::vector<uint8_t>> out = core::BytesBuilder::make();
  After::encodeTo(self, out);
  return core::BytesBuilder::toBytes(out);
}

void After::truncated() {
  core::bubble();
}

void After::extraBytes() {
  core::bubble();
}

int32_t After::get_n() const {
  return this->n;
}

core::GlobalSlot<int32_t> Before::temper_statics::byteSize;

int32_t const & Before::byteSize() {
  global_init_init();
  return Before::temper_statics::byteSize.value;
}

std::shared_ptr<Before> Before::make(int32_t tag, std::shared_ptr<After> const & after) {
  std::shared_ptr<Before> self = std::make_shared<Before>();
  if (tag < 0 || tag > 255) {
    core::panic("value " + std::to_string(tag) + " out of range for u8");
  }
  self->tag = tag;
  self->after = after;
  return self;
}

void Before::encodeTo(std::shared_ptr<Before> const & value, std::shared_ptr<std::vector<uint8_t>> const & out) {
  core::BytesBuilder::appendU8(out, value->tag);
  After::encodeTo(value->after, out);
}

std::shared_ptr<Before> Before::decode(std::shared_ptr<std::vector<uint8_t> const> const & bytes, int32_t offset) {
  if (offset < 0) {
    core::panic("index " + std::to_string(offset) + " out of bounds for length " + std::to_string(core::Bytes::length(bytes)));
  }
  if (core::Int::sub(core::Bytes::length(bytes), offset) < Before::temper_statics::byteSize.value) {
    Before::truncated();
  }
  int32_t tag2 = core::Bytes::getU8(bytes, offset);
  std::shared_ptr<After> after2 = After::decode(bytes, core::Int::add(offset, 1));
  return Before::make(tag2, after2);
}

std::shared_ptr<Before> Before::decodeExact(std::shared_ptr<std::vector<uint8_t> const> const & bytes) {
  if (core::Bytes::length(bytes) > Before::temper_statics::byteSize.value) {
    Before::extraBytes();
  }
  return Before::decode(bytes, 0);
}

std::shared_ptr<std::vector<uint8_t> const> Before::encode() {
  std::shared_ptr<Before> self = shared_from_this();
  std::shared_ptr<std::vector<uint8_t>> out = core::BytesBuilder::make();
  Before::encodeTo(self, out);
  return core::BytesBuilder::toBytes(out);
}

void Before::truncated() {
  core::bubble();
}

void Before::extraBytes() {
  core::bubble();
}

int32_t Before::get_tag() const {
  return this->tag;
}

std::shared_ptr<After> Before::get_after() const {
  return this->after;
}

core::GlobalSlot<int32_t> Padded::temper_statics::byteSize;

int32_t const & Padded::byteSize() {
  global_init_init();
  return Padded::temper_statics::byteSize.value;
}

std::shared_ptr<Padded> Padded::make(std::shared_ptr<std::vector<bool>> const & flags) {
  std::shared_ptr<Padded> self = std::make_shared<Padded>();
  if (core::List::length<bool>(flags) != 2) {
    core::panic("Padded.flags needs length 2, not " + std::to_string(core::List::length<bool>(flags)));
  }
  self->flags = flags;
  return self;
}

void Padded::encodeTo(std::shared_ptr<Padded> const & value, std::shared_ptr<std::vector<uint8_t>> const & out) {
  {
    int32_t i = 0;
    while (i < 3) {
      core::BytesBuilder::appendU8(out, 0);
      i = core::Int::add(i, 1);
    }
  }
  {
    std::shared_ptr<std::vector<bool>> list = value->flags;
    int32_t length = core::List::length<bool>(list);
    int32_t i = 0;
    while (i < length) {
      bool e = core::List::get<bool>(list, i);
      i = core::Int::add(i, 1);
      core::BytesBuilder::appendU8(out, e ? 1 : 0);
    }
  }
  {
    int32_t i = 0;
    while (i < 2) {
      core::BytesBuilder::appendU8(out, 0);
      i = core::Int::add(i, 1);
    }
  }
}

std::shared_ptr<Padded> Padded::decode(std::shared_ptr<std::vector<uint8_t> const> const & bytes, int32_t offset) {
  if (offset < 0) {
    core::panic("index " + std::to_string(offset) + " out of bounds for length " + std::to_string(core::Bytes::length(bytes)));
  }
  if (core::Int::sub(core::Bytes::length(bytes), offset) < 7) {
    Padded::truncated();
  }
  {
    int32_t i2 = 0;
    while (i2 < 3) {
      if (core::Bytes::getU8(bytes, core::Int::add(offset, i2)) != 0) {
        Padded::badPadding();
      }
      i2 = core::Int::add(i2, 1);
    }
  }
  std::shared_ptr<std::vector<bool>> flagsBuilder = core::ListBuilder::make<bool>();
  {
    int32_t i3 = 0;
    while (i3 < 2) {
      int32_t byte = core::Bytes::getU8(bytes, core::Int::add(core::Int::add(offset, 3), core::Int::mul(i3, 1)));
      if (byte > 1) {
        Padded::badBoolean();
      }
      bool item = byte == 1;
      core::ListBuilder::add<bool>(flagsBuilder, item);
      i3 = core::Int::add(i3, 1);
    }
  }
  std::shared_ptr<std::vector<bool>> flags2 = core::List::toList<bool>(flagsBuilder);
  return Padded::make(flags2);
}

std::shared_ptr<Padded> Padded::decodeExact(std::shared_ptr<std::vector<uint8_t> const> const & bytes) {
  if (core::Bytes::length(bytes) > 7) {
    Padded::extraBytes();
  }
  return Padded::decode(bytes, 0);
}

std::shared_ptr<std::vector<uint8_t> const> Padded::encode() {
  std::shared_ptr<Padded> self = shared_from_this();
  std::shared_ptr<std::vector<uint8_t>> out = core::BytesBuilder::make();
  Padded::encodeTo(self, out);
  return core::BytesBuilder::toBytes(out);
}

void Padded::truncated() {
  core::bubble();
}

void Padded::extraBytes() {
  core::bubble();
}

void Padded::badBoolean() {
  core::bubble();
}

void Padded::badPadding() {
  core::bubble();
}

std::shared_ptr<std::vector<bool>> Padded::get_flags() const {
  return this->flags;
}

static core::Str paddedChanged(int32_t at) {
  std::shared_ptr<std::vector<uint8_t>> b = core::BytesBuilder::make();
  core::BytesBuilder::append(b, temper_globals::paddedBytes.value);
  core::BytesBuilder::setU8(b, at, 9);
  std::shared_ptr<Padded> decoded;
  try {
    decoded = Padded::decode(core::BytesBuilder::toBytes(b), 0);
  } catch (core::TemperBubble const &) {
    decoded = nullptr;
  }
  if (decoded == nullptr) {
    return TEMPER_STR("failed");
  } else {
    return layouts::hex(decoded->encode());
  }
}

void global_init_init() {
  core::init_once([] {
    temper_globals::shapeBytes.construct();
    temper_globals::wasmMagic.construct();
    temper_globals::paddedBytes.construct();
    Ints::temper_statics::byteSize.construct();
    Wide::temper_statics::byteSize.construct();
    Point::temper_statics::byteSize.construct();
    Shape::temper_statics::byteSize.construct();
    Marker::temper_statics::byteSize.construct();
    Ihdr::temper_statics::byteSize.construct();
    WasmPreamble::temper_statics::byteSize.construct();
    After::temper_statics::byteSize.construct();
    Before::temper_statics::byteSize.construct();
    Padded::temper_statics::byteSize.construct();
    std::shared_ptr<core::Console::Type> console = core::Console::get_console();
    Ints::temper_statics::byteSize.value = 22;
    std::shared_ptr<Ints> ints = Ints::make(255, -128, 65535, -2, -1, 258, int64_t{4294967295}, int64_t{16909060});
    std::shared_ptr<std::vector<uint8_t> const> intBytes = ints->encode();
    core::Console::log(console, "Ints " + std::to_string(Ints::temper_statics::byteSize.value) + ": " + layouts::hex(intBytes));
    std::shared_ptr<Ints> intsBack;
    try {
      intsBack = Ints::decodeExact(intBytes);
    } catch (core::TemperBubble const &) {
      core::panic();
    }
    core::Console::log(console, std::to_string(intsBack->a) + " " + std::to_string(intsBack->b) + " " + std::to_string(intsBack->c) + " " + std::to_string(intsBack->d) + " " + std::to_string(intsBack->e) + " " + std::to_string(intsBack->f) + " " + std::to_string(intsBack->g) + " " + std::to_string(intsBack->h));
    Wide::temper_statics::byteSize.value = 36;
    double two = 2.0;
    double largest = (two - core::Float64::pow(two, -23.0)) * core::Float64::pow(two, 127.0);
    int64_t int64Min = core::Int64::sub(int64_t{-9223372036854775807}, int64_t{1});
    std::shared_ptr<Wide> wide = Wide::make(int64Min, int64_t{-1}, 0.3333333333333333, 1.5, core::List::make<double>(largest + core::Float64::pow(two, 102.0), -0.0));
    std::shared_ptr<std::vector<uint8_t> const> wideBytes = wide->encode();
    core::Console::log(console, "Wide " + std::to_string(Wide::temper_statics::byteSize.value) + ": " + layouts::hex(wideBytes));
    double top = core::List::get<double>(wide->e, 0);
    core::Console::log(console, std::to_string(wide->a) + " " + std::to_string(wide->b) + " " + core::Float64::toString(wide->c) + " " + core::Boolean::toString(core::Float64::eq(wide->c, 0.3333333333333333)) + " " + core::Boolean::toString(core::Float64::eq(top, largest)));
    std::shared_ptr<Wide> wideBack;
    try {
      wideBack = Wide::decodeExact(wideBytes);
    } catch (core::TemperBubble const &) {
      core::panic();
    }
    core::Console::log(console, core::Boolean::toString(wideBack->a == wide->a) + " " + std::to_string(wideBack->b) + " " + core::Boolean::toString(core::Float64::eq(wideBack->c, wide->c)) + " " + core::Float64::toString(wideBack->d) + " " + core::Boolean::toString(core::Float64::eq(core::List::get<double>(wideBack->e, 0), core::List::get<double>(wide->e, 0))) + " " + core::Float64::toString(core::List::get<double>(wideBack->e, 1)));
    std::shared_ptr<std::vector<uint8_t>> nans = core::BytesBuilder::make();
    core::BytesBuilder::appendI64Le(nans, int64_t{0});
    core::BytesBuilder::appendI64Le(nans, int64_t{0});
    core::BytesBuilder::appendU32Le(nans, int64_t{2143289345});
    core::BytesBuilder::appendI64Be(nans, int64_t{9218868437227405313});
    core::BytesBuilder::appendU32Be(nans, int64_t{2143289345});
    core::BytesBuilder::appendU32Be(nans, int64_t{0});
    std::shared_ptr<std::vector<uint8_t> const> nanBytes = core::BytesBuilder::toBytes(nans);
    std::shared_ptr<Wide> nanWide;
    try {
      nanWide = Wide::decodeExact(nanBytes);
    } catch (core::TemperBubble const &) {
      core::panic();
    }
    core::Console::log(console, core::Float64::toString(nanWide->c) + " " + core::Float64::toString(nanWide->d) + " " + core::Float64::toString(core::List::get<double>(nanWide->e, 0)));
    core::Console::log(console, layouts::hex(nanBytes));
    core::Console::log(console, layouts::hex(nanWide->encode()));
    core::Console::log(console, layouts::hex(Wide::make(int64_t{0}, int64_t{0}, std::numeric_limits<double>::quiet_NaN(), std::numeric_limits<double>::quiet_NaN(), core::List::make<double>(std::numeric_limits<double>::quiet_NaN(), 0.0))->encode()));
    Point::temper_statics::byteSize.value = 4;
    Shape::temper_statics::byteSize.value = core::Int::add(18, core::Int::mul(Point::temper_statics::byteSize.value, 3));
    std::shared_ptr<Point> value2 = Point::make(-1, 2);
    std::shared_ptr<Point> value3 = Point::make(1, 0);
    std::shared_ptr<std::vector<std::shared_ptr<Point>>> value4 = core::List::make<std::shared_ptr<Point>>(value3, Point::make(0, -2));
    std::shared_ptr<Shape> shape = Shape::make(true, 258, value2, value4, layouts::bytesOf(core::List::make<int32_t>(65, 66, 67)), core::List::make<int32_t>(1, 256, 65535), core::List::make<bool>(false, true));
    temper_globals::shapeBytes.value = shape->encode();
    core::Console::log(console, "Shape " + std::to_string(Shape::temper_statics::byteSize.value) + ": " + layouts::hex(temper_globals::shapeBytes.value));
    std::shared_ptr<Shape> shapeBack;
    try {
      shapeBack = Shape::decode(temper_globals::shapeBytes.value, 0);
    } catch (core::TemperBubble const &) {
      core::panic();
    }
    int32_t int32 = core::List::get<std::shared_ptr<Point>>(shapeBack->corners, 1)->y;
    core::Str value5 = layouts::hex(shapeBack->tag);
    core::Console::log(console, core::Boolean::toString(shapeBack->closed) + " " + std::to_string(shapeBack->id) + " " + std::to_string(shapeBack->origin->x) + "," + std::to_string(shapeBack->origin->y) + " " + std::to_string(int32) + " " + value5 + " " + std::to_string(core::List::get<int32_t>(shapeBack->weights, 2)) + " " + core::Boolean::toString(core::List::get<bool>(shapeBack->flags, 1)));
    core::Console::log(console, "again: " + core::Boolean::toString(core::Bytes::eq(shapeBack->encode(), temper_globals::shapeBytes.value)));
    std::shared_ptr<Point> point;
    try {
      point = Point::decode(layouts::bytesOf(core::List::make<int32_t>(9, 9, 1, 0, 2, 0)), 2);
    } catch (core::TemperBubble const &) {
      core::panic();
    }
    core::Console::log(console, "point at 2: " + std::to_string(point->x) + "," + std::to_string(point->y));
    core::Console::log(console, "short: " + layouts::tryShape(core::Bytes::slice(temper_globals::shapeBytes.value, 0, 29)));
    core::Str value6;
    try {
      Point::decode(intBytes, core::Bytes::length(intBytes));
      value6 = TEMPER_STR("decoded");
    } catch (core::TemperBubble const &) {
      value6 = TEMPER_STR("failed");
    }
    core::Console::log(console, "at the end: " + value6);
    core::Console::log(console, "bad Boolean: " + layouts::tryShape(changed(0, 2)));
    core::Console::log(console, "checked padding: " + layouts::tryShape(changed(5, 1)));
    core::Console::log(console, "checked trailing padding: " + layouts::tryShape(changed(29, 1)));
    core::Console::log(console, "unchecked padding: " + layouts::tryShape(changed(1, 7)));
    std::shared_ptr<std::vector<uint8_t> const> longer = layouts::bytesOf(core::List::make<int32_t>(1, 2, 3, 4, 5));
    core::Str value7;
    try {
      Point::decodeExact(longer);
      value7 = TEMPER_STR("decoded");
    } catch (core::TemperBubble const &) {
      value7 = TEMPER_STR("failed");
    }
    core::Console::log(console, "exact, extra byte: " + value7);
    std::shared_ptr<Point> value8;
    try {
      value8 = Point::decode(longer, 0);
    } catch (core::TemperBubble const &) {
      core::panic();
    }
    core::Console::log(console, "prefix of longer: " + std::to_string(value8->y));
    Marker::temper_statics::byteSize.value = 0;
    core::Str string = "no bytes, at the end: " + std::to_string(Marker::temper_statics::byteSize.value) + " ";
    core::Str value9;
    try {
      Marker::decode(intBytes, core::Bytes::length(intBytes));
      value9 = TEMPER_STR("decoded");
    } catch (core::TemperBubble const &) {
      value9 = TEMPER_STR("failed");
    }
    core::Console::log(console, string + value9);
    Ihdr::temper_statics::byteSize.value = 13;
    std::shared_ptr<std::vector<uint8_t> const> chunk = layouts::bytesOf(core::List::make<int32_t>(0, 0, 0, 64, 0, 0, 0, 78, 8, 6, 0, 0, 0));
    std::shared_ptr<Ihdr> ihdr;
    try {
      ihdr = Ihdr::decodeExact(chunk);
    } catch (core::TemperBubble const &) {
      core::panic();
    }
    core::Console::log(console, "IHDR " + std::to_string(Ihdr::temper_statics::byteSize.value) + ": " + std::to_string(ihdr->width) + " x " + std::to_string(ihdr->height) + ", depth " + std::to_string(ihdr->bitDepth) + ", color type " + std::to_string(ihdr->colorType) + ", interlace " + std::to_string(ihdr->interlaceMethod));
    core::Str value10 = layouts::hex(ihdr->encode());
    std::shared_ptr<std::vector<uint8_t> const> value11 = ihdr->encode();
    bool eq = core::Bytes::eq(value11, layouts::ihdrByHand(ihdr));
    core::Console::log(console, value10 + " " + core::Boolean::toString(eq) + " " + core::Boolean::toString(core::Bytes::eq(ihdr->encode(), chunk)));
    WasmPreamble::temper_statics::byteSize.value = 8;
    temper_globals::wasmMagic.value = layouts::bytesOf(core::List::make<int32_t>(0, 97, 115, 109));
    std::shared_ptr<std::vector<uint8_t> const> module = layouts::bytesOf(core::List::make<int32_t>(0, 97, 115, 109, 1, 0, 0, 0, 1, 4));
    std::shared_ptr<WasmPreamble> preamble;
    try {
      preamble = WasmPreamble::decode(module, 0);
    } catch (core::TemperBubble const &) {
      core::panic();
    }
    bool boolean = layouts::isWasm(module);
    core::Console::log(console, "wasm " + core::Boolean::toString(boolean) + " " + core::Boolean::toString(layouts::isWasm(chunk)) + " version " + std::to_string(preamble->version));
    core::Console::log(console, layouts::hex(WasmPreamble::make(preamble->magic, int64_t{1})->encode()));
    After::temper_statics::byteSize.value = 2;
    Before::temper_statics::byteSize.value = core::Int::add(1, After::temper_statics::byteSize.value);
    std::shared_ptr<Before> before = Before::make(1, After::make(2));
    std::shared_ptr<Before> beforeBack;
    try {
      beforeBack = Before::decodeExact(before->encode());
    } catch (core::TemperBubble const &) {
      core::panic();
    }
    core::Console::log(console, "Before " + std::to_string(Before::temper_statics::byteSize.value) + ": " + layouts::hex(before->encode()) + " " + std::to_string(beforeBack->after->n));
    Padded::temper_statics::byteSize.value = 7;
    std::shared_ptr<Padded> padded = Padded::make(core::List::make<bool>(true, false));
    temper_globals::paddedBytes.value = padded->encode();
    core::Console::log(console, "Padded " + std::to_string(Padded::temper_statics::byteSize.value) + ": " + layouts::hex(temper_globals::paddedBytes.value));
    core::Console::log(console, "wide checked padding: " + paddedChanged(2));
    core::Console::log(console, "bad Boolean in a list: " + paddedChanged(4));
    core::Console::log(console, "unchecked trailing padding: " + paddedChanged(6));
    std::shared_ptr<Ihdr> tooWide = Ihdr::make(int64_t{4294967296}, int64_t{78}, 8, 6, 0, 0, 0);
    core::Console::log(console, "made " + std::to_string(tooWide->width));
  });
}

}  // namespace layouts
