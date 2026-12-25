from temper_core import int_add as _int_add
from typing import Generic as _Generic, TypeVar as _TypeVar

__all__ = ('State', 'Engine', 'Parts', 'first_id', 'Spot', 'Tag', 'Both')

_T = _TypeVar('_T')


class State:
    __slots__ = ('_id',)
    _id: int

    def __init__(self, /, id: int) -> None:
        self._id = id

    @property
    def id(self, /) -> int:
        return self._id


class Engine:
    __slots__ = ('_n',)
    _n: int

    def __init__(self, /, n: int) -> None:
        self._n = n

    @property
    def n(self, /) -> int:
        return self._n


class Parts:
    __slots__ = ('_count',)
    _count: int

    def __init__(self, /, count: int) -> None:
        self._count = count

    @property
    def count(self, /) -> int:
        return self._count


class Spot:
    __slots__ = ('_x', '_y')
    _x: int
    _y: int

    def __init__(self, /, x: int, y: int) -> None:
        self._x = x
        self._y = y

    @property
    def x(self, /) -> int:
        return self._x

    @property
    def y(self, /) -> int:
        return self._y


class Tag:
    __slots__ = ('_name', '_size')
    _name: str | None
    _size: int

    def __init__(self, /, name: str | None, size: int | None = None) -> None:
        if size is None:
            size = 1
        self._name = name
        self._size = size

    @property
    def name(self, /) -> str | None:
        return self._name

    @property
    def size(self, /) -> int:
        return self._size

    def with_(self, n: int, /) -> int:
        return _int_add(self._size, n)


class Both(_Generic[_T]):
    __slots__ = ('_first', '_second')
    _first: _T
    _second: _T

    def __init__(self, /, first: _T, second: _T) -> None:
        self._first = first
        self._second = second

    @property
    def first(self, /) -> _T:
        return self._first

    @property
    def second(self, /) -> _T:
        return self._second


first_id: int = 1
