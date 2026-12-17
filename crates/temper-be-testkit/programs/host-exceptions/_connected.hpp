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

// A promise host code breaks as Temper does, as C++ has no exception of a
// promise's.
inline std::shared_ptr<temper::core::Promise<std::int32_t>> hostBroken() {
    auto broken = temper::core::PromiseBuilderNs::make<std::int32_t>();
    temper::core::breakpromise(broken);
    return temper::core::getpromise(broken);
}

} // namespace _connected
} // namespace host_exceptions
