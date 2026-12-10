from collections.abc import Sequence as _Sequence
from temper_core import (
    LoggingConsole as _LoggingConsole,
    boolean_to_string as _boolean_to_string,
    float64_from_bits as _float64_from_bits,
    float64_from_float32_bits as _float64_from_float32_bits,
    float64_max as _float64_max,
    float64_min as _float64_min,
    float64_near as _float64_near,
    float64_round_to_float32 as _float64_round_to_float32,
    float64_to_bits as _float64_to_bits,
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
