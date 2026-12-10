from collections.abc import Callable as _Callable, Sequence as _Sequence
from temper_core import (
    LoggingConsole as _LoggingConsole,
    boolean_to_string as _boolean_to_string,
    bytes_builder_append_f64_be as _bytes_builder_append_f64_be,
    bytes_builder_append_f64_le as _bytes_builder_append_f64_le,
    bytes_builder_append_i16_be as _bytes_builder_append_i16_be,
    bytes_builder_append_i16_le as _bytes_builder_append_i16_le,
    bytes_builder_append_i32_be as _bytes_builder_append_i32_be,
    bytes_builder_append_i32_le as _bytes_builder_append_i32_le,
    bytes_builder_append_i64_be as _bytes_builder_append_i64_be,
    bytes_builder_append_i64_le as _bytes_builder_append_i64_le,
    bytes_builder_append_i8 as _bytes_builder_append_i8,
    bytes_builder_append_u16_be as _bytes_builder_append_u16_be,
    bytes_builder_append_u16_le as _bytes_builder_append_u16_le,
    bytes_builder_append_u32_be as _bytes_builder_append_u32_be,
    bytes_builder_append_u32_le as _bytes_builder_append_u32_le,
    bytes_builder_append_u64_bits_be as _bytes_builder_append_u64_bits_be,
    bytes_builder_append_u64_bits_le as _bytes_builder_append_u64_bits_le,
    bytes_builder_append_u8 as _bytes_builder_append_u8,
    bytes_builder_append_utf8 as _bytes_builder_append_utf8,
    bytes_get as _bytes_get,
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
    float64_to_int_unsafe as _float64_to_int_unsafe,
    float64_to_string as _float64_to_string,
    float_cmp as _float_cmp,
    float_eq as _float_eq,
    from_valid_utf8 as _from_valid_utf8,
    int64_sub as _int64_sub,
    int_add as _int_add,
    int_sub as _int_sub,
    int_to_string as _int_to_string,
    list_get as _list_get,
    string_get as _string_get,
    string_next as _string_next,
)

__all__ = ()


def _float64_to_float32_bits(float64: float, /) -> int:
    if _float_eq(float64, float('nan')):
        return 2143289344
    sign = 0
    a = float64
    if _float_cmp(a, 0.0) < 0:
        sign = _int_sub(-2147483647, 1)
        a = -a
    p1 = 2.0
    p2 = p1 * p1
    p4 = p2 * p2
    p8 = p4 * p4
    p16 = p8 * p8
    p32 = p16 * p16
    p64 = p32 * p32
    p128 = p64 * p64
    if _float_cmp(a, p128) >= 0:
        return sign | 2139095040
    whole = p32 * p16 * p4
    if _float_cmp(a * p128, p2) < 0:
        units = a * p128 * p16 * p4 * p1
        return sign | _float64_to_int_unsafe(units + whole - whole)
    h1 = 0.5
    h2 = h1 * h1
    h4 = h2 * h2
    h8 = h4 * h4
    h16 = h8 * h8
    h32 = h16 * h16
    h64 = h32 * h32
    h128 = h64 * h64
    m = a * p128 * h2
    exponent = -126.0
    if _float_cmp(m, p128) >= 0:
        m = m * h128
        exponent = exponent + 128.0
    if _float_cmp(m, p64) >= 0:
        m = m * h64
        exponent = exponent + 64.0
    if _float_cmp(m, p32) >= 0:
        m = m * h32
        exponent = exponent + 32.0
    if _float_cmp(m, p16) >= 0:
        m = m * h16
        exponent = exponent + 16.0
    if _float_cmp(m, p8) >= 0:
        m = m * h8
        exponent = exponent + 8.0
    if _float_cmp(m, p4) >= 0:
        m = m * h4
        exponent = exponent + 4.0
    if _float_cmp(m, p2) >= 0:
        m = m * h2
        exponent = exponent + 2.0
    if _float_cmp(m, p1) >= 0:
        m = m * h1
        exponent = exponent + 1.0
    unit = p16 * p4 * p2 * p1
    significand = m * unit + whole - whole
    return sign | _float64_to_int_unsafe((exponent + 126.0) * unit + significand)


def _bytes_builder_append_f32_be(bytes_builder: bytearray, value: float, /) -> None:
    _bytes_builder_append_i32_be(bytes_builder, _float64_to_float32_bits(value))


def _bytes_builder_append_f32_le(bytes_builder: bytearray, value: float, /) -> None:
    _bytes_builder_append_i32_le(bytes_builder, _float64_to_float32_bits(value))


def _float64_from_float32_bits(bits: int, /) -> float:
    exponent = bits >> (23 & 31) & 255
    fraction = float(bits & 8388607)
    magnitude = float('inf')
    if exponent == 255 and not _float_eq(fraction, 0.0):
        return float('nan')
    if exponent != 255:
        p1 = 2.0
        p2 = p1 * p1
        p4 = p2 * p2
        p8 = p4 * p4
        p16 = p8 * p8
        p32 = p16 * p16
        p64 = p32 * p32
        p128 = p64 * p64
        h1 = 0.5
        h4 = h1 * h1 * h1 * h1
        h16 = h4 * h4 * h4 * h4
        h128 = h16 * h16 * h16 * h16 * h16 * h16 * h16 * h16
        scale = exponent
        magnitude = fraction
        if exponent != 0:
            magnitude = fraction + p16 * p4 * p2 * p1
            scale = _int_sub(scale, 1)
        magnitude = magnitude * (h128 * h16 * h4 * h1)
        if scale >= 128:
            magnitude = magnitude * p128
            scale = _int_sub(scale, 128)
        if scale >= 64:
            magnitude = magnitude * p64
            scale = _int_sub(scale, 64)
        if scale >= 32:
            magnitude = magnitude * p32
            scale = _int_sub(scale, 32)
        if scale >= 16:
            magnitude = magnitude * p16
            scale = _int_sub(scale, 16)
        if scale >= 8:
            magnitude = magnitude * p8
            scale = _int_sub(scale, 8)
        if scale >= 4:
            magnitude = magnitude * p4
            scale = _int_sub(scale, 4)
        if scale >= 2:
            magnitude = magnitude * p2
            scale = _int_sub(scale, 2)
        if scale >= 1:
            magnitude = magnitude * p1
    if bits < 0:
        return -magnitude
    else:
        return magnitude


def _bytes_get_f32_be(bytes: bytes, offset: int, /) -> float:
    return _float64_from_float32_bits(_bytes_get_i32_be(bytes, offset))


def _bytes_get_f32_le(bytes: bytes, offset: int, /) -> float:
    return _float64_from_float32_bits(_bytes_get_i32_le(bytes, offset))


def _utf8_sequence_length(bytes: bytes, at: int, /) -> int:
    lead = _bytes_get(bytes, at)
    if lead < 128:
        return 1
    length: int
    low = 128
    high = 191
    if 194 <= lead and lead <= 223:
        length = 2
    elif 224 <= lead and lead <= 239:
        length = 3
        if lead == 224:
            low = 160
        elif lead == 237:
            high = 159
    elif 240 <= lead and lead <= 244:
        length = 4
        if lead == 240:
            low = 144
        elif lead == 244:
            high = 143
    else:
        return -1
    available = _int_sub(len(bytes), at)
    if available < 2:
        return -1
    second = _bytes_get(bytes, _int_add(at, 1))
    if second < low or second > high:
        return -1
    if length == 2:
        return 2
    if available < 3:
        return -2
    third = _bytes_get(bytes, _int_add(at, 2))
    if third < 128 or third > 191:
        return -2
    if length == 3:
        return 3
    if available < 4:
        return -3
    fourth = _bytes_get(bytes, _int_add(at, 3))
    if fourth < 128 or fourth > 191:
        return -3
    return 4


def _utf8_valid_until(bytes: bytes, begin: int, /) -> int:
    end = len(bytes)
    at = begin
    while at < end:
        if _bytes_get(bytes, at) < 128:
            at = _int_add(at, 1)
        else:
            length = _utf8_sequence_length(bytes, at)
            if length < 0:
                return at
            at = _int_add(at, length)
    return end


def _string_from_utf8(bytes: bytes, /) -> str:
    end = len(bytes)
    if _utf8_valid_until(bytes, 0) < end:
        raise RuntimeError()
    return _from_valid_utf8(bytes, 0, end)


def _float64_round_to_float32(float64: float, /) -> float:
    return _float64_from_float32_bits(_float64_to_float32_bits(float64))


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


def _written(f: _Callable[[bytearray], None], /) -> bytes:
    b = bytearray()
    f(b)
    return bytes(b)


_console: _LoggingConsole = _LoggingConsole(__name__)
_bytes: bytes = bytes([0, 1, 127, 128, 255, 128, 255, 0, 1, 127])
_bytes2: bytes = bytes([0, 0, 0, 0, 0, 1, 1, 0, 18, 52, 52, 18, 127, 255, 255, 127, 128, 0, 0, 128, 255, 255, 255, 255])
_bytes3: bytes = bytes([128, 0, 0, 128, 255, 255, 255, 255, 0, 0, 0, 0, 0, 1, 1, 0, 127, 255, 255, 127])
_bytes4: bytes = bytes([128, 0, 0, 0, 0, 0, 0, 128, 255, 255, 255, 255, 255, 255, 255, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 0, 0, 0, 18, 52, 86, 120, 120, 86, 52, 18, 127, 255, 255, 255, 255, 255, 255, 127])
_bytes5: bytes = bytes([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 0, 0, 0, 18, 52, 86, 120, 120, 86, 52, 18, 128, 0, 0, 0, 0, 0, 0, 128, 255, 255, 255, 255, 255, 255, 255, 255])
_bytes6: bytes = bytes([128, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 128, 128, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 128, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 1, 35, 69, 103, 137, 171, 205, 239, 239, 205, 171, 137, 103, 69, 35, 1, 1, 35, 69, 103, 137, 171, 205, 239, 239, 205, 171, 137, 103, 69, 35, 1, 127, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 127, 127, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 127])
_bytes7: bytes = bytes([0, 0, 0, 0, 0, 0, 0, 0, 128, 0, 0, 0, 0, 0, 0, 128, 63, 128, 0, 0, 0, 0, 128, 63, 191, 192, 0, 0, 0, 0, 192, 191, 62, 170, 170, 171, 171, 170, 170, 62, 127, 127, 255, 255, 255, 255, 127, 127, 0, 128, 0, 0, 0, 0, 128, 0, 0, 0, 0, 1, 1, 0, 0, 0, 127, 128, 0, 0, 0, 0, 128, 127, 255, 128, 0, 0, 0, 0, 128, 255, 127, 192, 0, 0, 0, 0, 192, 127])
_bytes8: bytes = bytes([0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 128, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 128, 63, 240, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 240, 63, 191, 248, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 248, 191, 63, 213, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 213, 63, 127, 239, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 239, 127, 0, 16, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 16, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 127, 240, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 240, 127, 255, 240, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 240, 255, 127, 248, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 248, 127])
_bytes9: bytes = bytes([65, 0, 127, 194, 128, 223, 191, 224, 160, 128, 237, 159, 191, 238, 128, 128, 239, 191, 189, 239, 191, 191, 240, 144, 128, 128, 244, 143, 191, 191])
_int32_min: int = _int_sub(-2147483647, 1)
_int64_min: int = _int64_sub(-9223372036854775807, 1)
_two: float = 2.0
_u8_s: _Sequence[int] = (0, 1, 127, 128, 255)
_i8_s: _Sequence[int] = (-128, -1, 0, 1, 127)
_u16_s: _Sequence[int] = (0, 1, 4660, 32767, 32768, 65535)
_i16_s: _Sequence[int] = (-32768, -1, 0, 1, 32767)
_i32_s: _Sequence[int] = (_int32_min, -1, 0, 1, 305419896, 2147483647)
_u32_s: _Sequence[int] = (0, 1, 305419896, 2147483648, 4294967295)
_i64_s: _Sequence[int] = (_int64_min, -1, 0, 1, 81985529216486895, 9223372036854775807)
_f32_s: _Sequence[float] = (0.0, -0.0, 1.0, -1.5, 0.3333333333333333, (_two - _two ** -23.0) * _two ** 127.0, _two ** -126.0, _two ** -149.0, float('inf'), -float('inf'), float('nan'))
_f64_s: _Sequence[float] = (0.0, -0.0, 1.0, -1.5, 0.3333333333333333, (_two - _two ** -52.0) * _two ** 1023.0, _two ** -1022.0, _two ** -1074.0, float('inf'), -float('inf'), float('nan'))
_text: str = 'A\x00\x7f\x80߿ࠀ퟿�￿𐀀􏿿'


def _fn(b: bytearray, /) -> None:
    length = len(_u8_s)
    i = 0
    while i < length:
        v = _list_get(_u8_s, i)
        i = _int_add(i, 1)
        _bytes_builder_append_u8(b, v)
    length = len(_i8_s)
    i = 0
    while i < length:
        v = _list_get(_i8_s, i)
        i = _int_add(i, 1)
        _bytes_builder_append_i8(b, v)


_t_7 = _written(_fn)


def _fn2(b: bytearray, /) -> None:
    length = len(_u16_s)
    i = 0
    while i < length:
        v = _list_get(_u16_s, i)
        i = _int_add(i, 1)
        _bytes_builder_append_u16_be(b, v)
        _bytes_builder_append_u16_le(b, v)


_t_6 = _written(_fn2)


def _fn3(b: bytearray, /) -> None:
    length = len(_i16_s)
    i = 0
    while i < length:
        v = _list_get(_i16_s, i)
        i = _int_add(i, 1)
        _bytes_builder_append_i16_be(b, v)
        _bytes_builder_append_i16_le(b, v)


_t_5 = _written(_fn3)


def _fn4(b: bytearray, /) -> None:
    length = len(_i32_s)
    i = 0
    while i < length:
        v = _list_get(_i32_s, i)
        i = _int_add(i, 1)
        _bytes_builder_append_i32_be(b, v)
        _bytes_builder_append_i32_le(b, v)


_t_4 = _written(_fn4)


def _fn5(b: bytearray, /) -> None:
    length = len(_u32_s)
    i = 0
    while i < length:
        v = _list_get(_u32_s, i)
        i = _int_add(i, 1)
        _bytes_builder_append_u32_be(b, v)
        _bytes_builder_append_u32_le(b, v)


_t_3 = _written(_fn5)


def _fn6(b: bytearray, /) -> None:
    length = len(_i64_s)
    i = 0
    while i < length:
        v = _list_get(_i64_s, i)
        i = _int_add(i, 1)
        _bytes_builder_append_i64_be(b, v)
        _bytes_builder_append_i64_le(b, v)
        _bytes_builder_append_u64_bits_be(b, v)
        _bytes_builder_append_u64_bits_le(b, v)


_t_2 = _written(_fn6)


def _fn7(b: bytearray, /) -> None:
    length = len(_f32_s)
    i = 0
    while i < length:
        v = _list_get(_f32_s, i)
        i = _int_add(i, 1)
        _bytes_builder_append_f32_be(b, v)
        _bytes_builder_append_f32_le(b, v)


_t_1 = _written(_fn7)


def _fn8(b: bytearray, /) -> None:
    length = len(_f64_s)
    i = 0
    while i < length:
        v = _list_get(_f64_s, i)
        i = _int_add(i, 1)
        _bytes_builder_append_f64_be(b, v)
        _bytes_builder_append_f64_le(b, v)


_t_0 = _written(_fn8)


def _fn9(b: bytearray, /) -> None:
    _bytes_builder_append_utf8(b, _text)


_groups: _Sequence[bytes] = (_t_7, _t_6, _t_5, _t_4, _t_3, _t_2, _t_1, _t_0, _written(_fn9))
_length = len(_groups)
_i2 = 0
while _i2 < _length:
    _g = _list_get(_groups, _i2)
    _i2 = _int_add(_i2, 1)
    _console.log(_to_hex(_g))
_goldens: _Sequence[bytes] = (_bytes, _bytes2, _bytes3, _bytes4, _bytes5, _bytes6, _bytes7, _bytes8, _bytes9)
_same: bool = True
_i = 0
while _i < len(_groups):
    _same = _same and _list_get(_groups, _i) == _list_get(_goldens, _i)
    _i = _int_add(_i, 1)
_console.log(f'same {_boolean_to_string(_same)}')
_line: list[str] = ['']
_g0: bytes = _list_get(_goldens, 0)
_at = 0
while _at < 5:
    _line.append(f' {_bytes_get_u8(_g0, _at)}')
    _at = _int_add(_at, 1)
_at2 = 5
while _at2 < 10:
    _line.append(f' {_bytes_get_i8(_g0, _at2)}')
    _at2 = _int_add(_at2, 1)
_console.log(f"u8 i8:{''.join(_line)}")
_g1: bytes = _list_get(_goldens, 1)
_u16_line: list[str] = ['']
_at3 = 0
while _at3 < len(_g1):
    _u16_line.append(f' {_bytes_get_u16_be(_g1, _at3)}/{_bytes_get_u16_le(_g1, _int_add(_at3, 2))}')
    _at3 = _int_add(_at3, 4)
_console.log(f"u16:{''.join(_u16_line)}")
_g2: bytes = _list_get(_goldens, 2)
_i16_line: list[str] = ['']
_at4 = 0
while _at4 < len(_g2):
    _i16_line.append(f' {_bytes_get_i16_be(_g2, _at4)}/{_bytes_get_i16_le(_g2, _int_add(_at4, 2))}')
    _at4 = _int_add(_at4, 4)
_console.log(f"i16:{''.join(_i16_line)}")
_g3: bytes = _list_get(_goldens, 3)
_i32_line: list[str] = ['']
_at5 = 0
while _at5 < len(_g3):
    _i32_line.append(f' {_bytes_get_i32_be(_g3, _at5)}/{_bytes_get_i32_le(_g3, _int_add(_at5, 4))}')
    _at5 = _int_add(_at5, 8)
_console.log(f"i32:{''.join(_i32_line)}")
_g4: bytes = _list_get(_goldens, 4)
_u32_line: list[str] = ['']
_at6 = 0
while _at6 < len(_g4):
    _u32_line.append(f' {str(_bytes_get_u32_be(_g4, _at6))}/{str(_bytes_get_u32_le(_g4, _int_add(_at6, 4)))}')
    _at6 = _int_add(_at6, 8)
_console.log(f"u32:{''.join(_u32_line)}")
_g5: bytes = _list_get(_goldens, 5)
_i64_line: list[str] = ['']
_at7 = 0
while _at7 < len(_g5):
    _i64_line.append(f' {str(_bytes_get_i64_be(_g5, _at7))}/{str(_bytes_get_i64_le(_g5, _int_add(_at7, 8)))}/{str(_bytes_get_u64_bits_be(_g5, _int_add(_at7, 16)))}/{str(_bytes_get_u64_bits_le(_g5, _int_add(_at7, 24)))}')
    _at7 = _int_add(_at7, 32)
_console.log(f"i64 u64:{''.join(_i64_line)}")
_g6: bytes = _list_get(_goldens, 6)


def _fn10(b: bytearray, /) -> None:
    at = 0
    while at < len(_g6):
        _bytes_builder_append_f32_be(b, _bytes_get_f32_be(_g6, at))
        _bytes_builder_append_f32_le(b, _bytes_get_f32_le(_g6, _int_add(at, 4)))
        at = _int_add(at, 8)


_f32_back: bytes = _written(_fn10)
_g7: bytes = _list_get(_goldens, 7)


def _fn11(b: bytearray, /) -> None:
    at = 0
    while at < len(_g7):
        _bytes_builder_append_f64_be(b, _bytes_get_f64_be(_g7, at))
        _bytes_builder_append_f64_le(b, _bytes_get_f64_le(_g7, _int_add(at, 8)))
        at = _int_add(at, 16)


_f64_back: bytes = _written(_fn11)
_console.log(f'f32 {_boolean_to_string(_f32_back == _g6)} {_float64_to_string(_bytes_get_f32_be(_g6, 16))} {_float64_to_string(_bytes_get_f32_le(_g6, 28))} f64 {_boolean_to_string(_f64_back == _g7)} {_float64_to_string(_bytes_get_f64_be(_g7, 48))}')
_decoded: str
try:
    _decoded = _string_from_utf8(_list_get(_goldens, 8))
except Exception:
    _decoded = 'invalid'
_codes: list[str] = ['']
_i3 = 0
while len(_decoded) > _i3:
    _c = _string_get(_decoded, _i3)
    _i3 = _string_next(_decoded, _i3)
    _codes.append(f' {_int_to_string(_c, 16)}')
_console.log(f"utf-8 {_boolean_to_string(_decoded == _text)}:{''.join(_codes)}")
_largest32: float = (_two - _two ** -23.0) * _two ** 127.0
_edges: _Sequence[float] = (0.3333333333333333, 1.0 + _two ** -24.0, 1.0 + 3.0 * _two ** -24.0, _largest32 + _two ** 102.0, _largest32 + _two ** 103.0, -0.0, float('inf'), -float('inf'), float('nan'))


def _fn12(b: bytearray, /) -> None:
    length = len(_edges)
    i = 0
    while i < length:
        x = _list_get(_edges, i)
        i = _int_add(i, 1)
        _bytes_builder_append_i32_be(b, _float64_to_float32_bits(x))


_console.log(_to_hex(_written(_fn12)))


def _fn13(b: bytearray, /) -> None:
    length = len(_edges)
    i = 0
    while i < length:
        x = _list_get(_edges, i)
        i = _int_add(i, 1)
        _bytes_builder_append_f64_be(b, _float64_round_to_float32(x))


_console.log(_to_hex(_written(_fn13)))
