// The library half of `functional.rs`'s `expected_mixed`: built as C++14,
// as a generated library's CMakeLists.txt builds it, and linked into
// `host.cpp`, built at a later standard. Both must see the same
// `Expected`, or results cross between them in the wrong layout or
// calling convention. At C++14 there's no `std::expected`, so no
// `to_std`; but `Expected`'s members are the same at every standard, so
// they convert to and from a type shaped like it here too.

#include "mixed.hpp"

#include <type_traits>
#include <typeinfo>

namespace mixed {

    namespace {

        // The failure `Shaped` holds, as `std::unexpected` is.
        template<class E>
        struct ShapedError {
            explicit ShapedError(E e) : error(e) {}

            E error;
        };

        // A type shaped like `std::expected` (as tl::expected is, at
        // C++14), which `Expected`'s members convert to and from at
        // every standard, since they're the same members everywhere.
        template<class T, class E>
        class Shaped {
        public:
            using value_type = T;
            using error_type = E;
            using unexpected_type = ShapedError<E>;

            Shaped(T value) : has_(true), value_(value), error_() {}

            Shaped(unexpected_type failure) : has_(false), value_(), error_(failure.error) {}

            bool has_value() const {
                return has_;
            }

            const T& operator*() const {
                return value_;
            }

            const E& error() const {
                return error_;
            }

        private:
            bool has_;
            T value_;
            E error_;
        };

        // `Shaped` without `has_value()`, which isn't shaped like
        // `std::expected`, so `Expected` doesn't convert to or from it.
        template<class T, class E>
        class Hollow {
        public:
            using value_type = T;
            using error_type = E;
            using unexpected_type = ShapedError<E>;

            Hollow(T value) : value_(value) {}

            Hollow(unexpected_type failure) : value_(failure.error) {}

            const T& operator*() const {
                return value_;
            }

            const E& error() const {
                return value_;
            }

        private:
            T value_;
        };

    }

    using Int = core::Expected<int32_t, int32_t>;

    static_assert(!std::is_convertible<Int, Hollow<int32_t, int32_t>>::value, "none to Hollow");
    static_assert(!std::is_constructible<Int, Hollow<int32_t, int32_t>>::value, "none from it");

    static_assert(!HasToStd<Int>::value, "no to_std without std::expected");
    static_assert(std::is_convertible<Int, Shaped<int32_t, int32_t>>::value, "implicit to Shaped");
    static_assert(!std::is_convertible<Shaped<int32_t, int32_t>, Int>::value, "explicit from it");
    static_assert(std::is_constructible<Int, Shaped<int32_t, int32_t>>::value, "from Shaped");
    static_assert(
        !std::is_convertible<Int, core::Expected<int64_t, int32_t>>::value,
        "none between the runtime's own");

    core::Expected<int32_t, core::Never> half(int32_t n) {
        return n / 2;
    }

    core::Expected<int32_t, int32_t> positive(int32_t n) {
        if (n > 0) {
            return n;
        }
        return core::unexpected(n);
    }

    core::Expected<std::string, std::shared_ptr<std::string>> named(bool ok) {
        if (ok) {
            return std::string("named");
        }
        return core::unexpected(std::make_shared<std::string>("unnamed"));
    }

    core::Expected<void, int32_t> checked(bool ok) {
        if (ok) {
            return {};
        }
        return core::unexpected(7);
    }

    core::Expected<void, core::Never> done() {
        return {};
    }

    Int shaped(int32_t n) {
        Shaped<int32_t, int32_t> result = positive(n);
        return Int(result);
    }

    const char* libraryExpected() {
        return typeid(core::Expected<int32_t, int32_t>).name();
    }

}
