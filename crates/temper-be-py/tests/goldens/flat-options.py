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
    boolean_to_string as _boolean_to_string,
    int_add as _int_add,
    int_sub as _int_sub,
    int_to_string as _int_to_string,
    list_builder_add as _list_builder_add,
    list_builder_splice as _list_builder_splice,
    list_filter as _list_filter,
    list_get as _list_get,
    list_join as _list_join,
    list_map as _list_map,
    listed_reduce_from as _listed_reduce_from,
    map_constructor as _map_constructor,
    string_count_between as _string_count_between,
)
from types import MappingProxyType as _MappingProxyType
from typing import (
    Any as _Any,
    Generator as _Generator,
    Generic as _Generic,
    TypeAlias as _TypeAlias,
    TypeVar as _TypeVar,
    cast as _cast,
)

__all__ = ('Named', 'Titled', 'Sized', 'Crate', 'Labeled', 'Tin', 'Box')

_U = _TypeVar('_U')
_U_2 = _TypeVar('_U_2', bound='Named')
_V = _TypeVar('_V')
_T = _TypeVar('_T')
_W = _TypeVar('_W', bound='Titled')
_A = _TypeVar('_A', bound='Titled')
_U_3 = _TypeVar('_U_3', bound='Sized')
_W_2 = _TypeVar('_W_2', bound='Named')


class Named:
    __slots__ = ('_name',)
    _name: str

    def __init__(self, /, name: str) -> None:
        self._name = name

    @property
    def name(self, /) -> str:
        return self._name


def _first_or_null(ls: _Sequence[_U], /) -> _U | None:
    if not ls:
        return None
    else:
        return _list_get(ls, 0)


def _not_null(u: Named, /) -> str:
    return f'{_boolean_to_string(True)} {_boolean_to_string(False)}'


def _name_or(u: _U_2, fallback: _U_2, /) -> str:
    return u.name


def _name_of(u: Named, /) -> str | None:
    return u.name


def _name_or_else(u: Named, fallback: str, /) -> str:
    subject = u.name
    return fallback if subject is None else subject  # pyright: ignore[reportUnnecessaryComparison]


def _branched(u: Named, /) -> str:
    s = u.name
    s = f'{s}.'
    s = f'{s}!'
    return s


def _held_name(u: Named, /) -> str:
    name = u.name
    empty: bool | None = None if name is None else not name  # pyright: ignore[reportUnnecessaryComparison]
    return f'{_boolean_to_string(name is not None)} {_boolean_to_string(empty is None or empty)} {u.name}'  # pyright: ignore[reportUnnecessaryComparison]


def _kept_name(u: Named, fallback: str, /) -> str:
    declared: str | None = u.name
    changing: str | None = u.name
    if fallback == 'x':
        changing = None
    first = fallback if declared is None else declared  # pyright: ignore[reportUnnecessaryComparison]
    return f"{first} {'null' if (part := fallback if changing is None else changing) is None else part}"  # pyright: ignore[reportUnnecessaryComparison]


def _guarded(s: str, /) -> str:
    if s is None:  # pyright: ignore[reportUnnecessaryComparison]
        return 'was null'
    else:
        return s


def _sum_or(i: int, j: int, /) -> int:
    if i is None:  # pyright: ignore[reportUnnecessaryComparison]
        return j
    else:
        return i


def _counted() -> int:
    _console.log('counted')
    return 1


def _is_counted() -> bool:
    return _counted() is not None  # pyright: ignore[reportUnnecessaryComparison]


def _indexed(s: str, si: int, /) -> str:
    sio = si
    return f'{_boolean_to_string(si is None)} {_boolean_to_string(sio is not None)} {_string_count_between(s, si, len(s))}'  # pyright: ignore[reportUnnecessaryComparison]


def _reads(n: Named, i: int, /) -> str:
    return f'{_boolean_to_string(n.name is None)} {_boolean_to_string(False)} {_boolean_to_string(True)} {_boolean_to_string(False)} {_boolean_to_string(i is not None)}'  # pyright: ignore[reportUnnecessaryComparison]


def _looped(i: int, /) -> int:
    n = 0
    if i is None:  # pyright: ignore[reportUnnecessaryComparison]
        n = 1
    else:
        n = _int_add(n, 2)
    if _counted() is None:  # pyright: ignore[reportUnnecessaryComparison]
        n = 10
    while i is None:  # pyright: ignore[reportUnnecessaryComparison]
        n = _int_add(n, 1)
    while _counted() is None:  # pyright: ignore[reportUnnecessaryComparison]
        n = _int_add(n, 1)
    while i is not None and i is None:  # pyright: ignore[reportUnnecessaryComparison]
        n = _int_add(n, 1)
    if i is None or i is None:  # pyright: ignore[reportUnnecessaryComparison]
        n = 20
    return n


def _either_or(a: _V | None, b: _V | None, /) -> _V | None:
    if a is not None:
        return a
    else:
        return b


def _is_null(x: object | None, /) -> bool:
    return x is None


def _or_else(x: _V | None, y: _V | None, /) -> _V | None:
    if x is None:
        return y
    else:
        return x


def _first_non_null(ls: _Sequence[_T | None], /) -> _U:  # type: ignore[type-var]
    length = len(ls)
    i = 0
    while i < length:
        el: _T | None = _list_get(ls, i)
        i = _int_add(i, 1)
        if el is not None:
            return _cast('_U', el)
    raise BaseException('panic')


class Titled(metaclass=_ABCMeta):
    __slots__ = ()

    @_abstractmethod
    def title(self, /) -> str:
        ...


class Sized(metaclass=_ABCMeta):
    __slots__ = ()

    @_abstractmethod
    def size(self, /) -> int:
        ...


class Crate(Titled, Sized):
    __slots__ = ()

    def title(self, /) -> str:
        return 'crate'

    def size(self, /) -> int:
        return 3


def _describe(v: Titled | None, /) -> str:
    if v is not None:
        return f"{v.title()}: {_cast('Sized', v).size()}"
    else:
        return 'none'


def _describe_both(v: Titled | None, /) -> str:
    if v is not None:
        return f"{v.title()} {_cast('Sized', v).size()}"
    else:
        return 'none'


def _through_a(b: Titled, /) -> str:
    return f"{b.title()} {_cast('Sized', b).size()}"


def _after(v: Sized | None, /) -> str:
    if v is not None:
        return f"{v.size()} {_cast('Titled', v).title()}"
    else:
        return 'none'


class Labeled(metaclass=_ABCMeta):
    __slots__ = ()

    @_abstractmethod
    def to_string(self, /) -> str:
        ...


class Tin(Sized, Labeled):
    __slots__ = ()

    def size(self, /) -> int:
        return 1

    def to_string(self, /) -> str:
        return 'tin'

    def __str__(self, /) -> str:
        return self.to_string()


def _label(u: Sized, /) -> str:
    return _cast('Labeled', u).to_string()


def _label_via(w: Sized, /) -> str:
    return _cast('Labeled', w).to_string()


def _maybe_label(v: Sized | None, /) -> str:
    return 'null' if v is None else _cast('Labeled', v).to_string()


def _chain(t: _T, w: object, x: object, /) -> _Sequence[_T]:
    return (t, _cast('_T', w), _cast('_T', x))


def _forward(x: object, w: object, t: _T, /) -> _Sequence[_T]:
    return (t, _cast('_T', w), _cast('_T', x))


def _sides(s: object, t: object, w: object, /) -> int:
    ss = (s, w)
    ts = (t, w)
    return _int_add(len(ss), len(ts))


def _or_null(w: str | None, /) -> str:
    if w is None:
        return 'null'
    else:
        return w


def _generated(make: _Callable[[], _Generator[_Any, _Any, None]], /) -> _Generator[_Any, _Any, None]:
    return make()


def _maybe_words() -> _Generator[_Any, _Any, None]:
    @_adapt_generator_factory
    def fn(do_await: _Callable[[_Future[_Any]], _Any], /) -> _Generator[_Any, _Any, None]:
        words = (None, 'a')
        i = 0
        while i < len(words):
            yield _list_get(words, i)
            i = _int_add(i, 1)
    return _generated(fn)


def _stepped(r: tuple[str | None] | None, /) -> str:
    if isinstance(r, tuple):
        subject: str | None = r[0]
        if subject is None:
            return 'null'
        else:
            return subject
    else:
        return 'done'


def _loud(u: _U_2, what: str, /) -> _U_2:
    _console.log(what)
    return u


def _folded(u: Named, /) -> str:
    _loud(u, 'subject')
    a = True
    b = u.name
    subject2 = _loud(u, 'chain')
    subject = subject2.name
    c = _loud(u, 'never').name if subject is None else subject  # pyright: ignore[reportUnnecessaryComparison]
    return f'{_boolean_to_string(a)} {b} {c}'


def _list_of2(a: _T, b: _T, /) -> _Sequence[_T]:
    return (a, b)


def _last_of(ls: _Sequence[_T], /) -> _T:
    last = _list_get(ls, _int_sub(len(ls), 1))
    return last


class Box(_Generic[_T]):
    __slots__ = ('_item',)
    _item: _T

    def __init__(self, /, item: _T) -> None:
        self._item = item

    @property
    def item(self, /) -> _T:
        return self._item

    def get(self, /) -> _T:
        return self._item


def _identity(t: _T, /) -> _T:
    return t


def _relay(t: _T, /) -> _T:
    return _identity(_identity(t))


def _with_default(x: _V | None, y: _V | None = None, /) -> _V | None:
    if y is None:
        y = x
    return y


def _pair_with(x: _U, y: _U | None = None, /) -> _Sequence[_U]:
    if y is None:
        y = x
    return (x, y)


def _maybe_with(x: _U, y: _U | None = None, /) -> _U:
    if y is None:
        return x
    else:
        return y


def _ignoring(x: _U, y: _U | None = None, /) -> _U:
    return x


def _maybe_int(n: int, /) -> int | None:
    if n > 0:
        return n
    else:
        return None


def _logged(i: int | None, what: str, /) -> int | None:
    _console.log(what)
    return i


def _radixed(n: int, /) -> str:
    return str(5) if (maybe_int := _maybe_int(n)) is None else _int_to_string(5, maybe_int)


def _maybe_list(n: int, /) -> _Sequence[int] | None:
    if n > 0:
        return (8,)
    else:
        return None


def _added(n: int, /) -> str:
    b: _MutableSequence[int] = []
    b.append(1)
    b.append(2)
    maybe_int: int | None = _maybe_int(n)
    if maybe_int is None:
        b.append(9)
    else:
        _list_builder_add(b, 9, maybe_int)
    int32 = 0 if (subject := _logged(7, 'value')) is None else subject
    logged: int | None = _logged(None, 'at')
    if logged is None:
        b.append(int32)
    else:
        _list_builder_add(b, int32, logged)
    listed: _Sequence[int] | None = _maybe_list(n)
    if listed is None:
        _list_builder_splice(b, 1, 0)
    else:
        _list_builder_splice(b, 1, 0, listed)
    return _list_join(tuple(b), ',', lambda i: str(i))


class _Cell(_Generic[_V]):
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

    def swap(self, v: _V | None, /) -> _V | None:
        old: _V | None = self._held
        self._held = v
        return old


def _either_int(a: int | None, b: int | None, /) -> int | None:
    if a is None:
        return b
    else:
        return a


def _lookup(m: _MappingProxyType[str, _V | None], k: str, fallback: _V | None, /) -> _V | None:
    return m.get(k, fallback)


_Pick: _TypeAlias = _Callable[[_V | None, _V | None], _V | None]
'Parameters: `a`, `b`.'


def _picked(p: _Pick[_V], a: _V | None, b: _V | None, /) -> _V | None:
    return p(a, b)


class _Holder(_Generic[_T], metaclass=_ABCMeta):
    __slots__ = ()

    @_abstractmethod
    def get(self, /) -> _T:
        ...


class _C5(_Holder[_W_2 | None], _Generic[_W_2]):
    __slots__ = ('_w',)
    _w: _W_2 | None

    def __init__(self, /, w: _W_2 | None) -> None:
        self._w = w

    @property
    def w(self, /) -> _W_2 | None:
        return self._w

    def get(self, /) -> _W_2 | None:
        return self._w


def _name_held(h: _Holder[_W_2 | None], /) -> str:
    subject: str | None = None if (subject2 := h.get()) is None else subject2.name
    if subject is None:
        return 'none'
    else:
        return subject


def _up_formal(w: object | None, /) -> _U | None:  # pyright: ignore[reportInvalidTypeVarUse]
    return _cast('_U | None', w)


def _up_nullable_formal(w: object | None, /) -> _V | None:  # pyright: ignore[reportInvalidTypeVarUse]
    return _cast('_V | None', w)


def _up_titled(u: Titled | None, /) -> Titled | None:
    return u


class _Slot(_Generic[_T], metaclass=_ABCMeta):
    __slots__ = ()

    @property
    @_abstractmethod
    def value(self, /) -> _T:
        ...

    @value.setter
    @_abstractmethod
    def value(self, v: _T, /) -> None:
        ...


class _IntSlot(_Slot[int | None]):
    __slots__ = ('_v',)
    _v: int | None

    def __init__(self, /, v: int | None) -> None:
        self._v = v

    @property
    def value(self, /) -> int | None:
        return self._v

    @value.setter
    def value(self, x: int | None, /) -> None:
        self._v = x


def _set_seven(s: _Slot[int | None], /) -> None:
    s.value = 7


def _same(f: _Callable[[_U], _U | None], /) -> _Callable[[_U], _U | None]:
    return f


_console: _LoggingConsole = _LoggingConsole(__name__)
_console.log(f"{'null' if (_part := _first_or_null(())) is None else _part} {'null' if (_part2 := _first_or_null(('foo',))) is None else _part2}")
_no_nameds: _Sequence[Named] = ()
_one_named: Named | None = _first_or_null((Named('n'),))
_console.log(f"{'none' if (_subject := None if (_subject2 := _first_or_null(_no_nameds)) is None else _subject2.name) is None else _subject} {'none' if (_subject3 := None if _one_named is None else _one_named.name) is None else _subject3} {-1 if (_subject4 := _first_or_null((3,))) is None else _subject4}")
_console.log(f"{_not_null(Named('n'))} {_name_or(Named('o'), Named('p'))} {'none' if (_subject5 := _name_of(Named('q'))) is None else _subject5} {_name_or_else(Named('r'), 's')}")
_console.log(_branched(Named('b')))
_console.log(f"{_held_name(Named('t'))} {_kept_name(Named('v'), 'v')} {_kept_name(Named('w'), 'x')}")
_console.log(f"{_guarded('g')} {_sum_or(1, 2)} {_boolean_to_string(_is_counted())}")
_console.log(f"{_indexed('ab', 0)} {_reads(Named('r'), 1)} {_looped(1)}")
_console.log(f"{'null' if (_part3 := _either_or(None, 'b')) is None else _part3} {'null' if (_part4 := _either_or('a', 'b')) is None else _part4} {-1 if (_subject6 := _either_or(None, None)) is None else _subject6}")
_console.log(f"{_boolean_to_string(_is_null(None))} {_boolean_to_string(_is_null('a'))} {_boolean_to_string(_is_null('a'))}")
_console.log(f'{_boolean_to_string(_is_null(None))} {_boolean_to_string(_is_null(1))} {_boolean_to_string(_is_null(1))}')
_console.log(f"{_boolean_to_string(_is_null(None))} {_boolean_to_string(_is_null(Named('n')))}")
_console.log(f"{'null' if (_subject7 := _or_else(None, 'y')) is None else _subject7} {'null' if (_part5 := _or_else('x', 'y')) is None else _part5} {-1 if (_subject8 := _or_else(None, 2)) is None else _subject8}")
_console.log(f"firstNonNull: {_cast('str', _first_non_null((None, None, 'foo', 'bar')))}")
_maybe_ints: _Sequence[int | None] = (None, 4)
_console.log(f"{_int_add(_cast('int', _first_non_null(_maybe_ints)), 1)} {_cast('Named', _first_non_null((Named('m'),))).name}")
_console.log(f'{_describe(Crate())} {_describe(None)} {_describe_both(Crate())}')
_console.log(f'{_through_a(Crate())} {_after(Crate())} {_after(None)}')
_console.log(f'{_label(Tin())} {_label_via(Tin())} {_maybe_label(None)} {_maybe_label(Tin())}')
_no_int: int | None = None
_chained: _Sequence[int | None] = _chain(_no_int, 1, 2)
_forwards: _Sequence[int | None] = _forward(3, 4, _no_int)
_written: int = _sides(_no_int, _no_int, 5)
_inferred: int = _sides(_no_int, _no_int, 6)
_nulled: int = _sides(None, _no_int, 7)
_console.log(f'{len(_chained)} {-1 if (_subject9 := _list_get(_chained, 0)) is None else _subject9} {-1 if (_subject10 := _list_get(_forwards, 2)) is None else _subject10} {_written} {_inferred} {_nulled}')
_words: _Sequence[str | None] = ('a', None, 'c')


def _fn(w: str | None, /) -> str | None:
    if w is None:
        return None
    else:
        return f'{w}!'


_marked: _Sequence[str | None] = _list_map(_words, _fn)
_shown: str = _list_join(_marked, ',', _or_null)
_no_word: str | None = None


def _fn2(acc: str | None, w: str | None, /) -> str | None:
    if w is None:
        return acc
    else:
        return w


_last_word: str | None = _listed_reduce_from(_words, _no_word, _fn2)
_present: _Sequence[str | None] = _list_filter(_words, lambda w: w is not None)
_console.log(f"{_shown} {'null' if _last_word is None else _last_word} {len(_present)} {_cast('str', _first_non_null(_marked))}")
_steps: _Generator[_Any, _Any, None] = _maybe_words()
_step1: str = _stepped(next(map(lambda v: (v,), _steps), None))
_step2: str = _stepped(next(map(lambda v: (v,), _steps), None))
_step3: str = _stepped(next(map(lambda v: (v,), _steps), None))
_console.log(f'{_step1} {_step2} {_step3}')
_console.log(_folded(Named('n')))
_maybes: _Sequence[str | None] = _list_of2(None, 'a')
_console.log(f"{len(_maybes)} {'null' if (_subject11 := _last_of(_maybes)) is None else _subject11} {-1 if (_subject12 := _last_of(_list_of2(1, None))) is None else _subject12} {_last_of(_list_of2(2, 3))}")
_empties: _Sequence[tuple[()]] = _list_of2((), ())
_maybe_empty: tuple[()] | None = _either_or(None, ())
_console.log(f'{len(_empties)} {_boolean_to_string(_maybe_empty is not None)} {_boolean_to_string(_first_or_null(()) is None)} {_boolean_to_string(_is_null(()))}')
_firsts: _Sequence[str | None] = _list_of2(_first_or_null(('p',)), _first_or_null(()))
_console.log(f"{len(_firsts)} {'null' if (_subject13 := _relay(_list_get(_firsts, 0))) is None else _subject13} {'null' if (_subject14 := _relay(_list_get(_firsts, 1))) is None else _subject14} {_boolean_to_string(_list_get(_firsts, 1) is None)}")
_console.log('null' if (_subject15 := _either_or(_first_or_null(()), _first_or_null(('q',)))) is None else _subject15)
_boxed: Box[str | None] = Box(None)
_inner_box: Box[str | None] = Box(_first_or_null(('r',)))
_boxed_box: Box[Box[str | None]] = Box(_inner_box)
_console.log(f"{'null' if (_subject16 := _boxed.get()) is None else _subject16} {'null' if (_subject17 := _boxed_box.get().get()) is None else _subject17}")
_no_string: str | None = None
_console.log(f"{'null' if (_subject18 := _with_default('a', _no_string)) is None else _subject18} {'null' if (_subject19 := _with_default('a', 'b')) is None else _subject19} {'null' if (_subject20 := _with_default('a')) is None else _subject20}")
_console.log(f"{-1 if (_subject21 := _with_default(1, None)) is None else _subject21} {'null' if (_subject22 := _with_default('c')) is None else _subject22}")
_dd: _Sequence[str] = _pair_with('d')
_de: _Sequence[str] = _pair_with('d', 'e')
_df: _Sequence[str] = _pair_with('f', None)
_console.log(f'{_list_get(_dd, 0)}{_list_get(_dd, 1)} {_list_get(_de, 0)}{_list_get(_de, 1)} {_list_get(_df, 0)}{_list_get(_df, 1)}')
_console.log(f"{_maybe_with('g')} {_maybe_with('g', 'h')} {_maybe_with(1, None)} {_ignoring('i')} {_ignoring(2, 3)}")
_t_1 = _radixed(0)
_t_0 = _radixed(2)
_int32 = 0 if (_subject23 := _logged(5, 'receiver')) is None else _subject23
_value: int | None = _logged(None, 'radix')
_console.log(f'{_t_1} {_t_0} {str(_int32) if _value is None else _int_to_string(_int32, _value)}')
_console.log(f'{_added(0)} {_added(1)}')
_cells: _Sequence[_Cell[int]] = (_cast('_Cell[int]', _Cell(None)), _Cell(1))
_list_get(_cells, 0).held = None
_old: int | None = _list_get(_cells, 1).swap(None)
_held_now: _Sequence[int | None] = _list_map(_cells, lambda c: c.held)
_console.log(f'{-1 if _old is None else _old} {-1 if (_subject24 := _list_get(_cells, 1).held) is None else _subject24} {len(_held_now)} {-1 if (_subject25 := _either_int(None, 3)) is None else _subject25} {-1 if (_subject26 := _last_of(_list_of2(2, None))) is None else _subject26}')
_by_key: _MappingProxyType[str, str | None] = _map_constructor((_cast('_Pair[str, str | None]', _Pair('a', None)), _Pair('b', 'x')))
_from_a: str | None = _lookup(_by_key, 'a', 'f')
_from_b: str | None = _lookup(_by_key, 'b', None)
_from_c: str | None = _lookup(_by_key, 'c', 'f')


def _fn5(a: str | None, b: str | None, /) -> str | None:
    if a is None:
        return b
    else:
        return a


_first_of: _Pick[str] = _fn5
_picked1: str | None = _picked(_first_of, None, 'y')
_picked2: str | None = _picked(_first_of, 'z', None)
_picked3: str | None = _picked(_first_of, None, None)
_console.log(f"{'null' if (_part6 := _from_a) is None else _part6} {'null' if (_part7 := _from_b) is None else _part7} {'null' if (_part8 := _from_c) is None else _part8} {'null' if (_part9 := _picked1) is None else _part9} {'null' if (_part10 := _picked2) is None else _part10} {'null' if (_part11 := _picked3) is None else _part11}")
_console.log(f"{_name_held(_cast('_C5[Named]', _C5(None)))} {_name_held(_C5(Named('w')))} {_name_held(_C5(Named('v')))}")
_no_titled: Titled | None = _up_titled(None)
_titled: Titled | None = _up_titled(Crate())
_console.log(f"{-1 if (_subject27 := _cast('int | None', _up_formal(None))) is None else _subject27} {-1 if (_subject28 := _cast('int | None', _up_formal(2))) is None else _subject28} {-1 if (_subject29 := _cast('int | None', _up_nullable_formal(None))) is None else _subject29} {-1 if (_subject30 := _cast('int | None', _up_nullable_formal(3))) is None else _subject30} {_boolean_to_string(_no_titled is None)} {'-' if (_subject31 := None if _titled is None else _titled.title()) is None else _subject31}")
_slot: _Slot[int | None] = _IntSlot(1)
_next_int: int | None = 1 if _slot.value is None else None
_slot.value = _next_int
_slotted: int = -1 if (_subject32 := _slot.value) is None else _subject32
_set_seven(_slot)


def _fn6(s: str, /) -> str | None:
    if not s:
        return None
    else:
        return f'{s}!'


_shout: _Callable[[str], str | None] = _fn6
_i = 0
while _i < 200000:
    _shout = _same(_shout)
    _i = _int_add(_i, 1)
_console.log(f"{_slotted} {-1 if (_subject33 := _slot.value) is None else _subject33} {'null' if (_subject34 := _shout('a')) is None else _subject34} {'null' if (_subject35 := _shout('')) is None else _subject35}")
_nothing: _Sequence[str | None] = (None,)
_console.log('before')
_console.log(_cast('str', _first_non_null(_nothing)))
_console.log('after')
