"""Host code using the generated `async_turns` package the standard way,
for `functional.rs`'s `runs`: it prints a line per check, which the test
compares with what it expects. mypy and pyright check it, strict, so a
bare `await` of a generated promise type-checks. It also passes
`py_builtin_params`'s constructor its parameters by name, which keep
their names though they're builtins' (`help=`, not `help_=`), and uses
`nullable_generics` as every backend's host test does."""

import asyncio
import threading
from collections.abc import Callable

import temper_core

temper_core.init_simple_logging()
with temper_core.top_level_turn():
    # Its top-level code logs.
    import async_turns  # noqa: F401  # pyright: ignore[reportUnusedImport]
temper_core.await_safe_to_exit()

from async_turns import Tick, collatz, fibonacci, guarded, later, passing, ticks  # noqa: E402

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


# An `orelse` around a callback that may bubble also catches what the
# host's function raises, as its own failure (RFC 667's F10
# `host-function-types`).
def fails(n: int) -> int:
    raise ValueError("host")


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

# Parameters named like builtins keep their names, passed by name.
from py_builtin_params import Option  # noqa: E402

option = Option(help="how", min=1, max=9, type="flag")
print("by name", option.describe(), option.clamp(12))

# `nullable_generics`, as every backend's host test uses it
# (`host_nullables_expected` in the testkit): a nullable is `| None`, and
# a function a plain `Callable`, a `@fun` interface's an alias of one.
from collections.abc import Sequence  # noqa: E402
from types import MappingProxyType  # noqa: E402

# Its top-level code logs.
from nullable_generics import (  # noqa: E402
    Box,
    IntMaybe,
    Mixed,
    Pile,
    apply_all,
    apply_mixed,
    apply_or,
    call_or,
    compact,
    fill,
    make_maybe,
    maker,
    map_int_or,
    pair_up,
    pick,
    present,
    total,
    try_map,
)


def shown(ls: Sequence[object]) -> str:
    return ",".join("null" if x is None else str(x) for x in ls)


# A host's lists with `None`s, and a list of them read back.
ints: list[int | None] = [None, 2]
strs: list[str | None] = ["a", None]
print(
    "lists",
    pick(1, ints),
    pick("b", strs),
    len(compact(ints)),
    shown(Box(4).all()),
    shown(Box("s").all()),
)

# A host's list, which `fill` adds a `None` to.
built: list[int | None] = [1]
fill(built)
print("builder", shown(built))

# A host's mapping with a `None`, and a pair's read back.
pair = pair_up(1, "x")
print("maps", total(MappingProxyType({"a": None, "b": 3})), pair.key, pair.value)


# A generic function type's `T?` is `T | None`, given and got.
def double_small(i: int) -> int | None:
    return None if i > 2 else i * 2


print(
    "generic",
    try_map(3, double_small),
    try_map(2, double_small),
    maker(7, True)(1),
    shown([maker(7, False)(1)]),
)


# A `@fun` interface's own `Int?` is `int | None` too, as a core role's is.
def halve(i: int) -> int | None:
    return i // 2 if i % 2 == 0 else None


print(
    "callbacks",
    apply_or(4, halve),
    apply_or(3, lambda i: halve(i)),
    map_int_or(6, halve),
    map_int_or(5, halve),
)

# A nullable function value is a `Callable` or `None`.
made = make_maybe(1)
print(
    "nullable functions",
    call_or(None, 8),
    call_or(halve, 8),
    call_or(halve, 5),
    made(6) if made is not None else None,
    str(make_maybe(0) is None).lower(),
)

# Lists of callbacks, a `@fun` interface's own and a generic one's.
callbacks: list[IntMaybe] = [halve, lambda i: None]
mixers: list[Mixed[str]] = [lambda s: None if s is None else 1]
print(
    "callback lists",
    apply_all(4, callbacks),
    apply_mixed("a", mixers),
    apply_mixed(None, mixers),
)


# A host's implementation of an interface with a `T?` in a type argument.
class HostPile(Pile[int]):
    def all(self) -> Sequence[int | None]:
        return [1, None]


print("pile", present(HostPile()))

# A nullable formal's values are `_V | None`: `None` or a value, never a
# nested option.
from nullable_generics import Cell, either_or  # noqa: E402

cell: Cell[str] = Cell(None)
was_held = cell.held
cell.held = "c"
print(
    "nullable formals",
    either_or(None, "b"),
    either_or("a", "b"),
    shown([either_or(None, None), was_held]),
    cell.held,
)

# A host's list may hold `None` where Temper says `Int`, so checks of its
# items stay.
from typing import cast  # noqa: E402

from nullable_generics import any_null, first_is_null  # noqa: E402

holey = cast(list[int], [None, 2])
print("checks", str(first_is_null(holey)).lower(), str(any_null(holey)).lower())
