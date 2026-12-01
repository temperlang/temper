from collections.abc import MutableSequence
from temper_core import (
    LoggingConsole,
    MissingKey,
    end_test,
    int_add,
    int_mul,
    list_builder_remove_last,
    list_filter,
    list_join,
    list_map,
    listed_reduce,
    listed_reduce_from,
    map_builder_remove,
    map_builder_set,
    mapped_for_each,
    mapped_has,
    mapped_to_list_with,
)
from temper_std.testing import Test
from unittest import TestCase


def _words() -> MutableSequence[str]:
    w: MutableSequence[str] = []
    i = 0
    while i < 3:
        w.append(f'w{i}')
        i = int_add(i, 1)
    return w


def _reduce_from_growing() -> int:
    g: MutableSequence[int] = list((1, 2))
    def fn(sum: int, n: int, /) -> int:
        if len(g) < 4:
            g.append(9)
        return int_add(int_mul(sum, 10), n)
    return listed_reduce_from(g, 0, fn)


def _map_shrinking() -> int:
    w = _words()
    def fn(s: str, /) -> str:
        if len(w) > 1:
            list_builder_remove_last(w)
        return s
    return len(list_map(w, fn))


def _reduce_shrinking() -> int:
    w = _words()
    def fn(all: str, s: str, /) -> str:
        if len(w) > 1:
            list_builder_remove_last(w)
        return all
    all2 = listed_reduce(w, fn)
    if not all2:
        return 0
    else:
        return 1


def _filter_growing() -> int:
    g: MutableSequence[int] = list((1, 2))
    def fn(n: int, /) -> bool:
        if len(g) < 4:
            g.append(9)
        return True
    return len(list_filter(g, fn))


def _join_growing() -> int:
    g: MutableSequence[int] = list((1, 2))
    def fn(n: int, /) -> str:
        if len(g) < 4:
            g.append(9)
        return str(n)
    joined = list_join(g, ',', fn)
    if not joined:
        return 0
    else:
        return 1


def _letters() -> dict[str, int]:
    m: dict[str, int] = {}
    map_builder_set(m, f'a{1}', 1)
    map_builder_set(m, f'b{2}', 2)
    map_builder_set(m, f'c{3}', 3)
    return m


def _for_each_removing() -> int:
    m = _letters()
    sum = 0
    def fn(k: str, v: int, /) -> None:
        nonlocal sum
        if mapped_has(m, 'c3'):
            try:
                map_builder_remove(m, 'c3')
            except MissingKey:
                pass
        sum = int_add(sum, v)
    mapped_for_each(m, fn)
    return sum


def _for_each_adding() -> int:
    m = _letters()
    count = 0
    def fn(k: str, v: int, /) -> None:
        nonlocal count
        count = int_add(count, 1)
        if len(m) < 30:
            map_builder_set(m, f'k{len(m)}', 1)
    mapped_for_each(m, fn)
    return count


def _to_list_with_removing() -> int:
    m = _letters()
    def fn(k: str, v: int, /) -> int:
        if mapped_has(m, 'c3'):
            try:
                map_builder_remove(m, 'c3')
            except MissingKey:
                pass
        return v
    return len(mapped_to_list_with(m, fn))


_console: LoggingConsole = LoggingConsole(__name__)


class TestCallbackWalks(TestCase):
    def test_walk_reduce_from_growing(self, /) -> None:
        'walk reduce from growing'
        test: Test = Test()
        with end_test(test):
            _console.log(f'reduceFrom growing {_reduce_from_growing()}')

    def test_walk_map_shrinking(self, /) -> None:
        'walk map shrinking'
        test: Test = Test()
        with end_test(test):
            _console.log(f'map shrinking {_map_shrinking()}')

    def test_walk_reduce_shrinking(self, /) -> None:
        'walk reduce shrinking'
        test: Test = Test()
        with end_test(test):
            _console.log(f'reduce shrinking {_reduce_shrinking()}')

    def test_walk_filter_growing(self, /) -> None:
        'walk filter growing'
        test: Test = Test()
        with end_test(test):
            _console.log(f'filter growing {_filter_growing()}')

    def test_walk_join_growing(self, /) -> None:
        'walk join growing'
        test: Test = Test()
        with end_test(test):
            _console.log(f'join growing {_join_growing()}')

    def test_walk_for_each_removing(self, /) -> None:
        'walk for each removing'
        test: Test = Test()
        with end_test(test):
            _console.log(f'forEach removing {_for_each_removing()}')

    def test_walk_for_each_adding(self, /) -> None:
        'walk for each adding'
        test: Test = Test()
        with end_test(test):
            _console.log(f'forEach adding {_for_each_adding()}')

    def test_walk_to_list_with_removing(self, /) -> None:
        'walk to list with removing'
        test: Test = Test()
        with end_test(test):
            _console.log(f'toListWith removing {_to_list_with_removing()}')
