# /// script
# requires-python = ">=3.11"
# ///
"""Checks that code and the docs that describe it change together (RFC 689's
code-to-docs links).

    uv run compat/check_doc_links.py [--base REV]

The docs name sections with HTML anchors, best in a heading:

    ### <a id="string-escapes"></a>Escapes

A heading's anchor names its section, to the next heading at the same or a
higher level. An anchor on a line of its own names from there to the next
heading at the same or a higher level as the heading it's under. Either
ends sooner at `<!-- docs:end string-escapes -->`; an anchor with no
heading above it needs one. An id is lowercase letters, digits, and `-`,
unique on its page, and not one its headings already get.

Code names the sections that describe it, each as `path#id` from the
repository's root, at the start of a region of Rust or Temper:

    // docs: if-change(docs/language/syntax.md#string-escapes)
    fn escape_sequence(&mut self) -> Token { … }
    // docs: end

After the first, a section on the same page can be just `#id`:
`if-change(docs/language/builtins.md#op-lt, #op-le)`. Where one region
ends and the next starts, `// docs: next-if-change(…)` does both, as a
`docs: end` and an `if-change`; the last region still needs its end.

A region's markers are indented alike, and the brackets between them
balance, so a region is a run of whole items, statements, or arms: it
doesn't start outside a function and end inside one of its blocks.

Always, it checks that every region is closed and well nested, and names
sections that exist, and that the docs' anchors are well formed. With `--base REV`, it
also checks the changes since REV's merge base with the working tree: a
change that touches a region must touch each section it names, unless a
commit since then waives the section, as for a refactoring that changes
nothing the docs say, with a trailer naming it and giving a reason:

    Docs-Unaffected: docs/language/builtins.md#op-add, #op-sub: renamed a local

A waiver in any commit since the merge base covers the whole range, as
the range's changes are checked as one diff. On GitHub, CI checks a pull
request's own commits this way, so a squash merge's message doesn't
matter. Each waiver must name sections, with the same `#id` shorthand as
markers, and a reason; it's an error to waive a section that doesn't
exist or that no changed region names, so stale or mistyped waivers
don't pass silently. A section whose docs changed too may still be
waived. For unreviewed sections, it prints trailers to fill in.

Docs may change alone. Blank lines don't count, nor lines a change only re-indents (alike but for
leading and trailing whitespace, so indentation within a multi-line string
is missed), nor in code whole-line `//` comments, markers included, so
moving or retargeting markers needs no review. Whitespace within a line,
and a trailing or `/* */` comment, counts.

Warns of a docs section without an end marker longer than DOC_LINES lines,
and of a code region longer than CODE_LINES, since a large region fires on
every change. Exits with 1 on any error or unreviewed change.
"""

import argparse
import re
import subprocess
import sys
from dataclasses import dataclass, field
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
# Where regions may be: the compiler, and core's and std's sources.
CODE = ["crates/**/*.rs", "lib/**/*.temper", "lib/**/*.temper.md"]
# Where anchors are checked even when nothing names them.
DOCS = ["docs/**/*.md"]
DOC_LINES = 200
CODE_LINES = 150

FENCE = re.compile(r"^ {0,3}(`{3,}|~{3,})")
HEADING = re.compile(r"^ {0,3}(#{1,6})[ \t]+(.*?)[ \t#]*$")
ANCHOR = re.compile(r'<a id="([^"]*)"></a>')
ALONE = re.compile(r'^ {0,3}<a id="([^"]*)"></a>[ \t]*$')
END = re.compile(r"^ {0,3}<!-- docs:end (\S+) -->[ \t]*$")
ID = re.compile(r"[a-z0-9]+(?:-[a-z0-9]+)*")
IF_CHANGE = re.compile(r"^([ \t]*)//[ \t]*docs:[ \t]*((?:next-)?if-change)\((.*)\)[ \t]*$")
CODE_END = re.compile(r"^([ \t]*)//[ \t]*docs:[ \t]*end[ \t]*$")
# The form before targets moved to the start: a bare `if-change`, and
# `then-change(…)` at the end.
OLD_FORM = re.compile(r"^[ \t]*//[ \t]*docs:[ \t]*(?:if-change[ \t]*$|then-change\b)")
# Strings, character literals, and line comments, which may hold brackets.
NOT_CODE = re.compile(r'"(?:\\.|[^"\\])*"|\'(?:\\.|[^\'\\])\'|//.*$')
CLOSERS = {")": "(", "]": "[", "}": "{"}
WAIVER = re.compile(r"^Docs-Unaffected:(.*)$", re.M | re.I)
TARGET = re.compile(r"[^\s#,:]+\.md#" + ID.pattern)
NAMED = "Docs-Unaffected: docs/page.md#id, #id: <reason>"


@dataclass
class Section:
    """An anchored section of a page: lines `start` through `end`."""

    id: str
    start: int
    end: int
    marked: bool  # ends at a `docs:end` marker


@dataclass
class Page:
    sections: dict[str, Section] = field(default_factory=dict)
    problems: list[str] = field(default_factory=list)
    warnings: list[str] = field(default_factory=list)


@dataclass
class Region:
    """A code region: lines `start` (its `if-change` or `next-if-change`)
    through `end` (its `docs: end`, or the next region's `next-if-change`),
    and the sections it names."""

    start: int
    end: int
    targets: list[str]


def is_code(path: str) -> bool:
    """Whether a path matches CODE's patterns, all `dir/**/*suffix`."""
    for pattern in CODE:
        top, _, rest = pattern.partition("/**/*")
        if path.startswith(top + "/") and path.endswith(rest):
            return True
    return False


def heading_id(text: str) -> str:
    """A heading's id, as GitHub makes it, from its text without HTML."""
    text = re.sub(r"</?a\b[^>]*>", "", text)
    text = re.sub(r"\[([^\]]*)\]\([^)]*\)", r"\1", text.strip().lower())
    return re.sub(r"[^\w\- ]", "", text).replace(" ", "-")


def parse_page(text: str, where: str) -> Page:
    """A page's anchored sections, and what's wrong with them."""
    page = Page()
    lines = text.splitlines()
    headings: list[tuple[int, int]] = []  # (line, level)
    opened: list[tuple[str, int, int | None]] = []  # (id, line, level that ends it)
    ends: dict[str, int] = {}
    heading_ids: set[str] = set()
    repeats: dict[str, int] = {}
    fenced = None
    for n, line in enumerate(lines, 1):
        if fence := FENCE.match(line):
            run = fence.group(1)
            if fenced is None:
                fenced = run
            elif run[0] == fenced[0] and len(run) >= len(fenced) and not line.strip().strip(run[0]):
                fenced = None
            continue
        if fenced:
            continue
        if h := HEADING.match(line):
            level = len(h.group(1))
            headings.append((n, level))
            base = heading_id(h.group(2))
            count = repeats.get(base, 0)
            repeats[base] = count + 1
            heading_ids.add(base if count == 0 else f"{base}-{count}")
            for a in ANCHOR.findall(h.group(2)):
                opened.append((a, n, level))
        elif a := ALONE.match(line):
            above = headings[-1][1] if headings else None
            opened.append((a.group(1), n, above))
        elif e := END.match(line):
            if e.group(1) in ends:
                page.problems.append(f"{where}:{n}: a second end marker for {e.group(1)}")
            ends[e.group(1)] = n
    seen: set[str] = set()
    for id, start, level in opened:
        if not ID.fullmatch(id):
            page.problems.append(f"{where}:{start}: anchor id {id!r} isn't lowercase letters, digits, and -")
            continue
        if id in seen:
            page.problems.append(f"{where}:{start}: anchor id {id} is on this page twice")
            continue
        seen.add(id)
        if id in heading_ids:
            page.problems.append(f"{where}:{start}: anchor id {id} is also a heading's id on this page")
        end_marker = ends.get(id)
        if end_marker is not None and end_marker < start:
            page.problems.append(f"{where}:{end_marker}: end marker for {id} comes before its anchor")
            end_marker = None
        stop = next((h for h, lv in headings if h > start and level is not None and lv <= level), None)
        if end_marker is not None and (stop is None or end_marker < stop):
            page.sections[id] = Section(id, start, end_marker, True)
            continue
        if level is None:
            page.problems.append(f"{where}:{start}: anchor {id} has no heading above it, so it needs "
                                 f"<!-- docs:end {id} -->")
            continue
        end = (stop - 1) if stop is not None else len(lines)
        page.sections[id] = Section(id, start, end, False)
        if end - start + 1 > DOC_LINES:
            page.warnings.append(f"{where}:{start}: section {id} is {end - start + 1} lines; "
                                 f"consider <!-- docs:end {id} --> where the code it describes ends")
    for id, n in ends.items():
        if id not in seen:
            page.problems.append(f"{where}:{n}: end marker for {id}, which no anchor on this page names")
    return page


def balanced(lines: list[str]) -> bool:
    """Whether the brackets in some lines of code balance, roughly: outside
    strings, character literals, and line comments."""
    stack: list[str] = []
    for line in lines:
        for c in NOT_CODE.sub("", line):
            if c in "([{":
                stack.append(c)
            elif c in CLOSERS:
                if not stack or stack.pop() != CLOSERS[c]:
                    return False
    return not stack


def expand(items: list[str]) -> tuple[list[str], list[str]]:
    """Sections named as in `path#id, #id, …`, where `#id` is on the page
    before it; and the `#id`s with no page before them."""
    targets: list[str] = []
    orphans: list[str] = []
    for t in items:
        if t.startswith("#"):
            if not targets:
                orphans.append(t)
                continue
            t = targets[-1].partition("#")[0] + t
        if t:
            targets.append(t)
    return targets, orphans


def parse_regions(text: str, where: str) -> tuple[list[Region], list[str], list[str]]:
    """A source file's regions, and its problems and warnings."""
    regions: list[Region] = []
    problems: list[str] = []
    warnings: list[str] = []
    lines = text.splitlines()
    start: tuple[int, str, list[str], str] | None = None  # line, indent, targets, marker

    def close(n: int, indent: str, marker: str) -> None:
        nonlocal start
        first, first_indent, targets, opener = start
        start = None
        if indent != first_indent:
            problems.append(f"{where}:{n}: docs: {marker} is indented unlike its {opener} on line {first}; "
                            "a region should be whole items, statements, or arms")
        elif not balanced(lines[first:n - 1]):
            problems.append(f"{where}:{first}-{n}: the region's brackets don't balance; "
                            "a region should be whole items, statements, or arms")
        if targets:
            regions.append(Region(first, n, targets))
        if n - first + 1 > CODE_LINES:
            warnings.append(f"{where}:{first}: region is {n - first + 1} lines; smaller regions "
                            "fire only on changes their docs describe")

    for n, line in enumerate(lines, 1):
        if m := IF_CHANGE.match(line):
            indent, marker = m.group(1), m.group(2)
            targets, orphans = expand([t.strip() for t in m.group(3).split(",")])
            for t in orphans:
                problems.append(f"{where}:{n}: {t} needs a page; only later sections can omit it")
            if marker == "if-change":
                if start is not None:
                    problems.append(f"{where}:{n}: docs: if-change inside the region from line {start[0]}; "
                                    "end that region first, or use docs: next-if-change to end it here")
            elif start is None:
                problems.append(f"{where}:{n}: docs: next-if-change without an if-change before it; "
                                "start the first region with docs: if-change")
            else:
                # It ends the open region as `docs: end` would, then starts its own.
                close(n, indent, marker)
            if not targets:
                problems.append(f"{where}:{n}: docs: {marker} names no section")
            start = (n, indent, targets, marker)
        elif m := CODE_END.match(line):
            if start is None:
                problems.append(f"{where}:{n}: docs: end without an if-change before it")
                continue
            close(n, m.group(1), "end")
        elif OLD_FORM.match(line):
            problems.append(f"{where}:{n}: the sections go at the start now, "
                            "`// docs: if-change(path#id, …)`, and the region ends at `// docs: end`")
    if start is not None:
        problems.append(f"{where}:{start[0]}: docs: {start[3]} with no docs: end after it")
    return regions, problems, warnings


# -- Git ---------------------------------------------------------------


def git(root: Path, *args: str, check: bool = True) -> str:
    r = subprocess.run(["git", *args], cwd=root, capture_output=True, text=True, check=False)
    if check and r.returncode != 0:
        sys.exit(f"check_doc_links.py: git {' '.join(args)} failed: {r.stderr.strip()}")
    return r.stdout


def files(root: Path, patterns: list[str]) -> list[str]:
    """Tracked and untracked, unignored files matching the patterns."""
    out = git(root, "ls-files", "--cached", "--others", "--exclude-standard", "--", *patterns)
    return sorted({f for f in out.splitlines() if (root / f).is_file()})


def old_text(root: Path, base: str, path: str) -> str | None:
    r = subprocess.run(["git", "show", f"{base}:{path}"], cwd=root, capture_output=True, text=True, check=False)
    return r.stdout if r.returncode == 0 else None


@dataclass
class Changes:
    """Lines changed, per file: deleted lines of the old version, and added
    lines of the new."""

    old: dict[str, list[tuple[int, int]]] = field(default_factory=dict)
    new: dict[str, list[tuple[int, int]]] = field(default_factory=dict)

    def touches(self, path: str, side: str, start: int, end: int) -> bool:
        spans = (self.old if side == "old" else self.new).get(path, [])
        return any(a <= end and b >= start for a, b in spans)


def counts(path: str, text: str) -> bool:
    """Whether a changed line can change behavior or docs: not blank, and
    in code not a whole-line `//` comment (markers included)."""
    return bool(text) and not (is_code(path) and text.startswith("//"))


def changes(root: Path, base: str) -> Changes:
    """What changed from `base` to the working tree, ignoring blank lines,
    whole-line comments in code, and lines a hunk only re-indents."""
    out = git(root, "diff", "-U0", "--no-renames", "--no-color", "--no-ext-diff", base, "--")
    found = Changes()
    old_path = new_path = None
    old_n = new_n = left = 0  # next line numbers, and lines left in the hunk
    removed: list[tuple[int, str]] = []
    added: list[tuple[int, str]] = []
    for line in out.splitlines():
        if left and line[:1] in ("-", "+"):
            left -= 1
            if line[0] == "-":
                removed.append((old_n, line[1:].strip()))
                old_n += 1
            else:
                added.append((new_n, line[1:].strip()))
                new_n += 1
            if left:
                continue
            # A removed line and an added one alike but for leading and
            # trailing whitespace cancel out.
            unmatched = [text for _, text in removed]
            for n, text in added:
                if text in unmatched:
                    unmatched.remove(text)
                elif new_path and counts(new_path, text):
                    found.new.setdefault(new_path, []).append((n, n))
            unmatched_old = [text for _, text in added]
            for n, text in removed:
                if text in unmatched_old:
                    unmatched_old.remove(text)
                elif old_path and counts(old_path, text):
                    found.old.setdefault(old_path, []).append((n, n))
            removed, added = [], []
        elif line.startswith("--- "):
            old_path = None if line[4:] == "/dev/null" else line[6:]
        elif line.startswith("+++ "):
            new_path = None if line[4:] == "/dev/null" else line[6:]
        elif m := re.match(r"@@ -(\d+)(?:,(\d+))? \+(\d+)(?:,(\d+))? @@", line):
            old_n, new_n = int(m.group(1)), int(m.group(3))
            left = int(m.group(2) or 1) + int(m.group(4) or 1)
    return found


def waivers(log: str) -> tuple[dict[str, str], list[str]]:
    """The sections that `Docs-Unaffected:` trailers waive, each with the
    commit that waives it, from `git log --format=%h%x00%B%x1e`; and what's
    wrong with the trailers."""
    waived: dict[str, str] = {}
    problems: list[str] = []
    for entry in log.split("\x1e"):
        commit, _, message = entry.strip().partition("\0")
        for m in WAIVER.finditer(message):
            rest = m.group(1).strip()
            head, _, reason = rest.partition(":")
            items = [t.strip() for t in head.split(",")]
            where = f"commit {commit}: Docs-Unaffected: {rest}"
            if not any("#" in t for t in items):
                problems.append(f"{where}: name each section it waives, as in '{NAMED}'")
                continue
            targets, orphans = expand(items)
            bad = orphans + [t for t in targets if not TARGET.fullmatch(t)]
            if bad:
                problems.append(f"{where}: {', '.join(bad)} isn't path#id; write '{NAMED}'")
            elif not reason.strip():
                problems.append(f"{where}: needs a reason after the sections, as in '{NAMED}'")
            else:
                for t in targets:
                    waived.setdefault(t, commit)
    return waived, problems


def trailers(targets: list[str]) -> list[str]:
    """`Docs-Unaffected:` trailers to fill in, one per page, for sections."""
    ids: dict[str, list[str]] = {}
    for t in targets:
        file, _, id = t.partition("#")
        if id not in ids.setdefault(file, []):
            ids[file].append(id)
    return [f"Docs-Unaffected: {file}#{', #'.join(names)}: <reason>" for file, names in ids.items()]


# -- Checks ------------------------------------------------------------


def check(root: Path, base: str | None) -> tuple[list[str], list[str], list[str], list[str]]:
    """Problems, unreviewed changes, warnings, and the sections left
    unreviewed."""
    problems: list[str] = []
    warnings: list[str] = []
    pages: dict[str, Page | None] = {}

    def page(path: str) -> Page | None:
        if path not in pages:
            file = root / path
            pages[path] = parse_page(file.read_text(errors="replace"), path) if file.is_file() else None
        return pages[path]

    for path in files(root, DOCS):
        p = page(path)
        problems += p.problems
        warnings += p.warnings
    regions: dict[str, list[Region]] = {}
    for path in files(root, CODE):
        text = (root / path).read_text(errors="replace")
        if "docs:" not in text:
            continue
        found, ps, ws = parse_regions(text, path)
        regions[path] = found
        problems += ps
        warnings += ws
        for r in found:
            for target in r.targets:
                file, _, id = target.partition("#")
                p = page(file) if file.endswith(".md") and id else None
                if p is None:
                    problems.append(f"{path}:{r.end}: {target}: no such page, or no #id")
                elif id not in p.sections:
                    problems.append(f"{path}:{r.end}: {target}: no section with that id")
                elif not file.startswith("docs/"):
                    problems += [f"{x} (named from {path})" for x in p.problems]
    for path, p in pages.items():
        if p and not path.startswith("docs/"):
            warnings += p.warnings
    if base is None:
        return problems, [], warnings, []

    merge_base = git(root, "merge-base", base, "HEAD").strip()
    changed = changes(root, merge_base)
    old_pages: dict[str, Page | None] = {}

    def old_page(path: str) -> Page | None:
        if path not in old_pages:
            text = old_text(root, merge_base, path)
            old_pages[path] = parse_page(text, path) if text is not None else None
        return old_pages[path]

    def section_touched(target: str) -> bool:
        file, _, id = target.partition("#")
        for side, p in (("new", page(file)), ("old", old_page(file))):
            s = p.sections.get(id) if p else None
            if s and changed.touches(file, side, s.start, s.end):
                return True
        return False

    touched: dict[tuple[str, tuple[str, ...]], str] = {}
    for path in sorted(set(changed.old) | set(changed.new)):
        if not is_code(path):
            continue
        sides = [("new", regions.get(path, []))]
        text = old_text(root, merge_base, path)
        if text is not None and "docs:" in text:
            sides.append(("old", parse_regions(text, path)[0]))
        for side, rs in sides:
            for r in rs:
                if changed.touches(path, side, r.start, r.end):
                    key = (path, tuple(r.targets))
                    touched.setdefault(key, f"{path}:{r.start}-{r.end}" + (" (before the change)" if side == "old" else ""))
    named = {target for _, targets in touched for target in targets}
    waived, ps = waivers(git(root, "log", "--format=%h%x00%B%x1e", f"{merge_base}..HEAD"))
    problems += ps
    for target, commit in waived.items():
        if target in named:
            continue
        file, _, id = target.partition("#")
        p = page(file)
        if p is None or id not in p.sections:
            problems.append(f"commit {commit}: Docs-Unaffected: {target}: no section with that id")
        else:
            problems.append(f"commit {commit}: Docs-Unaffected: {target}: no region naming it changed; "
                            "drop the waiver")
    unreviewed = []
    flagged: list[str] = []
    for (path, targets), where in touched.items():
        for target in targets:
            if target not in waived and not section_touched(target):
                unreviewed.append(f"{where} changed; review {target}, or waive it (see below)")
                if target not in flagged:
                    flagged.append(target)
    return problems, unreviewed, warnings, flagged


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    parser.add_argument("--base", help="check the changes since this revision's merge base with HEAD")
    parser.add_argument("--root", type=Path, default=ROOT, help=argparse.SUPPRESS)
    args = parser.parse_args()
    problems, unreviewed, warnings, flagged = check(args.root.resolve(), args.base)
    for w in warnings:
        print(f"warning: {w}")
    for p in problems:
        print(f"error: {p}")
    for u in unreviewed:
        print(f"unreviewed: {u}")
    if flagged:
        print("If the change doesn't affect what a section says, waive it with a trailer in a commit "
              "message, giving the reason:\n")
        for t in trailers(flagged):
            print(f"    {t}")
    if not problems and not unreviewed:
        print("Every region names sections that exist" + (", and changed with them." if args.base else "."))
    return 1 if problems or unreviewed else 0


if __name__ == "__main__":
    sys.exit(main())
