from abc import ABCMeta as _ABCMeta, abstractmethod as _abstractmethod
from collections.abc import Callable as _Callable
from concurrent.futures import Future as _Future
from temper_core import (
    BrokenGenerator as _BrokenGenerator,
    LoggingConsole as _LoggingConsole,
    TemperFuture as _TemperFuture,
    adapt_generator_factory as _adapt_generator_factory,
    boolean_to_string as _boolean_to_string,
    error_cause as _error_cause,
)
from typing import Any as _Any, Generator as _Generator

__all__ = ('OopsError', 'Oops', 'host_fails', 'specific', 'host_broken')


from concurrent.futures import Future as _Future


class _connected:
    def host_fails(n: int) -> int:
        raise ValueError("host io failed") from OSError("disk full")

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


def _generated(make: _Callable[[], _Generator[_Any, _Any, None]], /) -> _Generator[_Any, _Any, None]:
    return make()


def _steps(host: bool, /) -> _Generator[_Any, _Any, None]:
    @_adapt_generator_factory
    def fn(do_await: _Callable[[_Future[_Any]], _Any], /) -> _Generator[_Any, _Any, None]:
        try:
            try:
                yield 0
                if host:
                    host_fails(1)
            except Oops:
                yield -1
            raise Oops()
        except Oops as caught:
            raise _BrokenGenerator() from caught
    return _generated(fn)


def _stepped(g: _Generator[_Any, _Any, None], /) -> str:
    try:
        next(map(lambda v: (v,), g), None)
    except _BrokenGenerator:
        pass
    failed = False
    caught: _BrokenGenerator | None = None
    try:
        next(g, None)
    except _BrokenGenerator as failure:
        caught = failure
        failed = True
    if failed:
        assert caught is not None
        e = caught
        t_0 = str(e)
        it: Exception | None = _error_cause(e)
        return f'{t_0}, caused by an Oops: {_boolean_to_string(it is not None and isinstance(it, Oops))}'
    return 'no error'


_console: _LoggingConsole = _LoggingConsole(__name__)
_console.log('before')
_console.log(_stepped(_steps(False)))
_console.log(_stepped(_steps(True)))
