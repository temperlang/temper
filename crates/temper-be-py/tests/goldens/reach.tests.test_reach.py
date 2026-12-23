import reach.reach as _m_reach_reach
from abc import ABCMeta, abstractmethod
from collections.abc import Callable, Sequence
from reach.reach import _base, _checked, shown
from temper_core import int_add, int_mul, list_get
from temper_std.testing import Test
from unittest import TestCase


class _TestShape(metaclass=ABCMeta):
    __slots__ = ()

    @abstractmethod
    def area(self, /) -> int:
        ...


class _TestSquare(_TestShape):
    __slots__ = ('_side',)
    _side: int

    def __init__(self, /, side: int) -> None:
        self._side = side

    @property
    def side(self, /) -> int:
        return self._side

    def area(self, /) -> int:
        return int_mul(self._side, self._side)


def _for_tests(n: int, /) -> int:
    return int_mul(n, _test_factor)


def _add_area(shape: _TestShape, /) -> None:
    global _test_count
    _test_count = int_add(_test_count, shape.area())


class _TestPair:
    __slots__ = ('_n', '_twice')
    _n: int
    _twice: int

    def __init__(self, /, n: int, twice: int | None = None) -> None:
        if twice is None:
            twice = int_mul(n, 2)
        self._n = n
        self._twice = twice

    @property
    def n(self, /) -> int:
        return self._n

    @property
    def twice(self, /) -> int:
        return self._twice


_test_factor: int = int_mul(_base, 2)
_test_count: int = 0
_test_pairs: Sequence[_TestPair] = (_TestPair(1, 2), _TestPair(3))
_test_pair_groups: Sequence[Sequence[_TestPair]] = (_test_pairs, (_TestPair(-4, -8),))


class TestReach(TestCase):
    def test_test_parts(self, /) -> None:
        'test parts'
        global _test_count
        test: Test = Test()
        try:
            shape = _TestSquare(_for_tests(2))
            _add_area(shape)
            _test_count = int_add(_test_count, shape.area())
            actual = _test_count
            expected = 32
            test.assert_(actual == expected, lambda: f'expected testCount == ({expected}) not ({actual})')
            actual2 = _checked
            expected2 = 3
            test.assert_(actual2 == expected2, lambda: f'expected checked == ({expected2}) not ({actual2})')
            actual3 = _m_reach_reach._shown_count
            expected3 = 2
            test.assert_(actual3 == expected3, lambda: f'expected shownCount == ({expected3}) not ({actual3})')
            _m_reach_reach._shown_count = 0
            shown(0)
            actual4 = _m_reach_reach._shown_count
            expected4 = 1
            test.assert_(actual4 == expected4, lambda: f'expected shownCount == ({expected4}) not ({actual4})')
            pairs = 0
            length = len(_test_pair_groups)
            i = 0
            while i < length:
                group = list_get(_test_pair_groups, i)
                i = int_add(i, 1)
                length2 = len(group)
                i2 = 0
                while i2 < length2:
                    pair = list_get(group, i2)
                    i2 = int_add(i2, 1)
                    actual5 = pair.twice
                    expected5 = int_mul(pair.n, 2)
                    t_0 = actual5 == expected5
                    def make_fn5(actual5: int, expected5: int, /) -> Callable[[], str]:
                        return lambda: f'expected pair.twice == ({expected5}) not ({actual5})'
                    test.assert_(t_0, make_fn5(actual5, expected5))
                    pairs = int_add(pairs, 1)
            actual6 = pairs
            expected6 = 3
            test.assert_(actual6 == expected6, lambda: f'expected pairs == ({expected6}) not ({actual6})')
        finally:
            test.soft_fail_to_hard()
