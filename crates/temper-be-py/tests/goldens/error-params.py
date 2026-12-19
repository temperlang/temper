from abc import ABCMeta as _ABCMeta, abstractmethod as _abstractmethod
from collections.abc import (
    Callable as _Callable,
    MutableSequence as _MutableSequence,
    Sequence as _Sequence,
)
from temper_core import (
    LoggingConsole as _LoggingConsole,
    Pair as _Pair,
    int_add as _int_add,
    int_mul as _int_mul,
    int_sub as _int_sub,
    list_builder_add_all as _list_builder_add_all,
    list_builder_sort as _list_builder_sort,
    list_filter as _list_filter,
    list_get as _list_get,
    list_join as _list_join,
    list_map as _list_map,
    listed_reduce as _listed_reduce,
    listed_reduce_from as _listed_reduce_from,
    listed_sorted as _listed_sorted,
    map_constructor as _map_constructor,
    mapped_for_each as _mapped_for_each,
    mapped_to_list_with as _mapped_to_list_with,
    string_get as _string_get,
    string_next as _string_next,
)
from temper_std.regex import (
    CodePoints as _CodePoints,
    CodeRange as _CodeRange,
    CodeSet as _CodeSet,
    Match as _Match,
    Regex as _Regex,
    Repeat as _Repeat,
)
from types import MappingProxyType as _MappingProxyType
from typing import (
    Any as _Any,
    TypeAlias as _TypeAlias,
    TypeVar as _TypeVar,
    cast as _cast,
)

__all__ = ()

_T = _TypeVar('_T')
_R = _TypeVar('_R')


class _ErrorParamsError(Exception, metaclass=_ABCMeta):
    __slots__ = ()

    @property
    @_abstractmethod
    def message(self, /) -> str:
        ...

    def __str__(self, /) -> str:
        return self.message


class _Missing(_ErrorParamsError):
    __slots__ = ('_key',)
    _key: str

    def __init__(self, /, key: str) -> None:
        self._key = key

    @property
    def key(self, /) -> str:
        return self._key

    @property
    def message(self, /) -> str:
        return f'missing (key: {self._key})'


def _find(key: str, /) -> int:
    if key == 'one':
        return 1
    if key == 'two':
        return 2
    raise _Missing(key)


def _map_all(xs: _Sequence[_T], f: _Callable[[_T], _R], /) -> _Sequence[_R]:
    out: _MutableSequence[_R] = []
    length = len(xs)
    i = 0
    while i < length:
        x = _list_get(xs, i)
        i = _int_add(i, 1)
        out.append(f(x))
    return tuple(out)


def _found(keys: _Sequence[str], /) -> _Sequence[int]:
    return _map_all(keys, lambda k: _find(k))


def _shown(keys: _Sequence[str], /) -> str:
    ns: _Sequence[int]
    caught: _Missing | None = None
    held: _Sequence[int] | None = None
    try:
        held = _found(keys)
    except _Missing as failure:
        caught = failure
    if held is None:  # pyright: ignore[reportUnnecessaryComparison]
        assert caught is not None
        e = caught
        return f'missing {e.key}'
    else:
        ns = held
    return _list_join(ns, ',', lambda n: str(n))


def _applied(f: _Callable[[int], int], n: int, /) -> int:
    return f(n)


def _both(a: _Callable[[str], int], b: _Callable[[str], int], key: str, /) -> int:
    return _int_add(a(key), b(key))


class _Unknown(_ErrorParamsError):
    __slots__ = ('_word',)
    _word: str

    def __init__(self, /, word: str) -> None:
        self._word = word

    @property
    def word(self, /) -> str:
        return self._word

    @property
    def message(self, /) -> str:
        return f'unknown (word: {self._word})'


def _word(key: str, /) -> int:
    if key == 'ten':
        return 10
    raise _Unknown(key)


def _either(key: str, /) -> str:
    n: int
    caught: _ErrorParamsError | None = None
    held: int | None = None
    try:
        held = _both(lambda item: _find(item), lambda item: _word(item), key)
    except _ErrorParamsError as failure:
        caught = failure
    if held is None:  # pyright: ignore[reportUnnecessaryComparison]
        assert caught is not None
        e = caught
        t_1: str
        if isinstance(e, _Missing):
            t_1 = f'no {e.key}'
        else:
            t_0: str
            if isinstance(e, _Unknown):
                t_0 = f'unknown {e.word}'
            else:
                raise BaseException('panic')
            t_1 = t_0
        return t_1
    else:
        n = held
    return str(n)


def _parts(keys: _Sequence[str], /) -> str:
    found = _list_filter(keys, lambda k: _find(k) > 1)
    total = _listed_reduce_from(keys, 0, lambda n, k: _int_add(n, _find(k)))
    return f"{_list_join(found, ',', lambda k: k)} {total} {_list_join(keys, '+', lambda k: str(_find(k)))}"


def _reduced() -> str:
    def fn(a: str, b: str, /) -> str:
        if _find(b) > 0:
            return a + b
        else:
            return a
    return _listed_reduce(_ks, fn)


def _sorted_by_key() -> _Sequence[str]:
    return _listed_sorted(_ks, lambda a, b: _int_sub(_find(a), _find(b)))


def _sorted_here() -> None:
    b: _MutableSequence[str] = []
    _list_builder_add_all(b, _ks)
    _list_builder_sort(_cast('list[_Any]', b), lambda x, y: _int_sub(_find(y), _find(x)))


def _each() -> None:
    length = len(_ks)
    i = 0
    while i < length:
        k = _list_get(_ks, i)
        i = _int_add(i, 1)
        _console.log(f'each {_find(k)}')


def _codes() -> None:
    string = 'ox'
    i = 0
    while len(string) > i:
        c = _string_get(string, i)
        i = _string_next(string, i)
        _console.log(f"code {_find('one' if c == 111 else 'six')}")


def _entries() -> None:
    def fn(k: str, v: int, /) -> None:
        _console.log(f'entry {k} {v}')
    _mapped_for_each(_m, fn)
    def fn2(k: str, v: int, /) -> None:
        _console.log(f'entry {_find(k)} {v}')
    _mapped_for_each(_m, fn2)


def _listed() -> _Sequence[int]:
    return _mapped_to_list_with(_m, lambda k, v: _int_add(_find(k), v))


def _built() -> _MutableSequence[int]:
    return list(_mapped_to_list_with(_m, lambda k, v: _int_add(_find(k), v)))


class _Holder:
    __slots__ = ('_n',)
    _n: int

    def __init__(self, /, f: _Callable[[str], int], key: str) -> None:
        self._n = f(key)

    @property
    def n(self, /) -> int:
        return self._n


def _holding(key: str, /) -> _Holder:
    return _Holder(_find, key)


def _map_twice(xs: _Sequence[_T], f: _Callable[[_T], _T], /) -> _Sequence[_T]:
    once = _map_all(xs, f)
    return _list_map(once, f)


def _up_to_two(n: int, /) -> int:
    if n > 2:
        raise _Missing(str(n))
    return _int_add(n, 1)


_Step: _TypeAlias = _Callable[[int], int]
'Parameters: `x`.'
_PlainStep: _TypeAlias = _Callable[[int], int]
'Parameters: `x`.'


def _run_steps(steps: _Sequence[_Step], x: int, /) -> int:
    t = 0
    length = len(steps)
    i = 0
    while i < length:
        s = _list_get(steps, i)
        i = _int_add(i, 1)
        t = _int_add(t, s(x))
    return t


def _add_step(steps: _MutableSequence[_Step], f: _Step, /) -> None:
    steps.append(f)


def _apply_plain(f: _PlainStep, x: int, /) -> int:
    return f(x)


def _plus_one(n: int, /) -> int:
    return _int_add(n, 1)


def _keyed(text: str, /) -> str:
    t_0 = _Regex(_Repeat(_CodeSet((_CodeRange(97, 122),), False), 1, None, False))
    def fn(m: _Match, /) -> str:
        _console.log(f'seen {m.full.value}')
        return str(_find(m.full.value))
    return t_0.replace(text, fn)


def _bracketed(m: _Match, /) -> str:
    return f'<{m.full.value}>'


_console: _LoggingConsole = _LoggingConsole(__name__)
_doubled: _Sequence[int] = _map_all((1, 2, 3), lambda n: _int_mul(n, 2))
_safe: _Callable[[int], int] = lambda n: _int_add(n, 1)
_console.log(f"{_list_join(_doubled, ',', lambda n: str(n))} {_safe(1)}")
_named: _Sequence[int]
try:
    _named = _map_all(('two', 'one'), _find)
except _Missing:
    _named = ()
_console.log(f"{_shown(('one', 'two'))} {_shown(('one', 'six', 'ten'))} {len(_named)}")
_six: int
try:
    _six = _applied(lambda n: _int_mul(n, 3), 2)
except _Missing:
    _six = -1
_console.log(str(_six))
_twelve: int
try:
    _twelve = _both(_find, lambda k: 10, 'two')
except _Missing:
    _twelve = -1
_lost: int
try:
    _lost = _both(_find, _find, 'six')
except _Missing as _e:
    _console.log(f'lost {_e.key}')
    _lost = -1
_console.log(f'{_twelve} {_lost}')
_console.log(f"{_either('one')} {_either('ten')}")
_t_0: str
try:
    _t_0 = _parts(('one', 'two'))
except _Missing:
    _t_0 = '?'
_console.log(_t_0)
_t_1: str
try:
    _t_1 = _parts(('one', 'six'))
except _Missing as _e2:
    _t_1 = f'missing {_e2.key}'
_console.log(_t_1)
_console.log(_list_join(_listed_sorted((3, 1, 2), lambda a, b: _int_sub(a, b)), ',', lambda n: str(n)))
_ks: _Sequence[str] = ('one', 'two', 'six')
_m: _MappingProxyType[str, int] = _map_constructor((_Pair('one', 1), _Pair('six', 2)))
_safe_built: _MutableSequence[int] = list(_mapped_to_list_with(_m, lambda k, v: _int_mul(v, 10)))
_safe_built.append(30)
_t_2: str
try:
    _t_2 = _reduced()
except _Missing:
    _t_2 = 'r'
_t_3: int
try:
    _t_3 = len(_sorted_by_key())
except _Missing:
    _t_3 = -1
_console.log(f'{_t_2} {_t_3}')
try:
    _sorted_here()
except _Missing:
    _console.log('sort failed')
try:
    _each()
except _Missing:
    _console.log('each failed')
try:
    _codes()
except _Missing:
    _console.log('codes failed')
try:
    _entries()
except _Missing:
    _console.log('entries failed')
_t_4: int
try:
    _t_4 = len(_listed())
except _Missing:
    _t_4 = -2
_t_5: int
try:
    _t_5 = len(_built())
except _Missing:
    _t_5 = -3
_console.log(f"{_t_4} {_t_5} {_list_join(_safe_built, ',', lambda n: str(n))}")
_held: _Holder = _Holder(lambda k: 4, 'four')
_held_two: _Holder | None
try:
    _held_two = _holding('two')
except _Missing:
    _held_two = None
_held_six: _Holder | None
try:
    _held_six = _holding('six')
except _Missing as _e3:
    _console.log(f'missing {_e3.key}')
    _held_six = None
_console.log(f'{_held.n} {-1 if (_subject := None if _held_two is None else _held_two.n) is None else _subject} {-1 if (_subject2 := None if _held_six is None else _held_six.n) is None else _subject2}')
_bumped: _Sequence[int] = _list_map((1, 2), _safe)
_twice: _Sequence[int] = _map_twice((1, 2), _safe)
_failed: _Sequence[int]
try:
    _failed = _map_twice((1, 2), _up_to_two)
except _Missing as _e4:
    _console.log(f'missing {_e4.key}')
    _failed = ()
_console.log(f"{_list_join(_bumped, ',', lambda n: str(n))} {_list_join(_twice, ',', lambda n: str(n))} {len(_failed)}")
_step_list: _Sequence[_Step] = (_plus_one, (lambda n: _int_mul(n, 2)))
_step_builder: _MutableSequence[_Step] = []
_step_builder.append(_plus_one)
_add_step(_step_builder, lambda n: _int_mul(n, 10))
_console.log(f'steps {_run_steps(_step_list, 3)} {_run_steps(tuple(_step_builder), 1)} {len(_step_builder)}')
_failing_steps: _MutableSequence[_Step] = []
_add_step(_failing_steps, lambda n: _int_add(_find('three'), n))
_steps_failed: int
try:
    _steps_failed = _run_steps(tuple(_failing_steps), 0)
except _Missing as _e5:
    _console.log(f'missing {_e5.key}')
    _steps_failed = -1
_first_plain: _PlainStep = _list_get(_step_builder, 0)
_back_to_step: _Step = _first_plain
_as_mapper: _Callable[[int], int] = _first_plain
_mapped_once: _Sequence[int] = _list_map((1, 2), _first_plain)
_mapped_kept: _Sequence[int] = _list_map((3,), _as_mapper)
_mapper_plain: _PlainStep = _as_mapper
_console.log(f'converted {_first_plain(1)} {_apply_plain(_first_plain, 2)} {_back_to_step(3)} {_run_steps((_back_to_step, _first_plain), 0)} {_steps_failed}')
_console.log(f"mapped {_list_join(_mapped_once, ',', lambda n: str(n))} {_list_get(_mapped_kept, 0)} {_apply_plain(_mapper_plain, 5)}")
_all_keyed: str
try:
    _all_keyed = _keyed('one+two')
except _Missing:
    _all_keyed = '?'
_none_keyed: str
try:
    _none_keyed = _keyed('one+six+ten')
except _Missing as _e6:
    _none_keyed = f'missing {_e6.key}'
_plain: str = _Regex(_CodePoints('o')).replace('two', lambda m: '0')
_console.log(f"{_all_keyed} {_none_keyed} {_plain} {_Regex(_CodePoints('w')).replace('two', _bracketed)}")
