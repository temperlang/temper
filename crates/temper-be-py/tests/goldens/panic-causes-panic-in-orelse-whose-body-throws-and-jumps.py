from abc import ABCMeta as _ABCMeta, abstractmethod as _abstractmethod
from collections.abc import Sequence as _Sequence
from temper_core import (
    LoggingConsole as _LoggingConsole,
    int_add as _int_add,
    list_get as _list_get,
)

__all__ = ()


class _Problem(Exception, metaclass=_ABCMeta):
    __slots__ = ()

    @property
    @_abstractmethod
    def message(self, /) -> str:
        ...

    def __str__(self, /) -> str:
        return self.message


class _NotPositive(_Problem):
    __slots__ = ('_n',)
    _n: int

    def __init__(self, /, n: int) -> None:
        self._n = n

    @property
    def n(self, /) -> int:
        return self._n

    @property
    def message(self, /) -> str:
        return f'not positive (n: {self._n})'


def _noisy(n: int, /) -> int:
    _console.log(f'made {n}')
    return n


def _first(ns: _Sequence[int], /) -> int:
    found = 0
    i = 0
    while i < len(ns):
        n = _list_get(ns, i)
        try:
            if n <= 0:
                raise _NotPositive(_noisy(n))
            if found > 0:
                break
            found = n
        except _NotPositive as failure:
            raise BaseException('panic') from failure
        i = _int_add(i, 1)
    return found


_console: _LoggingConsole = _LoggingConsole(__name__)
_console.log('before')
_console.log(f'after {_first((1, -2))}')
