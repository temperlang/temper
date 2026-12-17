// The runtime's stack traces (`stack_trace.hpp`), for `functional.rs`'s
// `stack_trace_frames`: frames as each platform's unwinder names them,
// each stack printed as a trace, which keeps only the program's own code
// above the harness's `main`.

#include <temper-core/stack_trace.hpp>

#include <iostream>
#include <vector>

namespace core = temper::core;

namespace {

    void show(const char* platform, const std::vector<core::StackFrame>& frames) {
        std::cout << platform << ":\n" << core::stack_trace([frames]() { return frames; });
    }

}

int main() {
    // glibc's `backtrace()`: libc's frames below `main`, reserved names.
    show(
        "glibc",
        {
            {"void temper::core::panic<void>()", "b-main+0x10", true},
            {"b::global_init_init()::{lambda()#1}::operator()() const", "b-main+0x20", true},
            {"b::global_init_init()", "b-main+0x30", true},
            {"main", "b-main+0x40", true},
            {"__libc_start_call_main", "libc.so.6+0x50", false},
            {"__libc_start_main", "libc.so.6+0x60", false},
            {"_start", "b-main+0x70", true},
        });
    // macOS's: dyld's `start` below `main`, clang's lambda names.
    show(
        "macOS",
        {
            {"b::global_init_init()::$_0::operator()() const", "b-main+0xd9f7", true},
            {"b::global_init_init()", "b-main+0xa6cf", true},
            {"main", "b-main+0xeff", true},
            {"start", "dyld+0x6b97", false},
        });
    // A test's, by g++: the harness's lambda in `main`.
    show(
        "test",
        {
            {"a::boom()", "a_test+0x10", true},
            {"a::panics()", "a_test+0x20", true},
            {"main::{lambda()#1}::operator()() const", "a_test+0x30", true},
            {"main", "a_test+0x40", true},
        });
    // MSVC's `std::stacktrace`: `MODULE!NAME+0xOFFSET`, the harness's
    // lambda named for itself alone, and the C runtime's startup and
    // Windows' thread start below `main`.
    show(
        "MSVC",
        {
            {"a_test!a::boom+0x15", "C:\\a\\a.temper.md:4", true},
            {"a_test!a::panics+0x42", "C:\\a\\a.temper.md:9", true},
            {"a_test!<lambda_9a9049ab>::operator()+0x5D", "C:\\a\\test.cpp:15", true},
            {"a_test!main+0xDA", "C:\\a\\test.cpp:11", true},
            {"a_test!mainCRTStartup+0xE", "F:\\exe_main.cpp:17", true},
            {"KERNEL32!BaseThreadInitThunk+0x1D", "", true},
            {"ntdll!RtlUserThreadStart+0x28", "", true},
        });
    // A thread's, with no `main`: only the runtime's and C++'s go.
    show(
        "thread",
        {
            {"a::work()", "a-main+0x10", true},
            {"std::thread::_State_impl<int>::_M_run()", "a-main+0x20", true},
        });
    return 0;
}
