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


def _zero() -> int:
    raise _NotPositive(0)


def _again(n: int, /) -> int:
    try:
        return _positive(n)
    except _NotPositive as e:
        try:
            return _zero()
        except _NotPositive:
            raise e


def _twice(n: int, /) -> int:
    try:
        return _again(n)
    except _NotPositive as e:
        raise e


_console: _LoggingConsole = _LoggingConsole(__name__)
_console.log('before')
_twice(-1)
_console.log('after')
