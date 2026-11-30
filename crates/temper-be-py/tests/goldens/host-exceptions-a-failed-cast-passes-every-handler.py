from abc import ABCMeta as _ABCMeta, abstractmethod as _abstractmethod
from collections.abc import Callable as _Callable, Sequence as _Sequence
from count_errors import CountError as _CountError, parse_count as _parse_count
from temper_core import (
    LoggingConsole as _LoggingConsole,
    TemperFuture as _TemperFuture,
    cast_by_type as _cast_by_type,
    int_add as _int_add,
    list_get as _list_get,
)

__all__ = (
    'OopsError',
    'Oops',
    'host_fails',
    'specific',
    'host_broken',
    'Shape',
    'Square',
    'Circle',
)


from concurrent.futures import Future as _Future


class _connected:
    def host_fails(n: int) -> int:
        raise ValueError("host io failed") from OSError("disk full")

    def host_broken() -> "_Future[int]":
        broken: "_Future[int]" = _Future()
        broken.set_exception(RuntimeError("host promise broken"))
        return broken


class OopsError(Exception, metaclass=_ABCMeta):
    __slots__ = ()

    @property
    @_abstractmethod
    def message(self, /) -> str:
        ...

    def __str__(self, /) -> str:
        return self.message


class Oops(OopsError):
    __slots__ = ()

    @property
    def message(self, /) -> str:
        return 'oops'


def host_fails(n: int, /) -> int:
    return _connected.host_fails(n)


def specific(f: _Callable[[], int], /) -> int:
    try:
        return f()
    except Oops:
        return -1


def host_broken() -> _TemperFuture[int]:
    return _connected.host_broken()


class Shape(metaclass=_ABCMeta):
    __slots__ = ()


class Square(Shape):
    __slots__ = ('_side',)
    _side: int

    def __init__(self, /, side: int) -> None:
        self._side = side

    @property
    def side(self, /) -> int:
        return self._side


class Circle(Shape):
    __slots__ = ()


def _checked(n: int, /) -> int:
    if n < 0:
        raise Oops()
    return n


_console: _LoggingConsole = _LoggingConsole(__name__)
_console.log('before')
_shapes: _Sequence[Shape] = (Square(2), Circle())
_total: int
try:
    _side = _cast_by_type(_list_get(_shapes, 1), Square).side
    _total = _int_add(_parse_count('two'), _checked(_side))
except (_CountError, OopsError) as _e:
    _console.log(f'caught {str(_e)}')
    _total = -1
_console.log(f'after {_total}')
