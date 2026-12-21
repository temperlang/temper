// Walks given what Temper code can't give them, for `functional.rs`'s
// `host_walks`, under AddressSanitizer: a `MapBuilder`, which is a
// `Map`'s C++ type, walked by `forEach` and `toListWith` while the
// callback adds keys, which once moved the keys out from under the walk,
// a string walked by `forEach` while the callback reassigns the
// variable it was given, which once read past the new string's end, and
// a list's `items` walked by a range-for while the loop grows and
// reassigns the variable it walks, or shrinks a builder.
#include "temper-core/list.hpp"
#include "temper-core/list_builder.hpp"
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

    // `items` keeps the list it was given for the loop, reading it by
    // index while the index is less than its length: one grown as it's
    // walked is walked to its new end, though the variable that held it
    // holds another now, and one shrunk ends early.
    auto words = [](int n) {
        auto b = core::ListBuilder::make<core::Str>();
        for (int i = 0; i < n; ++i) {
            core::ListBuilder::add(b, core::Str("word " + std::to_string(i)));
        }
        return b;
    };
    auto held = words(2);
    std::string grown;
    for (core::Str s : core::List::items(held)) {
        if (grown.empty()) {
            core::ListBuilder::add(held, core::Str(std::string("added")));
        }
        grown += std::string(grown.empty() ? "" : ",") + s.c_str();
        held = words(1);
    }
    auto shrinking = words(4);
    std::string shrunk;
    for (core::Str s : core::List::items(shrinking)) {
        core::ListBuilder::removeLast(shrinking);
        shrunk += std::string(shrunk.empty() ? "" : ",") + s.c_str();
    }
    int32_t none = 0;
    for (core::Str s : core::List::items(core::List::make<core::Str>())) {
        none += static_cast<int32_t>(s.size());
    }
    std::printf("items %s; %s; %d\n", grown.c_str(), shrunk.c_str(), none);
    return 0;
}
