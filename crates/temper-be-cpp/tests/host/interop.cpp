// Host code using the generated `async-turns` library the standard way,
// for `functional.rs`'s `co_await_interop`: it prints a line per check,
// which the test compares with what it expects. A C++20 coroutine
// `co_await`s a generated promise, behind the runtime's guard, and a
// range-for steps a generated generator (C++14). C++'s runtime is one
// thread with nothing that blocks, so there's no blocking check. Then it
// uses `nullable-generics` as every backend's host test does.
#include "async-turns/init.hpp"
#include "nullable-generics/init.hpp"
#include <temper-core/map.hpp>
#include <cstdio>
#include <exception>
#include <memory>
#include <stdexcept>
#include <string>
#include <vector>

#if !defined(__cpp_impl_coroutine)
#error "co_await of a Temper promise needs C++20 coroutines"
#endif

namespace core = temper::core;

namespace {

// A fire-and-forget coroutine, as a C++ user might write.
struct Task {
    struct promise_type {
        Task get_return_object() { return {}; }
        std::suspend_never initial_suspend() noexcept { return {}; }
        std::suspend_never final_suspend() noexcept { return {}; }
        void return_void() {}
        void unhandled_exception() { std::terminate(); }
    };
};

Task awaited() {
    int32_t value = co_await async_turns::later(1);
    std::printf("co_await %d\n", value);
}

namespace ng = nullable_generics;
template<class T>
using Nullables = std::shared_ptr<std::vector<core::NullableParam<T>>>;

std::string text(int32_t x) { return std::to_string(x); }
std::string text(core::Str const& x) { return x; }

template<class T>
std::string shown(Nullables<T> const& ls) {
    std::string out;
    for (auto const& x : *ls) {
        out += (out.empty() ? "" : ",") + (x == nullptr ? std::string("null") : text(x.value));
    }
    return out;
}

core::NullableParam<int32_t> halve(int32_t i) {
    if (i % 2 == 0) {
        return i / 2;
    }
    return nullptr;
}

// A host's implementation of an interface with a `T?` in a type argument.
struct HostPile : ng::Pile<int32_t> {
    Nullables<int32_t> all() const override {
        return std::make_shared<std::vector<core::NullableParam<int32_t>>>(
            std::vector<core::NullableParam<int32_t>>{1, nullptr}
        );
    }
};

// `nullable-generics`, as every backend's host test uses it
// (`host_nullables_expected` in the testkit): a nullable is a
// `NullableParam`, `nullptr` for null, and a function a `std::function`,
// a `@fun` interface's an alias of one.
void nullables() {
    // Its top-level code logs.
    ng::global_init_init();

    // A host's lists with nulls, and a list of them read back.
    auto ints = std::make_shared<std::vector<core::NullableParam<int32_t>>>(
        std::vector<core::NullableParam<int32_t>>{nullptr, 2}
    );
    auto strs = std::make_shared<std::vector<core::NullableParam<core::Str>>>(
        std::vector<core::NullableParam<core::Str>>{core::Str("a"), nullptr}
    );
    std::printf(
        "lists %d %s %zu %s %s\n",
        ng::pick(1, ints),
        ng::pick(core::Str("b"), strs).c_str(),
        ng::compact<int32_t>(ints)->size(),
        shown<int32_t>(ng::Box<int32_t>::make(4)->all()).c_str(),
        shown<core::Str>(ng::Box<core::Str>::make(core::Str("s"))->all()).c_str()
    );

    // A host's list, which `fill` adds a null to.
    auto built = std::make_shared<std::vector<core::NullableParam<int32_t>>>(
        std::vector<core::NullableParam<int32_t>>{1}
    );
    ng::fill(built);
    std::printf("builder %s\n", shown<int32_t>(built).c_str());

    // A host's map with a null, and a pair's read back.
    using Entry = core::Pair<core::Str, core::NullableParam<int32_t>>;
    auto counts = core::Map::make<core::Str, core::NullableParam<int32_t>>(
        std::make_shared<std::vector<std::shared_ptr<Entry>>>(std::vector<std::shared_ptr<Entry>>{
            std::make_shared<Entry>(core::Str("a"), nullptr),
            std::make_shared<Entry>(core::Str("b"), 3),
        })
    );
    auto pair = ng::pairUp(1, core::Str("x"));
    std::printf("maps %d %d %s\n", ng::total(counts), pair->key, pair->value.value.c_str());

    // A generic function type's `T?` is a `Nullable<T>`, given and got.
    auto doubleSmall = [](int32_t i) -> core::NullableParam<int32_t> {
        if (i > 2) {
            return nullptr;
        }
        return i * 2;
    };
    auto keeps = ng::maker(7, true);
    auto drops = ng::maker(7, false);
    std::printf(
        "generic %d %d %d %s\n",
        ng::tryMap<int32_t>(3, doubleSmall),
        ng::tryMap<int32_t>(2, doubleSmall),
        keeps(1).value,
        drops(1) == nullptr ? "null" : "set"
    );

    // A `@fun` interface's own `Int?` is a `NullableParam<int32_t>` too,
    // as a core role's is.
    ng::IntMaybe halves = halve;
    std::printf(
        "callbacks %d %d %d %d\n",
        ng::applyOr(4, halves),
        ng::applyOr(3, halve),
        ng::mapIntOr(6, halves),
        ng::mapIntOr(5, halve)
    );

    // A nullable function value is a `NullableParam` of its
    // `std::function`.
    core::NullableParam<ng::IntMaybe> made = ng::makeMaybe(1);
    std::printf(
        "nullable functions %d %d %d %d %s\n",
        ng::callOr(nullptr, 8),
        ng::callOr(halves, 8),
        ng::callOr(halves, 5),
        made == nullptr ? -9 : made.value(6).value,
        ng::makeMaybe(0) == nullptr ? "true" : "false"
    );

    // Lists of callbacks, a `@fun` interface's own and a generic one's.
    auto callbacks = std::make_shared<std::vector<ng::IntMaybe>>(std::vector<ng::IntMaybe>{
        halves,
        [](int32_t) -> core::NullableParam<int32_t> { return nullptr; },
    });
    auto mixers = std::make_shared<std::vector<ng::Mixed<core::Str>>>(std::vector<ng::Mixed<core::Str>>{
        [](core::Nullable<core::Str> s) -> core::NullableParam<int32_t> {
            if (s == nullptr) {
                return nullptr;
            }
            return 1;
        },
    });
    std::printf(
        "callback lists %d %d %d\n",
        ng::applyAll(4, callbacks),
        ng::applyMixed<core::Str>(core::Str("a"), mixers),
        ng::applyMixed<core::Str>(nullptr, mixers)
    );

    std::printf("pile %d\n", ng::present<int32_t>(std::make_shared<HostPile>()));

    // A nullable formal's `V` is a `Nullable<V>`, so `V` binds the type
    // without `?`: a `Cell<String?>` is a `Cell<core::Str>`, never a
    // nullable of a nullable.
    core::Nullable<core::Str> either = ng::eitherOr<core::Str>(nullptr, core::Str("b"));
    core::Nullable<core::Str> both = ng::eitherOr<core::Str>(core::Str("a"), core::Str("b"));
    auto neither = std::make_shared<std::vector<core::NullableParam<core::Str>>>(
        std::vector<core::NullableParam<core::Str>>{ng::eitherOr<core::Str>(nullptr, nullptr)}
    );
    auto cell = ng::Cell<core::Str>::make(nullptr);
    neither->push_back(cell->held);
    cell->held = core::Str("c");
    std::printf(
        "nullable formals %s %s %s %s\n",
        either == nullptr ? "null" : either.value.c_str(),
        both == nullptr ? "null" : both.value.c_str(),
        shown<core::Str>(neither).c_str(),
        cell->get_held() == nullptr ? "null" : cell->get_held().value.c_str()
    );

    // A `List<Int>` is `int32_t`s, which can't be null, so no host
    // passes one.
    auto two = std::make_shared<std::vector<int32_t>>(std::vector<int32_t>{2});
    std::printf(
        "checks %s %s\n",
        ng::firstIsNull(two) ? "true" : "false",
        ng::anyNull(two) ? "true" : "false"
    );

    // An empty `std::function` is no function, where a nullable one goes.
    ng::IntMaybe empty;
    core::NullableParam<ng::IntMaybe> none = empty;
    std::printf("empty function %d %d\n", ng::callOr(empty, 8), ng::callOr(none, 8));
}

}  // namespace

int main() {
    // Its top-level code logs, and runs its async blocks.
    async_turns::global_init_init();

    awaited();

    // A range-for steps a generator. Its callback's type, a library's fun
    // interface, is an alias of its `std::function`, which a lambda fits.
    std::vector<int32_t> seen;
    async_turns::Tick each = [&seen](int32_t i) { seen.push_back(i); };
    for (auto const& step : async_turns::ticks(3, each)) {
        static_cast<void>(step);
    }
    std::string list;
    for (int32_t i : seen) {
        list += (list.empty() ? "" : ",") + std::to_string(i);
    }
    std::printf("range-for %s\n", list.c_str());

    // A core role name is its `std::function`.
    auto items = std::make_shared<std::vector<int32_t>>(std::vector<int32_t>{1, 2, 3});
    auto passed = async_turns::passing(items, [](int32_t i) { return i > 1; });
    std::printf("passing %zu\n", passed->size());

    // A generator stepped again after a failed step is done.
    auto g = async_turns::ticks(3, [](int32_t i) {
        if (i == 1) {
            throw std::runtime_error("boom");
        }
    });
    core::next(g);
    try {
        core::next(g);
    } catch (const std::runtime_error&) {
        std::printf("failed step\n");
    }
    std::printf("then done %d\n", core::next(g)->is_done() ? 1 : 0);

    // A range-for takes a lazy generator's values, and stops early.
    std::string fib;
    int taken = 0;
    for (int32_t n : async_turns::fibonacci()) {
        if (taken == 8) {
            break;
        }
        fib += (taken++ == 0 ? "" : ",") + std::to_string(n);
    }
    std::printf("fibonacci %s\n", fib.c_str());
    std::string steps;
    for (int32_t n : async_turns::collatz(7)) {
        steps += (steps.empty() ? "" : ",") + std::to_string(n);
    }
    std::printf("collatz %s\n", steps.c_str());

    nullables();
}
