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


def _positive(n: int, /) -> int:
    if n <= 0:
        raise _NotPositive(n)
    return n


def _read(ls: _Sequence[int], i: int, /) -> int:
    _positive(_int_add(i, 1))
    return _list_get(ls, i)


_console: _LoggingConsole = _LoggingConsole(__name__)
_console.log('before')
_r: int
try:
    _r = _read((1, 2), 5)
except _NotPositive as _failure:
    raise BaseException('panic') from _failure
_console.log(f'after {_r}')
