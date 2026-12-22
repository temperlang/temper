"""Host code using the generated `async_turns` package the standard way,
for `functional.rs`'s `runs`: it prints a line per check, which the test
compares with what it expects. mypy and pyright check it, strict, so a
bare `await` of a generated promise type-checks. It also passes
`py_builtin_params`'s constructor its parameters by name, which keep
their names though they're builtins' (`help=`, not `help_=`)."""

import asyncio
import threading
from collections.abc import Callable

import temper_core

temper_core.init_simple_logging()
with temper_core.top_level_turn():
    # Its top-level code logs.
    import async_turns  # noqa: F401  # pyright: ignore[reportUnusedImport]
temper_core.await_safe_to_exit()

from async_turns import Tick, collatz, fibonacci, guarded, halve, later, passing, ticks  # noqa: E402

# Outside the runner, blocking on a promise waits for it.
print("result", later(1).result(timeout=10))


# asyncio awaits a generated promise, bare: it's a `TemperFuture`.
async def awaited() -> int:
    value: int = await later(2)
    return value


print("asyncio", asyncio.run(awaited()))


# With the asyncio runner, steps run on the event loop's thread.
async def on_loop() -> None:
    threads: list[str] = []
    runner = temper_core.asyncio_runner()

    def run(step: Callable[[], None]) -> None:
        threads.append(threading.current_thread().name)
        runner(step)

    temper_core.set_async_runner(run)
    try:
        value = await later(3)
    finally:
        temper_core.set_async_runner(None)
    print("asyncio runner", value, sorted(set(threads)))


asyncio.run(on_loop())

# Blocking inside a turn, before the promise settles, raises.
try:
    with temper_core.top_level_turn():
        later(4).result(timeout=10)
except RuntimeError as e:
    print("in a turn:", "would deadlock" in str(e))

# Python's own loop steps a generator. Its callback's type, a library's
# fun interface, is a `Callable` alias of its name.
seen: list[int] = []
each: Tick = seen.append
for _ in ticks(3, each):
    pass
print("for", seen)

# A core role name is a plain `Callable`, which a lambda fits.
print("passing", list(passing([1, 2, 3], lambda i: i > 1)))


# An `orelse` around a callback that may fail catches what the host's
# function throws where it's the error the callback's interface declares
# (`Odd`, from `halve`), as its own failure (RFC 667's F10
# `host-function-types`); a host's own exception would pass it.
def fails(n: int) -> int:
    return halve(3)


print("guarded", guarded(lambda n: n * 3, 2), guarded(fails, 2))


# A generator stepped again after a failed step is done.
def fail_at_one(i: int) -> None:
    if i == 1:
        raise ValueError("boom")


g = ticks(3, fail_at_one)
next(g)
try:
    next(g)
except ValueError:
    print("failed step")
print("then", next(g, "done"))


# Python's own loop takes a lazy generator's values, and stops early.
fib: list[int] = []
for n in fibonacci():
    if len(fib) == 8:
        break
    fib.append(n)
print("fibonacci", fib)
print("collatz", list(collatz(7)))

# A declared error is an exception of its own class.
from async_turns import Odd  # noqa: E402

try:
    halve(3)
    print("halve returned")
except Odd:
    print("halve", halve(8), "caught")

# Parameters named like builtins keep their names, passed by name.
from py_builtin_params import Option  # noqa: E402

option = Option(help="how", min=1, max=9, type="flag")
print("by name", option.describe(), option.clamp(12))

# Declared errors are exceptions under the library's root, caught by
# their own types, the root, or a sealed interface's.
from errors_interop import (  # noqa: E402
    BadSign,
    EmptyText,
    ErrorsInteropError,
    LookupFailed,
    NotFound,
    SignError,
    lookup,
    made_before,
    risky,
    setting,
    sign,
    sign_name,
    thrown_again,
)

try:
    lookup("z")
except NotFound as e:
    print(f"NotFound {e.key}: {e}")


def raised(call: Callable[[], object]) -> BaseException | None:
    try:
        call()
    except BaseException as e:
        return e
    return None


failed = raised(lambda: lookup("y"))
print(f"base {isinstance(failed, ErrorsInteropError)}, Exception {isinstance(failed, Exception)}")
# A root extends `Exception` itself: the runtime has no marker type.
assert ErrorsInteropError.__bases__ == (Exception,), ErrorsInteropError.__bases__
assert not hasattr(temper_core, "Failure")

for text in ["x", ""]:
    try:
        sign(text)
    except SignError as e:
        print(f"sign {type(e).__name__}: {e}")
        if isinstance(e, BadSign):
            assert e.text == "x"
            # `str(e)` is the message; its own `toString()` is a method.
            print(f"BadSign message {e.message}, to_string {e.to_string()}")
        elif isinstance(e, EmptyText):
            print(f"EmptyText message {e.message}, to_string {e.to_string()}")

try:
    setting("port")
except LookupFailed as e:
    cause = e.__cause__
    assert isinstance(cause, NotFound)
    print(f"LookupFailed {e}, caused by {type(cause).__name__} {cause}")

try:
    made_before("early")
except LookupFailed as e:
    assert e.__cause__ is None
    print(f"made before {e}")

try:
    thrown_again("first")
except LookupFailed as e:
    print(f"thrown again {e}, caused by {e.__cause__}")

try:
    try:
        risky(2)
    except Exception:
        print("panic caught")
except BaseException:
    print("panic passes")


# A type of host code's own under a sealed one, which Temper's exhaustive
# `when` over it doesn't know, panics there.
class Rogue(SignError):
    __slots__ = ()

    @property
    def message(self) -> str:
        return "rogue"


print(f"known subtype {sign_name(BadSign('?'))}")
try:
    try:
        sign_name(Rogue())
    except Exception:
        print("unknown subtype caught")
except BaseException as e:
    print(f"unknown subtype panics: {e}")


# Core's errors are Python's standard errors too, with no fields, and
# messages that don't repeat the input.
from temper_core import (  # noqa: E402
    CoreError,
    InvalidCodePoint,
    MissingKey,
    ParseError,
    mapped_get,
    string_from_code_point,
    string_to_int32,
)

for name, call, standard in [
    ("ParseError", lambda: string_to_int32("secret"), ValueError),
    ("MissingKey", lambda: mapped_get(dict[str, int](), "secret"), KeyError),
    ("InvalidCodePoint", lambda: string_from_code_point(-1), ValueError),
]:
    core = raised(call)
    assert isinstance(core, CoreError) and isinstance(core, standard), core
    assert "secret" not in str(core) and not vars(core), core
    print(f"{name} is a {standard.__name__}: {core}")
assert isinstance(ParseError("x"), ValueError) and not isinstance(KeyError(), MissingKey)
assert isinstance(MissingKey(), KeyError) and isinstance(InvalidCodePoint(), ValueError)
