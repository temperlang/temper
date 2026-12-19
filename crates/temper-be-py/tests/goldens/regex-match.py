from collections.abc import Sequence as _Sequence_
from temper_core import (
    LoggingConsole as _LoggingConsole,
    MissingKey as _MissingKey,
    boolean_to_string as _boolean_to_string,
    int_add as _int_add,
    list_get as _list_get,
    list_join as _list_join,
    mapped_for_each as _mapped_for_each,
    mapped_get as _mapped_get,
    string_count_between as _string_count_between,
    string_next as _string_next,
)
from temper_std.regex import (
    Capture as _Capture,
    CodePoints as _CodePoints,
    CodeRange as _CodeRange,
    CodeSet as _CodeSet,
    Group as _Group,
    Match as _Match,
    Or as _Or,
    Regex as _Regex,
    RegexCaptureError as _RegexCaptureError,
    RegexError as _RegexError,
    RegexNode as _RegexNode,
    Repeat as _Repeat,
    Sequence as _Sequence,
    begin as _begin_,
    digit as _digit,
    dot as _dot,
    end as _end,
    entire as _entire,
    one_or_more as _one_or_more,
    optional as _optional,
    space as _space,
    word as _word_,
    word_boundary as _word_boundary,
)

__all__ = ()


def _check_group(group: _Group, /) -> None:
    name = group.name
    value = group.value
    begin = group.begin
    end = group.end
    size = str(_string_count_between(_text, begin, end))
    begin2 = str(_string_count_between(_text, 0, begin))
    _console.log(f"match group '{name}': '{value}' at {begin2} size {size}")


def _at(index: int, /) -> str:
    return str(_string_count_between(_abc, 0, index))


def _show_split(regex: _Regex, text: str, /) -> None:
    parts = regex.split(text)
    _console.log(f"split {text}: {len(parts)} [{_list_join(parts, '|', lambda it: it)}]")


def _show_captures(regex: _Regex, text: str, /) -> None:
    t_0: _Match
    if (subject := regex.find(text)) is None:
        raise BaseException('panic')
    else:
        t_0 = subject
    m = t_0
    line = f'[{m.full.value}]'
    t_1 = m.groups
    def fn(name: str, group: _Group, /) -> None:
        nonlocal line
        at = _string_count_between(text, 0, group.begin)
        line = f'{line} {name}={group.value}@{at}'
    _mapped_for_each(t_1, fn)
    _console.log(line)


_console: _LoggingConsole = _LoggingConsole(__name__)
_regex: _Regex
try:
    _regex = _Sequence((_one_or_more(_CodeSet((_CodePoints('ab'),))), _CodePoints('c'))).compiled()
except _RegexError as _failure:
    raise BaseException('panic') from _failure
_full: _Regex
try:
    _full = _entire(_regex.data).compiled()
except _RegexError as _failure2:
    raise BaseException('panic') from _failure2
_strings: _Sequence_[str] = ('abc', 'ac', 'bbabac', 'ab', 'dc', 'acc', 'cbc')
_length = len(_strings)
_i = 0
while _i < _length:
    _string = _list_get(_strings, _i)
    _i = _int_add(_i, 1)
    _console.log(f'found {_string}: {_boolean_to_string(_regex.found(_string))}')
    _console.log(f'matches {_string}: {_boolean_to_string(_full.found(_string))}')
_catcher: _Regex = _Regex(_Sequence((_Repeat(_CodePoints('a'), 1, None, False), _Capture('intro', _Repeat(_CodePoints('b'), 1, None, False)), _CodePoints('c'), _Or((_Capture('option1', _CodePoints('d')), _Capture('alphaOption2', _CodePoints('e')))))))
_text: str = '🌍aaabbceef'
_t_0: _Match
if (_subject := _catcher.find(_text)) is None:
    raise BaseException('panic')
else:
    _t_0 = _subject
_match: _Match = _t_0
_check_group(_match.full)
_check_group(_mapped_get(_match.groups, 'intro'))
_check_group(_mapped_get(_match.groups, 'alphaOption2'))
_thing: _Regex = _Regex(_Repeat(_CodeSet((_CodeRange(97, 122),), False), 1, None, False))
_multi_text: str = '---abc---xyz---'
_t_1: _Match
if (_subject2 := _thing.find(_multi_text)) is None:
    raise BaseException('panic')
else:
    _t_1 = _subject2
_first: _Match = _t_1
_t_2: _Match
if (_subject3 := _thing.find(_multi_text, _first.full.end)) is None:
    raise BaseException('panic')
else:
    _t_2 = _subject3
_second: _Match = _t_2
_console.log(f'Found both {_first.full.value} and {_second.full.value}.')
_more_text: str = '🌍aaabbcee🌎abcd🌏'


def _fn(match: _Match, /) -> str:
    groups = match.groups
    try:
        option1 = _mapped_get(groups, 'option1').value
    except _MissingKey:
        option1 = ''
    try:
        alpha_option2 = _mapped_get(groups, 'alphaOption2').value
    except _MissingKey:
        alpha_option2 = ''
    begin = _string_count_between(_more_text, 0, match.full.begin)
    return f'-{option1}{alpha_option2}{begin}-'


_replaced: str = _catcher.replace(_more_text, _fn)
_console.log(f'replaced: {_replaced}')
_not_replaced: str = _catcher.replace('nope', lambda match: 'hi')
_console.log(f'not replaced: {_not_replaced}')
_no_match: str = 'sorry' if (_subject4 := None if (_subject5 := None if (_subject6 := _catcher.find('not here')) is None else _subject6.full) is None else _subject5.value) is None else _subject4
_console.log(f'No match says {_no_match}')
_or: _RegexNode = _Regex(_Or((_CodePoints('ab'), _CodePoints('bc')))).data
_option1: str = 'ab'
_option2: str = 'bc'
_option_none: str = 'cb'
_t_3: bool
try:
    _t_3 = _or.found(_option1)
except _RegexError as _failure3:
    raise BaseException('panic') from _failure3
_console.log(f'or option 1: {_boolean_to_string(_t_3)}')
_t_4: bool
try:
    _t_4 = _or.found(_option2)
except _RegexError as _failure4:
    raise BaseException('panic') from _failure4
_console.log(f'or option 2: {_boolean_to_string(_t_4)}')
_t_5: bool
try:
    _t_5 = _or.found(_option_none)
except _RegexError as _failure5:
    raise BaseException('panic') from _failure5
_console.log(f'or option none: {_boolean_to_string(_t_5)}')
_begin: _Regex = _Regex(_Sequence((_begin_, _CodePoints('a'))))
_begins_with_a_true: str = 'ab'
_begins_with_a_false: str = 'bab'
_console.log(f'begin true: {_boolean_to_string(_begin.found(_begins_with_a_true))}')
_console.log(f'begin false: {_boolean_to_string(_begin.found(_begins_with_a_false))}')
_negated_basic: _Regex
try:
    _negated_basic = _entire(_Regex(_Sequence((_CodePoints('a'), _CodeSet((_CodeRange(97, 99),), True)))).data).compiled()
except _RegexError as _failure6:
    raise BaseException('panic') from _failure6
_nb_true: str = 'a🌍'
_nb_false: str = 'ac'
_console.log(f'negated basic true: {_boolean_to_string(_negated_basic.found(_nb_true))}')
_console.log(f'negated basic false: {_boolean_to_string(_negated_basic.found(_nb_false))}')
_simpler_lines: str = 'It was the best of times.\nIt was the worst of times.'
_console.log('-' if (_subject7 := None if (_subject8 := None if (_subject9 := _Regex(_Repeat(_CodeSet((), True), 1, None, False)).find(_simpler_lines)) is None else _subject9.full) is None else _subject8.value) is None else _subject7)
_console.log('-' if (_subject10 := None if (_subject11 := None if (_subject12 := _Regex(_Repeat(_CodeSet((), False), 1, None, False)).find(_simpler_lines)) is None else _subject12.full) is None else _subject11.value) is None else _subject10)
_any_code: _CodeSet = _CodeSet((), True)
_one_code: _Regex
try:
    _one_code = _entire(_any_code).compiled()
except _RegexError as _failure7:
    raise BaseException('panic') from _failure7
_two_codes: _Regex
try:
    _two_codes = _entire(_Repeat(_any_code, 2, 2)).compiled()
except _RegexError as _failure8:
    raise BaseException('panic') from _failure8
_two_basic: _Regex
try:
    _two_basic = _entire(_Repeat(_CodeSet((_CodeRange(0, 65535),)), 2, 2)).compiled()
except _RegexError as _failure9:
    raise BaseException('panic') from _failure9
_console.log(f"any: {_boolean_to_string(_Regex(_Sequence((_begin_, _CodeSet((), True), _end))).found('🌍'))} {_boolean_to_string(_one_code.found('🌍'))} {_boolean_to_string(_two_codes.found('🌍'))} {_boolean_to_string(_two_codes.found('a🌍'))}")
_console.log(f"halves: {_boolean_to_string(_Regex(_Sequence((_begin_, _Repeat(_dot, 2, 2, False), _end))).found('🌍'))} {_boolean_to_string(_two_basic.found('🌍'))} {_boolean_to_string(_two_basic.found('ab'))}")
_not_low: _Regex
try:
    _not_low = _one_or_more(_CodeSet((_CodeRange(0, 47),), True)).compiled()
except _RegexError as _failure10:
    raise BaseException('panic') from _failure10
_console.log(f"not low: {'-' if (_subject13 := None if (_subject14 := None if (_subject15 := _not_low.find('-/a🌍-')) is None else _subject15.full) is None else _subject14.value) is None else _subject13}")
_console.log('not space or >: ' + ('-' if (_subject16 := None if (_subject17 := None if (_subject18 := _Regex(_Repeat(_CodeSet((_CodePoints('\t'), _CodePoints('\n'), _CodePoints(' '), _CodePoints('>')), True), 1, None, False)).find('ab>c')) is None else _subject18.full) is None else _subject17.value) is None else _subject16))
_id_start: _RegexNode = _Regex(_CodeSet((_CodeRange(97, 122), _CodeRange(65, 90), _CodePoints('_')), False)).data
_id_continue: _Or = _Or((_id_start, _Regex(_CodeSet((_CodeRange(48, 57),), False)).data))
_word: _Regex
try:
    _word = _Sequence((_word_boundary, _id_start, _Repeat(_id_continue, 0, None), _word_boundary)).compiled()
except _RegexError as _failure11:
    raise BaseException('panic') from _failure11
_expected: str = 'def_456'
_found: str = '-' if (_subject19 := None if (_subject20 := None if (_subject21 := _word.find(f'123_abc {_expected} ghi_789')) is None else _subject21.full) is None else _subject20.value) is None else _subject19
_console.log(f'Found id: {_found}')
_string_to_escape: str = '$(*^'
_regex_with_interpolated_string: _Regex = _Regex(_Sequence((_dot, _Repeat(_CodePoints(_string_to_escape), 1, None, False), _dot)))
_string_to_escape_and_more: str = f'a{_string_to_escape}{_string_to_escape}b'
_t_6: _Match
if (_subject22 := _regex_with_interpolated_string.find(_string_to_escape_and_more)) is None:
    raise BaseException('panic')
else:
    _t_6 = _subject22
_escaped_match: _Match = _t_6
_console.log(_escaped_match.full.value)
_t_7: _Match
if (_subject23 := _Regex(_Sequence((_dot, _Capture('full', _dot)))).find('ab')) is None:
    raise BaseException('panic')
else:
    _t_7 = _subject23
_own_full_match: _Match = _t_7
_own_full: str = _mapped_get(_own_full_match.groups, 'full').value
_console.log(f'Own full: {_own_full} vs {_own_full_match.full.value}')
_combo_lines: str = 'It was the best\nof times.\r\n\rIt was the worst of times.'
_list = _Regex(_Or((_CodePoints('\n'), _Sequence((_CodePoints('\r'), _Repeat(_CodePoints('\n'), 0, 1, False)))))).split(_combo_lines)
_length2 = len(_list)
_i2 = 0
while _i2 < _length2:
    _line = _list_get(_list, _i2)
    _i2 = _int_add(_i2, 1)
    _console.log(f'{_line};')
_abc: str = 'abcbc'
_after_a: int = _string_next(_abc, 0)
_caret: str = '-' if (_subject24 := None if (_subject25 := None if (_subject26 := _Regex(_Sequence((_begin_, _CodePoints('b')))).find(_abc, _after_a)) is None else _subject26.full) is None else _subject25.value) is None else _subject24
_edge: str = '-' if (_subject27 := None if (_subject28 := None if (_subject29 := _Regex(_Sequence((_word_boundary, _CodePoints('b')))).find(_abc, _after_a)) is None else _subject29.full) is None else _subject28.value) is None else _subject27
_t_8: _Match
if (_subject30 := _Regex(_Sequence((_CodePoints('b'), _Capture('c', _CodePoints('c'))))).find(_abc, _string_next(_abc, _after_a))) is None:
    raise BaseException('panic')
else:
    _t_8 = _subject30
_later: _Match = _t_8
_later_c: _Group = _mapped_get(_later.groups, 'c')
_console.log(f'from 1: ^b {_caret}, \\bb {_edge}')
_console.log(f'from 2: full at {_at(_later.full.begin)}, c at {_at(_later_c.begin)}')
_top_basic: _Regex
try:
    _top_basic = _CodeSet((_CodeRange(65520, 65535),)).compiled()
except _RegexError as _failure12:
    raise BaseException('panic') from _failure12
_ffff: bool
try:
    _ffff = _CodePoints('￿').found('￿')
except _RegexError as _failure13:
    raise BaseException('panic') from _failure13
_console.log(f"U+FFFF: {_boolean_to_string(_top_basic.found('x￿'))} {_boolean_to_string(_ffff)}")
_t_9: _Match
if (_subject31 := _Regex(_Sequence((_Capture('a', _CodePoints('x')), _Repeat(_Capture('b', _CodePoints('y')), 0, 1, False), _Capture('c', _CodePoints('z'))))).find('xz')) is None:
    raise BaseException('panic')
else:
    _t_9 = _subject31
_named: _Match = _t_9
_console.log(f"groups: {_list_join(list(_named.groups.keys()), ',', lambda it: it)}")
_show_split(_Regex(_Capture('d', _CodeSet((_CodeRange(48, 57),), False))), 'a1b2c')
_show_split(_Regex(_Or((_Capture('x', _CodePoints('-')), _CodePoints(',')))), 'a-b,c')
_show_split(_Regex(_Repeat(_CodePoints('x'), 0, None, False)), 'axb')
_show_split(_Regex(_CodePoints(',')), ',a,b,')
_show_split(_Regex(_CodePoints(',')), '')
_show_split(_Regex(_Repeat(_CodePoints('x'), 0, None, False)), '')
_console.log(f"replaced: [{_Regex(_CodePoints('a')).replace('ab', lambda m: '')}]")
_dot_text: str = 'a\rb\u2028c\x85d🌍'
_dots: _Sequence_[str] = _Regex(_Repeat(_dot, 1, None, False)).split(_dot_text)
_console.log('dot: ' + str(len(_dots)) + ' ' + _boolean_to_string(_Regex(_Sequence((_begin_, _dot, _end))).found('🌍')) + ' ' + _boolean_to_string(_Regex(_Sequence((_begin_, _dot, _end))).found('\x85')) + ' ' + ('-' if (_subject32 := None if (_subject33 := None if (_subject34 := _Regex(_dot).find('🌍')) is None else _subject34.full) is None else _subject33.value) is None else _subject32))
_console.log('end: ' + _boolean_to_string(_Regex(_Sequence((_CodePoints('a'), _end))).found('a\n')) + ' ' + _boolean_to_string(_Regex(_Sequence((_CodePoints('a'), _end))).found('a')))
_console.log(f"digit: {_boolean_to_string(_Regex(_digit).found('٣'))} {_boolean_to_string(_Regex(_CodeSet((_digit,), False)).found('٣'))}")
_console.log(f"word: {_boolean_to_string(_Regex(_word_).found('é'))} {_boolean_to_string(_Regex(_CodeSet((_word_,), True)).found('é'))}")
_console.log(f"boundary: {_boolean_to_string(_Regex(_Sequence((_CodePoints('a'), _word_boundary))).found('aπ'))} {_boolean_to_string(_Regex(_Sequence((_word_boundary, _CodePoints('π')))).found('π'))}")
_spaces: str = '\t\n\x0b\x0c\r     \u2028\u2029  　\ufeff'
_console.log(f"space: {_boolean_to_string(_Regex(_Sequence((_begin_, _Repeat(_space, 1, None, False), _end))).found(_spaces))} {_boolean_to_string(_Regex(_Sequence((_begin_, _Repeat(_CodeSet((_space,), False), 1, None, False), _end))).found(_spaces))} {_boolean_to_string(_Regex(_CodeSet((_space,), True)).found(' '))}")
_console.log('not space: ' + _boolean_to_string(_Regex(_space).found('\x0e\x85᠎\u200b')) + ' ' + ('-' if (_subject35 := None if (_subject36 := None if (_subject37 := _Regex(_Repeat(_CodeSet((_space,), True), 1, None, False)).find(' x　')) is None else _subject37.full) is None else _subject36.value) is None else _subject35))
_show_captures(_Regex(_Repeat(_Capture('a', _Repeat(_CodePoints('a'), 1, None, False)), 0, None, False)), 'aab')
_show_captures(_Regex(_Repeat(_Repeat(_CodePoints('a'), 0, 1, False), 0, None, False)), 'aab')
_show_captures(_Regex(_Repeat(_Capture('a', _CodePoints('ab')), 1, None, False)), 'ababx')
_show_captures(_Regex(_Repeat(_Sequence((_Capture('a', _CodePoints('a')), _Capture('b', _CodePoints('b')))), 1, None, False)), 'abab')
_show_captures(_Regex(_Repeat(_Capture('a', _CodePoints('a')), 0, 1, False)), 'b')
_show_captures(_Regex(_Repeat(_Capture('a', _CodePoints('a')), 0, 1, False)), 'a')
_show_captures(_Regex(_Repeat(_Sequence((_Capture('key', _Repeat(_CodeSet((_CodeRange(97, 122),), False), 1, None, False)), _CodePoints('='), _Capture('value', _Repeat(_CodeSet((_CodeRange(48, 57),), False), 1, None, False)), _CodePoints(';'))), 0, None, False)), 'x=1;yy=22;')
_show_captures(_Regex(_Repeat(_Sequence((_Repeat(_Capture('a', _CodePoints('a')), 1, None, False), _CodePoints('c'))), 1, None, False)), 'aacac')
_show_captures(_Regex(_Repeat(_Capture('outer', _Sequence((_Repeat(_Capture('inner', _CodeSet((_CodeRange(48, 57),), False)), 1, None, False), _CodePoints(',')))), 1, None, False)), '1,23,')
_show_split(_Regex(_Repeat(_Sequence((_CodePoints('-'), _Capture('d', _CodeSet((_CodeRange(48, 57),), False)))), 1, None, False)), 'a-1-2b-3c')
_a: _CodePoints = _CodePoints('a')
_b: _CodePoints = _CodePoints('b')
_rejected: _Sequence_[_Repeat] = (_Repeat(_Capture('a', _optional(_a)), 0, None), _one_or_more(_Capture('a', _Or((_a, _optional(_b))))), _one_or_more(_Or((_Capture('a', _a), _b))), _one_or_more(_Capture('a', _Or((_a, _Capture('b', _b))))), _one_or_more(_Sequence((_CodePoints('x'), _optional(_Capture('a', _a))))))
_length3 = len(_rejected)
_i3 = 0
while _i3 < _length3:
    _node = _list_get(_rejected, _i3)
    _i3 = _int_add(_i3, 1)
    try:
        _node.compiled()
        _problem = 'compiled'
    except _RegexError as _e:
        _problem = _e.problem if isinstance(_e, _RegexCaptureError) else 'other'
    _console.log(f'rejected: {_problem}')
