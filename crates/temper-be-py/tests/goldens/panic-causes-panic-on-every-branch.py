from abc import ABCMeta as _ABCMeta, abstractmethod as _abstractmethod
from temper_core import LoggingConsole as _LoggingConsole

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


_console: _LoggingConsole = _LoggingConsole(__name__)
_console.log('before')
_k: int
try:
    _k = _positive(1)
except _NotPositive:
    _k = 0
if _k > 0:
    raise BaseException('panic')
else:
    try:
        _positive(-1)
    except _NotPositive as _failure:
        raise BaseException('panic') from _failure
    raise BaseException('panic')
_console.log('after')
