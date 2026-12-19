from abc import ABCMeta as _ABCMeta, abstractmethod as _abstractmethod
from temper_core import (
    LoggingConsole as _LoggingConsole,
    ParseError as _ParseError,
    arith_int_mod as _arith_int_mod,
    boolean_to_string as _boolean_to_string,
    int_add as _int_add,
    int_div as _int_div,
    int_mul as _int_mul,
    string_to_int32 as _string_to_int32,
)
from typing import NoReturn as _NoReturn

__all__ = ()


class _Problem(Exception, metaclass=_ABCMeta):
    __slots__ = ()

    @property
    @_abstractmethod
    def message(self, /) -> str:
        ...

    def __str__(self, /) -> str:
        return self.message


class _Missing(_Problem):
    __slots__ = ()

    @property
    def message(self, /) -> str:
        return 'missing'


def _more(x: int | None, /) -> int:
    raise _Missing()


def _something(x: str | None, /) -> str:
    if x is not None:
        return x
    else:
        raise _Missing()


def _report(x: str | None, /) -> None:
    try:
        message = _something(x)
    except _Missing:
        message = 'null'
    try:
        suffix = str(_more(1 if x is not None else 0))
    except _Missing:
        suffix = ''
    _console.log(message + suffix)


def _calc_rows(cols: int, total: int, /) -> int:
    _console.log(f'calcRows({cols}, {total})')
    if _arith_int_mod(total, cols) != 0:
        raise _Missing()
    return _int_div(total, cols)


def _parsed(s: str, /) -> int:
    return _string_to_int32(s)


def _count_below(s: str, /) -> int:
    i = 0
    while i < _parsed(s):
        i = _int_add(i, 1)
    return i


def _first_over(n: int, /) -> int:
    i = 0
    while i < 9:
        i = _int_add(i, 1)
        if i > n:
            break
    return i


def _sum_skipping(n: int, /) -> int:
    sum = 0
    i = 0
    while i < 5:
        if i == n:
            i = _int_add(i, 1)
            continue
        sum = _int_add(sum, i)
        i = _int_add(i, 1)
    return sum


def _ten_times(n: int, /) -> int:
    i = 0
    while i < 9:
        if i == n:
            return _int_mul(i, 10)
        i = _int_add(i, 1)
    raise _Missing()


def _is_none(r: int | None, /) -> bool:
    return r is None


def _via_or_else(n: int, /) -> str:
    t_0: int
    try:
        t_0 = _first_over(n)
    except _Missing:
        t_0 = -1
    t_1: int
    try:
        t_1 = _sum_skipping(n)
    except _Missing:
        t_1 = -1
    t_2: int
    try:
        t_2 = _ten_times(n)
    except _Missing:
        t_2 = -1
    return f'{t_0} {t_1} {t_2}'


def _logged(s: str, /) -> int:
    _console.log(f'parse {s}')
    return _string_to_int32(s)


def _noted(n: int, /) -> int:
    _console.log(f'note {n}')
    return n


def _unreachable_int() -> _NoReturn:
    raise BaseException('panic')


def _fail_as(fallback: object, /) -> _NoReturn:
    raise _Missing()


def _bail() -> _NoReturn:
    raise _Missing()


def _no_name() -> str | None:
    return None


def _stop() -> _NoReturn:
    raise BaseException('panic')


def _half(n: int, /) -> int:
    if _arith_int_mod(n, 2) != 0:
        _bail()
    if n < 0:
        return _fail_as(n)
    else:
        return _int_div(n, 2)


def _pick(b: bool, /) -> int:
    if b:
        return 1
    else:
        return _unreachable_int()


def _named(b: bool, /) -> str | None:
    if b:
        return 'named'
    else:
        return _no_name()


def _chosen(b: bool, /) -> int:
    x: int
    if b:
        x = 3
        _console.log('chosen')
    else:
        _unreachable_int()
    return x


def _shout(s: str | None, /) -> str:
    if s is None:
        _stop()
    t = s
    return f'{t}!'


def _branch(a: int, b: int, /) -> None:
    c = ('00' if b == 0 else '01' if b == 1 else '02' if b == 2 else '0x') if a == 0 else '1x' if a == 1 else '2x' if a == 2 else '3x' if a == 3 else 'xx'
    _console.log(f'branch({a}, {b}) -> {c}')


_console: _LoggingConsole = _LoggingConsole(__name__)
_report('hi')
_report(None)
_console.log(str(_calc_rows(3, 6)))
_t_0: int
try:
    _t_0 = _count_below('abc')
except _ParseError:
    _t_0 = -1
_console.log(str(_t_0))
_t_1: int
try:
    _t_1 = _first_over(1)
except _Missing:
    _t_1 = -1
_t_2: int | None
try:
    _t_2 = _first_over(1)
except _Missing:
    _t_2 = None
_console.log(f'{_t_1} {_boolean_to_string(_is_none(_t_2))}')
_console.log(_via_or_else(2))
_console.log(_via_or_else(12))
_t_3: int
try:
    _t_3 = _logged('1')
except _ParseError:
    _t_3 = 0
_t_5 = _noted(_t_3)
_t_4: int
try:
    _t_4 = _logged('x')
except _ParseError:
    _t_4 = 2
_console.log(f'{_t_5} {_t_4}')
_console.log(f"{_pick(True)} {'-' if (_subject := _named(True)) is None else _subject} {'null' if (_subject2 := _named(False)) is None else _subject2}")
_t_6: int
try:
    _t_6 = _half(4)
except _Missing:
    _t_6 = -1
_t_7: int
try:
    _t_7 = _half(3)
except _Missing:
    _t_7 = -1
_t_8: int
try:
    _t_8 = _half(-2)
except _Missing:
    _t_8 = -1
_console.log(f'{_t_6} {_t_7} {_t_8}')
_console.log(f"{_chosen(True)} {_shout('hey')}")
_branch(0, 2)
_branch(2, 0)
