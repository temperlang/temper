from abc import ABCMeta as _ABCMeta, abstractmethod as _abstractmethod
from collections.abc import Callable as _Callable, Sequence as _Sequence
from concurrent.futures import Future as _Future
from temper_core import (
    BrokenPromise as _BrokenPromise,
    CoreError as _CoreError,
    LoggingConsole as _LoggingConsole,
    MissingKey as _MissingKey,
    Pair as _Pair,
    TemperFuture as _TemperFuture,
    adapt_generator_factory as _adapt_generator_factory,
    async_launch as _async_launch,
    boolean_to_string as _boolean_to_string,
    complete_promise as _complete_promise,
    float64_to_string as _float64_to_string,
    int_add as _int_add,
    int_mul as _int_mul,
    int_negate as _int_negate,
    int_sub as _int_sub,
    list_get as _list_get,
    list_join as _list_join,
    list_map as _list_map,
    map_constructor as _map_constructor,
    mapped_get as _mapped_get,
    new_unbound_promise as _new_unbound_promise,
    string_to_int32 as _string_to_int32,
)
from types import MappingProxyType as _MappingProxyType
from typing import (
    Any as _Any,
    Generator as _Generator,
    TypeAlias as _TypeAlias,
)

__all__ = ()


class _DeclaredErrorsError(Exception, metaclass=_ABCMeta):
    __slots__ = ()

    @property
    @_abstractmethod
    def message(self, /) -> str:
        ...

    def __str__(self, /) -> str:
        return self.message


class _NotFound(_DeclaredErrorsError):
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


def _lookup(key: str, /) -> int:
    if key == 'a':
        return 1
    if key == 'b':
        return 2
    raise _NotFound(key)


def _sum(a: str, b: str, /) -> int:
    x = _lookup(a)
    y = _lookup(b)
    return _int_add(x, y)


def _shown(a: str, b: str, /) -> str:
    total: int
    caught: _NotFound | None = None
    held: int | None = None
    try:
        held = _sum(a, b)
    except _NotFound as failure:
        caught = failure
    if held is None:  # pyright: ignore[reportUnnecessaryComparison]
        assert caught is not None
        e = caught
        return f'no {e.key}'
    else:
        total = held
    return str(total)


class _Lookups:
    __slots__ = ('_first', '_second')
    _first: int
    _second: int

    def __init__(self, /, key: str) -> None:
        self._first = _lookup('a')
        self._second = _lookup(key)

    @property
    def first(self, /) -> int:
        return self._first

    @property
    def second(self, /) -> int:
        return self._second


class _Unready:
    __slots__ = ('_value',)
    _value: int

    def __init__(self, /) -> None:
        self._value = _lookup('u')

    @property
    def value(self, /) -> int:
        return self._value


def _made(key: str, /) -> str:
    l: _Lookups
    caught: _NotFound | None = None
    held: _Lookups | None = None
    try:
        held = _Lookups(key)
    except _NotFound as failure:
        caught = failure
    if held is None:  # pyright: ignore[reportUnnecessaryComparison]
        assert caught is not None
        e = caught
        return f'no {e.key}'
    else:
        l = held
    return f'{l.first} {l.second}'


class _SignError(Exception, metaclass=_ABCMeta):
    __slots__ = ()

    @property
    @_abstractmethod
    def message(self, /) -> str:
        ...

    def __str__(self, /) -> str:
        return self.message


class _EmptyText(_SignError):
    __slots__ = ()

    @property
    def message(self, /) -> str:
        return 'empty text'


class _BadSign(_SignError):
    __slots__ = ('_text',)
    _text: str

    def __init__(self, /, text: str) -> None:
        self._text = text

    @property
    def text(self, /) -> str:
        return self._text

    @property
    def message(self, /) -> str:
        return f'bad sign (text: {self._text})'


def _sign(text: str, /) -> int:
    if text == '+':
        return 1
    elif text == '-':
        return -1
    else:
        raise _BadSign(text)


def _parse_sign(text: str, /) -> int:
    if text == '':
        raise _EmptyText()
    return _sign(text)


def _describe(e: _SignError, /) -> str:
    if isinstance(e, _EmptyText):
        return 'empty'
    elif isinstance(e, _BadSign):
        return f'bad sign {e.text}'
    else:
        raise BaseException('panic')


def _rethrown(p: _NotFound, /) -> int:
    raise p


class _ConfigError(_DeclaredErrorsError):
    __slots__ = ('_setting',)
    _setting: str

    def __init__(self, /, setting: str) -> None:
        self._setting = setting

    @property
    def setting(self, /) -> str:
        return self._setting

    @property
    def message(self, /) -> str:
        return f'config error (setting: {self._setting})'


def _setting(name: str, /) -> int:
    try:
        return _lookup(name)
    except _NotFound as e:
        raise _ConfigError(f'{name}: missing {e.key}') from e


_Step: _TypeAlias = _Callable[[int], int]
'Parameters: `x`.'
_Stepper: _TypeAlias = _Callable[[_Step], int]
'Parameters: `f`.'


def _stepper(key: str, /) -> _Stepper:
    _lookup(key)
    return lambda f: f(10)


def _once(f: _Step, /) -> int:
    return f(1)


def _twice(x: int, /) -> int:
    return _int_mul(x, 2)


def _pair(a: str, b: str, /) -> str:
    try:
        x = _lookup(a)
        try:
            y = _lookup(b)
        except _NotFound:
            y = 0
        return f'{x}+{y}'
    except _NotFound as e:
        return f'outer {e.key}'


def _parsed_at(m: _MappingProxyType[str, str], key: str, /) -> int:
    text = _mapped_get(m, key)
    return _string_to_int32(text)


def _parsed_or(m: _MappingProxyType[str, str], key: str, /) -> str:
    try:
        return str(_parsed_at(m, key))
    except _CoreError as e:
        return 'missing' if isinstance(e, _MissingKey) else 'bad'


class _Retry(_DeclaredErrorsError):
    __slots__ = ('_status', '_again')
    _status: int
    _again: bool

    def __init__(self, /, status: int, again: bool) -> None:
        self._status = status
        self._again = again

    @property
    def status(self, /) -> int:
        return self._status

    @property
    def again(self, /) -> bool:
        return self._again

    @property
    def message(self, /) -> str:
        return f'retry (status: {self._status}, again: {_boolean_to_string(self._again)})'


class _Range(_DeclaredErrorsError):
    __slots__ = ('_low', '_high', '_secret', '_note')
    _low: int
    _high: float
    _secret: str
    _note: str | None

    def __init__(self, /, low: int, high: float, secret: str) -> None:
        self._low = low
        self._high = high
        self._secret = secret
        self._note = None

    @property
    def low(self, /) -> int:
        return self._low

    @property
    def high(self, /) -> float:
        return self._high

    @property
    def note(self, /) -> str | None:
        return self._note

    @property
    def has_secret(self, /) -> bool:
        return not not self._secret

    @property
    def message(self, /) -> str:
        return f"range (low: {self._low}, high: {_float64_to_string(self._high)}, note: {'null' if self._note is None else self._note})"


class _Wrapped(_DeclaredErrorsError):
    __slots__ = ('_inner', '_any', '_maybe', '_all')
    _inner: _NotFound
    _any: _DeclaredErrorsError
    _maybe: _DeclaredErrorsError | None
    _all: _Sequence[int]

    def __init__(self, /, inner: _NotFound, any: _DeclaredErrorsError, maybe: _DeclaredErrorsError | None, all: _Sequence[int]) -> None:
        self._inner = inner
        self._any = any
        self._maybe = maybe
        self._all = all

    @property
    def inner(self, /) -> _NotFound:
        return self._inner

    @property
    def any(self, /) -> _DeclaredErrorsError:
        return self._any

    @property
    def maybe(self, /) -> _DeclaredErrorsError | None:
        return self._maybe

    @property
    def all(self, /) -> _Sequence[int]:
        return self._all

    @property
    def message(self, /) -> str:
        return f"wrapped (inner: NotFound, any: {'NotFound' if isinstance(self._any, _NotFound) else 'ConfigError' if isinstance(self._any, _ConfigError) else 'Retry' if isinstance(self._any, _Retry) else 'Range' if isinstance(self._any, _Range) else 'Wrapped' if isinstance(self._any, _Wrapped) else 'Unexpected' if isinstance(self._any, _Unexpected) else 'Labeled' if isinstance(self._any, _Labeled) else 'Detailed' if isinstance(self._any, _Detailed) else 'DeclaredErrorsError'}, maybe: {'null' if self._maybe is None else 'NotFound' if isinstance(self._maybe, _NotFound) else 'ConfigError' if isinstance(self._maybe, _ConfigError) else 'Retry' if isinstance(self._maybe, _Retry) else 'Range' if isinstance(self._maybe, _Range) else 'Wrapped' if isinstance(self._maybe, _Wrapped) else 'Unexpected' if isinstance(self._maybe, _Unexpected) else 'Labeled' if isinstance(self._maybe, _Labeled) else 'Detailed' if isinstance(self._maybe, _Detailed) else 'DeclaredErrorsError'}, all: List)"


class _SyntaxProblem(_DeclaredErrorsError):
    __slots__ = ()


class _Unexpected(_SyntaxProblem):
    __slots__ = ('_offset', '_message')
    _offset: int
    _message: str

    def __init__(self, /, offset: int, message: str) -> None:
        self._offset = offset
        self._message = message

    @property
    def offset(self, /) -> int:
        return self._offset

    @property
    def message(self, /) -> str:
        return self._message


class _Labeled(_DeclaredErrorsError):
    __slots__ = ('_code',)
    _code: int

    def __init__(self, /, code: int) -> None:
        self._code = code

    @property
    def code(self, /) -> int:
        return self._code

    def to_string(self, /) -> str:
        return f'labeled {self._code}'

    @property
    def message(self, /) -> str:
        return f'labeled (code: {self._code})'


def _joined(keys: _Sequence[str], /) -> str:
    def add(i: int, /) -> str:
        if i >= len(keys):
            return ''
        return str(_lookup(_list_get(keys, i))) + add(_int_add(i, 1))
    return add(0)


def _parity(n: int, key: str, /) -> str:
    def even(k: int, /) -> int:
        if k == 0:
            return _lookup(key)
        else:
            return odd(_int_sub(k, 1))
    def odd(k: int, /) -> int:
        if k == 0:
            return _int_negate(_lookup(key))
        else:
            return even(_int_sub(k, 1))
    both = _list_map((n, _int_add(n, 1)), even)
    return f'{_list_get(both, 0)},{_list_get(both, 1)}'


class _Keyed:
    __slots__ = ('_key',)
    _key: str

    def __init__(self, /, key: str) -> None:
        self._key = key

    @property
    def key(self, /) -> str:
        return self._key

    def deep(self, n: int, /) -> int:
        def down(k: int, /) -> int:
            if k <= 0:
                return _lookup(self._key)
            else:
                return _int_add(up(_int_sub(k, 1)), 1)
        def up(k: int, /) -> int:
            return down(_int_sub(k, 1))
        return down(n)


def _parity_of(key: str, /) -> str:
    try:
        return _parity(3, key)
    except _NotFound as e:
        return f'no {e.key}'


class _Detailed(_DeclaredErrorsError):
    __slots__ = ('_data', '_source', '_stack_trace', '_help_link')
    _data: int
    _source: str
    _stack_trace: str
    _help_link: str

    def __init__(self, /, data: int, source: str, stack_trace: str, help_link: str) -> None:
        self._data = data
        self._source = source
        self._stack_trace = stack_trace
        self._help_link = help_link

    @property
    def data(self, /) -> int:
        return self._data

    @property
    def source(self, /) -> str:
        return self._source

    @property
    def stack_trace(self, /) -> str:
        return self._stack_trace

    @property
    def help_link(self, /) -> str:
        return self._help_link

    def get_cause(self, /) -> str:
        return f'{self._source}:{self._data}'

    @property
    def message(self, /) -> str:
        return f'detailed (data: {self._data}, source: {self._source}, stackTrace: {self._stack_trace}, helpLink: {self._help_link})'


def _detailed() -> int:
    raise _Detailed(4, 'src', 'trace', 'help')


def _noted(key: str, /) -> int:
    _console.log(f'looking up {key}')
    return _lookup(key)


_console: _LoggingConsole = _LoggingConsole(__name__)
_found: int
try:
    _found = _lookup('a')
except _NotFound:
    _found = -1
_missing: int
try:
    _missing = _lookup('z')
except _NotFound:
    _missing = -1
_console.log(f'{_found} {_missing}')
_n: int
try:
    _n = _lookup('q')
except _NotFound as _e:
    _console.log(f'not found: {_e.key}')
    _n = 0
_m: int
try:
    _m = _lookup('b')
except _NotFound:
    _m = -1
_console.log(f'{_n} {_m}')
_console.log(f"{_shown('a', 'b')} {_shown('a', 'x')} {_shown('y', 'z')}")
_t_0: _Unready | None
try:
    _t_0 = _Unready()
except _NotFound as _e2:
    _console.log(f'unready: no {_e2.key}')
    _t_0 = None
_unready: int = -1 if (_subject := None if (_subject2 := _t_0) is None else _subject2.value) is None else _subject
_console.log(f"{_made('b')}, {_made('x')}, {_unready}")
_list = ('+', '-', '', 'x')
_length = len(_list)
_i = 0
while _i < _length:
    _t = _list_get(_list, _i)
    _i = _int_add(_i, 1)
    _s: int
    _caught: _SignError | None = None
    _held: int | None = None
    try:
        _held = _parse_sign(_t)
    except _SignError as _failure:
        _caught = _failure
    if _held is None:  # pyright: ignore[reportUnnecessaryComparison]
        assert _caught is not None
        _e3 = _caught
        _console.log(_describe(_e3))
        continue
    else:
        _s = _held
    _console.log(str(_s))
_code: int
try:
    _code = _parse_sign('?')
except _SignError as _e4:
    _t_2: int
    if isinstance(_e4, _EmptyText):
        _t_2 = 0
    else:
        _t_1: int
        if isinstance(_e4, _BadSign):
            _t_1 = 9
        else:
            raise BaseException('panic')
        _t_2 = _t_1
    _code = _t_2
_console.log(str(_code))
_kept: _NotFound = _NotFound('none')
_v: int
try:
    _v = _lookup('k')
except _NotFound as _e5:
    _kept = _e5
    _v = -1
_problems: _Sequence[_NotFound] = (_NotFound('x'), _kept)
_console.log(f"{_v} {_list_join(_problems, ',', lambda p: p.key)}")
_w: int
try:
    _w = _rethrown(_kept)
except _NotFound as _e6:
    _console.log(f'again {_e6.key}')
    _w = 0
_port: int
try:
    _port = _setting('port')
except _ConfigError as _e7:
    _console.log(_e7.setting)
    _port = -1
_first: int
try:
    _first = _setting('a')
except _ConfigError:
    _first = -1
_console.log(f'{_port} {_first}')
_t_3: _Stepper
try:
    _t_3 = _stepper('z')
except _NotFound:
    _t_3 = _once
_called: int = _t_3(lambda x: _int_add(x, 1))
_t_4: _Stepper
try:
    _t_4 = _stepper('a')
except _NotFound:
    _t_4 = _once
_called_or_else: int = _t_4(lambda x: _int_add(x, 1))
_t_5: str
try:
    _t_5 = str(_lookup('z'))
except _NotFound:
    _t_5 = ''
_empty: bool = not _t_5
_t_6: int
try:
    _t_6 = _lookup('z')
except _NotFound:
    _t_6 = 4
_argued: int = _twice(_t_6)
_t_7: int
try:
    _t_7 = _lookup('b')
except _NotFound:
    _t_7 = 0
_t_8: int
try:
    _t_8 = _lookup('z')
except _NotFound:
    _t_8 = 5
_summed: int = _int_add(_t_7, _t_8)
_t_10 = _boolean_to_string(_empty)
_t_9: str
try:
    _t_9 = str(_lookup('z'))
except _NotFound as _e8:
    _t_9 = _e8.key
_console.log(f'{_called} {_called_or_else} {_t_10} {_argued} {_summed} <{_t_9}>')
_console.log(f"{_pair('a', 'z')} {_pair('z', 'a')}")
_total: int = 0
_list2 = ('a', 'b', 'c', 'a')
_length2 = len(_list2)
_i2 = 0
while _i2 < _length2:
    _k = _list_get(_list2, _i2)
    _i2 = _int_add(_i2, 1)
    _t2: int
    _held2: int | None = None
    try:
        _held2 = _lookup(_k)
    except _NotFound:
        pass
    if _held2 is None:  # pyright: ignore[reportUnnecessaryComparison]
        break
    else:
        _t2 = _held2
    _total = _int_add(_total, _t2)
_console.log(str(_total))
_digits: _MappingProxyType[str, str] = _map_constructor((_Pair('a', '12'), _Pair('b', 'x')))
_console.log(f"{_parsed_or(_digits, 'a')} {_parsed_or(_digits, 'b')} {_parsed_or(_digits, 'c')}")
_console.log(str(_Retry(503, True)))
_range: _Range = _Range(1, 3.0, 's')
_console.log(f'{str(_range)}, secret {_boolean_to_string(_range.has_secret)}')
_wrapped: _Wrapped = _Wrapped(_NotFound('z'), _Retry(1, False), _NotFound('y'), (1,))
_console.log(f'{str(_wrapped)}, of {_wrapped.inner.key} {len(_wrapped.all)}')
_unexpected: _Unexpected = _Unexpected(4, 'unexpected `)`')
_problem: _DeclaredErrorsError = _unexpected
_any_error: Exception = _unexpected
_console.log(f'{_unexpected.message} at {_unexpected.offset}; {str(_problem)}; {str(_any_error)}')
_labeled: _Labeled = _Labeled(7)
_labeled_error: _DeclaredErrorsError = _labeled
_console.log(f'{str(_labeled)}; {str(_labeled_error)}; {_labeled.to_string()}; {_labeled.to_string()}')
_t_11: str
try:
    _t_11 = _joined(('a', 'b', 'a'))
except _NotFound:
    _t_11 = '?'
_t_12: str
try:
    _t_12 = _joined(('a', 'q'))
except _NotFound as _e9:
    _t_12 = f'no {_e9.key}'
_console.log(f'{_t_11} {_t_12}')
_t_16 = _parity_of('b')
_t_15 = _parity_of('p')
_t_13: int
try:
    _t_13 = _Keyed('a').deep(4)
except _NotFound:
    _t_13 = -1
_t_14: int
try:
    _t_14 = _Keyed('k').deep(4)
except _NotFound:
    _t_14 = -1
_console.log(f'{_t_16} {_t_15} {_t_13} {_t_14}')
_details: int
try:
    _details = _detailed()
except _Detailed as _e10:
    _console.log(f'{_e10.data} {_e10.source} {_e10.stack_trace} {_e10.help_link} {_e10.get_cause()}')
    _details = 0
try:
    _noted('z')
except _NotFound:
    pass
try:
    _noted('a')
except _NotFound as _e11:
    _console.log(f'missing {_e11.key}')
try:
    _noted('y')
except _NotFound as _e12:
    _console.log(f'missing {_e12.key}')
_ready: _TemperFuture[int] = _new_unbound_promise()
_later: _TemperFuture[int] = _new_unbound_promise()


@_adapt_generator_factory
def _fn4(do_await: _Callable[[_Future[_Any]], _Any], /) -> _Generator[_Any, _Any, None]:
    try:
        before = _lookup('x')
    except _NotFound:
        before = -2
    try:
        _noted('w')
    except _NotFound:
        pass
    try:
        r = yield do_await(_ready)
    except _BrokenPromise:
        r = -3
    try:
        m = _lookup('v')
    except _NotFound:
        m = -2
    try:
        c = _lookup('u')
    except _NotFound as e:
        _console.log(f'async missing {e.key}')
        c = -1
    try:
        _noted('t')
    except _NotFound:
        pass
    try:
        _noted('s')
    except _NotFound as e:
        _console.log(f'async missing {e.key}')
    _console.log(f'async {before} {r} {m} {c}')
    try:
        a = yield do_await(_ready)
        around = _lookup(f'r{a}')
    except (_CoreError, _DeclaredErrorsError) as e2:
        if isinstance(e2, _NotFound):
            _console.log(f'around missing {e2.key}')
        else:
            _console.log('around other')
        around = -1
    try:
        waited = _lookup('q')
    except _NotFound as e:
        _console.log(f'waiting, missing {e.key}')
        t_0: int
        try:
            t_0 = yield do_await(_later)
        except _BrokenPromise:
            t_0 = -9
        waited = t_0
    _console.log(f'async {around} {waited}')


_async_launch(_fn4)
_complete_promise(_ready, 5)
_complete_promise(_later, 7)
