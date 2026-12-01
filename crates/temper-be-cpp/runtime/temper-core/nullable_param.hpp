#pragma once
#include <memory>
#include <type_traits>
#include "temper_panic.hpp"

namespace temper {
    namespace core {

        // Whether a value is one: a null `shared_ptr`, a class's null, is
        // none, as Temper's `C??` is `C?`.
        template<class T>
        inline bool nullable_present(const T&) {
            return true;
        }

        template<class U>
        inline bool nullable_present(const std::shared_ptr<U>& p) {
            return p != nullptr;
        }

        template<class T>
        struct NullableParam;

        // Whether a type is a `NullableParam`, so its own none stands
        // for an outer one, as Temper's `T??` is `T?`.
        template<class T>
        struct is_nullable_param : std::false_type {};

        template<class U>
        struct is_nullable_param<NullableParam<U>> : std::true_type {};

        template<class T>
        struct NullableParam {
            T value;
            bool has_value;

            NullableParam() : value(), has_value(false) {}

            NullableParam(const NullableParam& other) : value(other.value), has_value(other.has_value) {}

            NullableParam(NullableParam&& other) : value(std::move(other.value)), has_value(other.has_value) {}

            NullableParam(const T& v) : value(v), has_value(nullable_present(value)) {}

            NullableParam(T&& v) : value(std::move(v)), has_value(nullable_present(value)) {}

            NullableParam(std::nullptr_t) : value(), has_value(false) {}

            template<
                class U,
                typename std::enable_if<
                    std::is_convertible<U, T>::value
                    && !std::is_same<typename std::decay<U>::type, T>::value
                    && !std::is_same<typename std::decay<U>::type, NullableParam<T>>::value,
                    int
                >::type = 0
            >
            NullableParam(U&& v) : value(std::forward<U>(v)), has_value(nullable_present(value)) {}

            NullableParam& operator=(const NullableParam& other) {
                value = other.value;
                has_value = other.has_value;
                return *this;
            }

            NullableParam& operator=(NullableParam&& other) {
                value = std::move(other.value);
                has_value = other.has_value;
                return *this;
            }

            NullableParam& operator=(const T& v) {
                value = v;
                has_value = nullable_present(value);
                return *this;
            }

            NullableParam& operator=(T&& v) {
                value = std::move(v);
                has_value = nullable_present(value);
                return *this;
            }

            NullableParam& operator=(std::nullptr_t) {
                value = T();
                has_value = false;
                return *this;
            }

            template<
                class U,
                typename std::enable_if<
                    std::is_convertible<U, T>::value
                    && !std::is_same<typename std::decay<U>::type, T>::value
                    && !std::is_same<typename std::decay<U>::type, NullableParam<T>>::value,
                    int
                >::type = 0
            >
            NullableParam& operator=(U&& v) {
                value = std::forward<U>(v);
                has_value = nullable_present(value);
                return *this;
            }

            operator T() const {
                if (!has_value) {
                    return none(is_nullable_param<T>());
                }
                return value;
            }

            // A `T?` whose `T` is nullable: none is the inner none.
            static T none(std::true_type) {
                return T();
            }

            static T none(std::false_type) {
                return panic<T>("accessing null NullableParam");
            }

            bool operator==(const NullableParam& other) const {
                if (!has_value && !other.has_value) {
                    return true;
                }
                if (!has_value || !other.has_value) {
                    return false;
                }
                return value == other.value;
            }

            bool operator!=(const NullableParam& other) const {
                return !(*this == other);
            }

            bool operator==(const T& other) const {
                if (!has_value) {
                    return false;
                }
                return value == other;
            }

            bool operator!=(const T& other) const {
                return !(*this == other);
            }

            bool operator==(std::nullptr_t) const {
                return !has_value;
            }

            bool operator!=(std::nullptr_t) const {
                return has_value;
            }
        };

        // A `NullableParam` of none is none too: a `T?` whose `T` is
        // nullable, as `OrNullJsonAdapter`'s `decodeFromJson`.
        template<class U>
        inline bool nullable_present(const NullableParam<U>& p) {
            return p.has_value;
        }

        template<class T>
        bool operator==(const T& a, const NullableParam<T>& b) {
            return b == a;
        }

        template<class T>
        bool operator!=(const T& a, const NullableParam<T>& b) {
            return b != a;
        }

    }
}
