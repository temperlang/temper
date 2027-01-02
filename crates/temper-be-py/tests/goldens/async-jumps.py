from collections.abc import Callable as _Callable, Sequence as _Sequence
from concurrent.futures import Future as _Future
from temper_core import (
    LoggingConsole as _LoggingConsole,
    TemperFuture as _TemperFuture,
    adapt_generator_factory as _adapt_generator_factory,
    async_launch as _async_launch,
    break_promise as _break_promise,
    bubble as _bubble,
    complete_promise as _complete_promise,
    int_add as _int_add,
    int_mul as _int_mul,
    int_negate as _int_negate,
    int_sub as _int_sub,
    list_get as _list_get,
    new_unbound_promise as _new_unbound_promise,
)
from typing import (
    Any as _Any,
    Generator as _Generator,
    TypeAlias as _TypeAlias,
)

__all__ = ()


def _soon(n: int, /) -> _TemperFuture[int]:
    pb: _TemperFuture[int] = _new_unbound_promise()
    @_adapt_generator_factory
    def fn(do_await: _Callable[[_Future[_Any]], _Any], /) -> _Generator[_Any, _Any, None]:
        if False:
            yield
        if n < 0:
            _break_promise(pb)
        else:
            _complete_promise(pb, _int_mul(n, 2))
    _async_launch(fn)
    return pb


def _returning(n: int, /) -> None:
    @_adapt_generator_factory
    def fn(do_await: _Callable[[_Future[_Any]], _Any], /) -> _Generator[_Any, _Any, None]:
        got: int
        held: int | None = None
        try:
            held = yield do_await(_soon(n))
        except Exception:
            pass
        if held is None:  # pyright: ignore[reportUnnecessaryComparison]
            _console.log(f'returning {n}: broken')
            return
        else:
            got = held
        _console.log(f'returning {n}: got {got}')
    _async_launch(fn)


def _branching(n: int, /) -> None:
    @_adapt_generator_factory
    def fn(do_await: _Callable[[_Future[_Any]], _Any], /) -> _Generator[_Any, _Any, None]:
        try:
            first = yield do_await(_soon(1))
        except Exception:
            first = -1
        size: str
        if n > first:
            _console.log(f'branching {n}: big')
            return
        else:
            size = 'small'
        _console.log(f'branching {n}: {size}')
    _async_launch(fn)


def _bubbling(n: int, /) -> None:
    @_adapt_generator_factory
    def fn(do_await: _Callable[[_Future[_Any]], _Any], /) -> _Generator[_Any, _Any, None]:
        try:
            try:
                got = yield do_await(_soon(n))
            except Exception:
                _console.log(f'bubbling {n}: broken')
                got = _bubble()
            _console.log(f'bubbling {n}: got {got}')
        except Exception:
            _console.log(f'bubbling {n}: caught')
    _async_launch(fn)


def _shown(n: int | None, /) -> str:
    if n is None:
        return 'none'
    else:
        return str(n)


def _panicking(n: int, /) -> None:
    @_adapt_generator_factory
    def fn(do_await: _Callable[[_Future[_Any]], _Any], /) -> _Generator[_Any, _Any, None]:
        t_0: int
        try:
            t_0 = yield do_await(_soon(n))
        except Exception:
            _console.log('unreached')
            raise BaseException('panic')
            t_0 = None
        got: int | None = t_0
        _console.log(f'panicking {n}: got {_shown(got)}')
    _async_launch(fn)


def _summing(last: int, /) -> None:
    @_adapt_generator_factory
    def fn(do_await: _Callable[[_Future[_Any]], _Any], /) -> _Generator[_Any, _Any, None]:
        sum = 0
        try:
            i = 3
            while i >= last:
                got = yield do_await(_soon(i))
                sum = _int_add(sum, got)
                i = _int_sub(i, 1)
            if sum > 11:
                got = yield do_await(_soon(50))
                sum = _int_add(sum, got)
        except Exception:
            sum = _int_negate(sum)
        _console.log(f'summing to {last}: {sum}')
    _async_launch(fn)


class _Meter:
    __slots__ = ('_name', '_total')
    _name: str
    _total: int

    def __init__(self, /, name: str) -> None:
        self._name = name
        self._total = 0

    @property
    def total(self, /) -> int:
        return self._total

    @total.setter
    def total(self, value: int, /) -> None:
        self._total = value

    def add(self, n: int, /) -> None:
        @_adapt_generator_factory
        def fn(do_await: _Callable[[_Future[_Any]], _Any], /) -> _Generator[_Any, _Any, None]:
            try:
                got = yield do_await(_soon(n))
            except Exception:
                got = 0
            self._total = _int_add(self._total, got)
            _console.log(f'{self._name} {self._total}')
        _async_launch(fn)


class _Gauge:
    __slots__ = ('_level',)
    _level: int

    def __init__(self, /, level: int) -> None:
        self._level = level

    @property
    def level(self, /) -> int:
        return self._level

    @level.setter
    def level(self, value: int, /) -> None:
        self._level = value

    def fill(self, n: int, /) -> None:
        @_adapt_generator_factory
        def fn(do_await: _Callable[[_Future[_Any]], _Any], /) -> _Generator[_Any, _Any, None]:
            t_0: int
            try:
                t_0 = yield do_await(_soon(n))
            except Exception:
                t_0 = -1
            self._level = t_0
            _console.log(f'gauge {self._level}')
        _async_launch(fn)


_Step: _TypeAlias = _Callable[[], None]


def _pause() -> _TemperFuture[int]:
    return _soon(1)


_console: _LoggingConsole = _LoggingConsole(__name__)


@_adapt_generator_factory
def _fn(do_await: _Callable[[_Future[_Any]], _Any], /) -> _Generator[_Any, _Any, None]:
    def fn2() -> None:
        _returning(1)
    def fn3() -> None:
        _returning(-1)
    def fn4() -> None:
        _branching(1)
    def fn5() -> None:
        _branching(3)
    def fn6() -> None:
        _bubbling(1)
    def fn7() -> None:
        _bubbling(-1)
    def fn8() -> None:
        _panicking(1)
    def fn9() -> None:
        _summing(1)
    def fn10() -> None:
        _summing(-1)
    def fn11() -> None:
        _Meter('meter').add(4)
    def fn12() -> None:
        _Gauge(0).fill(6)
    steps: _Sequence[_Step] = (fn2, fn3, fn4, fn5, fn6, fn7, fn8, fn9, fn10, fn11, fn12)
    turns = 0
    i = 0
    while i < len(steps):
        _list_get(steps, i)()
        j = 0
        while j < 12:
            try:
                more = yield do_await(_pause())
            except Exception:
                more = 0
            turns = _int_add(turns, more)
            j = _int_add(j, 1)
        i = _int_add(i, 1)
    _console.log(f'after {turns} turns')


_async_launch(_fn)
