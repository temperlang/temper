# Regex Data Model and Functionality

The structural data model for regex patterns enables direct construction, and
the Temper regex dialect compiles static regex text patterns to these objects.

A focus here is on providing tools people can actually reach for when they need
to do text processing. The execution should be faster on backends like Python
than writing raw code, and the implementation in backends like C should
approximate what you'd like to have written manually.

Due to inadequate and distinct Unicode handling in backend regex engines, the
initial feature set avoids character classes and properties but is still aware
of code points. Parsing focused on limited sets of delimiters works best for
now.

The core feature set here focuses on both the data model and utility functions,
such as matching regexes against strings.

## Regex Data Model

Temper regex representation is composed hierarchically of `RegexNode` objects.
And perhaps the most fundamental `RegexNode` is the [Sequence](#sequence),
because it enables multiple regex components to be strung together. For example,
`/hi./` is a sequence of [CodePoints](#codepoints) `/hi/` and dot `/./`, but all
component types extend the `RegexNode` interface.

The hierarchy is fully sealed so that backends can map defined concepts to their
respective regex engines.

```
// TODO Auto here currently takes manual effort for lists, but pegging it at the
// TODO top of the hierarchy at least reserves the correct "other" type.
@auto("==")
export sealed interface RegexNode {
```

Before a regex is used, it must be compiled. This transforms a `RegexNode` tree
into a backend-native [Regex](#regex). Some helper functions compile on the fly,
although it is faster to reuse a pre-compiled regex. Compiling throws a
[RegexError](#errors) for a pattern std can't run the same way on every backend.

```
  // TODO(tjp, regex): Make this into a macro behind the scenes.
  // TODO(tjp, regex): `compiled<T>(): Regex<T>`
  public compiled(): Regex throws RegexError {
    try checkCaptures(this);
    new Regex(this)
  }
```

The simplest use of a regular expression is if it is found in a string.
Again, it is better to compile to a `Regex` in advance than to repeatedly call
convenience methods on a `RegexNode`.

TODO Remove convenience methods on RegexNode since we emphasize CompiledRegex
now?

```
  public found(text: String): Boolean throws RegexError {
    (try compiled()).found(text)
  }
```

You can also return match details, or `null` where the pattern isn't found, as
`find(text) ?? fallback` handles. The returned groups map contains an entry for
each capture that took part, in the order defined in the regex pattern. The
full matched text is the match's `full` group.

In the future, we intend to support customized match types with fields to match
capture groups, statically checked where possible.

```
  // TODO(tjp, regex): Also macro because reification.

  public find(text: String): Match? throws RegexError {
    (try compiled()).find(text)
  }
```

Replace and split functions are also available. Both apply to all matches in
the string, replacing all or splitting at all. As JavaScript's `split`, `split`
puts each capture's text (or an empty string, for one that took no part)
between the pieces, never splits by an empty match where a piece starts or at
the very end, and keeps empty pieces. A regex node's `replace` takes a
callback that can't fail; a compiled `Regex`'s `replace` takes one that may.

```
  public replace(text: String, replacer: Replacer): String throws RegexError {
    (try compiled()).replace(text, replacer)
  }

  public split(text: String): List<String> throws RegexError {
    (try compiled()).split(text)
  }
```

That's it for what you can do with regex patterns in Temper today, but there's
much more to say on what kinds of regexes can be built.

```
}
```

## Regex Item Types

A `Regex` is composed of a potential variety of subtypes.

### Groups

Multiple types of groups exist:

- [Capture](#capture) `/(?<name>...)/` to remember match groups for later use.
- Non-capturing group syntax `/(?:...)/`, which is simply a [Regex](#regex)
  instance in the data model.

### Capture

`Capture` is a [group](#groups) that remembers the matched text for later
access. Temper supports only named matches, with current intended syntax
`/(?name = ...)/`.

```
export class Capture(
  public let name: String,
  public /*early*/ let item: RegexNode,
) extends RegexNode {}
```

### CodePart

A component of a [CodeSet][#codeset], aka character class, which applies to a
subset of regex data types.

Here, "code" is short for "code point" although "char" might work better,
depending on expectations.

```
export sealed interface CodePart extends RegexNode {}
```

### CodePoints

One or more verbatim code points, where the sequence matters if within a
[Regex](#regex) or not if within a [CodeSet](#codeset). Some escapes in
textual regex source, such as `/\t/`, can be stored as raw code points.

The `String` here can enable more efficient storage than individual code
points, although the source text may require non-capture grouping. For example,
`/(?:abc)?/` optionally matches the string `"abc"`, whereas `/abc?/` matches
`"ab"` with an optional `"c"`.

```
export class CodePoints(
  public let value: String,
) extends CodePart {}
```

### Specials

A number of special match forms exist. In the data model, these are empty
classes.

Each means what it does in JavaScript (with its `u` flag), on every
backend:

- `.` - `Dot` matches any code point but a line end: `\n`, `\r`, U+2028,
  or U+2029.
- `^` - `Begin` matches zero-length at the beginning of the text, even
  for a `find` from later in it.
- `$` - `End` matches zero-length at the end of the text, not before a
  final newline.
- `\b` - `WordBoundary` matches zero-length between a word code point
  (`\w`) and another code point or either end of the text.
- `\d` (negated as `\D`) - `Digit` matches an ASCII digit, `0` to `9`.
- `\s` (negated as `\S`) - `Space` matches JavaScript's white space:
  `\t`, `\n`, `\v`, `\f`, `\r`, space, U+00A0, U+1680, U+2000 to
  U+200A, U+2028, U+2029, U+202F, U+205F, U+3000, and U+FEFF.
- `\w` (negated as `\W`) - `Word` matches an ASCII word code point:
  `0` to `9`, `A` to `Z`, `_`, and `a` to `z`. Unicode properties like
  `\p{L}` may come later for human language needs.
- `\X` - `GraphemeCluster` might not be supported, but [here is some discussion
  of how to implement it](
  https://github.com/rust-lang/regex/issues/54#issuecomment-661905060).

<details>

```
export sealed interface Special extends RegexNode {}
export let Begin: Special = doPure { (): Special => class Begin extends Special {}; new Begin() };
export let Dot: Special = doPure { (): Special => class Dot extends Special {}; new Dot() };
export let End: Special = doPure { (): Special => class End extends Special {}; new End() };
// TODO(tjp, regex): We can't easily support this at present across backends.
// export let GraphemeCluster = doPure { (): Special =>
//   class GraphemeCluster extends Special {}; new GraphemeCluster()
// };
export let WordBoundary: Special = doPure { (): Special =>
  class WordBoundary extends Special {};
  new WordBoundary()
};

export sealed interface SpecialSet extends CodePart & Special {}
export let Digit: SpecialSet = doPure { (): SpecialSet =>
  class Digit extends SpecialSet {};
  new Digit()
};
export let Space: SpecialSet = doPure { (): SpecialSet =>
  class Space extends SpecialSet {};
  new Space()
};
export let Word: SpecialSet = doPure { (): SpecialSet =>
  class Word extends SpecialSet {};
  new Word()
};
```

</details>

### CodeRange

A code point range matches any code point in its inclusive bounds, such as
`/[a-c]/`. In source, `-` is included in a code set either by escaping or by
including it as the first or last character. A `CodeRange` is usually contained
inside a [CodeSet](#codeset), and syntactically always is.

```
export class CodeRange(
  public let min: Int,
  public let max: Int,
) extends CodePart {}
```

### CodeSet

A set of code points, any of which can match, such as `/[abc]/` matching any of
`"a"`, `"b"`, or `"c"`. Alternatively, a negated set is the inverse of the code
points given, such as `/[^abc]/`, matching any code point that's not any of
these. This is also often called a character class.

Further, a subset of [specials](#specials) can also be used in code sets. A
negated code set of just a special set often has custom syntax. For example,
non-space can be said as either `/[^\s]/` or `/\S/`.

```
export class CodeSet(
  public let items: List<CodePart>,
  public let negated: Boolean = false,
) extends RegexNode {
  // TODO Auto "==" for List<T> when T is equatable.
  // TODO Even without this on List, we could @auto implement it here.
  @operator("==")
  public eq(other: RegexNode): Boolean {
    if (other is CodeSet) {
      if (items.length != other.items.length) {
        return false;
      }
      for (var i = 0; i < items.length; i += 1) {
        if (items[i] != other.items[i]) {
          return false;
        }
      }
      true
    } else {
      false
    }
  }
}
```

### Or

`Or` matches any one of multiple options, such as `/ab|cd|e*/`.

```
export class Or(
  public /*early*/ let items: List<RegexNode>,
) extends RegexNode {
  @operator("==")
  public eq(other: RegexNode): Boolean {
    if (other is Or) {
      regexNodeListEq(items, other.items)
    } else {
      false
    }
  }
}

// This gets reused, at least.
// TODO Any @auto on classes with lists that fills this in is unlikely to reuse
// TODO equivalent helpers like this.
private let regexNodeListEq(a: List<RegexNode>, b: List<RegexNode>): Boolean {
  if (a.length != b.length) {
    return false;
  }
  for (var i = 0; i < a.length; i += 1) {
    if (a[i] != b[i]) {
      return false;
    }
  }
  true
}
```

### Repeat

`Repeat` matches from a minimum to a maximum number of repeats of a
subregex. This can be represented in regex source in a number of ways:

- `?` matches 0 or 1.
- `*` matches 0 or more.
- `+` matches 1 or more.
- `{m}` matches exactly `m` repetitions.
- `{m,n}` matches between `m` and `n`. Missing `n` is a max of infinity. For
  example, `{0,1}` is equivalent to `?`, and `{1,}` is equivalent to `+`.

By default, repetitions are greedy, matching as many repetitions as possible.
In regex source, any of the above can have `?` appended to indicated reluctant
(aka non-greedy), matching as few repetitions as possible.

```
export class Repeat(
  public /*early*/ let item: RegexNode,
  public let min: Int,
  public let max: Int?, // where null means infinite
  public let reluctant: Boolean = false,
) extends RegexNode {}
```

We also have convenience builders.

```
export let entire(item: RegexNode): RegexNode {
  new Sequence([Begin, item, End])
}

export let oneOrMore(item: RegexNode, reluctant: Boolean = false): Repeat {
  { item, min: 1, max: null, reluctant }
}

export let optional(item: RegexNode, reluctant: Boolean = false): Repeat {
  { item, min: 0, max: 1, reluctant }
}
```

### Sequence

`Sequence` strings along multiple other regexes in order.

```
export class Sequence(
  public /*early*/ let items: List<RegexNode>,
) extends RegexNode {
  @operator("==")
  public eq(other: RegexNode): Boolean {
    if (other is Sequence) {
      regexNodeListEq(items, other.items)
    } else {
      false
    }
  }
}
```

## Match Objects

For detailed match results, call `find` on a regex to get a `Match` object
including a map from `String` keys to `Group` values: one for each capture
that took part in the match, in the order the pattern names them.

A capture inside a repeat holds what it matched in the repeat's last
pass. Hosts disagree where a pass may skip the capture, or match empty
text, so std rejects such patterns, as [Errors](#errors) says.

We might support custom match types in the future with static properties instead
of string-keyed groups. For example: `regex.find<MyCapture>("....")`

TODO And sooner than that, we plan connected types for abstract mapping to
backend match objects that might not be maps.

```
export class Match(
  public let full: Group,
  public let groups: Map<String, Group>,
) {} // interface ... <T = Map<String, Group>> {

export class Group(
  public let name: String,
  public let value: String,
  public let begin: StringIndex,
  public let end: StringIndex,
) {}
```

A `Replacer` gives the text that replaces each match, for `replace`, and
may fail with an error type, *E*, if a compiled `Regex`'s `replace`
takes it; written without *E*, as a regex node's `replace` takes it, it
can't.

```
@fun export interface Replacer<E>(match: Match): String throws E;
```

## Errors

A pattern std can't run the same way on every backend fails to compile:
a regex literal is a compile-time error, and `compiled()` (so a regex
node's `found`, `find`, `replace`, and `split`) throws a *RegexError*.
`new Regex` panics for one, a bug, as it's for nodes known to be fine. Its one kind so far is a *RegexCaptureError*, whose
`problem` names the capture and the rule it breaks.

A capture inside a repeat keeps what the repeat's last pass matched on
JavaScript, but the last value any pass gave on the other hosts, which
also disagree on when a repeat takes a pass that matches empty text. So
for each `Repeat` whose item holds a `Capture`:

1. *No empty passes*: if the repeat may stop after its minimum (`?`, `*`,
   `+`, or `{m,n}` with *n* over *m* or open), its item can't match the
   empty string. `/(?a=a?)*/` and `/(?a=a|b?)+/` break this rule;
   `/(?a=a+)*/` and `/(?:a?)*/` (nothing captured) don't.
2. *Every capture every pass*: if the repeat can run more than once, each
   capture inside it is reached only through sequences, captures, and
   repeats with a minimum of at least one, never through an `Or` (of more
   than one item) or a repeat that may run zero times. `/(?:(?a=a)|b)+/`,
   `/(?a=a|(?b=b))+/`, and `/(?:x(?a=a)?)+/` break this rule;
   `/(?a=ab)+/`, `/(?:(?a=a)(?b=b))+/`, and `/(?a=a)?/` don't.

Then each pass sets every capture inside the repeat, so every host gives
the last pass's text. To fix a pattern that breaks a rule, make the group
non-capturing, as `(?:…)`, move the capture out of the repeat, or
restructure, as `/(?a=(?:a|b)+)/` for the whole run. A regex literal's
interpolated text counts as maybe empty.

```
export sealed interface RegexError extends Error {}

export class RegexCaptureError(public problem: String) extends RegexError {}
```

## Compiled Regex Objects

The compiled form of a regex is mostly opaque, but it can be cached for more
efficient reuse than working from a source [RegexNode](#regex-data-model).

<details>

```
// Provides a workaround for access to std/regex from extension methods that
// sometimes get defined in temper-core for some backends. Also useful for
// reference values for the interpreter.
// TODO Avoid defining regex support in temper-core.
class RegexRefs(
  public let codePoints: CodePoints = new CodePoints(""),
  public let group: Group = {
    name: "", value: "", begin: String.begin, end: String.begin
  },
  public let match: Match = {
    full: group,
    groups: new Map<String, Group>([new Pair("", group)]),
  },
  public let orObject: Or = new Or([]),
) {}

let regexRefs = doPure { new RegexRefs() };
```

</details>

TODO Make Regex a connected type for lighter weight usage?

```
export class Regex {
```

The source `Regex` data is still available on compiled objects in case it's
needed for composition or other purposes.

```
  public let data: RegexNode;

  public constructor(data: RegexNode) {
    // A bug where `compiled()` would throw: a regex literal never does.
    checkCaptures(data) orelse panic();
    this.data = data;
    // TODO Pull formatting out of here into a separate library or module???
    let formatted = RegexFormatter.regexFormat(data);
    compiled = RegexFormatter.regexCompileFormatted(data, formatted);
  }
```

A compiled regex exposes many of the same capabilities as `RegexNode`, but they
are more efficient to use repeatedly. Its `replace` fails as its callback does:
the first error passes out, with no result, and the callback isn't called
again. Where the callback can't fail, neither can `replace`.

```
  public found(text: String): Boolean {
    compiledFound(compiled, text)
  }

  public find(text: String, begin: StringIndex = String.begin): Match? {
    compiledFind(compiled, text, begin, regexRefs)
  }

  public replace<E>(text: String, replacer: Replacer<E>): String throws E {
    try compiledReplace(compiled, text, replacer, regexRefs)
  }

  public split(text: String): List<String> {
    compiledSplit(compiled, text, regexRefs)
  }
```

TODO(tjp, regex): Any static checking for stable frontend regex values?

<details>

```
  private let compiled: AnyValue;

  // Extension functions on some backends need the private `compiled` value
  // passed in directly.
  @connected
  private compiledFound(compiled: AnyValue, text: String): Boolean;

  @connected
  private compiledFind(
    compiled: AnyValue, text: String, begin: StringIndex, regexRefs: RegexRefs
  ): Match?;

  @connected
  private compiledReplace<E>(
    compiled: AnyValue,
    text: String,
    replacer: Replacer<E>,
    regexRefs: RegexRefs,
  ): String throws E;

  // JavaScript's `split`, which hosts' own splits differ from, by `find`.
  // Each piece goes in with each capture's text after it, or an empty
  // string for one that took no part. An empty match never splits where a
  // piece starts or at the very end, and empty text splits into nothing
  // if the regex matches it.
  @connected
  private compiledSplit(
    compiled: AnyValue,
    text: String,
    regexRefs: RegexRefs,
  ): List<String> {
    let parts = new ListBuilder<String>();
    if (text.isEmpty) {
      if (compiledFind(compiled, text, String.begin, regexRefs) == null) {
        parts.add(text);
      }
      return parts.toList();
    }
    let names = new ListBuilder<String>();
    captureNames(data, names);
    var last = String.begin;
    var from = String.begin;
    while (text.hasIndex(from)) {
      let match = compiledFind(compiled, text, from, regexRefs);
      if (match == null) {
        break;
      }
      let full = match.full;
      if (!text.hasIndex(full.begin)) {
        break;
      }
      if (full.end == last) {
        // Empty, where the piece starts.
        from = text.next(full.begin);
      } else {
        parts.add(text.slice(last, full.begin));
        for (var i = 0; i < names.length; i += 1) {
          parts.add(match.groups.getOr(names[i], null)?.value ?? "");
        }
        last = full.end;
        from = last;
      }
    }
    parts.add(text.slice(last, text.end));
    parts.toList()
  }
```

</details>

```
}
```

## Private implementation matters?

Some regex logic can be shared across backends. These features aren't directly
exported to the user, however.

TODO But we do want this exported for pre-compiling where possible in backends.

The intent is that these support features only get included in compiled Temper
code if usage depends on dynamically constructed regexes. If all regex building
is done as stable values, we hope to generated backend compiled regexes purely
at Temper compile time.

### RegexFormatter

<details>

```
class RegexFormatter {
  private let out: StringBuilder = new StringBuilder();

  @connected
  public static regexCompileFormatted(
    data: RegexNode, formatted: String
  ): AnyValue;

  @connected
  public static regexFormat(data: RegexNode): String {
    new RegexFormatter().format(data)
  }

  public format(regex: RegexNode): String {
    pushRegex(regex);
    out.toString()
  }

  private pushRegex(regex: RegexNode): Void {
    when (regex) {
      // Aggregate types.
      is Capture -> pushCapture(regex);
      is CodePoints -> pushCodePoints(regex, false);
      is CodeRange -> pushCodeRange(regex);
      is CodeSet -> pushCodeSet(regex);
      is Or -> pushOr(regex);
      is Repeat -> pushRepeat(regex);
      is Sequence -> pushSequence(regex);
      // Specials, which mean what JavaScript's do. Hosts differ on `$`
      // and `\b`, and on the specials below, so these are written in
      // forms every host reads the same way.
      Begin -> out.append("^");
      Dot -> pushCodeSet(dotCodeSet);
      End -> pushEnd(out);
      WordBoundary -> pushWordBoundary(out);
      // Special sets.
      Digit -> pushCodeSet(new CodeSet([Digit]));
      Space -> pushCodeSet(new CodeSet([Space]));
      Word -> pushCodeSet(new CodeSet([Word]));
      // ...
    }
  }

  // The end of the text only, not before a final newline.
  @connected
  private pushEnd(out: StringBuilder): Void {
    out.append("$");
  }

  // Between an ASCII word code point (`\w`) and another code point, or
  // the start or end of the text.
  @connected
  private pushWordBoundary(out: StringBuilder): Void {
    out.append("\\b");
  }

  private pushCapture(capture: Capture): Void {
    out.append("(");
    // TODO(tjp, regex): Consistent name validation rules for all backends???
    // TODO(tjp, regex): Validate here or in `Capture` constructor???
    // TODO(tjp, regex): Validate here or where against reused names???
    pushCaptureName(out, capture.name);
    pushRegex(capture.item);
    out.append(")");
  }

  @connected
  private pushCaptureName(out: StringBuilder, name: String): Void {
    // All so far except Python use this form.
    out.append("?<${name}>");
  }

  private pushCode(code: Int, insideCodeSet: Boolean): Void {
    // Goal here is to be pretty where commonly accepted by regex dialects.
    // Start with pretty escapes to avoid needing numeric escapes.
    let specialEscape = when (code) {
      Codes.carriageReturn -> "r";
      Codes.newline -> "n";
      Codes.tab -> "t";
      else -> "";
    };
    if (specialEscape != "") {
      out.append("\\");
      out.append(specialEscape);
      return;
    }
    // Look up in table for ascii range.
    if (code <= 0x7F) {
      let escapeNeed = escapeNeeds[code];
      if (
        escapeNeed == needsSimpleEscape ||
          (insideCodeSet && code == Codes.dash)
      ) {
        out.append("\\");
        out.append(String.fromCodePoint(code) orelse panic());
        return;
      } else if (escapeNeed == needsNoEscape) {
        out.append(String.fromCodePoint(code) orelse panic());
        return;
      }
    }
    // Not handled, so check additional ranges for plain vs numeric escape.
    if (
      code >= Codes.supplementalMin || (
        code > Codes.highControlMax &&
          !(
            (Codes.surrogateMin <= code && code <= Codes.surrogateMax) ||
              code == Codes.uint16Max
          )
      )
    ) {
      out.append(String.fromCodePoint(code) orelse panic());
    } else {
      // No pretty options above, so go numeric. Each backend often varies here.
      pushCodeTo(out, code, insideCodeSet);
    }
  }

  @connected
  private pushCodeTo(out: StringBuilder, code: Int, insideCodeSet: Boolean): Void;

  private pushCodePoints(codePoints: CodePoints, insideCodeSet: Boolean): Void {
    let value = codePoints.value;
    for (
      var index = String.begin;
      value.hasIndex(index);
      index = value.next(index)
    ) {
      pushCode(value[index], insideCodeSet);
    }
  }

  private pushCodeRange(codeRange: CodeRange): Void {
    out.append("[");
    pushCodeRangeUnwrapped(codeRange);
    out.append("]");
  }

  private pushCodeRangeUnwrapped(codeRange: CodeRange): Void {
    pushCode(codeRange.min, true);
    out.append("-");
    pushCode(codeRange.max, true);
  }

  private pushCodeSet(codeSet: CodeSet): Void {
    let adjusted = adjustCodeSet(expandSpecialSets(codeSet), regexRefs);
    when (adjusted) {
      is CodeSet -> do {
        if (adjusted.items.isEmpty) {
          // Many regex engines don't like empty code sets.
          if (adjusted.negated) {
            // Match anything.
            out.append(raw"[\s\S]");
          } else {
            // Match nothing.
            out.append("(?:$.)");
          }
        } else {
          // Common non-empty case.
          out.append("[");
          if (adjusted.negated) {
            out.append("^");
          }
          for (var i = 0; i < adjusted.items.length; i += 1) {
            pushCodeSetItem(adjusted.items[i]);
          }
          out.append("]");
        }
      }
      else -> pushRegex(adjusted);
    }
  }

  @connected
  private adjustCodeSet(codeSet: CodeSet, regexRefs: RegexRefs): RegexNode { codeSet }

  // The set with its special sets written out as the code points they
  // mean, since hosts differ on them.
  private expandSpecialSets(codeSet: CodeSet): CodeSet {
    let items = codeSet.items;
    var hasSpecial = false;
    for (var i = 0; i < items.length; i += 1) {
      if (items[i] is SpecialSet) {
        hasSpecial = true;
      }
    }
    if (!hasSpecial) {
      return codeSet;
    }
    let expanded = new ListBuilder<CodePart>();
    for (var i = 0; i < items.length; i += 1) {
      let item = items[i];
      when (item) {
        Digit -> expanded.addAll(digitParts);
        Space -> expanded.addAll(spaceParts);
        Word -> expanded.addAll(wordParts);
        else -> expanded.add(item);
      }
    }
    new CodeSet(expanded.toList(), codeSet.negated)
  }

  private pushCodeSetItem(codePart: CodePart): Void {
    when (codePart) {
      is CodePoints -> pushCodePoints(codePart, true);
      is CodeRange -> pushCodeRangeUnwrapped(codePart);
      is SpecialSet -> pushRegex(codePart);
    }
  }

  private pushOr(or: Or): Void {
    if (!or.items.isEmpty) {
      out.append("(?:");
      // TODO(tjp, regex): See #822. Until `this` works better, no this in funs.
      // TODO(tjp, regex): So just manually loop here. Sometimes faster, anyway?
      pushRegex(or.items[0]);
      for (var i = 1; i < or.items.length; i += 1) {
        out.append("|");
        pushRegex(or.items[i]);
      }
      out.append(")");
    }
  }

  private pushRepeat(repeat: Repeat): Void {
    // Always wrap the item, which is simple, and keeps a capture from
    // being the repeated atom itself: Java's `Pattern` keeps a stale value
    // for a capture repeated inside another repeat, as `(?:(a)+c)+` on
    // "aacac" giving the first outer pass's "a" where every other host
    // gives the last's, but gets `(?:(?:(a))+c)+` right.
    out.append("(?:");
    pushRegex(repeat.item);
    out.append(")");
    // Then add the repetition part.
    let min = repeat.min;
    let max = repeat.max;
    if (false) {
    } else if (min == 0 && max == 1) {
      out.append("?");
    } else if (min == 0 && max == null) {
      out.append("*");
    } else if (min == 1 && max == null) {
      out.append("+");
    } else {
      out.append("{${min}");
      if (min != max) {
        out.append(",");
        if (max != null) {
          out.append(max.toString());
        }
      }
      out.append("}");
    }
    if (repeat.reluctant) {
      out.append("?");
    }
  }

  private pushSequence(sequence: Sequence): Void {
    // TODO(tjp, regex): Foreach loop/function would be nice.
    for (var i = 0; i < sequence.items.length; i += 1) {
      pushRegex(sequence.items[i]);
    }
  }

  // Put this here instead of the data model for now because I'm not sure this
  // makes sense to be part of the public api right now.
  public maxCode(codePart: CodePart): Int? {
    when (codePart) {
      is CodePoints -> do {
        // Iterating code points is the hardest of the current cases.
        let value = codePart.value;
        if (value.isEmpty) {
          null
        } else {
          // My kingdom for a fold, or even just a max, in builtins.
          var max = 0;
          for (
            var index = String.begin;
            value.hasIndex(index);
            index = value.next(index)
          ) {
            let next = value[index];
            if (next > max) {
              max = next;
            }
          }
          max
        }
      }
      // Others below are easy for now.
      is CodeRange -> codePart.max;
      Digit -> Codes.digit9;
      Space -> 0xFEFF;
      Word -> Codes.lowerZ;
      // Actually unexpected, ever, but eh.
      else -> null;
    }
  }
}

// What `.` and the special sets mean, as JavaScript has them: `.` is
// any code point but a line end, `\d` and `\w` are ASCII, and `\s` is
// JavaScript's white space, which has some past ASCII.
let dotCodeSet = doPure {
  new CodeSet([new CodePoints("\n\r\u{2028}\u{2029}")], true)
};
let digitParts: List<CodePart> = doPure { (): List<CodePart> =>
  [new CodeRange(char'0', char'9')]
};
let spaceParts: List<CodePart> = doPure { (): List<CodePart> =>
  [
    new CodeRange(char'\t', char'\r'),
    new CodePoints(" \u{a0}\u{1680}"),
    new CodeRange(0x2000, 0x200A),
    new CodePoints("\u{2028}\u{2029}\u{202f}\u{205f}\u{3000}\u{feff}"),
  ]
};
let wordParts: List<CodePart> = doPure { (): List<CodePart> =>
  [
    new CodeRange(char'0', char'9'),
    new CodeRange(char'A', char'Z'),
    new CodePoints("_"),
    new CodeRange(char'a', char'z'),
  ]
};

// The names of the captures in `regex`, in the pattern's order.
let captureNames(regex: RegexNode, names: ListBuilder<String>): Void {
  if (regex is Capture) {
    names.add(regex.name);
    captureNames(regex.item, names);
  } else if (regex is Repeat) {
    captureNames(regex.item, names);
  } else if (regex is Or) {
    for (var i = 0; i < regex.items.length; i += 1) {
      captureNames(regex.items[i], names);
    }
  } else if (regex is Sequence) {
    for (var i = 0; i < regex.items.length; i += 1) {
      captureNames(regex.items[i], names);
    }
  }
}

// Throws for a capture inside a repeat whose meaning hosts disagree on,
// by the rules in [Errors](#errors). The frontend checks regex literals
// the same way (`temper-frontend/src/regex.rs`).
let checkCaptures(regex: RegexNode): Void throws RegexError {
  if (regex is Repeat) {
    let item = regex.item;
    let first = skippableCapture(item, true);
    if (first != null) {
      let max = regex.max;
      if ((max == null || max != regex.min) && matchesEmpty(item)) {
        throw new RegexCaptureError(
          "capture ${first} is in a repeat whose item can match empty text (no empty passes); make the item match at least one code point, or make the group non-capturing, as (?:…)"
        );
      }
      if (max == null || max > 1) {
        let skipped = skippableCapture(item, false);
        if (skipped != null) {
          throw new RegexCaptureError(
            "capture ${skipped} may take no part in a pass of its repeat (every capture every pass); make it mandatory in the repeat's item, move it out of the repeat, or make the group non-capturing, as (?:…)"
          );
        }
      }
    }
  }
  let items = regexItems(regex);
  for (var i = 0; i < items.length; i += 1) {
    try checkCaptures(items[i]);
  }
}

// The first capture in `regex` that a match may skip, or any capture if
// `skippable` already: one inside an `Or` of several items, or a `Repeat`
// that may run zero times.
let skippableCapture(regex: RegexNode, skippable: Boolean): String? {
  if (skippable && regex is Capture) {
    return regex.name;
  }
  let skips = skippable || when (regex) {
    is Or -> regex.items.length > 1;
    is Repeat -> regex.min == 0;
    else -> false;
  };
  let items = regexItems(regex);
  for (var i = 0; i < items.length; i += 1) {
    let name = skippableCapture(items[i], skips);
    if (name != null) {
      return name;
    }
  }
  null
}

// Whether `regex` can match the empty string.
let matchesEmpty(regex: RegexNode): Boolean {
  when (regex) {
    is CodePoints -> regex.value.isEmpty;
    is Capture -> matchesEmpty(regex.item);
    is Repeat -> regex.min == 0 || matchesEmpty(regex.item);
    is Or -> do {
      let items = regex.items;
      var any = items.isEmpty;
      for (var i = 0; i < items.length; i += 1) {
        any = any || matchesEmpty(items[i]);
      }
      any
    }
    is Sequence -> do {
      let items = regex.items;
      var all = true;
      for (var i = 0; i < items.length; i += 1) {
        all = all && matchesEmpty(items[i]);
      }
      all
    }
    else -> regex == Begin || regex == End || regex == WordBoundary;
  }
}

// The nodes directly inside `regex`.
let regexItems(regex: RegexNode): List<RegexNode> {
  when (regex) {
    is Capture -> [regex.item];
    is Repeat -> [regex.item];
    is Or -> regex.items;
    is Sequence -> regex.items;
    else -> [];
  }
}

// Cache which chars you just but a blackslash in front of for escaping.
let escapeNeeds = doPure { buildEscapeNeeds() };
let needsNoEscape = 0;
let needsNumericEscape = 1;
let needsSimpleEscape = 2;
let buildEscapeNeeds(): List<Int> {
  let escapeNeeds = new ListBuilder<Int>();
  for (var code = 0; code <= 0x7F; code += 1) {
    escapeNeeds.add(
      if (
        // Dash needs escaping in code sets, but we'll handle that specially.
        code == Codes.dash ||
          code == Codes.space ||
          code == Codes.underscore ||
          (Codes.digit0 <= code && code <= Codes.digit9) ||
          (Codes.upperA <= code && code <= Codes.upperZ) ||
          (Codes.lowerA <= code && code <= Codes.lowerZ)
      ) {
        needsNoEscape
      } else if (
        // Ampersand and tilde need escaped only in python for now, but meh.
        // Escaping ampersand breaks JS though.  Fix that in temper-core/regex.js
        code == Codes.ampersand ||
          code == Codes.backslash ||
          code == Codes.caret ||
          code == Codes.curlyLeft ||
          code == Codes.curlyRight ||
          code == Codes.dot ||
          code == Codes.peso ||
          code == Codes.pipe ||
          code == Codes.plus ||
          code == Codes.question ||
          code == Codes.roundLeft ||
          code == Codes.roundRight ||
          code == Codes.slash ||
          code == Codes.squareLeft ||
          code == Codes.squareRight ||
          code == Codes.star ||
          code == Codes.tilde
      ) {
        needsSimpleEscape
      } else {
        // We'll also handle \r, \n, and \t specially.
        needsNumericEscape
      },
    );
  }
  escapeNeeds.toList()
}

class Codes {
  public static ampersand: Int = char'&';
  public static backslash: Int = char'\\';
  public static caret: Int = char'^';
  public static carriageReturn: Int = char'\r';
  public static curlyLeft: Int = char'{';
  public static curlyRight: Int = char'}';
  public static dash: Int = char'-';
  public static dot: Int = char'.';
  public static highControlMin: Int = 0x7F;
  public static highControlMax: Int = 0x9F;
  public static digit0: Int = char'0';
  public static digit9: Int = char'9';
  public static lowerA: Int = char'a';
  public static lowerZ: Int = char'z';
  public static newline: Int = char'\n';
  public static peso: Int = char'$';
  public static pipe: Int = char'|';
  public static plus: Int = char'+';
  public static question: Int = char'?';
  public static roundLeft: Int = char'(';
  public static roundRight: Int = char')';
  public static slash: Int = char'/';
  public static squareLeft: Int = char'[';
  public static squareRight: Int = char']';
  public static star: Int = char'*';
  public static tab: Int = char'\t';
  public static tilde: Int = char'*';
  public static upperA: Int = char'A';
  public static upperZ: Int = char'Z';
  public static space: Int = char' ';
  public static surrogateMin: Int = 0xD800;
  public static surrogateMax: Int = 0xDFFF;
  public static supplementalMin: Int = 0x10000;
  public static uint16Max: Int = 0xFFFF;
  public static underscore: Int = char'_';
}

```

</details>
