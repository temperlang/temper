from collections.abc import (
    MutableSequence as _MutableSequence,
    Sequence as _Sequence,
)
from temper_core import (
    LoggingConsole as _LoggingConsole,
    boolean_to_string as _boolean_to_string,
    bytes_builder_append_f32_be as _bytes_builder_append_f32_be,
    bytes_builder_append_f32_le as _bytes_builder_append_f32_le,
    bytes_builder_append_f64_be as _bytes_builder_append_f64_be,
    bytes_builder_append_i16_le as _bytes_builder_append_i16_le,
    bytes_builder_append_i32_be as _bytes_builder_append_i32_be,
    bytes_builder_append_i32_le as _bytes_builder_append_i32_le,
    bytes_builder_append_i64_le as _bytes_builder_append_i64_le,
    bytes_builder_append_i8 as _bytes_builder_append_i8,
    bytes_builder_append_u16_be as _bytes_builder_append_u16_be,
    bytes_builder_append_u16_le as _bytes_builder_append_u16_le,
    bytes_builder_append_u32_be as _bytes_builder_append_u32_be,
    bytes_builder_append_u32_le as _bytes_builder_append_u32_le,
    bytes_builder_append_u64_bits_be as _bytes_builder_append_u64_bits_be,
    bytes_builder_append_u64_bits_le as _bytes_builder_append_u64_bits_le,
    bytes_builder_append_u8 as _bytes_builder_append_u8,
    bytes_builder_set_u8 as _bytes_builder_set_u8,
    bytes_get as _bytes_get,
    bytes_get_f32_be as _bytes_get_f32_be,
    bytes_get_f32_le as _bytes_get_f32_le,
    bytes_get_f64_be as _bytes_get_f64_be,
    bytes_get_i16_le as _bytes_get_i16_le,
    bytes_get_i32_be as _bytes_get_i32_be,
    bytes_get_i32_le as _bytes_get_i32_le,
    bytes_get_i64_le as _bytes_get_i64_le,
    bytes_get_i8 as _bytes_get_i8,
    bytes_get_u16_be as _bytes_get_u16_be,
    bytes_get_u16_le as _bytes_get_u16_le,
    bytes_get_u32_be as _bytes_get_u32_be,
    bytes_get_u32_le as _bytes_get_u32_le,
    bytes_get_u64_bits_le as _bytes_get_u64_bits_le,
    bytes_get_u8 as _bytes_get_u8,
    bytes_slice as _bytes_slice,
    float64_round_to_float32 as _float64_round_to_float32,
    float64_to_string as _float64_to_string,
    float_cmp as _float_cmp,
    float_eq as _float_eq,
    int64_sub as _int64_sub,
    int_add as _int_add,
    int_mul as _int_mul,
    int_sub as _int_sub,
    int_to_string as _int_to_string,
    list_get as _list_get,
    list_map as _list_map,
)
from typing import ClassVar as _ClassVar

__all__ = ()


def _hex(b: bytes, /) -> str:
    out = ['']
    i = 0
    while i < len(b):
        v = _bytes_get(b, i)
        if v < 16:
            out.append('0')
        out.append(_int_to_string(v, 16))
        i = _int_add(i, 1)
    return ''.join(out)


def _bytes_of(values: _Sequence[int], /) -> bytes:
    b = bytearray()
    length = len(values)
    i = 0
    while i < length:
        v = _list_get(values, i)
        i = _int_add(i, 1)
        _bytes_builder_append_u8(b, v)
    return bytes(b)


class _Ints:
    __slots__ = ('_a', '_b', '_c', '_d', '_e', '_f', '_g', '_h')
    _a: int
    _b: int
    _c: int
    _d: int
    _e: int
    _f: int
    _g: int
    _h: int
    byte_size: _ClassVar[int]

    def __init__(self, /, a: int, b: int, c: int, d: int, e: int, f: int, g: int, h: int) -> None:
        if a < 0 or a > 255:
            raise BaseException(f'value {a} out of range for u8')
        self._a = a
        if b < -128 or b > 127:
            raise BaseException(f'value {b} out of range for i8')
        self._b = b
        if c < 0 or c > 65535:
            raise BaseException(f'value {c} out of range for u16')
        self._c = c
        if d < -32768 or d > 32767:
            raise BaseException(f'value {d} out of range for i16')
        self._d = d
        self._e = e
        self._f = f
        if g < 0 or g > 4294967295:
            raise BaseException(f'value {str(g)} out of range for u32')
        self._g = g
        if h < 0 or h > 4294967295:
            raise BaseException(f'value {str(h)} out of range for u32')
        self._h = h

    @property
    def a(self, /) -> int:
        return self._a

    @property
    def b(self, /) -> int:
        return self._b

    @property
    def c(self, /) -> int:
        return self._c

    @property
    def d(self, /) -> int:
        return self._d

    @property
    def e(self, /) -> int:
        return self._e

    @property
    def f(self, /) -> int:
        return self._f

    @property
    def g(self, /) -> int:
        return self._g

    @property
    def h(self, /) -> int:
        return self._h

    @staticmethod
    def encode_to(value: '_Ints', out: bytearray, /) -> None:
        _bytes_builder_append_u8(out, value._a)
        _bytes_builder_append_i8(out, value._b)
        _bytes_builder_append_u16_be(out, value._c)
        _bytes_builder_append_i16_le(out, value._d)
        _bytes_builder_append_i32_be(out, value._e)
        _bytes_builder_append_i32_le(out, value._f)
        _bytes_builder_append_u32_be(out, value._g)
        _bytes_builder_append_u32_le(out, value._h)

    @staticmethod
    def decode(bytes: bytes, offset: int, /) -> '_Ints':
        if offset < 0:
            raise BaseException(f'index {offset} out of bounds for length {len(bytes)}')
        if _int_sub(len(bytes), offset) < 22:
            _Ints._truncated()
        a2 = _bytes_get_u8(bytes, offset)
        b2 = _bytes_get_i8(bytes, _int_add(offset, 1))
        c2 = _bytes_get_u16_be(bytes, _int_add(offset, 2))
        d2 = _bytes_get_i16_le(bytes, _int_add(offset, 4))
        e2 = _bytes_get_i32_be(bytes, _int_add(offset, 6))
        f2 = _bytes_get_i32_le(bytes, _int_add(offset, 10))
        g2 = _bytes_get_u32_be(bytes, _int_add(offset, 14))
        h2 = _bytes_get_u32_le(bytes, _int_add(offset, 18))
        return _Ints(a2, b2, c2, d2, e2, f2, g2, h2)

    @staticmethod
    def decode_exact(bytes: bytes, /) -> '_Ints':
        if len(bytes) > 22:
            _Ints._extra_bytes()
        return _Ints.decode(bytes, 0)

    def encode(self, /) -> bytes:
        out = bytearray()
        _Ints.encode_to(self, out)
        return bytes(out)

    @staticmethod
    def _truncated() -> None:
        raise RuntimeError()

    @staticmethod
    def _extra_bytes() -> None:
        raise RuntimeError()


class _Wide:
    __slots__ = ('_a', '_b', '_c', '_d', '_e')
    _a: int
    _b: int
    _c: float
    _d: float
    _e: _Sequence[float]
    byte_size: _ClassVar[int]

    def __init__(self, /, a: int, b: int, c: float, d: float, e: _Sequence[float]) -> None:
        self._a = a
        self._b = b
        rounded = _float64_round_to_float32(c)
        if _float_cmp(rounded, 3.4028234663852886e38) > 0 and _float_cmp(c, rounded) < 0:
            raise BaseException(f'value {_float64_to_string(c)} out of range for f32')
        if _float_cmp(rounded, -3.4028234663852886e38) < 0 and _float_cmp(c, rounded) > 0:
            raise BaseException(f'value {_float64_to_string(c)} out of range for f32')
        self._c = rounded
        self._d = d
        if len(e) != 2:
            raise BaseException(f'Wide.e needs length 2, not {len(e)}')
        length = len(e)
        i = 0
        while i < length:
            e2 = _list_get(e, i)
            i = _int_add(i, 1)
            rounded2 = _float64_round_to_float32(e2)
            if _float_cmp(rounded2, 3.4028234663852886e38) > 0 and _float_cmp(e2, rounded2) < 0:
                raise BaseException(f'value {_float64_to_string(e2)} out of range for f32')
            if _float_cmp(rounded2, -3.4028234663852886e38) < 0 and _float_cmp(e2, rounded2) > 0:
                raise BaseException(f'value {_float64_to_string(e2)} out of range for f32')
        self._e = _list_map(e, lambda e2: _float64_round_to_float32(e2))

    @property
    def a(self, /) -> int:
        return self._a

    @property
    def b(self, /) -> int:
        return self._b

    @property
    def c(self, /) -> float:
        return self._c

    @property
    def d(self, /) -> float:
        return self._d

    @property
    def e(self, /) -> _Sequence[float]:
        return self._e

    @staticmethod
    def encode_to(value: '_Wide', out: bytearray, /) -> None:
        _bytes_builder_append_i64_le(out, value._a)
        _bytes_builder_append_u64_bits_le(out, value._b)
        _bytes_builder_append_f32_le(out, value._c)
        _bytes_builder_append_f64_be(out, value._d)
        list_ = value._e
        length = len(list_)
        i = 0
        while i < length:
            e2 = _list_get(list_, i)
            i = _int_add(i, 1)
            _bytes_builder_append_f32_be(out, e2)

    @staticmethod
    def decode(bytes: bytes, offset: int, /) -> '_Wide':
        if offset < 0:
            raise BaseException(f'index {offset} out of bounds for length {len(bytes)}')
        if _int_sub(len(bytes), offset) < 36:
            _Wide._truncated()
        a2 = _bytes_get_i64_le(bytes, offset)
        b2 = _bytes_get_u64_bits_le(bytes, _int_add(offset, 8))
        c2 = _bytes_get_f32_le(bytes, _int_add(offset, 16))
        d2 = _bytes_get_f64_be(bytes, _int_add(offset, 20))
        e_builder: _MutableSequence[float] = []
        i2 = 0
        while i2 < 2:
            item = _bytes_get_f32_be(bytes, _int_add(_int_add(offset, 28), _int_mul(i2, 4)))
            e_builder.append(item)
            i2 = _int_add(i2, 1)
        e2 = tuple(e_builder)
        return _Wide(a2, b2, c2, d2, e2)

    @staticmethod
    def decode_exact(bytes: bytes, /) -> '_Wide':
        if len(bytes) > 36:
            _Wide._extra_bytes()
        return _Wide.decode(bytes, 0)

    def encode(self, /) -> bytes:
        out = bytearray()
        _Wide.encode_to(self, out)
        return bytes(out)

    @staticmethod
    def _truncated() -> None:
        raise RuntimeError()

    @staticmethod
    def _extra_bytes() -> None:
        raise RuntimeError()


class _Point:
    __slots__ = ('_x', '_y')
    _x: int
    _y: int
    byte_size: _ClassVar[int]

    def __init__(self, /, x: int, y: int) -> None:
        if x < -32768 or x > 32767:
            raise BaseException(f'value {x} out of range for i16')
        self._x = x
        if y < -32768 or y > 32767:
            raise BaseException(f'value {y} out of range for i16')
        self._y = y

    @property
    def x(self, /) -> int:
        return self._x

    @property
    def y(self, /) -> int:
        return self._y

    @staticmethod
    def encode_to(value: '_Point', out: bytearray, /) -> None:
        _bytes_builder_append_i16_le(out, value._x)
        _bytes_builder_append_i16_le(out, value._y)

    @staticmethod
    def decode(bytes: bytes, offset: int, /) -> '_Point':
        if offset < 0:
            raise BaseException(f'index {offset} out of bounds for length {len(bytes)}')
        if _int_sub(len(bytes), offset) < 4:
            _Point._truncated()
        x2 = _bytes_get_i16_le(bytes, offset)
        y2 = _bytes_get_i16_le(bytes, _int_add(offset, 2))
        return _Point(x2, y2)

    @staticmethod
    def decode_exact(bytes: bytes, /) -> '_Point':
        if len(bytes) > 4:
            _Point._extra_bytes()
        return _Point.decode(bytes, 0)

    def encode(self, /) -> bytes:
        out = bytearray()
        _Point.encode_to(self, out)
        return bytes(out)

    @staticmethod
    def _truncated() -> None:
        raise RuntimeError()

    @staticmethod
    def _extra_bytes() -> None:
        raise RuntimeError()


class _Shape:
    __slots__ = ('_closed', '_id', '_origin', '_corners', '_tag', '_weights', '_flags')
    _closed: bool
    _id: int
    _origin: _Point
    _corners: _Sequence[_Point]
    _tag: bytes
    _weights: _Sequence[int]
    _flags: _Sequence[bool]
    byte_size: _ClassVar[int]

    def __init__(self, /, closed: bool, id: int, origin: _Point, corners: _Sequence[_Point], tag: bytes, weights: _Sequence[int], flags: _Sequence[bool]) -> None:
        self._closed = closed
        if id < 0 or id > 65535:
            raise BaseException(f'value {id} out of range for u16')
        self._id = id
        self._origin = origin
        if len(corners) != 2:
            raise BaseException(f'Shape.corners needs length 2, not {len(corners)}')
        self._corners = corners
        if len(tag) != 3:
            raise BaseException(f'Shape.tag needs length 3, not {len(tag)}')
        self._tag = tag
        if len(weights) != 3:
            raise BaseException(f'Shape.weights needs length 3, not {len(weights)}')
        length = len(weights)
        i = 0
        while i < length:
            e2 = _list_get(weights, i)
            i = _int_add(i, 1)
            if e2 < 0 or e2 > 65535:
                raise BaseException(f'value {e2} out of range for u16')
        self._weights = weights
        if len(flags) != 2:
            raise BaseException(f'Shape.flags needs length 2, not {len(flags)}')
        self._flags = flags

    @property
    def closed(self, /) -> bool:
        return self._closed

    @property
    def id(self, /) -> int:
        return self._id

    @property
    def origin(self, /) -> _Point:
        return self._origin

    @property
    def corners(self, /) -> _Sequence[_Point]:
        return self._corners

    @property
    def tag(self, /) -> bytes:
        return self._tag

    @property
    def weights(self, /) -> _Sequence[int]:
        return self._weights

    @property
    def flags(self, /) -> _Sequence[bool]:
        return self._flags

    @staticmethod
    def encode_to(value: '_Shape', out: bytearray, /) -> None:
        _bytes_builder_append_u8(out, 1 if value._closed else 0)
        i = 0
        while i < 2:
            _bytes_builder_append_u8(out, 0)
            i = _int_add(i, 1)
        _bytes_builder_append_u16_be(out, value._id)
        _bytes_builder_append_u8(out, 0)
        _Point.encode_to(value._origin, out)
        list_ = value._corners
        length = len(list_)
        i = 0
        while i < length:
            e = _list_get(list_, i)
            i = _int_add(i, 1)
            _Point.encode_to(e, out)
        out.extend(value._tag)
        list_2 = value._weights
        length = len(list_2)
        i = 0
        while i < length:
            e2 = _list_get(list_2, i)
            i = _int_add(i, 1)
            _bytes_builder_append_u16_le(out, e2)
        list_3 = value._flags
        length = len(list_3)
        i = 0
        while i < length:
            e3 = _list_get(list_3, i)
            i = _int_add(i, 1)
            _bytes_builder_append_u8(out, 1 if e3 else 0)
        _bytes_builder_append_u8(out, 0)

    @staticmethod
    def decode(bytes: bytes, offset: int, /) -> '_Shape':
        if offset < 0:
            raise BaseException(f'index {offset} out of bounds for length {len(bytes)}')
        if _int_sub(len(bytes), offset) < _Shape.byte_size:
            _Shape._truncated()
        byte = _bytes_get_u8(bytes, offset)
        if byte > 1:
            _Shape._bad_boolean()
        closed2 = byte == 1
        id2 = _bytes_get_u16_be(bytes, _int_add(offset, 3))
        if _bytes_get_u8(bytes, _int_add(offset, 5)) != 0:
            _Shape._bad_padding()
        origin2 = _Point.decode(bytes, _int_add(offset, 6))
        corners_builder: _MutableSequence[_Point] = []
        i2 = 0
        while i2 < 2:
            item = _Point.decode(bytes, _int_add(_int_add(_int_add(offset, 6), _Point.byte_size), _int_mul(i2, _Point.byte_size)))
            corners_builder.append(item)
            i2 = _int_add(i2, 1)
        corners2 = tuple(corners_builder)
        tag2 = _bytes_slice(bytes, _int_add(_int_add(offset, 6), _int_mul(_Point.byte_size, 3)), _int_add(_int_add(_int_add(offset, 6), _int_mul(_Point.byte_size, 3)), 3))
        weights_builder: _MutableSequence[int] = []
        i3 = 0
        while i3 < 3:
            item2 = _bytes_get_u16_le(bytes, _int_add(_int_add(_int_add(offset, 9), _int_mul(_Point.byte_size, 3)), _int_mul(i3, 2)))
            weights_builder.append(item2)
            i3 = _int_add(i3, 1)
        weights2 = tuple(weights_builder)
        flags_builder: _MutableSequence[bool] = []
        i4 = 0
        while i4 < 2:
            byte2 = _bytes_get_u8(bytes, _int_add(_int_add(_int_add(offset, 15), _int_mul(_Point.byte_size, 3)), _int_mul(i4, 1)))
            if byte2 > 1:
                _Shape._bad_boolean()
            item3 = byte2 == 1
            flags_builder.append(item3)
            i4 = _int_add(i4, 1)
        flags2 = tuple(flags_builder)
        if _bytes_get_u8(bytes, _int_add(_int_add(offset, 17), _int_mul(_Point.byte_size, 3))) != 0:
            _Shape._bad_padding()
        return _Shape(closed2, id2, origin2, corners2, tag2, weights2, flags2)

    @staticmethod
    def decode_exact(bytes: bytes, /) -> '_Shape':
        if len(bytes) > _Shape.byte_size:
            _Shape._extra_bytes()
        return _Shape.decode(bytes, 0)

    def encode(self, /) -> bytes:
        out = bytearray()
        _Shape.encode_to(self, out)
        return bytes(out)

    @staticmethod
    def _truncated() -> None:
        raise RuntimeError()

    @staticmethod
    def _extra_bytes() -> None:
        raise RuntimeError()

    @staticmethod
    def _bad_boolean() -> None:
        raise RuntimeError()

    @staticmethod
    def _bad_padding() -> None:
        raise RuntimeError()


def _try_shape(b: bytes, /) -> str:
    decoded: _Shape | None
    try:
        decoded = _Shape.decode(b, 0)
    except Exception:
        decoded = None
    if decoded is None:
        return 'failed'
    else:
        return _hex(decoded.encode())


def _changed(at: int, value: int, /) -> bytes:
    b = bytearray()
    b.extend(_shape_bytes)
    _bytes_builder_set_u8(b, at, value)
    return bytes(b)


class _Marker:
    __slots__ = ()
    byte_size: _ClassVar[int]

    @staticmethod
    def encode_to(value: '_Marker', out: bytearray, /) -> None:
        pass

    @staticmethod
    def decode(bytes: bytes, offset: int, /) -> '_Marker':
        if offset < 0:
            raise BaseException(f'index {offset} out of bounds for length {len(bytes)}')
        if _int_sub(len(bytes), offset) < 0:
            _Marker._truncated()
        return _Marker()

    @staticmethod
    def decode_exact(bytes: bytes, /) -> '_Marker':
        if len(bytes) > 0:
            _Marker._extra_bytes()
        return _Marker.decode(bytes, 0)

    def encode(self, /) -> bytes:
        out = bytearray()
        _Marker.encode_to(self, out)
        return bytes(out)

    @staticmethod
    def _truncated() -> None:
        raise RuntimeError()

    @staticmethod
    def _extra_bytes() -> None:
        raise RuntimeError()


class _Ihdr:
    __slots__ = ('_width', '_height', '_bit_depth', '_color_type', '_compression_method', '_filter_method', '_interlace_method')
    _width: int
    _height: int
    _bit_depth: int
    _color_type: int
    _compression_method: int
    _filter_method: int
    _interlace_method: int
    byte_size: _ClassVar[int]

    def __init__(self, /, width: int, height: int, bit_depth: int, color_type: int, compression_method: int, filter_method: int, interlace_method: int) -> None:
        if width < 0 or width > 4294967295:
            raise BaseException(f'value {str(width)} out of range for u32')
        self._width = width
        if height < 0 or height > 4294967295:
            raise BaseException(f'value {str(height)} out of range for u32')
        self._height = height
        if bit_depth < 0 or bit_depth > 255:
            raise BaseException(f'value {bit_depth} out of range for u8')
        self._bit_depth = bit_depth
        if color_type < 0 or color_type > 255:
            raise BaseException(f'value {color_type} out of range for u8')
        self._color_type = color_type
        if compression_method < 0 or compression_method > 255:
            raise BaseException(f'value {compression_method} out of range for u8')
        self._compression_method = compression_method
        if filter_method < 0 or filter_method > 255:
            raise BaseException(f'value {filter_method} out of range for u8')
        self._filter_method = filter_method
        if interlace_method < 0 or interlace_method > 255:
            raise BaseException(f'value {interlace_method} out of range for u8')
        self._interlace_method = interlace_method

    @property
    def width(self, /) -> int:
        return self._width

    @property
    def height(self, /) -> int:
        return self._height

    @property
    def bit_depth(self, /) -> int:
        return self._bit_depth

    @property
    def color_type(self, /) -> int:
        return self._color_type

    @property
    def compression_method(self, /) -> int:
        return self._compression_method

    @property
    def filter_method(self, /) -> int:
        return self._filter_method

    @property
    def interlace_method(self, /) -> int:
        return self._interlace_method

    @staticmethod
    def encode_to(value: '_Ihdr', out: bytearray, /) -> None:
        _bytes_builder_append_u32_be(out, value._width)
        _bytes_builder_append_u32_be(out, value._height)
        _bytes_builder_append_u8(out, value._bit_depth)
        _bytes_builder_append_u8(out, value._color_type)
        _bytes_builder_append_u8(out, value._compression_method)
        _bytes_builder_append_u8(out, value._filter_method)
        _bytes_builder_append_u8(out, value._interlace_method)

    @staticmethod
    def decode(bytes: bytes, offset: int, /) -> '_Ihdr':
        if offset < 0:
            raise BaseException(f'index {offset} out of bounds for length {len(bytes)}')
        if _int_sub(len(bytes), offset) < 13:
            _Ihdr._truncated()
        width2 = _bytes_get_u32_be(bytes, offset)
        height2 = _bytes_get_u32_be(bytes, _int_add(offset, 4))
        bit_depth2 = _bytes_get_u8(bytes, _int_add(offset, 8))
        color_type2 = _bytes_get_u8(bytes, _int_add(offset, 9))
        compression_method2 = _bytes_get_u8(bytes, _int_add(offset, 10))
        filter_method2 = _bytes_get_u8(bytes, _int_add(offset, 11))
        interlace_method2 = _bytes_get_u8(bytes, _int_add(offset, 12))
        return _Ihdr(width2, height2, bit_depth2, color_type2, compression_method2, filter_method2, interlace_method2)

    @staticmethod
    def decode_exact(bytes: bytes, /) -> '_Ihdr':
        if len(bytes) > 13:
            _Ihdr._extra_bytes()
        return _Ihdr.decode(bytes, 0)

    def encode(self, /) -> bytes:
        out = bytearray()
        _Ihdr.encode_to(self, out)
        return bytes(out)

    @staticmethod
    def _truncated() -> None:
        raise RuntimeError()

    @staticmethod
    def _extra_bytes() -> None:
        raise RuntimeError()


def _ihdr_by_hand(h: _Ihdr, /) -> bytes:
    out = bytearray()
    _bytes_builder_append_u32_be(out, h.width)
    _bytes_builder_append_u32_be(out, h.height)
    _bytes_builder_append_u8(out, h.bit_depth)
    _bytes_builder_append_u8(out, h.color_type)
    _bytes_builder_append_u8(out, h.compression_method)
    _bytes_builder_append_u8(out, h.filter_method)
    _bytes_builder_append_u8(out, h.interlace_method)
    return bytes(out)


class _WasmPreamble:
    __slots__ = ('_magic', '_version')
    _magic: bytes
    _version: int
    byte_size: _ClassVar[int]

    def __init__(self, /, magic: bytes, version: int) -> None:
        if len(magic) != 4:
            raise BaseException(f'WasmPreamble.magic needs length 4, not {len(magic)}')
        self._magic = magic
        if version < 0 or version > 4294967295:
            raise BaseException(f'value {str(version)} out of range for u32')
        self._version = version

    @property
    def magic(self, /) -> bytes:
        return self._magic

    @property
    def version(self, /) -> int:
        return self._version

    @staticmethod
    def encode_to(value: '_WasmPreamble', out: bytearray, /) -> None:
        out.extend(value._magic)
        _bytes_builder_append_u32_le(out, value._version)

    @staticmethod
    def decode(bytes: bytes, offset: int, /) -> '_WasmPreamble':
        if offset < 0:
            raise BaseException(f'index {offset} out of bounds for length {len(bytes)}')
        if _int_sub(len(bytes), offset) < 8:
            _WasmPreamble._truncated()
        magic2 = _bytes_slice(bytes, offset, _int_add(offset, 4))
        version2 = _bytes_get_u32_le(bytes, _int_add(offset, 4))
        return _WasmPreamble(magic2, version2)

    @staticmethod
    def decode_exact(bytes: bytes, /) -> '_WasmPreamble':
        if len(bytes) > 8:
            _WasmPreamble._extra_bytes()
        return _WasmPreamble.decode(bytes, 0)

    def encode(self, /) -> bytes:
        out = bytearray()
        _WasmPreamble.encode_to(self, out)
        return bytes(out)

    @staticmethod
    def _truncated() -> None:
        raise RuntimeError()

    @staticmethod
    def _extra_bytes() -> None:
        raise RuntimeError()


def _is_wasm(b: bytes, /) -> bool:
    if len(b) >= _WasmPreamble.byte_size:
        t_0: _WasmPreamble
        try:
            t_0 = _WasmPreamble.decode(b, 0)
        except Exception:
            raise BaseException('panic')
        return t_0.magic == _wasm_magic
    else:
        return False


class _After:
    __slots__ = ('_n',)
    _n: int
    byte_size: _ClassVar[int]

    def __init__(self, /, n: int) -> None:
        if n < 0 or n > 65535:
            raise BaseException(f'value {n} out of range for u16')
        self._n = n

    @property
    def n(self, /) -> int:
        return self._n

    @staticmethod
    def encode_to(value: '_After', out: bytearray, /) -> None:
        _bytes_builder_append_u16_be(out, value._n)

    @staticmethod
    def decode(bytes: bytes, offset: int, /) -> '_After':
        if offset < 0:
            raise BaseException(f'index {offset} out of bounds for length {len(bytes)}')
        if _int_sub(len(bytes), offset) < 2:
            _After._truncated()
        n2 = _bytes_get_u16_be(bytes, offset)
        return _After(n2)

    @staticmethod
    def decode_exact(bytes: bytes, /) -> '_After':
        if len(bytes) > 2:
            _After._extra_bytes()
        return _After.decode(bytes, 0)

    def encode(self, /) -> bytes:
        out = bytearray()
        _After.encode_to(self, out)
        return bytes(out)

    @staticmethod
    def _truncated() -> None:
        raise RuntimeError()

    @staticmethod
    def _extra_bytes() -> None:
        raise RuntimeError()


class _Before:
    __slots__ = ('_tag', '_after')
    _tag: int
    _after: _After
    byte_size: _ClassVar[int]

    def __init__(self, /, tag: int, after: _After) -> None:
        if tag < 0 or tag > 255:
            raise BaseException(f'value {tag} out of range for u8')
        self._tag = tag
        self._after = after

    @property
    def tag(self, /) -> int:
        return self._tag

    @property
    def after(self, /) -> _After:
        return self._after

    @staticmethod
    def encode_to(value: '_Before', out: bytearray, /) -> None:
        _bytes_builder_append_u8(out, value._tag)
        _After.encode_to(value._after, out)

    @staticmethod
    def decode(bytes: bytes, offset: int, /) -> '_Before':
        if offset < 0:
            raise BaseException(f'index {offset} out of bounds for length {len(bytes)}')
        if _int_sub(len(bytes), offset) < _Before.byte_size:
            _Before._truncated()
        tag2 = _bytes_get_u8(bytes, offset)
        after2 = _After.decode(bytes, _int_add(offset, 1))
        return _Before(tag2, after2)

    @staticmethod
    def decode_exact(bytes: bytes, /) -> '_Before':
        if len(bytes) > _Before.byte_size:
            _Before._extra_bytes()
        return _Before.decode(bytes, 0)

    def encode(self, /) -> bytes:
        out = bytearray()
        _Before.encode_to(self, out)
        return bytes(out)

    @staticmethod
    def _truncated() -> None:
        raise RuntimeError()

    @staticmethod
    def _extra_bytes() -> None:
        raise RuntimeError()


class _Padded:
    __slots__ = ('_flags',)
    _flags: _Sequence[bool]
    byte_size: _ClassVar[int]

    def __init__(self, /, flags: _Sequence[bool]) -> None:
        if len(flags) != 2:
            raise BaseException(f'Padded.flags needs length 2, not {len(flags)}')
        self._flags = flags

    @property
    def flags(self, /) -> _Sequence[bool]:
        return self._flags

    @staticmethod
    def encode_to(value: '_Padded', out: bytearray, /) -> None:
        i = 0
        while i < 3:
            _bytes_builder_append_u8(out, 0)
            i = _int_add(i, 1)
        list_ = value._flags
        length = len(list_)
        i = 0
        while i < length:
            e = _list_get(list_, i)
            i = _int_add(i, 1)
            _bytes_builder_append_u8(out, 1 if e else 0)
        i = 0
        while i < 2:
            _bytes_builder_append_u8(out, 0)
            i = _int_add(i, 1)

    @staticmethod
    def decode(bytes: bytes, offset: int, /) -> '_Padded':
        if offset < 0:
            raise BaseException(f'index {offset} out of bounds for length {len(bytes)}')
        if _int_sub(len(bytes), offset) < 7:
            _Padded._truncated()
        i2 = 0
        while i2 < 3:
            if _bytes_get_u8(bytes, _int_add(offset, i2)) != 0:
                _Padded._bad_padding()
            i2 = _int_add(i2, 1)
        flags_builder: _MutableSequence[bool] = []
        i3 = 0
        while i3 < 2:
            byte = _bytes_get_u8(bytes, _int_add(_int_add(offset, 3), _int_mul(i3, 1)))
            if byte > 1:
                _Padded._bad_boolean()
            item = byte == 1
            flags_builder.append(item)
            i3 = _int_add(i3, 1)
        flags2 = tuple(flags_builder)
        return _Padded(flags2)

    @staticmethod
    def decode_exact(bytes: bytes, /) -> '_Padded':
        if len(bytes) > 7:
            _Padded._extra_bytes()
        return _Padded.decode(bytes, 0)

    def encode(self, /) -> bytes:
        out = bytearray()
        _Padded.encode_to(self, out)
        return bytes(out)

    @staticmethod
    def _truncated() -> None:
        raise RuntimeError()

    @staticmethod
    def _extra_bytes() -> None:
        raise RuntimeError()

    @staticmethod
    def _bad_boolean() -> None:
        raise RuntimeError()

    @staticmethod
    def _bad_padding() -> None:
        raise RuntimeError()


def _padded_changed(at: int, /) -> str:
    b = bytearray()
    b.extend(_padded_bytes)
    _bytes_builder_set_u8(b, at, 9)
    decoded: _Padded | None
    try:
        decoded = _Padded.decode(bytes(b), 0)
    except Exception:
        decoded = None
    if decoded is None:
        return 'failed'
    else:
        return _hex(decoded.encode())


_console: _LoggingConsole = _LoggingConsole(__name__)
_Ints.byte_size = 22
_ints: _Ints = _Ints(255, -128, 65535, -2, -1, 258, 4294967295, 16909060)
_int_bytes: bytes = _ints.encode()
_console.log(f'Ints {_Ints.byte_size}: {_hex(_int_bytes)}')
_ints_back: _Ints
try:
    _ints_back = _Ints.decode_exact(_int_bytes)
except Exception:
    raise BaseException('panic')
_console.log(f'{_ints_back.a} {_ints_back.b} {_ints_back.c} {_ints_back.d} {_ints_back.e} {_ints_back.f} {str(_ints_back.g)} {str(_ints_back.h)}')
_Wide.byte_size = 36
_two: float = 2.0
_largest: float = (_two - _two ** -23.0) * _two ** 127.0
_int64_min: int = _int64_sub(-9223372036854775807, 1)
_wide: _Wide = _Wide(_int64_min, -1, 0.3333333333333333, 1.5, (_largest + _two ** 102.0, -0.0))
_wide_bytes: bytes = _wide.encode()
_console.log(f'Wide {_Wide.byte_size}: {_hex(_wide_bytes)}')
_top: float = _list_get(_wide.e, 0)
_console.log(f'{str(_wide.a)} {str(_wide.b)} {_float64_to_string(_wide.c)} {_boolean_to_string(_float_eq(_wide.c, 0.3333333333333333))} {_boolean_to_string(_float_eq(_top, _largest))}')
_wide_back: _Wide
try:
    _wide_back = _Wide.decode_exact(_wide_bytes)
except Exception:
    raise BaseException('panic')
_console.log(f'{_boolean_to_string(_wide_back.a == _wide.a)} {str(_wide_back.b)} {_boolean_to_string(_float_eq(_wide_back.c, _wide.c))} {_float64_to_string(_wide_back.d)} {_boolean_to_string(_float_eq(_list_get(_wide_back.e, 0), _list_get(_wide.e, 0)))} {_float64_to_string(_list_get(_wide_back.e, 1))}')
_nans: bytearray = bytearray()
_bytes_builder_append_i64_le(_nans, 0)
_bytes_builder_append_u64_bits_le(_nans, 0)
_bytes_builder_append_u32_le(_nans, 2143289345)
_bytes_builder_append_u64_bits_be(_nans, 9218868437227405313)
_bytes_builder_append_u32_be(_nans, 2143289345)
_bytes_builder_append_u32_be(_nans, 0)
_nan_bytes: bytes = bytes(_nans)
_nan_wide: _Wide
try:
    _nan_wide = _Wide.decode_exact(_nan_bytes)
except Exception:
    raise BaseException('panic')
_console.log(f'{_float64_to_string(_nan_wide.c)} {_float64_to_string(_nan_wide.d)} {_float64_to_string(_list_get(_nan_wide.e, 0))}')
_console.log(_hex(_nan_bytes))
_console.log(_hex(_nan_wide.encode()))
_console.log(_hex(_Wide(0, 0, float('nan'), float('nan'), (float('nan'), 0.0)).encode()))
_Point.byte_size = 4
_Shape.byte_size = _int_add(18, _int_mul(_Point.byte_size, 3))
_shape: _Shape = _Shape(True, 258, _Point(-1, 2), (_Point(1, 0), _Point(0, -2)), _bytes_of((65, 66, 67)), (1, 256, 65535), (False, True))
_shape_bytes: bytes = _shape.encode()
_console.log(f'Shape {_Shape.byte_size}: {_hex(_shape_bytes)}')
_shape_back: _Shape
try:
    _shape_back = _Shape.decode(_shape_bytes, 0)
except Exception:
    raise BaseException('panic')
_console.log(f'{_boolean_to_string(_shape_back.closed)} {_shape_back.id} {_shape_back.origin.x},{_shape_back.origin.y} {_list_get(_shape_back.corners, 1).y} {_hex(_shape_back.tag)} {_list_get(_shape_back.weights, 2)} {_boolean_to_string(_list_get(_shape_back.flags, 1))}')
_console.log(f'again: {_boolean_to_string(_shape_back.encode() == _shape_bytes)}')
_point: _Point
try:
    _point = _Point.decode(_bytes_of((9, 9, 1, 0, 2, 0)), 2)
except Exception:
    raise BaseException('panic')
_console.log(f'point at 2: {_point.x},{_point.y}')
_console.log(f'short: {_try_shape(_bytes_slice(_shape_bytes, 0, 29))}')
_t_0: str
try:
    _Point.decode(_int_bytes, len(_int_bytes))
    _t_0 = 'decoded'
except Exception:
    _t_0 = 'failed'
_console.log(f'at the end: {_t_0}')
_console.log(f'bad Boolean: {_try_shape(_changed(0, 2))}')
_console.log(f'checked padding: {_try_shape(_changed(5, 1))}')
_console.log(f'checked trailing padding: {_try_shape(_changed(29, 1))}')
_console.log(f'unchecked padding: {_try_shape(_changed(1, 7))}')
_longer: bytes = _bytes_of((1, 2, 3, 4, 5))
_t_1: str
try:
    _Point.decode_exact(_longer)
    _t_1 = 'decoded'
except Exception:
    _t_1 = 'failed'
_console.log(f'exact, extra byte: {_t_1}')
_t_2: _Point
try:
    _t_2 = _Point.decode(_longer, 0)
except Exception:
    raise BaseException('panic')
_console.log(f'prefix of longer: {_t_2.y}')
_Marker.byte_size = 0
_string = f'no bytes, at the end: {_Marker.byte_size} '
_t_3: str
try:
    _Marker.decode(_int_bytes, len(_int_bytes))
    _t_3 = 'decoded'
except Exception:
    _t_3 = 'failed'
_console.log(_string + _t_3)
_Ihdr.byte_size = 13
_chunk: bytes = _bytes_of((0, 0, 0, 64, 0, 0, 0, 78, 8, 6, 0, 0, 0))
_ihdr: _Ihdr
try:
    _ihdr = _Ihdr.decode_exact(_chunk)
except Exception:
    raise BaseException('panic')
_console.log(f'IHDR {_Ihdr.byte_size}: {str(_ihdr.width)} x {str(_ihdr.height)}, depth {_ihdr.bit_depth}, color type {_ihdr.color_type}, interlace {_ihdr.interlace_method}')
_console.log(f'{_hex(_ihdr.encode())} {_boolean_to_string(_ihdr.encode() == _ihdr_by_hand(_ihdr))} {_boolean_to_string(_ihdr.encode() == _chunk)}')
_WasmPreamble.byte_size = 8
_wasm_magic: bytes = _bytes_of((0, 97, 115, 109))
_module: bytes = _bytes_of((0, 97, 115, 109, 1, 0, 0, 0, 1, 4))
_preamble: _WasmPreamble
try:
    _preamble = _WasmPreamble.decode(_module, 0)
except Exception:
    raise BaseException('panic')
_console.log(f'wasm {_boolean_to_string(_is_wasm(_module))} {_boolean_to_string(_is_wasm(_chunk))} version {str(_preamble.version)}')
_console.log(_hex(_WasmPreamble(_preamble.magic, 1).encode()))
_After.byte_size = 2
_Before.byte_size = _int_add(1, _After.byte_size)
_before: _Before = _Before(1, _After(2))
_before_back: _Before
try:
    _before_back = _Before.decode_exact(_before.encode())
except Exception:
    raise BaseException('panic')
_console.log(f'Before {_Before.byte_size}: {_hex(_before.encode())} {_before_back.after.n}')
_Padded.byte_size = 7
_padded: _Padded = _Padded((True, False))
_padded_bytes: bytes = _padded.encode()
_console.log(f'Padded {_Padded.byte_size}: {_hex(_padded_bytes)}')
_console.log(f'wide checked padding: {_padded_changed(2)}')
_console.log(f'bad Boolean in a list: {_padded_changed(4)}')
_console.log(f'unchecked trailing padding: {_padded_changed(6)}')
_too_wide: _Ihdr = _Ihdr(4294967296, 78, 8, 6, 0, 0, 0)
_console.log(f'made {str(_too_wide.width)}')
