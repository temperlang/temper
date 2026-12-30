# compat/

Scripts that check and measure this repository. Run each with
`uv run compat/NAME.py`; its docstring says what it does and takes.

## Checks

- [check_anchors.py](check_anchors.py): the docs' links lead somewhere.
- [check_doc_examples.py](check_doc_examples.py): the docs' Temper
  examples run as they say, and their translations, in tabs, are what
  `temper build` writes.
- [fmt_doc_examples.py](fmt_doc_examples.py): formats the docs' Temper
  examples with `temper fmt`, or checks them.
- [check_functional.py](check_functional.py): the functional tests on
  the settle loop and interpreter.

## Counts

- [count_tmpl.py](count_tmpl.py): functional tests that translate
  cleanly to tmpl, and why the rest don't.
- [count_untyped.py](count_untyped.py): expressions typing leaves of
  unknown type.

## Size and speed

What CI measures nightly, recorded on the `stats` branch (see
[size and speed](../docs/contributing/size-and-speed.md)):

- [measure_size.py](measure_size.py): binary sizes and peak memory.
- [bench_settle.py](bench_settle.py): settle time.
- [record_times.py](record_times.py): build and test times, and the
  CSV rows for all of them.
- [size_speed_charts.py](size_speed_charts.py) and
  [size_speed_table.py](size_speed_table.py): charts and a table of the
  results.
- [test_size_speed.py](test_size_speed.py): tests for these scripts.

## rust-std-deps/

[rust-std-deps/](rust-std-deps/Cargo.toml) lists the crates generated
Rust std depends on, so CI (the toolchains action, for every Rust run)
can fetch them before building generated crates offline.
