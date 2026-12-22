#pragma once
// Declared failures' results (RFC 164): a function that declares a failure
// type returns `Expected<T, E>`, its value or its failure, never throwing
// it. It's this file's own type, in C++14, with C++23's `std::expected`
// names and behavior for what it has:
//
// - `Expected<T, E>` (and `Expected<void, E>`), made from a value that
//   converts to `T`, or from an `Unexpected<G>` whose error converts to
//   `E`; copied, moved, and assigned; `has_value()`; `value()`, which
//   throws `BadExpectedAccess<E>` (C++23's `std::bad_expected_access<E>`)
//   where there's none; `*` and `->`, which don't check, as std's don't;
//   `error()`, only where there's no value; and `value_or(default)`.
// - No conversion to `bool`, which std's has: `std::expected<bool, E>
//   s(result)` would take it as the value, and `if (result)` is easily
//   misread where the value is a `bool`. Test with `has_value()`.
// - `Unexpected<E>`, a failure on its way into an `Expected`, and
//   `unexpected(e)`, which makes one, as C++17's deduction makes
//   `std::unexpected(e)`.
//
// It's the same type at every standard, never `std::expected` even where
// that exists: a library builds as C++14, and host code including its
// headers may build as C++23, so both must see one type, or the build
// links (return types aren't in mangled names) and then misreads results.
// A value is held in place, so the success path allocates nothing.
//
// So it converts to and from `std::expected` without naming it: to any
// type shaped like it (declaring `value_type`, `error_type`, and
// `unexpected_type`, with `has_value()`, as std's and tl::expected do),
// implicitly, where its value and error convert to that type's, as
// std's own conversions are implicit only then; and from one, explicitly,
// copying an lvalue and moving an rvalue; `Expected<T, Never>` converts
// to one with any error. As with std's, a value type that takes anything
// (`std::any`) takes a whole `Expected` as its value. Its tokens are the same in every translation
// unit, at every standard, so the class has no `#if`. Where
// `std::expected` exists (`__cpp_lib_expected`, as in C++23),
// `to_std(result)` and `from_std(result)` spell the same conversions out,
// deducing the types.

#include <cstdlib>
#include <exception>
#include <new>
#include <type_traits>
#include <utility>
#include "base_types.hpp"
#if defined(__has_include)
#if __has_include(<version>)
#include <version>
#endif
#endif
#if defined(__cpp_lib_expected)
#include <expected>
#endif

namespace temper {
    namespace core {

        // A failure on its way into an `Expected`.
        template<class E>
        class Unexpected {
        public:
            explicit Unexpected(const E& error) : error_(error) {}

            explicit Unexpected(E&& error) : error_(std::move(error)) {}

            const E& error() const & noexcept {
                return error_;
            }

            E& error() & noexcept {
                return error_;
            }

            E&& error() && noexcept {
                return std::move(error_);
            }

        private:
            E error_;
        };

        // What `value()` throws where there's no value, with the failure.
        template<class E>
        class BadExpectedAccess : public std::exception {
        public:
            explicit BadExpectedAccess(E error) : error_(std::move(error)) {}

            const char* what() const noexcept override {
                return "bad access to Expected without expected value";
            }

            const E& error() const & noexcept {
                return error_;
            }

        private:
            E error_;
        };

        template<class T, class E>
        class Expected;

        namespace expected_detail {

            template<class X>
            struct is_unexpected : std::false_type {};

            template<class E>
            struct is_unexpected<Unexpected<E>> : std::true_type {};

            template<class... Ts>
            struct voider {
                using type = void;
            };

            template<class X>
            struct is_own : std::false_type {};

            template<class T, class E>
            struct is_own<Expected<T, E>> : std::true_type {};

            // Whether `X` is shaped like `std::expected`, declaring
            // `value_type`, `error_type`, and `unexpected_type`, with
            // `has_value()` (as std's and tl::expected do), and isn't this
            // file's `Expected`.
            template<class X, class = void>
            struct is_other : std::false_type {};

            template<class X>
            struct is_other<
                X,
                typename voider<
                    typename X::value_type,
                    typename X::error_type,
                    typename X::unexpected_type,
                    decltype(std::declval<const X&>().has_value())>::type>
                : std::integral_constant<bool, !is_own<X>::value> {};

            // Whether an `X` can be made implicitly from a value of `V`, or
            // with none where `V` is `void`: `V` converts to its value
            // type, not just constructs one, as std's own conversion is
            // explicit otherwise (a `size_t` makes a `std::vector` of that
            // many).
            template<class X, class V, bool = std::is_void<V>::value>
            struct makes_value
                : std::integral_constant<
                      bool,
                      !std::is_void<typename X::value_type>::value
                          && std::is_convertible<V, typename X::value_type>::value
                          && std::is_constructible<X, V>::value> {};

            template<class X, class V>
            struct makes_value<X, V, true>
                : std::integral_constant<
                      bool,
                      std::is_void<typename X::value_type>::value
                          && std::is_default_constructible<X>::value> {};

            template<class G>
            using is_never = std::is_same<typename std::decay<G>::type, Never>;

            // Whether an `X` can be made implicitly from an error of `G`:
            // always for `Never`, which is never made, and otherwise
            // through `X::unexpected_type`, where `G` converts to its
            // error type, as for values.
            template<class X, class G>
            struct makes_error
                : std::integral_constant<
                      bool,
                      is_never<G>::value
                          || (std::is_convertible<G, typename X::error_type>::value
                              && std::is_constructible<typename X::unexpected_type, G>::value
                              && std::is_constructible<X, typename X::unexpected_type>::value)> {
            };

            // Whether an `Expected` holding a `V` (`void` for none) or a `G`
            // converts to `X`.
            template<class X, class V, class G, bool = is_other<X>::value>
            struct converts_to : std::false_type {};

            template<class X, class V, class G>
            struct converts_to<X, V, G, true>
                : std::integral_constant<
                      bool,
                      makes_value<X, V>::value && makes_error<X, G>::value> {};

            // Whether a `T` can be made from `*x` of an `X&&`, or there's
            // none of either, where `T` and `X`'s value type are `void`.
            template<class T, class X, class D = typename std::decay<X>::type>
            struct takes_value
                : std::integral_constant<
                      bool,
                      !std::is_void<typename D::value_type>::value
                          && std::is_constructible<T, decltype(*std::declval<X>())>::value> {
            };

            template<class X, class D>
            struct takes_value<void, X, D> : std::is_void<typename D::value_type> {};

            // Whether an `Expected<T, E>` is made from an `X&&` that isn't
            // itself a value of `T`: `T` from `*x` (none for `void`), and
            // `E` from `x.error()`.
            template<
                class T,
                class E,
                class X,
                bool = is_other<typename std::decay<X>::type>::value
                    && !std::is_convertible<X&&, T>::value>
            struct converts_from : std::false_type {};

            template<class T, class E, class X>
            struct converts_from<T, E, X, true>
                : std::integral_constant<
                      bool,
                      takes_value<T, X>::value
                          && std::is_constructible<
                              E, decltype(std::declval<X>().error())>::value> {};

            // An `X` holding `error`, as its `unexpected_type`; or for
            // `Never`, which is never made, nothing.
            template<class X, class G>
            X failed(G&& error, std::false_type) {
                return X(typename X::unexpected_type(std::forward<G>(error)));
            }

            template<class X, class G>
            [[noreturn]] X failed(G&&, std::true_type) {
                std::terminate();
            }

            template<class E>
            [[noreturn]] void bad_access(const E& error) {
#if defined(__cpp_exceptions) || defined(__EXCEPTIONS) || defined(_CPPUNWIND)
                throw BadExpectedAccess<E>(error);
#else
                static_cast<void>(error);
                std::abort();
#endif
            }

        }

        template<class T, class E>
        class Expected {
            template<class U>
            using from_value = typename std::enable_if<
                std::is_convertible<U&&, T>::value
                    && !std::is_same<typename std::decay<U>::type, Expected>::value
                    && !expected_detail::is_unexpected<typename std::decay<U>::type>::value,
                int>::type;

        public:
            using value_type = T;
            using error_type = E;
            using unexpected_type = Unexpected<E>;

            Expected() : has_(true) {
                new (&value_) T();
            }

            template<class U = T, from_value<U> = 0>
            Expected(U&& value) : has_(true) {
                new (&value_) T(std::forward<U>(value));
            }

            template<
                class G,
                typename std::enable_if<std::is_convertible<const G&, E>::value, int>::type = 0>
            Expected(const Unexpected<G>& failure) : has_(false) {
                new (&error_) E(failure.error());
            }

            template<
                class G,
                typename std::enable_if<std::is_convertible<G&&, E>::value, int>::type = 0>
            Expected(Unexpected<G>&& failure) : has_(false) {
                new (&error_) E(std::move(failure).error());
            }

            Expected(const Expected& other) : has_(other.has_) {
                if (has_) {
                    new (&value_) T(other.value_);
                } else {
                    new (&error_) E(other.error_);
                }
            }

            Expected(Expected&& other) noexcept(
                std::is_nothrow_move_constructible<T>::value
                && std::is_nothrow_move_constructible<E>::value)
                : has_(other.has_) {
                if (has_) {
                    new (&value_) T(std::move(other.value_));
                } else {
                    new (&error_) E(std::move(other.error_));
                }
            }

            // Made from a type shaped like `std::expected`, copied from an
            // lvalue, moved from an rvalue: `Expected<T, E>(std_result)`.
            template<
                class X,
                typename std::enable_if<
                    expected_detail::converts_from<T, E, X>::value,
                    int>::type = 0>
            explicit Expected(X&& other) : has_(other.has_value()) {
                if (has_) {
                    new (&value_) T(*std::forward<X>(other));
                } else {
                    new (&error_) E(std::forward<X>(other).error());
                }
            }

            ~Expected() {
                destroy();
            }

            // Copies first, so a copy that throws leaves this as it was.
            Expected& operator=(const Expected& other) {
                if (this != &other) {
                    Expected copy(other);
                    *this = std::move(copy);
                }
                return *this;
            }

            Expected& operator=(Expected&& other) noexcept(
                std::is_nothrow_move_constructible<T>::value
                && std::is_nothrow_move_constructible<E>::value) {
                if (this != &other) {
                    destroy();
                    has_ = other.has_;
                    if (has_) {
                        new (&value_) T(std::move(other.value_));
                    } else {
                        new (&error_) E(std::move(other.error_));
                    }
                }
                return *this;
            }

            bool has_value() const noexcept {
                return has_;
            }

            T& value() & {
                if (!has_) {
                    expected_detail::bad_access(error_);
                }
                return value_;
            }

            const T& value() const & {
                if (!has_) {
                    expected_detail::bad_access(error_);
                }
                return value_;
            }

            T&& value() && {
                if (!has_) {
                    expected_detail::bad_access(error_);
                }
                return std::move(value_);
            }

            T& operator*() & noexcept {
                return value_;
            }

            const T& operator*() const & noexcept {
                return value_;
            }

            T&& operator*() && noexcept {
                return std::move(value_);
            }

            T* operator->() noexcept {
                return &value_;
            }

            const T* operator->() const noexcept {
                return &value_;
            }

            E& error() & noexcept {
                return error_;
            }

            const E& error() const & noexcept {
                return error_;
            }

            E&& error() && noexcept {
                return std::move(error_);
            }

            template<class U>
            T value_or(U&& fallback) const & {
                return has_ ? value_ : static_cast<T>(std::forward<U>(fallback));
            }

            template<class U>
            T value_or(U&& fallback) && {
                return has_ ? std::move(value_) : static_cast<T>(std::forward<U>(fallback));
            }

            // As a type shaped like `std::expected` (its value made from
            // this one's, or its `unexpected_type` from this one's error),
            // implicitly, copied.
            template<
                class X,
                typename std::enable_if<
                    expected_detail::converts_to<X, const T&, const E&>::value,
                    int>::type = 0>
            operator X() const & {
                if (has_) {
                    return X(value_);
                }
                return expected_detail::failed<X>(error_, expected_detail::is_never<E>());
            }

            // As a type shaped like `std::expected`, moved.
            template<
                class X,
                typename std::enable_if<
                    expected_detail::converts_to<X, T&&, E&&>::value,
                    int>::type = 0>
            operator X() && {
                if (has_) {
                    return X(std::move(value_));
                }
                return expected_detail::failed<X>(
                    std::move(error_), expected_detail::is_never<E>());
            }

        private:
            void destroy() noexcept {
                if (has_) {
                    value_.~T();
                } else {
                    error_.~E();
                }
            }

            union {
                T value_;
                E error_;
            };
            bool has_;
        };

        // A function's result with no value: done, or its failure.
        template<class E>
        class Expected<void, E> {
        public:
            using value_type = void;
            using error_type = E;
            using unexpected_type = Unexpected<E>;

            Expected() noexcept : has_(true) {}

            template<
                class G,
                typename std::enable_if<std::is_convertible<const G&, E>::value, int>::type = 0>
            Expected(const Unexpected<G>& failure) : has_(false) {
                new (&error_) E(failure.error());
            }

            template<
                class G,
                typename std::enable_if<std::is_convertible<G&&, E>::value, int>::type = 0>
            Expected(Unexpected<G>&& failure) : has_(false) {
                new (&error_) E(std::move(failure).error());
            }

            Expected(const Expected& other) : has_(other.has_) {
                if (!has_) {
                    new (&error_) E(other.error_);
                }
            }

            Expected(Expected&& other) noexcept(std::is_nothrow_move_constructible<E>::value)
                : has_(other.has_) {
                if (!has_) {
                    new (&error_) E(std::move(other.error_));
                }
            }

            template<
                class X,
                typename std::enable_if<
                    expected_detail::converts_from<void, E, X>::value,
                    int>::type = 0>
            explicit Expected(X&& other) : has_(other.has_value()) {
                if (!has_) {
                    new (&error_) E(std::forward<X>(other).error());
                }
            }

            ~Expected() {
                destroy();
            }

            Expected& operator=(const Expected& other) {
                if (this != &other) {
                    Expected copy(other);
                    *this = std::move(copy);
                }
                return *this;
            }

            Expected& operator=(Expected&& other) noexcept(
                std::is_nothrow_move_constructible<E>::value) {
                if (this != &other) {
                    destroy();
                    has_ = other.has_;
                    if (!has_) {
                        new (&error_) E(std::move(other.error_));
                    }
                }
                return *this;
            }

            bool has_value() const noexcept {
                return has_;
            }

            void value() const & {
                if (!has_) {
                    expected_detail::bad_access(error_);
                }
            }

            void value() && {
                if (!has_) {
                    expected_detail::bad_access(error_);
                }
            }

            void operator*() const noexcept {}

            template<
                class X,
                typename std::enable_if<
                    expected_detail::converts_to<X, void, const E&>::value,
                    int>::type = 0>
            operator X() const & {
                if (has_) {
                    return X();
                }
                return expected_detail::failed<X>(error_, expected_detail::is_never<E>());
            }

            template<
                class X,
                typename std::enable_if<
                    expected_detail::converts_to<X, void, E&&>::value,
                    int>::type = 0>
            operator X() && {
                if (has_) {
                    return X();
                }
                return expected_detail::failed<X>(
                    std::move(error_), expected_detail::is_never<E>());
            }

            E& error() & noexcept {
                return error_;
            }

            const E& error() const & noexcept {
                return error_;
            }

            E&& error() && noexcept {
                return std::move(error_);
            }

        private:
            void destroy() noexcept {
                if (!has_) {
                    error_.~E();
                }
            }

            union {
                E error_;
            };
            bool has_;
        };

        // `Unexpected<E>` of a failure, its type deduced, as C++17 deduces
        // `std::unexpected(e)`'s: `return core::unexpected(NotFound::make(key));`.
        template<class E>
        Unexpected<typename std::decay<E>::type> unexpected(E&& error) {
            return Unexpected<typename std::decay<E>::type>(std::forward<E>(error));
        }

#if defined(__cpp_lib_expected)

        // `result` as a `std::expected`, as its conversion makes one, spelled
        // out: copied from an lvalue, moved from an rvalue.
        template<class T, class E>
        std::expected<T, E> to_std(const Expected<T, E>& result) {
            return result;
        }

        template<class T, class E>
        std::expected<T, E> to_std(Expected<T, E>&& result) {
            return std::move(result);
        }

        // A `std::expected` as this file's `Expected`, as its constructor
        // makes one, its type deduced: copied, or moved.
        template<class T, class E>
        Expected<T, E> from_std(const std::expected<T, E>& result) {
            return Expected<T, E>(result);
        }

        template<class T, class E>
        Expected<T, E> from_std(std::expected<T, E>&& result) {
            return Expected<T, E>(std::move(result));
        }

#endif

    }
}
