// The host half of `functional.rs`'s `expected_mixed`, built at a later
// standard than `library.cpp`'s C++14: it reads the library's results
// and checks both name the same `Expected`; and where `std::expected`
// exists, converts results to it and back, with `to_std` and `from_std`
// and with `Expected`'s own members.

#include "mixed.hpp"

#include <cstring>
#include <iostream>
#include <memory>
#include <string>
#include <type_traits>
#include <typeinfo>
#include <utility>
#include <vector>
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

// A host function taking a `std::expected`, as host APIs do.
static int32_t either(const std::expected<int32_t, int32_t>& result) {
    return result.has_value() ? *result : result.error();
}

// A host function returning one, from a library result.
static std::expected<int32_t, int32_t> hostPositive(int32_t n) {
    return mixed::positive(n);
}

// `Expected`'s members: it converts implicitly to a `std::expected`, and
// is made explicitly from one, copying an lvalue and moving an rvalue,
// with values, errors, `void`, and `Never`; and its own copies, moves,
// and deduction stay as they were.
static void members() {
    using namespace mixed;
    using Int = core::Expected<int32_t, int32_t>;
    using StdInt = std::expected<int32_t, int32_t>;
    static_assert(std::is_convertible<Int, StdInt>::value, "implicit to std");
    static_assert(std::is_convertible<const Int&, StdInt>::value, "implicit to std, copied");
    static_assert(!std::is_convertible<StdInt, Int>::value, "explicit from std");
    static_assert(std::is_constructible<Int, StdInt>::value, "from std");
    static_assert(std::is_constructible<Int, const StdInt&>::value, "from std, copied");
    static_assert(
        std::is_convertible<Int, std::expected<int64_t, int64_t>>::value,
        "to std, widened as std's own");
    // Only where std's own would be implicit: its value and error each
    // convert, not just construct, as a `size_t` makes a `std::vector`
    // of that many, and a raw pointer a `std::unique_ptr` that owns it.
    static_assert(
        !std::is_convertible<
            core::Expected<std::size_t, int32_t>,
            std::expected<std::vector<int32_t>, int32_t>>::value,
        "no explicit value constructor, implicitly");
    static_assert(
        !std::is_convertible<
            core::Expected<int32_t*, int32_t>,
            std::expected<std::unique_ptr<int32_t>, int32_t>>::value,
        "no ownership taken implicitly");
    static_assert(
        !std::is_convertible<
            core::Expected<int32_t, std::size_t>,
            std::expected<int32_t, std::vector<int32_t>>>::value,
        "no explicit error constructor, implicitly");
    static_assert(
        !std::is_convertible<
            const core::Expected<int32_t, int32_t*>&,
            std::expected<int32_t, std::unique_ptr<int32_t>>>::value,
        "no error's ownership taken implicitly, copied");
    static_assert(
        !std::is_convertible<core::Expected<void, int32_t>, StdInt>::value, "no value from void");
    static_assert(
        !std::is_convertible<Int, std::expected<void, int32_t>>::value, "no void from a value");
    static_assert(
        !std::is_constructible<core::Expected<int32_t, core::Never>, StdInt>::value,
        "no Never from an error");
    static_assert(
        std::is_convertible<
            core::Expected<std::string, core::Never>,
            std::expected<std::string, std::string>>::value,
        "Never to any error");
    static_assert(
        !std::is_convertible<Int, core::Expected<int64_t, int32_t>>::value,
        "none between the runtime's own");
    static_assert(
        !std::is_constructible<core::Expected<int64_t, int32_t>, Int>::value,
        "none between the runtime's own, explicitly");

    // Its own copies, moves, assignments, and `auto` deduction.
    auto yes = positive(3);
    static_assert(std::is_same<decltype(yes), Int>::value, "auto deduces Expected");
    Int copy(yes);
    Int moved(std::move(copy));
    auto again = moved;
    static_assert(std::is_same<decltype(again), Int>::value, "auto copies Expected");
    copy = positive(-1);
    again = copy;
    std::cout << "own " << *moved << " " << copy.error() << " " << again.error() << "\n";

    // To `std::expected`: initialized, assigned, returned, passed, cast.
    StdInt to = yes;
    StdInt direct(positive(-2));
    auto cast = static_cast<StdInt>(yes);
    to = positive(-5);
    std::cout << "to " << to.error() << " " << direct.error() << " " << *cast << " "
              << *hostPositive(6) << " " << either(positive(7)) << " " << either(positive(-8))
              << "\n";

    // And back, explicitly.
    Int back(to);
    Int nine(StdInt(9));
    auto deduced = Int(direct);
    std::cout << "back " << back.error() << " " << *nine << " " << deduced.error() << " "
              << to.error() << "\n";

    // A `bool` value, by `=`, by std's constructor, or by `to_std`: there's
    // no conversion to `bool`, which std's constructor would take as the
    // value given `std::expected<bool, int32_t> direct(flag)`.
    using Flag = core::Expected<bool, int32_t>;
    static_assert(!std::is_constructible<bool, Flag>::value, "no bool from Expected<bool>");
    static_assert(!std::is_convertible<Flag, bool>::value, "no implicit bool either");
    static_assert(!std::is_constructible<bool, Int>::value, "no bool from Expected<int32_t>");
    static_assert(
        !std::is_constructible<bool, core::Expected<void, int32_t>>::value,
        "no bool from Expected<void>");
    Flag flag = false;
    std::expected<bool, int32_t> stdFlag = flag;
    std::expected<bool, int32_t> directFlag(flag);
    auto toStdFlag = core::to_std(flag);
    Flag flagBack(stdFlag);
    std::cout << "bool " << stdFlag.has_value() << *stdFlag << " " << directFlag.has_value()
              << *directFlag << " " << toStdFlag.has_value() << *toStdFlag << " "
              << flagBack.has_value() << *flagBack << "\n";

    // Copies and moves, by their use counts.
    using Named = std::expected<std::string, std::shared_ptr<std::string>>;
    auto bad = named(false);
    Named copied = bad;
    std::cout << "member copied " << *copied.error() << " " << bad.error().use_count() << "\n";
    Named taken = std::move(bad);
    std::cout << "member moved " << *taken.error() << " " << (bad.error() == nullptr) << " "
              << taken.error().use_count() << "\n";
    core::Expected<std::string, std::shared_ptr<std::string>> returned(std::move(taken));
    core::Expected<std::string, std::shared_ptr<std::string>> recopied(copied);
    std::cout << "member moved back " << *returned.error() << " " << (taken.error() == nullptr)
              << " " << returned.error().use_count() << "\n";
    core::Expected<std::shared_ptr<int>, int32_t> held = std::make_shared<int>(5);
    std::expected<std::shared_ptr<int>, int32_t> out = std::move(held);
    core::Expected<std::shared_ptr<int>, int32_t> in(std::move(out));
    std::expected<std::shared_ptr<int>, int32_t> shared = in;
    std::cout << "member moved value " << **in << " " << (*held == nullptr) << " "
              << (*out == nullptr) << " " << in->use_count() << "\n";

    // `void`, and `Never`, which only ever holds a value.
    std::expected<void, int32_t> fine = checked(true);
    std::expected<void, int32_t> failed = checked(false);
    core::Expected<void, int32_t> fineBack(fine);
    core::Expected<void, int32_t> failedBack(failed);
    std::cout << "member void " << fine.has_value() << " " << failed.error() << " "
              << fineBack.has_value() << " " << failedBack.error() << "\n";
    std::expected<int32_t, core::Never> halved = half(9);
    StdInt widened = half(9);
    core::Expected<int32_t, core::Never> halvedBack(halved);
    std::expected<std::string, std::string> text =
        core::Expected<std::string, core::Never>(std::string("text"));
    std::expected<void, core::Never> finished = done();
    std::expected<void, std::string> finishedText = done();
    std::cout << "member never " << *halved << " " << *widened << " " << *halvedBack << " "
              << *text << " " << finished.has_value() << " " << finishedText.has_value() << "\n";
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
    std::cout << "shaped " << *shaped(3) << " " << shaped(-4).error() << "\n";
#if defined(__cpp_lib_expected)
    convert();
    members();
#endif
    return 0;
}
