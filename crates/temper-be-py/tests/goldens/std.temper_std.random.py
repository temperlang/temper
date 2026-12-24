from abc import ABCMeta as _ABCMeta, abstractmethod as _abstractmethod
from temper_core import (
    arith_bit_ushr64 as _arith_bit_ushr64,
    provide_service as _provide_service,
    std_random_system_strong_int64 as _std_random_system_strong_int64,
)

__all__ = ('Random',)


class Random(metaclass=_ABCMeta):
    __slots__ = ()

    @property
    @_abstractmethod
    def next_int64(self, /) -> int:
        ...

    @property
    def next_float64(self, /) -> float:
        return float(_arith_bit_ushr64(self.next_int64, 11)) * _two_to_the_minus53

    @property
    def next_signed_float64(self, /) -> float:
        return float(self.next_int64 >> (10 & 63)) * _two_to_the_minus53


class _SystemStrongRandom(Random):
    __slots__ = ()

    @property
    def next_int64(self, /) -> int:
        return _std_random_system_strong_int64()


_two_to_the_minus53: float = 1.1102230246251565e-16
_provide_service('std/random.type Random', _SystemStrongRandom())
