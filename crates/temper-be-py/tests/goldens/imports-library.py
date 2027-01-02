from collections.abc import Sequence as _Sequence
from modules import sum_ as _sum_
from modules.core import Ratio as _Ratio, ratio_of as _ratio_of
from modules.helpers import (
    Rule as _Rule,
    Tank as _Tank,
    applied as _applied,
    base as _base,
    filled as _filled,
    rule_of as _rule_of,
    twice as _twice,
)
from modules.state import Spot as _Spot
from renamed import (
    Builtins as _Builtins,
    Checked as _Checked,
    lambda_ as _lambda_,
    native as _native,
)
from temper_core import (
    LoggingConsole as _LoggingConsole,
    boolean_to_string as _boolean_to_string,
    int_add as _int_add,
    int_mul as _int_mul,
    int_sub as _int_sub,
    list_get as _list_get,
)

__all__ = ('both', 'via_rule')


def both(n: int, /) -> int:
    return _int_add(_int_add(_sum_(n), _twice(n)), _base)


def via_rule(rule: _Rule, /) -> int:
    return _applied(rule, 1)


class _Barrel(_Tank):
    __slots__ = ('_name', '_size', '_level')
    _name: str
    _size: int
    _level: int

    def __init__(self, /, name: str, size: int, level: int) -> None:
        self._name = name
        self._size = size
        self._level = level

    @property
    def name(self, /) -> str:
        return self._name

    @property
    def size(self, /) -> int:
        return self._size

    @property
    def level(self, /) -> int:
        return self._level

    @level.setter
    def level(self, value: int, /) -> None:
        self._level = value

    def drain(self, /) -> int:
        self._level = _int_sub(self._level, 1)
        return self._level


class _Drum(_Tank):
    __slots__ = ('_held',)
    _held: int

    def __init__(self, /) -> None:
        self._held = 0

    @property
    def name(self, /) -> str:
        return 'd'

    @property
    def size(self, /) -> int:
        return 5

    @property
    def level(self, /) -> int:
        return self._held

    @level.setter
    def level(self, new_level: int, /) -> None:
        self._held = new_level

    def drain(self, /) -> int:
        return 0


_console: _LoggingConsole = _LoggingConsole(__name__)
_console.log(f'both {both(2)}')
_third: _Ratio = _Ratio(1, 3)
_console.log(f'ratio {_boolean_to_string(_third == _Ratio(3, 9))} {_boolean_to_string(False if (_left := _ratio_of(2, 6)) is None else _left == _third)} {_boolean_to_string(False if (_left2 := _ratio_of(1, 0)) is None else _left2 == _third)}')
_ruled_by: int = via_rule(lambda x: _int_mul(x, 5))
_console.log(f'viaRule {_ruled_by}')
_added: _Rule = _rule_of(2)
_rules: _Sequence[_Rule] = (_added, _rule_of(3))
_console.log(f'ruleOf {_added(1)} {_applied(_list_get(_rules, 1), 1)}')
_console.log(f"filled {_filled(_Barrel('b', 8, 0))} {_filled(_Drum())}")
_checked: _Checked = _Checked(_lambda_(_native))
_console.log(f'renamed {_checked.delete()} {_checked.local} {_checked.end}')
_b: _Builtins = _Builtins(4)
_console.log(f'builtins {_b.hash} {_b.get(1)} {_b.set(3)} {_b.map(5)} {_b.format()} {_b.int_} {_b.later()}')
_console.log(_b.print())
_spread = _Spot(3, 4)
_far: _Spot = _Spot(9, _spread.y)
_console.log(f'spot far {_far.x} {_far.y}')
