from abc import ABCMeta as _ABCMeta, abstractmethod as _abstractmethod
from collections.abc import Callable as _Callable
from concurrent.futures import Future as _Future
from temper_core import (
    BrokenPromise as _BrokenPromise,
    LoggingConsole as _LoggingConsole,
    TemperFuture as _TemperFuture,
    adapt_generator_factory as _adapt_generator_factory,
    async_launch as _async_launch,
    break_promise as _break_promise,
    error_cause as _error_cause,
    new_unbound_promise as _new_unbound_promise,
)
from typing import Any as _Any, Generator as _Generator

__all__ = ('OopsError', 'Oops', 'host_fails', 'specific', 'host_broken')


from concurrent.futures import Future as _Future


class _connected:
    def host_fails(n: int) -> int:
        raise RuntimeError("host io failed") from OSError("disk full")

    def host_broken() -> "_Future[int]":
        broken: "_Future[int]" = _Future()
        broken.set_exception(RuntimeError("host promise broken"))
        return broken


class OopsError(Exception, metaclass=_ABCMeta):
    __slots__ = ()

    @property
    @_abstractmethod
    def message(self, /) -> str:
        ...

    def __str__(self, /) -> str:
        return self.message


class Oops(OopsError):
    __slots__ = ()

    @property
    def message(self, /) -> str:
        return 'oops'


def host_fails(n: int, /) -> int:
    return _connected.host_fails(n)


def specific(f: _Callable[[], int], /) -> int:
    try:
        return f()
    except Oops:
        return -1


def host_broken() -> _TemperFuture[int]:
    return _connected.host_broken()


def _caused(e: Exception, /) -> str:
    subject: str | None = None if (subject2 := _error_cause(e)) is None else str(subject2)
    if subject is None:
        return 'nothing'
    else:
        return subject


_console: _LoggingConsole = _LoggingConsole(__name__)
_console.log('before')


@_adapt_generator_factory
def _fn(do_await: _Callable[[_Future[_Any]], _Any], /) -> _Generator[_Any, _Any, None]:
    p = host_broken()
    try:
        first = yield do_await(p)
    except _BrokenPromise as e:
        _console.log(f'first caused by {_caused(e)}')
        first = -1
    try:
        again = yield do_await(p)
    except _BrokenPromise as e:
        _console.log(f'again caused by {_caused(e)}')
        again = -2
    _console.log(f'after {first} {again}')
    ours: _TemperFuture[int] = _new_unbound_promise()
    _break_promise(ours)
    try:
        o = yield do_await(ours)
    except _BrokenPromise as e:
        _console.log(f'ours caused by {_caused(e)}')
        o = -3
    _console.log(f'after {o}')
    try:
        m = host_fails(1)
    except Oops:
        m = -4
    _console.log(f'after {m}')


_async_launch(_fn)
