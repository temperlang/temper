from abc import ABCMeta as _ABCMeta, abstractmethod as _abstractmethod

__all__ = ('TemporalError', 'InvalidDate', 'InvalidIsoDate')


class TemporalError(Exception, metaclass=_ABCMeta):
    __slots__ = ()

    @property
    @_abstractmethod
    def message(self, /) -> str:
        ...

    def __str__(self, /) -> str:
        return self.message


class InvalidDate(TemporalError):
    __slots__ = ()

    @property
    def message(self, /) -> str:
        return 'invalid date'


class InvalidIsoDate(TemporalError):
    __slots__ = ()

    @property
    def message(self, /) -> str:
        return 'invalid iso date'
