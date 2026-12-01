from collections.abc import Callable as _Callable
from concurrent.futures import Future as _Future
from temper_core import (
    LoggingConsole as _LoggingConsole,
    TemperFuture as _TemperFuture,
    adapt_generator_factory as _adapt_generator_factory,
    async_launch as _async_launch,
    complete_promise as _complete_promise,
    new_unbound_promise as _new_unbound_promise,
)
from typing import Any as _Any, Generator as _Generator

__all__ = ()

_console: _LoggingConsole = _LoggingConsole(__name__)


@_adapt_generator_factory
def _fn(do_await: _Callable[[_Future[_Any]], _Any], /) -> _Generator[_Any, _Any, None]:
    b: _TemperFuture[int] = _new_unbound_promise()
    first_done: _TemperFuture[int] = _new_unbound_promise()
    second_done: _TemperFuture[int] = _new_unbound_promise()
    @_adapt_generator_factory
    def fn2(do_await_1: _Callable[[_Future[_Any]], _Any], /) -> _Generator[_Any, _Any, None]:
        v = yield do_await_1(b)
        _complete_promise(first_done, v)
    _async_launch(fn2)
    @_adapt_generator_factory
    def fn3(do_await_1: _Callable[[_Future[_Any]], _Any], /) -> _Generator[_Any, _Any, None]:
        v = yield do_await_1(b)
        _complete_promise(second_done, v)
    _async_launch(fn3)
    @_adapt_generator_factory
    def fn4(do_await_1: _Callable[[_Future[_Any]], _Any], /) -> _Generator[_Any, _Any, None]:
        if False:
            yield
        _complete_promise(b, 7)
    _async_launch(fn4)
    first = yield do_await(first_done)
    second = yield do_await(second_done)
    _console.log(f'after complete: first got {first}, second got {second}')


_async_launch(_fn)
