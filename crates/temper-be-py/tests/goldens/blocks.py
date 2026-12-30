from collections.abc import (
    MutableSequence as _MutableSequence,
    Sequence as _Sequence,
)
from temper_core import (
    LabelPair as _LabelPair,
    LoggingConsole as _LoggingConsole,
    int_add as _int_add,
    int_mul as _int_mul,
    int_negate as _int_negate,
    list_get as _list_get,
)

__all__ = ()


def _helper() -> int:
    return 1


def _shadowed() -> int:
    t = 0
    helper = 5
    t = _int_add(t, helper)
    return _int_add(t, _helper())


def _redeclared() -> str:
    s = ''
    x = 1
    s = s + str(_int_add(x, 1))
    x2 = 'a'
    s = f'{s}{x2}b'
    return s


def _scoped(n: int, /) -> int:
    t = 0
    doubled = _int_mul(n, 2)
    t = _int_add(t, doubled)
    i = 0
    while i < n:
        t = _int_add(t, i)
        i = _int_add(i, 1)
    t = _int_add(t, 1)
    return t


def _counts() -> _Sequence[int]:
    return (1, 2, 3)


def _held() -> int:
    t = 0
    list_: _Sequence[int] = _counts()
    length = len(list_)
    i = 0
    while i < length:
        c = _list_get(list_, i)
        i = _int_add(i, 1)
        t = _int_add(t, c)
    b: _MutableSequence[int] = []
    while len(b) < 3:
        t = _int_add(t, 1)
        b.append(t)
    list_ = _counts()
    length = len(list_)
    i = 0
    with _LabelPair() as outer:
        while i < length:
            with outer.continuing:
                c = _list_get(list_, i)
                i = _int_add(i, 1)
                list_2 = _counts()
                length2 = len(list_2)
                i2 = 0
                while i2 < length2:
                    d = _list_get(list_2, i2)
                    i2 = _int_add(i2, 1)
                    if d > c:
                        outer.continue_()
                    if c == 3:
                        outer.break_()
                    t = _int_add(t, d)
    return t


def _chain(n: int, /) -> int:
    d: int
    if n == 0:
        d = 10
    elif n == 1:
        d = 11
    else:
        d = 12
    return _int_add(d, n)


def _again(n: int, /) -> int:
    d: int
    if n > 0:
        d = n
    else:
        d = _int_negate(n)
    d = _int_add(d, 1)
    return d


def _partial(n: int, /) -> int:
    total = 0
    d: int
    if n > 0:
        d = n
        total = _int_add(total, d)
    else:
        _console.log('none')
    return total


def _unset(n: int, /) -> int:
    d: int  # pyright: ignore[reportUnusedVariable]
    if n > 0:
        d = _int_mul(n, 2)  # pyright: ignore[reportUnusedVariable]
    else:
        _console.log('unset')
    return n


_console: _LoggingConsole = _LoggingConsole(__name__)
_console.log(f'shadowed {_shadowed()}')
_console.log(f'redeclared {_redeclared()}')
_console.log(f'scoped {_scoped(3)}')
_console.log(f'held {_held()}')
_console.log(f'chain {_chain(0)} {_chain(1)} {_chain(2)}')
_console.log(f'again {_again(2)} {_again(-3)}')
_console.log(f'partial {_partial(2)} {_partial(0)}')
_console.log(f'unset {_unset(3)} {_unset(0)}')
