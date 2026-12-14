// Walks given what Temper code can't give them, for `functional.rs`'s
// `host_walks`, under AddressSanitizer: a `MapBuilder`, which is a
// `Map`'s C++ type, walked by `forEach` and `toListWith` while the
// callback adds keys, which once moved the keys out from under the walk,
// and a string walked by `forEach` while the callback reassigns the
// variable it was given, which once read past the new string's end.
#include "temper-core/map_builder.hpp"
#include "temper-core/mapped.hpp"
#include "temper-core/str.hpp"
#include "temper-core/string.hpp"
#include <cstdio>
#include <string>

namespace core = temper::core;

int main() {
    // Keys made at run time, so a key read from freed storage is a use
    // after free; enough of them that adding reallocates the keys.
    auto key = [](int i) { return core::Str("key number " + std::to_string(i)); };
    auto m = std::make_shared<core::Mapped::Ordered<core::Str, int32_t>>();
    for (int i = 0; i < 4; ++i) {
        core::MapBuilder::set(m, key(i), i);
    }
    int32_t sum = 0;
    core::Mapped::forEach(m, [&](const core::Str& k, int32_t v) {
        if (core::Mapped::length(m) < 40) {
            core::MapBuilder::set(m, key(v + 4), v + 4);
        }
        sum += v + static_cast<int32_t>(k.size());
    });
    auto seen = core::Mapped::toListWith(m, [&](const core::Str& k, int32_t v) {
        if (core::Mapped::length(m) < 80) {
            core::MapBuilder::set(m, key(v + 40), v + 40);
        }
        return static_cast<int32_t>(k.size());
    });
    std::printf("map %d %d %d\n", sum, static_cast<int>(seen->size()), core::Mapped::length(m));

    core::Str text = std::string(100, 'a');
    int32_t walked = 0;
    core::String::forEach(text, [&](int32_t) {
        text = core::Str(std::string(2, 'b'));
        walked += 1;
    });
    std::printf("string %d %s\n", walked, text.c_str());
    return 0;
}
