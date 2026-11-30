from abc import ABCMeta as _ABCMeta, abstractmethod as _abstractmethod
from count_errors import CountError as _CountError, parse_count as _parse_count
from temper_core import (
    LoggingConsole as _LoggingConsole,
    error_cause as _error_cause,
    int_add as _int_add,
    int_div as _int_div,
)

__all__ = ('HostDeclaredErrorsError', 'NotFound', 'host_lookup')


# A specification: `NotFound` is the library's own error class, in the
# module this code joins, as the Python backend names it.
class _connected:
    def host_lookup(key: str) -> int:
        if key == "bug":
            raise RuntimeError("host bug")
        if key == "a":
            return 1
        raise NotFound(key)  # noqa: F821


class HostDeclaredErrorsError(Exception, metaclass=_ABCMeta):
    __slots__ = ()

    @property
    @_abstractmethod
    def message(self, /) -> str:
        ...

    def __str__(self, /) -> str:
        return self.message


class NotFound(HostDeclaredErrorsError):
    __slots__ = ('_key',)
    _key: str

    def __init__(self, /, key: str) -> None:
        self._key = key

    @property
    def key(self, /) -> str:
        return self._key

    @property
    def message(self, /) -> str:
        return f'not found (key: {self._key})'


def host_lookup(key: str, /) -> int:
    return _connected.host_lookup(key)


def _total(key: str, count: str, /) -> int:
    try:
        return _int_add(host_lookup(key), _parse_count(count))
    except (HostDeclaredErrorsError, _CountError) as e:
        _console.log(f'caught {str(e)}')
        return -1 if isinstance(e, NotFound) else -2


class _Unreadable(HostDeclaredErrorsError):
    __slots__ = ('_key',)
    _key: str

    def __init__(self, /, key: str) -> None:
        self._key = key

    @property
    def key(self, /) -> str:
        return self._key

    @property
    def message(self, /) -> str:
        return f'unreadable (key: {self._key})'


def _reading(key: str, count: str, /) -> int:
    try:
        return _int_add(host_lookup(key), _parse_count(count))
    except (HostDeclaredErrorsError, _CountError) as failure:
        raise _Unreadable(key) from failure


class _Problem(Exception, metaclass=_ABCMeta):
    __slots__ = ()

    @property
    @_abstractmethod
    def message(self, /) -> str:
        ...

    def __str__(self, /) -> str:
        return self.message


class _Zero(_Problem):
    __slots__ = ()

    @property
    def message(self, /) -> str:
        return 'zero'


def _nonzero(n: int, /) -> int:
    if n == 0:
        raise _Zero()
    else:
        return n


def _ratio(key: str, count: str, /) -> int:
    try:
        return _int_div(host_lookup(key), _nonzero(_parse_count(count)))
    except (HostDeclaredErrorsError, _Problem, _CountError):
        return -9


_console: _LoggingConsole = _LoggingConsole(__name__)
_console.log('before')
_console.log(f"{_total('a', 'two')} {_total('z', 'two')} {_total('a', 'x')}")
_r: int
try:
    _r = _reading('a', 'x')
except _Unreadable as _e:
    _console.log(f"{str(_e)}, caused by {'nothing' if (_subject := None if (_subject2 := _error_cause(_e)) is None else str(_subject2)) is None else _subject}")
    _r = 0
_console.log(f"{_r} {_ratio('a', 'two')} {_ratio('a', 'zero')} {_ratio('a', 'x')} {_ratio('z', 'two')}")
_parse_count('x')
_console.log('after')
