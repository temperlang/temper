import builtins as _builtins
from collections.abc import Sequence as _Sequence
from temper_core import (
    arith_bit_shl32 as _arith_bit_shl32,
    arith_bit_shl64 as _arith_bit_shl64,
    arith_bit_ushr64 as _arith_bit_ushr64,
    arith_int_mod as _arith_int_mod,
    bytes_builder_append_u8 as _bytes_builder_append_u8,
    bytes_get as _bytes_get,
    bytes_get_f32_be as _bytes_get_f32_be,
    bytes_get_f32_le as _bytes_get_f32_le,
    bytes_get_f64_be as _bytes_get_f64_be,
    bytes_get_f64_le as _bytes_get_f64_le,
    bytes_get_i16_be as _bytes_get_i16_be,
    bytes_get_i16_le as _bytes_get_i16_le,
    bytes_get_i32_be as _bytes_get_i32_be,
    bytes_get_i32_le as _bytes_get_i32_le,
    bytes_get_i64_be as _bytes_get_i64_be,
    bytes_get_i64_le as _bytes_get_i64_le,
    bytes_get_i8 as _bytes_get_i8,
    bytes_get_u16_be as _bytes_get_u16_be,
    bytes_get_u16_le as _bytes_get_u16_le,
    bytes_get_u32_be as _bytes_get_u32_be,
    bytes_get_u32_le as _bytes_get_u32_le,
    bytes_get_u64_bits_be as _bytes_get_u64_bits_be,
    bytes_get_u64_bits_le as _bytes_get_u64_bits_le,
    bytes_get_u8 as _bytes_get_u8,
    bytes_slice as _bytes_slice,
    int64_add as _int64_add,
    int64_div as _int64_div,
    int64_mul as _int64_mul,
    int64_negate as _int64_negate,
    int64_sub as _int64_sub,
    int64_to_int32_unsafe as _int64_to_int32_unsafe,
    int_add as _int_add,
    int_mul as _int_mul,
    int_sub as _int_sub,
    list_get as _list_get,
    string_from_code_point as _string_from_code_point,
    string_get as _string_get,
    string_next as _string_next,
)

__all__ = (
    'zigzag_decode',
    'BytesReader',
    'append_uleb128',
    'zigzag_encode',
    'append_zigzag',
    'to_hex',
    'from_hex',
    'to_base64',
    'from_base64',
    'to_base64_url',
    'from_base64_url',
    'layout',
    'be',
    'le',
    'u8',
    'i8',
    'u16',
    'i16',
    'i32',
    'u32',
    'i64',
    'u64',
    'f32',
    'f64',
    'pad',
    'checked_pad',
    'count',
    'compare_unsigned',
    'div_unsigned',
    'rem_unsigned',
    'to_unsigned_string',
)


def _truncated() -> None:
    raise RuntimeError()


def _varint_too_long() -> None:
    raise RuntimeError()


def zigzag_decode(value: int, /) -> int:
    return _arith_bit_ushr64(value, 1) ^ _int64_negate(value & 1)


class BytesReader:
    __slots__ = ('_bytes', '_at')
    _bytes: bytes
    _at: int

    def __init__(self, /, bytes: bytes, position: int | None = None) -> None:
        bytes = _builtins.bytes(bytes)
        if position is None:
            position = 0
        if position < 0:
            raise BaseException(f'index {position} out of bounds for length {len(bytes)}')
        self._bytes = bytes
        self._at = position

    @property
    def position(self, /) -> int:
        return self._at

    @property
    def remaining(self, /) -> int:
        if self._at < len(self._bytes):
            return _int_sub(len(self._bytes), self._at)
        else:
            return 0

    def _take(self, count: int, /) -> int:
        if count < 0:
            raise BaseException(f'count {count} is negative')
        if count > self.remaining:
            _truncated()
        start = self._at
        self._at = _int_add(self._at, count)
        return start

    def read_u8(self, /) -> int:
        return _bytes_get_u8(self._bytes, self._take(1))

    def read_i8(self, /) -> int:
        return _bytes_get_i8(self._bytes, self._take(1))

    def read_u16_be(self, /) -> int:
        return _bytes_get_u16_be(self._bytes, self._take(2))

    def read_u16_le(self, /) -> int:
        return _bytes_get_u16_le(self._bytes, self._take(2))

    def read_i16_be(self, /) -> int:
        return _bytes_get_i16_be(self._bytes, self._take(2))

    def read_i16_le(self, /) -> int:
        return _bytes_get_i16_le(self._bytes, self._take(2))

    def read_i32_be(self, /) -> int:
        return _bytes_get_i32_be(self._bytes, self._take(4))

    def read_i32_le(self, /) -> int:
        return _bytes_get_i32_le(self._bytes, self._take(4))

    def read_u32_be(self, /) -> int:
        return _bytes_get_u32_be(self._bytes, self._take(4))

    def read_u32_le(self, /) -> int:
        return _bytes_get_u32_le(self._bytes, self._take(4))

    def read_i64_be(self, /) -> int:
        return _bytes_get_i64_be(self._bytes, self._take(8))

    def read_i64_le(self, /) -> int:
        return _bytes_get_i64_le(self._bytes, self._take(8))

    def read_u64_bits_be(self, /) -> int:
        return _bytes_get_u64_bits_be(self._bytes, self._take(8))

    def read_u64_bits_le(self, /) -> int:
        return _bytes_get_u64_bits_le(self._bytes, self._take(8))

    def read_f32_be(self, /) -> float:
        return _bytes_get_f32_be(self._bytes, self._take(4))

    def read_f32_le(self, /) -> float:
        return _bytes_get_f32_le(self._bytes, self._take(4))

    def read_f64_be(self, /) -> float:
        return _bytes_get_f64_be(self._bytes, self._take(8))

    def read_f64_le(self, /) -> float:
        return _bytes_get_f64_le(self._bytes, self._take(8))

    def read_bytes(self, count: int, /) -> bytes:
        start = self._take(count)
        return _bytes_slice(self._bytes, start, _int_add(start, count))

    def skip(self, count: int, /) -> None:
        self._take(count)

    def read_uleb128(self, /) -> int:
        result = 0
        shift = 0
        next = self._at
        more = True
        while more:
            if shift > 63:
                _varint_too_long()
            if next >= len(self._bytes):
                _truncated()
            byte = _bytes_get(self._bytes, next)
            next = _int_add(next, 1)
            group = byte & 127
            if shift == 63 and group > 1:
                _varint_too_long()
            result = _int64_add(result, _arith_bit_shl64(group, shift))
            shift = _int_add(shift, 7)
            more = byte >= 128
        self._at = next
        return result

    def read_zigzag(self, /) -> int:
        return zigzag_decode(self.read_uleb128())


def append_uleb128(builder: bytearray, value: int, /) -> None:
    rest = value
    more = True
    while more:
        group = _int64_to_int32_unsafe(rest & 127)
        rest = _arith_bit_ushr64(rest, 7)
        more = rest != 0
        if more:
            _bytes_builder_append_u8(builder, group | 128)
        else:
            _bytes_builder_append_u8(builder, group)


def zigzag_encode(value: int, /) -> int:
    return _arith_bit_shl64(value, 1) ^ value >> (63 & 63)


def append_zigzag(builder: bytearray, value: int, /) -> None:
    append_uleb128(builder, zigzag_encode(value))


def to_hex(bytes: bytes, /) -> str:
    out = ['']
    i = 0
    while i < len(bytes):
        byte = _bytes_get(bytes, i)
        try:
            out.append(_string_from_code_point(_list_get(_hex_digits, byte >> (4 & 31))))
        except Exception:
            raise BaseException('panic')
        try:
            out.append(_string_from_code_point(_list_get(_hex_digits, byte & 15)))
        except Exception:
            raise BaseException('panic')
        i = _int_add(i, 1)
    return ''.join(out)


def _hex_digit(c: int, /) -> int:
    if 48 <= c and c <= 57:
        return _int_sub(c, 48)
    elif 97 <= c and c <= 102:
        return _int_add(_int_sub(c, 97), 10)
    elif 65 <= c and c <= 70:
        return _int_add(_int_sub(c, 65), 10)
    else:
        return -1


def _bad_digit() -> None:
    raise RuntimeError()


def from_hex(text: str, /) -> bytes:
    out = bytearray()
    high = -1
    i = 0
    while len(text) > i:
        c = _string_get(text, i)
        i = _string_next(text, i)
        digit = _hex_digit(c)
        if digit < 0:
            _bad_digit()
        if high < 0:
            high = digit
        else:
            _bytes_builder_append_u8(out, _int_add(_int_mul(high, 16), digit))
            high = -1
    if high >= 0:
        _truncated()
    return bytes(out)


def _base64_char(value: int, url: bool, /) -> int:
    if value < 26:
        return _int_add(65, value)
    elif value < 52:
        return _int_sub(_int_add(97, value), 26)
    elif value < 62:
        return _int_sub(_int_add(48, value), 52)
    elif url:
        if value == 62:
            return 45
        else:
            return 95
    elif value == 62:
        return 43
    else:
        return 47


def _base64_value(c: int, url: bool, /) -> int:
    if 65 <= c and c <= 90:
        return _int_sub(c, 65)
    elif 97 <= c and c <= 122:
        return _int_add(_int_sub(c, 97), 26)
    elif 48 <= c and c <= 57:
        return _int_add(_int_sub(c, 48), 52)
    elif c == _base64_char(62, url):
        return 62
    elif c == _base64_char(63, url):
        return 63
    else:
        return -1


def _encode_base64(bytes: bytes, url: bool, /) -> str:
    out = ['']
    length = len(bytes)
    i = 0
    while i < length:
        left = _int_sub(length, i)
        b0 = _bytes_get(bytes, i)
        b1 = 0
        if left > 1:
            b1 = _bytes_get(bytes, _int_add(i, 1))
        b2 = 0
        if left > 2:
            b2 = _bytes_get(bytes, _int_add(i, 2))
        try:
            out.append(_string_from_code_point(_base64_char(b0 >> (2 & 31), url)))
        except Exception:
            raise BaseException('panic')
        try:
            out.append(_string_from_code_point(_base64_char(_arith_bit_shl32(b0 & 3, 4) | b1 >> (4 & 31), url)))
        except Exception:
            raise BaseException('panic')
        if left > 1:
            try:
                out.append(_string_from_code_point(_base64_char(_arith_bit_shl32(b1 & 15, 2) | b2 >> (6 & 31), url)))
            except Exception:
                raise BaseException('panic')
        elif not url:
            out.append('=')
        if left > 2:
            try:
                out.append(_string_from_code_point(_base64_char(b2 & 63, url)))
            except Exception:
                raise BaseException('panic')
        elif not url:
            out.append('=')
        i = _int_add(i, 3)
    return ''.join(out)


def _bad_padding() -> None:
    raise RuntimeError()


def _decode_base64(text: str, url: bool, /) -> bytes:
    out = bytearray()
    group = 0
    tail = 0
    pads = 0
    i = 0
    while len(text) > i:
        c = _string_get(text, i)
        i = _string_next(text, i)
        if not url and c == 61:
            pads = _int_add(pads, 1)
        else:
            value = _base64_value(c, url)
            if value < 0:
                _bad_digit()
            if pads > 0:
                _bad_padding()
            group = _arith_bit_shl32(group, 6) | value
            tail = _int_add(tail, 1)
            if tail == 4:
                _bytes_builder_append_u8(out, group >> (16 & 31))
                _bytes_builder_append_u8(out, group >> (8 & 31) & 255)
                _bytes_builder_append_u8(out, group & 255)
                group = 0
                tail = 0
    if tail == 1:
        _truncated()
    if not url and (_arith_int_mod(_int_add(tail, pads), 4) != 0 or (pads > 2 or pads > 0 and tail == 0)):
        _bad_padding()
    if tail == 2:
        if group & 15 != 0:
            _bad_padding()
        _bytes_builder_append_u8(out, group >> (4 & 31))
    elif tail == 3:
        if group & 3 != 0:
            _bad_padding()
        _bytes_builder_append_u8(out, group >> (10 & 31))
        _bytes_builder_append_u8(out, group >> (2 & 31) & 255)
    return bytes(out)


def to_base64(bytes: bytes, /) -> str:
    return _encode_base64(bytes, False)


def from_base64(text: str, /) -> bytes:
    return _decode_base64(text, False)


def to_base64_url(bytes: bytes, /) -> str:
    return _encode_base64(bytes, True)


def from_base64_url(text: str, /) -> bytes:
    return _decode_base64(text, True)


def compare_unsigned(a: int, b: int, /) -> int:
    x = a ^ _sign_bit
    y = b ^ _sign_bit
    if x < y:
        return -1
    elif x > y:
        return 1
    else:
        return 0


def div_unsigned(a: int, b: int, /) -> int:
    if b == 0:
        raise BaseException('division by zero')
    if b < 0:
        if compare_unsigned(a, b) < 0:
            return 0
        else:
            return 1
    elif a >= 0:
        try:
            return _int64_div(a, b)
        except Exception:
            raise BaseException('panic')
    else:
        t_0: int
        try:
            t_0 = _int64_div(_arith_bit_ushr64(a, 1), b)
        except Exception:
            raise BaseException('panic')
        quotient = _arith_bit_shl64(t_0, 1)
        rest = _int64_sub(a, _int64_mul(quotient, b))
        if compare_unsigned(rest, b) >= 0:
            return _int64_add(quotient, 1)
        else:
            return quotient


def rem_unsigned(a: int, b: int, /) -> int:
    return _int64_sub(a, _int64_mul(div_unsigned(a, b), b))


def to_unsigned_string(value: int, /) -> str:
    if value >= 0:
        return str(value)
    else:
        quotient = div_unsigned(value, 10)
        digit = _int64_sub(value, _int64_mul(quotient, 10))
        return str(quotient) + str(digit)


_hex_digits: _Sequence[int] = (48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 97, 98, 99, 100, 101, 102)
layout: str = 'layout'
be: str = 'be'
le: str = 'le'
u8: str = 'u8'
i8: str = 'i8'
u16: str = 'u16'
i16: str = 'i16'
i32: str = 'i32'
u32: str = 'u32'
i64: str = 'i64'
u64: str = 'u64'
f32: str = 'f32'
f64: str = 'f64'
pad: str = 'pad'
checked_pad: str = 'checkedPad'
count: str = 'count'
_sign_bit: int = _int64_sub(-9223372036854775807, 1)
