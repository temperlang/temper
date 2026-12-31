#!/usr/bin/env python3
# /// script
# requires-python = ">=3.11"
# ///
"""Compare two `temper` binaries' size and speed on the same machine.

    python3 measure.py --base BIN --head BIN [--base-name NAME] [--head-name NAME]
        [--title TEXT] [--base-src DIR] [--head-src DIR] [--main-ref REF]
        [--lib NAME=DIR]... [--repo-lib NAME=OWNER/REPO]... [--test-lib NAME]
        [--repeats N] [--timeout S]

Stdlib only, so it runs on a bare runner's python3 (3.11 or later).

Measured, alternating base and head (base first on odd runs, head first on
even ones) so drift on the machine falls on both alike:

- the binary's size;
- `temper build` (every backend, `BACKENDS`) of `std`, a generated one-file library
  that uses std/json, which makes temper build and emit all of std and
  temper-core, and of each `--lib` or `--repo-lib` work root: wall time, CPU
  time (user + system), and peak RSS, each the median of `--repeats` runs
  with the range; and, per backend, the size of the generated code (from the
  first run; the output is expected to be the same each run): for `std`, its
  `std/`; for a library, all its libraries but `std/` (already counted by
  std's rows), split into rows for what ships (`code`), its tests (`tests`,
  by `is_test_file`, plus whole test libraries, by `test_libraries`), and
  source maps (`*.map`, which follow the code they map, so apart from
  both: `maps` for the code's, `test maps` for the tests'); a tests or
  maps row only where either side has some;
- per backend, the size of the core runtime, which temper copies into each
  output as `temper-core/` (the same for every workload, so reported once,
  from the first; a backend without one gets a note, not a row);
- `temper test -b py` of `--test-lib`, wall time, on a fresh copy each run.

Each build or test runs once with each binary first; a workload that fails
with either is skipped, with the reason under the table. Every run writes a
fresh output directory, so nothing is incremental.

A `--lib` is one directory for both binaries. A `--repo-lib` is cloned from
GitHub at the ref its entry (by name) in `.github/nightly-libraries.json`
pins, read from each side's checkout (`--base-src`, `--head-src`), as
Temper's nightly libraries job does, so a branch whose language changes need
a library's migration branch builds that branch; where a side has no such
file or entry (older commits), at the repository's default branch, noted.
When the two sides pin different commits, both build the head's, so the
rows compare compilers on the same source; only if the base can't build it
does each build its own pin, and the notes say the rows then compare
different sources too.

Peak RSS comes from `wait4`, which on Linux also counts the image the child
had before `exec` (a sliver of this Python process), so it has a floor of
a few MiB; fine for comparing two binaries.

Base is normally the head's merge-base with what it would merge into, so
the deltas are the head's own; if the base has commits the head lacks, the
summary warns that the deltas count those too, reversed. `--main-ref` (a
ref in the head checkout, as origin/main) only adds, for information, how
far behind main the head is.

Prints a Markdown table (metric, base, head, delta) and appends it to
$GITHUB_STEP_SUMMARY when that is set.
"""

import argparse
import json
import os
import re
import shutil
import statistics
import subprocess
import sys
import tempfile
import time
from collections.abc import Callable
from dataclasses import dataclass, field
from pathlib import Path, PurePosixPath

STD_CONFIG = """\
# Std user

    export let name = "std-user";
    export let version = "0.0.0";
"""

# Using anything from std makes temper build and emit all of it.
STD_USES = """\
# Uses std

    let { JsonTextProducer } = import("std/json");

    export let f(): String {
      let p = new JsonTextProducer();
      p.stringValue("hi");
      p.toJsonString() orelse ""
    }
"""


@dataclass
class Run:
    ok: bool
    wall: float
    cpu: float
    rss: int  # bytes
    log: str


@dataclass
class Row:
    metric: str
    base: list[float]
    head: list[float]
    unit: str  # "B" or "s"


@dataclass
class Report:
    rows: list[Row] = field(default_factory=list)
    notes: list[str] = field(default_factory=list)
    runtimes: set[str] = field(default_factory=set)  # backends whose runtime has a row


# The directory, within each backend's output, holding the core runtime that
# temper copies in beside the generated libraries (`write_runtime` in
# temper-driver); every other directory there is one generated library.
RUNTIME = "temper-core"



# Every backend, not `temper build`'s defaults, which leave out C++.
BACKENDS = ["cpp", "csharp", "java", "js", "lua", "py", "rust"]


def backend_args() -> list[str]:
    """`-b` for each of `BACKENDS`."""
    return [arg for b in BACKENDS for arg in ("-b", b)]

def run(cmd: list[str], cwd: Path, timeout: float) -> Run:
    """Run cmd, returning its wall time, CPU time, and peak RSS from wait4."""
    start = time.perf_counter()
    with tempfile.TemporaryFile() as out:
        proc = subprocess.Popen(cmd, cwd=cwd, stdout=out, stderr=subprocess.STDOUT, stdin=subprocess.DEVNULL)
        deadline = start + timeout
        while True:
            pid, status, usage = os.wait4(proc.pid, os.WNOHANG)
            if pid:
                break
            if time.perf_counter() > deadline:
                proc.kill()
                pid, status, usage = os.wait4(proc.pid, 0)
                status = -1
                break
            time.sleep(0.01)
        wall = time.perf_counter() - start
        proc.returncode = 0  # Reaped here; keeps Popen from waiting again.
        out.seek(0)
        log = out.read().decode(errors="replace")
    ok = status == 0
    if status == -1:
        log += f"\n(timed out after {timeout:.0f} s)"
    return Run(ok, wall, usage.ru_utime + usage.ru_stime, usage.ru_maxrss * 1024, log)


def tree_size(path: Path) -> int:
    return sum(p.stat().st_size for p in path.rglob("*") if p.is_file() and not p.is_symlink())


def libraries(backend_dir: Path) -> list[Path]:
    """The generated libraries' directories in a backend's output, if any."""
    if not backend_dir.is_dir():
        return []
    return [p for p in backend_dir.iterdir() if p.is_dir() and p.name != RUNTIME]


# Directories whose libraries are tests, in a work root, and tests' output
# directories, in a library's output.
TEST_DIRS = {"test", "tests"}
# What a library's output is sized as, each its own row.
KINDS = ("code", "tests", "maps", "test maps")


def is_test_file(rel: PurePosixPath) -> bool:
    """Whether a file of a library's output, by its path in the library's
    directory, is its tests' code, as the backends lay them out: a top
    `test/` or `tests/` (JS, Python, Lua, C#), Maven's `src/test/` (Java),
    or a top `test.*`, C++'s test program. Rust's tests are `#[cfg(test)]`
    items in `src/`, so they count as code (said in the README; any other
    backend whose output has no tests by this rule gets a note), as do C++'s test
    functions, which its modules' `.cpp`s define under `TEMPER_TESTS`
    (C++ isn't a default backend, so it has no rows here).
    """
    parts = rel.parts
    return (
        parts[0] in TEST_DIRS
        or parts[:2] == ("src", "test")
        or (len(parts) == 1 and rel.stem == "test")
    )


def test_libraries(root: Path) -> set[str]:
    """The libraries under root that are only tests: those whose
    config.temper.md is under a `test/` or `tests/` directory, as Kelpto's
    tests/commonmark (unpublished, with test data of its own), by the name
    the config exports (else its directory's).
    """
    names = set()
    for config in root.rglob("config.temper.md"):
        if TEST_DIRS & set(config.relative_to(root).parts[:-1]):
            m = re.search(r'\blet\s+name\s*=\s*"([^"]+)"', config.read_text(errors="replace"))
            names.add(m[1] if m else config.parent.name)
    return names


def split_sizes(lib: Path, tests_only: bool) -> dict[str, int]:
    """A library output's size as shipped code, tests, and the source maps
    of each."""
    sizes = dict.fromkeys(KINDS, 0)
    for p in lib.rglob("*"):
        if p.is_file() and not p.is_symlink():
            rel = PurePosixPath(p.relative_to(lib).as_posix())
            test = tests_only or is_test_file(rel)
            kind = ("test maps" if test else "maps") if p.suffix == ".map" else "tests" if test else "code"
            sizes[kind] += p.stat().st_size
    return sizes


def tail(log: str, lines: int = 3) -> str:
    kept = [line for line in log.strip().splitlines() if line.strip()][-lines:]
    return " / ".join(kept) or "(no output)"


def short(ref: str) -> str:
    return ref[:10] if len(ref) == 40 and all(c in "0123456789abcdef" for c in ref) else ref


@dataclass
class Source:
    """A library checkout: where it came from, and any note on why."""

    repository: str
    ref: str  # as pinned, or "HEAD" for the default branch
    root: Path
    sha: str
    note: str | None = None

    def describe(self) -> str:
        ref = "its default branch" if self.ref == "HEAD" else f"`{short(self.ref)}`"
        return f"{self.repository} at {ref} (`{self.sha[:10]}`)"


PINS = Path(".github/nightly-libraries.json")
# Where --repo-lib repositories come from: public ones, so no token.
GITHUB = "https://github.com"


def pinned(src: Path, name: str, repository: str) -> tuple[str, str, str | None]:
    """The repository and ref src's nightly-libraries.json pins for name.

    Falls back to repository's default branch ("HEAD"), with a note, when the
    file or its entry is missing.
    """
    path = src / PINS
    if not path.is_file():
        return repository, "HEAD", f"no `{PINS}`"
    for entry in json.loads(path.read_text()):
        if entry.get("name") == name:
            return entry["repository"], entry.get("ref") or "HEAD", None
    return repository, "HEAD", f"`{PINS}` doesn't list `{name}`"


def clone(repository: str, ref: str, dest: Path) -> str:
    """Fetch repository at ref (a branch, tag, or commit) into dest; its commit."""
    def git_in(*args: str) -> str:
        return subprocess.run(["git", "-C", str(dest), *args], check=True, capture_output=True, text=True).stdout.strip()

    dest.mkdir(parents=True)
    git_in("init", "--quiet")
    git_in("fetch", "--quiet", "--depth", "1", f"{GITHUB}/{repository}", ref)
    git_in("checkout", "--quiet", "--detach", "FETCH_HEAD")
    return git_in("rev-parse", "HEAD")


def checkout_lib(name: str, repository: str, srcs: dict[str, Path], work: Path) -> dict[str, Source]:
    """Each side's checkout of library name, cloning each distinct pin once."""
    clones: dict[tuple[str, str], tuple[Path, str]] = {}
    sources = {}
    for side, src in srcs.items():
        repo, ref, why = pinned(src, name, repository)
        if (repo, ref) not in clones:
            dest = work / f"lib-{name}-{len(clones)}"
            clones[repo, ref] = dest, clone(repo, ref, dest)
        root, sha = clones[repo, ref]
        note = f"{why} in {side}, so {name} is at its default branch" if why else None
        sources[side] = Source(repo, ref, root, sha, note)
    return sources


def orders(repeats: int) -> list[tuple[str, str]]:
    return [("base", "head") if i % 2 == 0 else ("head", "base") for i in range(repeats)]


def measure_build(
    report: Report,
    name: str,
    roots: dict[str, Path],
    bins: dict[str, Path],
    work: Path,
    repeats: int,
    timeout: float,
    code: Callable[[str], bool],
) -> tuple[str, str] | None:
    """Time `temper build` of each side's work root, and size its output.

    Sizes, per backend, the libraries for which `code` is true (as code,
    tests, and maps), and the core runtime, unless an earlier workload
    already did. Adds no rows and returns the side that failed and why if a
    build fails.
    """
    runs: dict[str, list[Run]] = {"base": [], "head": []}
    outputs: dict[str, Path] = {}
    for i, order in enumerate(orders(repeats)):
        for side in order:
            out = work / f"out-{name}-{side}-{i}"
            shutil.rmtree(out, ignore_errors=True)
            root = roots[side]
            args = ["build", "-w", str(root), "-o", str(out), *backend_args()]
            r = run([str(bins[side]), *args], root, timeout)
            if not r.ok:
                for o in outputs.values():
                    shutil.rmtree(o, ignore_errors=True)
                return side, tail(r.log)
            runs[side].append(r)
            if i == 0:
                outputs[side] = out
            else:
                shutil.rmtree(out, ignore_errors=True)
        if i == 0:
            print(f"  {name}: builds with both", file=sys.stderr)
    add_run_rows(report, f"{name}: build", runs)
    backends = sorted({p.name for side in outputs.values() for p in side.iterdir() if p.is_dir()})
    tests_only = {s: test_libraries(roots[s]) for s in outputs}
    found = set()  # backends where is_test_file found tests in a library's own output
    for backend in backends:
        sizes = {s: dict.fromkeys(KINDS, 0) for s in outputs}
        for s, o in outputs.items():
            for lib in libraries(o / backend):
                if code(lib.name):
                    lib_sizes = split_sizes(lib, lib.name in tests_only[s])
                    if lib_sizes["tests"] and lib.name not in tests_only[s]:
                        found.add(backend)
                    for kind, size in lib_sizes.items():
                        sizes[s][kind] += size
        for kind in KINDS:
            b, h = [float(sizes["base"][kind])], [float(sizes["head"][kind])]
            if kind == "code" or b[0] or h[0]:
                report.rows.append(Row(f"{name}: {backend} {kind}", b, h, "B"))
    # A backend with no test files where others have some lays its tests out
    # some other way (or is_test_file is stale): say so. std has none at all.
    # Rust always does (`#[cfg(test)]` items in `src/`), as the README says,
    # so it needs no note in every section.
    if found:
        for backend in sorted(set(backends) - found - {"rust"}):
            report.notes.append(
                f"`{name}`: no test files found in its libraries' {backend} output, so their tests there count"
                f" in its {backend} code row."
            )
    for backend in backends:
        if backend in report.runtimes:
            continue
        missing = [s for s, o in outputs.items() if (o / backend).is_dir() and not (o / backend / RUNTIME).is_dir()]
        if missing:
            report.notes.append(
                f"`{name}`: the {backend} output of {' and '.join(missing)} has no `{RUNTIME}/`,"
                " so its core runtime is unknown (not counted in any row)."
            )
            continue
        sizes = {s: [float(tree_size(o / backend / RUNTIME))] if (o / backend).is_dir() else [0.0] for s, o in outputs.items()}
        report.rows.append(Row(f"core runtime: {backend}", sizes["base"], sizes["head"], "B"))
        report.runtimes.add(backend)
    for out in outputs.values():
        shutil.rmtree(out, ignore_errors=True)
    return None


def skip_note(name: str, failure: tuple[str, str]) -> str:
    side, why = failure
    return f"`{name}` skipped: `temper build` failed with {side}: {why}"


def measure_lib(
    report: Report,
    name: str,
    sources: dict[str, Source],
    bins: dict[str, Path],
    work: Path,
    repeats: int,
    timeout: float,
) -> dict[str, Path] | None:
    """Measure a --repo-lib's build; the roots measured, or None if skipped.

    Both sides build the head's pin if they can, else each its own.
    """
    base, head = sources["base"], sources["head"]
    report.notes += [s.note for s in (base, head) if s.note]
    code: Callable[[str], bool] = lambda lib: lib != "std"
    same = {"base": head.root, "head": head.root}
    if base.sha == head.sha:
        failure = measure_build(report, name, same, bins, work, repeats, timeout, code)
        report.notes.append(f"`{name}`: {head.describe()} for both." if not failure else skip_note(name, failure))
        return None if failure else same
    failure = measure_build(report, name, same, bins, work, repeats, timeout, code)
    if not failure:
        report.notes.append(
            f"`{name}`: both built the head's pin, {head.describe()}; the base's own pin is {base.describe()}."
        )
        return same
    if failure[0] == "head":
        report.notes.append(skip_note(name, failure))
        return None
    own = {"base": base.root, "head": head.root}
    failure2 = measure_build(report, name, own, bins, work, repeats, timeout, code)
    if failure2:
        report.notes.append(skip_note(name, failure2))
        return None
    report.notes.append(
        f"**`{name}`: different sources.** The base can't build the head's pin ({failure[1]}), so each built its own:"
        f" base {base.describe()}, head {head.describe()}. Its rows compare those sources as well as the compilers."
    )
    return own


def measure_test(
    report: Report, name: str, roots: dict[str, Path], bins: dict[str, Path], work: Path, repeats: int, timeout: float
) -> None:
    """Time `temper test -b py` on a fresh copy of each side's work root each run."""
    runs: dict[str, list[Run]] = {"base": [], "head": []}
    for i, order in enumerate(orders(repeats)):
        for side in order:
            copy = work / f"test-{name}-{side}-{i}"
            shutil.copytree(roots[side], copy, ignore=shutil.ignore_patterns(".git", "temper.out"))
            r = run([str(bins[side]), "test", "-b", "py"], copy, timeout)
            shutil.rmtree(copy, ignore_errors=True)
            if not r.ok:
                report.notes.append(f"`{name}` tests skipped: `temper test -b py` failed with {side}: {tail(r.log)}")
                return
            runs[side].append(r)
    report.rows.append(Row(f"{name}: `test -b py` wall", [r.wall for r in runs["base"]], [r.wall for r in runs["head"]], "s"))


def add_run_rows(report: Report, label: str, runs: dict[str, list[Run]]) -> None:
    b, h = runs["base"], runs["head"]
    report.rows.append(Row(f"{label} wall", [r.wall for r in b], [r.wall for r in h], "s"))
    report.rows.append(Row(f"{label} CPU", [r.cpu for r in b], [r.cpu for r in h], "s"))
    report.rows.append(Row(f"{label} peak RSS", [r.rss for r in b], [r.rss for r in h], "B"))


def scale_for(value: float, unit: str) -> tuple[float, str]:
    if unit == "B":
        for name, scale in (("MiB", 1 << 20), ("KiB", 1 << 10)):
            if value >= scale:
                return scale, name
    return 1, unit


def fmt(values: list[float], unit: str) -> str:
    """The median, and the range if the values differ, in the median's unit."""
    med = statistics.median(values)
    scale, name = scale_for(med, unit)
    digits = 0 if scale == 1 and unit == "B" else 2
    text = f"{med / scale:.{digits}f} {name}"
    lo, hi = min(values), max(values)
    lo_text, hi_text = f"{lo / scale:.{digits}f}", f"{hi / scale:.{digits}f}"
    if lo_text != hi_text:
        text += f" ({lo_text}–{hi_text})"
    return text


def delta(base: list[float], head: list[float]) -> str:
    b, h = statistics.median(base), statistics.median(head)
    if b == h:
        return "0"
    if b == 0:
        return "new"
    return f"{(h - b) / b * 100:+.1f}%"


def git(src: Path | None, *args: str) -> str | None:
    if src is None:
        return None
    r = subprocess.run(["git", "-C", str(src), *args], capture_output=True, text=True)
    return r.stdout.strip() if r.returncode == 0 else None


def markdown(report: Report, args: argparse.Namespace) -> str:
    base_sha = git(args.base_src, "rev-parse", "HEAD")
    head_sha = git(args.head_src, "rev-parse", "HEAD")
    lines = [f"### {args.title or f'`{args.head_name}` against `{args.base_name}`'}", ""]
    shas = []
    if base_sha:
        shas.append(f"{args.base_name} `{base_sha[:10]}`")
    if head_sha:
        shas.append(f"{args.head_name} `{head_sha[:10]}`")
    if shas:
        lines.append(", ".join(shas) + ".")
    if base_sha and head_sha:
        behind = git(args.head_src, "rev-list", "--count", f"HEAD..{base_sha}")
        if behind and behind != "0":
            lines.append(
                f"**{args.head_name} is {behind} commit(s) behind {args.base_name}**, so the deltas"
                f" also count {args.base_name}'s changes since, reversed."
            )
        elif behind is None:
            lines.append(f"(Couldn't tell whether {args.head_name} is behind {args.base_name}.)")
    if args.main_ref and head_sha:
        behind_main = git(args.head_src, "rev-list", "--count", f"HEAD..{args.main_ref}")
        if behind_main is not None:
            lines.append(f"For information, {args.head_name} is {behind_main} commit(s) behind `{args.main_ref}`.")
    lines.append(
        f"Times: median of {args.repeats} runs (range), alternating which binary runs first."
        " Δ is head's median against base's."
    )
    lines += ["", f"| Metric | {args.base_name} | {args.head_name} | Δ |", "|---|--:|--:|--:|"]
    for row in report.rows:
        lines.append(f"| {row.metric} | {fmt(row.base, row.unit)} | {fmt(row.head, row.unit)} | {delta(row.base, row.head)} |")
    if report.notes:
        lines.append("")
        lines += [f"- {note}" for note in report.notes]
    return "\n".join(lines) + "\n"


def parse_repo_lib(spec: str) -> tuple[str, str]:
    name, sep, repository = spec.partition("=")
    if not sep or not name or repository.count("/") != 1:
        raise argparse.ArgumentTypeError(f"expected NAME=OWNER/REPO, got {spec!r}")
    return name, repository


def parse_lib(spec: str) -> tuple[str, Path]:
    name, sep, path = spec.partition("=")
    if not sep or not name or not path:
        raise argparse.ArgumentTypeError(f"expected NAME=DIR, got {spec!r}")
    return name, Path(path).resolve()


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--base", type=Path, required=True, help="base temper binary")
    parser.add_argument("--head", type=Path, required=True, help="head temper binary")
    parser.add_argument("--base-name", default="base")
    parser.add_argument("--head-name", default="head")
    parser.add_argument("--base-src", type=Path, help="base checkout, for its commit")
    parser.add_argument("--head-src", type=Path, help="head checkout, for its commit and how far behind it is")
    parser.add_argument("--title", help="the summary's heading (default: HEAD-NAME against BASE-NAME)")
    parser.add_argument("--main-ref", metavar="REF", help="a ref in --head-src to say how far behind it head is")
    parser.add_argument("--lib", type=parse_lib, action="append", default=[], metavar="NAME=DIR",
                        help="a work root to build (may repeat)")
    parser.add_argument("--repo-lib", type=parse_repo_lib, action="append", default=[], metavar="NAME=OWNER/REPO",
                        help="a library on GitHub to build, at the ref the head's .github/nightly-libraries.json"
                             " pins for NAME (the base's own pin if the base can't build that), else at"
                             " OWNER/REPO's default branch (may repeat; needs --base-src and --head-src)")
    parser.add_argument("--test-lib", metavar="NAME", help="a library whose `temper test -b py` to time")
    parser.add_argument("--no-std", action="store_true", help="skip the std build")
    parser.add_argument("--repeats", type=int, default=5)
    parser.add_argument("--timeout", type=float, default=900, help="seconds per command")
    args = parser.parse_args()
    bins = {"base": args.base.resolve(), "head": args.head.resolve()}
    libs = dict(args.lib)
    for name, root in libs.items():
        if not root.is_dir():
            parser.error(f"--lib {name}: no directory {root}")
    repo_libs = dict(args.repo_lib)
    if repo_libs and not (args.base_src and args.head_src):
        parser.error("--repo-lib needs --base-src and --head-src")
    if set(libs) & set(repo_libs):
        parser.error(f"both --lib and --repo-lib: {', '.join(sorted(set(libs) & set(repo_libs)))}")
    if args.test_lib and args.test_lib not in libs | repo_libs:
        parser.error(f"--test-lib {args.test_lib} isn't a --lib or --repo-lib")

    report = Report()
    report.rows.append(Row("temper binary size", [bins["base"].stat().st_size], [bins["head"].stat().st_size], "B"))
    with tempfile.TemporaryDirectory(prefix="pr-stats-") as tmp:
        work = Path(tmp)
        if not args.no_std:
            std = work / "std-user"
            std.mkdir()
            (std / "config.temper.md").write_text(STD_CONFIG)
            (std / "uses.temper.md").write_text(STD_USES)
            print("measuring std", file=sys.stderr)
            failure = measure_build(
                report, "std", {"base": std, "head": std}, bins, work, args.repeats, args.timeout, lambda lib: lib == "std"
            )
            if failure:
                report.notes.append(skip_note("std", failure))
        measured: dict[str, dict[str, Path]] = {}
        for name, root in libs.items():
            print(f"measuring {name}", file=sys.stderr)
            roots = {"base": root, "head": root}
            failure = measure_build(report, name, roots, bins, work, args.repeats, args.timeout, lambda lib: lib != "std")
            if failure:
                report.notes.append(skip_note(name, failure))
            else:
                measured[name] = roots
        srcs = {"base": args.base_src, "head": args.head_src}
        for name, repository in repo_libs.items():
            print(f"measuring {name}", file=sys.stderr)
            roots = measure_lib(report, name, checkout_lib(name, repository, srcs, work), bins, work, args.repeats, args.timeout)
            if roots:
                measured[name] = roots
        if args.test_lib in measured:
            print(f"testing {args.test_lib}", file=sys.stderr)
            measure_test(report, args.test_lib, measured[args.test_lib], bins, work, args.repeats, args.timeout)
        elif args.test_lib:
            report.notes.append(f"`{args.test_lib}` tests skipped: its build was.")

    text = markdown(report, args)
    print(text)
    summary = os.environ.get("GITHUB_STEP_SUMMARY")
    if summary:
        with open(summary, "a") as f:
            f.write(text + "\n")
    return 0


if __name__ == "__main__":
    sys.exit(main())
