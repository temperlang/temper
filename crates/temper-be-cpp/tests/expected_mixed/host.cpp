// The host half of `functional.rs`'s `expected_mixed`, built at a later
// standard than `library.cpp`'s C++14: it reads the library's results
// and checks both name the same `Expected`; and where `std::expected`
// exists, converts results to it and back.

#include "mixed.hpp"

#include <cstring>
#include <iostream>
#include <typeinfo>
#include <utility>
#if defined(__has_include)
#if __has_include(<version>)
#include <version>
#endif
#endif

#if defined(__cpp_lib_expected)

// `core::to_std` and `core::from_std`, copying from lvalues and moving
// from rvalues, with values, errors, `void`, and `Never`.
static void convert() {
    using namespace mixed;
    static_assert(HasToStd<core::Expected<int32_t, int32_t>>::value, "to_std with std::expected");
    auto no = positive(-4);
    std::expected<int32_t, int32_t> yes = core::to_std(positive(3));
    std::expected<int32_t, int32_t> copied = core::to_std(no);
    std::cout << "to_std " << *yes << " " << copied.error() << " " << no.error() << "\n";
    core::Expected<int32_t, int32_t> back = core::from_std(copied);
    core::Expected<int32_t, int32_t> eight = core::from_std(std::expected<int32_t, int32_t>(8));
    std::cout << "from_std " << back.error() << " " << *eight << " " << copied.error() << "\n";

    auto bad = named(false);
    auto copy = core::to_std(bad);
    std::cout << "copied " << *copy.error() << " " << bad.error().use_count() << "\n";
    auto moved = core::to_std(std::move(bad));
    std::cout << "moved " << *moved.error() << " " << (bad.error() == nullptr) << " "
              << moved.error().use_count() << "\n";
    auto again = core::from_std(std::move(moved));
    std::cout << "moved back " << *again.error() << " " << (moved.error() == nullptr) << " "
              << again.error().use_count() << "\n";

    core::Expected<std::shared_ptr<int>, int32_t> held = std::make_shared<int>(5);
    auto taken = core::to_std(std::move(held));
    auto returned = core::from_std(std::move(taken));
    std::cout << "moved value " << **returned << " " << (*held == nullptr) << " "
              << (*taken == nullptr) << " " << returned->use_count() << "\n";

    std::expected<void, int32_t> fine = core::to_std(checked(true));
    std::expected<void, int32_t> failed = core::to_std(checked(false));
    core::Expected<void, int32_t> failedBack = core::from_std(failed);
    std::cout << "void " << fine.has_value() << " " << failed.error() << " "
              << core::from_std(fine).has_value() << " " << failedBack.error() << "\n";

    std::expected<int32_t, core::Never> halved = core::to_std(half(9));
    std::expected<void, core::Never> finished = core::to_std(done());
    std::cout << "never " << *halved << " " << *core::from_std(halved) << " "
              << finished.has_value() << " " << core::from_std(std::move(finished)).has_value()
              << "\n";
}

#endif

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
#if defined(__cpp_lib_expected)
    convert();
#endif
    return 0;
}
