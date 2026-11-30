from abc import ABCMeta as _ABCMeta, abstractmethod as _abstractmethod
from collections.abc import Callable as _Callable
from temper_core import (
    LoggingConsole as _LoggingConsole,
    TemperFuture as _TemperFuture,
    int_div as _int_div,
)

__all__ = ('OopsError', 'Oops', 'host_fails', 'specific', 'host_broken')


from concurrent.futures import Future as _Future


class _connected:
    def host_fails(n: int) -> int:
        raise RuntimeError("host io failed") from OSError("disk full")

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
_d: int
try:
    _d = _divided(0)
except Oops:
    _d = -1
_console.log(f'after {_d}')
