#pragma once

// The C++ backend returns errors as `temper::core::Expected`, `NotFound`
// the library's own error struct, a `shared_ptr` made by `make` as any
// class's.

#include <cstdint>
#include <memory>
#include <string>

namespace host_declared_errors {
namespace _connected {

inline temper::core::Expected<std::int32_t, std::shared_ptr<NotFound>> hostLookup(
    const std::string& key) {
    if (key == "a") {
        return 1;
    }
    return temper::core::unexpected(NotFound::make(key));
}

} // namespace _connected
} // namespace host_declared_errors
