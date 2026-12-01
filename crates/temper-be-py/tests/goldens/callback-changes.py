from collections.abc import (
    MutableSequence as _MutableSequence,
    Sequence as _Sequence,
)
from temper_core import (
    LoggingConsole as _LoggingConsole,
    int_add as _int_add,
    int_mul as _int_mul,
    int_sub as _int_sub,
    list_builder_add_all as _list_builder_add_all,
    list_builder_remove_last as _list_builder_remove_last,
    list_builder_set as _list_builder_set,
    list_builder_sort as _list_builder_sort,
    list_builder_splice as _list_builder_splice,
    list_filter as _list_filter,
    list_join as _list_join,
    list_map as _list_map,
    listed_reduce as _listed_reduce,
    listed_reduce_from as _listed_reduce_from,
    listed_reduce_from_index as _listed_reduce_from_index,
)
from typing import Any as _Any, cast as _cast

__all__ = ()


def _show(ls: _Sequence[int], /) -> str:
    return _list_join(ls, ',', lambda n: str(n))


def _words() -> _MutableSequence[str]:
    w: _MutableSequence[str] = []
    i = 0
    while i < 3:
        w.append(f'w{i}')
        i = _int_add(i, 1)
    return w


_console: _LoggingConsole = _LoggingConsole(__name__)
_b: _MutableSequence[int] = list((1, 2))
_list_builder_add_all(_b, _b)
_c: _MutableSequence[int] = list((1, 2))
_list_builder_add_all(_c, _c, 1)
_d: _MutableSequence[int] = list((1, 2, 3))
_removed: _Sequence[int] = _list_builder_splice(_d, 1, 1, _d)
_console.log(f'self {_show(_b)} {_show(_c)} {_show(_d)} {_show(_removed)}')
_e: _MutableSequence[int] = list((1, 2))
_kept: _Sequence[int] = _list_filter(_e, lambda n: n > 0)
_e.append(3)
_console.log(f'filter {_show(_kept)} {_show(_e)}')
_f: _MutableSequence[int] = list((3, 1, 2))
_peeks: int = 0


def _fn2(a: int, z: int, /) -> int:
    global _peeks
    _peeks = _int_add(_peeks, len(_f))
    return _int_sub(a, z)


_list_builder_sort(_cast('list[_Any]', _f), _fn2)
_console.log(f'peeking {_show(_f)}')
_g: _MutableSequence[int] = list((1, 2))


def _fn3(sum: int, n: int, /) -> int:
    if len(_g) < 4:
        _g.append(9)
    return _int_add(_int_mul(sum, 10), n)


_grown: int = _listed_reduce_from(_g, 0, _fn3)
_console.log(f'reduceFrom growing {_grown}')
_w: _MutableSequence[str] = _words()


def _fn4(s: str, /) -> str:
    if len(_w) > 1:
        _list_builder_remove_last(_w)
    return s


_shrunk: _Sequence[str] = _list_map(_w, _fn4)
_console.log(f"map shrinking {_list_join(_shrunk, ',', lambda s: s)}")
_v: _MutableSequence[str] = _words()


def _fn6(acc: str, s: str, /) -> str:
    if len(_v) > 1:
        _list_builder_remove_last(_v)
    return acc + s


_all: str = _listed_reduce(_v, _fn6)
_console.log(f'reduce shrinking {_all}')
_h: _MutableSequence[int] = list((1, 2))


def _fn7(n: int, /) -> bool:
    if len(_h) < 4:
        _h.append(9)
    return True


_filtered: _Sequence[int] = _list_filter(_h, _fn7)
_console.log(f'filter growing {_show(_filtered)}')
_j: _MutableSequence[int] = list((1, 2))


def _fn8(n: int, /) -> str:
    if len(_j) < 4:
        _j.append(9)
    return str(n)


_joined: str = _list_join(_j, ',', _fn8)
_console.log(f'join growing {_joined}')
_k: _MutableSequence[int] = list((1, 2, 3))


def _fn9(n: int, /) -> int:
    if n == 1:
        _list_builder_set(_k, 1, 7)
    return n


_seen: _Sequence[int] = _list_map(_k, _fn9)
_console.log(f'map setting {_show(_seen)}')
_r: _MutableSequence[int] = list((1, 2, 3, 4))


def _fn10(sum: int, n: int, /) -> int:
    _list_builder_remove_last(_r)
    return _int_add(_int_mul(sum, 10), n)


_from_index: int = _listed_reduce_from_index(_r, 0, 1, _fn10)
_console.log(f'reduceFromIndex shrinking {_from_index}')
_t: _MutableSequence[int] = list((3, 1, 2))


def _fn11(a: int, z: int, /) -> int:
    _list_builder_set(_t, 0, 99)
    return _int_sub(a, z)


_list_builder_sort(_cast('list[_Any]', _t), _fn11)
_u: _MutableSequence[int] = list((3, 1, 2))


def _fn12(a: int, z: int, /) -> int:
    last = _list_builder_remove_last(_u)
    _u.append(_int_add(last, 10))
    return _int_sub(a, z)


_list_builder_sort(_cast('list[_Any]', _u), _fn12)
_console.log(f'same length {_show(_t)} {_show(_u)}')
_s: _MutableSequence[int] = list((3, 1, 2))


def _fn13(a: int, z: int, /) -> int:
    if len(_s) < 40:
        _s.append(0)
    return _int_sub(a, z)


_list_builder_sort(_cast('list[_Any]', _s), _fn13)
_console.log(f'sorted {len(_s)}')
