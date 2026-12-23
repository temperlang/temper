# /// script
# requires-python = ">=3.11"
# ///
"""Times the settle loop on every Temper file, each as its own library.

Alternates two passes over all files: up to the end of the module step
(`ast-tree --module --bench`), and the same plus copying into a library
arena and settling (`run-temper --bench`). The difference is the settle
loop's cost.

    uv run compat/bench_settle.py [--runs N] [--rounds N] [--record] [--csv FILE] [DIR ...]

DIR defaults to this repository's lib/ and crates/, as the nightly stats
workflow passes. `--record` appends two rows to the CSV (record_times.py's):
the median of the runs' medians for each side, `lex-parse-module-ms` and
`lex-parse-module-settle-ms`, with the runs' range in `notes`, and
the files' count, lines, and tokens in `conditions`.
"""

import argparse
import statistics
import subprocess
import sys
from pathlib import Path

import record_times

ROOT = record_times.ROOT
# The Temper files measured by default, this repository's own;
# measure_size.py uses them too.
DEFAULT_DIRS = [ROOT / "lib", ROOT / "crates"]
SKIP_PARTS = {"build", "node_modules", "temper.out"}


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("dirs", nargs="*", type=Path, default=DEFAULT_DIRS)
    parser.add_argument("--runs", type=int, default=3, help="runs per side")
    parser.add_argument("--rounds", type=int, default=20, help="timed rounds per run")
    parser.add_argument("--record", action="store_true", help="append the medians to the CSV")
    parser.add_argument("--csv", type=Path, default=record_times.CSV, help="the CSV (default stats/size-and-speed.csv)")
    args = parser.parse_args()
    if args.record:
        record_times.check_csv(args.csv)
    files = temper_files(args.dirs)

    subprocess.run(["cargo", "build", "-q", "--release"], cwd=ROOT, check=True)
    release = ROOT / "target/release"
    sides = {
        "module step": [str(release / "ast-tree"), "--module"],
        "settled": [str(release / "run-temper")],
    }
    medians: dict[str, list[float]] = {side: [] for side in sides}
    header = ""
    for _ in range(args.runs):
        for side, command in sides.items():
            header, times = bench(command, 1, args.rounds, files)
            medians[side].append(statistics.median(times))
    print(header.removeprefix("# "))
    for side, values in medians.items():
        print(f"{side}: median {spread(values)} ms per pass over all files")
    settle = [s - m for s, m in zip(medians["settled"], medians["module step"])]
    print(f"settling alone: {spread(settle)} ms")
    if args.record:
        counts = record_times.corpus(files, [str(record_times.LEX_TOKENS)])
        cond = record_times.conditions("run=rust", *counts, "features=net", "build=release")
        note = f"bench_settle.py, median of {args.runs} runs' medians of {args.rounds} rounds"
        record_times.write([
            record_times.row(what, f"{statistics.median(medians[side]):.1f}", "ms", cond,
                             f"{note} ({spread(medians[side])})")
            for what, side in (("lex-parse-module-ms", "module step"), ("lex-parse-module-settle-ms", "settled"))
        ], args.csv)
    return 0


def temper_files(dirs: list[Path]) -> list[str]:
    """All .temper and .temper.md files under the directories, sorted;
    exits with a message if there are none."""
    files = sorted(
        str(path)
        for directory in dirs
        for pattern in ("*.temper", "*.temper.md")
        for path in directory.rglob(pattern)
        if path.is_file() and not SKIP_PARTS & set(path.parts)
    )
    if not files:
        sys.exit(f"no .temper or .temper.md files under {', '.join(map(str, dirs))}")
    return files


def bench(command: list[str], warmup: int, rounds: int, files: list[str]) -> tuple[str, list[float]]:
    """Runs a `--bench` command, returning its header line and timed rounds in ms."""
    total = warmup + rounds
    output = subprocess.run(
        command + ["--bench", str(total)] + files, check=True, capture_output=True, text=True
    ).stdout
    lines = output.splitlines()
    times = [float(line.split("\t")[0]) for line in lines[1:]]
    return lines[0], times[warmup:]


def spread(values: list[float], unit: str = "") -> str:
    low, high = min(values), max(values)
    return f"{low:.1f}{unit}" if f"{low:.1f}" == f"{high:.1f}" else f"{low:.1f}–{high:.1f}{unit}"


if __name__ == "__main__":
    sys.exit(main())
