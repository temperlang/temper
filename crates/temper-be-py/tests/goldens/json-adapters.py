from abc import ABCMeta as _ABCMeta, abstractmethod as _abstractmethod
from collections.abc import Sequence as _Sequence
from temper_core import (
    LoggingConsole as _LoggingConsole,
    boolean_to_string as _boolean_to_string,
)
from temper_std.json import (
    JsonAdapter as _JsonAdapter,
    JsonDecodingContext as _JsonDecodingContext,
    JsonObject as _JsonObject,
    JsonProducer as _JsonProducer,
    JsonString as _JsonString,
    JsonSyntaxTree as _JsonSyntaxTree,
    JsonTextProducer as _JsonTextProducer,
    NullInterchangeContext as _NullInterchangeContext,
    OrNullJsonAdapter as _OrNullJsonAdapter,
    boolean_json_adapter as _boolean_json_adapter,
    decode_from_json as _decode_from_json,
    float64_json_adapter as _float64_json_adapter,
    int32_json_adapter as _int32_json_adapter,
    int64_json_adapter as _int64_json_adapter,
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
    def decode_from_json(t: _JsonSyntaxTree, d: _JsonDecodingContext, /) -> '_Point | None':
        obj: _JsonObject
        subject: _JsonObject | None = d.expect_object(t)
        if subject is None:
            return None
        else:
            obj = subject
        x: int
        subject2: int | None = d.decode_property(obj, 'x', _int32_json_adapter())
        if subject2 is None:
            return None
        else:
            x = subject2
        y: int
        subject2 = d.decode_property(obj, 'y', _int32_json_adapter())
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

    def decode_from_json(self, t: _JsonSyntaxTree, d: _JsonDecodingContext, /) -> _Point | None:
        return _Point.decode_from_json(t, d)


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
    def decode_from_json(t: _JsonSyntaxTree, d: _JsonDecodingContext, /) -> '_Record | None':
        obj: _JsonObject
        subject: _JsonObject | None = d.expect_object(t)
        if subject is None:
            return None
        else:
            obj = subject
        name: str
        subject2: str | None = d.decode_property(obj, 'name', _string_json_adapter())
        if subject2 is None:
            return None
        else:
            name = subject2
        active: bool
        subject3: bool | None = d.decode_property(obj, 'is-active', _boolean_json_adapter())
        if subject3 is None:
            return None
        else:
            active = subject3
        score: float
        subject4: float | None = d.decode_property(obj, 'score', _float64_json_adapter())
        if subject4 is None:
            return None
        else:
            score = subject4
        big: int
        subject5: int | None = d.decode_property(obj, 'big', _int64_json_adapter())
        if subject5 is None:
            return None
        else:
            big = subject5
        nickname: str | None = d.decode_property(obj, 'nickname', _OrNullJsonAdapter(_string_json_adapter()))
        if d.failed:
            return None
        points: _Sequence[_Point]
        subject6: _Sequence[_Point] | None = d.decode_property(obj, 'points', _list_json_adapter(_Point.json_adapter()))
        if subject6 is None:
            return None
        else:
            points = subject6
        return _Record(name, active, score, big, nickname, points)

    @staticmethod
    def json_adapter() -> '_JsonAdapter[_Record]':
        return _RecordJsonAdapter()


class _RecordJsonAdapter(_JsonAdapter[_Record]):
    __slots__ = ()

    def encode_to_json(self, x: _Record, p: _JsonProducer, /) -> None:
        x.encode_to_json(p)

    def decode_from_json(self, t: _JsonSyntaxTree, d: _JsonDecodingContext, /) -> _Record | None:
        return _Record.decode_from_json(t, d)


class _Shape(metaclass=_ABCMeta):
    __slots__ = ()

    @_abstractmethod
    def encode_to_json(self, p: _JsonProducer, /) -> None:
        ...

    @staticmethod
    def decode_from_json(t: _JsonSyntaxTree, d: _JsonDecodingContext, /) -> '_Shape | None':
        obj: _JsonObject
        subject: _JsonObject | None = d.expect_object(t)
        if subject is None:
            return None
        else:
            obj = subject
        value_for_radius: _JsonSyntaxTree | None = obj.property_value_or_null('radius')
        if value_for_radius is not None:
            return _Circle.json_adapter().decode_from_json(obj, d)
        if value_for_radius is None:
            return _Rect.json_adapter().decode_from_json(obj, d)
        d.failed = True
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
    def decode_from_json(t: _JsonSyntaxTree, d: _JsonDecodingContext, /) -> '_Circle | None':
        obj: _JsonObject
        subject: _JsonObject | None = d.expect_object(t)
        if subject is None:
            return None
        else:
            obj = subject
        radius: int
        subject2: int | None = d.decode_property(obj, 'radius', _int32_json_adapter())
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

    def decode_from_json(self, t: _JsonSyntaxTree, d: _JsonDecodingContext, /) -> _Circle | None:
        return _Circle.decode_from_json(t, d)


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
    def decode_from_json(t: _JsonSyntaxTree, d: _JsonDecodingContext, /) -> '_Rect | None':
        obj: _JsonObject
        subject: _JsonObject | None = d.expect_object(t)
        if subject is None:
            return None
        else:
            obj = subject
        width: int
        subject2: int | None = d.decode_property(obj, 'width', _int32_json_adapter())
        if subject2 is None:
            return None
        else:
            width = subject2
        height: int
        subject2 = d.decode_property(obj, 'height', _int32_json_adapter())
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

    def decode_from_json(self, t: _JsonSyntaxTree, d: _JsonDecodingContext, /) -> _Rect | None:
        return _Rect.decode_from_json(t, d)


class _ShapeJsonAdapter(_JsonAdapter[_Shape]):
    __slots__ = ()

    def encode_to_json(self, x: _Shape, p: _JsonProducer, /) -> None:
        x.encode_to_json(p)

    def decode_from_json(self, t: _JsonSyntaxTree, d: _JsonDecodingContext, /) -> _Shape | None:
        return _Shape.decode_from_json(t, d)


class _Message(metaclass=_ABCMeta):
    __slots__ = ()

    @_abstractmethod
    def encode_to_json(self, p: _JsonProducer, /) -> None:
        ...

    @staticmethod
    def decode_from_json(t: _JsonSyntaxTree, d: _JsonDecodingContext, /) -> '_Message | None':
        obj: _JsonObject
        subject: _JsonObject | None = d.expect_object(t)
        if subject is None:
            return None
        else:
            obj = subject
        value_for_kind: _JsonSyntaxTree | None = obj.property_value_or_null('kind')
        if value_for_kind is not None and isinstance(value_for_kind, _JsonString):
            subject2 = value_for_kind.content
            if subject2 == 'hello':
                return _Hello.json_adapter().decode_from_json(obj, d)
            elif subject2 == 'bye':
                return _Bye.json_adapter().decode_from_json(obj, d)
        d.failed = True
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
    def decode_from_json(t: _JsonSyntaxTree, d: _JsonDecodingContext, /) -> '_Hello | None':
        obj: _JsonObject
        subject: _JsonObject | None = d.expect_object(t)
        if subject is None:
            return None
        else:
            obj = subject
        text: str
        subject2: str | None = d.decode_property(obj, 'text', _string_json_adapter())
        if subject2 is None:
            return None
        else:
            text = subject2
        return _Hello(text)

    @staticmethod
    def json_adapter() -> '_JsonAdapter[_Hello]':  # type: ignore[override]
        return _HelloJsonAdapter()


class _HelloJsonAdapter(_JsonAdapter[_Hello]):
    __slots__ = ()

    def encode_to_json(self, x: _Hello, p: _JsonProducer, /) -> None:
        x.encode_to_json(p)

    def decode_from_json(self, t: _JsonSyntaxTree, d: _JsonDecodingContext, /) -> _Hello | None:
        return _Hello.decode_from_json(t, d)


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
    def decode_from_json(t: _JsonSyntaxTree, d: _JsonDecodingContext, /) -> '_Bye | None':
        obj: _JsonObject
        subject: _JsonObject | None = d.expect_object(t)
        if subject is None:
            return None
        else:
            obj = subject
        text: str
        subject2: str | None = d.decode_property(obj, 'text', _string_json_adapter())
        if subject2 is None:
            return None
        else:
            text = subject2
        return _Bye(text)

    @staticmethod
    def json_adapter() -> '_JsonAdapter[_Bye]':  # type: ignore[override]
        return _ByeJsonAdapter()


class _ByeJsonAdapter(_JsonAdapter[_Bye]):
    __slots__ = ()

    def encode_to_json(self, x: _Bye, p: _JsonProducer, /) -> None:
        x.encode_to_json(p)

    def decode_from_json(self, t: _JsonSyntaxTree, d: _JsonDecodingContext, /) -> _Bye | None:
        return _Bye.decode_from_json(t, d)


class _MessageJsonAdapter(_JsonAdapter[_Message]):
    __slots__ = ()

    def encode_to_json(self, x: _Message, p: _JsonProducer, /) -> None:
        x.encode_to_json(p)

    def decode_from_json(self, t: _JsonSyntaxTree, d: _JsonDecodingContext, /) -> _Message | None:
        return _Message.decode_from_json(t, d)


class _Positive:
    __slots__ = ('_n',)
    _n: int

    def __init__(self, /, n: int) -> None:
        if n <= 0:
            raise BaseException('panic')
        self._n = n

    @property
    def n(self, /) -> int:
        return self._n

    def encode_to_json(self, p: _JsonProducer, /) -> None:
        p.start_object()
        p.object_key('n')
        p.int32_value(self._n)
        p.end_object()

    @staticmethod
    def decode_from_json(t: _JsonSyntaxTree, d: _JsonDecodingContext, /) -> '_Positive | None':
        obj: _JsonObject
        subject: _JsonObject | None = d.expect_object(t)
        if subject is None:
            return None
        else:
            obj = subject
        n: int
        subject2: int | None = d.decode_property(obj, 'n', _int32_json_adapter())
        if subject2 is None:
            return None
        else:
            n = subject2
        return _Positive(n)

    @staticmethod
    def json_adapter() -> '_JsonAdapter[_Positive]':
        return _PositiveJsonAdapter()


class _PositiveJsonAdapter(_JsonAdapter[_Positive]):
    __slots__ = ()

    def encode_to_json(self, x: _Positive, p: _JsonProducer, /) -> None:
        x.encode_to_json(p)

    def decode_from_json(self, t: _JsonSyntaxTree, d: _JsonDecodingContext, /) -> _Positive | None:
        return _Positive.decode_from_json(t, d)


class _Tree(metaclass=_ABCMeta):
    __slots__ = ()

    @_abstractmethod
    def encode_to_json(self, p: _JsonProducer, /) -> None:
        ...

    @staticmethod
    def decode_from_json(t: _JsonSyntaxTree, d: _JsonDecodingContext, /) -> '_Tree | None':
        obj: _JsonObject
        subject: _JsonObject | None = d.expect_object(t)
        if subject is None:
            return None
        else:
            obj = subject
        value_for_left: _JsonSyntaxTree | None = obj.property_value_or_null('left')
        if value_for_left is not None:
            return _Branch.json_adapter().decode_from_json(obj, d)
        if value_for_left is None:
            return _Leaf.json_adapter().decode_from_json(obj, d)
        d.failed = True
        return None

    @staticmethod
    def json_adapter() -> '_JsonAdapter[_Tree]':
        return _TreeJsonAdapter()


class _Branch(_Tree):
    __slots__ = ('_left', '_right')
    _left: _Tree
    _right: _Tree

    def __init__(self, /, left: _Tree, right: _Tree) -> None:
        self._left = left
        self._right = right

    @property
    def left(self, /) -> _Tree:
        return self._left

    @property
    def right(self, /) -> _Tree:
        return self._right

    def encode_to_json(self, p: _JsonProducer, /) -> None:
        p.start_object()
        p.object_key('left')
        _Tree.json_adapter().encode_to_json(self._left, p)
        p.object_key('right')
        _Tree.json_adapter().encode_to_json(self._right, p)
        p.end_object()

    @staticmethod
    def decode_from_json(t: _JsonSyntaxTree, d: _JsonDecodingContext, /) -> '_Branch | None':
        obj: _JsonObject
        subject: _JsonObject | None = d.expect_object(t)
        if subject is None:
            return None
        else:
            obj = subject
        left: _Tree
        subject2: _Tree | None = d.decode_property(obj, 'left', _Tree.json_adapter())
        if subject2 is None:
            return None
        else:
            left = subject2
        right: _Tree
        subject2 = d.decode_property(obj, 'right', _Tree.json_adapter())
        if subject2 is None:
            return None
        else:
            right = subject2
        return _Branch(left, right)

    @staticmethod
    def json_adapter() -> '_JsonAdapter[_Branch]':  # type: ignore[override]
        return _BranchJsonAdapter()


class _BranchJsonAdapter(_JsonAdapter[_Branch]):
    __slots__ = ()

    def encode_to_json(self, x: _Branch, p: _JsonProducer, /) -> None:
        x.encode_to_json(p)

    def decode_from_json(self, t: _JsonSyntaxTree, d: _JsonDecodingContext, /) -> _Branch | None:
        return _Branch.decode_from_json(t, d)


class _Leaf(_Tree):
    __slots__ = ('_value',)
    _value: _Positive

    def __init__(self, /, value: _Positive) -> None:
        self._value = value

    @property
    def value(self, /) -> _Positive:
        return self._value

    def encode_to_json(self, p: _JsonProducer, /) -> None:
        p.start_object()
        p.object_key('value')
        _Positive.json_adapter().encode_to_json(self._value, p)
        p.end_object()

    @staticmethod
    def decode_from_json(t: _JsonSyntaxTree, d: _JsonDecodingContext, /) -> '_Leaf | None':
        obj: _JsonObject
        subject: _JsonObject | None = d.expect_object(t)
        if subject is None:
            return None
        else:
            obj = subject
        value: _Positive
        subject2: _Positive | None = d.decode_property(obj, 'value', _Positive.json_adapter())
        if subject2 is None:
            return None
        else:
            value = subject2
        return _Leaf(value)

    @staticmethod
    def json_adapter() -> '_JsonAdapter[_Leaf]':  # type: ignore[override]
        return _LeafJsonAdapter()


class _LeafJsonAdapter(_JsonAdapter[_Leaf]):
    __slots__ = ()

    def encode_to_json(self, x: _Leaf, p: _JsonProducer, /) -> None:
        x.encode_to_json(p)

    def decode_from_json(self, t: _JsonSyntaxTree, d: _JsonDecodingContext, /) -> _Leaf | None:
        return _Leaf.decode_from_json(t, d)


class _TreeJsonAdapter(_JsonAdapter[_Tree]):
    __slots__ = ()

    def encode_to_json(self, x: _Tree, p: _JsonProducer, /) -> None:
        x.encode_to_json(p)

    def decode_from_json(self, t: _JsonSyntaxTree, d: _JsonDecodingContext, /) -> _Tree | None:
        return _Tree.decode_from_json(t, d)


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
    def decode_from_json(t: _JsonSyntaxTree, d: _JsonDecodingContext, /) -> '_Celsius | None':
        t2: int
        subject: int | None = _int32_json_adapter().decode_from_json(t, d)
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

    def decode_from_json(self, t: _JsonSyntaxTree, d: _JsonDecodingContext, /) -> _Celsius | None:
        return _Celsius.decode_from_json(t, d)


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
    return _decode_from_json(adapter, t, _NullInterchangeContext.instance)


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
_tree: _Tree = _Branch(_Leaf(_Positive(1)), _Branch(_Leaf(_Positive(2)), _Leaf(_Positive(3))))
_round_trip(_Tree.json_adapter(), _tree)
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
_not_point: _Point | None = _decode(_Point.json_adapter(), '[1, 2]')
_bad_points: _Sequence[_Point] | None = _decode(_list_json_adapter(_Point.json_adapter()), '[{"x": 1, "y": 2}, {"x": true, "y": 2}]')
_bad_record: _Record | None = _decode(_Record.json_adapter(), '{"name": "Cy", "is-active": true, "score": 1, "big": 1, "nickname": null, "points": [{"x": 1}]}')
_console.log(f'{_boolean_to_string(_not_point is None)} {_boolean_to_string(_bad_points is None)} {_boolean_to_string(_bad_record is None)}')
_not_positive: _Positive | None = _decode(_Positive.json_adapter(), '{"n": "one"}')
_no_tree: _Tree | None = _decode(_Tree.json_adapter(), '{"other": 1}')
_bad_leaf: _Tree | None = _decode(_Tree.json_adapter(), '{"left": {"value": {"n": 1}}, "right": {"value": []}}')
_console.log(f'{_boolean_to_string(_not_positive is None)} {_boolean_to_string(_no_tree is None)} {_boolean_to_string(_bad_leaf is None)}')
