# /// script
# requires-python = ">=3.11"
# ///
"""Tests compat/check_doc_links.py on small git repositories.

    uv run compat/test_check_doc_links.py
"""

import subprocess
import sys
import tempfile
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent))
from check_doc_links import check, parse_page, parse_regions

PAGE = """\
# Syntax

## Strings

### <a id="string-escapes"></a>Escapes

A string's escapes are `\\n` and `\\t`.

### Interpolation

`${x}` interpolates.

<a id="holes"></a>

Holes nest.

<!-- docs:end holes -->

After holes.

## Numbers

Numbers.
"""

LEX = """\
fn lex() {}

// docs: if-change(docs/syntax.md#string-escapes)
fn escape() {
    // \\n and \\t
}
// docs: end

fn other() {}
"""

failures = []


def expect(name: str, got, want) -> None:
    if got != want:
        failures.append(f"{name}: got {got!r}, want {want!r}")


def git(root: Path, *args: str) -> None:
    subprocess.run(["git", "-c", "user.name=t", "-c", "user.email=t@example.com", *args],
                   cwd=root, check=True, capture_output=True)


def repo(tmp: str) -> Path:
    root = Path(tmp)
    (root / "docs").mkdir()
    (root / "crates/lex/src").mkdir(parents=True)
    (root / "docs/syntax.md").write_text(PAGE)
    (root / "crates/lex/src/lex.rs").write_text(LEX)
    git(root, "init", "-q", "-b", "main")
    git(root, "add", ".")
    git(root, "commit", "-q", "-m", "base")
    git(root, "switch", "-q", "-c", "change")
    return root


def edit(root: Path, path: str, old: str, new: str) -> None:
    f = root / path
    text = f.read_text()
    assert old in text, (path, old)
    f.write_text(text.replace(old, new, 1))


def commit(root: Path, message: str = "change") -> None:
    git(root, "commit", "-q", "-a", "-m", message)


def run(root: Path, base: str | None = "main") -> tuple[int, int, int]:
    problems, unreviewed, warnings = check(root, base)
    return len(problems), len(unreviewed), len(warnings)


# -- Parsing -----------------------------------------------------------

page = parse_page(PAGE, "p.md")
expect("heading section", (page.sections["string-escapes"].start, page.sections["string-escapes"].end), (5, 8))
expect("marked section", (page.sections["holes"].start, page.sections["holes"].end, page.sections["holes"].marked),
       (13, 17, True))
expect("clean page", page.problems, [])

unmarked = parse_page("## A\n\n<a id=\"x\"></a>\n\nx\n\n### B\n\nb\n\n## C\n", "p.md")
expect("standalone runs to the next heading at its heading's level", unmarked.sections["x"].end, 10)

expect("bad id", len(parse_page('## <a id="Bad_Id"></a>A\n', "p.md").problems), 1)
expect("duplicate id", len(parse_page('## <a id="a-b"></a>A\n\n## <a id="a-b"></a>B\n', "p.md").problems), 1)
expect("id clashing with a heading's", len(parse_page('## Escapes\n\n## <a id="escapes"></a>More\n', "p.md").problems), 1)
expect("no heading above, no end", len(parse_page('<a id="top"></a>\n\nText.\n', "p.md").problems), 1)
expect("no heading above, with end", parse_page('<a id="top"></a>\n\nText.\n\n<!-- docs:end top -->\n', "p.md").problems, [])
expect("stray end marker", len(parse_page("## A\n\n<!-- docs:end nope -->\n", "p.md").problems), 1)
expect("anchor in a fence isn't one", parse_page('```\n## <a id="Bad"></a>A\n```\n', "p.md").problems, [])
expect("a longer fence holds a shorter one",
       parse_page('````md\n```\n## <a id="Bad"></a>A\n```\n````\n', "p.md").problems, [])
expect("a fence's info string doesn't close it",
       parse_page('```\n```md\n## <a id="Bad"></a>A\n```\n', "p.md").problems, [])
big = "## <a id=\"big\"></a>Big\n" + "line\n\n" * 150
expect("large unmarked section warned of", len(parse_page(big, "p.md").warnings), 1)
expect("large marked section isn't", parse_page(big + "<!-- docs:end big -->\n", "p.md").warnings, [])

regions, problems, _ = parse_regions(LEX, "lex.rs")
expect("region", [(r.start, r.end, r.targets) for r in regions], [(3, 7, ["docs/syntax.md#string-escapes"])])
expect("unclosed region", len(parse_regions("// docs: if-change(docs/a.md#b)\nfn f() {}\n", "x.rs")[1]), 1)
expect("same page", parse_regions("// docs: if-change(docs/a.md#b, #c, docs/d.md#e, #f)\nx\n// docs: end\n", "x.rs")[0][0].targets,
       ["docs/a.md#b", "docs/a.md#c", "docs/d.md#e", "docs/d.md#f"])
expect("same page needs a page first", len(parse_regions("// docs: if-change(#b)\nx\n// docs: end\n", "x.rs")[1]), 2)
expect("end without if", len(parse_regions("// docs: end\n", "x.rs")[1]), 1)
expect("no sections", len(parse_regions("// docs: if-change()\nfn f() {}\n// docs: end\n", "x.rs")[1]), 1)
expect("old form", len(parse_regions("// docs: if-change\nfn f() {}\n// docs: then-change(docs/a.md#b)\n", "x.rs")[1]), 2)
expect("misindented end", len(parse_regions(
    "// docs: if-change(docs/a.md#b)\nfn f() {\n    g();\n    // docs: end\n}\n", "x.rs")[1]), 1)
expect("unbalanced region", len(parse_regions(
    "if a {\n    // docs: if-change(docs/a.md#b)\n    f();\n} else {\n    g();\n    // docs: end\n}\n", "x.rs")[1]), 1)
expect("brackets in strings and comments don't count", parse_regions(
    "// docs: if-change(docs/a.md#b)\nf(\"(\", '['); // {\n// docs: end\n", "x.rs")[1], [])
expect("whole arms are fine", parse_regions(
    "match x {\n    // docs: if-change(docs/a.md#b)\n    A => {\n        f()\n    }\n    B => g(),\n    // docs: end\n}\n",
    "x.rs")[1], [])
expect("nested if", len(parse_regions("// docs: if-change(docs/a.md#b)\n// docs: if-change(docs/a.md#b)\n// docs: end\n",
                                      "x.rs")[1]), 1)
CHAIN = "// docs: if-change(docs/a.md#b)\nf()\n// docs: next-if-change(docs/c.md#d, #e)\ng()\n// docs: end\n"
regions, problems, _ = parse_regions(CHAIN, "x.rs")
expect("next-if-change ends one region and starts another",
       [(r.start, r.end, r.targets) for r in regions], [(1, 3, ["docs/a.md#b"]), (3, 5, ["docs/c.md#d", "docs/c.md#e"])])
expect("a chain is fine", problems, [])
expect("next-if-change with no region open", len(parse_regions(
    "// docs: next-if-change(docs/a.md#b)\nf()\n// docs: end\n", "x.rs")[1]), 1)
expect("a chain still needs an end", len(parse_regions(CHAIN.replace("// docs: end\n", ""), "x.rs")[1]), 1)
expect("next-if-change after a region's end", len(parse_regions(
    "// docs: if-change(docs/a.md#b)\nf()\n// docs: end\n// docs: next-if-change(docs/a.md#c)\ng()\n// docs: end\n",
    "x.rs")[1]), 1)
expect("next-if-change names no section", len(parse_regions(
    "// docs: if-change(docs/a.md#b)\nf()\n// docs: next-if-change()\ng()\n// docs: end\n", "x.rs")[1]), 1)
expect("next-if-change's same page needs a page first", len(parse_regions(
    "// docs: if-change(docs/a.md#b)\nf()\n// docs: next-if-change(#c)\ng()\n// docs: end\n", "x.rs")[1]), 2)
expect("misindented next-if-change", len(parse_regions(
    "// docs: if-change(docs/a.md#b)\nfn f() {\n    g();\n    // docs: next-if-change(docs/a.md#c)\n}\n// docs: end\n",
    "x.rs")[1]), 2)
expect("unbalanced before next-if-change", len(parse_regions(
    "if a {\n    // docs: if-change(docs/a.md#b)\n    f();\n} else {\n    // docs: next-if-change(docs/a.md#c)\n"
    "    g();\n}\n// docs: end\n", "x.rs")[1]), 2)
_, _, warnings = parse_regions("// docs: if-change(docs/a.md#b)\n" + "x\n" * 200 + "// docs: end\n", "x.rs")
expect("large region warned of", len(warnings), 1)

# -- Whole tree --------------------------------------------------------

with tempfile.TemporaryDirectory() as tmp:
    root = repo(tmp)
    expect("clean tree", run(root, None), (0, 0, 0))
    edit(root, "crates/lex/src/lex.rs", "#string-escapes", "#escapes")
    expect("no such section", run(root, None), (1, 0, 0))
    edit(root, "crates/lex/src/lex.rs", "docs/syntax.md#escapes", "docs/nope.md#escapes")
    expect("no such page", run(root, None), (1, 0, 0))

# -- Changes -----------------------------------------------------------

with tempfile.TemporaryDirectory() as tmp:
    root = repo(tmp)
    edit(root, "crates/lex/src/lex.rs", "fn other() {}", "fn other() { 1 }")
    expect("change outside the region", run(root), (0, 0, 0))
    edit(root, "crates/lex/src/lex.rs", "// \\n and \\t", "// \\n, \\t, and \\r")
    expect("change in the region, uncommitted", run(root), (0, 1, 0))
    commit(root)
    expect("change in the region", run(root), (0, 1, 0))
    edit(root, "docs/syntax.md", "Holes nest.", "Holes nest deeply.")
    expect("docs touched elsewhere don't count", run(root), (0, 1, 0))
    edit(root, "docs/syntax.md", "`\\n` and `\\t`", "`\\n`, `\\t`, and `\\r`")
    expect("its section touched too", run(root), (0, 0, 0))

with tempfile.TemporaryDirectory() as tmp:
    root = repo(tmp)
    edit(root, "crates/lex/src/lex.rs", "    // \\n and \\t\n", "")
    commit(root)
    expect("deleting from a region counts", run(root), (0, 1, 0))
    git(root, "commit", "-q", "--allow-empty", "-m", "Note\n\nDocs-Unaffected: the comment was stale")
    expect("a waiver", run(root), (0, 0, 0))

with tempfile.TemporaryDirectory() as tmp:
    root = repo(tmp)
    edit(root, "crates/lex/src/lex.rs", "#string-escapes)", "#string-escapes, docs/syntax.md#holes)")
    edit(root, "docs/syntax.md", "`\\n` and `\\t`", "`\\n` and `\\t`, only")
    commit(root)
    expect("each named section must be touched", run(root), (0, 1, 0))
    edit(root, "docs/syntax.md", "Holes nest.", "Holes nest, too.")
    expect("both touched", run(root), (0, 0, 0))

with tempfile.TemporaryDirectory() as tmp:
    root = repo(tmp)
    edit(root, "docs/syntax.md", "Holes nest.", "Holes nest, too.")
    commit(root)
    expect("docs may change alone", run(root), (0, 0, 0))

with tempfile.TemporaryDirectory() as tmp:
    root = repo(tmp)
    (root / "crates/lex/src/lex.rs").unlink()
    commit(root)
    expect("deleting an annotated file counts", run(root), (0, 1, 0))

with tempfile.TemporaryDirectory() as tmp:
    root = repo(tmp)
    edit(root, "crates/lex/src/lex.rs",
         "// docs: if-change(docs/syntax.md#string-escapes)\nfn escape() {\n    // \\n and \\t\n}\n// docs: end\n\n",
         "")
    commit(root)
    expect("deleting a region with its markers counts", run(root), (0, 1, 0))
    edit(root, "docs/syntax.md", "A string's escapes are `\\n` and `\\t`.\n\n", "")
    expect("deleting its section's text too", run(root), (0, 0, 0))

with tempfile.TemporaryDirectory() as tmp:
    root = repo(tmp)
    git(root, "switch", "-q", "main")
    edit(root, "crates/lex/src/lex.rs", "// \\n and \\t", "// changed on main")
    commit(root)
    git(root, "switch", "-q", "change")
    expect("changes on the base since the merge base don't count", run(root), (0, 0, 0))

CHAINED = """\
fn lex() {}

// docs: if-change(docs/syntax.md#string-escapes)
fn escape() {
    // \\n and \\t
}
// docs: next-if-change(docs/syntax.md#holes)
fn holes() {
    // nest
}
// docs: end
"""

with tempfile.TemporaryDirectory() as tmp:
    root = repo(tmp)
    (root / "crates/lex/src/lex.rs").write_text(CHAINED)
    commit(root, "chain")
    git(root, "branch", "-f", "main")
    expect("chained tree", run(root, None), (0, 0, 0))
    edit(root, "crates/lex/src/lex.rs", "// nest", "// nest deeply")
    commit(root)
    problems, unreviewed, _ = check(root, "main")
    expect("a change in the second region flags only its section",
           [u.split("review ")[1].split(",")[0] for u in unreviewed], ["docs/syntax.md#holes"])
    edit(root, "docs/syntax.md", "Holes nest.", "Holes nest deeply.")
    expect("its section touched", run(root), (0, 0, 0))
    edit(root, "crates/lex/src/lex.rs", "// \\n and \\t", "// \\n, \\t, and \\r")
    commit(root)
    problems, unreviewed, _ = check(root, "main")
    expect("a change in the first region flags only its section",
           [u.split("review ")[1].split(",")[0] for u in unreviewed], ["docs/syntax.md#string-escapes"])
    git(root, "commit", "-q", "--allow-empty", "-m", "Note\n\nDocs-Unaffected: comments only")
    expect("a waiver covers chained regions", run(root), (0, 0, 0))

for f in failures:
    print(f)
print(f"{len(failures)} failures" if failures else "check_doc_links.py: all tests pass.")
sys.exit(1 if failures else 0)
