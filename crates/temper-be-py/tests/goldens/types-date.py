from datetime import date as _date_
from temper_core import (
    LoggingConsole as _LoggingConsole,
    date_from_iso_string as _date_from_iso_string,
    date_from_ymd as _date_from_ymd,
    date_to_string as _date_to_string,
    date_today as _date_today,
    int_add as _int_add,
    list_get as _list_get,
    years_between as _years_between,
)

__all__ = ()


def _date(year: int, month: int, day: int, /) -> _date_:
    subject: _date_ | None = _date_from_ymd(year, month, day)
    if subject is None:
        raise BaseException('panic')
    else:
        return subject


def _check(year: int, month: int, day: int, /) -> str:
    subject: str | None = None if (subject2 := _date_from_ymd(year, month, day)) is None else _date_to_string(subject2)
    if subject is None:
        return 'none'
    else:
        return subject


_console: _LoggingConsole = _LoggingConsole(__name__)
_d: _date_ = _date(2023, 6, 29)
_console.log(f'year    = {_d.year}\nmonth   = {_d.month}\nday     = {_d.day}\nweekday = {_d.isoweekday()}')
_console.log(f'ISO 8601: {_date_to_string(_d)}')
_yonks_ago: _date_ = _date(12, 11, 10)
_console.log(f'ISO 8601 yonks: {_date_to_string(_yonks_ago)}')
_console.log(f'yonksAgo.year = {_yonks_ago.year}')
_list = (1700, 1800, 1900, 2000, 2100, 2400)
_length = len(_list)
_i = 0
while _i < _length:
    _y = _list_get(_list, _i)
    _i = _int_add(_i, 1)
    _console.log(f'{_y}: Jan 1 weekday {_date(_y, 1, 1).isoweekday()}, Mar 1 weekday {_date(_y, 3, 1).isoweekday()}')
_console.log(f'{_check(2024, 2, 29)} {_check(2023, 2, 29)} {_check(1900, 2, 29)} {_check(2023, 4, 31)} {_check(2023, 13, 1)} {_check(2023, 0, 1)} {_check(2023, 1, 0)} {_check(2023, 12, 31)}')
_date_today()
_start: _date_ = _date(2010, 3, 21)
_first_years: int = _years_between(_start, _date(2012, 3, 20))
_console.log(f'First years between: {_first_years}')
_second_years: int = _years_between(_start, _date(2012, 3, 21))
_console.log(f'Second years between: {_second_years}')
_t_0: _date_
if (_subject := _date_from_iso_string('1596-03-31')) is None:
    raise BaseException('panic')
else:
    _t_0 = _subject
_rdc: _date_ = _t_0
_console.log(f'Happy birthday, René: day={_rdc.day}, month={_rdc.month}, year={_rdc.year}')
