from abc import ABCMeta as _ABCMeta, abstractmethod as _abstractmethod
from collections.abc import Callable as _Callable, Sequence as _Sequence
from count_errors import CountError as _CountError, parse_count as _parse_count
from temper_core import (
    LoggingConsole as _LoggingConsole,
    TemperFuture as _TemperFuture,
    int_add as _int_add,
    list_get as _list_get,
    list_join as _list_join,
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


def _checked(n: int, /) -> int:
    if n > 1:
        raise Oops()
    return n


def _counted(texts: _Sequence[str], /) -> str:
    try:
        counts = _list_map(texts, lambda t: _checked(_parse_count(t)))
    except (OopsError, _CountError) as e:
        _console.log(f'caught {str(e)}')
        counts = ()
    return f"[{_list_join(counts, ',', lambda n: str(n))}]"


_console: _LoggingConsole = _LoggingConsole(__name__)
_console.log('before')
_console.log(f"counted {_counted(('zero', 'zero'))}")
_console.log(f"counted {_counted(('zero', 'nine'))}")
_console.log(f"counted {_counted(('two',))}")
_h: _Sequence[int]
try:
    _h = _list_map(('zero',), lambda t: _int_add(_parse_count(t), host_fails(1)))
except (OopsError, _CountError):
    _h = (-1,)
_console.log(f'after {_list_get(_h, 0)}')
