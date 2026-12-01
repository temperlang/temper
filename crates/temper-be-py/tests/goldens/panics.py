from temper_core import (
    LoggingConsole as _LoggingConsole,
    boolean_to_string as _boolean_to_string,
    date_from_iso_string as _date_from_iso_string,
    date_to_string as _date_to_string,
    float64_to_int as _float64_to_int,
    float_eq as _float_eq,
    int64_to_int32 as _int64_to_int32,
    string_to_float64 as _string_to_float64,
    string_to_int32 as _string_to_int32,
    string_to_int64 as _string_to_int64,
)
from temper_std.json import parse_json as _parse_json
from temper_std.regex import (
    CodeRange as _CodeRange,
    CodeSet as _CodeSet,
    Regex as _Regex,
    Repeat as _Repeat,
)

__all__ = ()


def _positive(n: int, /) -> int | None:
    if n > 0:
        return None
    return n


def _explode(n: int, /) -> int:
    if n > 0:
        raise BaseException('panic')
    return n


_console: _LoggingConsole = _LoggingConsole(__name__)
_zero: int = -1 if (_subject := _positive(0)) is None else _subject
_a: int = -1 if (_subject2 := _positive(1)) is None else _subject2
_e: int = -5 if (_subject3 := _string_to_int32('nope')) is None else _subject3
_f: float = -6.0 if (_subject4 := _string_to_float64('x')) is None else _subject4
_digits: _Regex = _Repeat(_CodeSet((_CodeRange(48, 57),), False), 1, None, False).compiled()
_h: str = 'no digits' if (_subject5 := None if (_subject6 := None if (_subject7 := _digits.find('none')) is None else _subject7.full) is None else _subject6.value) is None else _subject5
_console.log(f'{_zero} {_a} {_e} {_boolean_to_string(_float_eq(_f, -6.0))} {_h}')
_k: int = -7 if (_subject8 := _string_to_int64('zz')) is None else _subject8
_l: int = -8 if (_subject9 := _string_to_int32('99999999999')) is None else _subject9
_m: int = -9 if (_subject10 := _float64_to_int(1e20)) is None else _subject10
_n: int = -10 if (_subject11 := _int64_to_int32(5000000000)) is None else _subject11
_t: str = 'bad date' if (_subject12 := None if (_subject13 := _date_from_iso_string('2023-13-01')) is None else _date_to_string(_subject13)) is None else _subject12
_u: str = 'bad json' if _parse_json('[1,') is None else 'parsed'
_console.log(f'{str(_k)} {_l} {_m} {_n} {_t} {_u}')
_console.log('panicking')
_p: int = _explode(1)
_console.log(f'after the panic {_p}')
