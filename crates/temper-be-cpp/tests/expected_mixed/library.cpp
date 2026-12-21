// The library half of `functional.rs`'s `expected_mixed`: built as C++14,
// as a generated library's CMakeLists.txt builds it, and linked into
// `host.cpp`, built at a later standard. Both must see the same
// `Expected`, or results cross between them in the wrong layout or
// calling convention.

#include "mixed.hpp"

#include <typeinfo>

namespace mixed {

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

    const char* libraryExpected() {
        return typeid(core::Expected<int32_t, int32_t>).name();
    }

}
