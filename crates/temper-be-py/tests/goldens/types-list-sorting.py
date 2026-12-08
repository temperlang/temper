from collections.abc import (
    Callable as _Callable,
    MutableSequence as _MutableSequence,
    Sequence as _Sequence,
)
from temper_core import (
    LoggingConsole as _LoggingConsole,
    arith_int_mod as _arith_int_mod,
    float64_sign as _float64_sign,
    float64_to_int_unsafe as _float64_to_int_unsafe,
    float64_to_string as _float64_to_string,
    int64_mul as _int64_mul,
    int64_to_int32_unsafe as _int64_to_int32_unsafe,
    int_add as _int_add,
    int_div as _int_div,
    int_mul as _int_mul,
    int_sub as _int_sub,
    list_builder_add_all as _list_builder_add_all,
    list_builder_set as _list_builder_set,
    list_builder_sort as _list_builder_sort,
    list_get as _list_get,
    list_join as _list_join,
    listed_sorted as _listed_sorted,
)
from typing import Any as _Any, cast as _cast

__all__ = ()


class _Entry:
    __slots__ = ('_id', '_group')
    _id: int
    _group: int

    def __init__(self, /, id: int, group: int) -> None:
        self._id = id
        self._group = group

    @property
    def id(self, /) -> int:
        return self._id

    @property
    def group(self, /) -> int:
        return self._group

    def to_string(self, /) -> str:
        return f'{{ id: {self._id}, group: {self._group} }}'

    def __str__(self, /) -> str:
        return self.to_string()


def _munge_ints(ints: _Sequence[int], /) -> None:
    builder = list(ints)
    _list_builder_sort(_cast('list[_Any]', builder), lambda a, b: _int_sub(a, b))
    _console.log(_list_join(_listed_sorted(ints, lambda a, b: _int_sub(a, b)), ', ', lambda a: str(a)))
    _console.log(_list_join(builder, ', ', lambda a: str(a)))


def _munge_floats(floats: _Sequence[float], /) -> None:
    builder = list(floats)
    def compare_floats(a: float, b: float, /) -> int:
        return _float64_to_int_unsafe(_float64_sign(a - b))
    _list_builder_sort(_cast('list[_Any]', builder), compare_floats)
    _console.log(_list_join(_listed_sorted(floats, compare_floats), ', ', lambda a: _float64_to_string(a)))
    _console.log(_list_join(builder, ', ', lambda a: _float64_to_string(a)))


class _Item:
    __slots__ = ('_key', '_index')
    _key: int
    _index: int

    def __init__(self, /, key: int, index: int) -> None:
        self._key = key
        self._index = index

    @property
    def key(self, /) -> int:
        return self._key

    @property
    def index(self, /) -> int:
        return self._index


class _Random:
    __slots__ = ('_seed',)
    _seed: int

    def __init__(self, /, seed: int) -> None:
        self._seed = seed

    def next(self, limit: int, /) -> int:
        self._seed = _arith_int_mod(_int64_mul(self._seed, 16807), 2147483647)
        try:
            value = _arith_int_mod(self._seed, limit)
        except Exception:
            raise BaseException('panic')
        return _int64_to_int32_unsafe(value)

    @property
    def state(self, /) -> int:
        return self._seed


def _shape_key(name: str, n: int, i: int, random: _Random, /) -> int:
    t_11: int
    if name == 'descending_big':
        t_11 = n if i == _int_sub(n, 1) else _int_sub(_int_sub(n, 1), i)
    else:
        t_10: int
        if name == 'descending_rest':
            t_10 = _int_sub(_int_sub(n, 1), i) if i < _int_div(_int_mul(2, n), 3) else random.next(_int_add(n, 1))
        else:
            t_9: int
            if name == 'dups':
                t_9 = random.next(4)
            else:
                t_8: int
                if name == 'equal':
                    t_8 = 7
                else:
                    t_7: int
                    if name == 'nearly':
                        t_7 = 0 if n > 1 and i == _int_sub(n, 1) else _int_add(i, 1)
                    else:
                        t_6: int
                        if name == 'random':
                            t_6 = random.next(_int_add(n, 1))
                        else:
                            t_5: int
                            if name == 'reversed':
                                t_5 = _int_sub(_int_sub(n, 1), i)
                            else:
                                t_4: int
                                if name == 'reversed_dups':
                                    t_4 = _int_div(_int_sub(_int_sub(n, 1), i), 3)
                                else:
                                    t_3: int
                                    if name == 'sawtooth':
                                        t_3 = _arith_int_mod(_int_add(i, 1), 5)
                                    else:
                                        t_2: int
                                        if name == 'sorted':
                                            t_2 = _int_add(i, 1)
                                        else:
                                            t_1: int
                                            if name == 'sorted_tail':
                                                t_1 = random.next(_int_add(n, 1)) if i >= _int_sub(n, 3) else _int_add(i, 1)
                                            else:
                                                t_0: int
                                                if name == 'swapped':
                                                    t_0 = _int_add(i, 2) if i == _int_sub(_int_div(n, 2), 1) else i if i == _int_div(n, 2) and i > 0 else _int_add(i, 1)
                                                else:
                                                    raise BaseException('panic')
                                                t_1 = t_0
                                            t_2 = t_1
                                        t_3 = t_2
                                    t_4 = t_3
                                t_5 = t_4
                            t_6 = t_5
                        t_7 = t_6
                    t_8 = t_7
                t_9 = t_8
            t_10 = t_9
        t_11 = t_10
    key = t_11
    return key


def _shape_items(name: str, n: int, random: _Random, /) -> _Sequence[_Item]:
    items: _MutableSequence[_Item] = []
    i = 0
    while i < n:
        items.append(_Item(_shape_key(name, n, i, random), i))
        i = _int_add(i, 1)
    return tuple(items)


def _reference(items: _Sequence[_Item], /) -> _Sequence[_Item]:
    most = 0
    length = len(items)
    i = 0
    while i < length:
        item = _list_get(items, i)
        i = _int_add(i, 1)
        most = max(most, item.key)
    starts: _MutableSequence[int] = []
    k = 0
    while k <= _int_add(most, 1):
        starts.append(0)
        k = _int_add(k, 1)
    length = len(items)
    i = 0
    while i < length:
        item = _list_get(items, i)
        i = _int_add(i, 1)
        _list_builder_set(starts, _int_add(item.key, 1), _int_add(_list_get(starts, _int_add(item.key, 1)), 1))
    k = 1
    while k <= _int_add(most, 1):
        _list_builder_set(starts, k, _int_add(_list_get(starts, k), _list_get(starts, _int_sub(k, 1))))
        k = _int_add(k, 1)
    out = list(items)
    length = len(items)
    i = 0
    while i < length:
        item = _list_get(items, i)
        i = _int_add(i, 1)
        _list_builder_set(out, _list_get(starts, item.key), item)
        _list_builder_set(starts, item.key, _int_add(_list_get(starts, item.key), 1))
    return tuple(out)


def _same_order(got: _Sequence[_Item], want: _Sequence[_Item], /) -> bool:
    if len(got) != len(want):
        return False
    i = 0
    while i < len(want):
        if _list_get(got, i).index != _list_get(want, i).index:
            return False
        i = _int_add(i, 1)
    return True


def _check_sorts(what: str, items: _Sequence[_Item], compare: _Callable[[_Item, _Item], int], /) -> bool:
    want = _reference(items)
    builder = list(items)
    ok = True
    if not _same_order(_listed_sorted(items, compare), want):
        _console.log(f'{what}: List sorted differs')
        ok = False
    if not _same_order(_listed_sorted(builder, compare), want):
        _console.log(f'{what}: ListBuilder sorted differs')
        ok = False
    if not _same_order(builder, items):
        _console.log(f'{what}: sorted changed its input')
        ok = False
    _list_builder_sort(_cast('list[_Any]', builder), compare)
    if not _same_order(builder, want):
        _console.log(f'{what}: ListBuilder sort differs')
        ok = False
    return ok


def _by_sign(label: str, compare: _Callable[[_Item, _Item], int], /) -> None:
    ok = True
    length = len(_shape_names)
    i = 0
    while i < length:
        name = _list_get(_shape_names, i)
        i = _int_add(i, 1)
        list_ = (2, 13, 100, 1000)
        length2 = len(list_)
        i2 = 0
        while i2 < length2:
            n = _list_get(list_, i2)
            i2 = _int_add(i2, 1)
            if not _check_sorts(f'{name} {n} by {label}', _shape_items(name, n, _random), compare):
                ok = False
    if ok:
        _console.log(f'by {label} ok')


def _millions_apart(a: _Item, b: _Item, /) -> int:
    return _int_mul(_int_sub(a.key, b.key), 1000000)


_console: _LoggingConsole = _LoggingConsole(__name__)
_entries: _MutableSequence[_Entry] = list((_Entry(0, 0), _Entry(1, 1), _Entry(2, 2), _Entry(3, 0), _Entry(4, 1), _Entry(5, 2), _Entry(6, 0), _Entry(7, 1), _Entry(8, 2)))
_sorted_entries: _Sequence[_Entry] = _listed_sorted(_entries, lambda a, b: _int_sub(a.group, b.group))
_console.log(_list_join(_sorted_entries, '\n', lambda a: a.to_string()))
_console.log(_list_get(_entries, 1).to_string())
_list_builder_sort(_cast('list[_Any]', _entries), lambda a, b: _int_sub(a.group, b.group))
_console.log(_list_join(_entries, '\n', lambda a: a.to_string()))
_munge_ints((2, 1))
_munge_floats((3.4, 1.2))
_first: _Random = _Random(1172)
_first_values: _MutableSequence[int] = []
_i = 0
while _i < 5:
    _first_values.append(_first.next(1000))
    _i = _int_add(_i, 1)
_console.log(f"prng {_list_join(_first_values, ', ', lambda a: str(a))}")
_shape_names: _Sequence[str] = ('descending_big', 'descending_rest', 'dups', 'equal', 'nearly', 'random', 'reversed', 'reversed_dups', 'sawtooth', 'sorted', 'sorted_tail', 'swapped')
_sizes: _MutableSequence[int] = []
_n = 0
while _n <= 40:
    _sizes.append(_n)
    _n = _int_add(_n, 1)
_list_builder_add_all(_sizes, (63, 64, 65, 100, 257, 1000, 3001))
_random: _Random = _Random(1172)
_length = len(_shape_names)
_i2 = 0
while _i2 < _length:
    _name = _list_get(_shape_names, _i2)
    _i2 = _int_add(_i2, 1)
    _passed = 0
    _list = tuple(_sizes)
    _length2 = len(_list)
    _i3 = 0
    while _i3 < _length2:
        _n2 = _list_get(_list, _i3)
        _i3 = _int_add(_i3, 1)
        _ok = _check_sorts(f'{_name} {_n2}', _shape_items(_name, _n2, _random), lambda a, b: _int_sub(a.key, b.key))
        if _ok:
            _passed = _int_add(_passed, 1)
    _console.log(f'{_name}: {_passed} sizes ok')
_by_sign('Int difference * 1', lambda a, b: _int_sub(a.key, b.key))
_by_sign('Int difference * 1000000', _millions_apart)
_by_sign('Float64 difference * 0.25', lambda a, b: _float64_to_int_unsafe(_float64_sign((float(a.key) - float(b.key)) * 0.25)))
_console.log(f'prng ends at {str(_random.state)}')
