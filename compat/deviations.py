"""Where tempest deliberately differs from Kotlin Temper, for the compat
scripts: the reasons, the inputs known to differ, and a classifier for
fuzzed inputs. Each reason is described in notes/kotlin-differences.md.
This exists only while we compare with Kotlin.
"""

import re

REASONS = {
    "quoted-code": "code blocks in markdown block quotes are prose",
    "multi-quoted": "clearer rules for multi-quoted strings and scriptlet lines",
    "nested-hole": "`${` nests in a hole, as elsewhere in code",
    "spans": "spans cover all of a node or token's parts",
    "join-spans": "spans of what rewriting a call join makes cover what it wraps",
    "brackets": "brackets that don't balance are recovered from locally",
    "missing-operator": "operands side by side with no operator keep their statement",
    "semi-semi": "`;;` is two `;` tokens, and `;;;;` is `;;;` then `;`",
    "missing-semicolon": "statements side by side need a `;`, except after a `}`",
    "assignment-semicolon": "assignments and initialized declarations end in a written `;`",
    "when-commas": "`when` arms are separated by `,`, and `->` binds more tightly than `,`",
    "unclosed-fence": "fenced code that its container ends keeps its last line as code",
    "quoted-name": "only `nym` quotes a name, also before space and a backtick",
}

# What our parse and grammar step outputs show for bracket recovery.
BRACKET_RECOVERY = re.compile(r"B\t|E\t\w+\t(MissingCloseBracket|UnmatchedCloseBracket|UnclosedAngle)")


# What our grammar step output shows for operands with no operator between.
MISSING_OPERATOR = re.compile(r"E\t\w+\tMissingOperator")


def missing_operator(kotlin: list[str], rust: list[str]) -> bool:
    """Whether our output recovers from operands with no operator between
    them, where Kotlin's reports an error too."""
    return any(MISSING_OPERATOR.match(line) for line in rust) and any(
        line.startswith("E\t") for line in kotlin
    )


# What our grammar step output shows for statements with no `;` between:
# an error, and an Error node with the same span; and for an assignment
# with no written `;` after it, the error alone.
MISSING_SEMICOLON = re.compile(r"E\t\w+\tMissingSemicolon\t(\d+\t\d+)$")
ERROR_NODE = re.compile(r"X\t\d+\t(\d+\t\d+)$")


def semicolon_reason(kotlin: list[str], rust: list[str]) -> str | None:
    """Whether our output differs from Kotlin's only by reporting missing
    `;`s, which Kotlin accepts, apart from positions (the "spans"
    deviation): "missing-semicolon" between statements, or
    "assignment-semicolon" if any is after an assignment."""
    spans = {m[1] for line in rust if (m := MISSING_SEMICOLON.match(line))}
    nodes = {m[1] for line in rust if (m := ERROR_NODE.match(line))}
    rest = [
        line
        for line in rust
        if not ((m := MISSING_SEMICOLON.match(line) or ERROR_NODE.match(line)) and m[1] in spans)
    ]
    if not spans or strip_spans(rest) != strip_spans(kotlin):
        return None
    return "missing-semicolon" if spans <= nodes else "assignment-semicolon"


def missing_semicolon(kotlin: list[str], rust: list[str]) -> bool:
    """Whether [`semicolon_reason`] finds one."""
    return semicolon_reason(kotlin, rust) is not None


def when_commas(text: str, kotlin: list[str], rust: list[str]) -> bool:
    """Whether the outputs first differ where `->`, `return`, `throw`, or
    `yield` parses differently ([`arrow_regions`]), as [`classify`]
    excuses its region-based deviations."""
    return overlaps(arrow_regions(text), *first_difference(text, kotlin, rust))


def overlaps(regions: list[tuple[int, int]], first: int, last: int) -> bool:
    """Whether a span from `first` to `last` overlaps any of `regions`."""
    return any(start <= last and first <= end for start, end in regions)


def recovered(rust: list[str]) -> bool:
    """Whether our output shows bracket recovery, which Kotlin lacks."""
    return any(BRACKET_RECOVERY.match(line) for line in rust)

# Inputs known to differ, by corpus path suffix or "cases file: case name",
# with the reason, and the one check they differ in ("lex", "parse" or "ast")
# if not all.
KNOWN = {
    "stage-tests/parse/bad-unicode-scalar-values/work/test/test.temper": ("spans", "parse"),
    "edge-cases.cases: holes in strings": "multi-quoted",
    "edge-cases.cases: unclosed delimiters": "nested-hole",
    "kotlin-token-cluster-tests.cases: unclosedMQ4K": "nested-hole",
    "kotlin-token-cluster-tests.cases: junkInInterp3A3B3C3F3G3I3L": "nested-hole",
    "kotlin-token-cluster-tests.cases: mQInStmtBlock4E": "multi-quoted",
    "kotlin-parse-tests.cases: stringEscapes": "spans",
    "kotlin-token-adapter-tests.cases: stringTemplateWithEmbeddedStatementFragments": ("multi-quoted", "parse"),
    "kotlin-token-adapter-tests.cases: stringsOnStringTemplateLine": "multi-quoted",
    "multi-quoted.cases: *": "multi-quoted",
    "kotlin-lexer-tests.cases: multiSemis": "semi-semi",
    "kotlin-parse-tests.cases: colonsAroundFor": "semi-semi",
    # Kept with Kotlin's `;`s between `when` arms, which we report.
    "kotlin-parse-tests.cases: givenBlock": ("when-commas", "ast"),
    "edge-cases.cases: semicolon runs": "semi-semi",
    "edge-cases.cases: two semicolons side by side": "semi-semi",
    "metadata.cases: two semicolons before metadata": "semi-semi",
    # Kotlin reports a block lambda's second statement as garbage.
    "edge-cases.cases: missing semicolon inside a block and a block lambda": "missing-semicolon",
    "edge-cases.cases: missing semicolon after a statement that ends in a string": "missing-semicolon",
    "edge-cases.cases: fenced code that a list item ends keeps its last line": "unclosed-fence",
    "edge-cases.cases: empty fenced code that a list item ends leaves the next block code": "unclosed-fence",
    "edge-cases.cases: one line of fenced code that a list item ends": "unclosed-fence",
    "edge-cases.cases: nym and identifiers, where a longer word before a backtick is a string's tag, which Kotlin joins to it": "quoted-name",
    "edge-cases.cases: nym quotes a name after spaces too, its text compact, but not after a line break, with holes, or unclosed": "quoted-name",
    "edge-cases.cases: a quoted name after spaces is the compact one": "quoted-name",
    # Kotlin takes `1, 2, -> b` as an arm; we report it, as RFC 698 does.
    "edge-cases.cases: a comma before a when arm's arrow doesn't parse": "when-commas",
}


def known(name: str, check: str) -> str | None:
    """The reason an input is known to differ in a check, "lex" or "parse",
    given its path or case name."""
    for key, reason in KNOWN.items():
        if isinstance(reason, tuple):
            reason, only = reason
            if only != check:
                continue
        if key.endswith(": *") and name.startswith(key[:-1]):
            return reason
        if name == key or name.endswith("/" + key):
            return reason
    return None


def known_file(name: str) -> bool:
    """Whether a case is listed by its whole cases file."""
    return any(key.endswith(": *") and name.startswith(key[:-1]) for key in KNOWN)


def classify(text: str, markdown: bool, kotlin: list[str], rust: list[str]) -> str | None:
    """For a fuzzed input that differs, a deviation that explains it, or
    None. Works on token lines (LexTokens.java), parse tree lines
    (ParseTree.java) and grammar step lines (AstTree.java).

    A difference is excused only where it starts: the first lines where the
    two outputs disagree must overlap a region the deviation is about (a
    block quote, a multi-quoted string, or from a `$` before `{` that Kotlin
    makes an error). Differences that start elsewhere are reported, even in
    inputs with those features. Differences in positions alone are the
    "spans" deviation. Inputs whose brackets don't balance differ wherever
    we recovered, so they're all the "brackets" deviation."""
    if recovered(rust):
        return "brackets"
    if missing_operator(kotlin, rust):
        return "missing-operator"
    if reason := semicolon_reason(kotlin, rust):
        return reason
    if strip_spans(kotlin) == strip_spans(rust):
        return "spans"
    if strip_spans(without_comments(kotlin)) == strip_spans(without_comments(rust)):
        # Embedded comments are found between node spans, so a comment in an
        # operand that Kotlin leaves out of a separator's span shows up
        # before the separator there.
        return "spans"
    first, last = first_difference(text, kotlin, rust)
    at = lambda regions: overlaps(regions, first, last)
    for a, b in zip(kotlin, kotlin[1:]):
        if re.match(r"(T\t\d+\t)?Error\t", a) and a.endswith("\t$") and "{" in b.split("\t")[-1]:
            span = offsets(a)
            if span is not None and last >= span[0]:
                return "nested-hole"
    if markdown and at(quoted_regions(text)):
        return "quoted-code"
    if markdown and at(unclosed_fence_regions(text)):
        return "unclosed-fence"
    if at(multi_quoted_regions(text)):
        return "multi-quoted"
    if at(semi_semi_regions(text)):
        return "semi-semi"
    if at(arrow_regions(text)):
        return "when-commas"
    return None


def offsets(line: str) -> tuple[int, int] | None:
    """The source span an output line is about, if it has one."""
    parts = line.split("\t")
    index = {"T": 3, "N": 3, "L": 3, "V": 2, "X": 2, "C": 2, "E": -2}.get(parts[0], 1)
    try:
        return int(parts[index]), int(parts[index + 1])
    except (IndexError, ValueError):
        return None


def first_difference(text: str, kotlin: list[str], rust: list[str]) -> tuple[int, int]:
    """The source span where the outputs start to disagree: that of the
    first line with a position on each side, from the first that differs."""
    i = 0
    while i < len(kotlin) and i < len(rust) and kotlin[i] == rust[i]:
        i += 1
    end = len(text.encode("utf-8"))
    found = []
    for lines in (kotlin, rust):
        for line in lines[i:]:
            span = offsets(line)
            if span is not None:
                found.append(span)
                break
    if not found:
        return end, end
    return min(s for s, _ in found), max(e for _, e in found)


def byte_offsets(text: str) -> list[int]:
    """UTF-8 offsets of each line's start, then the end."""
    starts, at = [], 0
    for line in text.splitlines(keepends=True):
        starts.append(at)
        at += len(line.encode("utf-8"))
    return starts + [at]


def quoted_regions(text: str) -> list[tuple[int, int]]:
    """Byte ranges of markdown block quotes: runs of lines starting `>`."""
    lines = text.splitlines(keepends=True)
    starts = byte_offsets(text)
    regions = []
    for i, line in enumerate(lines):
        if re.match(r" {0,3}>", line):
            if regions and regions[-1][1] == starts[i]:
                regions[-1] = (regions[-1][0], starts[i + 1])
            else:
                regions.append((starts[i], starts[i + 1]))
    return regions


def unclosed_fence_regions(text: str) -> list[tuple[int, int]]:
    """Byte ranges from the first fence that may be in a container (after
    indentation, `>` or a list marker) to the end of the text: where its
    container may end it unclosed."""
    m = re.search(rb"^[ \t>]*(?:[-+*]|\d{1,9}[.)])?[ \t]*(?<=[ \t>.)*+-])(```|~~~)", text.encode("utf-8"), re.M)
    return [(m.start(), len(text.encode("utf-8")))] if m else []


def multi_quoted_regions(text: str) -> list[tuple[int, int]]:
    """Byte ranges of multi-quoted strings: from each `\"\"\"` through the
    following lines that start with a margin character, `\"`, `~` or `:`,
    after space or a markdown quote, or are blank or comments, and on to the next
    character that isn't space, where the string's end may first show. Our
    rules for scriptlet lines (`:`) change what blocks are open after the
    string, so a string with them reaches to the end."""
    lines = text.splitlines(keepends=True)
    starts = byte_offsets(text)
    regions = []
    for i, line in enumerate(lines):
        col = line.find('\"\"\"')
        if col < 0:
            continue
        start = starts[i] + len(line[:col].encode("utf-8"))
        j, scriptlets, last = i + 1, False, i + 1
        while j < len(lines):
            margin = re.match(r"[ \t>]*([\"~:])", lines[j])
            if margin:
                scriptlets |= margin.group(1) == ":"
                last = j + 1
            elif lines[j].strip() and not lines[j].lstrip().startswith("//"):
                break
            j += 1
        end = starts[-1] if scriptlets else starts[last]
        if not scriptlets:
            rest = text.encode("utf-8")[end:]
            end += len(rest) - len(rest.lstrip())
        regions.append((start, end))
    return regions


def semi_semi_regions(text: str) -> list[tuple[int, int]]:
    """Byte ranges of runs of `;` that Kotlin lexes as one token and we
    don't: all but runs of one or three."""
    data = text.encode("utf-8")
    return [(m.start(), m.end()) for m in re.finditer(rb";+", data) if len(m.group()) not in (1, 3)]


def arrow_regions(text: str) -> list[tuple[int, int]]:
    """Byte ranges where `->` parses differently, since it binds more
    tightly than `,` and `when` arms are a comma list, and so do `return`,
    `throw` and `yield` before a `,` on their line: the lines from one
    before each to one after."""
    data = text.encode("utf-8")
    starts = byte_offsets(text)
    regions = []
    for m in re.finditer(rb"->|\b(return|throw|yield)\b[^;\n]*,", data):
        line = max(i for i, s in enumerate(starts) if s <= m.start())
        regions.append((starts[max(line - 1, 0)], starts[min(line + 2, len(starts) - 1)]))
    return regions


def without_comments(lines: list[str]) -> list[str]:
    """Grammar step tree lines without embedded comment calls (to `REM`),
    and a root block left with one statement replaced by that statement."""
    out: list[str] = []
    skip_below = None
    for i, line in enumerate(lines):
        parts = line.split("\t")
        depth = int(parts[1]) if parts[0] in "NLVX" and len(parts) > 1 and parts[1].isdigit() else None
        if skip_below is not None:
            if depth is not None and depth > skip_below:
                continue
            skip_below = None
        following = lines[i + 1].split("\t") if i + 1 < len(lines) else []
        if parts[0] == "N" and parts[2] == "Call" and following[-1:] == ["REM"] and following[0] == "V":
            skip_below = depth
            continue
        out.append(line)
    roots = [line for line in out if line.split("\t")[:2] in (["N", "1"], ["L", "1"], ["V", "1"], ["X", "1"])]
    if out and out[0].startswith("N\t0\tBlock") and len(roots) == 1:
        out = [shift(line) for line in out[1:]]
    return out


def shift(line: str) -> str:
    """A tree line one level up."""
    parts = line.split("\t")
    if parts[0] in "NLVX" and len(parts) > 1 and parts[1].isdigit():
        parts[1] = str(int(parts[1]) - 1)
    return "\t".join(parts)


def strip_spans(lines: list[str]) -> list[str]:
    """Output lines without positions: parse tree lines without token and
    error positions, and grammar step lines without any."""
    out = []
    for line in lines:
        parts = line.split("\t")
        if parts[0] in ("T", "L") or (parts[0] == "N" and len(parts) == 5):
            parts[3:5] = []
        elif parts[0] in ("V", "X"):
            parts[2:4] = []
        elif parts[0] == "E":
            parts[-2:] = []
        out.append("\t".join(parts))
    return out
