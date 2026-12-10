from collections.abc import Callable as _Callable, Sequence as _Sequence
from temper_core import (
    LoggingConsole as _LoggingConsole,
    boolean_to_string as _boolean_to_string,
    bytes_builder_append_f32_be as _bytes_builder_append_f32_be,
    bytes_builder_append_f32_le as _bytes_builder_append_f32_le,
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
    bytes_builder_set_u16_be as _bytes_builder_set_u16_be,
    bytes_builder_set_u8 as _bytes_builder_set_u8,
    bytes_concat as _bytes_concat,
    bytes_get as _bytes_get,
    bytes_get_f32_be as _bytes_get_f32_be,
    bytes_get_f32_le as _bytes_get_f32_le,
    bytes_get_f64_be as _bytes_get_f64_be,
    bytes_get_f64_le as _bytes_get_f64_le,
    bytes_get_i16_le as _bytes_get_i16_le,
    bytes_get_i32_be as _bytes_get_i32_be,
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
    float64_to_string as _float64_to_string,
    float_eq as _float_eq,
    int64_sub as _int64_sub,
    int_add as _int_add,
    int_sub as _int_sub,
    int_to_string as _int_to_string,
    list_get as _list_get,
    string_from_utf8 as _string_from_utf8,
    string_from_utf8_lossy as _string_from_utf8_lossy,
    string_get as _string_get,
    string_next as _string_next,
    string_to_utf8 as _string_to_utf8,
)

__all__ = ()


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


def _built(f: _Callable[[bytearray], None], /) -> bytes:
    b = bytearray()
    f(b)
    return bytes(b)


def _codes(s: str, /) -> str:
    out = ['']
    i = 0
    while len(s) > i:
        c = _string_get(s, i)
        i = _string_next(s, i)
        out.append(f' {_int_to_string(c, 16)}')
    return ''.join(out)


def _bad(values: _Sequence[int], /) -> bytes:
    def fn(b: bytearray, /) -> None:
        length = len(values)
        i = 0
        while i < length:
            v = _list_get(values, i)
            i = _int_add(i, 1)
            _bytes_builder_append_u8(b, v)
    return _built(fn)


_console: _LoggingConsole = _LoggingConsole(__name__)
_bytes2: bytes = bytes([0, 255, 127])
_bytes3: bytes = bytes([202, 254])
_bytes4: bytes = bytes([0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127, 128, 129, 130, 131, 132, 133, 134, 135, 136, 137, 138, 139, 140, 141, 142, 143, 144, 145, 146, 147, 148, 149, 150, 151, 152, 153, 154, 155, 156, 157, 158, 159, 160, 161, 162, 163, 164, 165, 166, 167, 168, 169, 170, 171, 172, 173, 174, 175, 176, 177, 178, 179, 180, 181, 182, 183, 184, 185, 186, 187, 188, 189, 190, 191, 192, 193, 194, 195, 196, 197, 198, 199, 200, 201, 202, 203, 204, 205, 206, 207, 208, 209, 210, 211, 212, 213, 214, 215, 216, 217, 218, 219, 220, 221, 222, 223, 224, 225, 226, 227, 228, 229, 230, 231, 232, 233, 234, 235, 236, 237, 238, 239, 240, 241, 242, 243, 244, 245, 246, 247, 248, 249, 250, 251, 252, 253, 254, 255])


def _fn(b: bytearray, /) -> None:
    _bytes_builder_append_u8(b, 97)
    _bytes_builder_append_u8(b, 98)
    _bytes_builder_append_u8(b, 99)


_abc: bytes = _built(_fn)


def _fn2(b: bytearray, /) -> None:
    _bytes_builder_append_utf8(b, 'abc')


_same: bytes = _built(_fn2)
_joined: bytes = _bytes_concat((_bytes_slice(_abc, 0, 1), _bytes_slice(_abc, 1, 3)))
_console.log(f'{len(_abc)} {_bytes_get(_abc, 0)} {_bytes_get(_abc, 2)} {_to_hex(_bytes_slice(_abc, 1, 9))} [{_to_hex(_bytes_slice(_abc, 2, 1))}]')
_console.log(f'{_boolean_to_string(_abc == _same)} {_boolean_to_string(_abc == _joined)} {_boolean_to_string(_abc == _bytes_slice(_abc, 0, 2))} {_boolean_to_string(_abc != _same)}')
_literal: bytes = _bytes2


def _fn3(b: bytearray, /) -> None:
    _bytes_builder_append_u8(b, 0)
    _bytes_builder_append_u8(b, 255)
    _bytes_builder_append_u8(b, 127)


_console.log(f'{_boolean_to_string(_literal == _built(_fn3))} {_to_hex(_bytes3)}')
_every: bytes = _bytes4
_t_3 = len(_every)
_t_2 = _bytes_get(_every, 0)
_t_1 = _bytes_get(_every, 127)
_t_0 = _bytes_get(_every, 255)


def _fn4(b: bytearray, /) -> None:
    i = 0
    while i < 256:
        _bytes_builder_append_u8(b, i)
        i = _int_add(i, 1)


_console.log(f'{_t_3} {_t_2} {_t_1} {_t_0} {_boolean_to_string(_every == _built(_fn4))}')
_b: bytearray = bytearray()
_bytes_builder_append_u8(_b, 1)
_first: bytes = bytes(_b)
_bytes_builder_set_u8(_b, 0, 2)
_bytes_builder_append_u16_be(_b, 0)
_bytes_builder_append_utf8(_b, 'hi')
_bytes_builder_set_u16_be(_b, 1, _int_sub(len(_b), 3))
_console.log(f'{_to_hex(_first)} {_to_hex(bytes(_b))}')


def _fn5(b: bytearray, /) -> None:
    _bytes_builder_append_u8(b, 0)
    _bytes_builder_append_u8(b, 255)
    _bytes_builder_append_i8(b, -128)
    _bytes_builder_append_i8(b, 127)


_console.log(_to_hex(_built(_fn5)))


def _fn6(b: bytearray, /) -> None:
    _bytes_builder_append_u16_be(b, 4660)
    _bytes_builder_append_u16_le(b, 4660)
    _bytes_builder_append_u16_le(b, 65535)


_console.log(_to_hex(_built(_fn6)))


def _fn7(b: bytearray, /) -> None:
    _bytes_builder_append_i16_be(b, -2)
    _bytes_builder_append_i16_le(b, -32768)
    _bytes_builder_append_i16_be(b, 32767)


_console.log(_to_hex(_built(_fn7)))
_int32_min: int = _int_sub(-2147483647, 1)


def _fn8(b: bytearray, /) -> None:
    _bytes_builder_append_i32_be(b, _int32_min)
    _bytes_builder_append_i32_le(b, _int32_min)
    _bytes_builder_append_i32_be(b, 2147483647)


_console.log(_to_hex(_built(_fn8)))


def _fn9(b: bytearray, /) -> None:
    _bytes_builder_append_u32_be(b, 4294967295)
    _bytes_builder_append_u32_le(b, 16909060)


_console.log(_to_hex(_built(_fn9)))
_int64_min: int = _int64_sub(-9223372036854775807, 1)


def _fn10(b: bytearray, /) -> None:
    _bytes_builder_append_i64_be(b, _int64_min)
    _bytes_builder_append_i64_le(b, 9223372036854775807)


_console.log(_to_hex(_built(_fn10)))


def _fn11(b: bytearray, /) -> None:
    _bytes_builder_append_u64_bits_be(b, -1)
    _bytes_builder_append_u64_bits_le(b, 72623859790382856)


_console.log(_to_hex(_built(_fn11)))


def _fn12(b: bytearray, /) -> None:
    _bytes_builder_append_u8(b, 128)
    _bytes_builder_append_u16_le(b, 65534)
    _bytes_builder_append_u32_be(b, 4294967295)
    _bytes_builder_append_i64_le(b, _int64_min)
    _bytes_builder_append_u64_bits_be(b, -1)


_w: bytes = _built(_fn12)
_console.log(f'{_bytes_get_u8(_w, 0)} {_bytes_get_i8(_w, 0)} {_bytes_get_u16_le(_w, 1)} {_bytes_get_i16_le(_w, 1)} {_bytes_get_u16_be(_w, 1)}')
_console.log(f'{str(_bytes_get_u32_be(_w, 3))} {_bytes_get_i32_be(_w, 3)} {str(_bytes_get_u32_le(_w, 3))}')
_console.log(f'{str(_bytes_get_i64_le(_w, 7))} {str(_bytes_get_i64_be(_w, 7))} {str(_bytes_get_u64_bits_be(_w, 15))} {str(_bytes_get_u64_bits_le(_w, 15))}')
_two: float = 2.0
_largest: float = (_two - _two ** -23.0) * _two ** 127.0


def _fn13(b: bytearray, /) -> None:
    _bytes_builder_append_f32_be(b, 0.3333333333333333)
    _bytes_builder_append_f32_be(b, 1.0 + _two ** -24.0)
    _bytes_builder_append_f32_be(b, 1.0 + 3.0 * _two ** -24.0)
    _bytes_builder_append_f32_be(b, _largest)
    _bytes_builder_append_f32_be(b, _largest + _two ** 102.0)
    _bytes_builder_append_f32_be(b, _largest + _two ** 103.0)
    _bytes_builder_append_f32_le(b, -0.0)
    _bytes_builder_append_f32_be(b, float('inf'))
    _bytes_builder_append_f32_be(b, -float('inf'))
    _bytes_builder_append_f32_be(b, float('nan'))


_f32_s: bytes = _built(_fn13)
_i = 0
while _i < len(_f32_s):
    _console.log(_to_hex(_bytes_slice(_f32_s, _i, _int_add(_i, 4))))
    _i = _int_add(_i, 4)
_console.log(f'{_float64_to_string(_bytes_get_f32_be(_f32_s, 0))} {_boolean_to_string(_float_eq(_bytes_get_f32_be(_f32_s, 12), _largest))} {_float64_to_string(_bytes_get_f32_le(_f32_s, 24))} {_float64_to_string(_bytes_get_f32_be(_f32_s, 36))}')


def _fn14(b: bytearray, /) -> None:
    _bytes_builder_append_f64_be(b, 1.5)
    _bytes_builder_append_f64_le(b, -0.0)
    _bytes_builder_append_f64_be(b, float('nan'))


_f64_s: bytes = _built(_fn14)
_console.log(_to_hex(_f64_s))
_console.log(f'{_float64_to_string(_bytes_get_f64_be(_f64_s, 0))} {_float64_to_string(_bytes_get_f64_le(_f64_s, 8))} {_float64_to_string(_bytes_get_f64_be(_f64_s, 16))}')
_text: str = 'Aé€😀'
_utf8: bytes = _string_to_utf8(_text)
_string = f'{_to_hex(_utf8)} '
_t_4: str
try:
    _t_4 = _string_from_utf8(_utf8)
except Exception:
    _t_4 = 'invalid'
_console.log(_string + _boolean_to_string(_t_4 == _text))
_list = ((192, 175), (237, 160, 128), (244, 144, 128, 128), (226, 130))
_length = len(_list)
_i2 = 0
while _i2 < _length:
    _input = _list_get(_list, _i2)
    _i2 = _int_add(_i2, 1)
    _bytes = _bad(_input)
    _value = f'{_to_hex(_bytes)}: '
    _t_5: str
    try:
        _t_5 = _string_from_utf8(_bytes)
    except Exception:
        _t_5 = 'invalid'
    _console.log(_value + _t_5 + _codes(_string_from_utf8_lossy(_bytes)))
_lossy: str = _string_from_utf8_lossy(_bad((225, 128, 226, 240, 145, 146, 241, 191, 65)))
_console.log(f'lossy:{_codes(_lossy)}')
_both_bad: bytearray = bytearray()
_bytes_builder_append_u8(_both_bad, 0)
_bytes_builder_set_u8(_both_bad, 5, 300)
