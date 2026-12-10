from collections.abc import Sequence as _Sequence
from temper_core import (
    LoggingConsole as _LoggingConsole,
    boolean_to_string as _boolean_to_string,
    bytes_builder_append_u8 as _bytes_builder_append_u8,
    bytes_slice as _bytes_slice,
    int_add as _int_add,
    list_get as _list_get,
    string_to_utf8 as _string_to_utf8,
)
from temper_std.binary import (
    BytesReader as _BytesReader,
    append_uleb128 as _append_uleb128,
    append_zigzag as _append_zigzag,
    compare_unsigned as _compare_unsigned,
    div_unsigned as _div_unsigned,
    from_base64 as _from_base64,
    from_base64_url as _from_base64_url,
    from_hex as _from_hex,
    rem_unsigned as _rem_unsigned,
    to_base64 as _to_base64,
    to_base64_url as _to_base64_url,
    to_hex as _to_hex,
    to_unsigned_string as _to_unsigned_string,
    zigzag_decode as _zigzag_decode,
    zigzag_encode as _zigzag_encode,
)

__all__ = ()


def _bytes_of(values: _Sequence[int], /) -> bytes:
    b = bytearray()
    length = len(values)
    i = 0
    while i < length:
        v = _list_get(values, i)
        i = _int_add(i, 1)
        _bytes_builder_append_u8(b, v)
    return bytes(b)


_console: _LoggingConsole = _LoggingConsole(__name__)
_n = 0
while _n <= 6:
    _bytes = _bytes_slice(_string_to_utf8('foobar'), 0, _n)
    _base64 = _to_base64(_bytes)
    try:
        _back = _from_base64(_base64)
    except Exception:
        _back = _bytes_of((238,))
    _digits = _to_hex(_bytes)
    try:
        _again = _from_hex(_digits)
    except Exception:
        _again = _bytes_of((238,))
    _console.log(f'[{_base64}] [{_digits}] {_boolean_to_string(_back == _bytes)} {_boolean_to_string(_again == _bytes)}')
    _n = _int_add(_n, 1)
_foobar: bytes = _string_to_utf8('foobar')
_upper: bytes
try:
    _upper = _from_hex('666F6F626172')
except Exception:
    _upper = _bytes_of(())
_console.log(_boolean_to_string(_upper == _foobar))
_list = ('Zm9v YmFy', 'Zg=', 'Zg===', 'Zm9vYg==Zg==', 'Zh==', 'Zm8_', 'Z')
_length = len(_list)
_i3 = 0
while _i3 < _length:
    _text = _list_get(_list, _i3)
    _i3 = _int_add(_i3, 1)
    _t_0: bytes
    try:
        _t_0 = _from_base64(_text)
    except Exception:
        _t_0 = _bytes_of(())
    _console.log(f'{_text}: {len(_t_0)}')
_ff: bytes = _bytes_of((255, 254))
_url_decoded: bytes
try:
    _url_decoded = _from_base64_url('__4')
except Exception:
    _url_decoded = _bytes_of(())
_url_padded: bytes
try:
    _url_padded = _from_base64_url('__4=')
except Exception:
    _url_padded = _bytes_of(())
_console.log(f'{_to_base64(_ff)} {_to_base64_url(_ff)} {_to_hex(_url_decoded)} {len(_url_padded)}')
_odd: bytes
try:
    _odd = _from_hex('abc')
except Exception:
    _odd = _bytes_of(())
_spaced: bytes
try:
    _spaced = _from_hex('ab cd')
except Exception:
    _spaced = _bytes_of(())
_mixed: bytes
try:
    _mixed = _from_hex('ABcd')
except Exception:
    _mixed = _bytes_of(())
_console.log(f'{len(_odd)} {len(_spaced)} {_to_hex(_mixed)}')
_out: bytearray = bytearray()
_append_uleb128(_out, 624485)
_append_uleb128(_out, 150)
_append_uleb128(_out, -1)
_list2 = (0, -1, 1, -2, 2147483647, -2147483648)
_length2 = len(_list2)
_i4 = 0
while _i4 < _length2:
    _v = _list_get(_list2, _i4)
    _i4 = _int_add(_i4, 1)
    _append_zigzag(_out, _v)
_varints: bytes = bytes(_out)
_console.log(_to_hex(_varints))
_reader: _BytesReader = _BytesReader(_varints)
_t_1: int
try:
    _t_1 = _reader.read_uleb128()
except Exception:
    _t_1 = -9
_value = f'{str(_t_1)} '
_t_2: int
try:
    _t_2 = _reader.read_uleb128()
except Exception:
    _t_2 = -9
_string = f'{_value}{str(_t_2)} '
_t_3: int
try:
    _t_3 = _reader.read_uleb128()
except Exception:
    _t_3 = -9
_console.log(f'{_string}{_to_unsigned_string(_t_3)} {_reader.position}')
_zigzags: list[str] = ['']
_i = 0
while _i < 6:
    _t_4: int
    try:
        _t_4 = _reader.read_zigzag()
    except Exception:
        _t_4 = -9
    _zigzags.append(f' {str(_t_4)}')
    _i = _int_add(_i, 1)
_console.log(f"zigzag:{''.join(_zigzags)} {_reader.remaining}")
_console.log(f'{str(_zigzag_encode(2147483647))} {str(_zigzag_encode(-2147483648))} {str(_zigzag_decode(4294967295))}')
_sixty_five_bits: bytearray = bytearray()
_i2 = 0
while _i2 < 9:
    _bytes_builder_append_u8(_sixty_five_bits, 128)
    _i2 = _int_add(_i2, 1)
_bytes_builder_append_u8(_sixty_five_bits, 2)
_too_long: _BytesReader = _BytesReader(bytes(_sixty_five_bits))
_truncated: _BytesReader = _BytesReader(_bytes_of((1, 229, 142)), 1)
_t_5: int
try:
    _t_5 = _too_long.read_uleb128()
except Exception:
    _t_5 = -9
_string2 = f'{str(_t_5)} {_too_long.position} '
_t_6: int
try:
    _t_6 = _truncated.read_uleb128()
except Exception:
    _t_6 = -9
_console.log(f'{_string2}{str(_t_6)} {_truncated.position}')
_r: _BytesReader = _BytesReader(_bytes_of((1, 2, 3, 4, 5)))
_t_7: int
try:
    _t_7 = _r.read_u16_be()
except Exception:
    _t_7 = -1
_string5 = f'{_t_7} '
_t_8: int
try:
    _t_8 = _r.read_u16_le()
except Exception:
    _t_8 = -1
_string4 = f'{_string5}{_t_8} '
_t_9: int
try:
    _t_9 = _r.read_u16_be()
except Exception:
    _t_9 = -1
_string3 = f'{_string4}{_t_9} {_r.position} {_r.remaining} '
_t_10: bytes
try:
    _t_10 = _r.read_bytes(1)
except Exception:
    _t_10 = _bytes_of(())
_console.log(f'{_string3}{_to_hex(_t_10)} {_r.remaining}')
_console.log(f'{_to_unsigned_string(-1)} {_compare_unsigned(-1, 1)} {_compare_unsigned(1, -1)} {_compare_unsigned(-2, -2)}')
_tenth: int
try:
    _tenth = _div_unsigned(-1, 10)
except Exception:
    _tenth = 0
_last_digit: int
try:
    _last_digit = _rem_unsigned(-1, 10)
except Exception:
    _last_digit = 0
_by_huge: int
try:
    _by_huge = _div_unsigned(-1, -2)
except Exception:
    _by_huge = 0
_small_by_huge: int
try:
    _small_by_huge = _div_unsigned(5, -2)
except Exception:
    _small_by_huge = 0
_console.log(f'{str(_tenth)} {str(_last_digit)} {str(_by_huge)} {str(_small_by_huge)}')
