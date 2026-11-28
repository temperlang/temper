#pragma once
// Declared failures (RFC 164): what every library's failure types share.
//
// A library's failure class is a struct, a `shared_ptr` as any class's,
// below one of its library's roots (`struct FailuresError : virtual Failure`),
// and `Failure` is core's `Error`: a `std::exception` whose `what()` is
// its message, with the failure it was thrown while handling, if any, as
// its cause. A failure is never thrown: a function that declares one
// returns it in an `Expected` (`expected.hpp`), and callers branch on
// `has_value()`. Only a failure nothing handles at a module's top level
// is thrown, as an `UncaughtFailure`.

#include <exception>
#include <memory>
#include <mutex>
#include <string>
#include "any_value.hpp"
#include "base_types.hpp"
#include "expected.hpp"
#include "str.hpp"

namespace temper {
    namespace core {

        // Core's `Error`, which every failure type is below.
        struct Failure : public virtual AnyValueBase, public std::exception {
            // Its message: its type's own `message` getter, or the one the
            // compiler gives it, `not found (key: y)`.
            virtual Str get_message() const = 0;

            // The failure that was being handled where it was first thrown
            // in a handler, if it was.
            std::shared_ptr<Failure> get_cause() const {
                std::lock_guard<std::mutex> hold(lock_);
                return cause_;
            }

            // Sets its cause, unless it has one, or `cause` is itself or has
            // it as a cause, so causes never loop: a failure thrown again
            // keeps its first.
            void set_cause(std::shared_ptr<Failure> cause) {
                for (std::shared_ptr<Failure> at = cause; at; at = at->get_cause()) {
                    if (at.get() == this) {
                        return;
                    }
                }
                std::lock_guard<std::mutex> hold(lock_);
                if (!cause_) {
                    cause_ = std::move(cause);
                }
            }

            // Its message, found when first asked, as a `std::exception`'s.
            const char* what() const noexcept override {
                std::call_once(what_once_, [this]() { what_ = get_message(); });
                return what_.c_str();
            }

        private:
            mutable std::mutex lock_;
            std::shared_ptr<Failure> cause_;
            mutable std::once_flag what_once_;
            mutable Str what_;
        };

        // `failure`, with `cause`, the failure being handled, as its cause
        // unless it has one (`Failure::set_cause`): a `throw` in a handler.
        template<class F, class C>
        F with_cause(F failure, const C& cause) {
            failure->set_cause(cause);
            return failure;
        }

        // A failure's message, then a `caused by: …` line for each cause.
        inline std::string failure_report(const Failure& failure) {
            std::string out = failure.get_message().str();
            for (std::shared_ptr<Failure> at = failure.get_cause(); at; at = at->get_cause()) {
                out += "\ncaused by: " + at->get_message().str();
            }
            return out;
        }

        // `orelse panic()`'s panic, in place of the failure it handles,
        // which stays its cause: `panic`, then `caused by: …` lines, the
        // failure's and its causes'. C++ exceptions have no cause, so the
        // message says it.
        template<class F>
        [[noreturn]] void panic_caused_by(const F& failure) {
            panic("panic\ncaused by: " + failure_report(*failure));
        }

        // A failure nothing handled at a module's top level, thrown out of
        // its init function: so a program ends saying
        // it (`stack_trace.hpp`), and host code that runs the init can
        // catch it. `what()` is its report (`failure_report`).
        struct UncaughtFailure : std::exception {
            std::shared_ptr<Failure> failure;
            std::string report;

            explicit UncaughtFailure(std::shared_ptr<Failure> f)
                : failure(std::move(f)), report(failure_report(*failure)) {}

            const char* what() const noexcept override {
                return report.c_str();
            }
        };

        // Throws an `UncaughtFailure` of a failure.
        template<class F>
        [[noreturn]] void uncaught_failure(const F& failure) {
            throw UncaughtFailure(failure);
        }

        // Core's own failures' root, `CoreError`, as a library's roots are.
        struct CoreError : public virtual Failure {};

        // What a map's `get` gives for a key it doesn't have. It has no
        // fields, and its message doesn't repeat the key, which may be
        // large or secret.
        struct MissingKey : public virtual CoreError {
            static std::shared_ptr<MissingKey> make() {
                return std::make_shared<MissingKey>();
            }

            Str get_message() const override {
                return Str("missing key");
            }
        };

        // What a conversion gives for a value it can't convert. Its message
        // says what was wanted, as `invalid Int32`, without repeating the
        // input.
        struct ParseError : public virtual CoreError {
            Str message;

            static std::shared_ptr<ParseError> make(Str message) {
                std::shared_ptr<ParseError> made = std::make_shared<ParseError>();
                made->message = std::move(message);
                return made;
            }

            Str get_message() const override {
                return message;
            }
        };

        // What making a string from a code point gives for one that isn't a
        // Unicode scalar value.
        struct InvalidCodePoint : public virtual CoreError {
            static std::shared_ptr<InvalidCodePoint> make() {
                return std::make_shared<InvalidCodePoint>();
            }

            Str get_message() const override {
                return Str("invalid code point");
            }
        };

        // What awaiting a broken promise gives. It has no fields: a broken
        // promise doesn't say why.
        struct BrokenPromise : public virtual CoreError {
            static std::shared_ptr<BrokenPromise> make() {
                return std::make_shared<BrokenPromise>();
            }

            Str get_message() const override {
                return Str("broken promise");
            }
        };

        // What a generator's `next` gives when its body fails, with that
        // failure as its cause; the generator is done after. It has no
        // other fields.
        struct BrokenGenerator : public virtual CoreError {
            static std::shared_ptr<BrokenGenerator> make() {
                return std::make_shared<BrokenGenerator>();
            }

            Str get_message() const override {
                return Str("broken generator");
            }
        };

        // A promise's result once settled: its value, or a `BrokenPromise`.
        template<class T>
        using Awaited = Expected<T, std::shared_ptr<BrokenPromise>>;

        // A code point's result: its value, or an `InvalidCodePoint`.
        template<class T>
        using CodePointed = Expected<T, std::shared_ptr<InvalidCodePoint>>;

        // A conversion's result: its value, or a `ParseError`.
        template<class T>
        using Parsed = Expected<T, std::shared_ptr<ParseError>>;

        // A failed conversion, saying what was wanted, as `invalid Int32`.
        inline Unexpected<std::shared_ptr<ParseError>> parse_error(Str message) {
            return unexpected(ParseError::make(std::move(message)));
        }

    }
}
