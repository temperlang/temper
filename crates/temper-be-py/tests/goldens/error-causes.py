from abc import ABCMeta as _ABCMeta, abstractmethod as _abstractmethod
from temper_core import (
    LoggingConsole as _LoggingConsole,
    error_cause as _error_cause,
)

__all__ = (
    'ErrorCausesError',
    'NotFound',
    'lookup',
    'Wrapped',
    'wrap_lookup',
    'Retry',
    'retried',
)


class ErrorCausesError(Exception, metaclass=_ABCMeta):
    __slots__ = ()

    @property
    @_abstractmethod
    def message(self, /) -> str:
        ...

    def __str__(self, /) -> str:
        return self.message


class NotFound(ErrorCausesError):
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


def lookup(key: str, /) -> int:
    if key == 'a':
        return 1
    raise NotFound(key)


class Wrapped(ErrorCausesError):
    __slots__ = ('_label', '_first')
    _label: str
    _first: 'Wrapped | None'

    def __init__(self, /, label: str, first: 'Wrapped | None') -> None:
        self._label = label
        self._first = first

    @property
    def label(self, /) -> str:
        return self._label

    @property
    def first(self, /) -> 'Wrapped | None':
        return self._first

    @property
    def message(self, /) -> str:
        return f"wrapped (label: {self._label}, first: {'null' if self._first is None else 'Wrapped'})"


def wrap_lookup(name: str, /) -> int:
    try:
        return lookup(name)
    except NotFound as failure:
        raise Wrapped('outer', Wrapped('inner', None)) from failure


class Retry(ErrorCausesError):
    __slots__ = ('_reason', '_tries')
    _reason: str
    _tries: int

    def __init__(self, /, cause: str, tries: int | None = None) -> None:
        if tries is None:
            tries = 1
        self._reason = f'retry {cause}'
        self._tries = tries

    @property
    def reason(self, /) -> str:
        return self._reason

    @property
    def tries(self, /) -> int:
        return self._tries

    @property
    def message(self, /) -> str:
        return f'retry (reason: {self._reason}, tries: {self._tries})'


def retried(name: str, n: int, /) -> int:
    try:
        return lookup(name)
    except NotFound as failure:
        if n > 1:
            raise Retry(name, n) from failure
        raise Retry(name) from failure
        return None


def _first_cause(name: str, /) -> str:
    try:
        return str(wrap_lookup(name))
    except Wrapped as e:
        first: Wrapped | None = e.first
        inner = 'none' if first is not None and _error_cause(first) is None else 'some'
        return f"{e.label} {'none' if (subject := None if (subject2 := _error_cause(e)) is None else str(subject2)) is None else subject}, {'-' if (subject3 := None if first is None else first.label) is None else subject3} {inner}"


def _retry_cause(name: str, n: int, /) -> str:
    try:
        return str(retried(name, n))
    except Retry as e:
        return f"{e.reason} {e.tries} {'none' if (subject := None if (subject2 := _error_cause(e)) is None else str(subject2)) is None else subject}"


class _First(ErrorCausesError):
    __slots__ = ('_n',)
    _n: int

    def __init__(self, /, n: int) -> None:
        self._n = n

    @property
    def n(self, /) -> int:
        return self._n

    @property
    def message(self, /) -> str:
        return f'first (n: {self._n})'


class _Second(ErrorCausesError):
    __slots__ = ()

    @property
    def message(self, /) -> str:
        return 'second'


def _first(n: int, /) -> int:
    raise _First(n)


def _second() -> int:
    raise _Second()


def _again() -> int:
    try:
        return _first(1)
    except _First as e:
        raise e


def _wrapped() -> int:
    try:
        return _first(2)
    except _First as e:
        raise _Second() from e


def _called() -> int:
    try:
        return _first(3)
    except _First:
        return _second()


def _twice() -> int:
    try:
        return _wrapped()
    except ErrorCausesError as e:
        raise e


def _rewrapped() -> int:
    try:
        return _wrapped()
    except ErrorCausesError as e:
        raise _First(4) from e


def _thrown_before() -> int:
    try:
        return _first(6)
    except _First:
        raise _kept


def _made_before(n: int, /) -> int:
    try:
        return _first(n)
    except _First:
        raise _fresh


def _chain(e: Exception, /) -> str:
    c: Exception | None = _error_cause(e)
    if c is None:
        return str(e)
    else:
        return f'{str(e)} <- {_chain(c)}'


def _report(name: str, e: Exception, /) -> int:
    _console.log(f'{name}: {_chain(e)}')
    return 0


_console: _LoggingConsole = _LoggingConsole(__name__)
_console.log(_first_cause('x'))
_console.log(f"{_retry_cause('y', 1)}; {_retry_cause('z', 3)}")
_kept: _First = _First(0)
try:
    _first(5)
except _First as _e:
    _kept = _e
_fresh: _First = _First(7)
try:
    _again()
except _First as _e2:
    _report('again', _e2)
try:
    _wrapped()
except ErrorCausesError as _e3:
    _report('wrapped', _e3)
try:
    _called()
except _Second as _e4:
    _report('called', _e4)
try:
    _twice()
except ErrorCausesError as _e5:
    _report('twice', _e5)
try:
    _rewrapped()
except ErrorCausesError as _e6:
    _report('rewrapped', _e6)
try:
    _thrown_before()
except _First as _e7:
    _report('thrown before', _e7)
try:
    _made_before(8)
except _First as _e8:
    _report('made before', _e8)
try:
    _made_before(9)
except _First as _e9:
    _report('made before', _e9)
