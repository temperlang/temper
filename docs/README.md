# Temper language Documentation

If you're new to Temper, the [quick tour](guide/tour.md) is a great
place to start, or if you learn by doing, the
[playground](https://temperlang.dev/playground/) lets you interact
with Temper code and comes pre-loaded with examples.

The [language reference](language/README.md) helps if you want to
understand part of Temper in depth.

The [standard library](std/README.md) provides a foundation to build
on for your own libraries.

If you want to understand why Temper translates into your favourite
programming language the way it does, the sections on
[target languages](backends/README.md) details choices made by
the "backends" that plug into the compiler to support translation
to specific languages.

Here are those broad documentation groups broken down with links
to useful articles.

## For Language Learners

- [Introduction](guide/introduction.md) covers why you might use Temper
  and what makes it different from other programming languages.
- The [Quick tour](guide/tour.md) introduces Temper using short examples.
- [Why a new programming language?](guide/why.md) discusses the project's
  goals.
- [Getting started](guide/getting-started.md) walks you through writing a
  library and using it from C#, Java, JavaScript, Lua, Python, and Rust.
- [Tutorial](guide/README.md#tutorial) introduces important language
  features with examples: classes, interfaces, control flow, modules, builtin types,
  memory, and regular expressions.

## Reference

- [The language reference](language/README.md) includes
  [types and values](language/types.md),
  [builtin functions](language/builtins.md),
  a guide to Temper [syntax](language/syntax.md), and
  how a library is composed from [modules and files](language/modules.md).
- [The standard library](std/README.md) provides
  [*std/regex*](std/regex.md) for string matching,
  [*std/temporal*](std/temporal.md) for dealing with dates and times,
  [*std/testing*](std/testing.md) to aid writing unit tests, and
  [*std/net*](std/net.md) for sending network messages.
- [Target languages](backends/README.md): what each backend makes, and
  how.
- [Tools](tools/README.md) includes the `temper` [command line](tools/cli.md)
  tool, support for [editors](tools/editors.md), and the
  [playground](tools/playground.md).
- [Release notes](release-notes/README.md) covers important changes in each
  official release.

## Project Internals

Only of interest if you like compilers or want to influence the
direction of the language.

- [Contributing](contributing/README.md): building, testing, and
  proposing changes. [Writing these docs](contributing/docs.md)
  explains how this documentation site is maintained and generated.
- [How the compiler works](internals/README.md) gets into the compiler,
  stage by stage, with diagrams and links into the code.

## Questions? Errors?

The [project Discord] is the best place for questions about the content, and
the [project issue tracker] is the best place for bug reports and feature
requests.  Thanks!

## Legalese

Copyright The Temper Project Contributors. The documentation is
licensed under [CC BY-SA 4.0](../LICENSE-CC-BY-SA-4.0); see
[COPYRIGHT](../COPYRIGHT).

[project Discord]: https://discord.gg/TY3Be6fzwu
[project issue tracker]: https://github.com/temperlang/temper/issues
