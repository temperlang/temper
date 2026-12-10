from collections.abc import Callable, Sequence
from concurrent.futures import Future
from host_error_tests.host_error_tests import (
    Oops,
    OopsError,
    host_fails,
    host_fails_test,
)
from temper_core import (
    BrokenGenerator,
    CoreError,
    LoggingConsole,
    ParseError,
    adapt_generator_factory,
    boolean_to_string,
    end_test,
    error_cause,
    int_add,
    list_get,
    list_join,
    list_map,
    string_to_int32,
)
from temper_std.testing import Test
from typing import Any, Generator
from unittest import TestCase


def _specific(f: Callable[[], int], /) -> int:
    try:
        return f()
    except Oops:
        return -1


def _parsed(text: str, /) -> int:
    n = string_to_int32(text)
    try:
        h = host_fails(1)
    except Oops as failure:
        raise BaseException('panic') from failure
    return int_add(n, h)


def _checked(n: int, /) -> int:
    if n > 1:
        raise Oops()
    return n


def _counted(texts: Sequence[str], /) -> str:
    try:
        counts = list_map(texts, lambda t: _checked(string_to_int32(t)))
    except (OopsError, CoreError):
        counts = ()
    return f"[{list_join(counts, ',', lambda n: str(n))}]"


def _generated(make: Callable[[], Generator[Any, Any, None]], /) -> Generator[Any, Any, None]:
    return make()


def _steps(host: bool, /) -> Generator[Any, Any, None]:
    @adapt_generator_factory
    def fn(do_await: Callable[[Future[Any]], Any], /) -> Generator[Any, Any, None]:
        try:
            try:
                yield 0
                if host:
                    host_fails(1)
            except Oops:
                yield -1
            raise Oops()
        except Oops as caught:
            raise BrokenGenerator() from caught
    return _generated(fn)


def _stepped(g: Generator[Any, Any, None], /) -> str:
    try:
        next(map(lambda v: (v,), g), None)
    except BrokenGenerator:
        pass
    failed = False
    caught: BrokenGenerator | None = None
    try:
        next(g, None)
    except BrokenGenerator as failure:
        caught = failure
        failed = True
    if failed:
        assert caught is not None
        e = caught
        t_0 = str(e)
        it: Exception | None = error_cause(e)
        return f'{t_0}, caused by an Oops: {boolean_to_string(it is not None and isinstance(it, Oops))}'
    return 'no error'


_console: LoggingConsole = LoggingConsole(__name__)


class TestHostErrorTests(TestCase):
    def test_host_errors_are_panics(self, /) -> None:
        'host errors are panics'
        test: Test = Test()
        with end_test(test):
            def fn() -> None:
                try:
                    r = host_fails(1)
                except Oops:
                    r = -1
                test.assert_(r != -1, lambda: 'expected r != -1')
            test.assert_panics(fn, 'host error 1')
            def fn3() -> None:
                try:
                    r = host_fails(2)
                except Oops:
                    r = -1
                test.assert_(r != -1, lambda: 'expected r != -1')
            test.assert_panics(fn3, 'host error 2')
            def fn5() -> None:
                try:
                    r = host_fails(3)
                except Oops:
                    r = -1
                test.assert_(r != -1, lambda: 'expected r != -1')
            test.assert_panics(fn5, 'host error 3')

    def test_host_test_failure_is_no_panic(self, /) -> None:
        'host test failure is no panic'
        test: Test = Test()
        with end_test(test):
            def fn() -> None:
                host_fails_test()
            test.assert_panics(fn)

    def test_declared_type_handler(self, /) -> None:
        'declared type handler'
        test: Test = Test()
        with end_test(test):
            h = _specific(lambda: host_fails(1))
            test.assert_(h != -1, lambda: 'caught')

    def test_parse_error_handler(self, /) -> None:
        'parse error handler'
        test: Test = Test()
        with end_test(test):
            try:
                v = _parsed('1')
            except ParseError:
                v = -1
            test.assert_(v != -1, lambda: 'caught')

    def test_several_libraries_handler(self, /) -> None:
        'several libraries handler'
        test: Test = Test()
        with end_test(test):
            try:
                j = int_add(string_to_int32('2'), host_fails(1))
            except (CoreError, OopsError) as e:
                _console.log(f'caught {str(e)}')
                j = -1
            test.assert_(j != -1, lambda: 'caught')

    def test_generic_call_handler(self, /) -> None:
        'generic call handler'
        test: Test = Test()
        with end_test(test):
            all = f"{_counted(('0', '1'))} {_counted(('0', 'x'))} {_counted(('0', '9'))}"
            test.assert_(all == '[0,1] [] []', lambda: all)
            try:
                h = list_map(('0',), lambda t: int_add(string_to_int32(t), host_fails(1)))
            except (OopsError, CoreError):
                h = (-1,)
            test.assert_(list_get(h, 0) != -1, lambda: 'caught')

    def test_generator_step(self, /) -> None:
        'generator step'
        test: Test = Test()
        with end_test(test):
            ours = _stepped(_steps(False))
            want = 'broken generator, caused by an Oops: true'
            test.assert_(ours == want, lambda: ours)
            theirs = _stepped(_steps(True))
            test.assert_(theirs == '', lambda: f'caught: {theirs}')
