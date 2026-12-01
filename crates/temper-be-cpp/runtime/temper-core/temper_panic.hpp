#pragma once
#include <exception>
#include <functional>
#include <iostream>
#include <string>

namespace temper {
    namespace core {

        // Whether the process is ending by a panic, which has said what
        // it was, so the terminate handler (`stack_trace.hpp`) doesn't
        // report an exception as uncaught.
        inline bool& panicking() {
            static bool ending = false;
            return ending;
        }

        // A panic, where a test build's runner (`run_tests`) has it throw
        // rather than end the process (`panic_hook`), so a test that panics
        // fails alone; no Temper code catches it. `trace` gives where it
        // panicked (`stack_trace.hpp`), for the report, described only
        // then, if it's set.
        struct TemperPanic : std::exception {
            std::string message;
            std::function<std::string()> trace;

            explicit TemperPanic(std::string msg)
                : message(std::move(msg)) {}

            const char* what() const noexcept override {
                return message.c_str();
            }
        };

        // A test's hard failure, from std's `Test.bail()`, with the test's
        // messages, which the test runner (`run_tests`) reports as they
        // are.
        struct TemperTestFailure : std::exception {
            std::string message;

            explicit TemperTestFailure(std::string msg)
                : message(std::move(msg)) {}

            const char* what() const noexcept override {
                return message.c_str();
            }
        };

        // What a panic does before the process ends, if anything: none
        // but in a test build, whose runner (`run_tests`) sets one that
        // throws a `TemperPanic`, which it catches test by test. One for
        // the whole program, however many libraries it links.
        using PanicHook = void (*)(const std::string& message);

        inline PanicHook& panic_hook() {
            static PanicHook hook = nullptr;
            return hook;
        }

        template<class T = void>
        [[noreturn]] T panic(std::string message) {
            // Keep what was logged before, and surface the panic message,
            // before aborting; otherwise both are lost.
            std::cout.flush();
            if (PanicHook hook = panic_hook()) {
                hook(message);
            }
            std::cerr << message << std::endl;
            panicking() = true;
            std::terminate();
        }

        template<class T = void>
        [[noreturn]] T panic() {
            panic<T>("panic");
        }

    }
}
