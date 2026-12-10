// Times the generated `bytes` benchmarks against hand-written C++ doing
// the same work, for temper-be-cpp's `bytes_benchmarks` test, as
// bench.mjs does for JavaScript: a warm-up run of each side that checks
// both give the same value, then 9 rounds, alternating which side goes
// first, and each side's median. Each side gives its value as text, so
// one check fits every workload. A workload with no hand-written side
// (C++ has no UTF-8 validation of its own) times the Temper side alone.

#include <bytesbench/init.hpp>

#include <algorithm>
#include <chrono>
#include <cstdint>
#include <cstdio>
#include <cstring>
#include <functional>
#include <memory>
#include <stdexcept>
#include <string>
#include <vector>

namespace {

typedef std::shared_ptr<std::vector<uint8_t> const> Bytes;
typedef std::function<std::string()> Work;

int const ROUNDS = 9;
int const SIZE = 1 << 20;
int const RECORDS = SIZE / 7;
int const F32S = SIZE / 4;

struct Workload {
  char const *name;
  Work temper;
  Work hand;
};

uint32_t u32_le(std::vector<uint8_t> const &b, std::size_t i) {
  return uint32_t(b[i]) | uint32_t(b[i + 1]) << 8 | uint32_t(b[i + 2]) << 16 | uint32_t(b[i + 3]) << 24;
}

int32_t hand_sum_i32_le(std::vector<uint8_t> const &b) {
  uint32_t sum = 0;
  for (std::size_t i = 0; i + 3 < b.size(); i += 4) {
    sum += u32_le(b, i);
  }
  return int32_t(sum);
}

int64_t hand_sum_u32_le(std::vector<uint8_t> const &b) {
  int64_t sum = 0;
  for (std::size_t i = 0; i + 3 < b.size(); i += 4) {
    sum += u32_le(b, i);
  }
  return sum;
}

std::vector<uint8_t> hand_build_records(int count) {
  std::vector<uint8_t> out;
  for (int i = 0; i < count; i++) {
    uint32_t u = uint32_t(i);
    out.push_back(uint8_t(u));
    out.push_back(uint8_t(u >> 8));
    out.push_back(uint8_t(u));
    for (int shift = 0; shift < 32; shift += 8) {
      out.push_back(uint8_t(u >> shift));
    }
  }
  return out;
}

std::vector<uint8_t> hand_build_f32s(int count) {
  std::vector<uint8_t> out;
  for (int i = 0; i < count; i++) {
    float f = float(i * 0.1);
    uint32_t bits;
    std::memcpy(&bits, &f, sizeof bits);
    for (int shift = 0; shift < 32; shift += 8) {
      out.push_back(uint8_t(bits >> shift));
    }
  }
  return out;
}

// Each 0xFF as U+FFFD: what a lossy decoder makes of this benchmark's
// inputs, valid or with every fourth byte 0xFF, which no UTF-8 has.
std::string hand_lossy(std::vector<uint8_t> const &b) {
  std::string out;
  out.reserve(b.size());
  for (uint8_t c : b) {
    if (c == 0xFF) {
      out += "\xEF\xBF\xBD";
    } else {
      out += char(c);
    }
  }
  return out;
}

std::size_t hand_hex_round_trip(std::vector<uint8_t> const &b) {
  char const *digits = "0123456789abcdef";
  std::string hex;
  hex.reserve(b.size() * 2);
  for (uint8_t c : b) {
    hex += digits[c >> 4];
    hex += digits[c & 15];
  }
  auto value = [](char c) {
    if (c >= '0' && c <= '9') {
      return c - '0';
    }
    if (c >= 'a' && c <= 'f') {
      return c - 'a' + 10;
    }
    if (c >= 'A' && c <= 'F') {
      return c - 'A' + 10;
    }
    throw std::runtime_error("not hex");
  };
  std::vector<uint8_t> back;
  back.reserve(hex.size() / 2);
  for (std::size_t i = 0; i + 1 < hex.size(); i += 2) {
    back.push_back(uint8_t(value(hex[i]) * 16 + value(hex[i + 1])));
  }
  return back.size();
}

std::size_t hand_base64_round_trip(std::vector<uint8_t> const &b) {
  char const *alphabet = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
  std::string text;
  text.reserve((b.size() + 2) / 3 * 4);
  std::size_t i = 0;
  for (; i + 2 < b.size(); i += 3) {
    uint32_t n = uint32_t(b[i]) << 16 | uint32_t(b[i + 1]) << 8 | b[i + 2];
    text += alphabet[n >> 18];
    text += alphabet[n >> 12 & 63];
    text += alphabet[n >> 6 & 63];
    text += alphabet[n & 63];
  }
  if (i + 1 == b.size()) {
    uint32_t n = uint32_t(b[i]) << 16;
    text += alphabet[n >> 18];
    text += alphabet[n >> 12 & 63];
    text += "==";
  } else if (i + 2 == b.size()) {
    uint32_t n = uint32_t(b[i]) << 16 | uint32_t(b[i + 1]) << 8;
    text += alphabet[n >> 18];
    text += alphabet[n >> 12 & 63];
    text += alphabet[n >> 6 & 63];
    text += '=';
  }
  int values[256];
  std::fill(values, values + 256, -1);
  for (int v = 0; v < 64; v++) {
    values[uint8_t(alphabet[v])] = v;
  }
  std::vector<uint8_t> back;
  back.reserve(text.size() / 4 * 3);
  uint32_t n = 0;
  int bits = 0;
  for (char c : text) {
    if (c == '=') {
      break;
    }
    int v = values[uint8_t(c)];
    if (v < 0) {
      throw std::runtime_error("not base64");
    }
    n = n << 6 | uint32_t(v);
    bits += 6;
    if (bits >= 8) {
      bits -= 8;
      back.push_back(uint8_t(n >> bits));
    }
  }
  return back.size();
}

double ms(Work const &f) {
  auto start = std::chrono::steady_clock::now();
  f();
  std::chrono::duration<double, std::milli> took = std::chrono::steady_clock::now() - start;
  return took.count();
}

double median(std::vector<double> xs) {
  std::sort(xs.begin(), xs.end());
  return xs[xs.size() / 2];
}

std::string shown(std::vector<double> const &xs) {
  std::string out;
  for (double x : xs) {
    char text[32];
    std::snprintf(text, sizeof text, "%.2f", x);
    if (!out.empty()) {
      out += ' ';
    }
    out += text;
  }
  return out;
}

}  // namespace

int main() {
  std::vector<uint8_t> raw(SIZE);
  for (int i = 0; i < SIZE; i++) {
    raw[i] = uint8_t(i * 31 + 7);
  }
  Bytes input = std::make_shared<std::vector<uint8_t> const>(raw);
  std::string unit = "Temper \xC3\xA9\xE2\x82\xAC\xF0\x9F\x98\x80 ";
  std::string text;
  for (int i = 0; i < 4096; i++) {
    text += unit;
  }
  std::vector<uint8_t> valid_raw;
  for (int i = 0; i < 61680; i++) {
    valid_raw.insert(valid_raw.end(), unit.begin(), unit.end());
  }
  Bytes valid = std::make_shared<std::vector<uint8_t> const>(valid_raw);
  std::vector<uint8_t> invalid_raw(SIZE);
  for (int i = 0; i < SIZE; i++) {
    if (i % 4 == 3) {
      invalid_raw[i] = 0xFF;
    } else {
      invalid_raw[i] = uint8_t(0x41 + i % 26);
    }
  }
  Bytes invalid = std::make_shared<std::vector<uint8_t> const>(invalid_raw);
  using std::to_string;
  std::vector<Workload> workloads = {
      {"typed reads, i32", [&] { return to_string(bytesbench::sumI32Le(input)); },
       [&] { return to_string(hand_sum_i32_le(*input)); }},
      {"typed reads, u32", [&] { return to_string(bytesbench::sumU32Le(input)); },
       [&] { return to_string(hand_sum_u32_le(*input)); }},
      {"an export that only reads 1 MiB", [&] { return to_string(bytesbench::lengthOf(input)); },
       [&] { return to_string(input->size()); }},
      {"an export that stores 1 MiB", [&] { return to_string(bytesbench::storeLength(input)); },
       [&] { return to_string(input->size()); }},
      {"builder appends", [&] { return to_string(bytesbench::buildRecords(RECORDS)->size()); },
       [&] { return to_string(hand_build_records(RECORDS).size()); }},
      {"f32 appends", [&] { return to_string(bytesbench::buildFloats(F32S)->size()); },
       [&] { return to_string(hand_build_f32s(F32S).size()); }},
      {"utf-8 round trips", [&] { return to_string(bytesbench::utf8RoundTrips(text, 64)); }, nullptr},
      {"lossy decode, 1 MiB valid", [&] { return std::string(bytesbench::decodeLossy(valid)); },
       [&] { return hand_lossy(*valid); }},
      {"lossy decode, 1 MiB 25% invalid", [&] { return std::string(bytesbench::decodeLossy(invalid)); },
       [&] { return hand_lossy(*invalid); }},
      {"hex round trip, 1 MiB", [&] { return to_string(bytesbench::hexRoundTrip(input)); },
       [&] { return to_string(hand_hex_round_trip(*input)); }},
      {"base64 round trip, 1 MiB", [&] { return to_string(bytesbench::base64RoundTrip(input)); },
       [&] { return to_string(hand_base64_round_trip(*input)); }},
  };
  for (Workload const &w : workloads) {
    std::string a = w.temper();
    if (w.hand && a != w.hand()) {
      std::fprintf(stderr, "%s: Temper and hand-written values differ\n", w.name);
      return 1;
    }
    std::vector<double> temper_times;
    std::vector<double> hand_times;
    for (int round = 0; round < ROUNDS; round++) {
      if (round % 2 == 0) {
        temper_times.push_back(ms(w.temper));
        if (w.hand) {
          hand_times.push_back(ms(w.hand));
        }
      } else {
        if (w.hand) {
          hand_times.push_back(ms(w.hand));
        }
        temper_times.push_back(ms(w.temper));
      }
    }
    double t = median(temper_times);
    std::printf("%s: temper ms %s\n", w.name, shown(temper_times).c_str());
    if (w.hand) {
      double h = median(hand_times);
      std::printf("%s: hand ms %s\n", w.name, shown(hand_times).c_str());
      std::printf("%s: median temper %.2f hand %.2f ratio %.2f\n", w.name, t, h, t / h);
    } else {
      std::printf("%s: median temper %.2f (no hand-written side here)\n", w.name, t);
    }
  }
  return 0;
}
