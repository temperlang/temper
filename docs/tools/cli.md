# The command line

Temper's command line tool is `temper`. Its main commands build a
project's libraries and run their tests; the rest help start, run, and
explore Temper. Its commands and flags keep the names and short forms
of Temper's earlier releases, so scripts written for those still work;
what isn't available yet says so.

<a id="command-table"></a>

| Command | What it does |
|---|---|
| [`build`](#build) | Brings the libraries under the work root up to date, in every target language, under `temper.out/` (or elsewhere, with `-o DIR`) |
| [`test`](#test) | Runs the libraries' tests on each backend given, or on the interpreter by default |
| [`run`](#run) | Builds the work root, then runs a library's top level with a backend's language |
| [`bundle`](#bundle) | Builds the work root, then makes each library's bundle for publishing: its source, its translations, and what's in them |
| [`bump`](#bump) | Changes libraries' versions in their configs, by [bump specifiers](#bump-specifiers) |
| [`repl`](repl.md) | An interactive shell for Temper (a backend language's own, with `-b`, isn't available yet) |
| [`init`](#init) | Creates a new library: a `config.temper.md` and a first source file |
| [`fmt`](#fmt) | Lays out Temper source in the standard style |
| [`serve`](#serve-or-lsp) | Starts the language server for an editor, over standard input and output; `lsp` is the same |
| [`version`](#version-license-and-licenses), `license`, `licenses` | About the tool itself |
| [`help`](#help) | The commands, or one command's options |
| [`watch`](#not-available-yet) | Like `build`, but keeps running, rebuilding (and testing, with `-t`) as files change; not available yet |
| [`doc`](#not-available-yet) | Generates documentation for the libraries; not available yet |

<!-- docs:end command-table -->

> **Note:** what isn't available yet is listed in
> [inconsistencies](../inconsistencies.md#i9-the-command-line).

## <a id="option-table"></a>Options

Options have a long form and often a short one: `--workroot DIR` or
`-w DIR`, and `--workroot=DIR` too. Every command takes `--help` (`-h`). These mean
the same wherever they're taken:

| Option | Taken by | Meaning |
|---|---|---|
| `-w DIR`, `--workroot DIR` | `build`, `test`, `run`, `bundle`, `bump`, `repl` | The [work root](#the-work-root) |
| `-ign FILE`, `--ignorefile FILE` | `build`, `test`, `run`, `repl`, `fmt` | An [ignore file](#ignore-files) with the last word |
| `-b BACKEND`, `--backend BACKEND` | `build`, `test`, `run`, `bundle` | A backend: `cpp`, `csharp`, `java`, `js`, `lua`, `py`, or `rust` ([target languages](../backends/README.md)), or `interp`, the interpreter, for `test` and `run`. `build`, `test`, and `bundle` take it more than once |
| `--no-connected` | `build`, `test`, `run` | Use the Temper bodies of `@connected` functions, where they have them, instead of each language's own code |
| `-v`, `--verbose` | `build`, `test`, `run` | Say more: what was written, every test's result, what the code logs, and [hints](#diagnostics) |
| `--logformat text\|json` | `build`, `test`, `run`, `bundle`, `bump` | [How it reports](#logging) |
| `-o DIR`, `--output-directory DIR` | `init`, `build`, `run`, `bundle` | Where to write |
| `--library NAME` | `test`, `run`, `bundle` | A library, by its dashed name (`foo-bar`). `bundle` takes it more than once |
| `--std DIR` | `build`, `test`, `run`, `bundle`, `bump`, `repl`, `serve` | Read Temper's std library from DIR instead of the copy built in |
| `--prod` | `build`, `bundle` | A production build ([Temper RFC 685](https://github.com/temperlang/rfcs/blob/main/rfcs/685-testonly/README.md)), which doesn't exist yet, so for now it changes nothing |
| `--timeout S\|none` | `test`, `run` | Seconds each command a backend's tools start may take ([below](#what-tools-start)) |
| `--timings` | `build`, `test`, `run`, `bundle`, `bump` | At the end, print [how long each phase took](#timings) |

Backends of Temper's earlier releases that aren't available yet
(`cppv`, `data`, `java8`, and `mypyc`) [say so](#not-available-yet).

## The work root

Commands work on every library under a *work root*. Each
`config.temper.md` under it starts a library, and each directory in a
library is a module. Without `-w DIR`, the work root is found by
searching up from the current directory for:

1. the nearest directory that contains a `temper.out` directory, or
2. the farthest directory that contains a `config.temper.md`, or
3. the current directory itself.

That's what Temper's earlier releases do too. (Their `--help` says
"farthest" and "closest" the other way around, but their code searches
as above.)

### Symbolic links not followed

`temper` doesn't follow symbolic links under a work root, whether to
directories or to files. A symlink isn't scanned for libraries or
sources, and an `import` whose path goes through one fails, saying so.

This is an intentional choice: Temper tools operate on a work root, so
users might reasonably assume that if they download a file-tree
containing Temper code, that running `temper` isn't going to leak
information about other files on their system, but symlinks can point
to ancestor directories like `/etc/`.

Git submodules are a fine way to allow co-building multiple libraries
that live in different revision control repositories.

### Ignore files

Whatever ignore files say, a scan of the work root never goes into
`temper.out`, `temper.keep`, or a hidden directory (one whose name
starts with `.`, as `.git`), and never reads a file named `.git`, which
is a submodule's or worktree's pointer to its repository, not a
library's file. Other files starting with `.`, as `.temperignore`, are
a library's like any other.

Files that ignore files list aren't sources. `temper` reads every
`.gitignore` and `.temperignore` as git reads `.gitignore`: the work
root's, those in directories below it, and those above it up to its git
repository's root, a deeper file's patterns after a shallower one's, and
a directory's `.temperignore` after its `.gitignore`, so it has the last
word there. `--ignorefile FILE` adds one more, with the last word over
all of them; its patterns are relative to its own directory, and
match nothing under a work root that isn't at or below
that directory. `--ignorefile /dev/null` adds nothing.

Temper's earlier releases read only one ignore file: `--ignorefile`'s,
or else the nearest `.temperignore` or `.gitignore` at or above the
current directory. On most trees the two agree; reading them all also
skips what a nested `.gitignore` lists, such as a build directory
holding a copy of a library.

### File names

A library is published as a bundle, a tarball of its files and their
translations, which people unpack on Windows, macOS, and Linux, sometimes
inside a Git checkout. A name that's fine on one system can't be created
on another, so the library couldn't be built there, or it can overwrite
or run something when unpacked. So every name in a library's files and
directories, under the work root, must be one any system can hold, and a
name that isn't is an error, as a parse error is, whatever the command:
`build`, `test`, and `run` all report it, as `FileNameError` in JSON
logs. A name may be in any script, but:

- **Nothing invisible or ambiguous.** No control characters, and no
  characters that render as nothing (Unicode's default-ignorable code
  points: zero-width spaces and joiners, direction marks and overrides,
  variation selectors), which can make a name look like another. And it's
  in Unicode NFC, the composed form, so `é` is one character, not `e` and
  an accent: otherwise one name has two spellings, and two files that
  look alike can both exist.
- **Not Git's or the bundle's own.** No component that any system reads
  as `.git` or `.tempermeta`: in any case, with dots or spaces after it
  (`.git.`), with a Windows stream after it (`.git::$INDEX_ALLOCATION`),
  or as a Windows short name (`GIT~1`). A `.git` directory unpacked into
  a checkout can plant hooks that Git runs.
- **What Windows allows.** None of `< > : " | ? *`; no component ending
  in a dot or a space; no device name, `CON`, `PRN`, `AUX`, `NUL`,
  `COM0` to `COM9`, or `LPT0` to `LPT9`, in any case and with any
  extension, as `aux.temper.md`; and nothing that looks like a short
  name, ending in `~` and digits before its extension, as `PROGRA~1`.
- **At most 255 bytes** of UTF-8 a component, which every common file
  system allows.
- **Distinct.** No two names that differ only in case or Unicode
  spelling, as `Readme.md` and `README.md`, or two directories so named:
  macOS and Windows make them one.

These apply to what the scan finds, so what ignore files list isn't
checked. A backend names its translation's files as its language does,
so a translation's names need only meet the first two rules. `temper
bundle` checks every name again.

## `build`

    temper build [-w DIR] [-ign FILE] [-b BACKEND]... [--no-connected] [-v] [--logformat text|json]
    temper build [same] [-o DIR] [--prod] [--std DIR] [--timings]

Writes `temper.out/BACKEND/LIBRARY/` for each library and backend,
with each backend's runtime beside them as `temper-core`. Without `-b`,
it builds C#, Java, JavaScript, Lua, Python, and Rust (earlier
releases also build their `data` backend). With `-o DIR`, it writes
`DIR/BACKEND/LIBRARY/` instead, leaving `temper.out` alone: to look at
one language's code, `temper build -b py -o /tmp/py`.

It writes only files whose text changed, so the others keep their
times and each language's build skips them. A generated file edited by
hand is written again, saying `… was edited; regenerated` once. A file
it generated before but no longer does, as for a module removed, is
removed, unless it was edited since: then it's kept, saying so once.
Files it never wrote are left alone, and it writes and removes nothing
through a symbolic link: a link in `temper.out/BACKEND` fails that
library's build. What it wrote is listed in
`temper.out/BACKEND/.temper-manifest`; without it (or if it doesn't
read), nothing is removed or warned of, so a module removed meanwhile
leaves its files, which Java's and C#'s builds still compile; removing
`temper.out/BACKEND` starts afresh. Earlier releases empty each
library's directory first.

Errors don't stop it: each is reported, every backend's code is still
written, failing where it runs, and the exit status is 1.

## `test`

    temper test -b BACKEND... [-w DIR] [-ign FILE] [--library NAME] [--no-connected] [--clean] [-v] [--logformat text|json]
    temper test [-b BACKEND|interp]... [-w DIR | DIR] [same] [--fuel N|none] [--timeout S|none] [--std DIR] [--timings]

Builds the libraries and runs their tests with each backend's own tools
(Mocha, JUnit, `dotnet test`, `cargo test`, and so on), or on the
interpreter with `-b interp`. It prints the tests that failed, or with
`-v`, every test's result, then a tally, such as `Tests passed: 3 of
3`, and exits with 1 if any test fails or doesn't run.

- **Backends.** Without `-b`, it runs on the interpreter, which takes
  milliseconds and writes no files (earlier releases need `-b`). Given
  several, it runs each in turn, printing each one's tally (`py: Tests
  passed: 3 of 3`) and then the total, the one line earlier releases
  print; it fails if any fails.
- **`--library NAME`** tests only that library, after building them
  all.
- **`DIR`** is where the work root's search starts, in
  place of the current directory; `-w DIR` names the work root itself.
  One or the other.
- **`--fuel N`** is how many steps each test may take on
  the interpreter, and the library's top-level code before them: 10
  billion by default, 3 to 4 minutes of a tight loop. A test that
  runs out fails alone, "ran out of steps (each test may take N)", and
  the others still run, so a test that loops forever doesn't hang the
  run. `--fuel none` lifts the limit; digits may be grouped with `_` or
  `,` (`--fuel 5_000_000_000`). The slowest real library test takes
  about 626 million steps (Kelpto's), a sixteenth of that; `-v` shows
  each test's steps.
  What the tests log is kept up to 64 KiB, then cut with a note, and
  printed only for a library with a failure. Earlier releases have
  neither limit.
- **`--timeout S`** is how long each command a backend's
  tools start may take: 600 seconds by default
  ([below](#what-tools-start)). A tests file on Lua, or a library's
  tests elsewhere, that runs over fails, "timed out after 600 s", and
  the others' results still count. Earlier releases have no limit.
- **Errors in an imported library** are reported once, under it, not
  again for each library importing it.
- **Builds are incremental.** C++, Rust, Java, and C# keep their
  builds in `temper.out/BACKEND` from run to run, so a second run
  rebuilds only what changed: CMake, Cargo, and MSBuild go by files'
  times, and javac compiles a library again when its sources, what
  it uses, the packages configs list, or how it's compiled changes. A
  change of compiler or its settings (`CXX`, `CXXFLAGS`,
  `CMAKE_GENERATOR` and other CMake
  variables, `DEVELOPER_DIR`, `JAVA_HOME`, ccache, and the
  [development switches](../contributing/README.md#development-switches)
  for compilers' warnings and Java's null checks) builds afresh. **`--clean`** builds everything afresh: it removes the
  backend's build directories before writing any code (C++'s `.build` and
  `LIBRARY/build`, Rust's `target`, Java's `.build` and
  `LIBRARY/target/temper`, C#'s `bin` and `obj`), not generated files
  that a missing manifest left behind; removing `temper.out/BACKEND`
  drops those too. Earlier releases
  build afresh each run.

## `run`

    temper run --library NAME -b BACKEND [-w DIR] [--no-connected] [--clean] [-v] [--logformat text|json]
    temper run [same] [-ign FILE] [-o DIR] [--timeout S|none] [--std DIR] [--timings]

Builds the work root for the backend, then runs the library's top
level with that language: Python imports its package, Node imports its
module, Lua runs its `init.lua`, and Rust, C++, Java, and C# build its
program quietly and run it. What it prints goes to standard output as
it runs. With `-b interp`, it runs on the interpreter, writing no
files. Errors fail the run, as in `build`, but don't stop it. Its
builds are incremental, and `--clean` builds afresh, as for
[`test`](#test).

What the program prints streams to standard output, once, as it runs,
on the interpreter too (earlier releases print it after it finishes, on
standard error, and on the interpreter, twice). On the
interpreter, `run` has no step limit, as a program run any other way
has none. On a backend, the program has no time limit unless
`--timeout` or `TEMPER_TIMEOUT` gives one, as it may be a server; the
steps that build it have the usual 600 seconds.

### What tools start

What `test -b` and `run -b` start (`lua`, `python3`, Node and Mocha,
`dotnet`, `java`, `cargo`, CMake, and the programs they build) is
`temper`'s to stop, which earlier releases leave to the tools:

- **A time limit.** Each command may take `--timeout S` seconds, or
  `TEMPER_TIMEOUT`'s, 600 by default; `none` lifts it. One that runs
  over is killed and fails, "timed out after S s", with the end of what
  it printed.
- **Why a tool failed.** Where a step's output is captured, as a
  build's or a test run's, and it fails, `temper` says how it ended
  (its exit status or code, or a signal) and quotes the end of what it
  printed, up to 30 lines, indented, with control characters, as
  color codes, shown as replacement characters (`�`). A program's own output, as `run` streams
  it, isn't repeated.
- **Nothing left behind.** Each command runs in a process group of its
  own, which is killed when it ends or times out, and if `temper` gets
  SIGINT (Ctrl-C), SIGTERM, or SIGHUP; so what it started, such as
  `cargo test`'s test binary, goes too. On Linux, each command also
  dies when `temper` does, even by SIGKILL (`PR_SET_PDEATHSIG`); what it
  started survives that one case.
- **A memory limit,** on Linux: Lua, Python, and C++'s test and main
  programs may write at most `TEMPER_MEMORY_LIMIT` MiB, 4096 by
  default (`none` lifts it), so a runaway fails ("not enough memory",
  `MemoryError`) rather than taking the machine. It's `RLIMIT_DATA`,
  which counts memory written, not address space reserved, which the
  JVM, .NET, and Node reserve far more of than they use, so they, and
  the compilers, have none.
- **Parallel C++ compiles.** CMake runs `TEMPER_CXX_JOBS` compiles at
  once, else one per CPU, four at most, which keeps a small machine's
  memory free for other work; a value that isn't a whole number above
  0 fails the build, saying so.

Python runs in UTF-8 mode (`PYTHONUTF8=1`), so what it logs reads the
same on every system.

`TEMPER_TIMEOUT`, `TEMPER_MEMORY_LIMIT`, and `TEMPER_CXX_JOBS` are
the settings meant for users; the
[development switches](../contributing/README.md#development-switches)
are only for testing Temper itself, and may change or go away without
notice.

On Windows, a command that runs over is killed, but not what it
started, and nothing dies with `temper` yet. A program run in its own
group isn't in the terminal's foreground, so one that read the
terminal would stop; Temper has no way to read it.

## `bundle`

    temper bundle -o DIR [-w DIR] [--library NAME]... [--exclude-library NAME]... [--bundle-extras JSON] [--strict-rev]
    temper bundle [same] [-b BACKEND]... [--prod] [--logformat text|json] [--std DIR] [--timings]

Builds the work root, as `build` would, then makes a bundle for
publishing, `NAME-VERSION.tar.gz`, for each library in it, in
`-o DIR`, and prints each one's SHA-256 and path. `-o` is required:
the current directory is often the work root, where the next run would
scan the bundles.
With neither `--library` nor `--exclude-library`, that's every library
in the work root; `--library` chooses which, or `--exclude-library`
which not, but not both. A library's version is its config's, or
`0.0.0-unversioned` where it gives none; build identifiers (`+…`) are
in the bundle but not its name.

It's all or nothing: if any library to bundle, or one it uses, has
errors, or a backend fails it, or its extras can't be read, no bundle
is written. It goes on past the first, though, saying what's wrong with
each, as [records](#logging) under `--logformat json`, and exits 1.

Each bundle holds what the build read and wrote: in
`workroot-snapshot/`, the files it read for the library and the
libraries it uses, as it read them; in `temper.out/BACKEND/`, each
backend's translation, tests included; in `readmes/`, the READMEs its
extras give; and in `legalese/`, the license and notice files they
give. `.tempermeta/` says what's in it: each file's SHA-256,
each part's digest, the compiler, and, where Git can say, the commit
checked out, with any file the build read that isn't as that commit has
it, which keeps the bundle from being published. That isn't reported,
so a bundle of work in progress can still be made and looked at,
unless `--strict-rev` is given: then it aborts unless a locally
installed `git` shows that no file the build read is untracked or
unstaged, as a release should. Git isn't needed otherwise: without it,
the bundles are the same but name no commit. A file the build reads, host code included, is in the snapshot
whether Git tracks it or not, so keep files like `.npmrc` and `.env`
out of a library's directories, or list them in a
[`.temperignore`](#ignore-files), which the build, and so the bundle,
skips. It doesn't run
the tests; run `test` first. A library whose files have names a bundle
can't hold doesn't build ([file names](#file-names)), and each bundle is
checked again as it's written. The tarball is reproducible: the same
files make the same bytes. temperlang/rfcs' `rfcs/719-library-bundles`
describes the format.

*Extras* are what goes in a bundle that isn't source: what may live
outside the work root, as a license or a README about a whole project,
or that a scan for sources wouldn't find. `--bundle-extras` gives them
as a JSON object, its paths from the current directory:

- `legalese`, a list of license, notice, and copyright files for every
  bundle, which go in `legalese/`.
- `libraries`, an object keyed by library name, each giving that
  library's own: for now, `readmes`, a list of READMEs, which go in
  `readmes/`.

In a bundle, each is named by its path from the *extras' root*: the
deepest directory that holds the work root and all of that bundle's
extras. With `-w src`, a `LICENSE` beside `src` and a `src/bar/README.md`
give `legalese/LICENSE` and `readmes/src/bar/README.md`, and
`bundle.json` says the extras' root is the work root's parent
(`"extras": {"parentsOfWorkRoot": 1}`), so a tool can find where each
came from. So the bundle is the same from whatever directory `temper
bundle` runs, and names no directory above that root. Paths are
simplified as written, `..` and all; a symbolic link is followed only to
read the file. Extras whose only common directory with the work root is
the file system's root, or that are on another drive, are an error:
their names would say where they are on the machine.

    temper bundle -o out --bundle-extras '{"legalese": ["LICENSE-APACHE", "LICENSE-MIT", "NOTICE"],
                                           "libraries": {"foo-core": {"readmes": ["README.md", "README.fr.md"]},
                                                         "foo-bar": {"readmes": ["src/bar/README.md"]}}}'

A key it doesn't know is an error, so a misspelling doesn't leave
something out. A tarball keeps no owner and gives every file mode
0644; `tar -xpf` applies the umask, so a script that wants files only
its user can read sets `umask 077` first.

## `bump`

    temper bump [--dry-run] [-w DIR] [--logformat text|json] NAME@SPEC...

Changes each named library's version, in its `config.temper.md`, by a
[bump specifier](#bump-specifiers). `NAME` is the library's dashed
name. Quote an argument with spaces: `'my-lib@patch, pre+=wip'`.

    $ temper bump 'my-lib@patch, pre+=wip'
    src/config.temper.md:7: export let version = "1.0.1";
    src/config.temper.md:7: export let version = "1.0.2-wip";

- It prints each version's line as it was and as it is, after
  `path:line:`, which editors link.
- It changes the version's string literal, and nothing else in the
  file.
- It's all or nothing. If any library can't be bumped, it says why for
  each, exits with 1, and changes no file.
- `--dry-run` checks everything and prints the same lines, but writes
  nothing.
- An empty specifier, as `my-lib@`, reads the version and changes
  nothing, so it works on any version, computed or not:

      $ temper bump my-lib@
      src/config.temper.md:7: my-lib's version is 1.0.1

  With `--dry-run` and a specifier, it says what the version would be.
  Either way, a workflow can learn versions without changing files.
- With `--logformat json`, each library's version is a
  [record](#logging) on standard output, in place of the lines, at the
  version's literal:

  ```text
  { "level": "info", "template": "VersionAfterBump", "pos": { "loc": "src/config.temper.md", "left": 120, "right": 131 }, "values": [ "my-lib", "1.0.1", "1.0.2-wip", "src/config.temper.md", 7 ], "message": "src/config.temper.md:7: my-lib's version is now 1.0.2-wip, from 1.0.1" }
  ```

  The values are the library, its old and new versions, its config's
  path, and the line. A dry run's message says "would be" instead of
  "is now". For an empty specifier, the old and new versions are the
  same, and the message says "is".

<details>
<summary>What it refuses</summary>

- **A version that isn't a plain string literal,** unless the specifier
  is empty. To be changed, the version MUST be written as
  `export let version = "1.2.3";`. A computed version, or one using
  escapes or `${…}`, is refused, with its line, since changing its text
  could change what it computes.
- **A config with no version,** for now. Add `export let version =
  "0.0.0";` after the library's name, then bump. Adding it for you is
  planned.
- **A library named twice,** or one that isn't under the work root.
- **A specifier that doesn't parse,** or whose result isn't a version.

It doesn't commit or tag; that's for you, or a publishing workflow.

</details>

## `init`

    temper init [-o DIR]

Creates a library in `DIR`, by default the current directory, with a
`src/config.temper.md` and `src/NAME.temper.md` to start from
([getting started](../guide/getting-started.md)), where `NAME` is the
directory's name, dashed (`MyProj` gives `my-proj`), byte for byte as
earlier releases write them. It fails, writing nothing, if `DIR`
already has a `src` directory or a `config.temper.md`.

## `fmt`

    temper fmt [--check] [-ign FILE] [PATH]...

Lays out each `.temper` and `.temper.md` file named, or under each
directory named (the current one by default, skipping `temper.out`,
`temper.keep`, hidden directories, symbolic links and other entries
that aren't regular files, and what [ignore files](#ignore-files)
list), in the standard style, rewriting
only the files that change, each whole or not at all. In `.temper.md`
files, only Temper code blocks change; prose is left exactly as
written. With `--check`, it changes nothing, lists the files that need
formatting, says how many files it checked, and exits with 1 if any
need formatting, for CI.

It has no style options and no line width: it sets spacing,
indentation, and blank lines, keeps line breaks as written except in
bracketed lists (laid out by their trailing commas and line breaks)
and blocks over several lines (one statement per line), and never
changes strings or prose, or comments' text beyond trailing space and
their lines' indentation.
[Formatting rules](fmt.md) has each rule, with examples.

Code that doesn't parse is left as written, with an error and exit
status 1, and it checks its own work: if formatting would change a
file's tokens, comments, or parse tree, it leaves the file alone and
says so.

`--ignorefile FILE` skips more under the directories named, as for
`build`, with each directory named in place of the work root, and a
directory named that it lists; files named are formatted all the same.
[Formatting rules](fmt.md#what-it-leaves-out) has an example.

## `serve`, or `lsp`

    temper serve --port N [--tokens add|full|none]
    temper serve [--std DIR]
    temper lsp [--std DIR]

A language server for editors ([editors](editors.md)), over standard
input and output, the way editors usually start servers. Serving on a
TCP port, as earlier releases do with `--port`, isn't available yet:
given `--port`, it says so and exits with 3. It takes `--tokens` but sends no semantic tokens yet.

## `version`, `license`, and `licenses`

    temper version
    temper license
    temper licenses

`version` prints `temper`'s version, the commit it was built from,
and whether that commit's files had changes, as `temper
0.7.0-alpha.0.123 (3f2b063, modified)`; `temper --version` too. Between releases, the version is a dev build named by the
commits since the last release (`alpha.0.123`); the runtimes and std in
`temper.out` name the same version, in each ecosystem's spelling
([Versions](../internals/detail/06-backends.md#versions-one-version-spelled-for-each-ecosystem)).
`license` prints
the copyright, the notices, and the license texts. `licenses` lists the third-party Rust crates built into the
binary, each with its license, made from Cargo's metadata when
`temper` is built.

## `help`

    temper help [COMMAND]
    temper COMMAND --help

The commands, each with a line, or one command's options.

## Not available yet

`watch` and `doc`, `repl -b`, and the backends `cppv`, `data`,
`java8`, and `mypyc`, say they aren't available yet, and exit with 3,
so a script can tell them from a failure:

- **`watch`** waits for a file watcher of its own, which will reuse
  `build` and `test` ([the plan](../internals/detail/08-playground.md#watch-planned)).
  Meanwhile, run `temper build` or `temper test` after a change.
- **`repl -b BACKEND`**, a backend language's own REPL with the work
  root's libraries loaded; [`repl`](repl.md) runs Temper.
- **`doc`** waits for a documentation generator.
- **The backends:** `data` writes data files a library declares, and
  `cppv`, `java8`, and `mypyc` are variants of C++, Java, and Python
  that the backends don't cover yet.

## Bump specifiers

A *bump specifier* says how to change a library's
[semantic version](https://semver.org/spec/v2.0.0.html): changes
separated by commas, applied in order. Spaces around the commas are
ignored, so `'patch, pre+=wip'` is `patch,pre+=wip`. [`temper
bump`](#bump) applies one to a library's version and writes the result
into its `config.temper.md`.

| Change | What it does |
|---|---|
| A version, as `1.0.1` | Replaces the version; only as the first change |
| `major` | Adds one to the major number, and makes minor and patch 0 |
| `minor` | Adds one to the minor number, and makes patch 0 |
| `patch` | Adds one to the patch number |
| `pre=IDS`, `build=IDS` | Replaces the pre-release or build identifiers; with nothing after `=`, removes them |
| `pre+=IDS`, `build+=IDS` | Appends identifiers, even ones already there |
| `pre-=IDS`, `build-=IDS` | Removes every identifier equal to one given; ones not there are ignored |

`IDS` is one or more identifiers separated by dots, as SemVer has them:
ASCII letters, digits, and hyphens, and a pre-release's numbers
without leading zeros. `major`, `minor`, and `patch` keep the
pre-release and build. Anything else is an error, and so is a number
that would grow past 2⁶⁴−1.

| Version | Specifier | Result |
|---|---|---|
| `1.4.3` | `minor` | `1.5.0` |
| `1.4.3` | `major, pre=wip` | `2.0.0-wip` |
| `1.0.1` | `patch, pre+=wip` | `1.0.2-wip` |
| `1.0.1-wip` | `pre=` | `1.0.1` |
| `2.0.0-rc.1` | `pre=rc.2` | `2.0.0-rc.2` |
| `1.0.0-wip.x` | `pre-=wip, pre+=wip` | `1.0.0-x.wip` |
| anything | `1.0.1` | `1.0.1` |

The rules are few on purpose, and nothing beyond them is blocked:
`minor, major, major` on `1.4.3` gives `3.0.0`. Whether a version can
be released isn't the specifier's concern: `0.0.0` and `wip`
pre-releases are versions, which a publishing workflow can refuse.

## Diagnostics

Each problem is reported as `path:line:column: level: message`, at one
of three levels (paths, here and in `fmt`'s lists and the build's
messages, have `/` between their parts, on Windows too):

- **error**: the code is wrong. The library doesn't build, its tests
  count as failed, and the command exits with 1.
- **warn**: worth a look but not wrong, such as an `Int32` literal too
  big to fit, which wraps (for now). The command still
  succeeds.
- **hint**: advice about correct code, such as an unnecessary type
  check. Editors and the playground show hints; the command line says
  them only with `-v`. Earlier releases call these `info` and always
  print them; the JSON records still say `info`.

## Logging

With `--logformat json`, `build`, `test`, `run`, `bundle`, and `bump`
write one JSON record per line, for tools, all on standard error, in
place of their text (what `run`'s program prints and the bundles
`bundle` lists still go to standard output, and `bump`'s versions are
records there instead of its lines):

```text
{ "level": "error", "template": "UndeclaredName", "pos": { "loc": "lib/a.temper", "left": 51, "right": 57 }, "values": [], "message": "tripel has not been declared" }
{ "level": "error", "template": "TestFailed", "values": [ "py", "t2", "expected f(2) == (7) not (6)" ], "message": "Test failed (py): t2 - expected f(2) == (7) not (6)" }
{ "level": "summary", "template": "TestSummaryAllRun", "values": [ 1, 2 ], "message": "Tests passed: 1 of 2" }
{ "task": "Test", "ok": false }
```

The records have the shape earlier releases write: `level`, `template`
(the kind of message), `pos` where there is one (the file, and the
start and end in UTF-16 code units), and `values`, ending with the
task's result. Two differences: each record adds `message`, the text it
would have printed, and diagnostics' `values` are empty, as only their
text is kept; their `template` names are new (`UndeclaredName` where
earlier releases say `BecauseNameUndeclared`). The tests' records are
unchanged.

## Timings

With `--timings`, `build`, `test`, and `run` end by printing, to
standard error, how long each phase of the compiler took, per library,
in milliseconds. A library's phases are listed together, in the order
they first ran, then its total; a phase that ran more than once is
summed, saying how many runs. The settle loop's rounds, `expand` and
`type`, also give their steps and the items they forced (a forced item
waited on something that never came, as in a cycle). Times vary by
machine and load. For a small library that imports std, its rows, among
`configs` and `std`'s, on one machine:

```text
timings, in milliseconds:
  a        load                  21.1
  a        set up                 0.1
  a        expand                 4.8  5302 steps, 0 forced
  a        between rounds         1.4
  a        type                  17.7  127 steps, 0 forced
  a        check                 26.0
  a        later checks           2.2
  a        record types           1.6
  a        assert messages        0.0
  a        order                  0.3
  a        autoescape             0.0
  a        tmpl                   0.2
  a        validate               0.1
  a        interface js           0.1
  a        translate js           0.4
  a        total                 76.0
```

`configs` are the libraries' config files, settled and run together;
`std` is std's own build, which libraries that import it share. Each
module settles once, timed under the first library that loads it, so
a library's rows include what it imports that no library before it
did. The phases are the frontend's
([internals](../internals/02-settle-loop.md)). It's for finding what's
slow; the table's shape may change.

## <a id="exit-code-table"></a>Exit codes

| Code | Meaning |
|---|---|
| 0 | Success |
| 1 | Failure: errors in the code, a test that failed or didn't run, a library that didn't build, a backend this build of `temper` was built without, or a file `fmt` couldn't format (or, with `--check`, that needs formatting) |
| 2 | A usage error: an unknown command or option, a missing value, or a backend that doesn't exist |
| 3 | Not available yet: `watch`, `doc`, `repl -b`, a backend of earlier releases, or `serve --port` |
| 101 | A bug in Temper: it panicked, saying where on standard error. Please report it with what you ran |

Earlier releases exit with 1 on failure and 127 on a usage error,
which shells otherwise use for a command that wasn't found.

## Gone: one backend's files

Development builds of this compiler had a command per backend, `py
FILE...` and so on, printing one language's code for loose files.
Temper's command line has no such commands, so they're gone: make a
library (`temper init`, or a
`config.temper.md` beside the files) and run `temper build -b py -o
DIR`, which writes the same files, laid out as `temper.out/py`.
