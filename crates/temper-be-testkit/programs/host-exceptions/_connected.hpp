#pragma once

#include <cstdint>
#include <memory>
#include <stdexcept>

namespace host_exceptions {
namespace _connected {

// A host's exception, which passes every handler, as C++'s errors are
// values.
inline temper::core::Expected<std::int32_t, std::shared_ptr<Oops>> hostFails(std::int32_t) {
    throw std::runtime_error("host io failed");
}

} // namespace _connected
} // namespace host_exceptions
