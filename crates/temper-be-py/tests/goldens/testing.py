from collections.abc import Callable as _Callable
from temper_core import LoggingConsole as _LoggingConsole, int_mul as _int_mul
from typing import TypeAlias as _TypeAlias

__all__ = ('twice',)


def twice(n: int, /) -> int:
    return _int_mul(n, 2)


_Step: _TypeAlias = _Callable[[int], int]
'Parameters: `n`.'


def _stepped(f: _Step, n: int, /) -> int:
    return f(n)


_console: _LoggingConsole = _LoggingConsole(__name__)
_console.log(f'init {_stepped(twice, 1)}')
