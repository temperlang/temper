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
from check_doc_links import check, parse_page, parse_regions, trailers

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
    escapes(2);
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
    problems, unreviewed, warnings, _ = check(root, base)
    return len(problems), len(unreviewed), len(warnings)


def waive(root: Path, *lines: str) -> None:
    """Commits nothing but trailers."""
    git(root, "commit", "-q", "--allow-empty", "-m", "Note\n\n" + "\n".join(lines))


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
expect("region", [(r.start, r.end, r.targets) for r in regions], [(3, 8, ["docs/syntax.md#string-escapes"])])
expect("unclosed region", len(parse_regions("// docs: if-change(docs/a.md#b)\nfn f() {}\n", "x.rs")[1]), 1)
expect("same page", parse_regions("// docs: if-change(docs/a.md#b, #c, docs/d.md#e, #f)\nx\n// docs: end\n", "x.rs")[0][0].targets,
       ["docs/a.md#b", "docs/a.md#c", "docs/d.md#e", "docs/d.md#f"])
expect("same page needs a page first", len(parse_regions("// docs: if-change(#b)\nx\n// docs: end\n", "x.rs")[1]), 2)
for bad in ("./docs/a.md#b", "docs/../docs/a.md#b", "docs//a.md#b", "/docs/a.md#b"):
    expect(f"{bad}, not from the root", len(parse_regions(f"// docs: if-change({bad}, #c)\nx\n// docs: end\n", "x.rs")[1]), 1)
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
expect("only \\n ends a line, as in git", [(r.start, r.end) for r in parse_regions(
    "f(\"\u2028\x85\x0c\");\r\n// docs: if-change(docs/a.md#b)\r\nx\r\n// docs: end\r\n", "x.rs")[0]], [(2, 4)])
expect("in docs too", parse_page("\u2028\n## <a id=\"x\"></a>X\n", "p.md").sections["x"].start, 2)
_, _, warnings = parse_regions("// docs: if-change(docs/a.md#b)\n" + "x\n" * 200 + "// docs: end\n", "x.rs")
expect("large region warned of", len(warnings), 1)

# -- Whole tree --------------------------------------------------------

with tempfile.TemporaryDirectory() as tmp:
    root = repo(tmp)
    expect("clean tree", run(root, None), (0, 0, 0))
    (root / "docs/README.md").write_text('# Docs\n\n## <a id="Bad"></a>A\n')
    expect("anchors at the top of docs/ are checked", run(root, None), (1, 0, 0))
    (root / "docs/README.md").unlink()
    edit(root, "crates/lex/src/lex.rs", "#string-escapes", "#escapes")
    expect("no such section", run(root, None), (1, 0, 0))
    edit(root, "crates/lex/src/lex.rs", "docs/syntax.md#escapes", "docs/nope.md#escapes")
    expect("no such page", run(root, None), (1, 0, 0))

# -- Changes -----------------------------------------------------------

with tempfile.TemporaryDirectory() as tmp:
    root = repo(tmp)
    edit(root, "crates/lex/src/lex.rs", "fn other() {}", "fn other() { 1 }")
    expect("change outside the region", run(root), (0, 0, 0))
    edit(root, "crates/lex/src/lex.rs", "escapes(2);", "escapes(3);")
    expect("change in the region, uncommitted", run(root), (0, 1, 0))
    commit(root)
    expect("change in the region", run(root), (0, 1, 0))
    edit(root, "docs/syntax.md", "Holes nest.", "Holes nest deeply.")
    expect("docs touched elsewhere don't count", run(root), (0, 1, 0))
    edit(root, "docs/syntax.md", "`\\n` and `\\t`", "`\\n`, `\\t`, and `\\r`")
    expect("its section touched too", run(root), (0, 0, 0))

with tempfile.TemporaryDirectory() as tmp:
    root = repo(tmp)
    edit(root, "crates/lex/src/lex.rs", "    escapes(2);\n", "")
    commit(root)
    expect("deleting from a region counts", run(root), (0, 1, 0))
    waive(root, "Docs-Unaffected: docs/syntax.md#string-escapes: the comment was stale")
    expect("a waiver", run(root), (0, 0, 0))

with tempfile.TemporaryDirectory() as tmp:
    root = repo(tmp)
    edit(root, "crates/lex/src/lex.rs", "#string-escapes)", "#string-escapes, docs/syntax.md#holes)")
    edit(root, "crates/lex/src/lex.rs", "escapes(2);", "escapes(3);")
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
         "// docs: if-change(docs/syntax.md#string-escapes)\nfn escape() {\n    // \\n and \\t\n    escapes(2);\n}\n"
         "// docs: end\n\n",
         "")
    commit(root)
    expect("deleting a region with its markers counts", run(root), (0, 1, 0))
    edit(root, "docs/syntax.md", "A string's escapes are `\\n` and `\\t`.\n\n", "")
    expect("deleting its section's text too", run(root), (0, 0, 0))

with tempfile.TemporaryDirectory() as tmp:
    root = repo(tmp)
    git(root, "switch", "-q", "main")
    edit(root, "crates/lex/src/lex.rs", "escapes(2);", "escapes(3);")
    commit(root)
    git(root, "switch", "-q", "change")
    expect("changes on the base since the merge base don't count", run(root), (0, 0, 0))

CHAINED = """\
fn lex() {}

// docs: if-change(docs/syntax.md#string-escapes)
fn escape() {
    // \\n and \\t
    escapes(2);
}
// docs: next-if-change(docs/syntax.md#holes)
fn holes() {
    // nest
    nest();
}
// docs: end
"""

with tempfile.TemporaryDirectory() as tmp:
    root = repo(tmp)
    (root / "crates/lex/src/lex.rs").write_text(CHAINED)
    commit(root, "chain")
    git(root, "branch", "-f", "main")
    expect("chained tree", run(root, None), (0, 0, 0))
    edit(root, "crates/lex/src/lex.rs", "nest();", "nest(2);")
    commit(root)
    problems, unreviewed, _, _ = check(root, "main")
    expect("a change in the second region flags only its section",
           [u.split("review ")[1].split(",")[0] for u in unreviewed], ["docs/syntax.md#holes"])
    edit(root, "docs/syntax.md", "Holes nest.", "Holes nest deeply.")
    expect("its section touched", run(root), (0, 0, 0))
    edit(root, "crates/lex/src/lex.rs", "escapes(2);", "escapes(3);")
    commit(root)
    problems, unreviewed, _, _ = check(root, "main")
    expect("a change in the first region flags only its section",
           [u.split("review ")[1].split(",")[0] for u in unreviewed], ["docs/syntax.md#string-escapes"])
    waive(root, "Docs-Unaffected: docs/syntax.md#string-escapes: renumbered")
    expect("a waiver covers the region that names its section", run(root), (0, 0, 0))

# -- Waivers -----------------------------------------------------------
# `Docs-Unaffected: path#id, #id: reason` in any commit since the merge
# base waives those sections for the whole range.


def chained(tmp: str) -> Path:
    """A repository whose branch changes both of CHAINED's regions, so
    both sections are flagged."""
    root = repo(tmp)
    (root / "crates/lex/src/lex.rs").write_text(CHAINED)
    commit(root, "chain")
    git(root, "branch", "-f", "main")
    edit(root, "crates/lex/src/lex.rs", "escapes(2);", "escapes(3);")
    edit(root, "crates/lex/src/lex.rs", "nest();", "nest(2);")
    commit(root)
    return root


def flagged(root: Path) -> list[str]:
    return check(root, "main")[3]


def problems(root: Path) -> list[str]:
    return check(root, "main")[0]


ESCAPES = "docs/syntax.md#string-escapes"
HOLES = "docs/syntax.md#holes"

with tempfile.TemporaryDirectory() as tmp:
    root = chained(tmp)
    expect("both flagged", flagged(root), [ESCAPES, HOLES])
    waive(root, f"Docs-Unaffected: {HOLES}: renamed a local")
    expect("a named waiver clears only its section", (run(root), flagged(root)), ((0, 1, 0), [ESCAPES]))

with tempfile.TemporaryDirectory() as tmp:
    root = chained(tmp)
    waive(root, f"Docs-Unaffected: {ESCAPES}, #holes: renamed a local")
    expect("sections sharing a reason, with the page's shorthand", run(root), (0, 0, 0))

with tempfile.TemporaryDirectory() as tmp:
    root = chained(tmp)
    waive(root, f"Docs-Unaffected: {ESCAPES}: renamed a local", f"Docs-Unaffected: {HOLES}: and another")
    expect("several trailer lines", run(root), (0, 0, 0))

with tempfile.TemporaryDirectory() as tmp:
    root = repo(tmp)
    (root / "crates/lex/src/lex.rs").write_text(CHAINED)
    commit(root, "chain")
    git(root, "branch", "-f", "main")
    edit(root, "crates/lex/src/lex.rs", "escapes(2);", "escapes(3);")
    git(root, "commit", "-q", "-a", "-m", f"first\n\nDocs-Unaffected: {HOLES}: renamed a local")
    edit(root, "crates/lex/src/lex.rs", "nest();", "nest(2);")
    git(root, "commit", "-q", "-a", "-m", f"second\n\nDocs-Unaffected: {ESCAPES}: renamed another")
    expect("waivers anywhere in the range cover changes anywhere in it", run(root), (0, 0, 0))
    edit(root, "docs/syntax.md", "Holes nest.", "Holes nest deeply.")
    commit(root, "docs after all")
    expect("a waiver of a section reviewed after all still passes", run(root), (0, 0, 0))

with tempfile.TemporaryDirectory() as tmp:
    root = chained(tmp)
    waive(root, "Docs-Unaffected: renamed a local")
    ps = problems(root)
    expect("the bare form is an error", (run(root), len(ps)), ((1, 2, 0), 1))
    expect("its error shows the named form", "Docs-Unaffected: docs/page.md#id" in ps[0], True)

with tempfile.TemporaryDirectory() as tmp:
    root = chained(tmp)
    # Git trims a trailer's value, so trailing spaces are no reason either.
    git(root, "commit", "-q", "--allow-empty", "--cleanup=verbatim", "-m",
        f"Note\n\nDocs-Unaffected: {ESCAPES}:\nDocs-Unaffected: {HOLES}\nDocs-Unaffected: {ESCAPES}, #holes: \t \n")
    ps = problems(root)
    expect("a reason is required", (run(root), sum("needs a reason" in p for p in ps)), ((3, 2, 0), 3))

for placeholder in ("<reason>", "<Reason>", "< REASON >"):
    with tempfile.TemporaryDirectory() as tmp:
        root = chained(tmp)
        waive(root, f"Docs-Unaffected: {ESCAPES}, #holes: {placeholder}")
        expect(f"the placeholder {placeholder} is no reason", run(root), (1, 2, 0))

with tempfile.TemporaryDirectory() as tmp:
    root = chained(tmp)
    waive(root, f"Docs-Unaffected: {ESCAPES}, #holes: per review: see https://example.com/a?b=c#d")
    expect("a reason with colons and a URL", run(root), (0, 0, 0))

with tempfile.TemporaryDirectory() as tmp:
    root = chained(tmp)
    waive(root, f"docs-unaffected: {ESCAPES}, #holes: renamed")
    expect("the key's case doesn't matter, as in git", run(root), (0, 0, 0))

with tempfile.TemporaryDirectory() as tmp:
    root = chained(tmp)
    git(root, "commit", "-q", "--allow-empty", "-m", f"Note\n\nDocs-Unaffected: {ESCAPES}, #holes: renamed\n\nMore.")
    expect("only the final trailer block counts", run(root), (0, 2, 0))

with tempfile.TemporaryDirectory() as tmp:
    root = chained(tmp)
    git(root, "commit", "-q", "--allow-empty", "-m",
        f"Note\n\nTo waive, write:\nDocs-Unaffected: docs/page.md#id: <reason>\n\nDocs-Unaffected: {ESCAPES}, #holes: renamed")
    expect("a quoted form in the body doesn't count", run(root), (0, 0, 0))

for bad in (f"./{ESCAPES}", "docs/../docs/syntax.md#holes", "docs//syntax.md#holes"):
    with tempfile.TemporaryDirectory() as tmp:
        root = chained(tmp)
        waive(root, f"Docs-Unaffected: {bad}: renamed")
        expect(f"waiving {bad}, not from the root", run(root), (1, 2, 0))

with tempfile.TemporaryDirectory() as tmp:
    root = chained(tmp)
    waive(root, "Docs-Unaffected: #holes: renamed a local")
    expect("shorthand needs a page first", run(root), (1, 2, 0))

with tempfile.TemporaryDirectory() as tmp:
    root = chained(tmp)
    waive(root, f"Docs-Unaffected: {HOLES}, #nope: renamed", "Docs-Unaffected: docs/nope.md#holes: renamed")
    expect("waiving a section that doesn't exist", run(root), (2, 1, 0))

with tempfile.TemporaryDirectory() as tmp:
    root = repo(tmp)
    (root / "crates/lex/src/lex.rs").write_text(CHAINED)
    commit(root, "chain")
    git(root, "branch", "-f", "main")
    edit(root, "crates/lex/src/lex.rs", "escapes(2);", "escapes(3);")
    commit(root)
    waive(root, f"Docs-Unaffected: {ESCAPES}, #holes: renamed")
    expect("waiving a section no changed region names is harmless", run(root), (0, 0, 0))

with tempfile.TemporaryDirectory() as tmp:
    root = repo(tmp)
    waive(root, f"Docs-Unaffected: {ESCAPES}: renamed")
    expect("a waiver with no code changed", run(root), (0, 0, 0))

with tempfile.TemporaryDirectory() as tmp:
    root = chained(tmp)
    git(root, "commit", "-q", "--allow-empty", "-m", f"Note\n\nDocs-Unaffected: {ESCAPES}, #holes: renamed")
    (root / "crates/lex/src/lex.rs").write_text(CHAINED)
    commit(root, "revert")
    expect("a waiver, then a revert", run(root), (0, 0, 0))
    expect("waivers aren't checked without a base", run(root, None), (0, 0, 0))

expect("suggested trailers, grouped per page", trailers([ESCAPES, "docs/b.md#x", HOLES, "docs/b.md#y"]),
       [f"Docs-Unaffected: {ESCAPES}, #holes: <reason>", "Docs-Unaffected: docs/b.md#x, #y: <reason>"])
expect("no suggestions", trailers([]), [])

# -- What counts as a change -------------------------------------------
# Only code counts: changes in whitespace alone, blank lines, and whole-line
# `//` comments (markers included) don't.


def unreviewed(change, before=None) -> int:
    """How many unreviewed changes one edit of LEX makes, after another on
    main."""
    with tempfile.TemporaryDirectory() as tmp:
        root = repo(tmp)
        if before:
            before(root)
            commit(root, "before")
            git(root, "branch", "-f", "main")
        change(root)
        commit(root)
        return run(root)[1]


def lex(old: str, new: str):
    return lambda root: edit(root, "crates/lex/src/lex.rs", old, new)


expect("re-indenting", unreviewed(lex("fn escape() {\n    // \\n and \\t\n    escapes(2);\n}",
                                      "fn escape() {\n        // \\n and \\t\n\tescapes(2);\n}")), 0)
expect("adding a blank line", unreviewed(lex("    escapes(2);\n", "\n    escapes(2);\n\n")), 0)
expect("removing a blank line", unreviewed(lex("\\t\n\n", "\\t\n"), lex("    escapes(2);\n", "\n    escapes(2);\n")), 0)
expect("trailing whitespace", unreviewed(lex("escapes(2);", "escapes(2);  ")), 0)
expect("whitespace within a line counts", unreviewed(lex("escapes(2);", "escapes( 2 );")), 1)
expect("re-indenting with a change within a line counts",
       unreviewed(lex("    escapes(2);\n", "        escapes( 2);\n")), 1)
expect("adding a comment", unreviewed(lex("    escapes(2);\n", "    // Two of them.\n    escapes(2);\n")), 0)
expect("editing a comment", unreviewed(lex("// \\n and \\t", "// \\n, \\t, and \\r")), 0)
expect("removing a comment", unreviewed(lex("    // \\n and \\t\n", "")), 0)
expect("a trailing comment counts", unreviewed(lex("escapes(2);", "escapes(2); // two")), 1)
expect("a block comment counts", unreviewed(lex("    escapes(2);\n", "    /* two */\n    escapes(2);\n")), 1)
expect("code counts", unreviewed(lex("escapes(2);", "escapes(3);")), 1)
expect("code and whitespace count", unreviewed(lex("    escapes(2);\n", "        escapes(2) + 1;\n")), 1)

with tempfile.TemporaryDirectory() as tmp:
    root = repo(tmp)
    edit(root, "crates/lex/src/lex.rs", "escapes(2);", 'escapes("a b");')
    commit(root, "string")
    git(root, "branch", "-f", "main")
    edit(root, "crates/lex/src/lex.rs", '"a b"', '"ab"')
    commit(root)
    expect("whitespace in a string counts", run(root), (0, 1, 0))
expect("moving markers", unreviewed(lex("// docs: end\n\nfn other() {}\n", "\nfn other() {}\n// docs: end\n")), 0)
expect("retargeting a region", unreviewed(lex("#string-escapes)", "#string-escapes, #holes)")), 0)
expect("adding a region around code", unreviewed(lex("fn other() {}\n",
                                                     "// docs: if-change(docs/syntax.md#holes)\nfn other() {}\n"
                                                     "// docs: end\n")), 0)
expect("splitting a region with next-if-change", unreviewed(lex(
    "    escapes(2);\n", "    // docs: next-if-change(docs/syntax.md#holes)\n    escapes(2);\n")), 0)

with tempfile.TemporaryDirectory() as tmp:
    root = repo(tmp)
    (root / "crates/lex/src/lex.rs").write_text(CHAINED)
    commit(root, "chain")
    git(root, "branch", "-f", "main")
    edit(root, "crates/lex/src/lex.rs", "// docs: next-if-change(docs/syntax.md#holes)",
         "// docs: end\n// docs: if-change(docs/syntax.md#holes)")
    commit(root)
    expect("unchaining regions", run(root), (0, 0, 0))
    edit(root, "crates/lex/src/lex.rs", "// docs: if-change(docs/syntax.md#holes)",
         "// docs: if-change(docs/syntax.md#nope)")
    expect("retargeting still checks the section exists", run(root), (1, 0, 0))

MORE = lex("    escapes(2);\n", "    escapes(2);\n    more(1);\n")
expect("reordering counts", unreviewed(lex("    escapes(2);\n    more(1);\n", "    more(1);\n    escapes(2);\n"), MORE), 1)
expect("reordering and re-indenting counts",
       unreviewed(lex("    escapes(2);\n    more(1);\n", "  more(1);\n  escapes(2);\n"), MORE), 1)
expect("/// and //! doc comments are comments",
       unreviewed(lex("    escapes(2);\n", "    /// Two.\n    //! Inner.\n    escapes(2);\n")), 0)
expect("a removed `-- ` line and an added `++ ` one aren't diff headers",
       unreviewed(lex("    -- x\n", "    ++ y\n"), lex("    escapes(2);\n", "    escapes(2);\n    -- x\n")), 1)
# A known gap: inside a multi-line string, as of Temper embedded in a raw
# string, a whole line starting with `//` is taken for a comment.
expect("a `//` line in a multi-line string is taken for a comment", unreviewed(
    lex("// keep", "// changed"), lex("    escapes(2);\n", '    escapes(2);\n    let s = r#"\n// keep\n"#;\n')), 0)

with tempfile.TemporaryDirectory() as tmp:
    root = repo(tmp)
    git(root, "mv", "crates/lex/src/lex.rs", "crates/lex/src/lexer.rs")
    commit(root)
    expect("moving a file flags its regions at both paths", run(root), (0, 2, 0))

with tempfile.TemporaryDirectory() as tmp:
    root = repo(tmp)
    (root / "crates/lex/src/lex.rs").write_text(CHAINED)
    commit(root, "chain")
    git(root, "branch", "-f", "main")
    edit(root, "crates/lex/src/lex.rs", "// docs: next-if-change(docs/syntax.md#holes)\nfn holes() {\n    // nest\n"
         "    nest();\n}\n", "")
    commit(root)
    expect("deleting a whole chained region flags it", flagged(root), [HOLES])

with tempfile.TemporaryDirectory() as tmp:
    root = repo(tmp)
    lex_rs = root / "crates/lex/src/lex.rs"
    lex_rs.write_bytes(LEX.replace("\n", "\r\n").encode())
    commit(root, "crlf")
    git(root, "branch", "-f", "main")
    lex_rs.write_bytes(lex_rs.read_bytes().replace(b"    escapes(2);", b"\tescapes(2);"))
    commit(root)
    expect("CRLF, re-indented", run(root), (0, 0, 0))
    lex_rs.write_bytes(lex_rs.read_bytes().replace(b"escapes(2);", b"escapes(3);"))
    commit(root)
    expect("CRLF, changed", run(root), (0, 1, 0))

SEPARATORS = lex("fn lex() {}", "fn lex() { \"x\u2028y\u2029z\" }")
expect("U+2028 and U+2029 above a region, change after it",
       unreviewed(lex("fn other() {}", "fn other() { 1 }"), SEPARATORS), 0)
expect("U+2028 and U+2029 above a region, change at its start",
       unreviewed(lex("fn escape() {", "fn escape(x: u8) {"), SEPARATORS), 1)

with tempfile.TemporaryDirectory() as tmp:
    root = repo(tmp)
    git(root, "config", "diff.noprefix", "true")
    edit(root, "crates/lex/src/lex.rs", "escapes(2);", "escapes(3);")
    commit(root)
    expect("diff.noprefix doesn't hide changes", run(root), (0, 1, 0))

with tempfile.TemporaryDirectory() as tmp:
    root = repo(tmp)
    (root / "lib/core").mkdir(parents=True)
    (root / "lib/core/x.temper").write_text("// docs: if-change(docs/syntax.md#holes)\nlet x = 1;\n// docs: end\n")
    git(root, "add", ".")
    commit(root, "temper")
    git(root, "branch", "-f", "main")
    edit(root, "lib/core/x.temper", "let x", "/** One. */\nlet x")
    commit(root)
    expect("a Temper /** */ doc comment counts", run(root), (0, 1, 0))

with tempfile.TemporaryDirectory() as tmp:
    root = repo(tmp)
    (root / "lib/core").mkdir(parents=True)
    (root / "lib/core/x.temper.md").write_text(
        "# X\n\n    // docs: if-change(docs/syntax.md#holes)\n    let x = 1;\n\nProse.\n\n    // docs: end\n")
    git(root, "add", ".")
    commit(root, "literate")
    git(root, "branch", "-f", "main")
    edit(root, "lib/core/x.temper.md", "Prose.", "More prose.")
    commit(root)
    expect("prose in a literate region still counts", run(root), (0, 1, 0))

for f in failures:
    print(f)
print(f"{len(failures)} failures" if failures else "check_doc_links.py: all tests pass.")
sys.exit(1 if failures else 0)
