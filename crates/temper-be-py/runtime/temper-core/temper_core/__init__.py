"""
Implementation of many of the connected methods in temper.
"""

# `FTS` stands for future type syntax.
# Our current supported version is Python3.8, which does
# not allow generic type declarations.
# Comments starting with FTS record type syntax that will
# hopefully prove useful when we eventually can use that
# in line.

import sys
import logging
from abc import ABCMeta, abstractmethod
from array import array
from collections import deque
from contextlib import contextmanager
from concurrent.futures import Future, InvalidStateError, ThreadPoolExecutor
from functools import cmp_to_key, reduce
from importlib import import_module
from itertools import islice
from logging import getLogger, INFO
from math import copysign, fmod, inf, isclose, isinf, isnan, nan
import threading
from traceback import format_exception_only, print_exception
from typing import (
    TYPE_CHECKING,
    Any,
    Callable,
    Deque,
    Dict,
    Generator,
    Generic,
    Iterable,
    Iterator,
    List,
    Mapping,
    MutableSequence,
    NoReturn,
    Optional,
    Protocol,
    Sequence,
    Type,
    TypeVar,
    # TypeVarTuple, # since 3.11
    Union,
    cast,
)
from sys import float_info
from datetime import date as Date, datetime, timezone
from types import MappingProxyType
import http.client
import urllib.error
import urllib.request
import urllib.response

if TYPE_CHECKING:
    import asyncio

Unset = None
"Abstraction used for tracking unset args."


class TemperComparable(Protocol):
    """Base class for comparable temper objects."""

    __slots__ = ()

    @abstractmethod
    def __le__(self, other: object) -> bool:
        pass

    @abstractmethod
    def __lt__(self, other: object) -> bool:
        pass

    @abstractmethod
    def __ge__(self, other: object) -> bool:
        pass

    @abstractmethod
    def __gt__(self, other: object) -> bool:
        pass


T = TypeVar("T")
U = TypeVar("U")
C = TypeVar("C", bound="TemperComparable")


class TemperObject:
    "All user-defined classes include this marker class."

    __slots__ = ()


class TemperEnum(TemperObject):
    "Enum classes are user-defined classes additionally with this marker."

    __slots__ = ()


def get_static(reified_type: type, symbol: Optional[str] = None) -> NoReturn:
    "There's no way to extract the class from a reified type at this time."
    raise NotImplementedError()


def temper_print(value: T) -> None:
    "Temper semantics for printing."
    if isinstance(value, str):
        print(value)
    else:
        print(repr(value))


def init_simple_logging() -> None:
    "Log all at INFO or higher to stdout without decoration."
    logging.basicConfig(
        handlers=[logging.StreamHandler(stream=sys.stdout)],
        level=INFO,
        format="%(message)s",
    )


class LoggingConsole(TemperObject):
    """One class per file to log data to the console."""

    __slots__ = ("logger",)

    def __init__(self, name: str):
        self.logger = getLogger(name)

    def log(self, message: str) -> None:
        """Log a message to the console."""
        self.logger.log(INFO, message)


def str_cat(*parts: str) -> str:
    "Concatenate parts into a single string."
    return "".join(map(str, parts))


def string_builder_end(string_builder: list[str]) -> int:
    compacted = "".join(string_builder)
    string_builder[:] = (compacted,)
    return len(compacted)


class CoreError(Exception, metaclass=ABCMeta):
    """
    The root of core's own declared errors, `MissingKey`, `ParseError`,
    `InvalidCodePoint`, `BrokenPromise`, and `BrokenGenerator`, as each
    library's roots are its errors': an `Exception`, whose `str(e)` is its
    `message`. Core's `Error`, any error, is Python's `Exception`.
    """

    __slots__ = ()

    @property
    @abstractmethod
    def message(self, /) -> str:
        """What went wrong, for people."""
        ...

    def __str__(self, /) -> str:
        return self.message


class MissingKey(CoreError, KeyError):
    """
    What a map's `get` raises for a key it doesn't have, a `KeyError`
    too, as Python's own lookups raise. It has no fields, and its message
    doesn't repeat the key, which may be large or secret.
    """

    __slots__ = ()

    @property
    def message(self, /) -> str:
        return "missing key"


class ParseError(CoreError, ValueError):
    """
    What a conversion raises for a value it can't convert, a `ValueError`
    too, as `int()` raises. Its message says what was wanted, as
    `invalid Int32`, without repeating the input.
    """

    __slots__ = ()

    def __init__(self, message: str, /) -> None:
        super().__init__(message)

    @property
    def message(self, /) -> str:
        return str(self.args[0])


class InvalidCodePoint(CoreError, ValueError):
    """
    What making a string from a code point raises for one that isn't a
    Unicode scalar value, a `ValueError` too, as `chr` raises.
    """

    __slots__ = ()

    @property
    def message(self, /) -> str:
        return "invalid code point"


class BrokenPromise(CoreError):
    """
    What awaiting a broken promise raises. It has no fields: a broken
    promise doesn't say why, though what broke it, if anything, is its
    `__cause__`.
    """

    __slots__ = ()

    @property
    def message(self, /) -> str:
        return "broken promise"


class BrokenGenerator(CoreError):
    """
    What a generator's `next()` raises when its body raises one of the
    errors it declares, which is its `__cause__`; the generator is done
    after. The body wraps them itself, so a host's exception passes.
    """

    __slots__ = ()

    @property
    def message(self, /) -> str:
        return "broken generator"


def error_cause(error: BaseException, /) -> Exception | None:
    """
    An error's cause, as Temper's `Error.cause` gives it: its
    `__cause__`, a host's exception's too, where that's an `Exception`.
    """
    cause = error.__cause__
    return cause if isinstance(cause, Exception) else None


def panic(message: str = "panic") -> NoReturn:
    """
    Raises a Temper panic: a `BaseException`, which no `orelse` and no
    `except Exception` catches, as generated code raises for `panic()`.
    """
    raise BaseException(message)


def block_panics(block: Callable[[], None]) -> bool:
    """
    Runs `block`, giving whether it panicked, for std's
    `Test.assertPanics`: whether it raised anything but a test framework's
    failure (an `AssertionError`, as unittest's are). The block can't
    raise an error, so that's `panic`'s plain `BaseException`, or a host's
    exception, which counts as one. Other `BaseException`s, which aren't
    `Exception`s, such as `KeyboardInterrupt`, `SystemExit`, and pytest's
    outcomes, aren't failures but exits, and pass through too.
    """
    try:
        block()
    except Exception as e:
        if isinstance(e, AssertionError):
            raise
        return True
    except BaseException as e:
        if type(e) is BaseException:
            return True
        raise
    return False


def float_cmp(left: float, right: float) -> int:
    """Three-way compares floats, caring about nan and sign of zeroes."""
    if isnan(left):
        return 0 if isnan(right) else 1
    if isnan(right):
        return -1
    if left == 0 and right == 0:
        left = copysign(1.0, left)
        right = copysign(1.0, right)
    return (left > right) - (left < right)


def bool_cmp(left: bool, right: bool) -> int:
    """Three-way compares booleans."""
    return left - right


def float_eq(left: float, right: float) -> bool:
    """Checks if two floats are exactly equal, caring about nan and sign of zeros."""
    return (left == right and copysign(1.0, left) == copysign(1.0, right)) or (
        isnan(left) and isnan(right)
    )


def arith_dub_div(dividend: float, divisor: float) -> float:
    """
    Performs division on Float64 (python float); dub stands for "double", like
    the c datatype.
    """
    # TODO Inline?
    return dividend / divisor


def arith_int_mod(dividend: int, divisor: int) -> int:
    """
    Performs remainder on ints, raising an error if divisor is zero.
    arith_int_mod(5, 3) == 2
    arith_int_mod(-5, -3) == -2
    arith_int_mod(5, -3) == 2
    arith_int_mod(-5, 3) == -2
    """
    if divisor == 0:
        panic("division by zero")
    q = dividend // divisor
    if (dividend ^ divisor) < 0 and q * divisor != dividend:
        q += 1
    return dividend - divisor * q


def int64_cmp(left: bool, right: bool) -> int:
    """Three-way compares booleans."""
    return left - right


def arith_bit_shl32(n: int, shift: int) -> int:
    """
    Performs an Int32 left shift.
    """
    # ctypes.c_int32 but that does not expose shift operators
    # so is not helpful here.
    # In Python, `&` with a non-negative number always yields a non-negative.
    shifted = (n << (shift & 0x1F)) & 0xFFFF_FFFF
    if shifted >= 0x8000_0000:
        # Checking the sign bit handles the case where
        # the number starts negative and the case where
        # a bit of a positive number shifts into the sign
        # bit position.
        shifted -= 0x1_0000_0000
    return shifted

def arith_bit_shl64(n: int, shift: int) -> int:
    """
    Performs an Int64 left shift
    """
    shifted = (n << (shift & 0x3F)) & 0xFFFF_FFFF_FFFF_FFFF
    if shifted >= 0x8000_0000_0000_0000:
        shifted -= 0x1_0000_0000_0000_0000
    return shifted

def arith_bit_ushr32(n: int, shift: int) -> int:
    """
    Performs an Int32 logical right shift
    """
    shift = shift & 0x1F
    if shift:
        return (n & 0xFFFF_FFFF) >> shift
    else:
        # UShr by zero is identity.  It's special because given
        # a negative input you get a negative output.
        return n


def arith_bit_ushr64(n: int, shift: int) -> int:
    """
    Performs an Int64 logical right shift
    """
    shift = shift & 0x3F
    if shift:
        return (n & 0xFFFF_FFFF_FFFF_FFFF) >> shift
    else:
        return n


def isinstance_int(val: T) -> bool:
    "Python bool is a subclass of int, but Temper treats them as separate types."
    return isinstance(val, int) and not isinstance(val, bool)


def isinstance_char(val: T) -> bool:
    "Temper char are represented as single character strings."
    return isinstance(val, str) and len(val) == 1


def cast_none(val: Union[T, None]) -> T:
    "Checks that value is not None, else panicking."
    if val is None:
        panic("failed cast")
    return val


_cbtT = TypeVar("_cbtT")


def cast_by_type(val: object, py_type: Type[_cbtT]) -> _cbtT:
    "Cast to a python type by an isinstance check, else panicking."
    if isinstance(val, py_type):
        return val
    else:
        panic("failed cast")


def cast_by_test(val: T, predicate: Callable[[T], bool]) -> Any:
    "This cast validates that a temper function meets some predicate, e.g. callable."
    if not predicate(val):
        panic("failed cast")
    return val


class Label(BaseException):
    "A label enables labled breaks with reasonably readable python."

    __slots__ = ()

    def __enter__(self) -> "Label":
        return self

    def continue_(self) -> NoReturn:
        "Continue to this label."
        raise self

    def break_(self) -> NoReturn:
        "Break out of this label."
        raise self

    def __exit__(self, _exc_type: type, exc: BaseException, _traceback: Any) -> bool:
        return exc is self


class LabelPair(BaseException):
    "Handles an edge case in the semantics of labeled breaks."

    __slots__ = ("continuing",)
    continuing: "InnerLabel"

    def __init__(self) -> None:
        self.continuing = InnerLabel()

    def __enter__(self) -> "LabelPair":
        return self

    def break_(self) -> NoReturn:
        "Break out of this label."
        raise self

    def continue_(self) -> NoReturn:
        "Continue to this label."
        raise self.continuing

    def __exit__(self, _exc_type: type, exc: BaseException, _exc_tb: Any) -> bool:
        return exc is self


class InnerLabel(BaseException):
    "Continue part of a LabelPair."

    __slots__ = ()

    def __enter__(self) -> None:
        return None

    def __exit__(self, exc_type: type, exc_val: BaseException, exc_tb: Any) -> bool:
        return exc_val is self


class Symbol(object):
    "A Temper Symbol."

    __slots__ = ("_text",)
    _text: str

    def __init__(self, text: str) -> None:
        self._text = text

    @property
    def text(self) -> str:
        "Returns the text of the symbol."
        return self._text

    def __eq__(self, other: Any) -> bool:
        if not isinstance(other, Symbol):
            raise NotImplementedError()
        return self._text == other._text

    def __hash__(self) -> int:
        return hash(self._text)

    def __repr__(self) -> str:
        return f"symbol({self.text!r})"

    def __str__(self) -> str:
        return self._text


class BitVector(object):
    "An expandable bitvector backed by a bytearray."

    __slots__ = ("_bytearray",)

    def __init__(self, capacity: int):
        "Capacity is in bits; a negative one is none."
        self._bytearray = bytearray(max(capacity + 7, 0) >> 3)

    def __bool__(self) -> bool:
        "Test if any bit is set."
        return any(b != 0 for b in self._bytearray)

    def __bytes__(self) -> bytes:
        "Convert the bit vector into a read-only bytes value."
        return bytes(self._bytearray.rstrip(b"\0"))

    def get(self, idx: int) -> bool:
        "Read a bit from the vector as a boolean; or false if out of bounds."
        if idx < 0:
            return False
        byte_index = idx >> 3
        if byte_index >= len(self._bytearray):
            return False
        return bool(self._bytearray[byte_index] & (1 << (idx & 7)))

    def set(self, idx: int, bit: bool) -> None:
        """Sets a bit in the bit vector, expanding the vector as needed; a
        negative index panics, as `panic()` raises, past any `orelse`."""
        if idx < 0:
            # For length 0: a bit vector has none.
            index_out_of_bounds(idx, 0)
        byte_array = self._bytearray
        byte_size = len(byte_array)
        byte_index = idx >> 3
        if byte_index >= byte_size:
            byte_array.extend(b"\0" * (byte_index + 1 - byte_size))
        mask = 1 << (idx & 7)
        if bit:
            byte_array[byte_index] |= mask
        else:
            byte_array[byte_index] &= ~mask


# Connected methods


def int_clamp(i: int) -> int:
    if -0x8000_0000 <= i < 0x8000_0000:
        return i
    i &= 0xFFFF_FFFF
    return i if i < 0x8000_0000 else i - 0x1_0000_0000


def int_add(a: int, b: int) -> int:
    return int_clamp(a + b)


def int_div(a: int, b: int) -> int:
    # Special casing seems to go a bit faster in `%timeit` testing.
    # Mostly concerned with b == -1, but maybe evil `a` snuck in from outside?
    if a <= -0x8000_0000 and b < 0:
        return int_clamp(int(a / b))
    if b == 0:
        panic("division by zero")
    return int(a / b)


def float64_div(a: float, b: float) -> float:
    "Float64 division, IEEE 754's for a zero divisor, where Python raises."
    if b == 0.0:
        if a == 0.0 or isnan(a):
            return nan
        return copysign(inf, a) * copysign(1.0, b)
    return a / b


def float64_mod(a: float, b: float) -> float:
    "Float64 remainder, IEEE 754's NaN where `fmod` raises."
    if b == 0.0 or isinf(a):
        return nan
    return fmod(a, b)


def mapped_get(mapping: Mapping[T, U], key: T) -> U:
    """
    A key's value, raising `MissingKey` if the key is missing, with no
    cause, as Python's `KeyError` says the key, which Temper's never echo.
    """
    try:
        return mapping[key]
    except KeyError:
        raise MissingKey() from None


def map_builder_remove(mapping: Dict[T, U], key: T) -> U:
    "Removes a key, giving its value, raising `MissingKey` if it's missing, as `mapped_get` does."
    try:
        return mapping.pop(key)
    except KeyError:
        raise MissingKey() from None


def int_mul(a: int, b: int) -> int:
    return int_clamp(a * b)


def int_negate(a: int) -> int:
    if a <= -0x8000_0000:
        return int_clamp(-a)
    return -a


def int_signum(a: int) -> int:
    "Implements connected getter core.type Int32.signum: -1, 0, or 1."
    return (a > 0) - (a < 0)


def int_sub(a: int, b: int) -> int:
    return int_clamp(a - b)


def int_to_string(num: int, radix: int = 10) -> str:
    "Implements connected method core.type Int32.toString()."
    if not 2 <= radix <= 36:
        raise ValueError()
    elif radix == 10:
        return str(num)
    elif radix == 16:
        return f"{num:x}"
    elif radix == 8:
        return f"{num:o}"
    else:

        def seq(rem: int) -> Generator[str, None, None]:
            if rem == 0:
                yield "0"

            while rem:
                yield "0123456789abcdefghijklmnopqrstuvwxyz"[rem % radix]
                rem //= radix

            if num < 0:
                yield "-"

        return "".join(reversed(list(seq(abs(num)))))


def int64_clamp(i: int) -> int:
    if -0x8000_0000_0000_0000 <= i < 0x8000_0000_0000_0000:
        return i
    i &= 0xFFFF_FFFF_FFFF_FFFF
    return i if i < 0x8000_0000_0000_0000 else i - 0x1_0000_0000_0000_0000


def int64_add(a: int, b: int) -> int:
    return int64_clamp(a + b)


def int64_div(a: int, b: int) -> int:
    # Special casing seems to go a bit faster in `%timeit` testing.
    # Mostly concerned with b == -1, but maybe evil `a` snuck in from outside?
    if a <= -0x8000_0000_0000_0000 and b < 0:
        return int64_clamp(int(a / b))
    if b == 0:
        panic("division by zero")
    r = a // b
    if (a ^ b) < 0 and r * b != a:
        r += 1
    return r


def int64_mul(a: int, b: int) -> int:
    return int64_clamp(a * b)


def int64_negate(a: int) -> int:
    if a <= -0x8000_0000_0000_0000:
        return int64_clamp(-a)
    return -a


def int64_sub(a: int, b: int) -> int:
    return int64_clamp(a - b)


def int64_to_float64(value: int) -> float:
    "Implements connected method core.type Int64.toFloat64()."
    if -0x20_0000_0000_0000 < value < 0x20_0000_0000_0000:
        return float(value)
    raise ParseError("not exact as Float64")


def int64_to_int32(value: int) -> int:
    "Implements connected method core.type Int64.toInt32()."
    if -0x8000_0000 <= value <= 0x7FFF_FFFF:
        return int(value)
    raise ParseError("out of Int32 range")


def int64_to_int32_unsafe(value: int) -> int:
    "Implements connected method core.type Int64.toInt32Unsafe()."
    return int_clamp(int(value))


def float64_max(x: float, y: float) -> float:
    "Implements connected method core.type Float64.max()."
    # Already returns nan if x is nan.
    return nan if isnan(y) else max(x, y)


def float64_min(x: float, y: float) -> float:
    "Implements connected method core.type Float64.min()."
    # Already returns nan if x is nan.
    return nan if isnan(y) else min(x, y)


def float64_near(
    x: float,
    y: float,
    rel_tol: Optional[float] = Unset,
    abs_tol: Optional[float] = Unset,
) -> bool:
    "Implements connected method core.type Float64.near()."
    # As isclose, except equal by Temper's ==, so nan is near nan; else
    # finite and within the margin, which a nan margin never is (Python's
    # max may drop nan, so not max).
    if rel_tol is Unset:
        rel_tol = 1e-9
    if abs_tol is Unset:
        abs_tol = 0.0
    if float_eq(x, y):
        return True
    if isinf(x) or isinf(y):
        return False
    scale = max(abs(x), abs(y)) * rel_tol
    margin = scale if isnan(scale) or scale >= abs_tol else abs_tol
    return abs(x - y) <= margin


def float64_sign(x: float) -> float:
    "Implements connected method core.type Float64.sign()."
    return x if isnan(x) or x == 0.0 else copysign(1.0, x)


def float64_to_int(value: float) -> int:
    "Implements connected method core.type Float64.toInt32()."
    if -0x8000_0001 < value < 0x8000_0000:
        return int(value)
    raise ParseError("out of Int32 range")


def float64_to_int_unsafe(value: float) -> int:
    "Implements connected method core.type Float64.toInt32Unsafe()."
    # Checks limits first to avoid absurdly large ints.
    if -0x8000_0001 < value < 0x8000_0000:
        return int(value)
    if isnan(value):
        return 0
    return -0x8000_0000 if value < 0 else 0x7FFF_FFFF


def float64_to_int64(value: float) -> int:
    "Implements connected method core.type Float64.toInt64()."
    if -0x1F_FFFF_FFFF_FFFF <= value <= 0x1F_FFFF_FFFF_FFFF:
        return int(value)
    raise ParseError("out of Int64 range")


def float64_to_int64_unsafe(value: float) -> int:
    "Implements connected method core.type Float64.toInt64Unsafe()."
    # Avoid converting crazy large float to int.
    if -0x8000_0000_0000_0000 <= value <= 0x7FFF_FFFF_FFFF_FFFF:
        return int(value)
    elif isnan(value):
        return 0
    else:
        return -0x8000_0000_0000_0000 if value < 0 else 0x7FFF_FFFF_FFFF_FFFF


def _ensure_dot_frac(text: str) -> str:
    if "." in text:
        return text
    elif "e" in text:
        return text.replace("e", ".0e")
    else:
        return text + ".0"


def float64_to_string(value: float) -> str:
    "Implements connected method core.type Float64.toString()."
    if value == inf:
        return "Infinity"
    elif value == -inf:
        return "-Infinity"
    elif isnan(value):
        return "NaN"
    else:
        return _ensure_dot_frac(str(value))


def boolean_to_string(value: bool) -> str:
    "Turns a boolean into a string (lowercase like temper)."
    return "true" if value else "false"


def date_to_string(value: Date) -> str:
    "Turns a date into a string, YYYY-MM-DD."
    return f"{value.year:04d}-{value.month:02d}-{value.day:02d}"


def date_from_iso_string(iso_string: str) -> Date:
    """
    Implements std/temporal's Date.fromIsoString, a date from text in
    YYYY-MM-DD form, raising std's `InvalidIsoDate` for other text, or no
    such day, imported only then, as std imports this runtime. It keeps
    no cause, as Python's error says the text, which Temper's never echo.
    """
    try:
        return Date.fromisoformat(iso_string)
    except ValueError:
        invalid = getattr(import_module("temper_std.temporal"), "InvalidIsoDate")
        raise invalid() from None


def date_of(year: int, month: int, day: int) -> Date:
    """
    Implements std/temporal's Date constructor, raising std's
    `InvalidDate` for no such date, imported only then, as std imports
    this runtime, caused by Python's error, as Temper's `throw new` in a
    handler would be.
    """
    try:
        return Date(year, month, day)
    except (ValueError, OverflowError) as e:
        invalid_date = getattr(import_module("temper_std.temporal"), "InvalidDate")
        raise invalid_date() from e


utc = timezone.utc


def date_today() -> Date:
    "Gets today's date as in UTC+0."
    return datetime.now(utc).date()


def years_between(start: Date, end: Date) -> int:
    year_delta = end.year - start.year
    month_delta = end.month - start.month
    if month_delta < 0 or (month_delta == 0 and end.day < start.day):
        year_delta -= 1
    return year_delta


def index_out_of_bounds(index: int, length: int) -> NoReturn:
    """Panics for an index out of bounds of a list or string of `length`, as
    core's docs say reading or writing there does, as `panic()` raises, past
    any `orelse`, with the message every backend gives for a list; for a
    string, in its own units (code points)."""
    raise BaseException(f"index {index} out of bounds for length {length}")


def string_get(s: str, i: int) -> int:
    if 0 <= i < len(s):
        return ord(s[i])
    index_out_of_bounds(i, len(s))


def string_count_between(s: str, left: int, right: int) -> int:
    n = len(s)
    left = min(left, n)
    right = max(left, min(right, n))
    return right - left


def string_for_each(s: str, f: Callable[[int], None]) -> None:
    for c in s:
        f(ord(c))


def string_has_at_least(s: str, left: int, right: int, min_count: int) -> bool:
    return string_count_between(s, left, right) >= min_count


def string_next(s: str, i: int) -> int:
    return min(len(s), i + 1)


def string_prev(s: str, i: int) -> int:
    return max(0, i - 1)


def string_step(s: str, i: int, by: int) -> int:
    if by >= 0:
        for _ in range(by):
            old_i = i
            i = string_next(s, i)
            if i == old_i:
                break
    else:
        for _ in range(-by):
            old_i = i
            i = string_prev(s, i)
            if i == old_i:
                break
    return i


def string_from_code_point(code_point: int) -> str:
    "A code point as a string, raising `InvalidCodePoint` where it isn't a Unicode scalar value."
    if not 0 <= code_point <= 0x10FFFF or 0xD800 <= code_point <= 0xDFFF:
        raise InvalidCodePoint()
    return chr(code_point)


def require_string_index(i: int) -> int:
    "Checked cast from i to StringIndex, an alias for a non-negative int"
    if i >= 0:
        return i
    panic(f"failed cast: require_string_index; {i!r} not >= 0")


def require_no_string_index(i: int) -> int:
    "Checked cast from i to NoStringIndex, a negative int"
    if i < 0:
        return i
    panic(f"failed cast: require_no_string_index; {i!r} not < 0")


utf32_type_code: str = ""


def string_from_code_points(code_points: Iterable[int]) -> str:
    global utf32_type_code
    # Find system needs if not yet initialized.
    if utf32_type_code == "":
        # Rely on at least one of these to be 4 bytes.
        utf32_type_code = next((_ for _ in ["I", "L"] if array(_, []).itemsize == 4))
    try:
        return array(utf32_type_code, code_points).tobytes().decode("utf-32")
    except (OverflowError, UnicodeDecodeError):
        # The first that isn't a Unicode scalar value.
        for code_point in code_points:
            string_from_code_point(code_point)
        raise


def string_split(string: str, separator: str) -> Sequence[str]:
    "split a string, returning a list of elements."
    return tuple(string.split(separator)) if separator else tuple(string)


def string_to_float64(string: str) -> float:
    """
    Convert string to float following Temper rules, else raise ParseError,
    with no cause, as Python's error says the text, which Temper's never
    echo.
    """
    # Presume the common case, which also handles "NaN" and "Infinity".
    try:
        result = float(string)
    except ValueError:
        raise ParseError("invalid Float64") from None
    trimmed = string.strip()
    # But guard against things not in Temper.
    if (
        trimmed.startswith(".")
        or trimmed.endswith(".")
        or (isnan(result) and string != "NaN")
        or (isinf(result) and not string.endswith("Infinity"))
    ):
        raise ParseError("invalid Float64")
    return result


def _parse_int(string: str, radix: Optional[int], low: int, high: int, message: str) -> int:
    "An int in [low, high] that `string` spells in `radix`, else raise ParseError."
    try:
        # A radix of 0 takes a prefix, as Temper doesn't.
        value = int(string, radix or 10) if radix != 0 else None
    except ValueError:
        value = None
    if value is None or not low <= value <= high:
        raise ParseError(message)
    return value


def string_to_int32(string: str, radix: Optional[int] = None) -> int:
    return _parse_int(string, radix, -0x8000_0000, 0x7FFF_FFFF, "invalid Int32")


def string_to_int64(string: str, radix: Optional[int] = None) -> int:
    return _parse_int(
        string, radix, -0x8000_0000_0000_0000, 0x7FFF_FFFF_FFFF_FFFF, "invalid Int64"
    )


# Walks (`list_filter`, `list_for_each`, `list_join`, `list_map`, and the
# `listed_reduce`s) iterate the list, and a list's iterator reads item 0,
# 1, 2, ... while the index is less than the list's length at that
# moment, as Temper's walks do, so a callback that changes the builder it
# walks sees its changes as they happen.


def list_filter(lst: Sequence[T], predicate: Callable[[T], bool]) -> Sequence[T]:
    "Filter a list of elements, aborting on no-result."
    return tuple(i for i in lst if predicate(i))


def list_for_each(lst: Sequence[T], action: Callable[[T], None]) -> None:
    "Execute a function on each element of the sequence in order"
    for el in lst:
        action(el)


def list_get(lst: Sequence[T], index: int) -> T:
    """Get an item from a list by index, panicking out of bounds. Tries the
    subscript, which is free on success from Python 3.11, rather than
    calling `len()` first; not Python's negative indices."""
    if index >= 0:
        try:
            return lst[index]
        except IndexError:
            pass
    index_out_of_bounds(index, len(lst))


def list_get_or(lst: Sequence[T], index: int, default: T) -> T:
    "Get an item from a list by index with a default."
    if 0 <= index < len(lst):
        return lst[index]
    else:
        return default


_lbaT = TypeVar("_lbaT")


def list_builder_add(
    lst: MutableSequence[_lbaT], elem: _lbaT, at: Optional[int] = Unset
) -> None:
    "Append a single element to a list."
    lst_len: int = len(lst)
    if at is Unset or at == lst_len:
        lst.append(elem)
    else:
        if at < 0 or at > lst_len:
            index_out_of_bounds(at, lst_len)
        lst.insert(at, elem)


def list_builder_add_all(
    lst: MutableSequence[T], elems: Sequence[T], at: Optional[int] = Unset
) -> None:
    "Append multiple elements to a list."
    lst_len: int = len(lst)
    if at is Unset or at == lst_len:
        lst.extend(elems)
    else:
        if at < 0 or at > lst_len:
            index_out_of_bounds(at, lst_len)
        lst[at:at] = elems


def list_join(lst: Sequence[T], separator: str, stringifier: Callable[[T], str]) -> str:
    "Join a list of items after converting them to strings."
    return separator.join(stringifier(i) for i in lst)


def list_map(lst: Sequence[T], func: Callable[[T], U]) -> Sequence[U]:
    "Map a list of elements."
    return tuple(func(i) for i in lst)


_lbrT = TypeVar("_lbrT")


def list_builder_remove_last(lst: MutableSequence[_lbrT]) -> _lbrT:
    "Removes and returns the last element, panicking if there's none."
    if lst:
        return lst.pop()
    index_out_of_bounds(-1, 0)


def list_builder_reverse(lst: MutableSequence[_lbrT]) -> None:
    "Reverses a list in place."
    lst.reverse()


_lbspT = TypeVar("_lbspT")


def list_builder_splice(
    lst: MutableSequence[_lbspT],
    index: Optional[int] = Unset,
    remove_count: Optional[int] = Unset,
    new_values: Optional[Sequence[_lbspT]] = Unset,
) -> Sequence[_lbspT]:
    "Remove some items and insert others."
    # Work through defaults and bounds.
    if index is Unset or index < 0:
        index = 0
    if remove_count is Unset:
        remove_count = len(lst)
    elif remove_count < 0:
        remove_count = 0
    # Now take care of business.
    end_index = index + remove_count
    result = tuple(lst[index:end_index])
    lst[index:end_index] = () if new_values is Unset else new_values
    return result


_lbsT = TypeVar("_lbsT")


def list_builder_set(lst: MutableSequence[_lbsT], idx: int, val: _lbsT) -> None:
    "Sets a list element, panicking out of bounds, as `list_get` reads one."
    if idx >= 0:
        try:
            lst[idx] = val
            return
        except IndexError:
            pass
    index_out_of_bounds(idx, len(lst))


_lbsoT = TypeVar("_lbsoT")


def list_builder_sort(
    lst: List[_lbsoT], compare: Callable[[_lbsoT, _lbsoT], int]
) -> None:
    """Sorts a copy, as other backends do, so a comparison may read the
    builder and change it: the sorted copy replaces a change that keeps
    its length, and one that changes its length panics, as `panic()`
    raises, past any `orelse`."""
    items = sorted(lst, key=cmp_to_key(compare))
    if len(lst) != len(items):
        raise BaseException("ListBuilder changed length during sort")
    lst[:] = items


_lbslT = TypeVar("_lbslT")


def list_slice(
    lst: Sequence[_lbslT], start_inclusive: int, end_exclusive: int
) -> Sequence[_lbslT]:
    "Almost exactly a Python slice, but indices are constrained to be >= 0."
    # TODO(tjp): Cheaper to always say tuple here, or separate out for ListBuilder use?
    return tuple(lst[max(start_inclusive, 0) : max(end_exclusive, 0)])


_lrT = TypeVar("_lrT")


def listed_reduce(
    lst: Sequence[_lrT], accumulate: Callable[[_lrT, _lrT], _lrT]
) -> _lrT:
    "Reduces from the first element, panicking if there's none."
    if not lst:
        index_out_of_bounds(0, 0)
    return reduce(accumulate, lst)


_lrfT = TypeVar("_lrfT")
_lrfU = TypeVar("_lrfU")


def listed_reduce_from(
    lst: Sequence[_lrfT], initial: _lrfU, accumulate: Callable[[_lrfU, _lrfT], _lrfU]
) -> _lrfU:
    return reduce(accumulate, lst, initial)


def listed_reduce_from_index(
    lst: Sequence[_lrfT],
    initial: _lrfU,
    index: int,
    accumulate: Callable[[_lrfU, _lrfT], _lrfU],
) -> _lrfU:
    """
    Implements core.listedReduceFromIndex: from `index`, none past the end;
    a negative index fails as `list_get` does.
    """
    if index < 0:
        list_get(lst, index)
    return reduce(accumulate, islice(lst, index, None), initial)


def listed_sorted(lst: Sequence[T], compare: Callable[[T, T], int]) -> Sequence[T]:
    return tuple(sorted(lst, key=cmp_to_key(compare)))


def listed_to_list(lst: Sequence[T]) -> Sequence[T]:
    if isinstance(lst, tuple):
        return lst
    else:
        return tuple(lst)


def deque_remove_first(deq: Deque[T]) -> T:
    """Defer to deque.popleft, except panicking when the deque is empty, as
    reading a list out of bounds does."""
    if not deq:
        index_out_of_bounds(0, 0)
    return deq.popleft()


def dense_bit_vector_set(instance: BitVector, idx: int, bit: bool) -> None:
    "Sets a bit within a BitVector."
    instance.set(idx, bit)


Key = TypeVar("Key")
Value = TypeVar("Value")


class Pair(Generic[Key, Value]):
    """
    A pair of a key and a value.
    Often used as Map entries
    """

    key: Key
    value: Value
    __slots__ = ("key", "value")

    def __init__(self, key: Key, value: Value) -> None:
        self.key = key
        self.value = value

    def __getitem__(self, index: int) -> Union[Key, Value]:
        if index == 0:
            return self.key
        elif index == 1:
            return self.value
        else:
            raise IndexError()


def map_constructor(
    entries: Sequence[Pair[Key, Value]],
) -> MappingProxyType[Key, Value]:
    "Implements Map's constructor."
    return MappingProxyType({entry.key: entry.value for entry in entries})


def map_builder_set(builder: Dict[Key, Value], key: Key, value: Value) -> None:
    "Sets entry on a MapBuilder."
    builder[key] = value


def mapped_has(mapped: Mapping[Key, Value], key: Key) -> bool:
    "Checks if a Mapped object has a Key key"
    # This can't be inlined well because order (mapped -> key) is swapped for
    # (key -> mapped). Which would be an issue if mapped and key were
    # expressions with SideEffects.
    return key in mapped


def mapped_to_map(mapped: Mapping[Key, Value]) -> MappingProxyType[Key, Value]:
    "Converts a Mapped to a Map."
    return MappingProxyType(dict(mapped))


def mapped_to_list(mapped: Mapping[Key, Value]) -> Sequence[Pair[Key, Value]]:
    "Implements .toList() for Mapping objects."
    return tuple(map(Pair, mapped.keys(), mapped.values()))


def mapped_to_list_builder(
    mapped: Mapping[Key, Value],
) -> MutableSequence[Pair[Key, Value]]:
    "Implements .toListBuilder() for Mapping objects."
    return list(map(Pair, mapped.keys(), mapped.values()))


def mapped_to_list_with(
    mapped: Mapping[Key, Value], func: Callable[[Key, Value], T]
) -> Sequence[T]:
    "Implements .toListWith{...} for Mapping objects."
    return tuple(func(key, mapped[key]) for key in mapped.keys())


def mapped_to_list_builder_with(
    mapped: Mapping[Key, Value], func: Callable[[Key, Value], T]
) -> MutableSequence[T]:
    "Implements .toListBuilderWith{...} for Mapping objects."
    return list(func(key, mapped[key]) for key in mapped.keys())


def mapped_for_each(
    mapped: Mapping[Key, Value], func: Callable[[Key, Value], None]
) -> None:
    "Implements .forEach {...} for Mapping objects."
    for key, value in mapped.items():
        func(key, value)


# Async support
#
# Temper runs one async block at a time and switches only at `await`, as the
# interpreter and JavaScript do (following Temper PR #532).  Every step of
# every coroutine, whether it is a launch or a resume after a promise
# settles, goes to the async runner.  The default runner is one FIFO ready
# queue that a single `temper-async` thread drains; `set_async_runner`
# installs another, such as `asyncio_runner(loop)`.  A promise may be settled
# on any thread (std/net settles them on I/O threads, host code anywhere);
# that only queues the waiter, so `complete_promise` returns before the
# waiter runs.
#
# `_turn` is held while a step runs, whatever the runner.  The entry point
# holds it while module top-level code runs (`top_level_turn`), so that no
# async block starts until that code is done.
#
# Generated code calls only the entry points (`async_launch`, `do_await`,
# `complete_promise`, and `top_level_turn`), never the queue, so the queue
# stays swappable: one queue per isolate or actor, many on a thread pool,
# would make today's single queue the one-isolate case.
_turn = threading.RLock()
# Whether this thread is in a turn: a step, or top-level code.
_turn_local = threading.local()
_ready: Deque[Callable[[], None]] = deque()
_ready_cv = threading.Condition()
_scheduler_thread: Optional[threading.Thread] = None
# Runs blocking I/O for std/net off the runner.
_io_executor = ThreadPoolExecutor(thread_name_prefix="temper-io")

AsyncRunner = Callable[[Callable[[], None]], None]
"""
Runs each step it's given, one at a time, in the order given, on some
thread other than the caller's when it can.  It may be called from any
thread.  A step takes its own turn, so it never overlaps another.
"""


def _in_turn() -> bool:
    return bool(getattr(_turn_local, "depth", 0))


@contextmanager
def _turn_held() -> Iterator[None]:
    with _turn:
        _turn_local.depth = getattr(_turn_local, "depth", 0) + 1
        try:
            yield
        finally:
            _turn_local.depth -= 1


# Steps queued or running and I/O in flight, which `finish_async_work`
# waits for, and the first failure that escaped a step since it last ran.
_busy = 0
_busy_cv = threading.Condition()
_escaped: Optional[BaseException] = None


def _add_busy(n: int) -> None:
    global _busy
    with _busy_cv:
        _busy += n
        if _busy == 0:
            _busy_cv.notify_all()


def _run_step(step: Callable[[], None]) -> None:
    "Runs one step in its turn.  Runners call this, on any thread."
    global _escaped
    try:
        with _turn_held():
            try:
                step()
            except BaseException as e:
                # One failing block must not stop the others, so a panic
                # doesn't end the runner's thread.  _step_async_coro
                # already printed anything else.
                if not isinstance(e, Exception):
                    print_exception(type(e), value=e, tb=e.__traceback__)
                with _busy_cv:
                    if _escaped is None:
                        _escaped = e
    finally:
        _add_busy(-1)


def finish_async_work() -> None:
    """
    Waits until no async step is queued or running and no I/O is in flight,
    as generated tests do after each test's body, then raises the first
    failure that escaped a step meanwhile, so the test fails with it.
    Blocks still awaiting a promise that nothing settles stay waiting.
    """
    global _escaped
    if _in_turn():
        raise RuntimeError("finish_async_work inside an async turn would deadlock")
    with _busy_cv:
        _busy_cv.wait_for(lambda: _busy == 0)
        escaped, _escaped = _escaped, None
    if escaped is not None:
        raise escaped


class _Test(Protocol):
    def soft_fail_to_hard(self) -> None: ...


@contextmanager
def end_test(test: _Test) -> Iterator[None]:
    """
    Runs a test's body, as generated tests do, then ends the test, even if
    the body raised: finishes the async work it started
    (`finish_async_work`), then fails it if it has failures so far
    (`soft_fail_to_hard`), each even if the other failed. The body's own
    failure wins, and the async work's wins over the soft failures; what
    fails besides is added to the failure that wins as a note, which its
    traceback shows.
    """
    try:
        yield
    except BaseException as failure:
        _end_test(test, failure)
        raise
    _end_test(test, None)


def _end_test(test: _Test, failure: Optional[BaseException]) -> None:
    failures: List[BaseException] = [] if failure is None else [failure]
    for end in (finish_async_work, test.soft_fail_to_hard):
        try:
            end()
        except BaseException as e:
            failures.append(e)
    if not failures:
        return
    first, *rest = failures
    for e in rest:
        first.add_note("The test also failed: " + "".join(format_exception_only(e)).strip())
    if failure is None:
        raise first


def _run_scheduler() -> None:
    while True:
        with _ready_cv:
            while not _ready:
                _ready_cv.wait()
            step = _ready.popleft()
        step()


def _default_runner(step: Callable[[], None]) -> None:
    "Queues a step to run on the `temper-async` thread."
    global _scheduler_thread
    with _ready_cv:
        _ready.append(step)
        if _scheduler_thread is None:
            _scheduler_thread = threading.Thread(
                target=_run_scheduler, name="temper-async", daemon=True
            )
            _scheduler_thread.start()
        _ready_cv.notify()


_runner: AsyncRunner = _default_runner


def set_async_runner(runner: Optional[AsyncRunner]) -> None:
    """
    Runs later async steps on `runner`, or on the default `temper-async`
    thread if None.  Steps already queued stay where they are, so set it
    before starting any Temper async work.
    """
    global _runner
    _runner = runner if runner is not None else _default_runner


def asyncio_runner(loop: "Optional[asyncio.AbstractEventLoop]" = None) -> AsyncRunner:
    """
    A runner that runs steps on an asyncio event loop, `loop` or the running
    one, through `loop.call_soon_threadsafe`, for `set_async_runner`.
    """
    import asyncio

    the_loop = loop if loop is not None else asyncio.get_running_loop()

    def run(step: Callable[[], None]) -> None:
        the_loop.call_soon_threadsafe(step)

    return run


def _schedule(step: Callable[[], None]) -> None:
    "Queues a step on the runner.  Safe from any thread."
    _add_busy(1)
    _runner(lambda: _run_step(step))


@contextmanager
def top_level_turn() -> Iterator[None]:
    """
    Holds off async blocks while the caller runs Temper top-level code, so
    that blocks launched by that code start after it finishes.
    """
    with _turn_held():
        yield


_tfT = TypeVar("_tfT")


class TemperFuture(Future[_tfT]):
    """
    The futures Temper makes for its promises: `concurrent.futures`
    futures, which asyncio code can also `await`.  A blocking `result` or
    `exception` inside a Temper turn, before the future settles, raises
    rather than deadlocking: the code that would settle it may need the turn.
    """

    def __await__(self) -> Generator[Any, None, _tfT]:
        import asyncio

        return asyncio.wrap_future(self).__await__()

    def result(self, timeout: Optional[float] = None) -> _tfT:
        _check_not_blocking(self)
        return super().result(timeout)

    def exception(self, timeout: Optional[float] = None) -> Optional[BaseException]:
        _check_not_blocking(self)
        return super().exception(timeout)


def _check_not_blocking(future: Future[Any]) -> None:
    if not future.done() and _in_turn():
        raise RuntimeError(
            "blocking on an unsettled Temper promise inside an async turn"
            " would deadlock; await it instead"
        )


# This lock guards _unresolved_count
_unresolved_count_lock = threading.Lock()
_unresolved_count = 0
# Signal this whenever _unresolved_count drops to 0
_all_resolved = threading.Event()
_all_resolved.set()


def _increment_unresolved_count() -> None:
    global _unresolved_count
    with _unresolved_count_lock:
        _unresolved_count += 1
        _all_resolved.clear()


def _decrement_unresolved_count() -> None:
    global _unresolved_count
    with _unresolved_count_lock:
        _unresolved_count -= 1
        if _unresolved_count <= 0:
            _all_resolved.set()


_nbuT = TypeVar("_nbuT")


# Support for Temper `new PromiseBuilder()`.
def new_unbound_promise() -> TemperFuture[_nbuT]:  # FTS [T] -> Future[T]
    global _unresolved_count
    with _unresolved_count_lock:
        _unresolved_count += 1
        _all_resolved.clear()
    p: TemperFuture[_nbuT] = TemperFuture()  # FTS [T]
    p.add_done_callback(lambda _: _decrement_unresolved_count())
    return p


# adapt_generator_factory routes a do_await function
# to Temper coroutine bodies so that they can yield
# one of these to indicate that the coroutine is awaiting
# the wrapped promise.
_AwaitingT = TypeVar("_AwaitingT")


class _Awaiting(Generic[_AwaitingT]):
    def __init__(self, future: Future[_AwaitingT]) -> None:
        self.future = future


_sacT = TypeVar("_sacT")


# Called to start a Temper coroutine when it is launched
# via `async{...}` and when a promise it is awaiting resolves.
def _step_async_coro(
    generator: Generator[None, _sacT, None],
    p: Optional[Future[_sacT]],
) -> None:
    """
    Start/resume a coroutine that might use await.

    When representing a possibly asynchronous coroutine as a generator, we
    need to step that generator.

    This happens in two cases:
    - we launch the coroutine so we need to step it once
    - a promise resolves that it was waiting on, so we need to send back the
      resolution (either a result or an exception) and start it running
    """
    yielded: Optional[Exception] = None
    # The caller must have incremented the unresolved count.
    # This try/finally takes care to decrement or hand responsibility
    # to decrement to another call of the same function.
    try:
        result: Optional[_sacT] = None
        exc = None

        if p is not None:
            exc = p.exception()
            if exc is None:
                result = p.result()
            elif isinstance(exc, Exception):
                # Each await of a broken promise raises a new
                # BrokenPromise, its trace its own, caused by what broke
                # it: `break_promise`'s own, or a host's exception, as
                # I/O's; a panic, a BaseException, passes.
                broken = BrokenPromise()
                broken.__cause__ = exc
                exc = broken
        try:
            if exc is not None:
                yielded = generator.throw(exc)
            else:
                yielded = generator.send(cast(_sacT, result))
        except StopIteration:
            pass
        except Exception as e:
            print_exception(type(e), value=e, tb=e.__traceback__)
            raise e
    finally:
        # If we stopped at another await call, register for another turn.
        if isinstance(yielded, _Awaiting):
            future = yielded.future

            # The next step call takes responsibility for decrementing the unresolved count. # noqa: E501
            # The future may settle on any thread, or may already have
            # settled, in which case this runs at once.  Either way the
            # resume waits its turn on the runner.
            def done_callback(p: Optional[Future[_sacT]]) -> None:
                _schedule(lambda: _step_async_coro(generator, p))

            future.add_done_callback(done_callback)
        else:
            # There is no following step call responsible for decrementing
            # the count
            _decrement_unresolved_count()


_agfT = TypeVar("_agfT")
# _agfARGS = TypeVarTuple("_agfARGS") # Future type syntax


def adapt_generator_factory(
    make_generator: Callable[..., Generator[None, _agfT, None]],
    # FTS: Callable[[Callable[[Future[_agfT]], _Awaiting[_agfT]], _agfARGS], Generator[None, _agfT, None]] # noqa: E501
) -> Callable[..., Generator[None, _agfT, None]]:  # FTS: [_agfARGS],
    """
    Take a generator factory and make it produce generators that
    know how to await.  The yielding function underlying the generator
    gets a `do_await` argument, before its regular initialization argument
    list.

    Then it can await by doing `yield do_await(some_future)`.
    The `yield` cedes control, and the `send` use in `_step_async_coro`
    allows for communicating the future's result  back to the generator
    body.
    """

    def make_awaiting_generator(
        *args: Any,  # FTS: _agfARGS
    ) -> Generator[None, _agfT, None]:
        def do_await(p: Future[_agfT]) -> _Awaiting[_agfT]:
            return _Awaiting(p)

        generator: Generator[None, _agfT, None] = make_generator(do_await, *args)
        return generator

    return make_awaiting_generator


def async_launch(generator_factory: Callable[[], Generator[None, T, None]]) -> None:
    """
    Launch a coroutine: queue its first step on the runner.
    Subsequent stepping is in response to promise resolution when it
    yields via its `do_await`.
    """
    generator = generator_factory()
    # No this increment will be undone by _step_async_coro
    _increment_unresolved_count()
    _schedule(lambda: _step_async_coro(generator, None))


def await_safe_to_exit() -> None:
    """
    Called by generated main methods to allow async tasks to complete:
    waits until every promise is settled and no async step is queued or
    running, then, if a failure escaped a step, which that step already
    printed, exits with status 1, as an uncaught failure at the top level
    would.
    """
    global _escaped
    if _in_turn():
        raise RuntimeError("await_safe_to_exit inside an async turn would deadlock")
    while True:
        _all_resolved.wait()
        with _busy_cv:
            _busy_cv.wait_for(lambda: _busy == 0)
            if _all_resolved.is_set():
                escaped, _escaped = _escaped, None
                break
    if escaped is not None:
        raise SystemExit(1)


def complete_promise(p: Future[T], resolution: T) -> None:
    """
    Resolves the promise with the given value, but, like Temper
    PromiseBuilder, second and subsequent resolutions are no-ops.
    """
    try:
        p.set_result(resolution)
    except InvalidStateError:
        pass


def break_promise(p: Future[T], exc: Union[BaseException, None] = None) -> None:
    """
    Resolves the promise exceptionally, but, like Temper
    PromiseBuilder, second and subsequent resolutions are no-ops.
    """
    if exc is None:
        exc = BrokenPromise()
    try:
        p.set_exception(exc)
    except InvalidStateError:
        pass


class NetResponse:
    def __init__(
        self,
        status: int,
        headers: Dict[str, str],
        body: TemperFuture[str],
    ):
        self.status = status
        self.headers = headers
        self._body = body

    @property
    def content_type(self) -> str:
        return self.headers["content-type"]

    @property
    def text(self) -> TemperFuture[str]:
        return self._body


# Support for std/net
def std_net_send(
    url: str,
    method: str,
    body_content: Optional[str],
    body_mime_type: Optional[str],
) -> TemperFuture[NetResponse]:
    # TODO: use aiohttp for truly asynchronous fetching
    # This is good enough for the infrequent client use case.
    data = None
    if body_content is not None:
        data = body_content.encode("utf-8")
    headers = {}
    if body_mime_type is not None:
        headers["content-type"] = body_mime_type
    request = urllib.request.Request(url, data, headers, method=method)
    net_response_future: TemperFuture[NetResponse] = new_unbound_promise()
    body_future: TemperFuture[str] = new_unbound_promise()

    # This blocks, so it runs on an I/O thread, not the runner.  Settling
    # the futures there queues their waiters on the runner.
    def do_fetch() -> None:
        try:
            fetch()
        finally:
            # After settling, which queued the waiters' steps.
            _add_busy(-1)

    def fetch() -> None:
        try:
            response = urllib.request.urlopen(request)
        except urllib.error.HTTPError as e:
            # urlopen raises for a 4xx or 5xx status, but the error is
            # itself the response, with its status, headers and body.
            # Resolve with it, as js and java do.
            response = e
        except (OSError, http.client.HTTPException) as e:
            # No response at all: refused, unreachable, malformed.
            # Settle the body too: await_safe_to_exit waits for every
            # promise made here, and nothing else would settle it.
            break_promise(body_future, e)
            break_promise(net_response_future, e)
            return
        with response:
            try:
                # TODO: use response headers to find body encoding.
                body_future.set_result(response.read().decode("utf-8"))
            except (OSError, http.client.HTTPException, UnicodeDecodeError) as e:
                # Anything that escapes here ends the worker with both
                # promises unsettled, and the program waits for them.
                body_future.set_exception(e)
            net_response_future.set_result(
                NetResponse(
                    status=response.status, headers=response.headers, body=body_future
                )
            )

    _add_busy(1)
    _io_executor.submit(do_fetch)
    return net_response_future


# Utility functions


def _utf8_size(code_point: int) -> int:
    if 0 <= code_point < 0o200:
        return 1
    elif 0o200 <= code_point < 0o4000:
        return 2
    elif 0o4000 <= code_point < 0o100000:
        return 3
    else:
        return 4


# never gets hit, so this is just to skip a check in the below function
_utf8_never = (0, 0, 0)

# (and_mask, or_mask, shift) triplets for each byte depending on the high 4 bits of a
# codepoint in UTF-8 encoding.
#
# | First code point | Last code point | Byte 0    | Byte 1    | Byte 2    | Byte 3    |
# | ---------------- | --------------- | --------- | --------- | --------- | --------- |
# | U+0000           | U+007F          | 0xxx_xxxx |           |           |           |
# | U+0080           | U+07FF          | 110x_xxxx | 10xx_xxxx |           |           |
# | U+0800           | U+FFFF          | 1110_xxxx | 10xx_xxxx | 10xx_xxxx |           |
# | U+10000          | U+10FFFF        | 1111_0xxx | 10xx_xxxx | 10xx_xxxx | 10xx_xxxx |
_utf8_byte_infos = (
    (0b0111_1111, 0, 0),
    _utf8_never,
    _utf8_never,
    _utf8_never,
    #
    (0b0001_1111, 0b1100_0000, 6),
    (0b0011_1111, 0b1000_0000, 0),
    _utf8_never,
    _utf8_never,
    #
    (0b0000_1111, 0b1110_0000, 12),
    (0b0011_1111, 0b1000_0000, 6),
    (0b0011_1111, 0b1000_0000, 0),
    _utf8_never,
    #
    (0b0000_0111, 0b1111_0000, 18),
    (0b0011_1111, 0b1000_0000, 12),
    (0b0011_1111, 0b1000_0000, 6),
    (0b0011_1111, 0b1000_0000, 0),
)


def _utf8_byte_of(code_point: int, byte_offset: int, n_bytes: int) -> int:
    and_mask, or_mask, shift = _utf8_byte_infos[(n_bytes - 1) * 4 + byte_offset]
    return ((code_point >> shift) & and_mask) | or_mask


def _utf16_size(char: str) -> int:
    return 1 + (ord(char) >= 0x10000)
