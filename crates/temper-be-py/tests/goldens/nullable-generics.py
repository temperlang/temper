from abc import ABCMeta as _ABCMeta, abstractmethod as _abstractmethod
from collections.abc import (
    Callable as _Callable,
    MutableSequence as _MutableSequence,
    Sequence as _Sequence,
)
from temper_core import (
    LoggingConsole as _LoggingConsole,
    Pair as _Pair,
    arith_int_mod as _arith_int_mod,
    boolean_to_string as _boolean_to_string,
    cast_none as _cast_none,
    int_add as _int_add,
    int_div as _int_div,
    list_builder_set as _list_builder_set,
    list_filter as _list_filter,
    list_get as _list_get,
    list_join as _list_join,
    list_slice as _list_slice,
    map_builder_set as _map_builder_set,
    map_constructor as _map_constructor,
    mapped_for_each as _mapped_for_each,
)
from types import MappingProxyType as _MappingProxyType
from typing import (
    Generic as _Generic,
    TypeAlias as _TypeAlias,
    TypeVar as _TypeVar,
    cast as _cast,
)

__all__ = (
    'first_or_null',
    'Slot',
    'Named',
    'with_default',
    'pick',
    'try_map',
    'Box',
    'pair_up',
    'compact',
    'fill',
    'total',
    'Pile',
    'Labeled',
    'present',
    'IntMaybe',
    'OnMaybe',
    'apply_or',
    'map_int_or',
    'maker',
    'apply_all',
    'Mixed',
    'apply_mixed',
    'MaybeMaker',
    'OnMaybeOr',
    'make_maybe',
    'call_or',
    'either_or',
    'Cell',
    'first_is_null',
    'any_null',
    'count_nulls',
    'Making',
    'made_null',
)

_T = _TypeVar('_T')
_A = _TypeVar('_A')
_B = _TypeVar('_B', bound='Named')
_TA = _TypeVar('_TA')
_TB = _TypeVar('_TB')
_W = _TypeVar('_W')
_V = _TypeVar('_V')
_U = _TypeVar('_U')
_U_2 = _TypeVar('_U_2', bound='Named')
_R = _TypeVar('_R')


def first_or_null(ls: _Sequence[_T], /) -> _T | None:
    if not ls:
        return None
    else:
        return _list_get(ls, 0)


class Slot(_Generic[_T]):
    __slots__ = ('_value',)
    _value: _T

    def __init__(self, /, value: _T) -> None:
        self._value = value

    @property
    def value(self, /) -> _T:
        return self._value

    def kept(self, keep: bool, /) -> _T | None:
        if keep:
            return self._value
        else:
            return None


class Named:
    __slots__ = ('_name',)
    _name: str

    def __init__(self, /, name: str) -> None:
        self._name = name

    @property
    def name(self, /) -> str:
        return self._name


def with_default(x: _T, y: _T | None = None, /) -> _T:
    if y is None:
        y = x
    return y


def _half_named(a: _A, /) -> _Pair[_A, _B | None]:  # pyright: ignore[reportInvalidTypeVarUse]
    return _cast('_Pair[_A, _B | None]', _Pair(a, None))


def _known(x: _T | None, /) -> _T:
    return _cast_none(x)


def _positive(n: int, /) -> int | None:
    if n > 0:
        return n
    else:
        return None


def pick(x: _T, ls: _Sequence[_T | None], /) -> _T:
    subject: _T | None = _list_get(ls, 0)
    if subject is None:
        return x
    else:
        return subject


def try_map(x: _T, f: _Callable[[_T], _T | None], /) -> _T:
    subject: _T | None = f(x)
    if subject is None:
        return x
    else:
        return subject


class Box(_Generic[_T]):
    __slots__ = ('_item',)
    _item: _T

    def __init__(self, /, item: _T) -> None:
        self._item = item

    @property
    def item(self, /) -> _T:
        return self._item

    def all(self, /) -> _Sequence[_T | None]:
        return (self._item, None)


def pair_up(a: _TA, b: _TB, /) -> _Pair[_TA, _TB | None]:
    return _Pair(a, b)


def compact(ls: _Sequence[_T | None], /) -> _Sequence[_T]:
    b: _MutableSequence[_T] = []
    length = len(ls)
    i = 0
    while i < length:
        x: _T | None = _list_get(ls, i)
        i = _int_add(i, 1)
        if x is not None:
            b.append(x)
    return tuple(b)


def fill(b: _MutableSequence[int | None], /) -> None:
    b.append(None)
    b.append(7)


def total(m: _MappingProxyType[str, int | None], /) -> int:
    n = 0
    def fn(k: str, v: int | None, /) -> None:
        nonlocal n
        if v is not None:
            n = _int_add(n, v)
    _mapped_for_each(m, fn)
    return n


def _size(b: Box[_W], /) -> int:
    return len(b.all())


def _relay(w: _W, /) -> _W:
    return pick(w, (None,))


def _halve(i: int, /) -> int | None:
    if _arith_int_mod(i, 2) == 0:
        return _int_div(i, 2)
    else:
        return None


def _drop_s(s: str, /) -> str | None:
    if s == 's':
        return None
    else:
        return s


class _Holder(_Generic[_T], metaclass=_ABCMeta):
    __slots__ = ()

    @_abstractmethod
    def get(self, /) -> _T:
        ...

    def name(self, /) -> str:
        return 'h'


class _Mid(_Holder[_V], _Generic[_V]):
    __slots__ = ()


class _Valued(_Generic[_T], metaclass=_ABCMeta):
    __slots__ = ()

    @property
    @_abstractmethod
    def value(self, /) -> _T:
        ...


class _Sink(_Generic[_T], metaclass=_ABCMeta):
    __slots__ = ()

    @_abstractmethod
    def put(self, x: _T, /) -> None:
        ...


class _Held(_Holder[_U | None], _Generic[_U]):
    __slots__ = ('_item',)
    _item: _U

    def __init__(self, /, item: _U) -> None:
        self._item = item

    @property
    def item(self, /) -> _U:
        return self._item

    def get(self, /) -> _U | None:
        return self._item


class _Deep(_Mid[_U | None], _Generic[_U]):
    __slots__ = ('_item',)
    _item: _U

    def __init__(self, /, item: _U) -> None:
        self._item = item

    @property
    def item(self, /) -> _U:
        return self._item

    def get(self, /) -> _U | None:
        return self._item


class _IntBox(_Holder[int | None]):
    __slots__ = ('_item',)
    _item: int

    def __init__(self, /, item: int) -> None:
        self._item = item

    @property
    def item(self, /) -> int:
        return self._item

    def get(self, /) -> int | None:
        return self._item


class _Shelf(_Holder[_U_2 | None], _Generic[_U_2]):
    __slots__ = ('_item',)
    _item: _U_2

    def __init__(self, /, item: _U_2) -> None:
        self._item = item

    @property
    def item(self, /) -> _U_2:
        return self._item

    def get(self, /) -> _U_2 | None:
        return self._item


class _Empty(_Holder[_U | None], _Generic[_U]):
    __slots__ = ()

    def get(self, /) -> _U | None:
        return None


class _IntCell(_Valued[int | None]):
    __slots__ = ('_value',)
    _value: int | None

    def __init__(self, /, value: int | None) -> None:
        self._value = value

    @property
    def value(self, /) -> int | None:
        return self._value


class _IntSink(_Sink[int | None]):
    __slots__ = ('_last',)
    _last: int | None

    def __init__(self, /) -> None:
        self._last = 0

    @property
    def last(self, /) -> int | None:
        return self._last

    @last.setter
    def last(self, value: int | None, /) -> None:
        self._last = value

    def put(self, x: int | None, /) -> None:
        self._last = x


class Pile(_Generic[_T], metaclass=_ABCMeta):
    __slots__ = ()

    @_abstractmethod
    def all(self, /) -> _Sequence[_T | None]:
        ...


class Labeled(Pile[_T], _Generic[_T]):
    __slots__ = ('_top', '_label')
    _top: _T
    _label: _T

    def __init__(self, /, top: _T, label: _T) -> None:
        self._top = top
        self._label = label

    @property
    def top(self, /) -> _T:
        return self._top

    @property
    def label(self, /) -> _T:
        return self._label

    def all(self, /) -> _Sequence[_T | None]:
        return (self._top, None)


def present(p: Pile[_T], /) -> int:
    return len(compact(p.all()))


def _take(h: _Holder[int | None], /) -> int:
    subject: int | None = h.get()
    if subject is None:
        return 0
    else:
        return subject


def _mk() -> _Holder[int | None]:
    return _Held(3)


def _up(b: _Held[_W], /) -> _Holder[_W | None]:
    return b


def _shown(h: _Holder[int | None], /) -> str:
    return str(-1 if (subject := h.get()) is None else subject)


IntMaybe: _TypeAlias = _Callable[[int], int | None]
'Parameters: `i`.'
OnMaybe: _TypeAlias = _Callable[[IntMaybe], int | None]
'Parameters: `f`.'


def apply_or(x: int, f: IntMaybe, /) -> int:
    subject: int | None = f(x)
    if subject is None:
        return -1
    else:
        return subject


def map_int_or(x: int, f: _Callable[[int], int | None], /) -> int:
    subject: int | None = f(x)
    if subject is None:
        return -1
    else:
        return subject


def maker(x: _T, keep: bool, /) -> _Callable[[_T], _T | None]:
    if keep:
        return lambda y: x
    else:
        return lambda y: None


class _Holds(_Generic[_T]):
    __slots__ = ('_f',)
    _f: _Callable[[_T], _T | None]

    def __init__(self, /, f: _Callable[[_T], _T | None]) -> None:
        self._f = f

    @property
    def f(self, /) -> _Callable[[_T], _T | None]:
        return self._f


def apply_all(x: int, fs: _Sequence[IntMaybe], /) -> int:
    sum = 0
    length = len(fs)
    i = 0
    while i < length:
        f = _list_get(fs, i)
        i = _int_add(i, 1)
        sum = _int_add(sum, -1 if (subject := f(x)) is None else subject)
    return sum


Mixed: _TypeAlias = _Callable[[_T | None], int | None]
'Parameters: `x`.'


def apply_mixed(x: _T | None, fs: _Sequence[Mixed[_T]], /) -> int:
    sum = 0
    length = len(fs)
    i = 0
    while i < length:
        f = _list_get(fs, i)
        i = _int_add(i, 1)
        sum = _int_add(sum, -1 if (subject := f(x)) is None else subject)
    return sum


def _halve_or(i: int, /) -> int | None:
    if _arith_int_mod(i, 2) == 0:
        return _int_div(i, 2)
    else:
        return None


def _sized(s: str | None, /) -> int | None:
    if s is None:
        return None
    else:
        return 1


MaybeMaker: _TypeAlias = _Callable[[int], IntMaybe | None]
'Parameters: `i`.'
OnMaybeOr: _TypeAlias = _Callable[[IntMaybe | None], int | None]
'Parameters: `f`.'


def _first_of(ls: _Sequence[_U | None], /) -> _U | None:
    return _list_get(ls, 0)


def _same(x: _U, /) -> _U:
    return x


def _call_with(f: _Callable[[_U | None], int], x: _U | None, /) -> int:
    return f(x)


class _Pod(_Generic[_U]):
    __slots__ = ('_item', '_spare')
    _item: _U
    _spare: _U | None

    def __init__(self, /, item: _U, spare: _U | None) -> None:
        self._item = item
        self._spare = spare

    @property
    def item(self, /) -> _U:
        return self._item

    @property
    def spare(self, /) -> _U | None:
        return self._spare


def make_maybe(i: int, /) -> IntMaybe | None:
    if i > 0:
        return _halve_or
    else:
        return None


def _on_maybe_or(f: IntMaybe | None, /) -> int | None:
    if f is not None:
        return f(10)
    else:
        return None


def call_or(f: IntMaybe | None, x: int, /) -> int:
    if f is None:
        return -2
    subject: int | None = f(x)
    if subject is None:
        return -1
    else:
        return subject


def _make_or(f: MaybeMaker | None, i: int, x: int, /) -> int:
    if f is not None:
        return call_or(f(i), x)
    else:
        return -3


def _on_or(f: OnMaybeOr | None, g: IntMaybe | None, /) -> int:
    if f is None:
        return -4
    subject: int | None = f(g)
    if subject is None:
        return -1
    else:
        return subject


def _call_six(g: IntMaybe | None, /) -> int:
    return call_or(g, 6)


def _make_four(g: MaybeMaker | None, /) -> int:
    return _make_or(g, 1, 4)


_Make: _TypeAlias = _Callable[[int], _T]
'Parameters: `i`.'
_OnOr: _TypeAlias = _Callable[[_T], int | None]
'Parameters: `f`.'


def _map_or(f: _Make[int | None] | None, x: int, /) -> int:
    if f is None:
        return -2
    subject: int | None = f(x)
    if subject is None:
        return -1
    else:
        return subject


def _make_mapper(i: int, /) -> _Make[int | None] | None:
    if i > 0:
        return _halve_or
    else:
        return None


def _make_map_or(f: _Make[_Make[int | None] | None] | None, i: int, x: int, /) -> int:
    if f is not None:
        return _map_or(f(i), x)
    else:
        return -3


def _on_mapper(f: _Make[int | None] | None, /) -> int | None:
    if f is not None:
        return f(10)
    else:
        return None


def _on_map_or(f: _OnOr[_Make[int | None] | None] | None, g: _Make[int | None] | None, /) -> int:
    if f is None:
        return -4
    subject: int | None = f(g)
    if subject is None:
        return -1
    else:
        return subject


def _map_six(g: _Make[int | None] | None, /) -> int:
    return _map_or(g, 6)


class _Perch(_Generic[_U]):
    __slots__ = ('_held',)
    _held: _U | None

    def __init__(self, /, held: _U | None) -> None:
        self._held = held

    @property
    def held(self, /) -> _U | None:
        return self._held

    @held.setter
    def held(self, value: _U | None, /) -> None:
        self._held = value


def either_or(a: _V | None, b: _V | None, /) -> _V | None:
    if a is not None:
        return a
    else:
        return b


class Cell(_Generic[_V]):
    __slots__ = ('_held',)
    _held: _V | None

    def __init__(self, /, held: _V | None) -> None:
        self._held = held

    @property
    def held(self, /) -> _V | None:
        return self._held

    @held.setter
    def held(self, value: _V | None, /) -> None:
        self._held = value


def _held_now(c: Cell[str], /) -> str | None:
    return c.held


def first_is_null(ls: _Sequence[int], /) -> bool:
    return _list_get(ls, 0) is None  # pyright: ignore[reportUnnecessaryComparison]


def _some_of(ls: _Sequence[_T], p: _Callable[[_T], bool], /) -> bool:
    i = 0
    while i < len(ls):
        if p(_list_get(ls, i)):
            return True
        i = _int_add(i, 1)
    return False


def any_null(ls: _Sequence[int], /) -> bool:
    return _some_of(ls, lambda x: x is None)  # pyright: ignore[reportUnnecessaryComparison]


def count_nulls(ls: _Sequence[int], /) -> int:
    return len(_list_filter(ls, lambda x: x is None))  # pyright: ignore[reportUnnecessaryComparison]


Making: _TypeAlias = _Callable[[], _R]


def made_null(m: Making[int], /) -> bool:
    return m() is None  # pyright: ignore[reportUnnecessaryComparison]


_console: _LoggingConsole = _LoggingConsole(__name__)
_strings: _Sequence[str] = ('a', 'b')
_no_strings: _Sequence[str] = ()
_ints: _Sequence[int] = (1, 2)
_a: str | None = first_or_null(_strings)
_b: str | None = first_or_null(_no_strings)
_c: int | None = first_or_null(_ints)
_console.log(f'{_boolean_to_string(_a is None)} {_boolean_to_string(_b is None)} {_boolean_to_string(_c is None)}')
_console.log('none' if (_subject := first_or_null(('x',))) is None else _subject)
_console.log(f'{-1 if (_subject2 := first_or_null(_list_slice(_ints, 1, 2))) is None else _subject2} {-1 if (_subject3 := first_or_null((3,))) is None else _subject3}')
_slot: Slot[str] = Slot('s')
_console.log(f'{_boolean_to_string(_slot.kept(True) is None)} {_boolean_to_string(_slot.kept(False) is None)}')
_console.log('none' if (_subject4 := Slot('s').kept(True)) is None else _subject4)
_nameds: _Sequence[Named] = (Named('m'),)
_no_nameds: _Sequence[Named] = ()
_n: Named | None = first_or_null((Named('n'),))
_console.log(f"{_boolean_to_string(first_or_null(_nameds) is None)} {_boolean_to_string(first_or_null(_no_nameds) is None)} {'none' if (_subject5 := None if _n is None else _n.name) is None else _subject5}")
_console.log('none' if (_subject6 := None if (_subject7 := first_or_null(_no_nameds)) is None else _subject7.name) is None else _subject6)
_console.log(with_default('a', 'b'))
_console.log(with_default('a'))
_console.log(f"{with_default(1)} {with_default('c')} {with_default(4, 5)}")
_half_three: _Pair[int, Named | None] = _cast('_Pair[int, Named | None]', _half_named(3))
_half_made: _Pair[int, Named | None] = _cast('_Pair[int, Named | None]', _half_named(9))
_console.log(f'{_half_three.key} {_boolean_to_string(_half_three.value is None)} {_boolean_to_string(_half_made.value is None)}')
_got: Named
try:
    _got = _known(_half_three.value)
except Exception:
    _got = Named('bubbled')
_minus: int
try:
    _minus = _known(_positive(0))
except Exception:
    _minus = -1
_console.log(f"{_known(Named('n')).name} {_got.name} {_known(2)} {_minus}")
_some_ints: _Sequence[int | None] = (None, 2)
_some_strs: _Sequence[str | None] = ('a', None)
_console.log(f"{pick(1, _some_ints)} {pick('b', _some_strs)} {_relay(6)} {_relay('r')}")
_console.log(str(try_map(8, _halve)) + ' ' + str(try_map(3, _halve)) + ' ' + try_map('s', _drop_s) + ' ' + try_map('t', lambda s: f'{s}!'))
_box: Box[int] = Box(4)
_all: _Sequence[int | None] = _box.all()
_console.log(f"{len(_all)} {-1 if (_subject8 := _list_get(_all, 0)) is None else _subject8} {-1 if (_subject9 := _list_get(_all, 1)) is None else _subject9} {_size(Box('s'))} {_size(_box)}")
_pair: _Pair[int, str | None] = pair_up(1, 'x')
_console.log(f"{_pair.key} {'none' if (_subject10 := _pair.value) is None else _subject10} {-1 if (_subject11 := pair_up('k', 2).value) is None else _subject11}")
_built: _MutableSequence[int | None] = []
_built.append(1)
fill(_built)
_counts: _MappingProxyType[str, int | None] = _map_constructor((_cast('_Pair[str, int | None]', _Pair('a', None)), _Pair('b', 3)))
_second: int = -1 if (_subject12 := _list_get(_built, 1)) is None else _subject12
_third: int = -1 if (_subject13 := _list_get(_built, 2)) is None else _subject13
_got_a: int = -2 if (_subject14 := _counts.get('a', -1)) is None else _subject14
_console.log(f'{len(compact(_some_ints))} {_list_get(compact(_some_strs), 0)} {len(_built)} {_second} {_third} {len(compact(tuple(_built)))} {total(_counts)} {_got_a}')
_held: _Holder[int | None] = _Held(1)
_holders: _Sequence[_Holder[int | None]] = (_Held(4), _IntBox(5), _cast('_Empty[int]', _Empty()), _Deep(6))
_mid: _Mid[int | None] = _Deep(7)
_deep: _Holder[int | None] = _Deep(8)
_nine: _Holder[int | None] = _Held(9)
_from_held: int = 0 if (_subject15 := _held.get()) is None else _subject15
_from_mk: int = 0 if (_subject16 := _mk().get()) is None else _subject16
_from_mid: int = 0 if (_subject17 := _mid.get()) is None else _subject17
_from_deep: int = 0 if (_subject18 := _deep.get()) is None else _subject18
_console.log(f"{_from_held} {_take(_Held(2))} {_from_mk} {_list_join(_holders, ',', _shown)} {_from_mid} {_from_deep} {_nine.name()}")
_shelved: _Holder[Named | None] = _Shelf(Named('sh'))
_upped: _Holder[str | None] = _up(_Held('w'))
_valued: _Valued[int | None] = _IntCell(None)
_sink: _IntSink = _IntSink()
_as_sink: _Sink[int | None] = _sink
_as_sink.put(None)
_was_null: bool = _sink.last is None
_as_sink.put(5)
_stack: Pile[int] = Labeled(1, 2)
_shelf: str = 'none' if (_subject19 := None if (_subject20 := _shelved.get()) is None else _subject20.name) is None else _subject19
_upped_or: str = 'none' if (_subject21 := _upped.get()) is None else _subject21
_valued_or: int = -1 if (_subject22 := _valued.value) is None else _subject22
_last_or: int = -1 if (_subject23 := _sink.last) is None else _subject23
_top: int = -1 if (_subject24 := _list_get(_stack.all(), 0)) is None else _subject24
_below: int = -1 if (_subject25 := _list_get(_stack.all(), 1)) is None else _subject25
_console.log(f'{_shelf} {_upped_or} {_valued_or} {_boolean_to_string(_was_null)} {_last_or}')
_console.log(f'{_top} {_below} {present(_stack)}')
_keeps: _Callable[[int], int | None] = maker(5, True)
_drops: _Callable[[int], int | None] = maker(5, False)
_holds_f: _Callable[[int], int | None] = _Holds(_halve_or).f
_maybes: _Sequence[IntMaybe] = (_halve_or, _keeps)
_first_maybe: IntMaybe = _list_get(_maybes, 0)
_second_maybe: IntMaybe = _list_get(_maybes, 1)
_on_maybe: OnMaybe = lambda f: f(4)
_from_held6: int = -1 if (_subject26 := _holds_f(6)) is None else _subject26
_from_held7: int = -1 if (_subject27 := _holds_f(7)) is None else _subject27
_from_first: int = -1 if (_subject28 := _first_maybe(3)) is None else _subject28
_from_second: int = -1 if (_subject29 := _second_maybe(0)) is None else _subject29
_from_on: int = -1 if (_subject30 := _on_maybe(_halve_or)) is None else _subject30
_applied: int = apply_or(3, _halve_or)
_console.log(f'{apply_or(1, _keeps)} {apply_or(1, _drops)} {_from_held6} {_from_held7}')
_console.log(f'{_from_first} {_from_second} {_from_on} {_applied} {map_int_or(6, _halve_or)} {map_int_or(5, _halve_or)}')
_mixeds: _Sequence[Mixed[str]] = (_sized, (lambda s: None))
_first_mixed: Mixed[str] = _list_get(_mixeds, 0)
_console.log(f"{apply_all(4, _maybes)} {apply_all(3, _maybes)} {apply_mixed('a', _mixeds)} {apply_mixed(None, _mixeds)} {-1 if (_subject31 := _first_mixed('b')) is None else _subject31}")
_m2: IntMaybe | None = _first_of((_halve_or, None))
_m2_none: IntMaybe | None = _first_of((None, _halve_or))
_console.log(f'{call_or(_m2, 8)} {call_or(_m2, 5)} {call_or(_m2_none, 8)}')
_m3: MaybeMaker = _same(make_maybe)
_cell: _Pod[MaybeMaker] = _Pod(make_maybe, None)
_from_cell: MaybeMaker = _cell.item
_spare: MaybeMaker | None = _cell.spare
_console.log(f'{call_or(_m3(1), 6)} {call_or(_m3(1), 5)} {call_or(_m3(0), 6)} {_make_or(_from_cell, 1, 4)} {_make_or(_spare, 1, 4)}')
_m4: MaybeMaker | None = _first_of((make_maybe, None))
_m4_none: MaybeMaker | None = _first_of((None,))
_console.log(f'{_make_or(_m4, 1, 2)} {_make_or(_m4, 1, 3)} {_make_or(_m4, 0, 2)} {_make_or(_m4_none, 1, 2)}')
_p3: OnMaybeOr = _same(_on_maybe_or)
_p4: OnMaybeOr | None = _first_of((_on_maybe_or,))
_console.log(f'{-1 if (_subject32 := _p3(_halve_or)) is None else _subject32} {-1 if (_subject33 := _p3(None)) is None else _subject33} {_on_or(_p4, _halve_or)} {_on_or(_p4, None)} {_on_or(_first_of((None,)), _halve_or)}')
_w2: int = _call_with(_call_six, _halve_or)
_w2_none: int = _call_with(_call_six, None)
_w4: int = _call_with(_make_four, make_maybe)
_w4_none: int = _call_with(_make_four, None)
_console.log(f'{_w2} {_w2_none} {_w4} {_w4_none}')
_makers: _Sequence[MaybeMaker] = (make_maybe,)
_ors: _Sequence[OnMaybeOr | None] = (_on_maybe_or, None)
_maker0: MaybeMaker = _list_get(_makers, 0)
_console.log(f'{call_or(_maker0(2), 8)} {_make_or(_list_get(_makers, 0), 0, 8)} {_on_or(_list_get(_ors, 0), _halve_or)} {_on_or(_list_get(_ors, 1), _halve_or)}')
_halves: _Sequence[_Make[int | None] | None] = (_halve_or, None)
_null_first: _Sequence[_Make[int | None] | None] = (None, _halve_or)
_g2: _Make[int | None] | None = _first_of(_halves)
_g2_none: _Make[int | None] | None = _first_of(_null_first)
_console.log(f'{_map_or(_g2, 8)} {_map_or(_g2, 5)} {_map_or(_g2_none, 8)}')
_makers2: _Sequence[_Make[_Make[int | None] | None] | None] = (_make_mapper, None)
_g3: _Make[_Make[int | None] | None] = _same(_make_mapper)
_g4: _Make[_Make[int | None] | None] | None = _first_of(_makers2)
_g4_none: _Make[_Make[int | None] | None] | None = _first_of((None,))
_console.log(f'{_map_or(_g3(1), 6)} {_map_or(_g3(0), 6)} {_make_map_or(_g4, 1, 2)} {_make_map_or(_g4, 0, 2)} {_make_map_or(_g4_none, 1, 2)}')
_on_mappers: _Sequence[_OnOr[_Make[int | None] | None] | None] = (_on_mapper,)
_q5: _OnOr[_Make[int | None] | None] | None = _first_of(_on_mappers)
_w2_m: int = _call_with(_map_six, _halve_or)
_w2_m_none: int = _call_with(_map_six, None)
_console.log(f'{_on_map_or(_q5, _halve_or)} {_on_map_or(_q5, None)} {_w2_m} {_w2_m_none}')
_bag: _MutableSequence[IntMaybe | None] = []
_bag.append(None)
_bag.append(_halve_or)
_list_builder_set(_bag, 0, make_maybe(1))
_bag.append(make_maybe(0))
_some_maker: MaybeMaker | None = make_maybe
_by_name: _MappingProxyType[str, MaybeMaker | None] = _map_constructor((_Pair('m', _some_maker), _cast('_Pair[str, MaybeMaker | None]', _Pair('n', None))))
_on_builder: dict[str, OnMaybeOr | None] = {}
_map_builder_set(_on_builder, 'o', _on_maybe_or)
_map_builder_set(_on_builder, 'p', None)
_perch: _Perch[MaybeMaker] = _Perch(make_maybe)
_perch.held = None
_was_empty: int = _make_or(_perch.held, 1, 4)
_perch.held = make_maybe
_bagged: _Sequence[IntMaybe | None] = tuple(_bag)
_console.log(f'{call_or(_list_get(_bag, 0), 6)} {call_or(_list_get(_bag, 1), 7)} {call_or(_list_get(_bagged, 2), 6)} {len(_bag)}')
_console.log(f"{_make_or(_by_name.get('m', None), 1, 2)} {_make_or(_by_name.get('m', None), 0, 2)} {_make_or(_by_name.get('n', None), 1, 2)}")
_console.log(f"{_on_or(_on_builder.get('o', None), _halve_or)} {_on_or(_on_builder.get('o', None), None)} {_on_or(_on_builder.get('p', None), _halve_or)} {_was_empty} {_make_or(_perch.held, 1, 8)}")
_mbag: _MutableSequence[_Make[int | None] | None] = []
_mbag.append(None)
_mbag.append(_halve_or)
_list_builder_set(_mbag, 0, _make_mapper(1))
_by_key: _MappingProxyType[str, _Make[int | None] | None] = _map_constructor((_Pair('h', _make_mapper(1)), _cast('_Pair[str, _Make[int | None] | None]', _Pair('n', None))))
_console.log(f"{_map_or(_list_get(_mbag, 0), 6)} {_map_or(_list_get(_mbag, 1), 7)} {len(_mbag)} {_map_or(_by_key.get('h', None), 4)} {_map_or(_by_key.get('n', None), 4)}")
_no_string: str | None = None
_stored: Cell[str] = Cell(None)
_was_held: str | None = _stored.held
_stored.held = 'c'
_console.log(f"{'null' if (_part := either_or(_no_string, 'b')) is None else _part} {'null' if (_part2 := either_or('a', 'b')) is None else _part2} {'null' if (_part3 := either_or(_no_string, _no_string)) is None else _part3} {'null' if (_part4 := _was_held) is None else _part4} {'null' if (_part5 := _held_now(_stored)) is None else _part5}")
_some: _Sequence[int] = (3, 1, 2)
_console.log(f'{_boolean_to_string(first_is_null(_some))} {_boolean_to_string(any_null(_some))} {count_nulls(_some)} {_boolean_to_string(made_null(lambda: 1))}')
