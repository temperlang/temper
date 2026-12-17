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
    list_get as _list_get,
    list_join as _list_join,
    list_slice as _list_slice,
    map_constructor as _map_constructor,
    mapped_for_each as _mapped_for_each,
)
from types import MappingProxyType as _MappingProxyType
from typing import Generic as _Generic, TypeVar as _TypeVar, cast as _cast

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
    return _Pair(a, None)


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
_counts: _MappingProxyType[str, int | None] = _map_constructor((_Pair('a', None), _Pair('b', 3)))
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
_console.log(f'{_top} {_below}')
