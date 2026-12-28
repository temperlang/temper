from collections.abc import Callable as _Callable, Sequence as _Sequence
from temper_core import (
    LoggingConsole as _LoggingConsole,
    Pair as _Pair,
    boolean_to_string as _boolean_to_string,
    float64_to_string as _float64_to_string,
    int_add as _int_add,
    list_get as _list_get,
    list_join as _list_join,
    list_map as _list_map,
    map_constructor as _map_constructor,
)
from typing import (
    Generic as _Generic,
    TypeAlias as _TypeAlias,
    TypeVar as _TypeVar,
    cast as _cast,
)

__all__ = ('identity', 'is_present', 'single', 'nothing')

_T = _TypeVar('_T')
_A = _TypeVar('_A')
_B = _TypeVar('_B')
_U = _TypeVar('_U')
_R = _TypeVar('_R')


def identity(x: _T, /) -> _T:
    return x


def is_present(x: object | None, /) -> bool:
    return x is not None


def _pair_of(a: _A, b: _B, /) -> _Pair[_A, _B]:
    return _Pair(a, b)


def single(x: _T, /) -> _Sequence[_T]:
    return (x,)


def nothing() -> _Sequence[_T]:  # pyright: ignore[reportInvalidTypeVarUse]
    return ()


_Same: _TypeAlias = _Callable[[_T], _T]
'Parameters: `x`.'
_IntOp: _TypeAlias = _Callable[[int], int]
'Parameters: `x`.'


class _Box(_Generic[_T]):
    __slots__ = ('_value',)
    _value: _T

    def __init__(self, /, value: _T) -> None:
        self._value = value

    @property
    def value(self, /) -> _T:
        return self._value

    def pair_with(self, other: _U, /) -> _Pair[_T, _U]:
        return _Pair(self._value, other)

    def mapped(self, f: _Callable[[_T], _R], /) -> '_Box[_R]':
        return _Box(f(self._value))

    def self_mapper(self, /) -> _Callable[[_T], _T]:
        return lambda item: identity(item)

    def pairer(self, /) -> _Callable[[_U], _Pair[_T, _U]]:
        return lambda item: self.pair_with(item)


class _Boxes:
    __slots__ = ()

    @staticmethod
    def wrap(x: _U, /) -> _Box[_U]:
        return _Box(x)


class _Holder:
    __slots__ = ('_op', '_same')
    _op: _IntOp
    _same: _Same[str]

    def __init__(self, /, op: _IntOp, same: _Same[str]) -> None:
        self._op = op
        self._same = same

    @property
    def op(self, /) -> _IntOp:
        return self._op

    @property
    def same(self, /) -> _Same[str]:
        return self._same


class _Twin(_Generic[_T]):
    __slots__ = ('_f',)
    _f: _Callable[[_T], _T]

    def __init__(self, /, f: _Callable[[_T], _T]) -> None:
        self._f = f

    @property
    def f(self, /) -> _Callable[[_T], _T]:
        return self._f


def _apply(f: _IntOp, x: int, /) -> int:
    return f(x)


def _twice(f: _Callable[[_T], _T], x: _T, /) -> _T:
    return f(f(x))


def _same_of() -> _Callable[[_T], _T]:
    return lambda item: identity(item)


def _keep_all(xs: _Sequence[_T], /) -> _Sequence[_T]:
    def f(item: _T, /) -> _T:
        return identity(item)
    return _list_map(xs, f)


def _or_less(f: _Callable[[int], int] | None, x: int, /) -> int:
    if f is not None:
        return f(x)
    else:
        return -1


def _incr(n: int, /) -> int:
    return _int_add(n, 1)


def _lifted(f: _Callable[[int], int], x: int, /) -> int:
    return f(x)


def _maybe_of(keep: bool, /) -> _Callable[[_T], _T] | None:
    if keep:
        return lambda item: identity(item)
    else:
        return None


def _all_of() -> _Sequence[_Callable[[_T], _T]]:
    return ((lambda item: identity(item)), (lambda item: identity(item)))


class _Pack(_Generic[_T]):
    __slots__ = ('_fs', '_last')
    _fs: _Sequence[_Callable[[_T], _T]]
    _last: _Callable[[_T], _T] | None

    def __init__(self, /, fs: _Sequence[_Callable[[_T], _T]], last: _Callable[[_T], _T] | None) -> None:
        self._fs = fs
        self._last = last

    @property
    def fs(self, /) -> _Sequence[_Callable[[_T], _T]]:
        return self._fs

    @property
    def last(self, /) -> _Callable[[_T], _T] | None:
        return self._last

    @last.setter
    def last(self, value: _Callable[[_T], _T] | None, /) -> None:
        self._last = value


class _Cell(_Generic[_T]):
    __slots__ = ('_value',)
    _value: _T

    def __init__(self, /, value: _T) -> None:
        self._value = value

    @property
    def value(self, /) -> _T:
        return self._value

    @value.setter
    def value(self, value: _T, /) -> None:
        self._value = value


_IntLift: _TypeAlias = _Callable[[_Callable[[int], int]], int]
'Parameters: `f`.'


def _nested_roles() -> None:
    plus = _incr
    ops = (plus, _of_int, _incr)
    first = _list_get(ops, 0)
    by_name = _map_constructor((_Pair('plus', plus), _Pair('same', _of_int)))
    fallback = by_name.get('none', plus)
    from_list = _cast('_Sequence[_Callable[[int], int]]', _all_of())
    maybe_int: _Callable[[int], int] | None = _cast('_Callable[[int], int] | None', _maybe_of(True))
    none_int: _Callable[[int], int] | None = _cast('_Callable[[int], int] | None', _maybe_of(False))
    mine: _Callable[[int], int] | None = plus
    pack = _Pack((plus,), None)
    pack.last = plus
    held = _Box(plus)
    cell = _Cell(_of_int)
    cell.value = plus
    def lift(f: _Callable[[int], int], /) -> int:
        return f(30)
    def lift_named(f: _Callable[[int], int], /) -> int:
        return f(31)
    def give() -> _Callable[[int], int]:
        return plus
    ones = _list_map(ops, lambda f: f(1))
    total = 0
    length = len(ops)
    i = 0
    while i < length:
        f = _list_get(ops, i)
        i = _int_add(i, 1)
        total = _int_add(total, f(2))
    _console.log(f"nested {_list_get(ops, 1)(20)} {first(21)} {_lifted(_list_get(ops, 2), 22)} {by_name.get('plus', _of_int)(23)} {fallback(24)} {_list_get(from_list, 0)(25)}")
    _console.log(f'nested {_or_less(maybe_int, 26)} {_or_less(none_int, 27)} {_or_less(mine, 28)} {_list_get(pack.fs, 0)(29)} {_or_less(pack.last, 30)} {held.value(33)} {_lifted(held.value, 34)}')
    _console.log(f"nested {lift(plus)} {lift_named(plus)} {give()(32)} {_list_join(ones, ',', lambda n: str(n))} {total} {cell.value(35)} {_list_get(single(plus), 0)(40)}")


_console: _LoggingConsole = _LoggingConsole(__name__)
_m: _Callable[[str], str] = lambda item: identity(item)
_op: _IntOp = lambda x: identity(x)
_present: _Callable[[int], bool] = lambda item: is_present(item)
_pairs2: _Callable[[str, int], _Pair[str, int]] = lambda key, value: _pair_of(key, value)
_one: _Callable[[int], _Sequence[int]] = lambda item: single(item)
_none: _Callable[[], _Sequence[str]] = lambda: _cast('_Sequence[str]', nothing())
_explicit: _Callable[[int], int] = lambda item: identity(item)
_maybe: _Callable[[int], int] | None = lambda item: identity(item)
_console.log(f"lets {_m('a')} {_op(1)} {_boolean_to_string(_present(2))} {_pairs2('k', 3).key} {_list_get(_one(4), 0)} {len(_none())} {_explicit(5)} {_or_less(_maybe, 6)}")
_holder: _Holder = _Holder(lambda x: identity(x), lambda x: identity(x))
_ops: _Sequence[_IntOp] = ((lambda x: identity(x)), _op)
_console.log(f"places {_apply(lambda x: identity(x), 7)} {_holder.op(8)} {_holder.same('h')} {_list_get(_ops, 0)(9)} {_cast('_Callable[[int], int]', _same_of())(10)} {_twice(lambda item: identity(item), 11)}")
_of_int: _Callable[[int], int] = _cast('_Callable[[int], int]', _same_of())
_boxed: _Callable[[int], int] = _Box(4).self_mapper()
_twin: _Twin[int] = _Twin(_of_int)
_from_field: _Callable[[int], int] = _twin.f
_console.log(f"instantiated {_of_int(13)} {_boxed(14)} {_twin.f(15)} {_from_field(16)} {_twice(_cast('_Callable[[int], int]', _same_of()), 17)} {_float64_to_string(_Box(2.5).self_mapper()(1.5))}")
_ns: _Sequence[int] = (1, 2, 3)
_same: _Sequence[int] = _list_map(_ns, lambda item: identity(item))
_kept: _Sequence[str] = _keep_all(('x', 'y'))
_wrapped: _Sequence[_Box[int]] = _list_map(_ns, lambda item: _Boxes.wrap(item))
_console.log(f"generic calls {_list_join(_same, ',', lambda n: str(n))} {_list_join(_kept, ',', lambda s: s)} {_list_get(_wrapped, 2).value}")
_s: _Same[str] = lambda x: identity(x)
_back: _Callable[[str], str] = _s
_direct: _Same[int] = lambda arg0: identity(arg0)
_inferred: _Same[bool] = lambda arg0: identity(arg0)
_console.log(f"converted {_back('b')} {_direct(12)} {_boolean_to_string(_inferred(True))}")
_wrap: _Callable[[int], _Box[int]] = lambda item: _Boxes.wrap(item)
_box: _Box[str] = _Box('v')
_receiver = _box
_pairs: _Callable[[int], _Pair[str, int]] = lambda item: _receiver.pair_with(item)
_pairer: _Callable[[bool], _Pair[str, bool]] = _cast('_Callable[[bool], _Pair[str, bool]]', _box.pairer())
_console.log(f"methods {_wrap(13).value} {_Boxes.wrap(14).value} {_pairs(15).key}{_pairs(15).value} {_box.pair_with(16).value} {_box.mapped(lambda item: identity(item)).value} {_box.self_mapper()('w')} {_boolean_to_string(_pairer(True).value)}")
_nested_roles()
