from abc import ABCMeta as _ABCMeta, abstractmethod as _abstractmethod
from temper_core import LoggingConsole as _LoggingConsole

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


def _risky(n: int, /) -> int:
    if n > 1:
        raise BaseException('panic')
    if n > 0:
        raise NotFound('n')
    return n


_console: _LoggingConsole = _LoggingConsole(__name__)
_console.log('before')
_r: int
try:
    _r = _risky(2)
except NotFound:
    _r = -1
_console.log(f'after {_r}')
