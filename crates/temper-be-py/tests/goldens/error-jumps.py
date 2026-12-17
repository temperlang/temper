from abc import ABCMeta as _ABCMeta, abstractmethod as _abstractmethod
from collections.abc import (
    Callable as _Callable,
    MutableSequence as _MutableSequence,
    Sequence as _Sequence,
)
from concurrent.futures import Future as _Future
from temper_core import (
    BrokenGenerator as _BrokenGenerator,
    BrokenPromise as _BrokenPromise,
    LoggingConsole as _LoggingConsole,
    TemperFuture as _TemperFuture,
    adapt_generator_factory as _adapt_generator_factory,
    async_launch as _async_launch,
    break_promise as _break_promise,
    complete_promise as _complete_promise,
    error_cause as _error_cause,
    int_add as _int_add,
    int_mul as _int_mul,
    int_negate as _int_negate,
    list_get as _list_get,
    list_join as _list_join,
    new_unbound_promise as _new_unbound_promise,
)
from typing import Any as _Any, Generator as _Generator

__all__ = ('ErrorJumpsError', 'NotFound', 'lookup', 'scan')


class ErrorJumpsError(Exception, metaclass=_ABCMeta):
    __slots__ = ()

    @property
    @_abstractmethod
    def message(self, /) -> str:
        ...

    def __str__(self, /) -> str:
        return self.message


class NotFound(ErrorJumpsError):
    __slots__ = ('_key',)
    _key: str

    def __init__(self, /, key: str) -> None:
        self._key = key

    @property
    def key(self, /) -> str:
        return self._key

    @property
    def message(self, /) -> str:
        return f'not found (key: {self._key})'


def lookup(key: str, /) -> int:
    if key == 'a':
        return 1
    raise NotFound(key)


def scan(keys: _Sequence[str], /) -> str:
    out = ''
    length = len(keys)
    i = 0
    while i < length:
        k = _list_get(keys, i)
        i = _int_add(i, 1)
        try:
            if k == 'stop':
                break
            out = out + str(lookup(k))
        except NotFound as e:
            out = f'{out}!{e.key}'
    return out


def _found(k: str, /) -> int:
    try:
        if lookup(k) == 1:
            return 10
    except NotFound:
        _console.log(f'no {k}')
    return 0


def _noisy(k: str, /) -> str:
    _console.log(f'made {k}')
    return k


def _skim(keys: _Sequence[str], /) -> str:
    out = ''
    i = 0
    while i < len(keys):
        k = _list_get(keys, i)
        try:
            if k == 'z':
                raise NotFound(_noisy(k))
            if k == 'stop':
                break
            try:
                if k == 'y':
                    raise NotFound(_noisy(k))
                if k == 'skip':
                    i = _int_add(i, 1)
                    continue
            except NotFound:
                out = f'{out}!'
            out = out + k
        except NotFound:
            _console.log('fallback')
        i = _int_add(i, 1)
    return out


class _TooBig(ErrorJumpsError):
    __slots__ = ('_n',)
    _n: int

    def __init__(self, /, n: int) -> None:
        self._n = n

    @property
    def n(self, /) -> int:
        return self._n

    @property
    def message(self, /) -> str:
        return f'too big (n: {self._n})'


def _checked(n: int, /) -> int:
    if n > 2:
        raise _TooBig(n)
    return n


def _generated(make: _Callable[[], _Generator[_Any, _Any, None]], /) -> _Generator[_Any, _Any, None]:
    return make()


def _resolved(n: int, /) -> _TemperFuture[int]:
    b: _TemperFuture[int] = _new_unbound_promise()
    _complete_promise(b, n)
    return b


def _broken() -> _TemperFuture[int]:
    b: _TemperFuture[int] = _new_unbound_promise()
    _break_promise(b)
    return b


_console: _LoggingConsole = _LoggingConsole(__name__)
_console.log(scan(('a', 'x', 'stop', 'a')))
_console.log(f"{_found('x')} {_found('a')}")
_console.log(_skim(('a', 'z', 'y', 'skip', 'b', 'stop', 'c')))


@_adapt_generator_factory
def _fn(do_await: _Callable[[_Future[_Any]], _Any], /) -> _Generator[_Any, _Any, None]:
    i = 1
    while i < 5:
        try:
            yield _int_mul(i, 10)
            yield _checked(i)
        except _TooBig as e:
            yield _int_negate(e.n)
        i = _int_add(i, 1)


_caught: _Generator[_Any, _Any, None] = _generated(_fn)
_taken: _MutableSequence[str] = []
while True:
    _r: tuple[int] | None
    _failed = False
    _held: tuple[int] | None | None = None
    try:
        _held = next(map(lambda v: (v,), _caught), None)
    except _BrokenGenerator:
        _failed = True
    if _failed:
        break
    else:
        _r = _held
    if isinstance(_r, tuple):
        _taken.append(str(_r[0]))
    else:
        break
_console.log(_list_join(_taken, ' ', lambda s: s))


@_adapt_generator_factory
def _fn3(do_await: _Callable[[_Future[_Any]], _Any], /) -> _Generator[_Any, _Any, None]:
    try:
        try:
            yield 1
            try:
                yield _checked(5)
            except _TooBig as e:
                yield _int_negate(e.n)
                yield _checked(_int_add(e.n, 1))
            yield 99
        except _TooBig as e:
            yield _int_mul(e.n, 100)
        yield _checked(7)
    except _TooBig as caught:
        raise _BrokenGenerator() from caught


_nested: _Generator[_Any, _Any, None] = _generated(_fn3)
_got: _MutableSequence[str] = []
while True:
    _r2: tuple[int] | None
    _failed2 = False
    _caught2: _BrokenGenerator | None = None
    _held2: tuple[int] | None | None = None
    try:
        _held2 = next(map(lambda v: (v,), _nested), None)
    except _BrokenGenerator as _failure:
        _caught2 = _failure
        _failed2 = True
    if _failed2:
        assert _caught2 is not None
        _e = _caught2
        _got.append(f"broken by {'nothing' if (_subject := None if (_subject2 := _error_cause(_e)) is None else str(_subject2)) is None else _subject}")
        break
    else:
        _r2 = _held2
    if isinstance(_r2, tuple):
        _got.append(str(_r2[0]))
    else:
        break
_console.log(_list_join(_got, ' ', lambda s: s))


@_adapt_generator_factory
def _fn5(do_await: _Callable[[_Future[_Any]], _Any], /) -> _Generator[_Any, _Any, None]:
    i = 1
    while i < 9:
        v: int
        caught: _TooBig | None = None
        held: int | None = None
        try:
            held = _checked(i)
        except _TooBig as failure:
            caught = failure
        if held is None:  # pyright: ignore[reportUnnecessaryComparison]
            assert caught is not None
            e = caught
            yield _int_negate(e.n)
            if e.n == 3:
                i = _int_add(i, 1)
                continue
            break
        else:
            v = held
        yield v
        i = _int_add(i, 1)
    yield 100


_leaving: _Generator[_Any, _Any, None] = _generated(_fn5)
_left: _MutableSequence[str] = []
while True:
    _r3: tuple[int] | None
    _failed3 = False
    _held3: tuple[int] | None | None = None
    try:
        _held3 = next(map(lambda v: (v,), _leaving), None)
    except _BrokenGenerator:
        _failed3 = True
    if _failed3:
        break
    else:
        _r3 = _held3
    if isinstance(_r3, tuple):
        _left.append(str(_r3[0]))
    else:
        break
_console.log(_list_join(_left, ' ', lambda s: s))


@_adapt_generator_factory
def _fn7(do_await: _Callable[[_Future[_Any]], _Any], /) -> _Generator[_Any, _Any, None]:
    try:
        t_0: int
        try:
            t_0 = yield do_await(_resolved(3))
        except _BrokenPromise:
            t_0 = 0
        a = _checked(t_0)
    except _TooBig as e:
        t_1: int
        try:
            t_1 = yield do_await(_resolved(100))
        except _BrokenPromise:
            t_1 = 0
        a = _int_add(t_1, e.n)
    try:
        try:
            inner = yield do_await(_broken())
        except _BrokenPromise:
            try:
                inner = yield do_await(_resolved(7))
            except _BrokenPromise:
                inner = 0
        t_2: int
        try:
            t_2 = yield do_await(_resolved(1))
        except _BrokenPromise:
            t_2 = 0
        b = _checked(_int_add(inner, t_2))
    except _TooBig as e:
        b = _int_negate(e.n)
    try:
        x = yield do_await(_resolved(1))
        d = _int_add(x, (yield do_await(_broken())))
    except _BrokenPromise:
        d = -1
    c = ''
    i = 1
    while i < 5:
        try:
            try:
                got = yield do_await(_resolved(i))
            except _BrokenPromise:
                got = 0
            if got == 2:
                i = _int_add(i, 1)
                continue
            if got == 4:
                break
            c = f'{c} {_checked(got)}'
        except _TooBig as e:
            try:
                n = yield do_await(_resolved(_int_negate(e.n)))
            except _BrokenPromise:
                n = 0
            c = f'{c} {n}'
        i = _int_add(i, 1)
    _console.log(f'{a} {b} {d}{c}')
    left = ''
    i = 1
    while i < 9:
        v: int
        caught: _TooBig | None = None
        held: int | None = None
        try:
            t_3: int
            try:
                t_3 = yield do_await(_resolved(i))
            except _BrokenPromise:
                t_3 = 0
            held = _checked(t_3)
        except _TooBig as failure:
            caught = failure
        if held is None:  # pyright: ignore[reportUnnecessaryComparison]
            assert caught is not None
            big = caught
            try:
                m = yield do_await(_resolved(big.n))
            except _BrokenPromise:
                m = 0
            left = f'{left} !{m}'
            if m == 3:
                i = _int_add(i, 1)
                continue
            break
        else:
            v = held
        left = f'{left} {v}'
        i = _int_add(i, 1)
    _console.log(f'left{left}')


_async_launch(_fn7)
