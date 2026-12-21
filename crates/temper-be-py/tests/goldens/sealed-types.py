from abc import ABCMeta as _ABCMeta, abstractmethod as _abstractmethod
from collections.abc import Sequence as _Sequence
from temper_core import (
    LoggingConsole as _LoggingConsole,
    int_add as _int_add,
    list_get as _list_get,
)
from typing import Generic as _Generic, TypeVar as _TypeVar

__all__ = (
    'Expr',
    'Lit',
    'Num',
    'Str',
    'Add',
    'show',
    'lit_kind',
    'Tree',
    'Leaf',
    'Fork',
    'Pin',
    'leaves',
    'Token',
    'Word',
    'tokens',
    'Color',
    'Red',
    'Blue',
    'ColorEnum',
    'colors',
)

_T = _TypeVar('_T')


class Expr(metaclass=_ABCMeta):
    __slots__ = ()


class Lit(Expr):
    __slots__ = ()

    @property
    @_abstractmethod
    def text(self, /) -> str:
        ...


class Num(Lit):
    __slots__ = ('_value',)
    _value: int

    def __init__(self, /, value: int) -> None:
        self._value = value

    @property
    def value(self, /) -> int:
        return self._value

    @property
    def text(self, /) -> str:
        return str(self._value)


class Str(Lit):
    __slots__ = ('_value',)
    _value: str

    def __init__(self, /, value: str) -> None:
        self._value = value

    @property
    def value(self, /) -> str:
        return self._value

    @property
    def text(self, /) -> str:
        return f"'{self._value}'"


class Add(Expr):
    __slots__ = ('_left', '_right')
    _left: Expr
    _right: Expr

    def __init__(self, /, left: Expr, right: Expr) -> None:
        self._left = left
        self._right = right

    @property
    def left(self, /) -> Expr:
        return self._left

    @property
    def right(self, /) -> Expr:
        return self._right


def show(e: Expr, /) -> str:
    t_1: str
    if isinstance(e, Lit):
        t_1 = e.text
    else:
        t_0: str
        if isinstance(e, Add):
            t_0 = f'({show(e.left)} + {show(e.right)})'
        else:
            raise BaseException('panic')
        t_1 = t_0
    shown = t_1
    return shown


def lit_kind(lit: Lit, /) -> str:
    t_1: str
    if isinstance(lit, Num):
        t_1 = 'num'
    else:
        t_0: str
        if isinstance(lit, Str):
            t_0 = 'str'
        else:
            raise BaseException('panic')
        t_1 = t_0
    kind = t_1
    return kind


class Tree(_Generic[_T], metaclass=_ABCMeta):
    __slots__ = ()


class Leaf(Tree[_T], _Generic[_T]):
    __slots__ = ('_value',)
    _value: _T

    def __init__(self, /, value: _T) -> None:
        self._value = value

    @property
    def value(self, /) -> _T:
        return self._value


class Fork(Tree[_T], _Generic[_T]):
    __slots__ = ('_left', '_right')
    _left: Tree[_T]
    _right: Tree[_T]

    def __init__(self, /, left: Tree[_T], right: Tree[_T]) -> None:
        self._left = left
        self._right = right

    @property
    def left(self, /) -> Tree[_T]:
        return self._left

    @property
    def right(self, /) -> Tree[_T]:
        return self._right


class Pin(Tree[int]):
    __slots__ = ('_at',)
    _at: int

    def __init__(self, /, at: int) -> None:
        self._at = at

    @property
    def at(self, /) -> int:
        return self._at


def leaves(tree: Tree[_T], /) -> int:
    count = 1 if isinstance(tree, Leaf) else _int_add(leaves(tree.left), leaves(tree.right)) if isinstance(tree, Fork) else 0
    return count


class Token(metaclass=_ABCMeta):
    __slots__ = ()

    @property
    @_abstractmethod
    def text(self, /) -> str:
        ...


class Word(Token):
    __slots__ = ('_text',)
    _text: str

    def __init__(self, /, text: str) -> None:
        self._text = text

    @property
    def text(self, /) -> str:
        return self._text


class _Space(Token):
    __slots__ = ()

    @property
    def text(self, /) -> str:
        return ' '


def tokens() -> _Sequence[Token]:
    return (Word('a'), _Space(), Word('b'))


class Color(metaclass=_ABCMeta):
    __slots__ = ()

    @property
    @_abstractmethod
    def name(self, /) -> str:
        ...


class Red(Color):
    __slots__ = ()

    @property
    def name(self, /) -> str:
        return 'red'


class Blue(Color):
    __slots__ = ()

    @property
    def name(self, /) -> str:
        return 'blue'


class ColorEnum:
    __slots__ = ('_colors',)
    _colors: _Sequence[Color]

    def __init__(self, /, colors: _Sequence[Color]) -> None:
        self._colors = colors

    @property
    def colors(self, /) -> _Sequence[Color]:
        return self._colors


def colors() -> ColorEnum:
    return ColorEnum((Red(), Blue()))


def _kind_of(e: Expr, /) -> str:
    if isinstance(e, Lit):
        return 'lit'
    else:
        return 'other'


_console: _LoggingConsole = _LoggingConsole(__name__)
_sum: Add = Add(Num(1), Add(Str('two'), Num(3)))
_console.log(show(_sum))
_console.log(f"{lit_kind(Num(4))} {lit_kind(Str('x'))}")
_console.log(f'{_kind_of(Num(5))} {_kind_of(_sum)}')
_tree: Fork[int] = Fork(Leaf(1), Fork(Pin(2), Leaf(3)))
_console.log(f'leaves {leaves(_tree)}')
_text: str = ''
_list = tokens()
_length = len(_list)
_i = 0
while _i < _length:
    _t = _list_get(_list, _i)
    _i = _int_add(_i, 1)
    _text = _text + _t.text
_console.log(f"tokens '{_text}'")
_names: str = ''
_list2 = colors().colors
_length2 = len(_list2)
_i2 = 0
while _i2 < _length2:
    _c = _list_get(_list2, _i2)
    _i2 = _int_add(_i2, 1)
    _names = f'{_names} {_c.name}'
_console.log(f'colors{_names}')
