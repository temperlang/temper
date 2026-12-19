from abc import ABCMeta, abstractmethod
from collections import deque
from collections.abc import Callable, MutableSequence, Sequence
from concurrent.futures import Future
from temper_core import (
    BrokenGenerator,
    CoreError,
    LoggingConsole,
    adapt_generator_factory,
    arith_int_mod,
    cast_by_type,
    deque_remove_first,
    end_test,
    int_add,
    int_div,
    list_builder_add,
    list_builder_remove_last,
    list_builder_set,
    list_get,
    list_map,
    listed_reduce,
    string_get,
    string_to_int32,
)
from temper_std.regex import CodePoints, Regex
from temper_std.testing import Test
from typing import Any, Generator, cast
from unittest import TestCase


class _Problem(Exception, metaclass=ABCMeta):
    __slots__ = ()

    @property
    @abstractmethod
    def message(self, /) -> str:
        ...

    def __str__(self, /) -> str:
        return self.message


class _Oops(_Problem):
    __slots__ = ()

    @property
    def message(self, /) -> str:
        return 'oops'


def _at(i: int, /) -> int:
    if i == 99:
        raise _Oops()
    return i


def _built() -> MutableSequence[int]:
    lb: MutableSequence[int] = []
    lb.append(1)
    return lb


def _read(ls: Sequence[int], i: int, /) -> int:
    return list_get(ls, _at(i))


def _write(lb: MutableSequence[int], i: int, /) -> int:
    list_builder_set(lb, _at(i), 3)
    return len(lb)


def _insert(lb: MutableSequence[int], i: int, /) -> int:
    list_builder_add(lb, 2, _at(i))
    return len(lb)


def _remove_last(lb: MutableSequence[int], i: int, /) -> int:
    _at(i)
    return list_builder_remove_last(lb)


def _remove_first(d: deque[int], i: int, /) -> int:
    _at(i)
    return deque_remove_first(d)


def _sum(ls: Sequence[int], i: int, /) -> int:
    _at(i)
    def fn(a: int, b: int, /) -> int:
        return int_add(a, b)
    return listed_reduce(ls, fn)


def _code_at(s: str, i: int, /) -> int:
    _at(i)
    return string_get(s, len(s))


def _replaced(i: int, /) -> str:
    _at(i)
    return Regex(CodePoints('b')).replace('abc', lambda match: list_get(('x',), i))


def _divided(n: int, /) -> int:
    _at(n)
    return int_div(10, n)


def _remainder(n: int, /) -> int:
    _at(n)
    return arith_int_mod(10, n)


class _Shape(metaclass=ABCMeta):
    __slots__ = ()


class _Square(_Shape):
    __slots__ = ('_side',)
    _side: int

    def __init__(self, /, side: int) -> None:
        self._side = side

    @property
    def side(self, /) -> int:
        return self._side


class _Circle(_Shape):
    __slots__ = ()


def _generated(make: Callable[[], Generator[Any, Any, None]], /) -> Generator[Any, Any, None]:
    return make()


_console: LoggingConsole = LoggingConsole(__name__)


class TestHostErrors(TestCase):
    def test_list_read(self, /) -> None:
        'list read'
        test: Test = Test()
        with end_test(test):
            try:
                r = _read((1, 2), 5)
            except _Oops:
                r = -1
            test.assert_(r != -1, lambda: 'caught')

    def test_list_read_at_the_end(self, /) -> None:
        'list read at the end'
        test: Test = Test()
        with end_test(test):
            ls = (1, 2)
            try:
                r = _read(ls, len(ls))
            except _Oops:
                r = -1
            test.assert_(r != -1, lambda: 'caught')

    def test_negative_index(self, /) -> None:
        'negative index'
        test: Test = Test()
        with end_test(test):
            try:
                r = _read(_built(), -1)
            except _Oops:
                r = -1
            test.assert_(r != -1, lambda: 'caught')

    def test_set(self, /) -> None:
        'set'
        test: Test = Test()
        with end_test(test):
            try:
                r = _write(_built(), 5)
            except _Oops:
                r = -1
            test.assert_(r != -1, lambda: 'caught')

    def test_set_at_the_end(self, /) -> None:
        'set at the end'
        test: Test = Test()
        with end_test(test):
            lb = _built()
            try:
                r = _write(lb, len(lb))
            except _Oops:
                r = -1
            test.assert_(r != -1, lambda: 'caught')

    def test_insert(self, /) -> None:
        'insert'
        test: Test = Test()
        with end_test(test):
            try:
                r = _insert(_built(), 5)
            except _Oops:
                r = -1
            test.assert_(r != -1, lambda: 'caught')

    def test_insert_past_the_end(self, /) -> None:
        'insert past the end'
        test: Test = Test()
        with end_test(test):
            lb = _built()
            try:
                r = _insert(lb, int_add(len(lb), 1))
            except _Oops:
                r = -1
            test.assert_(r != -1, lambda: 'caught')

    def test_insert_at_the_end_appends(self, /) -> None:
        'insert at the end appends'
        test: Test = Test()
        with end_test(test):
            lb = _built()
            try:
                n = _insert(lb, len(lb))
            except _Oops:
                n = -1
            test.assert_(n == 2 and list_get(lb, 1) == 2, lambda: "didn't append")

    def test_remove_last(self, /) -> None:
        'remove last'
        test: Test = Test()
        with end_test(test):
            try:
                r = _remove_last([], 0)
            except _Oops:
                r = -1
            test.assert_(r != -1, lambda: 'caught')

    def test_remove_first(self, /) -> None:
        'remove first'
        test: Test = Test()
        with end_test(test):
            try:
                r = _remove_first(cast('deque[int]', deque()), 0)
            except _Oops:
                r = -1
            test.assert_(r != -1, lambda: 'caught')

    def test_reduce(self, /) -> None:
        'reduce'
        test: Test = Test()
        with end_test(test):
            try:
                r = _sum((), 0)
            except _Oops:
                r = -1
            test.assert_(r != -1, lambda: 'caught')

    def test_string_read(self, /) -> None:
        'string read'
        test: Test = Test()
        with end_test(test):
            try:
                r = _code_at('ab', 0)
            except _Oops:
                r = -1
            test.assert_(r != -1, lambda: 'caught')

    def test_replace_callback(self, /) -> None:
        'replace callback'
        test: Test = Test()
        with end_test(test):
            try:
                r = _replaced(3)
            except _Oops:
                r = ''
            test.assert_(r != '', lambda: 'caught')

    def test_division_by_zero(self, /) -> None:
        'division by zero'
        test: Test = Test()
        with end_test(test):
            try:
                r = _divided(0)
            except _Oops:
                r = -1
            test.assert_(r != -1, lambda: 'caught')

    def test_division_by_zero_in_a_generic_call(self, /) -> None:
        'division by zero in a generic call'
        test: Test = Test()
        with end_test(test):
            try:
                d = list_map(('0',), lambda t: _divided(string_to_int32(t)))
            except (_Problem, CoreError):
                d = (-1,)
            test.assert_(list_get(d, 0) != -1, lambda: 'caught')

    def test_remainder_by_zero(self, /) -> None:
        'remainder by zero'
        test: Test = Test()
        with end_test(test):
            try:
                r = _remainder(0)
            except _Oops as e:
                _console.log(f'caught {str(e)}')
                r = -1
            test.assert_(r != -1, lambda: 'caught')

    def test_failed_cast(self, /) -> None:
        'failed cast'
        test: Test = Test()
        with end_test(test):
            shapes = (_Square(2), _Circle())
            try:
                side = cast_by_type(list_get(shapes, 1), _Square).side
                total = int_add(string_to_int32('2'), _at(side))
            except (CoreError, _Problem) as e:
                _console.log(f'caught {str(e)}')
                total = -1
            test.assert_(total != -1, lambda: 'caught')

    def test_generator_step(self, /) -> None:
        'generator step'
        test: Test = Test()
        with end_test(test):
            @adapt_generator_factory
            def fn(do_await: Callable[[Future[Any]], Any], /) -> Generator[Any, Any, None]:
                try:
                    ls = (1,)
                    try:
                        yield list_get(ls, 0)
                        yield list_get(ls, 5)
                        raise _Oops()
                    except _Oops:
                        yield -1
                    raise _Oops()
                except _Oops as caught:
                    raise BrokenGenerator() from caught
            out_of_bounds = _generated(fn)
            try:
                next(map(lambda v: (v,), out_of_bounds), None)
            except BrokenGenerator:
                pass
            r: tuple[int] | None | None
            try:
                r = next(map(lambda v: (v,), out_of_bounds), None)
            except BrokenGenerator as e:
                _console.log(f'caught {str(e)}')
                r = None
            test.assert_(r is not None, lambda: 'caught')
