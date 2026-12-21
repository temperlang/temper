from abc import ABCMeta as _ABCMeta, abstractmethod as _abstractmethod
from collections.abc import (
    Callable as _Callable,
    MutableSequence as _MutableSequence,
    Sequence as _Sequence,
)
from concurrent.futures import Future as _Future
from temper_core import (
    LoggingConsole as _LoggingConsole,
    Pair as _Pair,
    adapt_generator_factory as _adapt_generator_factory,
    arith_int_mod as _arith_int_mod,
    boolean_to_string as _boolean_to_string,
    float64_to_string as _float64_to_string,
    float_cmp as _float_cmp,
    int64_add as _int64_add,
    int64_mul as _int64_mul,
    int64_sub as _int64_sub,
    int_add as _int_add,
    int_div as _int_div,
    int_mul as _int_mul,
    int_negate as _int_negate,
    int_sub as _int_sub,
    list_filter as _list_filter,
    list_get as _list_get,
    list_join as _list_join,
    list_map as _list_map,
    listed_reduce as _listed_reduce,
    listed_reduce_from as _listed_reduce_from,
    listed_sorted as _listed_sorted,
    map_constructor as _map_constructor,
    mapped_for_each as _mapped_for_each,
    mapped_to_list_with as _mapped_to_list_with,
    string_get as _string_get,
    string_next as _string_next,
    string_prev as _string_prev,
)
from types import MappingProxyType as _MappingProxyType
from typing import (
    Any as _Any,
    Generator as _Generator,
    TypeAlias as _TypeAlias,
    TypeVar as _TypeVar,
)

__all__ = ('half_of',)

_T = _TypeVar('_T')
_O = _TypeVar('_O')
_A = _TypeVar('_A')
_B = _TypeVar('_B')
_T_2 = _TypeVar('_T_2', bound='_Named')
_Counter: _TypeAlias = _Callable[[], int]
_IntOp: _TypeAlias = _Callable[[int], int]
'Parameters: `x`.'


def _make_counter(start: int, /) -> _Counter:
    count = start
    def fn() -> int:
        nonlocal count
        count = _int_add(count, 1)
        return count
    return fn


def _twice(f: _IntOp, /) -> _IntOp:
    return lambda x: f(f(x))


def _apply_to(f: _IntOp, x: int, /) -> int:
    return f(x)


def _add_one(x: int, /) -> int:
    return _int_add(x, 1)


class _Scaler:
    __slots__ = ()

    @staticmethod
    def triple(x: int, /) -> int:
        return _int_mul(x, 3)


class _Button:
    __slots__ = ('_label', '_on_press')
    _label: str
    _on_press: _Counter

    def __init__(self, /, label: str, on_press: _Counter) -> None:
        self._label = label
        self._on_press = on_press

    @property
    def label(self, /) -> str:
        return self._label

    @property
    def on_press(self, /) -> _Counter:
        return self._on_press

    def press(self, /) -> str:
        return f'{self._label} {self._on_press()}'


def _drive(steps: int, body: _Callable[[], _Generator[_Any, _Any, None]], /) -> None:
    g = body()
    s = 0
    while s < steps:
        next(g, None)
        s = _int_add(s, 1)


def _sum_from(xs: _Sequence[int], least: int, /) -> int:
    sum = 0
    length = len(xs)
    i = 0
    while i < length:
        x = _list_get(xs, i)
        i = _int_add(i, 1)
        if x < least:
            continue
        sum = _int_add(sum, x)
    return sum


def _doubles(s: str, /) -> int:
    n = 0
    end = len(s)
    i = 0
    prev = i
    while i - end < 0:
        if prev - i < 0 and _string_get(s, prev) == _string_get(s, i):
            n = _int_add(n, 1)
        prev = i
        i = _string_next(s, i)
    return n


def _climb(x: int, /) -> int:
    d: int
    if x == 0:
        def down(n: int, /) -> int:
            if n <= x:
                return 0
            else:
                return _int_add(down(_int_sub(n, 1)), 1)
        d = down(3)
    else:
        return -1
    d = _int_add(d, 1)
    if d == 4:
        top = _int_add(d, 1)
        def up(n: int, /) -> int:
            if n >= top:
                return n
            else:
                return up(_int_add(n, 1))
        return up(d)
    else:
        return d


def _parity(limit: int, /) -> _IntOp:
    calls = 0
    def is_even(n: int, /) -> bool:
        nonlocal calls
        calls = _int_add(calls, 1)
        if n == 0:
            return True
        else:
            return is_odd(_int_sub(n, 1))
    def is_odd(n: int, /) -> bool:
        if n != 0:
            return is_even(_int_sub(n, 1))
        else:
            return False
    def fn3(n: int, /) -> int:
        if n <= limit and is_even(n):
            return calls
        else:
            return _int_negate(calls)
    return fn3


def _escaping(seed: int, /) -> _Counter:
    v = seed
    def ping(n: int, /) -> _Counter:
        if n <= 0:
            def fn2() -> int:
                nonlocal v
                v = _int_add(v, 1)
                return pong(v)
            return fn2
        else:
            return ping(_int_sub(n, 1))
    def pong(k: int, /) -> int:
        nonlocal v
        v = _int_add(v, 1)
        return _int_mul(k, 2)
    return ping(3)


class _Countdown:
    __slots__ = ('_left',)
    _left: int

    def __init__(self, /, left: int) -> None:
        self._left = left

    @property
    def left(self, /) -> int:
        return self._left

    @left.setter
    def left(self, value: int, /) -> None:
        self._left = value

    def stepper(self, /) -> _Counter:
        def down(n: int, /) -> int:
            if n <= 0:
                return self._left
            else:
                self._left = _int_sub(self._left, 1)
                return down(_int_sub(n, 1))
        return lambda: down(2)


class _Gate:
    __slots__ = ('_check',)
    _check: _IntOp | None

    def __init__(self, /) -> None:
        self._check = None

    @property
    def check(self, /) -> _IntOp | None:
        return self._check

    @check.setter
    def check(self, value: _IntOp | None, /) -> None:
        self._check = value

    def allows(self, n: int, /) -> bool:
        c: _IntOp | None = self._check
        if c is None:
            return True
        else:
            return c(n) > 0

    def passed(self, n: int, /) -> int:
        c: _IntOp | None = self._check
        if c is not None:
            return c(n)
        else:
            return n


def _string_is_palindrome(s: str, /) -> bool:
    i = 0
    j = len(s)
    while i - j < 0:
        j = _string_prev(s, j)
        if _string_get(s, i) != _string_get(s, j):
            return False
        i = _string_next(s, i)
    return True


def _int_or_zero(n: int | None, /) -> int:
    if n is None:
        return 0
    else:
        return n


def _list_first_or(ls: _Sequence[_T], d: _T, /) -> _T:
    if not ls:
        return d
    else:
        return _list_get(ls, 0)


def _string_padded(s: str, n: int, fill: str | None = None, /) -> str:
    if fill is None:
        fill = '.'
    out = s
    i = 0
    while i < n:
        out = out + fill
        i = _int_add(i, 1)
    return out


def _gate_passed(g: _Gate, s: str, /) -> str:
    return f'{s} {_boolean_to_string(g.allows(1))}'


def _list_first_through(ls: _Sequence[_T], f: _Callable[[_T], _O], /) -> _O:
    return f(_list_get(ls, 0))


_Step: _TypeAlias = _Callable[[int], int]
'Parameters: `n`.'
_Mapping: _TypeAlias = _Callable[[_A], _B]
'Parameters: `a`.'


def _kept(xs: _Sequence[int], keep: _Callable[[int], bool], /) -> _Sequence[int]:
    return _list_filter(xs, keep)


def _ordered(xs: _Sequence[int], order: _Callable[[int, int], int], /) -> _Sequence[int]:
    return _listed_sorted(xs, order)


def _summed(xs: _Sequence[int], add: _Callable[[int, int], int], /) -> int:
    return _listed_reduce_from(xs, 0, add)


def _shown(m: _MappingProxyType[str, int], show: _Callable[[str, int], str], /) -> _Sequence[str]:
    return _mapped_to_list_with(m, show)


def _visited(m: _MappingProxyType[str, int], see: _Callable[[str, int], None], /) -> None:
    _mapped_for_each(m, see)


_IntOrder: _TypeAlias = _Callable[[int, int], int]
'Parameters: `a`, `b`.'


def _backwards(a: int, b: int, /) -> int:
    return _int_sub(b, a)


_MaybeInt: _TypeAlias = _Callable[[int], int | None]
'Parameters: `n`.'


def _or_zero(n: int | None, /) -> int:
    if n is None:
        return 0
    else:
        return n


def _or_less(m: _MaybeInt, n: int, /) -> int:
    subject: int | None = m(n)
    if subject is None:
        return -1
    else:
        return subject


def _scale_all(xs: _Sequence[float], f: _Callable[[float], float], /) -> _Sequence[float]:
    return _list_map(xs, f)


def _size_all(xs: _Sequence[str], f: _Callable[[str], int], /) -> _Sequence[int]:
    return _list_map(xs, f)


def _name_all(xs: _Sequence[int], f: _Callable[[int], str], /) -> _Sequence[str]:
    return _list_map(xs, f)


def _halve_all(xs: _Sequence[int], f: _Callable[[int], float], /) -> _Sequence[float]:
    return _list_map(xs, f)


def _map_twice(f: _Callable[[_T], _T], x: _T, /) -> _T:
    return f(f(x))


def _scaler(k: float, /) -> _Callable[[float], float]:
    return lambda x: x * k


def _bump_with(n: int, f: _Callable[[int], int] | None = None, /) -> int:
    if f is None:
        f = _add_one
    return f(n)


def _or_never(maybe: _Callable[[float], bool] | None, /) -> _Callable[[float], bool]:
    if maybe is None:
        return lambda x: False
    else:
        return maybe


def _primitive_roles() -> None:
    incr = _add_one
    double_it = _scaler(2.0)
    def wide(n: int, /) -> int:
        return _int64_mul(n, 3)
    def tiny(x: float, /) -> bool:
        return _float_cmp(x, 1.0) < 0
    def three() -> int:
        return 3
    def half() -> float:
        return 0.5
    def yes() -> bool:
        return True
    tally = 0
    def count(n2: int, /) -> None:
        nonlocal tally
        tally = _int_add(tally, n2)
    def times(a: float, x: float, /) -> float:
        return a * x
    def keyed(k: str, v: int, /) -> int:
        return _int_mul(v, 10)
    notes = ''
    def note(k: str, v: int, /) -> None:
        nonlocal notes
        notes = notes + k + str(v)
    floats = (0.5, 1.5, 2.0)
    length = len(_ns)
    i = 0
    while i < length:
        item = _list_get(_ns, i)
        i = _int_add(i, 1)
        count(item)
    _mapped_for_each(_named, note)
    scaled = _scale_all(floats, double_it)
    t_0 = ('ab', 'c')
    def fn10(s: str, /) -> int:
        if s == 'c':
            return 1
        else:
            return 2
    sizes = _size_all(t_0, fn10)
    names = _name_all((1, 2), lambda n2: f'n{n2}')
    halves = _halve_all((1, 3), lambda n2: float(n2) * 0.5)
    _console.log(f'primitive {_float64_to_string(_list_get(scaled, 2))} {_list_get(sizes, 0)} {_list_get(names, 1)} {_float64_to_string(_list_get(halves, 1))} {_map_twice(incr, 3)} {_float64_to_string(_map_twice(double_it, 1.5))} {_apply_to(incr, 1)} {str(wide(2))}')
    _console.log(f'primitive {len(_list_filter(floats, tiny))} {three()} {_float64_to_string(half())} {_boolean_to_string(yes())} {tally} {_float64_to_string(_listed_reduce_from(floats, 1.0, times))} {_list_get(_mapped_to_list_with(_named, keyed), 1)} {notes}')
    scalers = (double_it, _scaler(3.0))
    maybe_tiny: _Callable[[float], bool] | None = tiny
    tiny_again = _or_never(maybe_tiny)
    kept = _list_filter(floats, (lambda x: True) if maybe_tiny is None else maybe_tiny)
    _console.log(f'held {_float64_to_string(_list_get(scalers, 1)(2.0))} {_float64_to_string(_list_get(_scale_all(floats, _list_get(scalers, 0)), 1))} {_bump_with(1)} {_bump_with(2, incr)} {_boolean_to_string(tiny_again(0.5))} {len(_list_filter(floats, tiny_again))} {_boolean_to_string(_or_never(None)(0.5))} {len(kept)}')
    checks = ((lambda x: True) if maybe_tiny is None else maybe_tiny, tiny)
    bumps: _Sequence[_Callable[[int], int]] = ((lambda x2: _int_add(x2, 1)),)
    _console.log(f'listed {_boolean_to_string(_list_get(checks, 0)(0.5))} {len(_list_filter(floats, _list_get(checks, 1)))} {_list_get(bumps, 0)(2)}')


_Pred: _TypeAlias = _Callable[[int], bool]
'Parameters: `x`.'


def _applied(f: _Callable[[_T], _T], x: _T, /) -> _T:
    return f(x)


def _tiny_or_not(p: _Callable[[float], bool] | None, /) -> bool:
    if p is not None:
        return p(0.5)
    else:
        return False


class _Tally:
    __slots__ = ('_n',)
    _n: int

    def __init__(self, /, n: int) -> None:
        self._n = n

    @property
    def n(self, /) -> int:
        return self._n

    def get(self, /) -> int:
        return self._n


def _retally() -> None:
    global _tally_now
    _tally_now = _Tally(2)


def _next_tally() -> _Tally:
    global _tallies
    _tallies = _int_add(_tallies, 1)
    return _Tally(_int_mul(_tallies, 10))


def _bound_local() -> str:
    t = _Tally(3)
    receiver = t
    g: _Counter = lambda: receiver.get()
    t = _Tally(4)
    return f'{g()} {t.get()}'


def _factorial_of(n: int, /) -> int:
    if n <= 1:
        return 1
    else:
        return _int_mul(n, _factorial_of(_int_sub(n, 1)))


def half_of(x: int, /) -> int:
    return _int_div(x, 2)


def _untyped_local() -> int:
    def thrice(x: int, /) -> int:
        return _int_mul(x, 3)
    def count_down(n: int, /) -> int:
        if n <= 0:
            return 0
        else:
            return _int_add(count_down(_int_sub(n, 1)), 2)
    return _int_add(_int_add(thrice(2), _apply_to(thrice, 3)), count_down(2))


def _solved_local() -> int:
    doubled = _list_map((1, 2, 3), lambda n: _int_mul(n, 2))
    return _list_get(doubled, 2)


def _self_referring() -> str:
    step = 2
    def evenly(n: int, /) -> bool:
        return n == 0 or n > 0 and evenly(_int_sub(n, step))
    def sizes(n: int, /) -> str:
        if n <= 0:
            return '.'
        else:
            return str(n) + sizes(_int_sub(n, 1))
    def passed(x: int, /) -> int:
        if x <= 1:
            return x
        else:
            return _apply_to(passed, _int_sub(x, 2))
    return f'{_boolean_to_string(evenly(6))} {_boolean_to_string(evenly(3))} {sizes(3)} {passed(7)}'


_IntCheck: _TypeAlias = _Callable[[int], bool]
'Parameters: `n`.'


def _check_of(maybe: _Callable[[int], bool] | None, /) -> _IntCheck:
    return (lambda n: n > 5) if maybe is None else maybe


def _same(x: _T, /) -> _T:
    return x


def _picked_here(c: bool, /) -> bool:
    held: _IntCheck = (lambda n: n < 0) if c else (lambda n: n > 0)
    return held(-1)


class _Climber:
    __slots__ = ('_limit',)
    _limit: int

    def __init__(self, /, limit: int) -> None:
        self._limit = limit

    @property
    def limit(self, /) -> int:
        return self._limit

    def scaled(self, x: int, /) -> int:
        return _int_mul(x, self._limit)

    def evens(self, /) -> str:
        def descend(n: int, /) -> int:
            if n <= self._limit:
                return 0
            else:
                return _int_add(descend(_int_sub(n, 2)), 1)
        return f"{descend(10)} {_list_join(_list_map((5, 7), descend), ',', lambda n: str(n))}"

    def odds(self, from_: int, /) -> int:
        def ascend(n: int, /) -> int:
            if n >= self._limit:
                return n
            else:
                return ascend(_int_add(n, 2))
        return ascend(from_)

    def ping(self, k: int, /) -> int:
        def pinged(j: int, /) -> int:
            if j <= 0:
                return self._limit
            else:
                return ponged(_int_sub(j, 1))
        def ponged(j: int, /) -> int:
            return _int_add(pinged(_int_sub(j, 1)), _list_get(_list_map((1,), lambda x: self.scaled(x)), 0))
        return pinged(k)


def _bumped_by(n: int, /) -> int:
    global _voided
    _voided = _int_add(_voided, n)
    return n


class _Named(metaclass=_ABCMeta):
    __slots__ = ()

    @property
    @_abstractmethod
    def name(self, /) -> str:
        ...


class _Dog(_Named):
    __slots__ = ('_name',)
    _name: str

    def __init__(self, /, name: str) -> None:
        self._name = name

    @property
    def name(self, /) -> str:
        return self._name


_Namer: _TypeAlias = _Callable[[_T_2], str]
'Parameters: `x`.'


def _flipped(f: _Callable[[str], int], /) -> int:
    return f('abc')


def _tagged(t: _Callable[[int], int], /) -> int:
    return t(1)


def _name_with(n: _Namer[_T_2], x: _T_2, /) -> str:
    return f'{n(x)}/{x.name}'


class _TagBox:
    __slots__ = ()

    def run(self, t: _Callable[[int], int], /) -> int:
        return t(2)


def _specialized() -> None:
    longs = (1, 2, 3)
    halves = (0.5, 1.5)
    counts = (3, 1, 2)
    by_float = _map_constructor((_Pair('a', 1.5), _Pair('b', 2.5)))
    by_long = _map_constructor((_Pair('a', 1),))
    by_int = _map_constructor((_Pair(1, 2),))
    def add_d(a: float, x: float, /) -> float:
        return a + x
    def add_i(a2: int, x2: int, /) -> int:
        return _int_add(a2, x2)
    def add_l(a3: int, x3: int, /) -> int:
        return _int64_add(a3, x3)
    def down_l(a3: int, b: int, /) -> int:
        if a3 < b:
            return 1
        elif a3 > b:
            return -1
        else:
            return 0
    _console.log(f'accumulated {_float64_to_string(_listed_reduce_from(halves, 1.0, add_d))} {_listed_reduce_from(counts, 0, add_i)} {str(_listed_reduce(longs, add_l))} {_float64_to_string(add_d(1.0, 2.0))} {add_i(1, 2)} {str(add_l(1, 2))} {str(_list_get(_listed_sorted(longs, down_l), 0))} {down_l(1, 2)}')
    sunk = ''
    def sink_d(x: float, /) -> None:
        nonlocal sunk
        sunk = f'{sunk} d{_float64_to_string(x)}'
    def sink_i(x2: int, /) -> None:
        nonlocal sunk
        sunk = f'{sunk} i{x2}'
    def sink_l(x3: int, /) -> None:
        nonlocal sunk
        sunk = f'{sunk} l{str(x3)}'
    def see_d(k: str, v: float, /) -> None:
        nonlocal sunk
        sunk = f'{sunk} {k}{_float64_to_string(v)}'
    def see_i(k2: int, v2: int, /) -> None:
        nonlocal sunk
        sunk = f'{sunk} {k2}:{v2}'
    def see_l(k: str, v3: int, /) -> None:
        nonlocal sunk
        sunk = f'{sunk} {k}{str(v3)}'
    length = len(halves)
    i = 0
    while i < length:
        item = _list_get(halves, i)
        i = _int_add(i, 1)
        sink_d(item)
    length = len(counts)
    i = 0
    while i < length:
        item2 = _list_get(counts, i)
        i = _int_add(i, 1)
        sink_i(item2)
    length = len(longs)
    i = 0
    while i < length:
        item3 = _list_get(longs, i)
        i = _int_add(i, 1)
        sink_l(item3)
    _mapped_for_each(by_float, see_d)
    _mapped_for_each(by_int, see_i)
    _mapped_for_each(by_long, see_l)
    sink_d(9.5)
    sink_i(9)
    sink_l(9)
    see_d('z', 0.5)
    see_i(7, 8)
    see_l('y', 4)
    _console.log(f'consumed{sunk}')
    def mix_d(k3: float, v: float, /) -> float:
        return k3 * v
    def mix_i(k2: int, v2: int, /) -> int:
        return _int_add(k2, v2)
    def mix_l(k4: int, v3: int, /) -> int:
        return _int64_sub(k4, v3)
    def to_d(k: str, v: float, /) -> float:
        return v * 2.0
    def to_i(k: str, v3: int, /) -> int:
        return 7
    def to_l(k: str, v3: int, /) -> int:
        return _int64_add(v3, 1)
    _console.log(f"entries {_float64_to_string(mix_d(2.0, 1.5))} {mix_i(1, 2)} {str(mix_l(5, 2))} {_list_get(_mapped_to_list_with(by_int, mix_i), 0)} {_float64_to_string(_list_get(_mapped_to_list_with(by_float, to_d), 1))} {_list_get(_mapped_to_list_with(by_long, to_i), 0)} {str(_list_get(_mapped_to_list_with(by_long, to_l), 0))} {_float64_to_string(to_d('k', 1.0))} {to_i('k', 1)} {str(to_l('k', 1))}")
    def m_dd(x: float, /) -> float:
        return x * 2.0
    def m_di(x: float, /) -> int:
        if _float_cmp(x, 1.0) > 0:
            return 1
        else:
            return 0
    def m_dl(x: float, /) -> int:
        return 2
    def m_id(x2: int, /) -> float:
        return float(x2) * 0.25
    def m_ii(x2: int, /) -> int:
        return _int_mul(x2, 10)
    def m_il(x2: int, /) -> int:
        return x2
    def m_ld(x3: int, /) -> float:
        return 0.25
    def m_li(x3: int, /) -> int:
        return 4
    def m_ll(x3: int, /) -> int:
        return _int64_mul(x3, 3)
    def m_do(x: float, /) -> str:
        return f'd{_float64_to_string(x)}'
    def m_io(x2: int, /) -> str:
        return f'i{x2}'
    def m_lo(x3: int, /) -> str:
        return f'l{str(x3)}'
    def m_od(s: str, /) -> float:
        return 1.0
    def m_oi(s: str, /) -> int:
        return 5
    def m_ol(s: str, /) -> int:
        return 9
    _console.log(f'mapped {_float64_to_string(_list_get(_list_map(halves, m_dd), 1))} {_list_get(_list_map(halves, m_di), 1)} {str(_list_get(_list_map(halves, m_dl), 0))} {_float64_to_string(_list_get(_list_map(counts, m_id), 0))} {_list_get(_list_map(counts, m_ii), 1)} {str(_list_get(_list_map(counts, m_il), 2))} {_float64_to_string(_list_get(_list_map(longs, m_ld), 0))} {_list_get(_list_map(longs, m_li), 0)} {str(_list_get(_list_map(longs, m_ll), 2))}')
    _console.log(f"mapped {_list_get(_list_map(halves, m_do), 0)} {_list_get(_list_map(counts, m_io), 0)} {_list_get(_list_map(longs, m_lo), 0)} {_float64_to_string(_list_get(_list_map(('s',), m_od), 0))} {_list_get(_list_map(('s',), m_oi), 0)} {str(_list_get(_list_map(('s',), m_ol), 0))}")
    _console.log(f"mapped {_float64_to_string(m_dd(1.0))} {m_di(0.5)} {str(m_dl(0.5))} {_float64_to_string(m_id(2))} {m_ii(2)} {str(m_il(2))} {_float64_to_string(m_ld(1))} {m_li(1)} {str(m_ll(2))} {m_do(1.5)} {m_io(2)} {m_lo(3)} {_float64_to_string(m_od('s'))} {m_oi('s')} {str(m_ol('s'))}")
    def p_d(x: float, /) -> bool:
        return _float_cmp(x, 1.0) < 0
    def p_i(x2: int, /) -> bool:
        return x2 > 1
    def p_l(n: int, /) -> bool:
        return n > 1
    def s_b() -> bool:
        return True
    def s_d() -> float:
        return 0.5
    def s_i() -> int:
        return 3
    def s_l() -> int:
        return 7
    maybe_l: _Callable[[int], bool] | None = p_l
    no_l: _Callable[[int], bool] | None = None
    _console.log(f'tested {len(_list_filter(halves, p_d))} {len(_list_filter(counts, p_i))} {len(_list_filter(longs, p_l))} {_boolean_to_string(p_d(0.5))} {_boolean_to_string(p_i(1))} {_boolean_to_string(p_l(2))} {_boolean_to_string(s_b())} {_float64_to_string(s_d())} {s_i()} {str(s_l())} {len(_list_filter(longs, (lambda n: True) if maybe_l is None else maybe_l))} {len(_list_filter(longs, (lambda n: True) if no_l is None else no_l))}')


_console: _LoggingConsole = _LoggingConsole(__name__)
_counter: _Counter = _make_counter(10)
_counter()
_console.log(f'count {_counter()}')
_other: _Counter = _make_counter(0)
_console.log(f'other {_other()} count {_counter()}')
_add_two: _IntOp = _twice(_add_one)
_console.log(f'twice {_add_two(5)} {_apply_to(_add_one, 1)}')
_console.log(f'triple {_apply_to(_Scaler.triple, 4)} {_twice(_Scaler.triple)(2)}')
_ns: _Sequence[int] = (5, 2, 8, 1, 4)
_doubled: _Sequence[int] = _list_map(_ns, lambda n: _int_mul(n, 2))
_big: _Sequence[int] = _list_filter(_doubled, lambda n: n > 4)
_console.log(_list_join(_big, ', ', lambda n: str(n)))
_order: _Sequence[int] = _listed_sorted(_ns, lambda a, b: _int_sub(a, b))
_console.log(_list_join(_order, ' ', lambda n: str(n)))
_total: int = 0
_length = len(_ns)
_i2 = 0
while _i2 < _length:
    _n = _list_get(_ns, _i2)
    _i2 = _int_add(_i2, 1)
    _total = _int_add(_total, _n)
_console.log(f'total {_total}')
_button: _Button = _Button('hits', _make_counter(0))
_button.press()
_console.log(_button.press())
_makers: _MutableSequence[_Counter] = []
_i = 0
while _i < 3:
    _k = _int_mul(_i, 10)
    def _make_fn6(_k: int, /) -> _Counter:
        return lambda: _k
    _makers.append(_make_fn6(_k))
    _i = _int_add(_i, 1)
_console.log(_list_join(_makers, ' ', lambda c: str(c())))


@_adapt_generator_factory
def _fn8(do_await: _Callable[[_Future[_Any]], _Any], /) -> _Generator[_Any, _Any, None]:
    fs: _MutableSequence[_Counter] = []
    i = 0
    while i < 3:
        j = _int_mul(i, 10)
        def make_fn9(j: int, /) -> _Counter:
            return lambda: j
        fs.append(make_fn9(j))
        yield
        def make_fn10(j: int, /) -> _Counter:
            return lambda: _int_add(j, 1)
        fs.append(make_fn10(j))
        i = _int_add(i, 1)
    _console.log(_list_join(fs, ' ', lambda c: str(c())))
    yield


_drive(5, _fn8)
_console.log(f"sum {_sum_from(_ns, 4)} doubles {_doubles('bookkeeper')}")
_console.log(f'climb {_climb(0)} {_climb(1)}')
_even: _IntOp = _parity(10)
_esc: _Counter = _escaping(4)
_esc()
_step: _Counter = _Countdown(9).stepper()
_step()
_console.log(f'escaped {_even(4)} {_even(3)} {_esc()} {_step()}')
_gate: _Gate = _Gate()
_console.log(f'gate {_boolean_to_string(_gate.allows(0))} {_gate.passed(4)}')
_gate.check = lambda x: _int_sub(x, 1)
_console.log(f'gate {_boolean_to_string(_gate.allows(1))} {_boolean_to_string(_gate.allows(2))} {_gate.passed(4)}')
_none: int | None = 3 if _gate.allows(0) else None
_console.log(f"{_boolean_to_string(_string_is_palindrome('step on no pets'))} {_boolean_to_string(_string_is_palindrome('steps'))}")
_console.log(f"{_int_or_zero(_none)} {_list_first_or((4, 5), 0)} {_list_first_or(('x',), '-')}")
_console.log(f"{_string_padded('ab', 2)} {_string_padded('ab', 1, '*')}")
_console.log(f"{_gate.passed(4)} {_gate_passed(_gate, 'gate')}")
_tags: _Sequence[str] = _list_map(_ns, lambda n: f'<{n}>')
_digits: str = _listed_reduce_from(_ns, '', lambda s, n: s + str(n))
_named: _MappingProxyType[str, int] = _map_constructor((_Pair('a', 1), _Pair('b', 2)))
_entries: _Sequence[str] = _mapped_to_list_with(_named, lambda k, v: f'{k}={v}')
_console.log(f"{_list_get(_tags, 0)}{_list_get(_tags, 4)} {_digits} {_list_join(_entries, ',', lambda e: e)}")
_hashed: str = _list_first_through((3,), lambda n: f'#{n}')
_bumped: int = _list_first_through((3,), lambda n: _int_add(n, 1))
_console.log(f'{_hashed} {_bumped} {_list_first_or((4, 5), 0)}')
_via_step: _Step = _add_two
_back_to_op: _IntOp = _via_step
_step_ref: _Step = _add_one
_mapping: _Mapping[int, int] = _step_ref
_explicit: _Mapping[int, int] = _via_step
_console.log(f'converted {_via_step(1)} {_back_to_op(2)} {_apply_to(_step_ref, 4)} {_mapping(5)} {_explicit(6)}')
_odd: _Sequence[int] = _kept(_ns, lambda n: _arith_int_mod(n, 2) == 1)
_down: _Sequence[int] = _ordered(_ns, lambda a, b: _int_sub(b, a))
_sum: int = _summed(_ns, lambda a, n: _int_add(a, n))
_pairs: _Sequence[str] = _shown(_named, lambda k, v: k + str(v))
_reversed: _Callable[[int, int], int] = _backwards
_via_order: _IntOrder = _reversed
_back: _Sequence[int] = _ordered(_ns, _via_order)
_widened: _IntOp = lambda x: _or_zero(x)
_maybe_ref: _MaybeInt = lambda n: _add_one(n)
_f = _widened
_maybe_val: _MaybeInt = lambda n: _f(n)
_seen: str = ''


def _fn23(k: str, v: int, /) -> None:
    global _seen
    _seen = _seen + k


_visited(_named, _fn23)
_console.log(f"roles {_list_join(_odd, ',', lambda n: str(n))} {_list_get(_down, 0)} {_sum} {_list_join(_pairs, ',', lambda e: e)} {_seen} {_via_order(1, 2)} {_list_get(_back, 0)}")
_console.log(f'adapted {_or_zero(4)} {_or_less(_maybe_ref, 1)} {_or_less(_maybe_val, 2)}')
_primitive_roles()
_positive: _Pred = lambda x: x > 0
_doubler: _IntOp = lambda x: _int_mul(x, 2)
_consumed: int = 0


def _fn28(n: int, /) -> None:
    global _consumed
    _consumed = _int_add(_consumed, n)


_consume: _Callable[[int], None] = _fn28
_maybe_double: _IntOp | None = _doubler if _positive(1) else None
if _maybe_double is not None:
    _console.log(f'module {_boolean_to_string(_positive(2))} {_doubler(3)} {_maybe_double(4)} {_maybe_double(5)}')
_consume(1)
_consume(2)
_shown_as: _Callable[[int], str] = lambda n: f'n{n}'
_plus_one: _Callable[[int], int] = _add_one
_cmp: _Callable[[int, int], int] = lambda a, b: _int_sub(a, b)
_console.log(f'applied {_boolean_to_string(_positive(-1))} {_doubler(6)} {_consumed} {_shown_as(7)} {_applied(_plus_one, 8)} {_plus_one(9)} {_cmp(1, 2)} {_boolean_to_string(_tiny_or_not(lambda x: _float_cmp(x, 1.0) < 0))}')
_tally_now: _Tally = _Tally(1)
_receiver = _tally_now
_bound_early: _Counter = lambda: _receiver.get()
_tallies: int = 0
_receiver2 = _next_tally()
_from_next: _Counter = lambda: _receiver2.get()
_retally()
_console.log(f'bound {_bound_early()} {_tally_now.get()} {_bound_local()} {_tallies} {_from_next()} {_from_next()} {_tallies}')
_early_factorial: int = _factorial_of(5)
_console.log(f'declared {_early_factorial} {half_of(9)} {_apply_to(half_of, 7)} {_twice(_factorial_of)(3)} {_untyped_local()}')
_solved_shown: _Sequence[str] = _list_map((1, 22), lambda n: str(n))
_marked: _Sequence[str] = _list_map((3, 4), lambda x: f'{x}!')
_console.log(f'solved {_list_get(_solved_shown, 1)} {_solved_local()} {_list_get(_marked, 0)}')
_self_called: _Callable[[int], bool] = lambda n: n <= 0 or not _self_called(_int_sub(n, 1))
_odd_at_top: _Callable[[int], bool] = lambda n: n != 0 and _even_at_top(_int_sub(n, 1))
_even_at_top: _Callable[[int], bool] = lambda n: n == 0 or _odd_at_top(_int_sub(n, 1))
_console.log(f'itself {_boolean_to_string(_self_called(4))} {_boolean_to_string(_self_called(3))} {_boolean_to_string(_even_at_top(4))} {_boolean_to_string(_odd_at_top(3))} {_self_referring()}')
_picked: _IntCheck = (lambda n: n < 0) if _check_of(None)(6) else (lambda n: n > 0)
_same_literal: _IntOp = _same(lambda x: _int_add(x, 2))
_same_ref: _IntOp = _same(_add_one)
_console.log(f'branches {_boolean_to_string(_check_of(None)(6))} {_boolean_to_string(_check_of(_self_called)(3))} {_boolean_to_string(_picked(-1))} {_same_literal(1)} {_same_ref(1)} {_boolean_to_string(_picked_here(False))}')
_climber: _Climber = _Climber(3)
_console.log(f'this {_climber.evens()} {_climber.odds(1)} {_climber.ping(3)}')
_voided: int = 0


def _fn42(n: int, /) -> None:
    global _voided
    _voided = _int_add(_voided, n)


_pure_last: _Callable[[int], None] = _fn42


def _fn43(s: str, /) -> None:
    pass


_compared: _Callable[[str], None] = _fn43


def _fn44(k: str, v: int, /) -> None:
    pass


_empty_key: _Callable[[str, int], None] = _fn44


def _fn45(n: int, /) -> None:
    _bumped_by(n)


_called_last: _Callable[[int], None] = _fn45


def _fn46(n: int, /) -> None:
    if n > 0:
        _bumped_by(n)


_short_cut: _Callable[[int], None] = _fn46


def _fn47(n: int, /) -> None:
    if n > 0:
        _bumped_by(n)


_branched_last: _Callable[[int], None] = _fn47
_pure_last(1)
_compared('x')
_empty_key('', 1)
_called_last(10)
_short_cut(-1)
_short_cut(100)
_branched_last(1000)
_list = (1, 2)
_length2 = len(_list)
_i3 = 0
while _i3 < _length2:
    _n2 = _list_get(_list, _i3)  # pyright: ignore[reportUnusedVariable]
    _i3 = _int_add(_i3, 1)
_list2 = (20000, 0)
_length3 = len(_list2)
_i4 = 0
while _i4 < _length3:
    _n3 = _list_get(_list2, _i4)
    _i4 = _int_add(_i4, 1)
    _bumped_by(_n3)
_console.log(f'voided {_voided}')
_any_positive: object = _positive
_mixed: _Sequence[object] = (_positive, 1, 'two', _doubler)
_any_map: _MappingProxyType[str, object] = _map_constructor((_Pair('p', _any_positive),))
_maybe_any: object | None = _maybe_double
_maybe_int: int | None = 3 if _positive(2) else None
_maybe_any_int: object | None = _maybe_int
_console.log(f'any {len(_mixed)} {len(_any_map)} {_boolean_to_string(_maybe_any is not None)} {_boolean_to_string(_maybe_any_int is not None)}')


def _fn48(s: str, /) -> int:
    if s == 'abc':
        return 3
    else:
        return 0


_flip: _Callable[[str], int] = _fn48
_tag: _Callable[[int], int] = lambda x: _int_add(x, 1)
_namer: _Namer[_Dog] = lambda d: f'<{d.name}>'
_shown_int: _Callable[[int], str] = lambda i: str(i)
_console.log(f"shapes {_flipped(_flip)} {_tagged(_tag)} {_tagged(lambda x: _int_mul(x, 5))} {_TagBox().run(_tag)} {_name_with(_namer, _Dog('rex'))} {_shown_int(5)}")
_specialized()
