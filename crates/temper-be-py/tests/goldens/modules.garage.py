from abc import ABCMeta as _ABCMeta
from modules.core import Ratio as _Ratio
from modules.state import State as _State, first_id as _first_id
from temper_core import int_add as _int_add

__all__ = ('garage',)


class _Engine(metaclass=_ABCMeta):
    __slots__ = ()


class _Diesel(_Engine):
    __slots__ = ('_n',)
    _n: int

    def __init__(self, /, n: int) -> None:
        self._n = n

    @property
    def n(self, /) -> int:
        return self._n


def _kind(engine: _Engine, /) -> str:
    if isinstance(engine, _Diesel):
        return f'diesel {engine.n}'
    else:
        return 'other'


def garage() -> str:
    parts = _Ratio(1, 2)
    state = _State(3)
    return f'{_kind(_Diesel(_int_add(_first_id, 1)))} parts {parts.d} state {state.id}'
