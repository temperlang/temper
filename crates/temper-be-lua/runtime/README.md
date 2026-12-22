# The Lua runtime

What generated Lua needs beside it, begun as the previous compiler's (commit
69f1a5b0) and this compiler's own since; [the backends' internals](../../../docs/internals/detail/06-backends.md#changes-from-kotlin-tempers-runtimes)
list what changed.

- `temper-core/`: the runtime, which `src/runtime.rs` embeds for
  `temper build` to write beside the output. Its `regex/runtime.lua`
  is [temper-regex-engine](https://github.com/temperlang/temper-regex-engine)
  compiled to Lua and bundled as that repository's README shows
  (unminified), built with this compiler. Now from branch `lua-fixes`,
  commit 3793109.
- `luaunit/`: LuaUnit, which generated tests use (BSD license, in its
  `LICENSE.txt`), embedded as `src/runtime.rs`'s `LUAUNIT`.
