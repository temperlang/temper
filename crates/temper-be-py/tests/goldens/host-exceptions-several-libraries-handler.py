from abc import ABCMeta as _ABCMeta, abstractmethod as _abstractmethod
from collections.abc import Callable as _Callable
from count_errors import CountError as _CountError, parse_count as _parse_count
from temper_core import (
    LoggingConsole as _LoggingConsole,
    TemperFuture as _TemperFuture,
    int_add as _int_add,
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


_console: _LoggingConsole = _LoggingConsole(__name__)
_console.log('before')
_j: int
try:
    _j = _int_add(_parse_count('two'), host_fails(1))
except (_CountError, OopsError) as _e:
    _console.log(f'caught {str(_e)}')
    _j = -1
_console.log(f'after {_j}')
