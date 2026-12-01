from collections.abc import (
    MutableSequence as _MutableSequence,
    Sequence as _Sequence,
)
from temper_core import (
    LoggingConsole as _LoggingConsole,
    int_add as _int_add,
    int_sub as _int_sub,
    list_builder_add_all as _list_builder_add_all,
    list_builder_remove_last as _list_builder_remove_last,
    list_builder_set as _list_builder_set,
    list_builder_sort as _list_builder_sort,
    list_builder_splice as _list_builder_splice,
    list_filter as _list_filter,
    list_join as _list_join,
)
from typing import Any as _Any, cast as _cast

__all__ = ()


def _show(ls: _Sequence[int], /) -> str:
    return _list_join(ls, ',', lambda n: str(n))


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
_t: _MutableSequence[int] = list((3, 1, 2))


def _fn3(a: int, z: int, /) -> int:
    _list_builder_set(_t, 0, 99)
    return _int_sub(a, z)


_list_builder_sort(_cast('list[_Any]', _t), _fn3)
_u: _MutableSequence[int] = list((3, 1, 2))


def _fn4(a: int, z: int, /) -> int:
    last = _list_builder_remove_last(_u)
    _u.append(_int_add(last, 10))
    return _int_sub(a, z)


_list_builder_sort(_cast('list[_Any]', _u), _fn4)
_console.log(f'same length {_show(_t)} {_show(_u)}')
_s: _MutableSequence[int] = list((3, 1, 2))


def _fn5(a: int, z: int, /) -> int:
    if len(_s) < 40:
        _s.append(0)
    return _int_sub(a, z)


_list_builder_sort(_cast('list[_Any]', _s), _fn5)
_console.log(f'sorted {len(_s)}')
