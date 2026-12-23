# pr-stats

This is an orphan branch of temperlang/temper: it shares no history with
`main` and holds no compiler source, only a small CI tool for measuring
open branches (pull requests and drafts) against `main` without merging
anything or touching those branches. It's orphan by design, so it stays
tiny and can be reused for other simple CI tasks like this one.

## What it measures

For each open pull request of this repository's own branches (drafts
included, each against its base branch) and each branch in
`branches.txt`, one CI job builds `temper` from the
branch and from its merge-base with `main` (the `small` profile, which
is what's released) on the same runner and runs `measure.py`, which
compares them, alternating which runs first, with five runs of each.
Measuring against the merge-base, not `main`'s tip, means each table
shows only that branch's own changes, even when it's behind `main`. A
stacked branch can name its base branch instead (below). It measures:

- the binary's size;
- `temper build` of all of std (through a tiny library that uses it), of
  [Kelpto](https://github.com/temperlang/kelpto), and of
  [Argmas](https://github.com/temperlang/argmas): wall time, CPU time,
  and peak memory, as median and range, and the generated code's size
  per backend (each library's own code: std's rows count `std/`, the
  others' leave it out). A library's size is in up to four rows per
  backend: `code`, what ships; `tests`, its test files (a top `test/` or
  `tests/`, Java's `src/test/`, C++'s `test.cpp`) and whole test
  libraries (those under a `test/` or `tests/` directory, as Kelpto's
  `tests/commonmark`); and JS's source maps, which grow with the code
  they map, so they're kept out of both: `maps` for the code's, `test
  maps` for the tests'. Rust's tests are
  `#[cfg(test)]` items in `src/`, so they count in `rust code` (Rust's
  `tests` row has only whole test libraries); a note under the table
  flags any other backend whose tests aren't found;
- the core runtime's size per backend (the `temper-core/` temper copies
  into every output), once, since it's the same for every library;
- `temper test -b py` on Argmas, wall time.

Each library is at the ref the branch's `.github/nightly-libraries.json`
pins, as Temper's nightly libraries job uses, so a branch whose language
changes break a library's `main` can pin its migration branch there.
Both binaries build that same source, so the rows compare compilers
only. If the merge-base can't build it (the migration uses the new
language), the merge-base builds the ref its own file pins instead, and
the summary says in bold that the rows then compare different sources
too. Where a side has no such file (older commits), the library is at
its default branch, noted. A library that still fails to build with
either binary is skipped, and the job summary says why. Each job's summary has its table (metric, the
merge-base, the branch, and the change in percent), and also says, for
information, how many commits the branch is behind `main`.

## Use

1. Open pull requests, drafts included, are found by themselves. Edit
   `branches.txt` only for branches without a pull request, or to give
   a branch a different base: one branch per line; `#` starts a
   comment. For a branch stacked on another, put its base branch after
   it, as `error-custom-kinds error-common-ground`; it's then measured
   against its merge-base with that branch.
2. Commit and push to `pr-stats`. The push runs
   `.github/workflows/pr-stats.yml` (`workflow_dispatch` works only for
   workflows on the default branch, so a push is the trigger).
3. Read each job's summary in the Actions run.

`measure.py` needs only Python 3.11 or later and runs locally too:

    python3 measure.py --base path/to/temper-main --head path/to/temper-branch \
        --lib argmas=path/to/argmas --test-lib argmas --repeats 2

`--repo-lib argmas=temperlang/argmas`, with `--base-src` and
`--head-src` (the two Temper checkouts), clones the library at each
side's pinned ref instead, as CI does.

`python3 measure.py --help` lists the options.
