import modules.helpers as _m_modules_helpers
from modules.core import (
    Ratio as _Ratio,
    ratio_of as _ratio_of,
    share as _share,
)
from modules.helpers import (
    applied as _applied,
    base as _base_,
    bump as _bump,
    combined as _combined,
    int_doubled as _int_doubled,
    twice as _twice,
)
from modules.helpers.deep import greet as _greet
from modules.machine import describe as _describe
from modules.state import Both as _Both, Spot as _Spot, Tag as _Tag
from temper_core import (
    LoggingConsole as _LoggingConsole,
    boolean_to_string as _boolean_to_string,
    int_add as _int_add,
)

__all__ = ('sum_', 'ruled', 'joined')


class _Engine:
    __slots__ = ('_name',)
    _name: str

    def __init__(self, /, name: str) -> None:
        self._name = name

    @property
    def name(self, /) -> str:
        return self._name


def sum_(n: int, /) -> int:
    return _int_add(_int_add(_twice(n), _base_), _base)


def ruled(n: int, /) -> int:
    def rule(x: int, /) -> int:
        return _int_add(x, 3)
    return _applied(rule, n)


def joined(k: int, /) -> str:
    def join(a: str, n: int, b: str, /) -> str:
        return a + str(_int_add(n, k)) + b
    return f"{join('(', 0, ')')} {_combined(join, k)}"


_console: _LoggingConsole = _LoggingConsole(__name__)
_calls: int = _m_modules_helpers.calls
_base: int = 1
_console.log(_greet('modules'))
_console.log(f'sum {sum_(3)}')
_console.log(f'share {_share(7, 2)} {_int_doubled(21)}')
_console.log(f"{_Engine('own').name}, {_describe()}")
_bump()
_bump()
_console.log(f'calls {_calls}')
_console.log(f'calls now {_bump()}')
_console.log(f'ruled {ruled(4)}')
_half: _Ratio = _Ratio(1, 2)
_t_1 = _boolean_to_string(_half == _Ratio(2, 4))
_t_0 = _boolean_to_string(False if (_left := _ratio_of(3, 6)) is None else _left == _half)
_left2 = _half
_right: _Ratio | None = _ratio_of(1, 0)
_console.log(f'{_t_1} {_t_0} {_boolean_to_string(not (False if _right is None else _left2 == _right))}')
_spread = _Spot(1, 2)
_moved: _Spot = _Spot(_spread.x, 5)
_spread2 = _Tag('t')
_tag: _Tag = _Tag(_spread2.name, 3)
_spread3 = _Both(None, 'b')
_both: _Both[str | None] = _Both(_spread3.first, 'c')
_names: str = f"{'-' if (_subject := _tag.name) is None else _subject} {'-' if (_subject2 := _both.first) is None else _subject2} {'-' if (_subject3 := _both.second) is None else _subject3}"
_console.log(f'spot {_moved.x} {_moved.y} {_names} {_tag.with_(1)}')
_console.log(f'joined {joined(2)}')
