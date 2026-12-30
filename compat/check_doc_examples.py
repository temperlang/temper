# /// script
# requires-python = ">=3.11"
# ///
"""Checks that the docs' and libraries' Temper examples run as they say.

    uv run compat/check_doc_examples.py [--temper BIN] [--verbose] [PATH...]

Each ```temper block in the docs, and each example in core's and std's
literate Markdown, is run on its own, as a one-file library, by
`temper test -v` on the interpreter, which settles it (names, macros,
and types) and runs its top level. It's judged by the marker on its
last line, the convention Temper's docs have always used:

- `// ✅`: must run cleanly, with no warning either (hints, which `-v`
  shows, are fine). A value after it, such as `// ✅ true`, `// ✅ 8`,
  or `// ✅ "text"` (a JSON string), is what the block's last
  expression must be, as string interpolation shows it.
- `// ❌` (maybe followed by the expected errors): must report an error,
  or panic or fail as it runs. A ✅ block mustn't.
- `// ⏸️`: shown, not checked (a fragment, or needs context).
- Another language: not checked.
- No marker: built, and counted, but a failure isn't fatal, since many
  tutorial snippets build on the ones before them.

A ```temper inert block isn't code of the file around it, so in a
literate `.temper.md` file, that's how an example in prose is written;
it's checked only if it ends with a ✅ or ❌ marker. Examples in doc
comments (`/** ... */`, lines starting with `*`) are ```temper blocks,
as in the docs. Other ```temper blocks of a `.temper.md` file are its
own code, and not examples.

A `//!outputs "text"` comment (a JSON string, or a list of them) says
what the line logs;
a marked ✅ block's logs must match them, in order.

A `<!-- sample: NAME -->` on the line right before a fence (or before
its known comment, below) makes the block part of a sample: blocks of
one sample, on one page, are one program, each checked with the blocks
before it, so an example can build on an earlier one, even past other
examples between them.

A block known to disagree has `<!-- known: I10 -->` (one or more ids)
on the line right before its fence, each id an entry heading in
docs/inconsistencies.md. It's counted as known, not fatal, and the
known blocks are listed by id; once it agrees, remove the comment and
update the entry.

First it judges a few examples whose judgments are known (`SELF_TEST`),
so that a change to these rules can't pass every block, or none.

Translations: in a tabbed group (site/docs/build.py's TABBED), a fenced
block whose info string's first word is a language Temper translates to
(LANGUAGES) shows what Temper makes of the group's Temper: a ```temper
block in one of its tabs, else the ```temper block right before the
group. A tab's label is only for readers. Each such block must be what
`temper build` writes: its lines, consecutively, in a file the backend
writes, but for blank lines, which aren't compared, and lines of `...`
(or `// ...`, `# ...`, `-- ...`, `/* ... */`), each of which stands for
lines left out. The example is built as a library named `example`, or
the NAME of a `<!-- library: NAME -->` on the line right before the
group's div. A group with no Temper isn't checked, as one showing how
to call a library from each language, unless it names a library, which
says it's translations. So the docs show the translations, and stay
right.

    ```temper
    export let half(x: Int): Int { x / 2 }
    // ✅
    ```

    <!-- library: numerics -->
    <div class="tabbed">

    - Python

      ```py
      def half(x: int, /) -> int:
          return _int_div(x, 2)
      ```

    </div>

Exits with 1 if a marked block disagrees with its marker, a known block
agrees, a known comment is unattached or names a missing entry, or a
translation isn't what temper writes.
PATH, files or folders, defaults to docs/, without docs/internals/ and
docs/release-notes/ (which keep old syntax, as it was), and lib/.
BIN defaults to target/release/temper, then target/small/temper.
"""

import argparse
import json
import re
import subprocess
import sys
import tempfile
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
# A ```temper fence, maybe inert, maybe in a doc comment (lines start with `*`).
FENCE = re.compile(r"^([ \t]*(?:\*[ \t]?)?)```temper([ \t]+inert)?[ \t]*$\n(.*?)^\1```[ \t]*$", re.M | re.S)
# A diagnostic line, `path:line:column: level: message`, at temper's levels.
DIAGNOSTIC = re.compile(r":\d+:\d+: (error|warn|hint): ")
# How the interpreter reports a top level that ended abruptly; `temper test`
# still exits 0 when there are no tests.
ABRUPT = re.compile(r"^  (Panicked|Failed)\b|^  Jumped out of the module", re.M)
KNOWN = re.compile(r"^[ \t]*(?:\*[ \t]?)?<!-- known:((?:\s+I\d+)+) -->\s*$", re.M)
SAMPLE = re.compile(r"^[ \t]*(?:\*[ \t]?)?<!-- sample: ([A-Za-z][\w-]*) -->\s*$", re.M)
# A tabbed group, from its div's line to its own `</div>` line, maybe with
# the library's name on the line before.
TABBED = re.compile(r'^(?:<!-- library: ([a-z][a-z0-9-]*) -->\n)?<div class="tabbed">[ \t]*\n(.*?)^</div>[ \t]*$', re.M | re.S)
TAB = re.compile(r"^- (.*)\n((?:(?:  .*)?\n)*)", re.M)
ANY_FENCE = re.compile(r"^(`{3,}|~{3,})([^\s`]*)[^\n]*\n(.*?)^\1[ \t]*$", re.M | re.S)
ELISION = re.compile(r"^\s*(?:(?://|#|--|/\*)\s*)?(?:\.\.\.|…)\s*(?:\*/)?\s*$")
# Fences' languages (their info strings' first words) to the backends
# whose translations they show: `temper build -b` names.
LANGUAGES = {
    "c++": "cpp", "cpp": "cpp", "cxx": "cpp", "c#": "csharp", "cs": "csharp", "csharp": "csharp",
    "java": "java", "js": "js", "javascript": "js", "mjs": "js", "ts": "js", "typescript": "js",
    "lua": "lua", "py": "py", "python": "py", "rs": "rust", "rust": "rust",
}


def fences(text: str, literate: bool):
    """Each example's fence, its code (with its sample's earlier blocks'
    before it), and the comments right before it: its known ids and
    its sample."""
    samples: dict[str, str] = {}
    for m in FENCE.finditer(text):
        prefix, inert = m.group(1), bool(m.group(2))
        if literate and not inert and "*" not in prefix:
            continue  # The file's own code.
        body = "\n".join(ln.removeprefix(prefix) if ln.startswith(prefix) else ln.removeprefix(prefix.rstrip())
                         for ln in m.group(3).splitlines())
        known = sample = None
        for before in reversed(text[: m.start()].removesuffix("\n").split("\n")[-2:]):
            if not known and (known := KNOWN.fullmatch(before)):
                continue
            if not sample and (sample := SAMPLE.fullmatch(before)):
                continue
            break
        if sample:
            body = samples.get(sample.group(1), "") + body
            samples[sample.group(1)] = body + "\n"
        yield m, body, known, sample


def blocks(page: Path):
    """Each example: its line, marker, body, known ids, and expected value."""
    text = page.read_text()
    for m, body, known, _ in fences(text, page.name.endswith(".temper.md")):
        inert = bool(m.group(2))
        line = text.count("\n", 0, m.start()) + 1
        last = [ln.strip() for ln in body.strip().splitlines()][-1:] or [""]
        marker = "ok" if last[0].startswith("// ✅") else "error" if last[0].startswith("// ❌") \
            else "skip" if last[0].startswith("// ⏸") else "none"
        if inert and marker not in ("ok", "error"):
            continue  # Only shown.
        value = last[0].removeprefix("// ✅").strip() if marker == "ok" else ""
        yield line, marker, body, known.group(1).split() if known else [], value


def expected_value(value: str) -> str | None:
    """How interpolation shows a `// ✅ value`, or None if there's none to check."""
    if value in ("", "void"):
        return None
    try:
        decoded = json.loads(value)
    except ValueError:
        return value
    return decoded if isinstance(decoded, str) else value


def with_value(body: str) -> str:
    """body, logging its last expression's value after what it logs."""
    return f"let example__ = do {{\n{body}\n}};\nconsole.log(\"${{example__}}\");"


def logged(out: str) -> list[str]:
    """What a run logged: the lines between "Testing" and the tally."""
    lines = out.splitlines()
    start = next((i + 1 for i, ln in enumerate(lines) if ln.startswith("Testing ")), 0)
    return [ln for ln in lines[start:] if not ln.startswith("Tests passed")
            and not DIAGNOSTIC.search(ln)]


def expected_logs(body: str) -> list[str]:
    found = []
    for m in re.finditer(r'//!outputs\s+(.*)$', body, re.M):
        try:
            value, _ = json.JSONDecoder().raw_decode(m.group(1).strip())
        except ValueError:
            continue
        found += value if isinstance(value, list) else [value]
    return found


def build(temper: Path, body: str) -> tuple[bool, str]:
    with tempfile.TemporaryDirectory() as tmp:
        (Path(tmp) / "config.temper.md").write_text('# Example\n\n    export let name = "example";\n')
        (Path(tmp) / "example.temper").write_text(body + "\n")
        r = subprocess.run([str(temper), "test", "-v", tmp], capture_output=True, text=True, timeout=60)
        out = (r.stdout + r.stderr).strip()
        return r.returncode == 0 and " error" not in out and not ABRUPT.search(out), out


def judge(temper: Path, marker: str, body: str, value: str) -> tuple[bool, str]:
    """Whether a block builds and runs as its marker says, and its output,
    or why not."""
    want_value = expected_value(value)
    ok, out = build(temper, body if want_value is None else with_value(body))
    agrees = ok == (marker != "error")
    want_logs = expected_logs(body) + ([want_value] if want_value is not None else [])
    if agrees and ok and marker == "ok" and want_logs and logged(out) != want_logs:
        agrees = False
        got = logged(out)
        out = f"logs {got!r}, not {want_logs!r}" if want_value is None or got[:-1] != want_logs[:-1] \
            else f"logs {got[-1]!r} as its value, not {want_value!r}"
    warned = [ln for ln in out.splitlines() if ": warn: " in ln and DIAGNOSTIC.search(ln)]
    if agrees and marker == "ok" and warned:
        agrees = False
        out = f"warns: {warned[0].replace(tmp_prefix(out), '')}"
    return agrees, out


def translation_groups(page: Path):
    """Each tabbed group of translations: its line, library, Temper source,
    and translations (line, label, backend, code); or its line and a
    problem."""
    text = page.read_text()
    for m in TABBED.finditer(text):
        line = text.count("\n", 0, m.start()) + 1
        first = line + 1 + (1 if m.group(1) else 0)  # the group's body's first line
        shown, sources = [], []
        for t in TAB.finditer(m.group(2)):
            label = re.sub(r"[`*_]", "", t.group(1)).strip()
            body = "\n".join(ln[2:] for ln in t.group(2).splitlines())
            body_line = first + m.group(2).count("\n", 0, t.start()) + 1
            for f in ANY_FENCE.finditer(body):
                lang = f.group(2).lower()
                at = body_line + body.count("\n", 0, f.start())
                if lang == "temper":
                    sources.append(f.group(3))
                elif lang in LANGUAGES:
                    shown.append((at, label, LANGUAGES[lang], f.group(3)))
        if not shown:
            continue  # Tabs, but not translations.
        if not sources:
            before = text[: m.start()].rstrip()
            sources = [body for f, body, _, _ in fences(text, False) if f.end() == len(before) and not f.group(2)]
        if len(sources) > 1:
            yield line, None, None, "translations of which Temper? more than one ```temper block in its tabs"
        elif sources:
            yield line, m.group(1) or "example", sources[0], shown
        elif m.group(1):
            yield line, None, None, "translations of a library, but no ```temper block in its tabs or right before it"


def lines_of(text: str) -> list[str]:
    """text's lines that are compared: all but the blank ones."""
    return [ln.rstrip() for ln in text.splitlines() if ln.strip()]


def written_in(code: str, written: str) -> bool:
    """Whether a tab's code is in a written file, as the docstring says."""
    have, at = lines_of(written), 0
    chunk: list[str] = []
    for ln in lines_of(code) + ["..."]:
        if not ELISION.match(ln):
            chunk.append(ln)
            continue
        if chunk:
            at = next((i + len(chunk) for i in range(at, len(have) - len(chunk) + 1) if have[i : i + len(chunk)] == chunk), -1)
            if at < 0:
                return False
        chunk = []
    return True


def translate(temper: Path, library: str, source: str, backends: set[str]) -> tuple[dict[str, dict[str, str]], str]:
    """Each backend's written files' text, by path under the library's
    directory, or what went wrong."""
    with tempfile.TemporaryDirectory() as tmp:
        root = Path(tmp)
        (root / "src").mkdir()
        (root / "src" / "config.temper.md").write_text(f'# Example\n\n    export let name = "{library}";\n')
        (root / "src" / "example.temper").write_text(source + "\n")
        args = [str(temper), "build", "-w", str(root / "src"), "-o", str(root / "out")]
        r = subprocess.run(args + [a for b in sorted(backends) for a in ("-b", b)], capture_output=True, text=True, timeout=120)
        out = (r.stdout + r.stderr).strip()
        if r.returncode != 0 or DIAGNOSTIC.search(out) and ": error: " in out:
            return {}, out
        files: dict[str, dict[str, str]] = {}
        for b in backends:
            lib = root / "out" / b / library
            files[b] = {str(f.relative_to(lib)): f.read_text(errors="replace")
                        for f in sorted(lib.rglob("*")) if f.is_file()} if lib.is_dir() else {}
        return files, ""


def stale(code: str, files: dict[str, str]) -> str:
    """How a tab's code differs from the written file most like it."""
    import difflib
    if not files:
        return "the backend wrote nothing"
    want = lines_of(code)
    path = max(files, key=lambda p: difflib.SequenceMatcher(None, want, lines_of(files[p])).ratio())
    diff = [d for d in difflib.unified_diff(want, lines_of(files[path]), lineterm="", n=0)
            if d[:1] in "-+" and not d.startswith(("---", "+++"))]
    shown = "\n".join(f"    {d}" for d in diff[:8]) + ("\n    ..." if len(diff) > 8 else "")
    return f"isn't what temper writes; most like {path} (- shown, + written):\n{shown}"


def check_translations(temper: Path, page: Path, counts: dict[str, int]) -> list[str]:
    """Problems with the page's translations (see the docstring)."""
    wrong = []
    for line, library, source, tabs in translation_groups(page):
        where = f"{rel(page)}:{line}"
        if library is None:
            wrong.append(f"{where}: {tabs}")
            continue
        files, out = translate(temper, library, source, {b for _, _, b, _ in tabs})
        if out:
            wrong.append(f"{where}: translations of Temper that doesn't build: {out.splitlines()[0]}")
            continue
        for tab_line, label, backend, code in tabs:
            ok = any(written_in(code, text) for text in files[backend].values())
            counts[f"translation: {'as written' if ok else 'stale'}"] = counts.get(f"translation: {'as written' if ok else 'stale'}", 0) + 1
            if not ok:
                wrong.append(f"{rel(page)}:{tab_line}: {label} {stale(code, files[backend])}")
    return wrong


# Examples whose judgment is known, each with whether it agrees with its
# marker, which `self_test` checks before any page, so that a change here
# can't pass every block, or none.
SELF_TEST = """
```temper
let x = 1 + 1;
x
// ✅ 2
```

```temper
console.log("hi"); //!outputs "hi"
// ✅
```

```temper
let x: Int = "s";
// ❌
```

```temper
let x: Int = "s";
// ✅
```

```temper
let x = 1;
// ❌
```

```temper
1 + 1
// ✅ 3
```

```temper
console.log("hi"); //!outputs "bye"
// ✅
```

```temper
let f(): Int { panic() }
f();
// ❌
```

<!-- sample: s -->
```temper
let y = 40;
// ✅
```

```temper
y
// ❌
```

<!-- sample: s -->
```temper
y + 2
// ✅ 42
```
"""
SELF_TEST_AGREES = [True, True, True, False, False, False, False, True, True, True, True]
# Translations: as written, with an elision, and stale.
SELF_TEST_TRANSLATIONS = """
```temper
export let twice(x: Int): Int { x * 2 }
// ✅
```

<!-- library: doubling -->
<div class="tabbed">

- be-py

  ```python
  # ...
  def twice(x: int, /) -> int:
      return _int_mul(x, 2)
  ```

- Java

  ```java
  package doubling;
  ```

- Usage, then the translation

  ```sh
  npm install doubling
  ```

  ```js
  export function twice(x) {
    return x * 3;
  }
  ```

</div>
"""


def self_test(temper: Path) -> list[str]:
    """Problems judging [`SELF_TEST`]'s examples, which mean this script's
    rules have broken."""
    with tempfile.TemporaryDirectory() as tmp:
        page = Path(tmp) / "self-test.md"
        page.write_text(SELF_TEST)
        found = list(blocks(page))
    if len(found) != len(SELF_TEST_AGREES):
        return [f"self-test: {len(found)} examples found, not {len(SELF_TEST_AGREES)}"]
    wrong = []
    for (line, marker, body, _, value), want in zip(found, SELF_TEST_AGREES):
        agrees, out = judge(temper, marker, body, value)
        if agrees != want:
            wrong.append(f"self-test:{line}: judged {'as' if agrees else 'not as'} marked ({marker}): {out[:200]}")
    with tempfile.TemporaryDirectory() as tmp:
        page = Path(tmp) / "self-test.md"
        page.write_text(SELF_TEST_TRANSLATIONS)
        counts: dict[str, int] = {}
        problems = check_translations(temper, page, counts)
    if counts != {"translation: as written": 2, "translation: stale": 1} or len(problems) != 1:
        wrong.append(f"self-test: translations judged {counts}, not 2 as written and 1 stale: {problems}")
    return wrong


def tmp_prefix(out: str) -> str:
    m = re.search(r"(/\S*/)example\.temper", out)
    return m.group(1) if m else "\0"


def rel(path: Path) -> Path:
    """path from the repository's root, where it's in the repository."""
    return path.relative_to(ROOT) if path.is_relative_to(ROOT) else path


def short(wheres: list[str]) -> str:
    """docs/a.md:1, docs/a.md:9, docs/b.md:2 as a.md:1,9 b.md:2."""
    by_page: dict[str, list[str]] = {}
    for w in wheres:
        page, _, line = w.rpartition(":")
        by_page.setdefault(page.rpartition("/")[2], []).append(line)
    return " ".join(f"{page}:{','.join(lines)}" for page, lines in by_page.items())


def main() -> int:
    parser = argparse.ArgumentParser()
    parser.add_argument("paths", nargs="*", type=Path)
    parser.add_argument("--temper", type=Path)
    parser.add_argument("--verbose", action="store_true")
    args = parser.parse_args()
    temper = args.temper or next(
        (p for p in (ROOT / "target/release/temper", ROOT / "target/small/temper") if p.exists()), None)
    if temper is None:
        print("No temper binary; build one (cargo build --release -p tempest) or pass --temper.")
        return 2
    pages = []
    for path in args.paths or [ROOT / "docs", ROOT / "lib"]:
        path = path.resolve()
        found = sorted(path.rglob("*.md")) if path.is_dir() else [path]
        pages += [p for p in found if args.paths or not {"internals", "release-notes"} & set(rel(p).parts[:2])]
    entries = set(re.findall(r"^### (I\d+):", (ROOT / "docs/inconsistencies.md").read_text(), re.M))
    counts: dict[str, int] = {}
    wrong = self_test(temper)
    known_at: dict[str, list[str]] = {}
    for page in pages:
        found = list(blocks(page))
        if len(re.findall(r"^[ \t]*(?:\*[ \t]?)?<!--\s*known\b", page.read_text(), re.M)) != sum(1 for *_, ids, _ in found if ids):
            wrong.append(f"{rel(page)}: a `<!-- known: ... -->` is malformed, or isn't on the line right before a ```temper fence")
        text = page.read_text()
        if len(re.findall(r"^[ \t]*(?:\*[ \t]?)?<!--\s*sample\b", text, re.M)) != sum(1 for *_, s in fences(text, page.name.endswith(".temper.md")) if s):
            wrong.append(f"{rel(page)}: a `<!-- sample: NAME -->` is malformed, or isn't right before a ```temper fence")
        wrong += check_translations(temper, page, counts)
        for line, marker, body, ids, value in found:
            where = f"{rel(page)}:{line}"
            for i in ids:
                if i not in entries:
                    wrong.append(f"{where}: known {i} isn't an entry in docs/inconsistencies.md")
            if ids and marker == "skip":
                wrong.append(f"{where}: known {' '.join(ids)}, but the block isn't checked")
            if marker == "skip":
                counts["skipped"] = counts.get("skipped", 0) + 1
                continue
            agrees, out = judge(temper, marker, body, value)
            if ids:
                tag = " ".join(ids)
                if agrees:
                    wrong.append(f"{where}: now as marked; fixed? remove `<!-- known: {tag} -->` and update docs/inconsistencies.md")
                else:
                    counts["known: not as marked"] = counts.get("known: not as marked", 0) + 1
                    for i in ids:
                        known_at.setdefault(i, []).append(where)
                    if args.verbose:
                        print(f"{where}: known {tag}")
                    continue
            key = f"{marker}: {'as marked' if agrees else 'not as marked'}"
            counts[key] = counts.get(key, 0) + 1
            if not agrees:
                errs = [ln.strip() for ln in out.splitlines() if "error" in ln.lower() or ABRUPT.match(ln)]
                first = out if out.startswith(("logs ", "warns: ")) else \
                    errs[0].replace(tmp_prefix(out), "") if errs else "runs cleanly"
                if marker != "none":
                    wrong.append(f"{where}: marked {marker}, but {first}")
                elif args.verbose:
                    print(f"{where}: unmarked, {first}")
    for w in wrong:
        print(w)
    for key in sorted(counts):
        print(f"{counts[key]:5} {key}")
    for i in sorted(known_at, key=lambda i: int(i[1:])):
        print(f"{len(known_at[i]):5} known {i}: {short(known_at[i])}")
    print(f"{len(wrong)} problem{'s' * (len(wrong) != 1)}" if wrong else "Every marked example builds as marked, or as known.")
    return 1 if wrong else 0


if __name__ == "__main__":
    sys.exit(main())
