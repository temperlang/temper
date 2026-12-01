from abc import ABCMeta as _ABCMeta, abstractmethod as _abstractmethod
from collections.abc import Callable as _Callable, Sequence as _Sequence
from count_errors import CountError as _CountError, parse_count as _parse_count
from temper_core import (
    LoggingConsole as _LoggingConsole,
    TemperFuture as _TemperFuture,
    int_div as _int_div,
    list_get as _list_get,
    list_map as _list_map,
)

__all__ = ('OopsError', 'Oops', 'host_fails', 'specific', 'host_broken')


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


def _divided(n: int, /) -> int:
    if n < 0:
        raise Oops()
    return _int_div(10, n)


_console: _LoggingConsole = _LoggingConsole(__name__)
_console.log('before')
_d: _Sequence[int]
try:
    _d = _list_map(('zero',), lambda t: _divided(_parse_count(t)))
except (OopsError, _CountError):
    _d = (-1,)
_console.log(f'after {_list_get(_d, 0)}')
