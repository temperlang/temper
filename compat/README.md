# compat/

Despite the name, nothing here compares with Kotlin Temper any more
(those scripts were dropped on 2026-12-07): these are this repository's
own check, count, and size-and-speed scripts, each run with `uv run` and
described in its docstring, and `rust-std-deps/`, which nightly CI
fetches the Rust standard library's dependencies through.
