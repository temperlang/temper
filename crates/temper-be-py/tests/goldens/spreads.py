from abc import ABCMeta as _ABCMeta, abstractmethod as _abstractmethod
from collections.abc import Callable as _Callable
from concurrent.futures import Future as _Future
from temper_core import (
    LoggingConsole as _LoggingConsole,
    TemperFuture as _TemperFuture,
    adapt_generator_factory as _adapt_generator_factory,
    async_launch as _async_launch,
    boolean_to_string as _boolean_to_string,
    complete_promise as _complete_promise,
    int_add as _int_add,
    int_mul as _int_mul,
    new_unbound_promise as _new_unbound_promise,
)
from typing import (
    Any as _Any,
    ClassVar as _ClassVar,
    Generator as _Generator,
    Generic as _Generic,
    TypeVar as _TypeVar,
)

__all__ = ()

_T = _TypeVar('_T')


class _Sized(metaclass=_ABCMeta):
    __slots__ = ()

    @_abstractmethod
    def area(self, /) -> int:
        ...


class _Box(_Sized):
    __slots__ = ('_w', '_h', '_label')
    _w: int
    _h: int
    _label: str | None

    def __init__(self, /, w: int, h: int, label: str | None = None) -> None:
        self._w = w
        self._h = h
        self._label = label

    @property
    def w(self, /) -> int:
        return self._w

    @property
    def h(self, /) -> int:
        return self._h

    @property
    def label(self, /) -> str | None:
        return self._label

    def area(self, /) -> int:
        return _int_mul(self._w, self._h)

    def to_string(self, /) -> str:
        return f"{'box' if (subject := self._label) is None else subject} {self._w}x{self._h}"

    def __str__(self, /) -> str:
        return self.to_string()


class _Two(_Generic[_T]):
    __slots__ = ('_first', '_second')
    _first: _T
    _second: _T

    def __init__(self, /, first: _T, second: _T) -> None:
        self._first = first
        self._second = second

    @property
    def first(self, /) -> _T:
        return self._first

    @property
    def second(self, /) -> _T:
        return self._second


def _grown(b: _Box, /) -> _Box:
    return _Box(_int_add(b.w, 1), b.h, b.label)


def _area_of(s: _Sized, /) -> int:
    return s.area()


def _said(s: str, n: int, /) -> int:
    _console.log(s)
    return n


def _both(x: int, b: _Box, /) -> str:
    return f'{x} {b.to_string()}'


def _widths(b: _Box, n: int, /) -> int:
    t = b
    i = 0
    while i < n:
        spread = t
        t = _Box(t.h, _int_add(t.w, 1), spread.label)
        i = _int_add(i, 1)
    while True:
        spread = t
        if not _Box(spread.w, 1, spread.label).area() < 9:
            break
        spread = t
        t = _Box(_int_add(t.w, 1), spread.h, spread.label)
    i = 0
    while i < 2:
        spread = t
        arg = _said('h', t.w)
        arg2 = _said('w', t.h)
        arg3: str | None = spread.label
        t = _Box(arg2, arg, arg3)
        i = _int_add(i, 1)
    if t.w > 0:
        b = _Box(b.w, b.h, 'inner')
        _console.log(b.to_string())
    return t.w


class _Step:
    __slots__ = ('_n', '_tag')
    _n: int
    _tag: str

    def __init__(self, /, n: int, tag: str) -> None:
        self._n = n
        self._tag = tag

    @property
    def n(self, /) -> int:
        return self._n

    @property
    def tag(self, /) -> str:
        return self._tag

    def next(self, /) -> '_Step':
        return _Step(_int_add(self._n, 1), self._tag)


def _swapped(t: _Two[_T], /) -> _Two[_T]:
    spread = t  # pyright: ignore[reportUnusedVariable]
    return _Two(t.second, t.first)


class _Shape(metaclass=_ABCMeta):
    __slots__ = ()


class _Circle(_Shape):
    __slots__ = ('_r',)
    _r: int

    def __init__(self, /, r: int) -> None:
        self._r = r

    @property
    def r(self, /) -> int:
        return self._r


class _Square(_Shape):
    __slots__ = ('_side',)
    _side: int

    def __init__(self, /, side: int) -> None:
        self._side = side

    @property
    def side(self, /) -> int:
        return self._side


def _doubled(x: _Shape, /) -> _Shape:
    t_1: _Shape
    if isinstance(x, _Circle):
        spread = x  # pyright: ignore[reportUnusedVariable]
        t_1 = _Circle(_int_mul(x.r, 2))
    else:
        t_0: _Square
        if isinstance(x, _Square):
            spread2 = x  # pyright: ignore[reportUnusedVariable]
            t_0 = _Square(_int_mul(x.side, 2))
        else:
            raise BaseException('panic')
        t_1 = t_0
    made = t_1
    return made


def _size(x: _Shape, /) -> int:
    t_1: int
    if isinstance(x, _Circle):
        t_1 = x.r
    else:
        t_0: int
        if isinstance(x, _Square):
            t_0 = x.side
        else:
            raise BaseException('panic')
        t_1 = t_0
    n = t_1
    return n


def _picked(c: bool, /) -> _Box:
    if c:
        return _Box(9, _a.h, _a.label)
    else:
        return _a


def _applied(f: _Callable[[int], _Box], /) -> _Box:
    return f(4)


class _Dial:
    __slots__ = ('_level', '_note', '_twice')
    _level: int
    _note: str | None
    _twice: int

    def __init__(self, /, level: int | None = None, note: str | None = None, twice: int | None = None) -> None:
        if level is None:
            level = 5
        if note is None:
            note = 'n'
        if twice is None:
            twice = _int_mul(level, 2)
        self._level = level
        self._note = note
        self._twice = twice

    @property
    def level(self, /) -> int:
        return self._level

    @level.setter
    def level(self, value: int, /) -> None:
        self._level = value

    @property
    def note(self, /) -> str | None:
        return self._note

    @property
    def twice(self, /) -> int:
        return self._twice


class _Mark:
    __slots__ = ('_note', '_size')
    _note: str | None
    _size: int

    def __init__(self, /, note: str | None = None, size: int | None = None) -> None:
        if note is None:
            note = 'n'
        if size is None:
            size = 2
        self._note = note
        self._size = size

    @property
    def note(self, /) -> str | None:
        return self._note

    @property
    def size(self, /) -> int:
        return self._size


class _Counted:
    __slots__ = ('_n', '_tag')
    _n: int
    _tag: str
    zero: _ClassVar[int]
    label: _ClassVar[str]

    def __init__(self, /, n: int, tag: str) -> None:
        self._n = n
        self._tag = tag

    @property
    def n(self, /) -> int:
        return self._n

    @property
    def tag(self, /) -> str:
        return self._tag

    @staticmethod
    def one() -> '_Counted':
        return _Counted(1, _Counted.label)


def _moved() -> int:
    global _u
    _u = _Box(7, 7)
    return 0


def _checked(maybe: _Box | None, any: object, /) -> int:
    n = 0
    if maybe is not None:
        spread = maybe
        n = _int_add(n, _Box(1, spread.h, spread.label).h)
    if isinstance(any, _Box):
        spread = any
        n = _int_add(n, _Box(spread.w, 2, spread.label).w)
    return n


def _positive(n: int, /) -> int:
    if n < 0:
        raise RuntimeError()
    return n


def _sized(b: _Box, n: int, /) -> _Box:
    return _Box(_positive(n), b.h, b.label)


def _jumped(c: bool, b: _Box, /) -> int:
    x: _Box
    if c:
        x = b
    else:
        return 0
    y = _Box(5, x.h, x.label)
    spread: _Box
    if c:
        spread = b
    else:
        return 1
    z = _Box(spread.w, 6, spread.label)
    return _int_add(y.area(), z.area())


def _looped(n: int, /) -> int:
    sum = 0
    i = 0
    while i < n:
        x: _Box
        if i < 2:
            x = _a
        else:
            break
        spread: _Box
        if i < 2:
            spread = _a
        else:
            break
        y = _Box(spread.w, i, spread.label)
        sum = _int_add(sum, _int_add(_Box(i, x.h, x.label).area(), y.area()))
        i = _int_add(i, 1)
    return sum


def _rescued(b: _Box, n: int, /) -> int:
    x: _Box
    held: _Box | None = None
    try:
        held = _sized(b, n)
    except Exception:
        pass
    if held is None:  # pyright: ignore[reportUnnecessaryComparison]
        return 0
    else:
        x = held
    return _Box(x.w, 2, x.label).area()


_console: _LoggingConsole = _LoggingConsole(__name__)
_a: _Box = _Box(2, 3)
_b: _Box = _grown(_a)
_console.log(f'{_a.to_string()} {_b.to_string()} {_area_of(_b)}')
_console.log(_Box(_b.w, _b.h, 'named').to_string())
_wide: bool = _a.w > 1 and _Box(10, _a.h, _a.label).area() > 20
_p: _Two[int] = _Two(1, 2)
_q: _Two[int] = _Two(_p.first, 5)
_console.log(f'{_boolean_to_string(_wide)} {_q.first} {_q.second}')
_spread = _Box(7, _a.h, _a.label)
_nested: _Box = _Box(_spread.w, 8, _spread.label)
_console.log(_both(_said('one', 1), _Box(_a.w, _said('two', 2), _a.label)))
_console.log(f"{_nested.to_string()} {_boolean_to_string(_a.w > 5 or _Box(_said('three', 3), _a.h, _a.label).w == 3)}")
_console.log(str(_widths(_a, 3)))
_s: _Step = _Step(1, 's').next().next()
_same: _Two[int] = _Two(_q.first, _q.second)
_words: _Two[str] = _Two('a', 'b')
_flipped: _Two[str] = _swapped(_words)
_console.log(f'{_s.n} {_s.tag} {_same.first}{_same.second} {_flipped.first}{_flipped.second}')
_console.log(f'{_size(_doubled(_Circle(3)))} {_size(_doubled(_Square(5)))}')
_made: _Box = _applied(lambda n: _Box(_a.w, n, _a.label))
_console.log(f'{_picked(True).to_string()} {_picked(False).to_string()} {_made.to_string()}')
_dial: _Dial = _Dial(1, None)
_dial.level = 4
_turned: _Dial = _Dial(_dial.level, 'm', _dial.twice)
_mark: _Mark = _Mark(None)
_bigger: _Mark = _Mark(_mark.note, 3)
_console.log(f"{_turned.level} {'-' if (_subject := _turned.note) is None else _subject} {_turned.twice} {'-' if (_subject2 := _bigger.note) is None else _subject2} {_bigger.size}")
_Counted.zero = 0
_Counted.label = 'c'
_spread2 = _Counted.one()
_counted: _Counted = _Counted(_Counted.zero, _spread2.tag)
_console.log(f'{_counted.n} {_counted.tag} {_Counted.label} {_Counted.one().n}')
_u: _Box = _Box(1, 1)
_spread3 = _u
_kept: _Box = _Box(_moved(), _spread3.h, _spread3.label)
_console.log(f'{_kept.to_string()} {_u.to_string()} {_checked(_a, _b)}')
_t_0: int
try:
    _t_0 = _positive(-1)
except Exception:
    _t_0 = 0
_t_1: int
try:
    _t_1 = _positive(5)
except Exception:
    _t_1 = -1
_caught: _Box = _Box(_t_0, _t_1, _a.label)
_t_3 = _caught.to_string()
_t_2: str
try:
    _t_2 = _sized(_a, 4).to_string()
except Exception:
    _t_2 = '-'
_console.log(f'{_t_3} {_t_2}')
_t_4: str
try:
    _sized(_a, -1)
    _t_4 = 'sized'
except Exception:
    _t_4 = 'bubbled'
_console.log(_t_4)
_console.log(f'{_jumped(True, _a)} {_jumped(False, _a)} {_looped(5)}')
_console.log(f'{_rescued(_a, 4)} {_rescued(_a, -1)}')
_gate: _TemperFuture[int] = _new_unbound_promise()


@_adapt_generator_factory
def _fn2(do_await: _Callable[[_Future[_Any]], _Any], /) -> _Generator[_Any, _Any, None]:
    arg = _a.w
    try:
        arg2 = yield do_await(_gate)
    except Exception:
        arg2 = -1
    later = _Box(arg, arg2, 'later')
    _console.log(later.to_string())


_async_launch(_fn2)
_complete_promise(_gate, 6)
