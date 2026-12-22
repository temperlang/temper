#pragma once
// What `library.cpp` defines and `host.cpp` calls, as a generated
// library's header declares its functions.

#include <temper-core/core.hpp>

#include <cstdint>
#include <memory>
#include <string>
#include <type_traits>
#include <utility>

namespace mixed {

    namespace core = temper::core;

    core::Expected<int32_t, core::Never> half(int32_t n);

    core::Expected<int32_t, int32_t> positive(int32_t n);

    core::Expected<std::string, std::shared_ptr<std::string>> named(bool ok);

    core::Expected<void, int32_t> checked(bool ok);

    core::Expected<void, core::Never> done();

    // `positive(n)`, through a type shaped like `std::expected` and back.
    core::Expected<int32_t, int32_t> shaped(int32_t n);

    // The run-time type name of `Expected<int32_t, int32_t>` as the
    // library sees it.
    const char* libraryExpected();

    // Whether `core::to_std` takes an `X`, which it does only where
    // `std::expected` exists: found by argument-dependent lookup, so it
    // needs no declaration where there's none.
    template<class X, class = void>
    struct HasToStd : std::false_type {};

    template<class X>
    struct HasToStd<X, decltype(static_cast<void>(to_std(std::declval<X>())))>
        : std::true_type {};

}
