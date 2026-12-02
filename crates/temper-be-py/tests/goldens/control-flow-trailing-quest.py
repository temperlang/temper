from collections.abc import (
    Callable as _Callable,
    MutableSequence as _MutableSequence,
    Sequence as _Sequence,
)
from temper_core import (
    LoggingConsole as _LoggingConsole,
    boolean_to_string as _boolean_to_string,
    int_add as _int_add,
    int_mul as _int_mul,
    list_get as _list_get,
    string_count_between as _string_count_between,
    string_to_int32 as _string_to_int32,
)

__all__ = ()


class _Box:
    __slots__ = ('_label', '_inner')
    _label: str
    _inner: '_Box | None'

    def __init__(self, /, label: str, inner: '_Box | None') -> None:
        self._label = label
        self._inner = inner

    @property
    def label(self, /) -> str:
        return self._label

    @property
    def inner(self, /) -> '_Box | None':
        return self._inner

    @property
    def depth(self, /) -> int | None:
        t: '_Box'
        subject: '_Box | None' = self._inner
        if subject is None:
            return None
        else:
            t = subject
        return _int_add(t.label_length(), 1)

    def label_length(self, /) -> int:
        return _string_count_between(self._label, 0, len(self._label))


def _parse(s: str, /) -> int | None:
    return _string_to_int32(s)


def _sum(a: str, b: str, /) -> int | None:
    t: int
    subject: int | None = _parse(a)
    if subject is None:
        return None
    else:
        t = subject
    t2: int
    subject = _parse(b)
    if subject is None:
        return None
    else:
        t2 = subject
    return _int_add(t, t2)


def _inner_label(box: _Box | None, /) -> str | None:
    t: str
    subject: str | None = None if (subject2 := None if box is None else box.inner) is None else subject2.label
    if subject is None:
        return None
    else:
        t = subject
    return f'[{t}]'


def _first_digits(texts: _Sequence[str], /) -> _Sequence[int] | None:
    out: _MutableSequence[int] = []
    length = len(texts)
    i = 0
    while i < length:
        text = _list_get(texts, i)
        i = _int_add(i, 1)
        t: int
        subject: int | None = _parse(text)
        if subject is None:
            return None
        else:
            t = subject
        out.append(t)
    return tuple(out)


def _applied(s: str, f: _Callable[[int | None], int | None], /) -> str:
    return str(-1 if (subject := f(_parse(s))) is None else subject)


def _show(x: int | None, /) -> str:
    return str(-1 if x is None else x)


def _double(x: int | None, /) -> int | None:
    t: int
    if x is None:
        return None
    else:
        t = x
    return _int_mul(t, 2)


_console: _LoggingConsole = _LoggingConsole(__name__)
_console.log(f"sum: {_show(_sum('1', '2'))} {_show(_sum('1', 'x'))} {_show(_sum('y', '2'))}")
_box: _Box = _Box('outer', _Box('in', None))
_console.log(f"inner: {'none' if (_subject := _inner_label(_box)) is None else _subject} {'none' if (_subject2 := _inner_label(_box.inner)) is None else _subject2} {'none' if (_subject3 := _inner_label(None)) is None else _subject3}")
_console.log(f"depth: {_show(_box.depth)} {_show(_Box('leaf', None).depth)}")
_console.log(f"digits: {len(() if (_subject4 := _first_digits(('1', '2'))) is None else _subject4)} {_boolean_to_string(_first_digits(('1', 'z')) is None)}")
_console.log(f"literal: {_applied('4', _double)} {_applied('w', _double)}")
