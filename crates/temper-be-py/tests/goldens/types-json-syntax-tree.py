from collections.abc import (
    MutableSequence as _MutableSequence,
    Sequence as _Sequence,
)
from temper_core import (
    LoggingConsole as _LoggingConsole,
    boolean_to_string as _boolean_to_string,
    cast_by_type as _cast_by_type,
    float64_to_string as _float64_to_string,
    int_add as _int_add,
    list_get as _list_get,
    list_join as _list_join,
    mapped_for_each as _mapped_for_each,
    mapped_has as _mapped_has,
    string_count_between as _string_count_between,
)
from temper_std.json import (
    JsonArray as _JsonArray,
    JsonBoolean as _JsonBoolean,
    JsonFloat64 as _JsonFloat64,
    JsonInt32 as _JsonInt32,
    JsonInt64 as _JsonInt64,
    JsonNull as _JsonNull,
    JsonNumeric as _JsonNumeric,
    JsonNumericToken as _JsonNumericToken,
    JsonObject as _JsonObject,
    JsonString as _JsonString,
    JsonSyntaxTree as _JsonSyntaxTree,
    JsonSyntaxTreeProducer as _JsonSyntaxTreeProducer,
    JsonTextProducer as _JsonTextProducer,
    NullInterchangeContext as _NullInterchangeContext,
    OrNullJsonAdapter as _OrNullJsonAdapter,
    int32_json_adapter as _int32_json_adapter,
    int64_json_adapter as _int64_json_adapter,
    parse_json as _parse_json,
    parse_json_to_producer as _parse_json_to_producer,
)

__all__ = ()


def _quote_json(s: str, /) -> str:
    p = _JsonTextProducer()
    p.string_value(s)
    try:
        return p.to_json_string()
    except Exception:
        return '?!'


def _describe_json(t: _JsonSyntaxTree, /) -> str:
    if isinstance(t, _JsonObject):
        parts: _MutableSequence[str] = []
        t_0 = t.properties
        def fn(k: str, vs: _Sequence[_JsonSyntaxTree], /) -> None:
            parts.append(f"{_quote_json(k)}:[{_list_join(vs, ',', lambda v: _describe_json(v))}]")
        _mapped_for_each(t_0, fn)
        return f"{{{_list_join(parts, ',', lambda p: p)}}}"
    elif isinstance(t, _JsonArray):
        return f"[{_list_join(t.elements, ',', lambda v: _describe_json(v))}]"
    elif isinstance(t, _JsonString):
        return f'{_quote_json(t.content)}#{_string_count_between(t.content, 0, len(t.content))}'
    elif isinstance(t, _JsonInt32):
        return f'i32 {t.content}'
    elif isinstance(t, _JsonInt64):
        return f'i64 {str(t.content)}'
    elif isinstance(t, _JsonFloat64):
        return f'f64 {_float64_to_string(t.content)}'
    elif isinstance(t, _JsonNumericToken):
        return f'token {t.content}'
    elif isinstance(t, _JsonBoolean):
        return _boolean_to_string(t.content)
    elif isinstance(t, _JsonNull):
        return 'null'
    else:
        return '?'


def _parse_outcome(s: str, /) -> str:
    p = _JsonSyntaxTreeProducer()
    _parse_json_to_producer(s, p)
    error: str | None = p.json_error
    if error is not None:
        return f'error: {error}'
    try:
        return _describe_json(p.to_json_syntax_tree())
    except Exception:
        return 'MISSING ERROR'


_console: _LoggingConsole = _LoggingConsole(__name__)
_list = ('[]', ' [] ', ' [ ] ', '[1]', 'null')
_length = len(_list)
_i = 0
while _i < _length:
    _s = _list_get(_list, _i)
    _i = _int_add(_i, 1)
    _json_value: _JsonSyntaxTree | None
    try:
        _json_value = _parse_json(_s)
    except Exception:
        _json_value = None
    _console.log(f'`{_s}` is empty array: {_boolean_to_string(_json_value is not None and isinstance(_json_value, _JsonArray) and not _json_value.elements)}')
_list2 = ('[', ']', '[,]', '[]]', '[1,]', '[1,,2]')
_length2 = len(_list2)
_i2 = 0
while _i2 < _length2:
    _s2 = _list_get(_list2, _i2)
    _i2 = _int_add(_i2, 1)
    _bubbled = False
    _p = _JsonSyntaxTreeProducer()
    _parse_json_to_producer(_s2, _p)
    try:
        _p.to_json_syntax_tree()
    except Exception:
        _bubbled = True
    _error: str | None = _p.json_error
    _console.log(f"`{_s2}` has{'' if _bubbled else ' no'} error: {'MISSING ERROR' if _error is None else _error}")
_select_code_points: str = '\x00\x01\x02\x03\x04\x05\x06\x07\x08\t\n\x0b\x0c\r\x0e\x0f\x10\x11\x12\x13\x14\x15\x16\x17\x18\x19\x1a\x1b\x1c\x1d\x1e\x1f -𐀀--퟿\u2028\u2029\x85'
_p2 = _JsonTextProducer(_NullInterchangeContext.instance)
_p2.string_value(_select_code_points)
_t_0: str
try:
    _t_0 = _p2.to_json_string()
except Exception:
    _t_0 = '?!'
_console.log(f'string with select code points: {_t_0}')
_p3 = _JsonTextProducer(_NullInterchangeContext.instance)
_p3.start_object()
_int_or_null_adapter = _OrNullJsonAdapter(_int32_json_adapter())
_x: int | None = None
_y: int | None = 123
_p3.object_key('x')
_int_or_null_adapter.encode_to_json(_x, _p3)
_p3.object_key('y')
_int_or_null_adapter.encode_to_json(_y, _p3)
_p3.end_object()
_console.log(_p3.to_json_string())
_s3 = '{"x":null,"y":123,"z":123456789012}'
_ast = _parse_json(_s3)
_obj: _JsonObject = _cast_by_type(_ast, _JsonObject)
_x_ast = _obj.property_value_or_bubble('x')
_y_ast = _obj.property_value_or_bubble('y')
_console.log(f'for x, got JSON null: {_boolean_to_string(isinstance(_x_ast, _JsonNull))}')
_console.log(f'for y, got JSON numeric: {_boolean_to_string(isinstance(_y_ast, _JsonNumeric))}')
_int_or_null_adapter2 = _OrNullJsonAdapter(_int32_json_adapter())
_x2: int | None = _int_or_null_adapter2.decode_from_json(_x_ast, _NullInterchangeContext.instance)
_y2: int | None = _int_or_null_adapter2.decode_from_json(_y_ast, _NullInterchangeContext.instance)
_console.log(f'x ?? -1 -> {-1 if _x2 is None else _x2}')
_console.log(f'y ?? -1 -> {-1 if _y2 is None else _y2}')
_z_ast = _obj.property_value_or_bubble('z')
_int64_or_null_adapter = _OrNullJsonAdapter(_int64_json_adapter())
_z: int | None = _int64_or_null_adapter.decode_from_json(_z_ast, _NullInterchangeContext.instance)
_console.log(f'z ?? -1 -> {str(-1 if _z is None else _z)}')
_normal_json: _JsonTextProducer = _JsonTextProducer()
_parse_json_to_producer('{\n  "foo": "bar",\n  "baz": [\n    "boo",\n    { "f": 1, "a": null, "r": 123.0 }\n  ]\n}\n', _normal_json)
_console.log('Normalized:')
_console.log(_normal_json.to_json_string())
_list3 = ('""', '"abc"', '"😀é中"', '{"😀":"中"}', '"/"', '"\\/"', '"a\\"b"', '"\\""', '"\\\\"', '"a\\\\"', '"\\\\a"', '"a\\\\b\\/c\\b\\f\\n\\r\\t"', '"\\u0041\\u00e9\\u4e2d"', '"\\u00E9\\u00e9"', '"ab\\u0063"', '"\\uD83D\\uDE00"', '"\\ud83d\\ude00"', '"\\uD83D\\uDE00x"', '"x\\uD83D\\uDE00"', '["a","b\\n",""]', '{"a\\nb":"c\\td"}', '{"\\u0041":1}', '{"":1,"":""}', '"abc" ')
_length3 = len(_list3)
_i3 = 0
while _i3 < _length3:
    _s4 = _list_get(_list3, _i3)
    _i3 = _int_add(_i3, 1)
    _console.log(f'`{_s4}` -> {_parse_outcome(_s4)}')
_list4 = ('"abc', '"', '"a\\', '"\\', '"\\u', '"\\u00"', '"\\u004"x', '"\\u12"', '"\\u12g4"', '"a\\x"', '"\\U0041"', '"\\0"', '"abc"def', '{"a\\', '{"a', '{"', '{"a":"b')
_length4 = len(_list4)
_i4 = 0
while _i4 < _length4:
    _s5 = _list_get(_list4, _i4)
    _i4 = _int_add(_i4, 1)
    _console.log(f'`{_s5}` -> {_parse_outcome(_s5)}')
_list5 = ('["abc, "def"]', '{"a:1, "b":2}', '{"a":"b, "c":"d"}', '"a\\\\\\"b"', '["a\\\\", "b"]', '{"a\\\\":"\\\\"}', '{"a\\"":1}', '["x","a\\"b"]', '"a"b"', '{"a"x"b":1}')
_length5 = len(_list5)
_i5 = 0
while _i5 < _length5:
    _s6 = _list_get(_list5, _i5)
    _i5 = _int_add(_i5, 1)
    _console.log(f'`{_s6}` -> {_parse_outcome(_s6)}')
_sb = ['']
_k = 0
while _k < 1000:
    _sb.append('ab')
    _k = _int_add(_k, 1)
_ab = ''.join(_sb)
_sb2 = ['']
_k2 = 0
while _k2 < 300:
    _sb2.append('é中😀')
    _k2 = _int_add(_k2, 1)
_wide = ''.join(_sb2)
_long_cases = (('plain', f'"{_ab}"', _ab), ('escape at the end', f'"{_ab}\\n"', f'{_ab}\n'), ('escape at the start', f'"\\t{_ab}"', f'\t{_ab}'), ('escaped quote between', f'"{_ab}\\"{_ab}"', f'{_ab}"{_ab}'), ('non-ASCII', f'"{_wide}"', _wide), ('non-ASCII and an escape', f'"{_wide}\\u00e9{_wide}"', f'{_wide}é{_wide}'))
_length6 = len(_long_cases)
_i6 = 0
while _i6 < _length6:
    _c = _list_get(_long_cases, _i6)
    _i6 = _int_add(_i6, 1)
    _tree: _JsonSyntaxTree | None
    try:
        _tree = _parse_json(_list_get(_c, 1))
    except Exception:
        _tree = None
    _key_tree: _JsonSyntaxTree | None
    try:
        _key_tree = _parse_json(f'{{{_list_get(_c, 1)}:0}}')
    except Exception:
        _key_tree = None
    _console.log(f'long, {_list_get(_c, 0)}: {_boolean_to_string(_tree is not None and isinstance(_tree, _JsonString) and _tree.content == _list_get(_c, 2))}, as a key: {_boolean_to_string(_key_tree is not None and isinstance(_key_tree, _JsonObject) and _mapped_has(_key_tree.properties, _list_get(_c, 2)))}')
_console.log('long, unclosed: ' + _parse_outcome(f'"{_ab}'))
_bad_escape = _parse_outcome(f'"{_ab}\\x{_ab}"')
_console.log('long, bad escape: ' + _boolean_to_string(_bad_escape == f'error: Expected escape sequence, but got `{_ab}"`'))
_list6 = ('0', '-0', '7', '-7', '100', '1000000', '123456789', '-123456789', '999999999', '-999999999', '1000000000', '-1000000000', '1234567890', '2147483647', '2147483648', '-2147483648', '-2147483649', '9223372036854775807', '-9223372036854775807', '9223372036854775808', '-9223372036854775809', '99999999999999999999', '12345678901234567890123', '[999999999,1000000000,-1234567890]', '[12345678901234567890,2]', '{"n":-2147483649}', '1.8e308', '1e999', '-1e999', '123456789 ', '1234567890 ', '[-0,0]')
_length7 = len(_list6)
_i7 = 0
while _i7 < _length7:
    _s7 = _list_get(_list6, _i7)
    _i7 = _int_add(_i7, 1)
    _console.log(f'`{_s7}` -> {_parse_outcome(_s7)}')
_negative_zero: _JsonSyntaxTree | None
try:
    _negative_zero = _parse_json('-0')
except Exception:
    _negative_zero = None
_negative_zero_float = _float64_to_string(float(_negative_zero.content)) if _negative_zero is not None and isinstance(_negative_zero, _JsonInt32) else '?'
_console.log(f'`-0` as Float64: {_negative_zero_float}')
_float_cases: _Sequence[str] = ('0.5', '-0.5', '0.0', '-0.0', '2147483647.0', '123456789012.5', '9223372036854775807.5', '0.0000001', '1.25e3', '1E-2', '1e+2', '1e5', '0e0', '0E+0', '-0e-0', '1e-400', '1.7976931348623157e308', '123456789e2', '-123456789.5', '1234567890e0', '-1234567890.5')
_float_values: _Sequence[float] = (0.5, -0.5, 0.0, -0.0, 2147483647.0, 123456789012.5, 9.223372036854776e18, 1e-7, 1250.0, 0.01, 100.0, 100000.0, 0.0, 0.0, -0.0, 0.0, 1.7976931348623157e308, 12345678900.0, -123456789.5, 1234567890.0, -1234567890.5)
_k3 = 0
while _k3 < len(_float_cases):
    _s8 = _list_get(_float_cases, _k3)
    _tree2: _JsonSyntaxTree | None
    try:
        _tree2 = _parse_json(_s8)
    except Exception:
        _tree2 = None
    _ok = _tree2 is not None and isinstance(_tree2, _JsonFloat64) and _float64_to_string(_tree2.content) == _float64_to_string(_list_get(_float_values, _k3))
    _console.log(f"`{_s8}` -> {'f64 as expected' if _ok else _parse_outcome(_s8)}")
    _k3 = _int_add(_k3, 1)
_list7 = ('01', '00', '-01', '007', '0x10', '-', '- 1', '--1', '+1', '.5', '-.5', '-a', '1.', '1.e5', '1.5.2', '1e', '1E', '1e+', '1.0e-', '0.5e+', '1ee5', '1e5e5', '12a')
_length8 = len(_list7)
_i8 = 0
while _i8 < _length8:
    _s9 = _list_get(_list7, _i8)
    _i8 = _int_add(_i8, 1)
    _console.log(f'`{_s9}` -> {_parse_outcome(_s9)}')
_list8 = ('true', 'false', 'null', 'tru', 'nul', 'fals', 'nulll', 'falsey', 'True', 'NaN', 'Infinity', '-Infinity', 'true false', '', ' ', '{}', '[]', ' { "a" : 1 , "b" : [ true , false , null ] } ', '{"a":1,"a":2,"b":3,"a":4}', '{"k":{"k":{"k":[]}},"j":{}}', '[{"id":1,"name":"x"},{"id":2,"name":"y","tags":["a","b"]}]', '{', '{"a"', '{"a":', '{"a":1', '{"a":1,', '{"a" 1}', '{"a":}', '{"a":1,}', '{"a":1 "b":2}', '{,}', '{1:2}', '[', '[1', '[1,', '[1,2', '[1 2]', '["a" "b"]', '[1]x')
_length9 = len(_list8)
_i9 = 0
while _i9 < _length9:
    _s10 = _list_get(_list8, _i9)
    _i9 = _int_add(_i9, 1)
    _console.log(f'`{_s10}` -> {_parse_outcome(_s10)}')
_console.log('spaces: ' + _parse_outcome(' \t\n\r[\t1\n,\r2 ] \n'))
