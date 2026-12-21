from abc import ABCMeta as _ABCMeta, abstractmethod as _abstractmethod
from collections.abc import (
    Callable as _Callable,
    Mapping as _Mapping,
    MutableSequence as _MutableSequence,
    Sequence as _Sequence,
)
from concurrent.futures import Future as _Future
from temper_core import (
    LoggingConsole as _LoggingConsole,
    Pair as _Pair,
    adapt_generator_factory as _adapt_generator_factory,
    boolean_to_string as _boolean_to_string,
    int_add as _int_add,
    int_mul as _int_mul,
    int_sub as _int_sub,
    list_builder_add_all as _list_builder_add_all,
    list_builder_remove_last as _list_builder_remove_last,
    list_builder_set as _list_builder_set,
    list_builder_sort as _list_builder_sort,
    list_builder_splice as _list_builder_splice,
    list_filter as _list_filter,
    list_get as _list_get,
    list_join as _list_join,
    list_map as _list_map,
    listed_reduce as _listed_reduce,
    listed_reduce_from as _listed_reduce_from,
    listed_reduce_from_index as _listed_reduce_from_index,
    map_constructor as _map_constructor,
    mapped_to_list as _mapped_to_list,
)
from temper_std.regex import (
    CodePoints as _CodePoints,
    Match as _Match,
    Regex as _Regex,
)
from types import MappingProxyType as _MappingProxyType
from typing import (
    Any as _Any,
    Generator as _Generator,
    TypeAlias as _TypeAlias,
    TypeVar as _TypeVar,
    cast as _cast,
)

__all__ = ()

_T = _TypeVar('_T')


def _show(ls: _Sequence[int], /) -> str:
    return _list_join(ls, ',', lambda n: str(n))


def _words(n: int, /) -> _MutableSequence[str]:
    w: _MutableSequence[str] = []
    i = 0
    while i < n:
        w.append(f'w{i}')
        i = _int_add(i, 1)
    return w


def _show_words(ls: _Sequence[str], /) -> str:
    return _list_join(ls, ',', lambda s: s)


def _total(ls: _Sequence[int], /) -> int:
    return _listed_reduce_from(ls, 0, lambda sum, n: _int_add(sum, n))


def _total_values(m: _Mapping[str, int], /) -> int:
    return _listed_reduce_from(_mapped_to_list(m), 0, lambda sum, e: _int_add(sum, e.value))


def _generated(make: _Callable[[], _Generator[_Any, _Any, None]], /) -> _Generator[_Any, _Any, None]:
    return make()


def _fresh() -> _Generator[_Any, _Any, None]:
    @_adapt_generator_factory
    def fn(do_await: _Callable[[_Future[_Any]], _Any], /) -> _Generator[_Any, _Any, None]:
        i = 0
        while i < 1:
            yield _show_words(_words(1))
            i = _int_add(i, 1)
    return _generated(fn)


def _stepped(g: _Generator[_Any, _Any, None], /) -> str:
    got: _MutableSequence[str] = []
    r = next(map(lambda v: (v,), g), None)
    if isinstance(r, tuple):
        got.append(r[0])
    if not got:
        return 'done'
    else:
        return _list_get(got, 0)


_Hook: _TypeAlias = _Callable[[], None]


def _kept_text(s: str, cb: _Hook, /) -> str:
    cb()
    return s


def _kept_length(ls: _Sequence[str], cb: _Hook, /) -> int:
    cb()
    return len(ls)


class _Wrapped:
    __slots__ = ('_s',)
    _s: str

    def __init__(self, /, s: str) -> None:
        self._s = s

    @property
    def s(self, /) -> str:
        return self._s

    def read(self, cb: _Hook, /) -> str:
        cb()
        return self._s


def _kept_wrapped(w: _Wrapped, cb: _Hook, /) -> str:
    cb()
    return w.s


def _kept_mapped(m: _MappingProxyType[str, str], cb: _Hook, /) -> str:
    cb()
    return m.get('a', 'none')


def _kept_count(n: int, cb: _Hook, /) -> int:
    cb()
    return n


class _Keeps(metaclass=_ABCMeta):
    __slots__ = ()

    @_abstractmethod
    def keep(self, s: str, cb: _Hook, /) -> str:
        ...


class _Keeper(_Keeps):
    __slots__ = ()

    def keep(self, s: str, cb: _Hook, /) -> str:
        cb()
        return s

    @staticmethod
    def kept(s: str, cb: _Hook, /) -> str:
        cb()
        return s


class _Kept:
    __slots__ = ('_s',)
    _s: str

    def __init__(self, /, s: str, cb: _Hook) -> None:
        cb()
        self._s = s

    @property
    def s(self, /) -> str:
        return self._s


class _Outer:
    __slots__ = ('_inner',)
    _inner: _Wrapped

    def __init__(self, /, inner: _Wrapped) -> None:
        self._inner = inner

    @property
    def inner(self, /) -> _Wrapped:
        return self._inner


def _from_local() -> str:
    mine = _show_words(_words(2))
    def fn() -> None:
        nonlocal mine
        mine = 'p'
    a = _kept_text(mine, fn)
    t_0 = _Keeper()
    def fn2() -> None:
        nonlocal mine
        mine = 'q'
    b = t_0.keep(mine, fn2)
    def fn3() -> None:
        nonlocal mine
        mine = 'r'
    c = _Kept(mine, fn3)
    return f'{a} {b} {c.s} {mine}'


def _from_local_receiver() -> str:
    w = _Wrapped(_show_words(_words(2)))
    def fn() -> None:
        nonlocal w
        w = _Wrapped('y')
    return w.read(fn)


def _hook_of(s: str, /) -> _Hook:
    global _hook, _hooked
    def fn() -> None:
        global _hook, _hooked
        def fn2() -> None:
            pass
        _hook = fn2
        _hooked = s
    return fn


class _Holder:
    __slots__ = ('_on_press',)
    _on_press: _Hook

    def __init__(self, /, on_press: _Hook) -> None:
        self._on_press = on_press

    @property
    def on_press(self, /) -> _Hook:
        return self._on_press

    @on_press.setter
    def on_press(self, value: _Hook, /) -> None:
        self._on_press = value

    def press(self, /) -> None:
        self._on_press()


def _press_of(s: str, /) -> _Hook:
    global _pressed
    def fn() -> None:
        global _pressed
        def fn2() -> None:
            pass
        _holder.on_press = fn2
        _pressed = s
    return fn


def _from_nested() -> str:
    mine = _show_words(_words(2))
    def outer() -> str:
        def fn2() -> None:
            nonlocal mine
            mine = 'z'
        return _kept_text(mine, fn2)
    return outer()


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
_w: _MutableSequence[str] = _words(3)


def _fn4(s: str, /) -> str:
    if len(_w) > 1:
        _list_builder_remove_last(_w)
    return s


_shrunk: _Sequence[str] = _list_map(_w, _fn4)
_console.log(f'map shrinking {_show_words(_shrunk)}')
_v: _MutableSequence[str] = _words(3)


def _fn5(acc: str, s: str, /) -> str:
    if len(_v) > 1:
        _list_builder_remove_last(_v)
    return acc + s


_all: str = _listed_reduce(_v, _fn5)
_console.log(f'reduce shrinking {_all}')
_h: _MutableSequence[int] = list((1, 2))


def _fn6(n: int, /) -> bool:
    if len(_h) < 4:
        _h.append(9)
    return True


_filtered: _Sequence[int] = _list_filter(_h, _fn6)
_console.log(f'filter growing {_show(_filtered)}')
_j: _MutableSequence[int] = list((1, 2))


def _fn7(n: int, /) -> str:
    if len(_j) < 4:
        _j.append(9)
    return str(n)


_joined: str = _list_join(_j, ',', _fn7)
_console.log(f'join growing {_joined}')
_k: _MutableSequence[int] = list((1, 2, 3))


def _fn8(n: int, /) -> int:
    if n == 1:
        _list_builder_set(_k, 1, 7)
    return n


_seen: _Sequence[int] = _list_map(_k, _fn8)
_console.log(f'map setting {_show(_seen)}')
_r: _MutableSequence[int] = list((1, 2, 3, 4))


def _fn9(sum: int, n: int, /) -> int:
    _list_builder_remove_last(_r)
    return _int_add(_int_mul(sum, 10), n)


_from_index: int = _listed_reduce_from_index(_r, 0, 1, _fn9)
_console.log(f'reduceFromIndex shrinking {_from_index}')
_x: _MutableSequence[str] = _words(4)


def _fn10(s: str, /) -> str:
    if s == 'w1':
        _list_builder_splice(_x, 0, 1)
    return s


_skipping: _Sequence[str] = _list_map(_x, _fn10)
_console.log(f'map removing before {_show_words(_skipping)} {_show_words(_x)}')
_y: _MutableSequence[str] = _words(3)


def _fn11(s: str, /) -> str:
    _y.clear()
    return s


_cleared: _Sequence[str] = _list_map(_y, _fn11)
_console.log(f'map clearing {_show_words(_cleared)} {len(_y)}')
_z: _MutableSequence[str] = _words(3)


def _fn12(s: str, /) -> bool:
    if len(_z) > 1:
        _list_builder_remove_last(_z)
    return True


_fewer: _Sequence[str] = _list_filter(_z, _fn12)
_console.log(f'filter shrinking {_show_words(_fewer)}')
_jw: _MutableSequence[str] = _words(2)


def _fn13(s: str, /) -> str:
    if len(_jw) < 4:
        _jw.append(f'x{len(_jw)}')
    return s


_joined_words: str = _list_join(_jw, ',', _fn13)
_console.log(f'join growing words {_joined_words}')
_nest: _MutableSequence[int] = list((1, 2))


def _fn14(n: int, /) -> str:
    def fn15(m: int, /) -> str:
        if len(_nest) < 5:
            _nest.append(_int_mul(m, 10))
        return str(m)
    return _list_join(_nest, '', fn15)


_outer: _Sequence[str] = _list_map(_nest, _fn14)
_console.log(f'nested {_show_words(_outer)} {_show(_nest)}')
_counts: _MappingProxyType[str, int] = _map_constructor((_Pair('a', 1), _Pair('b', 2)))
_console.log(f'type parameters {_total((1, 2, 3))} {_total_values(_counts)}')
_current: _Generator[_Any, _Any, None] = _fresh()


@_adapt_generator_factory
def _fn15(do_await: _Callable[[_Future[_Any]], _Any], /) -> _Generator[_Any, _Any, None]:
    global _current
    i = 0
    while i < 2:
        if i == 1:
            _current = _fresh()
        else:
            yield 'first'
        i = _int_add(i, 1)


_current = _generated(_fn15)
_first_step: str = _stepped(_current)
_last_step: str = _stepped(_current)
_console.log(f'generator reassigning {_first_step} {_last_step} {_stepped(_current)}')
_spoken: str = _show_words(_words(3))
_spoken_list: _Sequence[str] = tuple(_words(3))
_wrapped: _Wrapped = _Wrapped(_show_words(_words(2)))


def _fn16() -> None:
    global _spoken
    _spoken = 'x'


_from_module: str = _kept_text(_spoken, _fn16)


def _fn17() -> None:
    global _spoken_list
    _spoken_list = ()


_from_module_list: int = _kept_length(_spoken_list, _fn17)
_t_0 = _wrapped.s


def _fn18() -> None:
    global _wrapped
    _wrapped = _Wrapped('y')


_from_field: str = _kept_text(_t_0, _fn18)
_console.log(f'arguments {_from_module} {_from_module_list} {_from_field} {_from_local()} {_spoken}')
_held: _Wrapped = _Wrapped(_show_words(_words(2)))
_holding: _Outer = _Outer(_Wrapped(_show_words(_words(2))))


def _fn19() -> None:
    global _held
    _held = _Wrapped('y')


_from_receiver: str = _held.read(_fn19)
_t_1 = _holding.inner


def _fn20() -> None:
    global _holding
    _holding = _Outer(_Wrapped('y'))


_from_inner: str = _t_1.read(_fn20)


def _fn21() -> None:
    pass


_hook: _Hook = _fn21
_hooked: str = 'none'
_hook = _hook_of(_show_words(_words(2)))
_hook()


def _fn22() -> None:
    pass


_holder: _Holder = _Holder(_fn22)
_pressed: str = 'none'
_holder.on_press = _press_of(_show_words(_words(2)))
_holder.press()
_console.log(f'receivers {_from_receiver} {_from_inner} {_from_local_receiver()} {_hooked} {_pressed}')
_wrapped_too: _Wrapped = _Wrapped(_show_words(_words(2)))
_mapped: _MappingProxyType[str, str] = _map_constructor((_Pair('a', _show_words(_words(2))),))
_told: str = _show_words(_words(2))
_told_static: str = _show_words(_words(2))
_chained: _Outer = _Outer(_Wrapped(_show_words(_words(2))))
_count: int = 1
_keeps: _Keeps = _Keeper()


def _fn23() -> None:
    global _wrapped_too
    _wrapped_too = _Wrapped('y')


_from_object: str = _kept_wrapped(_wrapped_too, _fn23)


def _fn24() -> None:
    global _mapped
    _mapped = _map_constructor(())


_from_map: str = _kept_mapped(_mapped, _fn24)


def _fn25() -> None:
    global _told
    _told = 'z'


_from_interface: str = _keeps.keep(_told, _fn25)


def _fn26() -> None:
    global _told_static
    _told_static = 'z'


_from_static: str = _Keeper.kept(_told_static, _fn26)
_t_2 = _chained.inner.s


def _fn27() -> None:
    global _chained
    _chained = _Outer(_Wrapped('y'))


_from_chain: str = _kept_text(_t_2, _fn27)


@_adapt_generator_factory
def _fn28(do_await: _Callable[[_Future[_Any]], _Any], /) -> _Generator[_Any, _Any, None]:
    g = _show_words(_words(2))
    def fn29() -> None:
        nonlocal g
        g = 'z'
    got = _kept_text(g, fn29)
    i = 0
    while i < 1:
        yield got
        i = _int_add(i, 1)


_from_generator: str = _stepped(_generated(_fn28))


def _fn29() -> None:
    global _count
    _count = 2


_from_count: int = _kept_count(_count, _fn29)
_going: bool = True
_listed: str = _show_words(_words(2))
_replaced: str = _show_words(_words(2))
_letter_w: _Regex = _CodePoints('w').compiled()
_t_4: bool
_t_4 = _going
if _t_4:
    _t_3 = (_listed,)
    def _fn30() -> None:
        global _listed
        _listed = 'z'
    _t_4 = _kept_length(_t_3, _fn30) == 1
_from_list_item: bool = _t_4
_t_5: str
if _going:
    def _fn31(m: _Match, /) -> str:
        global _replaced
        _replaced = 'z'
        return 'W'
    _t_5 = _letter_w.replace(_replaced, _fn31)
else:
    _t_5 = 'none'
_from_regex: str = _t_5
_console.log(f'more arguments {_from_object} {_from_map} {_from_interface} {_from_static} {_from_chain} {_from_generator} {_from_nested()} {_from_count} {_boolean_to_string(_from_list_item)} {_from_regex}')
_t: _MutableSequence[int] = list((3, 1, 2))


def _fn32(a: int, z: int, /) -> int:
    _list_builder_set(_t, 0, 99)
    return _int_sub(a, z)


_list_builder_sort(_cast('list[_Any]', _t), _fn32)
_u: _MutableSequence[int] = list((3, 1, 2))


def _fn33(a: int, z: int, /) -> int:
    last = _list_builder_remove_last(_u)
    _u.append(_int_add(last, 10))
    return _int_sub(a, z)


_list_builder_sort(_cast('list[_Any]', _u), _fn33)
_console.log(f'same length {_show(_t)} {_show(_u)}')
_s: _MutableSequence[int] = list((3, 1, 2))


def _fn34(a: int, z: int, /) -> int:
    if len(_s) < 40:
        _s.append(0)
    return _int_sub(a, z)


_list_builder_sort(_cast('list[_Any]', _s), _fn34)
_console.log(f'sorted {len(_s)}')
