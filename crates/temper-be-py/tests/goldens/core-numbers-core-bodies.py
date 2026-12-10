from collections.abc import Sequence as _Sequence
from temper_core import (
    LoggingConsole as _LoggingConsole,
    boolean_to_string as _boolean_to_string,
    float64_from_bits as _float64_from_bits,
    float64_max as _float64_max,
    float64_min as _float64_min,
    float64_near as _float64_near,
    float64_to_bits as _float64_to_bits,
    float64_to_int_unsafe as _float64_to_int_unsafe,
    float_cmp as _float_cmp,
    float_eq as _float_eq,
    int64_add as _int64_add,
    int64_mul as _int64_mul,
    int64_negate as _int64_negate,
    int64_sub as _int64_sub,
    int_add as _int_add,
    int_mul as _int_mul,
    int_negate as _int_negate,
    int_signum as _int_signum,
    int_sub as _int_sub,
    int_to_string as _int_to_string,
    list_join as _list_join,
    listed_reduce_from_index as _listed_reduce_from_index,
)

__all__ = ()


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


def _float64_round_to_float32(float64: float, /) -> float:
    return _float64_from_float32_bits(_float64_to_float32_bits(float64))


def _from(index: int, /) -> int:
    return _listed_reduce_from_index(_digits, 100, index, lambda s, n: _int_add(_int_mul(s, 10), n))


def _bits_hex(x: float, /) -> str:
    return _int_to_string(_float64_to_bits(x), 16)


def _back_from_bits(x: float, /) -> bool:
    return _float_eq(_float64_from_bits(_float64_to_bits(x)), x)


_console: _LoggingConsole = _LoggingConsole(__name__)
_one: int = 1
_big: int = _int_mul(2147483647, _one)
_small: int = _int_mul(_int_negate(-2147483648), _one)
_console.log(f'{_int_add(_big, 1)} {_int_sub(_small, 1)} {_int_add(_one, 1)} {_int_sub(_one, 1)} {_int_add(_small, 1)} {_int_sub(_big, 1)}')
_one64: int = _one
_big64: int = _int64_mul(9223372036854775807, _one64)
_small64: int = _int64_sub(_int64_negate(_big64), _one64)
_console.log(f'{str(_int64_add(_big64, 1))} {str(_int64_sub(_small64, 1))} {str(_int64_sub(_one64, 1))}')
_console.log(f'{str(_int64_mul(_big64, _int64_add(_one64, _one64)))} {str(_int64_sub(_small64, _one64))} {str(_int64_mul(_small64, _small64))}')
_zero: int = _int_sub(_one, _one)
_console.log(f'{_int_signum(_big)} {_int_signum(_small)} {_int_signum(_zero)} {_int_signum(_one)} {_int_signum(_int_sub(_zero, _one))} {_int_signum(_int_add(_small, 1))}')
_digits: _Sequence[int] = (1, 2, 3)
_console.log(f'{_from(0)} {_from(1)} {_from(3)} {_from(7)}')
_inf: float = 1e308 * 10.0
_nan: float = _inf - _inf
_ninf: float = 0.0 - _inf
_console.log(f'{_boolean_to_string(_float64_near(_nan, _nan))} {_boolean_to_string(_float64_near(_inf, _inf))} {_boolean_to_string(_float64_near(_ninf, _ninf))} {_boolean_to_string(_float64_near(_nan, 1.0))} {_boolean_to_string(_float64_near(1.0, _nan))}')
_console.log(f'{_boolean_to_string(_float64_near(_inf, 1.0))} {_boolean_to_string(_float64_near(_inf, _ninf))} {_boolean_to_string(_float64_near(_inf, 1.0, 0.0, 0.0))} {_boolean_to_string(_float64_near(_inf, _inf, 0.0, 0.0))} {_boolean_to_string(_float64_near(_inf, 1.0, 1.0, _inf))} {_boolean_to_string(_float64_near(1.0, _ninf, 1.0, _inf))}')
_console.log(f'{_boolean_to_string(_float64_near(1.0, 1.5, _nan, 1.0))} {_boolean_to_string(_float64_near(1.0, 1.5, 1.0, _nan))} {_boolean_to_string(_float64_near(1.0, 1.0, _nan, _nan))} {_boolean_to_string(_float64_near(-0.0, 0.0, 0.0, 0.0))}')
_console.log(f'{_boolean_to_string(_float64_near(1.0, 1.0 + 1e-10))} {_boolean_to_string(_float64_near(1.0, 1.1))} {_boolean_to_string(_float64_near(1.0, 1.1, 0.2))} {_boolean_to_string(_float64_near(0.0, 1e-300, 1e-9, 1e-12))}')
_console.log(f'{_boolean_to_string(_float_eq(_float64_max(_nan, 1.0), _nan))} {_boolean_to_string(_float_eq(_float64_max(1.0, _nan), _nan))} {_boolean_to_string(_float_eq(_float64_min(_nan, 1.0), _nan))} {_boolean_to_string(_float_eq(_float64_min(1.0, _nan), _nan))}')
_bits_of: _Sequence[float] = (1.5, -0.0, 2.0 ** -1074.0, _inf)
_console.log(_list_join(_bits_of, ' ', lambda x: _bits_hex(x)))
_console.log(_list_join(_bits_of, ' ', lambda x: _boolean_to_string(_back_from_bits(x))))
_read32: float = _float64_from_float32_bits(1051372203)
_rounded32: float = _float64_round_to_float32(0.3333333333333333)
_console.log(f'{_bits_hex(_read32)} {_bits_hex(_rounded32)}')
_console.log(_bits_hex(_nan))
_console.log(str(_listed_reduce_from_index(_digits, 0, -1, lambda s, n: _int_add(s, 1))))
