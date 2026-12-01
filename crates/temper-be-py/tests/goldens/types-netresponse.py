from collections.abc import Callable as _Callable
from concurrent.futures import Future as _Future
from temper_core import (
    LoggingConsole as _LoggingConsole,
    NetResponse as _NetResponse,
    adapt_generator_factory as _adapt_generator_factory,
    async_launch as _async_launch,
)
from temper_std.net import NetRequest as _NetRequest
from typing import Any as _Any, Generator as _Generator

__all__ = ()

_console: _LoggingConsole = _LoggingConsole(__name__)
_url: str = f'http://127.0.0.1:{28461}'


@_adapt_generator_factory
def _fn(do_await: _Callable[[_Future[_Any]], _Any], /) -> _Generator[_Any, _Any, None]:
    req = _NetRequest(_url)
    req.post('[]', 'application/json')
    resp: _NetResponse | None = yield do_await(req.send())
    if resp is None:
        _console.log('failed')
    elif resp.status == 200:
        body = 'missing' if (subject := (yield do_await(resp.text))) is None else subject
        _console.log(f'Thanks, server.  I got {body}.')
    else:
        _console.log(f'HTTP status was not 200: {resp.status}!')


_async_launch(_fn)
