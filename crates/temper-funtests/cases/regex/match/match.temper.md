# Regex Match Test

Match compile-time constant regexes against strings.

Compile-time constant regexes used only for matching can be converted by
backends directly into the backend representation. We don't need to keep our
own representation around at all.

Compile-time transformation isn't yet implemented, but the same behavior is
supported at runtime as well. Once both are supported, we should test both.

## Test Case 1

### Structurally built regex patterns

In addition to a macro to parse our own regex dialect at compile-time, you can
also build regexes structurally. The macro parser builds these objects.
`compiled()` throws a `RegexError` for a pattern std can't run the same way
on every backend (see "Captures inside repeats" below), so a pattern known to
be fine says `orelse panic()`.

    // Equivalent to: let regex = /[ab]+c/;
    let regex = new Sequence([
      oneOrMore(new CodeSet([new CodePoints("ab")])),
      new CodePoints("c"),
    ]).compiled() orelse panic();
    let full = entire(regex.data).compiled() orelse panic();

### Matching regex objects against strings

Here we test only Boolean matches. We will test found strings and captures in
the future.

    let strings = [
      // Positive found and matches
      "abc",
      "ac",
      "bbabac",
      // Negative found and matches
      "ab",
      "dc",
      // Positive found, negative matches
      "acc",
      "cbc",
    ];
    // TODO(tjp, regex): Use forEach when we have that instead of abusing map.
    strings.forEach { string =>
      console.log("found ${string}: ${regex.found(string)}");
      console.log("matches ${string}: ${full.found(string)}");
    }

### Expected results

```log
found abc: true
matches abc: true
found ac: true
matches ac: true
found bbabac: true
matches bbabac: true
found ab: false
matches ab: false
found dc: false
matches dc: false
found acc: true
matches acc: false
found cbc: true
matches cbc: false
```

## Test Case 2: Match details

### Match found

We can also get detailed match information. Different backends have different
capabilities. For example, .NET can report all repeated groups for a given
capture, but some remember only one, so support only what's common here.

    let catcher = /a+(?intro=b+)c(?:(?option1=d)|(?alphaOption2=e))/;

Now capture and print everything out.

Also, use supplemental plane code point to start out, and leave a suffix.

    let text = "🌍aaabbceef";
    let match = catcher.find(text) ?? panic();
    let checkGroup(group: Group): Void {
      let { name, value, begin, end } = group;
      let size = text.countBetween(begin, end).toString();
      let begin = text.countBetween(String.begin, begin).toString();
      console.log(
        "match group '${name}': '${value}' at ${begin} size ${size}"
      );
    }
    checkGroup(match.full);
    checkGroup(match.groups["intro"]);
    checkGroup(match.groups["alphaOption2"]);

Map iteration order is defined to be the order in which names appear in the pattern, so this list is reliable.

```log
match group 'full': 'aaabbce' at 1 size 7
match group 'intro': 'bb' at 4 size 2
match group 'alphaOption2': 'e' at 7 size 1
```

### Find from index

Picking up where we leave off is useful for parsing richer text. `find`
gives null where there's no match, so `?? panic()` says there is one.

    let thing = /[a-z]+/;
    let multiText = "---abc---xyz---";
    let first = thing.find(multiText) ?? panic();
    let second = thing.find(multiText, first.full.end) ?? panic();
    console.log("Found both ${first.full.value} and ${second.full.value}.");

```log
Found both abc and xyz.
```

### Replace

We can also do replacement.

Note that callbacks are supported in at least dotnet, java, js, and python. They
also more naturally adapt to custom types. And purposely use code points beyond
16 bits in the spacing.

    // let replaced = catcher.replace<Result>("🌍aaabbceef") { result => ... }
    let moreText = "🌍aaabbcee🌎abcd🌏";
    let replaced = catcher.replace(moreText) { match =>
      // Can we compile-time convert callbacks to simple template as applicable?
      let { groups } = match;
      let option1 = groups["option1"].value orelse "";
      let alphaOption2 = groups["alphaOption2"].value orelse "";
      let begin = moreText.countBetween(String.begin, match.full.begin);
      "-${option1}${alphaOption2}${begin}-"
    };
    console.log("replaced: ${replaced}");
    // Also check a no-match case.
    let notReplaced = catcher.replace("nope") { match => "hi" };
    console.log("not replaced: ${notReplaced}");

And only one "e" is replaced, as the pattern takes one "d" or "e".

```log
replaced: 🌍-e1-e🌎-d10-🌏
not replaced: nope
```

### No match

And when we have no match, `find` gives null, so `?.` and `??` give a
default result.

    let noMatch = catcher.find("not here")?.full?.value ?? "sorry";
    console.log("No match says ${noMatch}");

```log
No match says sorry
```

## Additional Tests

At some point, we should port the randomized property testing of regexes from
Kotlin to Temper, but for now, here are a few hand-designed tests of additional
features.

This still doesn't test everything, but it tests at least some things.

### Or options

We also have convenience methods on uncompiled regex data. They require
inefficient compiling on the fly, but they should still work. Like
`compiled()`, they throw a `RegexError` for a pattern std rejects.

    let or = /ab|bc/.data;
    let option1 = "ab";
    let option2 = "bc";
    let optionNone = "cb";
    console.log("or option 1: ${or.found(option1) orelse panic()}");
    console.log("or option 2: ${or.found(option2) orelse panic()}");
    console.log("or option none: ${or.found(optionNone) orelse panic()}");

```log
or option 1: true
or option 2: true
or option none: false
```

### String begin

    let begin = /^a/;
    let beginsWithATrue = "ab";
    let beginsWithAFalse = "bab";
    console.log("begin true: ${begin.found(beginsWithATrue)}");
    console.log("begin false: ${begin.found(beginsWithAFalse)}");

```log
begin true: true
begin false: false
```

### Negated set implies supplementary code range

These are tricky in JS, at least for V8 and SpiderMonkey. Starting with simple
char 'a' before the inverted code range is what's tricky.

    let negatedBasic = entire(/a[^a-c]/.data).compiled() orelse panic();
    let nbTrue = "a🌍";
    let nbFalse = "ac";
    console.log("negated basic true: ${negatedBasic.found(nbTrue)}");
    console.log("negated basic false: ${
      negatedBasic.found(nbFalse).toString()
    }");

```log
negated basic true: true
negated basic false: false
```

### Empty sets

This should match everything, including newlines.

    let simplerLines = """
      "It was the best of times.
      ~It was the worst of times.
    ;
    console.log(/[^]+/.find(simplerLines)?.full?.value ?? "-");

And this should match nothing.

    console.log(/[]+/.find(simplerLines)?.full?.value ?? "-");

But this should match a different kind of nothing, the empty string.

```temper inert
    // Ignore this case, because it fails on Lua.
    // If enabled, we need a blank line added to the next log block.
    console.log(/[]*/.find(simplerLines)?.full?.value ?? "-");
```

```log
It was the best of times.
It was the worst of times.
-
```

Any code point, as an empty negated set, is a whole one, even past
U+FFFF, where .NET's own `[\s\S]` matches half of a surrogate pair. So
is one of a negated set, as `.`, and no set matches half of a pair, even
one reaching only to U+FFFF.

    let anyCode = new CodeSet([], true);
    let oneCode = entire(anyCode).compiled() orelse panic();
    let twoCodes = entire(new Repeat(anyCode, 2, 2)).compiled() orelse panic();
    let twoBasic = entire(new Repeat(new CodeSet([new CodeRange(0, 0xffff)]), 2, 2))
      .compiled() orelse panic();
    console.log("any: ${/^[^]$/.found("🌍")} ${oneCode.found("🌍")} ${twoCodes.found("🌍")} ${twoCodes.found("a🌍")}");
    console.log("halves: ${/^.{2}$/.found("🌍")} ${twoBasic.found("🌍")} ${twoBasic.found("ab")}");

```log
any: true true false true
halves: false false true
```

### Negated code sets

Some backends rewrite negated sets, so check that one reaching the start
of Unicode works, and that a set whose first codes merge into one range
keeps the codes after. Regex literals don't take `\u{…}` escapes, so
build the former. More code sets are in the regex code sets test.

    let notLow = oneOrMore(new CodeSet([new CodeRange(0, 0x2f)], true)).compiled() orelse panic();
    console.log("not low: ${notLow.find("-/a🌍-")?.full?.value ?? "-"}");
    console.log("not space or >: ${/[^\t\n >]+/.find("ab>c")?.full?.value ?? "-"}");

```log
not low: a🌍
not space or >: ab
```

### Word boundaries

Define a regex for simple identifiers with word boundaries. For this case, be
explicit rather than using `Word` for content.

TODO Use regex interpolation once we have that.

    let idStart = /[a-zA-Z_]/.data;
    let idContinue = new Or([idStart, /[0-9]/.data]);
    let word = new Sequence([
      WordBoundary,
      idStart,
      new Repeat(idContinue, 0, null),
      WordBoundary,
    ]).compiled() orelse panic();

Try it out, where `"123_abc"` starts with digits, and because word boundaries,
we also should skip the `"_abc"`, where the `"_"` also matters here. This tests
a specific case we had trouble with in Lua. This whole thing ends up exercising
more than the Lua issue, and that's ok. Helped find an issue in JS also.

    let expected = "def_456";
    let found = word.find("123_abc ${expected} ghi_789")?.full?.value ?? "-";
    console.log("Found id: ${found}");

```log
Found id: def_456
```

### Regex string interpolation

We don't yet support interpolating regex values, but we can interpolate string
values into regexes, which supports automatic escaping as appropriate. So let's
start with some chars that normally need escaping to be treated as text in a
regex.

    let stringToEscape = "$(*^";

Also, `rgx` is the current prefix for regex literals that need interpolation.
This name might change in the future.

    let regexWithInterpolatedString = rgx".${stringToEscape}+.";
    let stringToEscapeAndMore = "a${stringToEscape}${stringToEscape}b";
    let escapedMatch = regexWithInterpolatedString.find(stringToEscapeAndMore) ?? panic();
    console.log(escapedMatch.full.value);

```log
a$(*^$(*^b
```

### Explicit full group

Any custom group named full goes under `groups`, which is different from the
full match that goes directly under the `full` property.

This behavior isn't really surprising, but we used to have different semantics
for "full", so this test evaluates the transition somewhat.

    let ownFullMatch = /.(?full=.)/.find("ab") ?? panic();
    let ownFull = ownFullMatch.groups["full"].value;
    console.log("Own full: ${ownFull} vs ${ownFullMatch.full.value}");

```log
Own full: b vs ab
```

### Split

Sometimes, splitting by regex is much more convenient that splitting by fixed
strings.

    let comboLines =
      "It was the best\nof times.\r\n\rIt was the worst of times.";
    // TODO Replace with for-of once it's supported across backends.
    /\n|\r\n?/.split(comboLines).forEach { line =>
      console.log("${line};");
    }

```log
It was the best;
of times.;
;
It was the worst of times.;
```

## Same Meaning on Every Backend

std's regexes mean what JavaScript's do (with its `u` flag), so these
check the places where hosts' own engines differ.

### Find from an index

`find(text, begin)` searches from `begin`, but `^` still means the start
of the text, `\b` sees the code point before `begin`, and positions are
from the start of the text.

    let abc = "abcbc";
    let afterA = abc.next(String.begin);
    let at(index: StringIndex): String {
      abc.countBetween(String.begin, index).toString()
    }
    let caret = /^b/.find(abc, afterA)?.full?.value ?? "-";
    let edge = /\bb/.find(abc, afterA)?.full?.value ?? "-";
    let later = /b(?c=c)/.find(abc, abc.next(afterA)) ?? panic();
    let laterC = later.groups["c"];
    console.log("from 1: ^b ${caret}, \\bb ${edge}");
    console.log("from 2: full at ${at(later.full.begin)}, c at ${at(laterC.begin)}");

```log
from 1: ^b -, \bb -
from 2: full at 3, c at 4
```

### Code points without a plain form

    let topBasic = new CodeSet([new CodeRange(0xfff0, 0xffff)]).compiled() orelse panic();
    let ffff = new CodePoints("\u{ffff}").found("\u{ffff}") orelse panic();
    console.log("U+FFFF: ${topBasic.found("x\u{ffff}")} ${ffff}");

```log
U+FFFF: true true
```

### Groups

A match's `groups` has only the named captures that took part, in the
pattern's order.

    let named = /(?a=x)(?b=y)?(?c=z)/.find("xz") ?? panic();
    console.log("groups: ${named.groups.keys().join(",") { it => it }}");

```log
groups: a,c
```

### Split with captures

As in JavaScript, captured text goes in the result between the parts,
a capture that took no part gives an empty string, an empty match never
splits where a part starts or at the very end, and empty parts at the
end stay.

    let showSplit(regex: Regex, text: String): Void {
      let parts = regex.split(text);
      console.log("split ${text}: ${parts.length} [${parts.join("|") { it => it }}]");
    }
    showSplit(/(?d=[0-9])/, "a1b2c");
    showSplit(/(?x=-)|,/, "a-b,c");
    showSplit(/x*/, "axb");
    showSplit(/,/, ",a,b,");
    showSplit(/,/, "");
    showSplit(/x*/, "");

```log
split a1b2c: 5 [a|1|b|2|c]
split a-b,c: 5 [a|-|b||c]
split axb: 2 [a|b]
split ,a,b,: 4 [|a|b|]
split : 1 []
split : 0 []
```

### Replacing with nothing

    console.log("replaced: [${/a/.replace("ab") { m => "" }}]");

```log
replaced: [b]
```

### Specials

`.` is any code point but a line end (`\n`, `\r`, U+2028, or U+2029),
`$` is only the end of the text (not before a final `\n`), and `\d`,
`\w`, and `\b` are ASCII. `\s` is JavaScript's white space: ASCII's
(`\t`, `\n`, `\v`, `\f`, `\r`, and space), U+00A0, U+1680, U+2000
through U+200A, U+2028, U+2029, U+202F, U+205F, U+3000, and U+FEFF.

    let dotText = "a\rb\u{2028}c\u{85}d🌍";
    let dots = /.+/.split(dotText);
    console.log("dot: ${dots.length} ${/^.$/.found("🌍")} ${/^.$/.found("\u{85}")} ${/./.find("🌍")?.full?.value ?? "-"}");
    console.log("end: ${/a$/.found("a\n")} ${/a$/.found("a")}");
    console.log("digit: ${/\d/.found("\u{663}")} ${/[\d]/.found("\u{663}")}");
    console.log("word: ${/\w/.found("é")} ${/[^\w]/.found("é")}");
    console.log("boundary: ${/a\b/.found("aπ")} ${/\bπ/.found("π")}");
    let spaces = "\t\n\u{b}\u{c}\r \u{a0}\u{1680}\u{2000}\u{200a}\u{2028}\u{2029}\u{202f}\u{205f}\u{3000}\u{feff}";
    console.log("space: ${/^\s+$/.found(spaces)} ${/^[\s]+$/.found(spaces)} ${/[^\s]/.found("\u{a0}")}");
    console.log("not space: ${/\s/.found("\u{e}\u{85}\u{180e}\u{200b}")} ${/\S+/.find("\u{a0}x\u{3000}")?.full?.value ?? "-"}");

```log
dot: 4 true true 🌍
end: false true
digit: false false
word: false true
boundary: true false
space: true true false
not space: false x
```

### Captures inside repeats

Hosts disagree on what a capture inside a repeat holds where a pass may
skip it or match empty text, so std rejects those patterns: a literal
fails to compile, and `compiled()` throws a `RegexCaptureError`. Two
rules, for each repeat whose item holds a capture:

- *No empty passes*: if the repeat may stop after its minimum, its item
  can't match empty text.
- *Every capture every pass*: if the repeat can run more than once, each
  capture inside it is reached only through sequences, captures, and
  repeats with a minimum of at least one, never an or or a repeat that
  may run zero times.

Patterns these allow give the same captures on every backend: the last
pass's.

    let showCaptures(regex: Regex, text: String): Void {
      let m = regex.find(text) ?? panic();
      var line = "[${m.full.value}]";
      m.groups.forEach { name, group =>
        let at = text.countBetween(String.begin, group.begin);
        line = "${line} ${name}=${group.value}@${at}";
      };
      console.log(line);
    }
    showCaptures(/(?a=a+)*/, "aab");
    showCaptures(/(?:a?)*/, "aab");
    showCaptures(/(?a=ab)+/, "ababx");
    showCaptures(/(?:(?a=a)(?b=b))+/, "abab");
    showCaptures(/(?a=a)?/, "b");
    showCaptures(/(?a=a)?/, "a");
    showCaptures(/(?:(?key=[a-z]+)=(?value=[0-9]+);)*/, "x=1;yy=22;");

Nested repeats, as `(?a=a)` repeated inside another repeat, where Java
would keep an earlier outer pass's value, and captures inside captures.

    showCaptures(/(?:(?a=a)+c)+/, "aacac");
    showCaptures(/(?outer=(?inner=[0-9])+,)+/, "1,23,");

`split` puts each capture's text from the last pass between the pieces.

    showSplit(/(?:-(?d=[0-9]))+/, "a-1-2b-3c");

```log
[aa] a=aa@0
[aa]
[abab] a=ab@2
[abab] a=a@2 b=b@3
[]
[a] a=a@0
[x=1;yy=22;] key=yy@4 value=22@7
[aacac] a=a@3
[1,23,] outer=23,@2 inner=3@3
split a-1-2b-3c: 5 [a|2|b|3|c]
```

Patterns built as data are checked when compiled. Here are the forms
the rules reject, as `(?a=a?)*`, `(?a=a|b?)+`, `(?:(?a=a)|b)+`,
`(?a=a|(?b=b))+`, and `(?:x(?a=a)?)+`, which a literal can't say
without a compile error.

    let a = new CodePoints("a");
    let b = new CodePoints("b");
    let rejected = [
      new Repeat(new Capture("a", optional(a)), 0, null),
      oneOrMore(new Capture("a", new Or([a, optional(b)]))),
      oneOrMore(new Or([new Capture("a", a), b])),
      oneOrMore(new Capture("a", new Or([a, new Capture("b", b)]))),
      oneOrMore(new Sequence([new CodePoints("x"), optional(new Capture("a", a))])),
    ];
    rejected.forEach { node =>
      let problem = do {
        node.compiled();
        "compiled"
      } catch (e) {
        if (e is RegexCaptureError) { e.problem } else { "other" }
      };
      console.log("rejected: ${problem}");
    }

```log
rejected: capture a is in a repeat whose item can match empty text (no empty passes); make the item match at least one code point, or make the group non-capturing, as (?:…)
rejected: capture a is in a repeat whose item can match empty text (no empty passes); make the item match at least one code point, or make the group non-capturing, as (?:…)
rejected: capture a may take no part in a pass of its repeat (every capture every pass); make it mandatory in the repeat's item, move it out of the repeat, or make the group non-capturing, as (?:…)
rejected: capture b may take no part in a pass of its repeat (every capture every pass); make it mandatory in the repeat's item, move it out of the repeat, or make the group non-capturing, as (?:…)
rejected: capture a may take no part in a pass of its repeat (every capture every pass); make it mandatory in the repeat's item, move it out of the repeat, or make the group non-capturing, as (?:…)
```

## Import

Import at the end to prove we can. That was failing for this test case in the
past.

    let { ... } = import("std/regex");
