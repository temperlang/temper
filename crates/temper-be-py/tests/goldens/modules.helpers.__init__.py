from collections.abc import Callable as _Callable
from modules.helpers.deep import greet as _greet
from temper_core import (
    LoggingConsole as _LoggingConsole,
    int_add as _int_add,
    int_mul as _int_mul,
)
from typing import TypeAlias as _TypeAlias

__all__ = (
    'twice',
    'int_doubled',
    'base',
    'Rule',
    'applied',
    'rule_of',
    'calls',
    'bump',
    'Combine',
    'combined',
)


def twice(x: int, /) -> int:
    return _int_mul(x, 2)


def int_doubled(x: int, /) -> int:
    return twice(x)


Rule: _TypeAlias = _Callable[[int], int]
'Parameters: `x`.'


def applied(rule: Rule, x: int, /) -> int:
    return rule(x)


def rule_of(k: int, /) -> Rule:
    return lambda x: _int_add(x, k)


def bump() -> int:
    global calls
    calls = _int_add(calls, 1)
    return calls


Combine: _TypeAlias = _Callable[[str, int, str], str]
'Parameters: `a`, `k`, `b`.'


def combined(combine: Combine, k: int, /) -> str:
    def pad(a: str, n: int, b: str, /) -> str:
        return combine(a, _int_mul(n, 10), b)
    return pad('<', k, '>')


_console: _LoggingConsole = _LoggingConsole(__name__)
base: int = 10
calls: int = 0
_console.log(_greet('helpers'))
