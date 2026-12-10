from abc import ABCMeta as _ABCMeta, abstractmethod as _abstractmethod
from collections.abc import Sequence as _Sequence
from temper_core import (
    LoggingConsole as _LoggingConsole,
    bytes_get as _bytes_get,
    int_add as _int_add,
    int_div as _int_div,
    int_to_string as _int_to_string,
    list_join as _list_join,
    list_map as _list_map,
    string_from_utf8 as _string_from_utf8,
    string_from_utf8_lossy as _string_from_utf8_lossy,
)

__all__ = (
    'keep',
    'keep_maybe',
    'held',
    'held_if',
    'held_hex',
    'Box',
    'same',
    'decoded',
    'keep_all',
    'kept_all_hex',
    'Packet',
    'Sink',
    'feed',
)


def _to_hex(b: bytes, /) -> str:
    out = ['']
    i = 0
    while i < len(b):
        v = _bytes_get(b, i)
        if v < 16:
            out.append('0')
        out.append(_int_to_string(v, 16))
        i = _int_add(i, 1)
    return ''.join(out)


def _keep_inner(data: bytes, /) -> None:
    global _kept
    _kept = data


def keep(data: bytes, /) -> None:
    _keep_inner(bytes(data))


def _keep_maybe_inner(data: bytes | None, /) -> None:
    global _kept
    if data is not None:
        _kept = data


def keep_maybe(data: bytes | None, /) -> None:
    _keep_maybe_inner(None if data is None else bytes(data))


def held() -> bytes:
    return _kept


def held_if(present: bool, /) -> bytes | None:
    if present:
        return _kept
    else:
        return None


def held_hex() -> str:
    return _to_hex(_kept)


class Box:
    __slots__ = ('_stored',)
    _stored: bytes

    def __init__(self, /, data: bytes) -> None:
        data = bytes(data)
        self._stored = data

    @property
    def bytes(self, /) -> bytes:
        return self._stored

    def hex(self, /) -> str:
        return _to_hex(self._stored)


def same(data: bytes, /) -> bytes:
    return data


def decoded(data: bytes, /) -> str:
    try:
        strict = _string_from_utf8(data)
    except Exception:
        strict = 'invalid'
    return f'{strict} {_string_from_utf8_lossy(data)}'


def _keep_all_inner(parts: _Sequence[bytes], /) -> None:
    global _kept_list
    _kept_list = parts


def keep_all(parts: _Sequence[bytes], /) -> None:
    _keep_all_inner(_list_map(parts, lambda element: bytes(element)))


def kept_all_hex() -> str:
    return _list_join(_kept_list, ',', lambda b: _to_hex(b))


class Packet:
    __slots__ = ('_payload',)
    _payload: bytes

    def __init__(self, /, payload: bytes) -> None:
        payload = bytes(payload)
        self._payload = payload

    @property
    def payload(self, /) -> bytes:
        return self._payload


class Sink(metaclass=_ABCMeta):
    __slots__ = ()

    @_abstractmethod
    def take(self, data: bytes, /) -> None:
        ...


def feed(sink: Sink, /) -> None:
    sink.take(_kept)


def _counted(one: int, /) -> int:
    n = 0
    def next() -> int:
        nonlocal n
        n = _int_add(n, 1)
        return n
    int32 = n
    t_0: int
    try:
        t_0 = _int_div(next(), one)
    except Exception:
        t_0 = 0
    return _int_add(int32, t_0)


def _thrown() -> int:
    n = 0
    def next() -> int:
        nonlocal n
        n = _int_add(n, 1)
        return n
    int32 = n
    t_0: int
    try:
        t_0 = next()
    except Exception:
        t_0 = 0
    return _int_add(int32, t_0)


_console: _LoggingConsole = _LoggingConsole(__name__)
_bytes: bytes = bytes([1, 2])
_kept: bytes = bytes(bytearray())
_kept_list: _Sequence[bytes] = ()
_keep_inner(_bytes)
_box: Box = Box(held())
_string = f'{held_hex()} {_box.hex()} '
_console.log(_string + str(len(_box.bytes if (_subject := held_if(True)) is None else _subject)))
_console.log(str(_counted(1)))
_console.log(str(_thrown()))
