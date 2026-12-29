<p align="center">
  <img src="docs/images/temper-logo-text-auto.svg" alt="Temper" width="400">
</p>

<p align="center">
  <strong>Write once. Compile to every language.</strong><br>
  A programming language for problem solvers.
</p>

<p align="center">
  <a href="docs/README.md"><b>Docs</b></a> ·
  <a href="docs/guide/tour.md">Quick tour</a> ·
  <a href="docs/guide/getting-started.md">Tutorial</a> ·
  <a href="docs/language/README.md">Reference</a> ·
  <a href="https://temperlang.dev/playground/"><b>Playground</b></a>
</p>

---

**Temper** lets a developer or a small team solve a problem once, for
every programming language community. It's a language designed to
translate well to all the others.  You write a library in Temper, and
get idiomatic, semantically equivalent libraries in each language.
It also translates tests so you be confident in the translations.

```temper
export let half(x: Int): Int {
  x / 2
}
// ✅
```

<!-- library: numerics -->
<div class="tabbed">

- Python

  ```py
  from temper_core import int_div as _int_div

  __all__ = ('half',)

  def half(x: int, /) -> int:
      return _int_div(x, 2)
  ```

- C++

  ```cpp
  namespace numerics {

  int32_t half(int32_t x) {
    return x / 2;
  }

  // ...

  }  // namespace numerics
  ```

- C#

  ```cs
  using TemperLang.Core;

  namespace Numerics;

  public static class NumericsGlobal
  {
      public static int Half(int x)
      {
          return Core.DivSafe(x, 2);
      }
  }
  ```

- Java

  ```java
  package numerics;

  public final class NumericsGlobal {
      private NumericsGlobal() {}

      public static int half(int x) {
          return x / 2;
      }
  }
  ```

- JS / TS

  ```js
  /**
   * @param {number} x
   * @returns {number}
   */
  export function half(x) {
    return (x / 2) | 0;
  }
  ```

- Lua

  ```lua
  local temper = require("temper-core")

  ---@param x integer
  ---@return integer
  local function half(x)
    return temper.int32_div(x, 2)
  end

  return { half = half }
  ```

- Rust

  ```rs
  pub fn half(x: i32) -> i32 {
      x.wrapping_div(2)
  }
  ```

</div>

Temper translates to each of these[\*](#not-endorsed-or-affiliated):

<table>
  <tr valign="bottom">
    <td align="center"><a href="docs/backends/README.md#c-cpp"><img src="docs/images/lang-icons/cpp.png" alt="C++"><br>C++</a></td>
    <td align="center"><a href="docs/backends/README.md#c-csharp"><img src="docs/images/lang-icons/csharp.png" alt="C#"><br>C#</a></td>
    <td align="center"><a href="docs/backends/README.md#java-java"><img src="docs/images/lang-icons/java.png" alt="Java"><br>Java</a></td>
    <td align="center"><a href="docs/backends/README.md#javascript-js"><img src="docs/images/lang-icons/js.png" alt="JavaScript"> <img src="docs/images/lang-icons/ts.png" alt="TypeScript"><br>JS / TS</a></td>
  </tr>
  <tr valign="bottom">
    <td align="center"><a href="docs/backends/README.md#lua-lua"><img src="docs/images/lang-icons/lua.png" alt="Lua"><br>Lua</a></td>
    <td align="center"><a href="docs/backends/README.md#python-py"><img src="docs/images/lang-icons/py.png" alt="Python"><br>Python</a></td>
    <td align="center"><a href="docs/backends/README.md#rust-rust"><img src="docs/images/lang-icons/rust.png" alt="Rust"><br>Rust</a></td>
    <td align="center">&hellip;<br>and more to come</td>
  </tr>
</table>

## This repository

This repo contains the source for:

- Temper's compiler and core tooling, built as one binary, `temper`, for
  building and testing Temper libraries from
  [the command line](docs/tools/cli.md), and as WebAssembly for use
  in web browsers.
- Temper's core and standard libraries, and each language's runtime
  support.
- Language server protocol (LSP) to connect to
  [many code editors](https://microsoft.github.io/language-server-protocol/implementors/tools/)
  via `temper lsp`, and a VS Code extension ([editors/vscode](editors/vscode/README.md)).
- Documentation and website content for Temper served at <code>https://temperlang.dev/</code> (TODO).

## Try Temper

- **In your browser:** the [playground]
  runs the whole compiler as Wasm: type Temper code and see different
  languages' translations, errors, and test results as you type.
- **Download** `temper` for Linux, macOS (Apple silicon), or Windows
  from the [releases](https://github.com/temperlang/temper/releases)
  (the `nightly` prerelease follows `main`), with the VS Code
  extension's `.vsix` files beside it
  ([getting started](docs/guide/getting-started.md#set-up-temper-tools-and-vs-code-support)).
- **Build From source** (required [Rust](https://rustup.rs/) 1.100 or later):

  ```sh
  cargo build --release -p tempest
  target/release/temper test DIR        # run a library's tests
  target/release/temper build -w DIR    # write temper.out/LANGUAGE/…
  ```

## Making Libraries

Temper is a language for libraries first.

A library is a directory with a `config.temper.md` file; the
[getting started guide](docs/guide/getting-started.md) makes one.
Temper's standard library is built in, so the binary needs nothing
beside it.

The `temper` command line tool operates on a "work root," so if
you have multiple `config.temper.md` files that you're playing around
with, you can co-translate them all with one command; great if there
are dependencies between them.

## Documentation

Everything lives under [docs/](docs/README.md), and on the
[docs site] (besides the playground):

- [Guide](docs/guide/README.md): why Temper?, a quick tour, getting
  started, and a tutorial.
- [Language reference](docs/language/README.md): types, builtins,
  syntax, and modules.  (Everything a growing programming language needs)
- [Standard library](docs/std/README.md): JSON, regular expressions,
  dates, testing, and networking.
- [Backends](docs/backends/README.md): what each target language gets.
- [Tools](docs/tools/README.md): the command line, editors, and the
  playground.
- [Contributing](docs/contributing/README.md).
- [How the compiler works](docs/internals/README.md).
- [Release notes](docs/release-notes/README.md).

## Community

- **Discord:** [the Temper Language Discord](https://discord.gg/TY3Be6fzwu)
- **Stack Overflow:** the [`temper`](https://stackoverflow.com/questions/tagged/temper) tag
- **Issues:** [report bugs or request features](https://github.com/temperlang/temper/issues)

## License

[COPYRIGHT](COPYRIGHT) has the details: code is dual licensed as
[Apache 2.0](LICENSE-APACHE) or [MIT](LICENSE-MIT), and documentation
as [CC BY-SA 4.0](LICENSE-CC-BY-SA-4.0). Third-party materials are
listed in [NOTICE](NOTICE).

### Not endorsed or affiliated

We use other programming language projects' logos and names with
permission, but don't imply any official relationship with, or
endorsement by, those projects' contributors or sponsors. (We refer to
them because we love them, as we love all programming languages, their
contributors, and their communities.) Where each logo comes from, and
its terms, is in [docs/images/lang-icons](docs/images/lang-icons/README.md).

[playground]: https://temperlang.dev/playground/
[docs site]: https://temperlang.dev/
