# `std/regex`: regular expressions

```temper
let { Regex, Match, Group } = import("std/regex");
```

Temper has its own regular expression dialect, which each backend runs
on its host's engine (Lua on a bundled one). Write a literal, `/…/`, or
build a pattern as data from `RegexNode`s; either way, it compiles to a
`Regex`:

```temper
let { Regex } = import("std/regex");

let word = /(?first=[a-z]+)-(?second=[a-z]+)/;
let m = word.find("well-known") ?? panic();
console.log(m.groups["second"].value); //!outputs "known"
console.log(word.find("nothing")?.full?.value ?? "none"); //!outputs "none"
console.log(word.replace("hi-there") { m => "[${m.full.value}]" }); //!outputs "[hi-there]"
// ✅
```

The [regular expressions tutorial](../guide/tutorial/07-regex.md) walks
through the dialect and the data model. A named group is `(?name=…)`.

> **Note:** Temper's earlier releases also accept `(?<name>…)`, as the
> std's own docs write it; now it says `lookaround and (?<name>...)
> aren't supported; use (?name=pattern)`
> ([inconsistencies](../inconsistencies.md#i22-named-groups-in-regular-expressions)).

| Member | What it does |
|---|---|
| `found(text)` | Whether the pattern matches anywhere in `text` |
| `find(text, begin)` | The first `Match` from `begin`, or `null` if none |
| `replace(text, replacer)` | Replaces each match with `replacer(match)`; fails as `replacer` does |
| `split(text)` | The parts between matches, each capture's text between them |
| `Match.full`, `Match.groups` | The whole match, and named groups, each a `Group` |
| `Group.name`, `value`, `begin`, `end` | A group's name, text, and where it is |

To build patterns as data, `RegexNode` has the kinds of node:
`Sequence`, `Or`, `Repeat` (with `oneOrMore`, `optional`, and
`entire`), `Capture`, `CodePoints`, `CodeRange`, and `CodeSet`, and the
specials `Begin`, `End`, `Dot`, `WordBoundary`, `Digit`, `Space`, and
`Word`. Any of them `compiled()` is a `Regex`, or throws a `RegexError`
for a pattern std rejects (below), as do a node's own `found`, `find`,
`replace`, and `split`. Unicode properties and case folding aren't
supported yet.

## Same meaning everywhere

A pattern means what it would in JavaScript (with its `u` flag), on
every backend; other hosts' engines differ, so the backends write
patterns their engines read that way:

- `.` is any code point but a line end: `\n`, `\r`, U+2028, or U+2029.
- `^` and `$` are the start and end of the text only, even for a `find`
  from later in it, and `$` not before a final newline.
- `\d`, `\w`, and `\b` are ASCII; `\s` is JavaScript's white space,
  ASCII's plus U+00A0, U+1680, U+2000 to U+200A, U+2028, U+2029,
  U+202F, U+205F, U+3000, and U+FEFF.
- A match's `groups` has the captures that took part, in the pattern's
  order; positions are from the start of the text.
- `split`, as JavaScript's, puts each capture's text between the
  pieces (an empty string for one that took no part), never splits by an
  empty match where a piece starts or at the very end, and keeps empty
  pieces.

## Captures inside repeats

A capture inside a repeat holds what the repeat's last pass matched.
Hosts disagree where a pass may skip the capture or match empty text, so
std rejects those patterns: a literal is a compile-time error, and
`compiled()` throws a `RegexCaptureError` (a `RegexError`); `new
Regex(node)`, for nodes known to be fine, panics instead. For each
repeat whose item holds a capture:

1. **No empty passes**: if the repeat may stop after its minimum (`?`,
   `*`, `+`, `{m,n}` with *n* over *m*, or `{m,}`), its item can't
   match the empty string.
2. **Every capture every pass**: if the repeat can run more than once,
   each capture in it is reached only through sequences, captures, and
   repeats with a minimum of at least one, never an or (`|`) or a
   repeat that may run zero times.

| Pattern | |
|---|---|
| `(?a=a?)*`, `(?a=a\|b?)+` | rejected: the item can match empty text |
| `(?:(?a=a)\|b)+`, `(?a=a\|(?b=b))+`, `(?:x(?a=a)?)+` | rejected: a pass may skip a capture |
| `(?a=a+)*`, `(?:a?)*`, `(?a=ab)+`, `(?:(?a=a)(?b=b))+`, `(?a=a)?` | fine |

To fix one, make the group non-capturing, as `(?:…)`, move the capture
out of the repeat, as `(?a=(?:a|b)+)`, or restructure. A literal's
interpolated text counts as maybe empty.

`replace` is generic over what its callback fails with, as core's `map`
is (its `Replacer<E>` throws `E`): the first error passes out, with no
result, and the replacer isn't called again; where the callback can't fail, neither can `replace`. A
`RegexNode`'s own `replace` takes only a callback that can't fail (an
interface's method can't be generic); `compiled()` gives the `Regex`
whose `replace` takes one that may.

Source: [regex.temper.md](../../lib/std/regex/regex.temper.md).
