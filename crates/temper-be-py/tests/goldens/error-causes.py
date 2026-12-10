from abc import ABCMeta as _ABCMeta, abstractmethod as _abstractmethod
from collections.abc import Callable as _Callable, Sequence as _Sequence
from concurrent.futures import Future as _Future
from temper_core import (
    LoggingConsole as _LoggingConsole,
    adapt_generator_factory as _adapt_generator_factory,
    error_cause as _error_cause,
    int_add as _int_add,
    list_get as _list_get,
)
from typing import Any as _Any, Generator as _Generator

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


def _looped(ns: _Sequence[int], /) -> int:
    try:
        return _first(10)
    except _First as e:
        length = len(ns)
        i = 0
        while i < length:
            n = _list_get(ns, i)
            i = _int_add(i, 1)
            if n > 12:
                raise _First(n) from e
        return 0


def _nested() -> int:
    try:
        return _first(11)
    except _First:
        try:
            return _second()
        except _Second as f:
            raise _First(12) from f


def _after() -> int:
    try:
        return _first(13)
    except _First as e:
        try:
            _second()
        except _Second:
            pass
        raise _Second() from e


def _calling(f: _Callable[[], int], /) -> int:
    return f()


def _literal() -> int:
    try:
        return _first(14)
    except _First:
        def fn() -> int:
            raise _Second()
        return _calling(fn)


def _made(make: _Callable[[], _Generator[_Any, _Any, None]], /) -> _Generator[_Any, _Any, None]:
    return make()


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
try:
    _looped((15,))
except ErrorCausesError as _e10:
    _report('looped', _e10)
try:
    _nested()
except ErrorCausesError as _e11:
    _report('nested', _e11)
try:
    _after()
except ErrorCausesError as _e12:
    _report('after', _e12)
try:
    _literal()
except ErrorCausesError as _e13:
    _report('literal', _e13)


@_adapt_generator_factory
def _fn(do_await: _Callable[[_Future[_Any]], _Any], /) -> _Generator[_Any, _Any, None]:
    try:
        try:
            _first(17)
        except _First as e:
            yield 1
            raise _Second() from e
    except _Second as e2:
        _report('yielded', e2)


_g: _Generator[_Any, _Any, None] = _made(_fn)
next(_g, None)
next(_g, None)
