from abc import ABCMeta
from collections.abc import Sequence
from temper_core import (
    Pair,
    arith_int_mod,
    cast_by_type,
    cast_none,
    date_of,
    end_test,
    int_add,
    int_div,
    list_get,
    map_builder_remove,
    map_constructor,
    mapped_get,
    string_from_code_point,
    string_from_code_points,
)
from temper_std.testing import Test
from unittest import TestCase


def _at(ls: Sequence[int], i: int, /) -> int:
    return list_get(ls, i)


class _Shape(metaclass=ABCMeta):
    __slots__ = ()


class _Square(_Shape):
    __slots__ = ()


class _Circle(_Shape):
    __slots__ = ()


def _divide(a: int, b: int, /) -> int:
    return int_div(a, b)


def _remainder(a: int, b: int, /) -> int:
    return arith_int_mod(a, b)


def _squared(s: _Shape, /) -> _Square:
    return cast_by_type(s, _Square)


def _code_point(n: int, /) -> int:
    return n


class TestTestAssertPanics(TestCase):
    def test_passes_before(self, /) -> None:
        'passes before'
        test: Test = Test()
        with end_test(test):
            actual = _at((1, 2), 1)
            expected = 2
            test.assert_(actual == expected, lambda: f'expected at([1, 2], 1) == ({expected}) not ({actual})')

    def test_passes_when_the_block_panics(self, /) -> None:
        'passes when the block panics'
        test: Test = Test()
        with end_test(test):
            def fn() -> None:
                _at((1, 2), 5)
            test.assert_panics(fn)
            def fn2() -> None:
                raise BaseException('panic')
            test.assert_panics(fn2)

    def test_passes_when_division_by_zero_or_a_cast_panics(self, /) -> None:
        'passes when division by zero or a cast panics'
        test: Test = Test()
        with end_test(test):
            def fn() -> None:
                _divide(1, 0)
            test.assert_panics(fn)
            def fn2() -> None:
                _remainder(1, 0)
            test.assert_panics(fn2)
            def fn3() -> None:
                _squared(_Circle())
            test.assert_panics(fn3)
            _squared(_Square())
            actual = _divide(-7, 2)
            expected = -3
            test.assert_(actual == expected, lambda: f'expected divide(-7, 2) == ({expected}) not ({actual})')

    def test_passes_when_builtins_bugs_panic(self, /) -> None:
        "passes when builtins' bugs panic"
        test: Test = Test()
        with end_test(test):
            def fn() -> None:
                string_from_code_point(_code_point(1114112))
            test.assert_panics(fn)
            def fn2() -> None:
                string_from_code_points((65, _code_point(55296)))
            test.assert_panics(fn2)
            def fn3() -> None:
                [''].append(string_from_code_point(_code_point(-1)))
            test.assert_panics(fn3)
            m = map_constructor((Pair('a', 1),))
            def fn4() -> None:
                mapped_get(m, 'b')
            test.assert_panics(fn4)
            mb: dict[str, int] = {}
            def fn5() -> None:
                map_builder_remove(mb, 'b')
            test.assert_panics(fn5)
            nothing: str | None = None
            def fn6() -> None:
                cast_none(nothing)
            test.assert_panics(fn6)
            def fn7() -> None:
                date_of(2023, 2, 30)
            test.assert_panics(fn7)
            actual = mapped_get(m, 'a')
            expected = 1
            test.assert_(actual == expected, lambda: f'expected m["a"] == ({expected}) not ({actual})')
            actual2 = m.get('b', 7)
            expected2 = 7
            test.assert_(actual2 == expected2, lambda: f'expected m.getOr("b", 7) == ({expected2}) not ({actual2})')
            actual3 = string_from_code_point(_code_point(65))
            expected3 = 'A'
            test.assert_(actual3 == expected3, lambda: f'expected String.fromCodePoint(codePoint(0x41)) == ({expected3}) not ({actual3})')

    def test_fails_when_the_block_returns(self, /) -> None:
        'fails when the block returns'
        test: Test = Test()
        with end_test(test):
            def fn() -> None:
                _at((1, 2), 0)
            test.assert_panics(fn)

    def test_fails_with_its_message(self, /) -> None:
        'fails with its message'
        test: Test = Test()
        with end_test(test):
            def fn() -> None:
                _at((1, 2), 1)
            test.assert_panics(fn, 'reading index 1 panics')

    def test_goes_on_after_failing(self, /) -> None:
        'goes on after failing'
        test: Test = Test()
        with end_test(test):
            def fn() -> None:
                _at((1, 2), 0)
            test.assert_panics(fn)
            test.assert_(False, lambda: 'went on')

    def test_nests(self, /) -> None:
        'nests'
        test: Test = Test()
        with end_test(test):
            def fn() -> None:
                def fn2() -> None:
                    raise BaseException('panic')
                test.assert_panics(fn2)
                def fn3() -> None:
                    _at((1, 2), 0)
                test.assert_panics(fn3, 'inner returns')
                raise BaseException('panic')
            test.assert_panics(fn)

    def test_keeps_what_the_block_changed(self, /) -> None:
        'keeps what the block changed'
        test: Test = Test()
        with end_test(test):
            n = 0
            def fn() -> None:
                nonlocal n
                n = int_add(n, 1)
                raise BaseException('panic')
            test.assert_panics(fn)
            test.assert_(n == 1, lambda: 'lost the change')

    def test_fails_on_a_panic_after_the_block(self, /) -> None:
        'fails on a panic after the block'
        test: Test = Test()
        with end_test(test):
            def fn() -> None:
                raise BaseException('panic')
            test.assert_panics(fn)
            _at((1, 2), 7)

    def test_ends_on_a_fail_in_the_block(self, /) -> None:
        'ends on a fail in the block'
        test: Test = Test()
        with end_test(test):
            def fn() -> None:
                test.fail('failed inside')
            test.assert_panics(fn)
            test.fail('swallowed')

    def test_passes_after(self, /) -> None:
        'passes after'
        test: Test = Test()
        with end_test(test):
            actual = _at((1, 2), 0)
            expected = 1
            test.assert_(actual == expected, lambda: f'expected at([1, 2], 0) == ({expected}) not ({actual})')
