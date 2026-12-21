#pragma once
// What `library.cpp` defines and `host.cpp` calls, as a generated
// library's header declares its functions.

#include <temper-core/core.hpp>

#include <cstdint>
#include <memory>
#include <string>

namespace mixed {

    namespace core = temper::core;

    core::Expected<int32_t, core::Never> half(int32_t n);

    core::Expected<int32_t, int32_t> positive(int32_t n);

    core::Expected<std::string, std::shared_ptr<std::string>> named(bool ok);

    // The run-time type name of `Expected<int32_t, int32_t>` as the
    // library sees it.
    const char* libraryExpected();

}
