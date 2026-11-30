from abc import ABCMeta as _ABCMeta, abstractmethod as _abstractmethod
from collections.abc import Callable as _Callable
from temper_core import (
    LoggingConsole as _LoggingConsole,
    ParseError as _ParseError,
    TemperFuture as _TemperFuture,
    int_add as _int_add,
    string_to_int32 as _string_to_int32,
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


def _parsed(text: str, /) -> int:
    n = _string_to_int32(text)
    t_0: int
    try:
        t_0 = host_fails(1)
    except Oops as t_1:
        raise BaseException('panic') from t_1
    return _int_add(n, t_0)


_console: _LoggingConsole = _LoggingConsole(__name__)
_console.log('before')
_v: int
try:
    _v = _parsed('1')
except _ParseError:
    _v = -1
_console.log(f'after {_v}')
