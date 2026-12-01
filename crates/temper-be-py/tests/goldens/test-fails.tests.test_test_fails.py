from temper_core import end_test, int_add
from temper_std.testing import Test
from unittest import TestCase


def _find(key: str, /) -> int | None:
    if key == 'one':
        return 1
    else:
        return None


class TestTestFails(TestCase):
    def test_passes_before(self, /) -> None:
        'passes before'
        test: Test = Test()
        with end_test(test):
            actual: int | None = _find('one')
            expected = 1
            test.assert_(actual == expected, lambda: f"expected find(\"one\") == ({expected}) not ({'null' if actual is None else str(actual)})")

    def test_fails_on_purpose(self, /) -> None:
        'fails on purpose'
        test: Test = Test()
        with end_test(test):
            test.fail('failed on purpose')

    def test_narrows_after_fail(self, /) -> None:
        'narrows after fail'
        test: Test = Test()
        with end_test(test):
            n: int | None = _find('one')
            if n is None:
                test.fail('one not found')
            actual = int_add(n, 1)
            expected = 2
            test.assert_(actual == expected, lambda: f'expected n + 1 == ({expected}) not ({actual})')

    def test_fails_before_narrowing(self, /) -> None:
        'fails before narrowing'
        test: Test = Test()
        with end_test(test):
            n: int | None = _find('two')
            if n is None:
                test.fail('two not found')
            test.assert_(int_add(n, 1) == 3, lambda: 'went on')

    def test_collects_soft_failures(self, /) -> None:
        'collects soft failures'
        test: Test = Test()
        with end_test(test):
            test.assert_(int_add(1, 1) == 3, lambda: 'first')
            test.assert_(True, lambda: 'not shown')
            test.assert_(int_add(2, 2) == 5, lambda: 'second')

    def test_fails_hard_after_soft_failures(self, /) -> None:
        'fails hard after soft failures'
        test: Test = Test()
        with end_test(test):
            test.assert_(False, lambda: 'soft before')
            test.fail('then hard')

    def test_fails_a_hard_assertion(self, /) -> None:
        'fails a hard assertion'
        test: Test = Test()
        with end_test(test):
            test.assert_hard(int_add(1, 1) == 3, lambda: 'hard assertion')
            test.fail('swallowed')

    def test_hardens_soft_failures(self, /) -> None:
        'hardens soft failures'
        test: Test = Test()
        with end_test(test):
            test.assert_(False, lambda: 'soft only')
            test.soft_fail_to_hard()
            test.fail('swallowed')

    def test_passes_after(self, /) -> None:
        'passes after'
        test: Test = Test()
        with end_test(test):
            actual: int | None = _find('one')
            expected = 1
            test.assert_(actual == expected, lambda: f"expected find(\"one\") == ({expected}) not ({'null' if actual is None else str(actual)})")
