from abc import ABCMeta as _ABCMeta, abstractmethod as _abstractmethod
from collections.abc import Callable as _Callable
from concurrent.futures import Future as _Future
from temper_core import (
    BrokenGenerator as _BrokenGenerator,
    LoggingConsole as _LoggingConsole,
    TemperFuture as _TemperFuture,
    adapt_generator_factory as _adapt_generator_factory,
    boolean_to_string as _boolean_to_string,
    list_get as _list_get,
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


_console: _LoggingConsole = _LoggingConsole(__name__)
_console.log('before')


@_adapt_generator_factory
def _fn(do_await: _Callable[[_Future[_Any]], _Any], /) -> _Generator[_Any, _Any, None]:
    try:
        ls = (1,)
        try:
            yield _list_get(ls, 0)
            yield _list_get(ls, 5)
            raise Oops()
        except Oops:
            yield -1
        raise Oops()
    except Oops as caught:
        raise _BrokenGenerator() from caught


_out_of_bounds: _Generator[_Any, _Any, None] = _generated(_fn)
try:
    next(map(lambda v: (v,), _out_of_bounds), None)
except _BrokenGenerator:
    pass
_r: tuple[int] | None | None
try:
    _r = next(map(lambda v: (v,), _out_of_bounds), None)
except _BrokenGenerator as _e:
    _console.log(f'caught {str(_e)}')
    _r = None
_console.log(f'after {_boolean_to_string(_r is None)}')
