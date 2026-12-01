from collections.abc import MutableSequence
from temper_core import (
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


def _letters() -> dict[str, int]:
    m: dict[str, int] = {}
    map_builder_set(m, f'a{1}', 1)
    map_builder_set(m, f'b{2}', 2)
    map_builder_set(m, f'c{3}', 3)
    return m


class TestCallbackWalks(TestCase):
    def test_reduce_from_growing(self, /) -> None:
        'reduce from growing'
        test: Test = Test()
        with end_test(test):
            g: MutableSequence[int] = list((1, 2))
            def fn(sum: int, n: int, /) -> int:
                if len(g) < 4:
                    g.append(9)
                return int_add(int_mul(sum, 10), n)
            v = listed_reduce_from(g, 0, fn)
            test.assert_(v == 12, lambda: f'saw {v}')

    def test_map_shrinking(self, /) -> None:
        'map shrinking'
        test: Test = Test()
        with end_test(test):
            w = _words()
            def fn(s: str, /) -> str:
                if len(w) > 1:
                    list_builder_remove_last(w)
                return s
            v = len(list_map(w, fn))
            test.assert_(v == 3, lambda: f'saw {v}')

    def test_reduce_shrinking(self, /) -> None:
        'reduce shrinking'
        test: Test = Test()
        with end_test(test):
            w = _words()
            def fn(all: str, s: str, /) -> str:
                if len(w) > 1:
                    list_builder_remove_last(w)
                return all
            all2 = listed_reduce(w, fn)
            v = 0 if not all2 else 1
            test.assert_(v == 1, lambda: f'saw {v}')

    def test_filter_growing(self, /) -> None:
        'filter growing'
        test: Test = Test()
        with end_test(test):
            g: MutableSequence[int] = list((1, 2))
            def fn(n: int, /) -> bool:
                if len(g) < 4:
                    g.append(9)
                return True
            v = len(list_filter(g, fn))
            test.assert_(v == 2, lambda: f'saw {v}')

    def test_join_growing(self, /) -> None:
        'join growing'
        test: Test = Test()
        with end_test(test):
            g: MutableSequence[int] = list((1, 2))
            def fn(n: int, /) -> str:
                if len(g) < 4:
                    g.append(9)
                return str(n)
            joined = list_join(g, ',', fn)
            v = 0 if not joined else 1
            test.assert_(v == 1, lambda: f'saw {v}')

    def test_for_each_removing(self, /) -> None:
        'for each removing'
        test: Test = Test()
        with end_test(test):
            m = _letters()
            v = 0
            def fn(k: str, n: int, /) -> None:
                nonlocal v
                if mapped_has(m, 'c3'):
                    map_builder_remove(m, 'c3')
                v = int_add(v, n)
            mapped_for_each(m, fn)
            test.assert_(v == 6, lambda: f'saw {v}')

    def test_for_each_adding(self, /) -> None:
        'for each adding'
        test: Test = Test()
        with end_test(test):
            m = _letters()
            v = 0
            def fn(k: str, n: int, /) -> None:
                nonlocal v
                v = int_add(v, 1)
                if len(m) < 30:
                    map_builder_set(m, f'k{len(m)}', 1)
            mapped_for_each(m, fn)
            test.assert_(v == 3, lambda: f'saw {v}')

    def test_to_list_with_removing(self, /) -> None:
        'to list with removing'
        test: Test = Test()
        with end_test(test):
            m = _letters()
            def fn(k: str, n: int, /) -> int:
                if mapped_has(m, 'c3'):
                    map_builder_remove(m, 'c3')
                return n
            v = len(mapped_to_list_with(m, fn))
            test.assert_(v == 3, lambda: f'saw {v}')
