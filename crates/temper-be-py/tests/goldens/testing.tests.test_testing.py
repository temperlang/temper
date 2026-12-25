from temper_core import int_add
from temper_std.testing import Test
from testing.testing import _stepped, twice
from unittest import TestCase

_runs: int = 0
_base: int = 10


class TestTesting(TestCase):
    def test_twice_works(self, /) -> None:
        'twice works'
        global _runs
        test: Test = Test()
        try:
            x = twice(2)
            _runs = int_add(int_add(_runs, x), _base)
        finally:
            test.soft_fail_to_hard()

    def test_names_punctuation_quotes_and_ünïcode(self, /) -> None:
        "names: punctuation, 'quotes', and ünïcode"
        global _runs
        t: Test = Test()
        try:
            twice(_runs)
            step = twice
            _runs = _stepped(step, _runs)
        finally:
            t.soft_fail_to_hard()

    def test_locals_a_test_assigns(self, /) -> None:
        'locals a test assigns'
        global _runs
        test: Test = Test()
        try:
            n = 0
            i = 0
            while i < 3:
                n = int_add(n, twice(i))
                i = int_add(i, 1)
            def spread(a: str, k: int, b: str, /) -> str:
                return a + str(k) + b
            if spread('(', 1, ')') == '(1)':
                _runs = n
        finally:
            test.soft_fail_to_hard()
