#pragma once
#include <algorithm>
#include <cstddef>
#include <cstdint>
#include <memory>
#include <string>
#include <vector>
#include "temper_bubble.hpp"
#include "base_types.hpp"
#include "float64.hpp"

namespace temper {
    namespace core {

        // Bytes are a shared, unchanging byte vector; a builder is a vector of its own.
        namespace bytes_detail {

            typedef std::shared_ptr<std::vector<uint8_t> const> Bytes;
            typedef std::shared_ptr<std::vector<uint8_t>> Builder;

            // The first offset of `width` bytes at `offset`, panicking unless all are
            // within `length`, with the first offset past the end.
            inline std::size_t span(std::size_t length, int32_t offset, std::size_t width) {
                if (offset < 0) {
                    index_out_of_bounds<void>(offset, length);
                }
                std::size_t start = static_cast<std::size_t>(offset);
                if (start > length) {
                    index_out_of_bounds<void>(offset, length);
                }
                if (width > length - start) {
                    index_out_of_bounds<void>(static_cast<int32_t>(length), length);
                }
                return start;
            }

            inline int64_t checked(int64_t value, int64_t low, int64_t high, char const * width) {
                if (value < low || value > high) {
                    panic<void>("value " + std::to_string(value) + " out of range for " + width);
                }
                return value;
            }

            // `width` bytes at `at` as an unsigned number, big or little endian.
            inline uint64_t load(uint8_t const * at, std::size_t width, bool big) {
                uint64_t out = 0;
                if (big) {
                    for (std::size_t i = 0; i < width; ++i) {
                        out = (out << 8) | at[i];
                    }
                } else {
                    for (std::size_t i = width; i > 0; --i) {
                        out = (out << 8) | at[i - 1];
                    }
                }
                return out;
            }

            inline void store(uint8_t * at, std::size_t width, bool big, uint64_t value) {
                for (std::size_t i = 0; i < width; ++i) {
                    uint8_t low = static_cast<uint8_t>(value & 0xFF);
                    if (big) {
                        at[width - 1 - i] = low;
                    } else {
                        at[i] = low;
                    }
                    value >>= 8;
                }
            }

            inline uint64_t read(Bytes const & bytes, int32_t offset, std::size_t width, bool big) {
                std::size_t start = span(bytes->size(), offset, width);
                return load(bytes->data() + start, width, big);
            }

            inline void append(Builder const & builder, std::size_t width, bool big, uint64_t value) {
                uint8_t buffer[8];
                store(buffer, width, big, value);
                builder->insert(builder->end(), buffer, buffer + width);
            }

            inline uint8_t * place(Builder const & builder, int32_t offset, std::size_t width) {
                return builder->data() + span(builder->size(), offset, width);
            }

            inline uint64_t f64_bits(double value) {
                return static_cast<uint64_t>(Float64::toBits(value));
            }

            inline double from_f64_bits(uint64_t bits) {
                return Float64::fromBits(static_cast<int64_t>(bits));
            }

        }

        namespace Bytes {

            inline int32_t length(bytes_detail::Bytes const & bytes) {
                return static_cast<int32_t>(bytes->size());
            }

            inline int32_t get(bytes_detail::Bytes const & bytes, int32_t index) {
                return static_cast<int32_t>(bytes_detail::read(bytes, index, 1, true));
            }

            // Clamped as List's `slice` is.
            inline bytes_detail::Bytes slice(bytes_detail::Bytes const & bytes, int32_t begin, int32_t end_pos) {
                int32_t size = static_cast<int32_t>(bytes->size());
                begin = std::min(std::max(begin, 0), size);
                end_pos = std::min(std::max(end_pos, begin), size);
                if (begin == 0 && end_pos == size) {
                    return bytes;
                }
                return std::make_shared<std::vector<uint8_t> const>(bytes->begin() + begin, bytes->begin() + end_pos);
            }

            inline bytes_detail::Bytes concat(std::shared_ptr<std::vector<bytes_detail::Bytes>> const & parts) {
                std::vector<uint8_t> out;
                for (bytes_detail::Bytes const & part : *parts) {
                    out.insert(out.end(), part->begin(), part->end());
                }
                return std::make_shared<std::vector<uint8_t> const>(std::move(out));
            }

            inline bool eq(bytes_detail::Bytes const & a, bytes_detail::Bytes const & b) {
                return a == b || *a == *b;
            }

            inline bytes_detail::Bytes fromHost(bytes_detail::Bytes const & bytes) {
                return std::make_shared<std::vector<uint8_t> const>(*bytes);
            }

            inline int32_t getU8(bytes_detail::Bytes const & b, int32_t offset) {
                return static_cast<int32_t>(bytes_detail::read(b, offset, 1, true));
            }

            inline int32_t getI8(bytes_detail::Bytes const & b, int32_t offset) {
                return static_cast<int8_t>(bytes_detail::read(b, offset, 1, true));
            }

            inline int32_t getU16Be(bytes_detail::Bytes const & b, int32_t offset) {
                return static_cast<int32_t>(bytes_detail::read(b, offset, 2, true));
            }

            inline int32_t getU16Le(bytes_detail::Bytes const & b, int32_t offset) {
                return static_cast<int32_t>(bytes_detail::read(b, offset, 2, false));
            }

            inline int32_t getI16Be(bytes_detail::Bytes const & b, int32_t offset) {
                return static_cast<int16_t>(bytes_detail::read(b, offset, 2, true));
            }

            inline int32_t getI16Le(bytes_detail::Bytes const & b, int32_t offset) {
                return static_cast<int16_t>(bytes_detail::read(b, offset, 2, false));
            }

            inline int32_t getI32Be(bytes_detail::Bytes const & b, int32_t offset) {
                return static_cast<int32_t>(bytes_detail::read(b, offset, 4, true));
            }

            inline int32_t getI32Le(bytes_detail::Bytes const & b, int32_t offset) {
                return static_cast<int32_t>(bytes_detail::read(b, offset, 4, false));
            }

            inline int64_t getU32Be(bytes_detail::Bytes const & b, int32_t offset) {
                return static_cast<int64_t>(bytes_detail::read(b, offset, 4, true));
            }

            inline int64_t getU32Le(bytes_detail::Bytes const & b, int32_t offset) {
                return static_cast<int64_t>(bytes_detail::read(b, offset, 4, false));
            }

            inline int64_t getI64Be(bytes_detail::Bytes const & b, int32_t offset) {
                return static_cast<int64_t>(bytes_detail::read(b, offset, 8, true));
            }

            inline int64_t getI64Le(bytes_detail::Bytes const & b, int32_t offset) {
                return static_cast<int64_t>(bytes_detail::read(b, offset, 8, false));
            }

            inline double getF64Be(bytes_detail::Bytes const & b, int32_t offset) {
                return bytes_detail::from_f64_bits(bytes_detail::read(b, offset, 8, true));
            }

            inline double getF64Le(bytes_detail::Bytes const & b, int32_t offset) {
                return bytes_detail::from_f64_bits(bytes_detail::read(b, offset, 8, false));
            }

            // A Str is UTF-8 already.
            inline bytes_detail::Bytes toUtf8(Str const & text) {
                uint8_t const * at = reinterpret_cast<uint8_t const *>(text.data());
                return std::make_shared<std::vector<uint8_t> const>(at, at + text.size());
            }

            inline Str fromValidUtf8(bytes_detail::Bytes const & bytes, int32_t begin, int32_t end_pos) {
                char const * at = reinterpret_cast<char const *>(bytes->data());
                return Str(at + begin, static_cast<std::size_t>(end_pos - begin));
            }

        }

        namespace BytesBuilder {

            inline bytes_detail::Builder make() {
                return std::make_shared<std::vector<uint8_t>>();
            }

            inline int32_t length(bytes_detail::Builder const & b) {
                return static_cast<int32_t>(b->size());
            }

            inline void append(bytes_detail::Builder const & b, bytes_detail::Bytes const & bytes) {
                b->insert(b->end(), bytes->begin(), bytes->end());
            }

            inline void appendUtf8(bytes_detail::Builder const & b, Str const & text) {
                b->insert(b->end(), text.begin(), text.end());
            }

            inline bytes_detail::Bytes toBytes(bytes_detail::Builder const & b) {
                return std::make_shared<std::vector<uint8_t> const>(*b);
            }

            inline void appendU8(bytes_detail::Builder const & b, int32_t value) {
                bytes_detail::append(b, 1, true, static_cast<uint64_t>(bytes_detail::checked(value, 0, 0xFF, "u8")));
            }

            inline void appendI8(bytes_detail::Builder const & b, int32_t value) {
                bytes_detail::append(b, 1, true, static_cast<uint64_t>(bytes_detail::checked(value, -0x80, 0x7F, "i8")));
            }

            inline void appendU16Be(bytes_detail::Builder const & b, int32_t value) {
                bytes_detail::append(b, 2, true, static_cast<uint64_t>(bytes_detail::checked(value, 0, 0xFFFF, "u16")));
            }

            inline void appendU16Le(bytes_detail::Builder const & b, int32_t value) {
                bytes_detail::append(b, 2, false, static_cast<uint64_t>(bytes_detail::checked(value, 0, 0xFFFF, "u16")));
            }

            inline void appendI16Be(bytes_detail::Builder const & b, int32_t value) {
                bytes_detail::append(b, 2, true, static_cast<uint64_t>(bytes_detail::checked(value, -0x8000, 0x7FFF, "i16")));
            }

            inline void appendI16Le(bytes_detail::Builder const & b, int32_t value) {
                bytes_detail::append(b, 2, false, static_cast<uint64_t>(bytes_detail::checked(value, -0x8000, 0x7FFF, "i16")));
            }

            inline void appendI32Be(bytes_detail::Builder const & b, int32_t value) {
                bytes_detail::append(b, 4, true, static_cast<uint64_t>(static_cast<int64_t>(value)));
            }

            inline void appendI32Le(bytes_detail::Builder const & b, int32_t value) {
                bytes_detail::append(b, 4, false, static_cast<uint64_t>(static_cast<int64_t>(value)));
            }

            inline void appendU32Be(bytes_detail::Builder const & b, int64_t value) {
                bytes_detail::append(b, 4, true, static_cast<uint64_t>(bytes_detail::checked(value, 0, 0xFFFFFFFF, "u32")));
            }

            inline void appendU32Le(bytes_detail::Builder const & b, int64_t value) {
                bytes_detail::append(b, 4, false, static_cast<uint64_t>(bytes_detail::checked(value, 0, 0xFFFFFFFF, "u32")));
            }

            inline void appendI64Be(bytes_detail::Builder const & b, int64_t value) {
                bytes_detail::append(b, 8, true, static_cast<uint64_t>(value));
            }

            inline void appendI64Le(bytes_detail::Builder const & b, int64_t value) {
                bytes_detail::append(b, 8, false, static_cast<uint64_t>(value));
            }

            inline void appendF64Be(bytes_detail::Builder const & b, double value) {
                bytes_detail::append(b, 8, true, bytes_detail::f64_bits(value));
            }

            inline void appendF64Le(bytes_detail::Builder const & b, double value) {
                bytes_detail::append(b, 8, false, bytes_detail::f64_bits(value));
            }

            inline void setU8(bytes_detail::Builder const & b, int32_t offset, int32_t value) {
                uint8_t * at = bytes_detail::place(b, offset, 1);
                bytes_detail::store(at, 1, true, static_cast<uint64_t>(bytes_detail::checked(value, 0, 0xFF, "u8")));
            }

            inline void setI8(bytes_detail::Builder const & b, int32_t offset, int32_t value) {
                uint8_t * at = bytes_detail::place(b, offset, 1);
                bytes_detail::store(at, 1, true, static_cast<uint64_t>(bytes_detail::checked(value, -0x80, 0x7F, "i8")));
            }

            inline void setU16Be(bytes_detail::Builder const & b, int32_t offset, int32_t value) {
                uint8_t * at = bytes_detail::place(b, offset, 2);
                bytes_detail::store(at, 2, true, static_cast<uint64_t>(bytes_detail::checked(value, 0, 0xFFFF, "u16")));
            }

            inline void setU16Le(bytes_detail::Builder const & b, int32_t offset, int32_t value) {
                uint8_t * at = bytes_detail::place(b, offset, 2);
                bytes_detail::store(at, 2, false, static_cast<uint64_t>(bytes_detail::checked(value, 0, 0xFFFF, "u16")));
            }

            inline void setI16Be(bytes_detail::Builder const & b, int32_t offset, int32_t value) {
                uint8_t * at = bytes_detail::place(b, offset, 2);
                bytes_detail::store(at, 2, true, static_cast<uint64_t>(bytes_detail::checked(value, -0x8000, 0x7FFF, "i16")));
            }

            inline void setI16Le(bytes_detail::Builder const & b, int32_t offset, int32_t value) {
                uint8_t * at = bytes_detail::place(b, offset, 2);
                bytes_detail::store(at, 2, false, static_cast<uint64_t>(bytes_detail::checked(value, -0x8000, 0x7FFF, "i16")));
            }

            inline void setI32Be(bytes_detail::Builder const & b, int32_t offset, int32_t value) {
                bytes_detail::store(bytes_detail::place(b, offset, 4), 4, true, static_cast<uint64_t>(static_cast<int64_t>(value)));
            }

            inline void setI32Le(bytes_detail::Builder const & b, int32_t offset, int32_t value) {
                bytes_detail::store(bytes_detail::place(b, offset, 4), 4, false, static_cast<uint64_t>(static_cast<int64_t>(value)));
            }

            inline void setU32Be(bytes_detail::Builder const & b, int32_t offset, int64_t value) {
                uint8_t * at = bytes_detail::place(b, offset, 4);
                bytes_detail::store(at, 4, true, static_cast<uint64_t>(bytes_detail::checked(value, 0, 0xFFFFFFFF, "u32")));
            }

            inline void setU32Le(bytes_detail::Builder const & b, int32_t offset, int64_t value) {
                uint8_t * at = bytes_detail::place(b, offset, 4);
                bytes_detail::store(at, 4, false, static_cast<uint64_t>(bytes_detail::checked(value, 0, 0xFFFFFFFF, "u32")));
            }

            inline void setI64Be(bytes_detail::Builder const & b, int32_t offset, int64_t value) {
                bytes_detail::store(bytes_detail::place(b, offset, 8), 8, true, static_cast<uint64_t>(value));
            }

            inline void setI64Le(bytes_detail::Builder const & b, int32_t offset, int64_t value) {
                bytes_detail::store(bytes_detail::place(b, offset, 8), 8, false, static_cast<uint64_t>(value));
            }

            inline void setF64Be(bytes_detail::Builder const & b, int32_t offset, double value) {
                bytes_detail::store(bytes_detail::place(b, offset, 8), 8, true, bytes_detail::f64_bits(value));
            }

            inline void setF64Le(bytes_detail::Builder const & b, int32_t offset, double value) {
                bytes_detail::store(bytes_detail::place(b, offset, 8), 8, false, bytes_detail::f64_bits(value));
            }

        }

    }
}
