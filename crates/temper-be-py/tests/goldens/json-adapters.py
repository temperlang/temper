from abc import ABCMeta as _ABCMeta, abstractmethod as _abstractmethod
from collections.abc import Sequence as _Sequence
from temper_core import (
    LoggingConsole as _LoggingConsole,
    boolean_to_string as _boolean_to_string,
    cast_by_type as _cast_by_type,
)
from temper_std.json import (
    InterchangeContext as _InterchangeContext,
    JsonAdapter as _JsonAdapter,
    JsonBoolean as _JsonBoolean,
    JsonNull as _JsonNull,
    JsonNumeric as _JsonNumeric,
    JsonObject as _JsonObject,
    JsonProducer as _JsonProducer,
    JsonString as _JsonString,
    JsonSyntaxTree as _JsonSyntaxTree,
    JsonTextProducer as _JsonTextProducer,
    NullInterchangeContext as _NullInterchangeContext,
    OrNullJsonAdapter as _OrNullJsonAdapter,
    list_json_adapter as _list_json_adapter,
    parse_json as _parse_json,
    string_json_adapter as _string_json_adapter,
)
from typing import TypeVar as _TypeVar

__all__ = ()

_T = _TypeVar('_T')


class _Point:
    __slots__ = ('_x', '_y')
    _x: int
    _y: int

    def __init__(self, /, x: int, y: int) -> None:
        self._x = x
        self._y = y

    @property
    def x(self, /) -> int:
        return self._x

    @property
    def y(self, /) -> int:
        return self._y

    def encode_to_json(self, p: _JsonProducer, /) -> None:
        p.start_object()
        p.object_key('x')
        p.int32_value(self._x)
        p.object_key('y')
        p.int32_value(self._y)
        p.end_object()

    @staticmethod
    def decode_from_json(t: _JsonSyntaxTree, ic: _InterchangeContext, /) -> '_Point | None':
        obj: _JsonObject
        if isinstance(t, _JsonObject):
            obj = t
        else:
            return None
        x_tree: _JsonSyntaxTree
        subject: _JsonSyntaxTree | None = obj.property_value_or_null('x')
        if subject is None:
            return None
        else:
            x_tree = subject
        x_json: _JsonNumeric
        if isinstance(x_tree, _JsonNumeric):
            x_json = x_tree
        else:
            return None
        x: int
        subject2: int | None = x_json.as_int32()
        if subject2 is None:
            return None
        else:
            x = subject2
        y_tree: _JsonSyntaxTree
        subject = obj.property_value_or_null('y')
        if subject is None:
            return None
        else:
            y_tree = subject
        y_json: _JsonNumeric
        if isinstance(y_tree, _JsonNumeric):
            y_json = y_tree
        else:
            return None
        y: int
        subject2 = y_json.as_int32()
        if subject2 is None:
            return None
        else:
            y = subject2
        return _Point(x, y)

    @staticmethod
    def json_adapter() -> '_JsonAdapter[_Point]':
        return _PointJsonAdapter()


class _PointJsonAdapter(_JsonAdapter[_Point]):
    __slots__ = ()

    def encode_to_json(self, x: _Point, p: _JsonProducer, /) -> None:
        x.encode_to_json(p)

    def decode_from_json(self, t: _JsonSyntaxTree, ic: _InterchangeContext, /) -> _Point | None:
        return _Point.decode_from_json(t, ic)


class _Record:
    __slots__ = ('_name', '_active', '_score', '_big', '_nickname', '_points')
    _name: str
    _active: bool
    _score: float
    _big: int
    _nickname: str | None
    _points: _Sequence[_Point]

    def __init__(self, /, name: str, active: bool, score: float, big: int, nickname: str | None, points: _Sequence[_Point]) -> None:
        self._name = name
        self._active = active
        self._score = score
        self._big = big
        self._nickname = nickname
        self._points = points

    @property
    def name(self, /) -> str:
        return self._name

    @property
    def active(self, /) -> bool:
        return self._active

    @property
    def score(self, /) -> float:
        return self._score

    @property
    def big(self, /) -> int:
        return self._big

    @property
    def nickname(self, /) -> str | None:
        return self._nickname

    @property
    def points(self, /) -> _Sequence[_Point]:
        return self._points

    def encode_to_json(self, p: _JsonProducer, /) -> None:
        p.start_object()
        p.object_key('name')
        p.string_value(self._name)
        p.object_key('is-active')
        p.boolean_value(self._active)
        p.object_key('score')
        p.float64_value(self._score)
        p.object_key('big')
        p.int64_value(self._big)
        p.object_key('nickname')
        _OrNullJsonAdapter(_string_json_adapter()).encode_to_json(self._nickname, p)
        p.object_key('points')
        _list_json_adapter(_Point.json_adapter()).encode_to_json(self._points, p)
        p.end_object()

    @staticmethod
    def decode_from_json(t: _JsonSyntaxTree, ic: _InterchangeContext, /) -> '_Record | None':
        obj: _JsonObject
        if isinstance(t, _JsonObject):
            obj = t
        else:
            return None
        name_tree: _JsonSyntaxTree
        subject: _JsonSyntaxTree | None = obj.property_value_or_null('name')
        if subject is None:
            return None
        else:
            name_tree = subject
        name_json: _JsonString
        if isinstance(name_tree, _JsonString):
            name_json = name_tree
        else:
            return None
        name = name_json.content
        active_tree: _JsonSyntaxTree
        subject = obj.property_value_or_null('is-active')
        if subject is None:
            return None
        else:
            active_tree = subject
        active_json: _JsonBoolean
        if isinstance(active_tree, _JsonBoolean):
            active_json = active_tree
        else:
            return None
        active = active_json.content
        score_tree: _JsonSyntaxTree
        subject = obj.property_value_or_null('score')
        if subject is None:
            return None
        else:
            score_tree = subject
        score_json: _JsonNumeric
        if isinstance(score_tree, _JsonNumeric):
            score_json = score_tree
        else:
            return None
        score: float
        subject2: float | None = score_json.as_float64()
        if subject2 is None:
            return None
        else:
            score = subject2
        big_tree: _JsonSyntaxTree
        subject = obj.property_value_or_null('big')
        if subject is None:
            return None
        else:
            big_tree = subject
        big_json: _JsonNumeric
        if isinstance(big_tree, _JsonNumeric):
            big_json = big_tree
        else:
            return None
        big: int
        subject3: int | None = big_json.as_int64()
        if subject3 is None:
            return None
        else:
            big = subject3
        nickname_tree: _JsonSyntaxTree
        subject = obj.property_value_or_null('nickname')
        if subject is None:
            return None
        else:
            nickname_tree = subject
        nickname: str | None
        if isinstance(nickname_tree, _JsonNull):
            nickname = None
        else:
            subject4: str | None = _string_json_adapter().decode_from_json(nickname_tree, ic)
            if subject4 is None:
                return None
            else:
                nickname = subject4
        points: _Sequence[_Point]
        t_0 = _list_json_adapter(_Point.json_adapter())
        subject = obj.property_value_or_null('points')
        if subject is None:
            return None
        else:
            t = subject
        subject5: _Sequence[_Point] | None = t_0.decode_from_json(t, ic)
        if subject5 is None:
            return None
        else:
            points = subject5
        return _Record(name, active, score, big, nickname, points)

    @staticmethod
    def json_adapter() -> '_JsonAdapter[_Record]':
        return _RecordJsonAdapter()


class _RecordJsonAdapter(_JsonAdapter[_Record]):
    __slots__ = ()

    def encode_to_json(self, x: _Record, p: _JsonProducer, /) -> None:
        x.encode_to_json(p)

    def decode_from_json(self, t: _JsonSyntaxTree, ic: _InterchangeContext, /) -> _Record | None:
        return _Record.decode_from_json(t, ic)


class _Shape(metaclass=_ABCMeta):
    __slots__ = ()

    @_abstractmethod
    def encode_to_json(self, p: _JsonProducer, /) -> None:
        ...

    @staticmethod
    def decode_from_json(t: _JsonSyntaxTree, ic: _InterchangeContext, /) -> '_Shape | None':
        obj: _JsonObject
        if isinstance(t, _JsonObject):
            obj = t
        else:
            return None
        value_for_radius: _JsonSyntaxTree | None = obj.property_value_or_null('radius')
        if value_for_radius is not None:
            return _Circle.json_adapter().decode_from_json(obj, ic)
        if value_for_radius is None:
            return _Rect.json_adapter().decode_from_json(obj, ic)
        return None

    @staticmethod
    def json_adapter() -> '_JsonAdapter[_Shape]':
        return _ShapeJsonAdapter()


class _Circle(_Shape):
    __slots__ = ('_radius',)
    _radius: int

    def __init__(self, /, radius: int) -> None:
        self._radius = radius

    @property
    def radius(self, /) -> int:
        return self._radius

    def encode_to_json(self, p: _JsonProducer, /) -> None:
        p.start_object()
        p.object_key('radius')
        p.int32_value(self._radius)
        p.end_object()

    @staticmethod
    def decode_from_json(t: _JsonSyntaxTree, ic: _InterchangeContext, /) -> '_Circle | None':
        obj: _JsonObject
        if isinstance(t, _JsonObject):
            obj = t
        else:
            return None
        radius_tree: _JsonSyntaxTree
        subject: _JsonSyntaxTree | None = obj.property_value_or_null('radius')
        if subject is None:
            return None
        else:
            radius_tree = subject
        radius_json: _JsonNumeric
        if isinstance(radius_tree, _JsonNumeric):
            radius_json = radius_tree
        else:
            return None
        radius: int
        subject2: int | None = radius_json.as_int32()
        if subject2 is None:
            return None
        else:
            radius = subject2
        return _Circle(radius)

    @staticmethod
    def json_adapter() -> '_JsonAdapter[_Circle]':  # type: ignore[override]
        return _CircleJsonAdapter()


class _CircleJsonAdapter(_JsonAdapter[_Circle]):
    __slots__ = ()

    def encode_to_json(self, x: _Circle, p: _JsonProducer, /) -> None:
        x.encode_to_json(p)

    def decode_from_json(self, t: _JsonSyntaxTree, ic: _InterchangeContext, /) -> _Circle | None:
        return _Circle.decode_from_json(t, ic)


class _Rect(_Shape):
    __slots__ = ('_width', '_height')
    _width: int
    _height: int

    def __init__(self, /, width: int, height: int) -> None:
        self._width = width
        self._height = height

    @property
    def width(self, /) -> int:
        return self._width

    @property
    def height(self, /) -> int:
        return self._height

    def encode_to_json(self, p: _JsonProducer, /) -> None:
        p.start_object()
        p.object_key('width')
        p.int32_value(self._width)
        p.object_key('height')
        p.int32_value(self._height)
        p.end_object()

    @staticmethod
    def decode_from_json(t: _JsonSyntaxTree, ic: _InterchangeContext, /) -> '_Rect | None':
        obj: _JsonObject
        if isinstance(t, _JsonObject):
            obj = t
        else:
            return None
        width_tree: _JsonSyntaxTree
        subject: _JsonSyntaxTree | None = obj.property_value_or_null('width')
        if subject is None:
            return None
        else:
            width_tree = subject
        width_json: _JsonNumeric
        if isinstance(width_tree, _JsonNumeric):
            width_json = width_tree
        else:
            return None
        width: int
        subject2: int | None = width_json.as_int32()
        if subject2 is None:
            return None
        else:
            width = subject2
        height_tree: _JsonSyntaxTree
        subject = obj.property_value_or_null('height')
        if subject is None:
            return None
        else:
            height_tree = subject
        height_json: _JsonNumeric
        if isinstance(height_tree, _JsonNumeric):
            height_json = height_tree
        else:
            return None
        height: int
        subject2 = height_json.as_int32()
        if subject2 is None:
            return None
        else:
            height = subject2
        return _Rect(width, height)

    @staticmethod
    def json_adapter() -> '_JsonAdapter[_Rect]':  # type: ignore[override]
        return _RectJsonAdapter()


class _RectJsonAdapter(_JsonAdapter[_Rect]):
    __slots__ = ()

    def encode_to_json(self, x: _Rect, p: _JsonProducer, /) -> None:
        x.encode_to_json(p)

    def decode_from_json(self, t: _JsonSyntaxTree, ic: _InterchangeContext, /) -> _Rect | None:
        return _Rect.decode_from_json(t, ic)


class _ShapeJsonAdapter(_JsonAdapter[_Shape]):
    __slots__ = ()

    def encode_to_json(self, x: _Shape, p: _JsonProducer, /) -> None:
        x.encode_to_json(p)

    def decode_from_json(self, t: _JsonSyntaxTree, ic: _InterchangeContext, /) -> _Shape | None:
        return _Shape.decode_from_json(t, ic)


class _Message(metaclass=_ABCMeta):
    __slots__ = ()

    @_abstractmethod
    def encode_to_json(self, p: _JsonProducer, /) -> None:
        ...

    @staticmethod
    def decode_from_json(t: _JsonSyntaxTree, ic: _InterchangeContext, /) -> '_Message | None':
        obj: _JsonObject
        if isinstance(t, _JsonObject):
            obj = t
        else:
            return None
        value_for_kind: _JsonSyntaxTree | None = obj.property_value_or_null('kind')
        if value_for_kind is not None and isinstance(value_for_kind, _JsonString):
            subject = value_for_kind.content
            if subject == 'hello':
                return _Hello.json_adapter().decode_from_json(obj, ic)
            elif subject == 'bye':
                return _Bye.json_adapter().decode_from_json(obj, ic)
        return None

    @staticmethod
    def json_adapter() -> '_JsonAdapter[_Message]':
        return _MessageJsonAdapter()


class _Hello(_Message):
    __slots__ = ('_text',)
    _text: str

    def __init__(self, /, text: str) -> None:
        self._text = text

    @property
    def text(self, /) -> str:
        return self._text

    def encode_to_json(self, p: _JsonProducer, /) -> None:
        p.start_object()
        p.object_key('text')
        p.string_value(self._text)
        p.object_key('kind')
        p.string_value('hello')
        p.end_object()

    @staticmethod
    def decode_from_json(t: _JsonSyntaxTree, ic: _InterchangeContext, /) -> '_Hello | None':
        obj: _JsonObject
        if isinstance(t, _JsonObject):
            obj = t
        else:
            return None
        text_tree: _JsonSyntaxTree
        subject: _JsonSyntaxTree | None = obj.property_value_or_null('text')
        if subject is None:
            return None
        else:
            text_tree = subject
        text_json: _JsonString
        if isinstance(text_tree, _JsonString):
            text_json = text_tree
        else:
            return None
        text = text_json.content
        return _Hello(text)

    @staticmethod
    def json_adapter() -> '_JsonAdapter[_Hello]':  # type: ignore[override]
        return _HelloJsonAdapter()


class _HelloJsonAdapter(_JsonAdapter[_Hello]):
    __slots__ = ()

    def encode_to_json(self, x: _Hello, p: _JsonProducer, /) -> None:
        x.encode_to_json(p)

    def decode_from_json(self, t: _JsonSyntaxTree, ic: _InterchangeContext, /) -> _Hello | None:
        return _Hello.decode_from_json(t, ic)


class _Bye(_Message):
    __slots__ = ('_text',)
    _text: str

    def __init__(self, /, text: str) -> None:
        self._text = text

    @property
    def text(self, /) -> str:
        return self._text

    def encode_to_json(self, p: _JsonProducer, /) -> None:
        p.start_object()
        p.object_key('text')
        p.string_value(self._text)
        p.object_key('kind')
        p.string_value('bye')
        p.end_object()

    @staticmethod
    def decode_from_json(t: _JsonSyntaxTree, ic: _InterchangeContext, /) -> '_Bye | None':
        obj: _JsonObject
        if isinstance(t, _JsonObject):
            obj = t
        else:
            return None
        text_tree: _JsonSyntaxTree
        subject: _JsonSyntaxTree | None = obj.property_value_or_null('text')
        if subject is None:
            return None
        else:
            text_tree = subject
        text_json: _JsonString
        if isinstance(text_tree, _JsonString):
            text_json = text_tree
        else:
            return None
        text = text_json.content
        return _Bye(text)

    @staticmethod
    def json_adapter() -> '_JsonAdapter[_Bye]':  # type: ignore[override]
        return _ByeJsonAdapter()


class _ByeJsonAdapter(_JsonAdapter[_Bye]):
    __slots__ = ()

    def encode_to_json(self, x: _Bye, p: _JsonProducer, /) -> None:
        x.encode_to_json(p)

    def decode_from_json(self, t: _JsonSyntaxTree, ic: _InterchangeContext, /) -> _Bye | None:
        return _Bye.decode_from_json(t, ic)


class _MessageJsonAdapter(_JsonAdapter[_Message]):
    __slots__ = ()

    def encode_to_json(self, x: _Message, p: _JsonProducer, /) -> None:
        x.encode_to_json(p)

    def decode_from_json(self, t: _JsonSyntaxTree, ic: _InterchangeContext, /) -> _Message | None:
        return _Message.decode_from_json(t, ic)


class _Celsius:
    __slots__ = ('_degrees',)
    _degrees: int

    def __init__(self, /, degrees: int) -> None:
        self._degrees = degrees

    @property
    def degrees(self, /) -> int:
        return self._degrees

    def encode_to_json(self, p: _JsonProducer, /) -> None:
        p.int32_value(self._degrees)

    @staticmethod
    def decode_from_json(t: _JsonSyntaxTree, ic: _InterchangeContext, /) -> '_Celsius | None':
        t2: int
        subject: int | None = _cast_by_type(t, _JsonNumeric).as_int32()  # type: ignore[type-abstract]
        if subject is None:
            return None
        else:
            t2 = subject
        return _Celsius(t2)

    @staticmethod
    def json_adapter() -> '_JsonAdapter[_Celsius]':
        return _CelsiusJsonAdapter()


class _CelsiusJsonAdapter(_JsonAdapter[_Celsius]):
    __slots__ = ()

    def encode_to_json(self, x: _Celsius, p: _JsonProducer, /) -> None:
        x.encode_to_json(p)

    def decode_from_json(self, t: _JsonSyntaxTree, ic: _InterchangeContext, /) -> _Celsius | None:
        return _Celsius.decode_from_json(t, ic)


def _encode(adapter: _JsonAdapter[_T], value: _T, /) -> str:
    p = _JsonTextProducer()
    adapter.encode_to_json(value, p)
    return p.to_json_string()


def _decode(adapter: _JsonAdapter[_T], text: str, /) -> _T | None:
    t: _JsonSyntaxTree
    subject: _JsonSyntaxTree | None = _parse_json(text)
    if subject is None:
        return None
    else:
        t = subject
    return adapter.decode_from_json(t, _NullInterchangeContext.instance)


def _round_trip(adapter: _JsonAdapter[_T], value: _T, /) -> None:
    text = _encode(adapter, value)
    t_0: _T
    if (subject := _decode(adapter, text)) is None:
        raise BaseException('panic')
    else:
        t_0 = subject
    back = t_0
    again = _encode(adapter, back)
    _console.log(text if again == text else f'{text} became {again}')


_console: _LoggingConsole = _LoggingConsole(__name__)
_round_trip(_Point.json_adapter(), _Point(1, -2))
_round_trip(_Record.json_adapter(), _Record('Ada', True, 1.5, 123456789012, None, (_Point(3, 4),)))
_shapes: _Sequence[_Shape] = (_Circle(2), _Rect(3, 4))
_round_trip(_list_json_adapter(_Shape.json_adapter()), _shapes)
_messages: _Sequence[_Message] = (_Hello('hi'), _Bye('so long'))
_round_trip(_list_json_adapter(_Message.json_adapter()), _messages)
_round_trip(_Celsius.json_adapter(), _Celsius(21))
_t_0: _Shape
if (_subject := _decode(_Shape.json_adapter(), '{"height": 6, "width": 5}')) is None:
    raise BaseException('panic')
else:
    _t_0 = _subject
_shape: _Shape = _t_0
if isinstance(_shape, _Rect):
    _console.log(f'rect {_shape.width}x{_shape.height}')
else:
    _console.log('not a rect')
_t_1: _Record
if (_subject2 := _decode(_Record.json_adapter(), '{"name": "Bo", "is-active": false, "score": 2, "big": 7, "nickname": "B", "points": []}')) is None:
    raise BaseException('panic')
else:
    _t_1 = _subject2
_record: _Record = _t_1
_console.log(f"{_record.name} {_boolean_to_string(_record.active)} {'none' if (_subject3 := _record.nickname) is None else _subject3} {len(_record.points)}")
_no_y: _Point | None = _decode(_Point.json_adapter(), '{"x": 1}')
_console.log('no y' if _no_y is None else 'decoded')
_no_kind: _Message | None = _decode(_Message.json_adapter(), '{"kind": "what", "text": "?"}')
_console.log('no such kind' if _no_kind is None else 'decoded')
