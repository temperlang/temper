from abc import ABCMeta as _ABCMeta, abstractmethod as _abstractmethod
from collections.abc import (
    Callable as _Callable,
    MutableSequence as _MutableSequence,
    Sequence as _Sequence,
)
from concurrent.futures import Future as _Future
from temper_core import (
    BrokenGenerator as _BrokenGenerator,
    LoggingConsole as _LoggingConsole,
    adapt_generator_factory as _adapt_generator_factory,
    int_add as _int_add,
    int_mul as _int_mul,
    int_negate as _int_negate,
    list_get as _list_get,
    list_join as _list_join,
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


_console: _LoggingConsole = _LoggingConsole(__name__)
_console.log(scan(('a', 'x', 'stop', 'a')))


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
