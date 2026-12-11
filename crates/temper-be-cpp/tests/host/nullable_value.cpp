// The runtime's `value_of` of a temporary `Nullable`, for `functional.rs`'s
// `nullable_value_of_temporary`, built with AddressSanitizer: a reference
// kept past the statement must not point into the temporary, so its value
// is moved out, while a variable's is read in place.
#include "temper-core/nullable_param.hpp"
#include <cstdio>
#include <memory>
#include <string>

namespace core = temper::core;

template<class T>
core::Nullable<T> some(T x) {
    return core::Nullable<T>(std::move(x));
}

int main() {
    // Longer than any short-string buffer, so it lives on the heap.
    std::string const long_text(40, 'x');
    auto const& s = core::value_of<std::string>(some(long_text));
    auto const& p = core::value_of<std::shared_ptr<std::string>>(
        some(std::make_shared<std::string>(long_text))
    );
    auto const& n = core::value_of<core::NullableParam<std::string>>(
        some(core::NullableParam<std::string>(long_text))
    );
    core::Nullable<std::string> kept = some(long_text);
    auto const& k = core::value_of<std::string>(kept);
    std::printf(
        "%zu %zu %zu %d\n", s.size(), p->size(), n.value.size(), &k == &kept.value
    );
    return 0;
}
