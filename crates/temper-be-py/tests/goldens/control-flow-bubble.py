from temper_core import (
    LoggingConsole as _LoggingConsole,
    Pair as _Pair,
    arith_int_mod as _arith_int_mod,
    boolean_to_string as _boolean_to_string,
    cast_none as _cast_none,
    int_add as _int_add,
    int_div as _int_div,
    int_mul as _int_mul,
    map_constructor as _map_constructor,
    string_to_int32 as _string_to_int32,
)
from types import MappingProxyType as _MappingProxyType
from typing import NoReturn as _NoReturn

__all__ = ()


def _more(x: int | None, /) -> int:
    raise RuntimeError()


def _something(x: str | None, /) -> str:
    if x is not None:
        return x
    else:
        raise RuntimeError()


def _report(x: str | None, /) -> None:
    try:
        message = _something(x)
    except Exception:
        message = 'null'
    try:
        t_0: int
        try:
            _cast_none(x)
            t_0 = 1
        except Exception:
            t_0 = 0
        suffix = str(_more(t_0))
    except Exception:
        suffix = ''
    _console.log(message + suffix)


def _calc_rows(cols: int, total: int, /) -> int:
    _console.log(f'calcRows({cols}, {total})')
    if _arith_int_mod(total, cols) != 0:
        raise RuntimeError()
    return _int_div(total, cols)


def _count_below(s: str, /) -> int:
    i = 0
    while i < _string_to_int32(s):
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
    raise RuntimeError()


def _is_none(r: int | None, /) -> bool:
    return r is None


def _via_or_else(n: int, /) -> str:
    t_0: int
    try:
        t_0 = _first_over(n)
    except Exception:
        t_0 = -1
    t_1: int
    try:
        t_1 = _sum_skipping(n)
    except Exception:
        t_1 = -1
    t_2: int
    try:
        t_2 = _ten_times(n)
    except Exception:
        t_2 = -1
    return f'{t_0} {t_1} {t_2}'


def _unreachable_int() -> _NoReturn:
    raise BaseException('panic')


def _fail_as(fallback: object, /) -> _NoReturn:
    raise RuntimeError()


def _bail() -> _NoReturn:
    raise RuntimeError()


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


def _noisy(n: int, /) -> int:
    _console.log(f'noisy {n}')
    if n < 0:
        raise RuntimeError()
    return n


def _drop_all() -> None:
    try:
        _noisy(1)
    except Exception:
        pass
    try:
        _noisy(-1)
    except Exception:
        pass
    _noisy(2)
    _noisy(3)
    try:
        _noisy(-4)
    except Exception:
        _noisy(5)
    _noisy(-2)
    _console.log('not reached')


def _drop_get(m: _MappingProxyType[str, int], k: str, /) -> None:
    _ = m[k]
    _console.log(f'got {k}')


def _drop_div(x: int, y: int, /) -> None:
    _int_div(x, y)
    _arith_int_mod(x, y)
    _console.log(f'divided by {y}')


def _drop_in_blocks() -> None:
    try:
        _noisy(6)
        _console.log('a')
        _noisy(-6)
        _console.log('b')
    except Exception:
        _console.log('block bubbled')
    try:
        _noisy(7)
        _console.log('doubled')
    except Exception:
        _console.log('not doubled')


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
except Exception:
    _t_0 = -1
_console.log(str(_t_0))
_t_1: int
try:
    _t_1 = _first_over(1)
except Exception:
    _t_1 = -1
_t_2: int | None
try:
    _t_2 = _first_over(1)
except Exception:
    _t_2 = None
_console.log(f'{_t_1} {_boolean_to_string(_is_none(_t_2))}')
_console.log(_via_or_else(2))
_console.log(_via_or_else(12))
_console.log(f"{_pick(True)} {'-' if (_subject := _named(True)) is None else _subject} {'null' if (_subject2 := _named(False)) is None else _subject2}")
_t_3: int
try:
    _t_3 = _half(4)
except Exception:
    _t_3 = -1
_t_4: int
try:
    _t_4 = _half(3)
except Exception:
    _t_4 = -1
_t_5: int
try:
    _t_5 = _half(-2)
except Exception:
    _t_5 = -1
_console.log(f'{_t_3} {_t_4} {_t_5}')
_console.log(f"{_chosen(True)} {_shout('hey')}")
_m: _MappingProxyType[str, int] = _map_constructor((_Pair('a', 1),))
try:
    _drop_all()
except Exception:
    _console.log('dropAll bubbled')
try:
    _drop_get(_m, 'a')
except Exception:
    _console.log('get a bubbled')
try:
    _drop_get(_m, 'b')
except Exception:
    _console.log('get b bubbled')
try:
    _drop_div(6, 3)
except Exception:
    _console.log('divide by 3 bubbled')
try:
    _drop_div(6, 0)
except Exception:
    _console.log('divide by 0 bubbled')
_drop_in_blocks()
_branch(0, 2)
_branch(2, 0)
