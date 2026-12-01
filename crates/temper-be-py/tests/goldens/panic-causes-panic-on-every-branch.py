from temper_core import LoggingConsole as _LoggingConsole

__all__ = ()


def _positive(n: int, /) -> int | None:
    if n <= 0:
        return None
    return n


_console: _LoggingConsole = _LoggingConsole(__name__)
_console.log('before')
_k: int = 0 if (_subject := _positive(1)) is None else _subject
if _k > 0:
    raise BaseException('panic')
else:
    _subject2: int | None = _positive(-1)
    if _subject2 is None:
        raise BaseException('panic')
    raise BaseException('panic')
_console.log('after')
