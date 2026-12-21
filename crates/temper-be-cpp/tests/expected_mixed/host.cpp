// The host half of `functional.rs`'s `expected_mixed`, built at a later
// standard than `library.cpp`'s C++14: it reads the library's results
// and checks both name the same `Expected`.

#include "mixed.hpp"

#include <cstring>
#include <iostream>
#include <typeinfo>

int main() {
    using namespace mixed;
    std::cout << "half " << *half(9) << "\n";
    auto yes = positive(3);
    auto no = positive(-4);
    std::cout << "positive " << yes.has_value() << " " << *yes << " " << no.has_value() << " "
              << no.error() << "\n";
    auto ok = named(true);
    auto bad = named(false);
    std::cout << "named " << *ok << " " << *bad.error() << "\n";
    const char* host = typeid(core::Expected<int32_t, int32_t>).name();
    std::cout << "same type " << (std::strcmp(host, libraryExpected()) == 0) << "\n";
    return 0;
}
