from abc import ABCMeta as _ABCMeta, abstractmethod as _abstractmethod
from collections.abc import (
    Callable as _Callable,
    MutableSequence as _MutableSequence,
    Sequence as _Sequence,
)
from concurrent.futures import Future as _Future
from temper_core import (
    BrokenPromise as _BrokenPromise,
    LoggingConsole as _LoggingConsole,
    TemperFuture as _TemperFuture,
    adapt_generator_factory as _adapt_generator_factory,
    arith_int_mod as _arith_int_mod,
    async_launch as _async_launch,
    complete_promise as _complete_promise,
    int_add as _int_add,
    int_div as _int_div,
    int_mul as _int_mul,
    int_sub as _int_sub,
    list_filter as _list_filter,
    list_get as _list_get,
    list_join as _list_join,
    list_map as _list_map,
    listed_sorted as _listed_sorted,
    new_unbound_promise as _new_unbound_promise,
)
from typing import (
    Any as _Any,
    Generator as _Generator,
    TypeAlias as _TypeAlias,
    TypeVar as _TypeVar,
)

__all__ = (
    'later',
    'Tick',
    'ticks',
    'passing',
    'kept_or',
    'ordered_by',
    'mapped_all',
    'above',
    'HalveError',
    'Odd',
    'Risky',
    'guarded',
    'Wide',
    'wide_sum',
    'wide_applied',
    'each_of',
    'Scaled',
    'fibonacci',
    'collatz',
    'halve',
)

_T = _TypeVar('_T')
_TIn = _TypeVar('_TIn')
_TOut = _TypeVar('_TOut')


def later(n: int, /) -> _TemperFuture[int]:
    pb: _TemperFuture[int] = _new_unbound_promise()
    @_adapt_generator_factory
    def fn(do_await: _Callable[[_Future[_Any]], _Any], /) -> _Generator[_Any, _Any, None]:
        if False:
            yield
        _complete_promise(pb, _int_mul(n, 2))
    _async_launch(fn)
    return pb


Tick: _TypeAlias = _Callable[[int], None]
'Parameters: `i`.'


def _generated(make: _Callable[[], _Generator[_Any, _Any, None]], /) -> _Generator[_Any, _Any, None]:
    return make()


def ticks(n: int, each: Tick, /) -> _Generator[_Any, _Any, None]:
    @_adapt_generator_factory
    def fn(do_await: _Callable[[_Future[_Any]], _Any], /) -> _Generator[_Any, _Any, None]:
        i = 0
        while i < n:
            each(i)
            yield
            i = _int_add(i, 1)
    return _generated(fn)


def passing(items: _Sequence[int], test: _Callable[[int], bool], /) -> _Sequence[int]:
    return _list_filter(items, test)


def kept_or(items: _Sequence[int], test: _Callable[[int], bool] | None, /) -> _Sequence[int]:
    if test is not None:
        return _list_filter(items, test)
    else:
        return items


def ordered_by(items: _Sequence[int], order: _Callable[[int, int], int], /) -> _Sequence[int]:
    return _listed_sorted(items, order)


def mapped_all(items: _Sequence[_TIn], f: _Callable[[_TIn], _TOut], /) -> _Sequence[_TOut]:
    return _list_map(items, f)


def above(n: int, /) -> _Callable[[int], bool]:
    return lambda i: i > n


class HalveError(Exception, metaclass=_ABCMeta):
    __slots__ = ()

    @property
    @_abstractmethod
    def message(self, /) -> str:
        ...

    def __str__(self, /) -> str:
        return self.message


class Odd(HalveError):
    __slots__ = ('_n',)
    _n: int

    def __init__(self, /, n: int) -> None:
        self._n = n

    @property
    def n(self, /) -> int:
        return self._n

    @property
    def message(self, /) -> str:
        return f'odd (n: {self._n})'


Risky: _TypeAlias = _Callable[[int], int]
'Parameters: `n`.'


def guarded(f: Risky, n: int, /) -> int:
    try:
        return f(n)
    except Odd:
        return -1


Wide: _TypeAlias = _Callable[[int, int, int, int, int, int, int, int, int, int, int, int, int, int, int, int, int], int]
'Parameters: `a1`, `a2`, `a3`, `a4`, `a5`, `a6`, `a7`, `a8`, `a9`, `a10`, `a11`, `a12`, `a13`, `a14`, `a15`, `a16`, `a17`.'


def wide_applied(f: Wide, /) -> int:
    return f(1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17)


def each_of(items: _Sequence[int], f: _Callable[[int], None], /) -> None:
    length = len(items)
    i = 0
    while i < length:
        item = _list_get(items, i)
        i = _int_add(i, 1)
        f(item)


class Scaled:
    __slots__ = ('_factor', '_adjust')
    _factor: int
    _adjust: _Callable[[int], int]

    def __init__(self, /, factor: int, adjust: _Callable[[int], int]) -> None:
        self._factor = factor
        self._adjust = adjust

    @property
    def factor(self, /) -> int:
        return self._factor

    @property
    def adjust(self, /) -> _Callable[[int], int]:
        return self._adjust

    def applied(self, f: _Callable[[int], int], /) -> int:
        a = self._adjust
        return a(f(self._factor))


_Filtering: _TypeAlias = _Callable[[_Sequence[int], _Callable[[int], bool]], _Sequence[int]]
'Parameters: `items`, `test`.'


def _filtered_by(f: _Filtering, test: _Callable[[int], bool], /) -> _Sequence[int]:
    return f((1, 2, 3), test)


def _started_at(start: int, make: _Callable[[int], _Generator[_Any, _Any, None]], /) -> _Generator[_Any, _Any, None]:
    return make(start)


def fibonacci() -> _Generator[_Any, _Any, None]:
    @_adapt_generator_factory
    def fn(do_await: _Callable[[_Future[_Any]], _Any], /) -> _Generator[_Any, _Any, None]:
        a = 0
        b = 1
        while True:
            yield a
            next = _int_add(a, b)
            a = b
            b = next
    return _generated(fn)


def collatz(start: int, /) -> _Generator[_Any, _Any, None]:
    @_adapt_generator_factory
    def fn(do_await: _Callable[[_Future[_Any]], _Any], first: int, /) -> _Generator[_Any, _Any, None]:
        n = first
        while True:
            yield n
            if n == 1:
                break
            if _arith_int_mod(n, 2) == 0:
                n = _int_div(n, 2)
            else:
                n = _int_add(_int_mul(3, n), 1)
    return _started_at(start, fn)


def _take(g: _Generator[_Any, _Any, None], n: int, /) -> _Sequence[int]:
    taken: _MutableSequence[int] = []
    while len(taken) < n:
        r = next(map(lambda v: (v,), g), None)
        if isinstance(r, tuple):
            taken.append(r[0])
        else:
            break
    return tuple(taken)


def _shown(ints: _Sequence[int], /) -> str:
    return _list_join(ints, ' ', lambda i: str(i))


class _Counter:
    __slots__ = ('_n',)
    _n: int

    def __init__(self, /) -> None:
        self._n = 0

    @property
    def n(self, /) -> int:
        return self._n

    @n.setter
    def n(self, value: int, /) -> None:
        self._n = value

    def bump(self, tag: str, times: int, /) -> None:
        _console.log(f'{tag} start')
        i = 0
        while i < times:
            before = self._n
            self._n = _int_add(before, 1)
            i = _int_add(i, 1)
        _console.log(f'{tag} done n={self._n}')


def halve(n: int, /) -> int:
    if _arith_int_mod(n, 2) != 0:
        raise Odd(n)
    return _int_div(n, 2)


_console: _LoggingConsole = _LoggingConsole(__name__)


def _fn(i: int, /) -> None:
    _console.log(f'tick {i}')


_t: _Generator[_Any, _Any, None] = ticks(2, _fn)
next(_t, None)
next(_t, None)
next(_t, None)
_passed: _Sequence[int] = passing((1, 2, 3), lambda i: i != 2)
_console.log(f'passing {len(_passed)}')
wide_sum: Wide = lambda a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17: _int_add(_int_add(_int_add(_int_add(_int_add(_int_add(_int_add(_int_add(_int_add(_int_add(_int_add(_int_add(_int_add(_int_add(_int_add(_int_add(a1, a2), a3), a4), a5), a6), a7), a8), a9), a10), a11), a12), a13), a14), a15), a16), a17)


def _fn4(n: int, /) -> int:
    if n > 0:
        return _int_mul(n, 2)
    else:
        raise Odd(n)


_risky: Risky = _fn4
_down: _Sequence[int] = ordered_by((2, 3, 1), lambda a, b: _int_sub(b, a))
_tagged: _Sequence[str] = mapped_all((1, 2), lambda i: f'#{i}')
_console.log(f'shapes {len(kept_or((1, 2, 3), None))} {len(kept_or((1, 2, 3), above(1)))} {_list_get(_down, 0)} {_list_get(_tagged, 1)} {guarded(_risky, 0)} {guarded(_risky, 4)} {wide_applied(wide_sum)}')
_big: _Callable[[int], bool] = above(1)
_total: int = 0
_t_0 = _filtered_by(passing, _big)


def _fn7(i: int, /) -> None:
    global _total
    _total = _int_add(_total, i)


each_of(_t_0, _fn7)
_scaled: Scaled = Scaled(3, lambda n: _int_add(n, 1))
_console.log(f'plain {_scaled.applied(lambda n: _int_mul(n, 2))} {_total}')
_console.log(f'fibonacci {_shown(_take(fibonacci(), 10))}')
_console.log(f'collatz {_shown(_take(collatz(6), 100))}')
_fib: _Generator[_Any, _Any, None] = fibonacci()
_take(_fib, 5)
_console.log(f'then {_shown(_take(_fib, 3))}')
_c: _Counter = _Counter()
_gate_a: _TemperFuture[int] = _new_unbound_promise()
_gate_b: _TemperFuture[int] = _new_unbound_promise()


@_adapt_generator_factory
def _fn10(do_await: _Callable[[_Future[_Any]], _Any], /) -> _Generator[_Any, _Any, None]:
    _c.bump('A', 10000)
    try:
        k = yield do_await(_gate_a)
    except _BrokenPromise:
        k = -1
    _c.bump(f'A{k}', 10000)


_async_launch(_fn10)


@_adapt_generator_factory
def _fn11(do_await: _Callable[[_Future[_Any]], _Any], /) -> _Generator[_Any, _Any, None]:
    _c.bump('B', 10000)
    try:
        k = yield do_await(_gate_b)
    except _BrokenPromise:
        k = -1
    _c.bump(f'B{k}', 10000)


_async_launch(_fn11)


@_adapt_generator_factory
def _fn12(do_await: _Callable[[_Future[_Any]], _Any], /) -> _Generator[_Any, _Any, None]:
    if False:
        yield
    _console.log('opener: calling complete')
    _complete_promise(_gate_a, 1)
    _complete_promise(_gate_b, 2)
    _console.log('opener: complete returned')


_async_launch(_fn12)
