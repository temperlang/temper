from temper_core import int_add as _int_add
from temper_std.regex import dot as _dot, one_or_more as _one_or_more

__all__ = ('wheels', 'Wheel')


def wheels() -> int:
    return 4


class Wheel:
    __slots__ = ()

    def spokes(self, /) -> int:
        return _int_add(wheels(), _one_or_more(_dot).min)
