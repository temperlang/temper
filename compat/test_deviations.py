# /// script
# requires-python = ">=3.11"
# ///
"""Tests deviations.py's classifiers on small made-up outputs, in the
grammar step's line format (compat/oracle/AstTree.java): that a
deviation excuses a difference only where it starts, not elsewhere in an
input with the deviation's features. Fast, with no Kotlin; CI's `lint`
job runs it.

    uv run compat/test_deviations.py
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from deviations import arrow_regions, classify, semicolon_reason, when_commas  # noqa: E402

# `f()\ng()`: Kotlin takes it; we report the missing `;` with an error node.
CALLS = ["N\t0\tBlock\t0\t7", "N\t1\tCall\t0\t3", "N\t1\tCall\t4\t7"]


def test_semicolon_reason() -> None:
    between = [*CALLS, "X\t1\t4\t5", "E\terror\tMissingSemicolon\t4\t5"]
    assert semicolon_reason(CALLS, between) == "missing-semicolon"
    # After an assignment, the error alone, with no error node.
    after = [*CALLS, "E\terror\tMissingSemicolon\t6\t7"]
    assert semicolon_reason(CALLS, after) == "assignment-semicolon"
    # Any other difference isn't excused.
    other = [*after, "E\terror\tMissingOperator\t1\t2"]
    assert semicolon_reason(CALLS, other) is None
    assert semicolon_reason(CALLS, CALLS) is None


def test_arrow_regions() -> None:
    lines = ["a;", "b;", "c -> d;", "e;", "f;", "return g, h;", "return i;", "j;", ""]
    text = "\n".join(lines)
    starts = [sum(len(line) + 1 for line in lines[:i]) for i in range(len(lines))]
    # From the line before each to the line after, for `->` and for a
    # `return` before a `,`, but not for one with no `,`.
    assert arrow_regions(text) == [(starts[1], starts[4]), (starts[4], starts[7])]


def test_when_commas_where_the_difference_starts() -> None:
    text = "f();\ng();\nh();\nwhen (x) { 0 -> a, 1 -> b };\n"
    arms = text.index("{")
    kotlin = ["N\t0\tBlock\t0\t46", f"X\t1\t{arms}\t{arms + 18}"]
    rust = ["N\t0\tBlock\t0\t46", f"V\t1\t{arms + 2}\t{arms + 3}\tInt32\t0"]
    assert when_commas(text, kotlin, rust)
    assert classify(text, False, kotlin, rust) == "when-commas"
    # A difference on the first line, far from the arrows, isn't excused.
    elsewhere = ["N\t0\tBlock\t0\t46", "N\t1\tCall\t0\t3", f"X\t1\t{arms}\t{arms + 18}"]
    kotlin_elsewhere = ["N\t0\tBlock\t0\t46", "V\t1\t0\t3\tInt32\t1", f"X\t1\t{arms}\t{arms + 18}"]
    assert not when_commas(text, kotlin_elsewhere, elsewhere)
    assert classify(text, False, kotlin_elsewhere, elsewhere) is None


def main() -> int:
    test_semicolon_reason()
    test_arrow_regions()
    test_when_commas_where_the_difference_starts()
    print("test_deviations.py: ok")
    return 0


if __name__ == "__main__":
    sys.exit(main())
