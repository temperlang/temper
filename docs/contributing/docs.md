# Writing these docs

The docs are Markdown that reads well on GitHub, and the same files,
unchanged, make the [docs site](https://temperlang.dev/)
(see [the site](#the-site)).

## Where things go

| Folder | For |
|---|---|
| [guide/](../guide/README.md) | Learning Temper: the tour, getting started, and the tutorial |
| [language/](../language/README.md) | The language reference |
| [std/](../std/README.md) | The standard library, a page per module |
| [backends/](../backends/README.md) | What each target language gets |
| [tools/](../tools/README.md) | The command line, editors, and the playground |
| [contributing/](README.md) | Working on the compiler, and these docs |
| [internals/](../internals/README.md) | How the compiler works, stage by stage |
| [release-notes/](../release-notes/README.md) | What changed, release by release |
| [`../notes/`](../../notes/README.md) | Design notes and plans, kept apart from the docs |

Each folder's `README.md` is its index. Images go in
[images/](../images/); keep them small, and give each a real `alt`
text. Language logos and their terms are in
[images/lang-icons](../images/lang-icons/README.md).

## Conventions

Plain GitHub Flavored Markdown, plus a few conventions that the site
styles:

- **Callouts** are GitHub alerts: `> [!NOTE]`, `> [!TIP]`,
  `> [!IMPORTANT]`, `> [!WARNING]`, and `> [!CAUTION]`. (mkdocs'
  `!!! note` became these.)
- **Inconsistencies** are flagged in place with a one-line
  `> **Note:** …` that links to its entry in
  [inconsistencies.md](../inconsistencies.md). Remove both when it's
  resolved.
- **Alternatives,** such as one example in each language, go in
  `<details><summary>Python</summary> … </details>` blocks, one per
  language, with a blank line after `<summary>` so the Markdown inside
  renders. Use `<details open>` for the one to show first. (mkdocs'
  `=== "Tab"` tabs became these.)
- **Grammar** is written out as text, in `ebnf` blocks:
  `Rule := Other "token" | …`. (These were railroad diagrams, drawn from
  the same text; a renderer could draw them again.)
- **Diagrams** are [Mermaid](https://mermaid.js.org/) blocks, which
  GitHub draws, and the site draws when it's built.
- **Temper examples** are ```` ```temper ```` blocks, and each ends
  with a marker comment saying what it does, as below. Literate Temper
  files are ```` ```tempermd ````, interactive sessions ```` ```console ````,
  and Temper that isn't compiled as part of its file
  ```` ```temper inert ```` (checked as an example when marked, as
  below), which the site highlights, tints, and labels "inert".
- Links are relative, to files in this repository, and never carry line
  numbers; link a file, and name what's in it.
- Write "Temper" for the language, its compiler, and its tools, and
  `temper` for the command. "tempest" is only the CLI crate's name,
  for contributors.

### Examples that are checked

`compat/check_doc_examples.py` runs every ```` ```temper ```` block in
the docs (all but `internals/` and `release-notes/`), and every example
in core's and std's literate Markdown (`lib/`), each as its own
one-file library, with `temper test -v`, on the interpreter. The
marker on a block's last line says what should happen:

| Marker | Means | Checked |
|---|---|---|
| `// ✅` | It runs without errors | It runs cleanly, logs what its `//!outputs` comments say, and a Boolean it ends with is `true` |
| `// ✅ value` | Its last expression is *value* | As `✅`, and the value, as `"${…}"` shows it, is *value* (`8`, or a JSON string such as `"a\\b"`) |
| `// ❌` or `// ❌ errors` | It's an error | It reports an error, or panics or fails as it runs (`temper test` still exits 0 then, so the checker reads its report) |
| `// ⏸️` | A fragment, or it needs context | Not run |
| none | Usually part of a longer example | Run, but only counted |

A `//!outputs "text"` comment (a JSON string, or a list of them) after
a statement says what it logs. The errors after `❌` aren't compared
yet. A block that ends in an expression, with no `;`, shows its value
to the reader, as the REPL shows an input's, so the checker uses it
(end a `Void` call with `;`). A value dropped anywhere else is an
error, as in any module. A bare `✅` example ending in a Boolean must
be true, as with the previous compiler, so it needs no `✅ true`. Give
any other value where it's what the example shows.

In a library's literate Markdown, a ```` ```temper ```` block is the
library's own code, so an example in prose is ```` ```temper inert ````,
which the library never runs, ending with a `✅` or `❌` marker, which
the checker runs; an inert block with no such marker is only shown. An
example in a doc comment is a ```` ```temper ```` block there, its lines
starting with `*`, as in the first compiler's builtins.

    uv run compat/check_doc_examples.py [--verbose] [PATH...]

It uses `target/release/temper`, else `target/small/temper`, or
`--temper BIN`, and runs in CI. `--verbose` also lists the unmarked
blocks that don't run alone, mostly tutorial steps that build on the
ones before.

A marked example known to disagree with the compiler gets an HTML comment,
hidden on GitHub, on the line right before its fence, naming its
[inconsistencies](../inconsistencies.md) entries, such as
`<!-- known: I10 I20 -->`. It's then counted as known, not fatal, and
the checker lists the known examples by entry. Once one agrees, the
checker fails until you remove the comment and update the entry. Today, 15 are known
([I10](../inconsistencies.md#i10-examples-that-dont-run-as-marked)).

### Examples' layout

The same blocks are laid out by [`temper fmt`](../tools/fmt.md), as
the repository's Temper files are; CI checks both:

    uv run compat/fmt_doc_examples.py [--check] [--verbose] [PATH...]

Without `--check`, it formats the blocks in place. A block laid out by
hand on purpose, as a table aligned in columns or an example of where
spaces matter, gets `<!-- fmt: off -->` among the HTML comments right
before its fence (above any `<!-- known: … -->`, which must come right
before it). Blocks that don't parse, as REPL transcripts, are left as
written.

### Code that docs describe

Code can name the sections of the docs that describe it, so a change to
the code prompts a look at them. In the docs, a section gets an anchor
in its heading:

    ### <a id="string-escapes"></a>Escapes

It runs to the next heading at the same or a higher level, or ends
sooner at `<!-- docs:end string-escapes -->`. An anchor on a line of
its own starts a section in the middle of one, but prefer headings. An
id is lowercase letters, digits, and `-`, and mustn't be an id the
page's headings already get.

In Rust or Temper, a region of code names one or more sections at its
start, each by its file from the repository's root (no `./`, `..`, or
`//`) and its id, so whoever reads the code sees which docs describe it:

    // docs: if-change(docs/language/syntax.md#string-escapes)
    fn escape_sequence(&mut self) -> Token { … }
    // docs: end

Later sections on the same page can be just `#id`, as in
`if-change(docs/language/builtins.md#op-lt, #op-le)`. A region is
whole items, statements, or arms: its markers are indented
alike, and the brackets between them balance. To cover some of a
function's cases, start the region among them, not before the function.

Where one region ends and the next starts, one marker does both:

    // docs: if-change(docs/language/builtins.md#op-add)
    Add => …,
    // docs: next-if-change(docs/language/builtins.md#op-sub)
    Sub => …,
    // docs: end

Each region still names its own sections, and the last needs its
`docs: end`.

On a pull request, CI fails if a region changed and one of its
sections didn't, saying which to review. Only code counts as a change:
blank lines, re-indented lines, and whole-line `//` comments (`///` and
`//!` too) don't, so neither does moving or retargeting markers (whose
sections must still exist). Whitespace within a line does count, as do
moving lines past each other, a comment after code on its line, a
`/* */` block or Temper `/** */` doc comment, and in literate Temper,
prose. Inside a multi-line string, as of Temper in a Rust raw string,
re-indenting isn't caught, and a line starting with `//` is taken for a
comment. A moved file counts as deleted and added, so its regions are
flagged at both paths.

If the change doesn't affect what a section says, as for most
refactorings, waive the section with a trailer in any of the pull
request's commits, naming it and giving the reason. Sections may share
a reason, with the same `#id` shorthand as markers, and a commit may
have several such lines. As git's trailers, they go in the message's
last paragraph, and the key's case doesn't matter:

    Docs-Unaffected: docs/language/builtins.md#op-add, #op-sub: renamed a local

CI checks the pull request's commits together, against its base, so a
waiver in any of them covers the whole change, and a squash merge's
message doesn't matter. When sections go unreviewed, the checker prints
these lines for them, with `<reason>` to fill in. A waiver without
sections or a reason (`<reason>` isn't one) is an error, as is one
naming a section that doesn't exist. Waiving a section that needed no
review is harmless, and a mistyped waiver still leaves its real
section unreviewed. There's no waiver for a whole page or a whole
change.

Keep regions small, about a function or a table of cases: a large one
fires on every change, and gets waived out of habit. The checker warns
of a region over 150 lines, and of a section over 200 without an end
marker. Changing docs never needs a change to code.

    uv run compat/check_doc_links.py [--base REV]

Without `--base`, it checks that every region is closed, well nested,
and names a section that exists, which CI checks on every push. See
[RFC 689](https://github.com/temperlang/temper/issues/689).

## Where they came from

Most of the guide, reference, and release notes were Temper's mkdocs
site, built from `docs/for-users/` and `build-user-docs/` in the first
compiler's tree
([kotlin-final](https://github.com/temperlang/temper/tree/kotlin-final)).
There, the reference pages (types, builtins, and syntax) were woven
together from doc comments in the compiler's Kotlin source and std,
with each example's marker and value filled in by running it. Here,
they're plain Markdown, imported once from that generated output and
edited by hand since. If you change a builtin, update its page here.

The old site's addresses map to these pages, for redirects:

| temperlang.dev | Here |
|---|---|
| `/` | [guide/introduction.md](../guide/introduction.md) |
| `/tour/` | [guide/tour.md](../guide/tour.md) |
| `/why/` | [guide/why.md](../guide/why.md) |
| `/tutorial/` | [guide/getting-started.md](../guide/getting-started.md) |
| `/tutorial/01-classfun/` | [guide/tutorial/01-classes-and-functions.md](../guide/tutorial/01-classes-and-functions.md) |
| `/tutorial/02-interface/` | [guide/tutorial/02-interfaces.md](../guide/tutorial/02-interfaces.md) |
| `/tutorial/03-controlflow/` | [guide/tutorial/03-control-flow.md](../guide/tutorial/03-control-flow.md) |
| `/tutorial/04-modlib/` | [guide/tutorial/04-modules-and-libraries.md](../guide/tutorial/04-modules-and-libraries.md) |
| `/tutorial/05-builtin/` | [guide/tutorial/05-builtin-types.md](../guide/tutorial/05-builtin-types.md) |
| `/tutorial/06-memory/` | [guide/tutorial/06-memory.md](../guide/tutorial/06-memory.md) |
| `/tutorial/07-regex/` | [guide/tutorial/07-regex.md](../guide/tutorial/07-regex.md) |
| `/reference/` | [language/README.md](../language/README.md) |
| `/reference/types/` | [language/types.md](../language/types.md) |
| `/reference/builtins/` | [language/builtins.md](../language/builtins.md) |
| `/reference/syntax/` | [language/syntax.md](../language/syntax.md) |
| `/reference/modules/` | [language/modules.md](../language/modules.md) |
| `/reference/target-languages/` | [backends/README.md](../backends/README.md) |
| `/reference/backend/` | [internals/kotlin/writing-a-backend.md](../internals/kotlin/writing-a-backend.md) |
| `/reference/out-grammar/` | [internals/kotlin/out-grammars.md](../internals/kotlin/out-grammars.md) |
| `/legal/playground-terms/` | [legal/playground-terms.md](../legal/playground-terms.md) |
| `/blog/` and its posts | the same addresses, from the `blog/` submodule ([the site](#the-site)) |

Anchors changed too: the old pages linked generated anchors, such as
`#type-Boolean`; these link GitHub's heading anchors, such as
`#class-boolean`.

## The site

The [docs site](https://temperlang.dev/) is README.md
as its home page and every page of docs/ at the same path, as
`.html`, with the
[playground](https://temperlang.dev/playground/) and the
[blog](https://temperlang.dev/blog/) beside
them.

The blog stays in its own repository,
[temperlang/temperlang-blog](https://github.com/temperlang/temperlang-blog),
a git submodule at `blog/`, under its own license, CC BY-NC-SA 4.0
(its `LICENSE`), unlike the docs; its pages' footer says so. Its posts
keep the addresses they had on temperlang.dev, `blog/YYYY/MM/DD/SLUG/`,
the slug from the title, as mkdocs-material's blog plugin made them;
those marked `draft: true` in their front matter are left out.
`blog/index.html` lists the rest, newest first, each with its excerpt:
up to a `<!-- more -->` line, else its first paragraph. A post goes up
by committing it there, then moving the submodule forward here.

[Kelpto](https://github.com/temperlang/kelpto), the lossless Markdown
and HTML library written in Temper, renders it: `temper` builds Kelpto
for Python, and site/docs' [`build.py`](../../site/docs/build.py), with
nothing but Python's standard library, parses each page as GitHub
Flavored Markdown with raw HTML and renders it with Kelpto's
`renderSafe`. Then it adds what Kelpto leaves to us: GitHub's heading
anchors and alerts, Temper highlighting with the VS Code extension's
grammar, a sidebar from each folder's `README.md`, the site's header
and footer, and links rewritten for the site (`.md` to `.html`, and `README.md` to
`index.html`). Links to the repository's files outside docs/ go to
GitHub, pinned to the commit the site is built from (HEAD, or
`$GITHUB_SHA` in Actions, or `--commit REV`), with `blob/` for files and
`tree/` for folders; headings in `.md` files and line fragments
(`#L12`, `#L10-L20`) carry over. If the working tree has uncommitted
changes, the build says so, since the links show HEAD without them. The
license files are published as `.txt`, so their links stay on the site.
What Kelpto's sanitizer drops (comments, `style`,
and mkdocs' `markdown` attributes) must be listed, with a reason, in
`site/docs/removals.txt`, or the build fails, so content can't
silently go missing from a page. The build ends by
checking that every link on the site leads to a page, a file, and a
heading that exist, and that every link to GitHub leads to a file or
folder at that commit, a heading in it, and lines within it, by git's
own objects, not the network; it fails if one doesn't. Links into the
playground are only listed when it isn't built.

The header is one source for the docs and the playground:
site/shared's [`header.py`](../../site/shared/header.py) makes it (the
logo, which links home, the sections, Playground, and the theme
toggle), with the docs' footer and the playground's About (the
licenses, the repository, and the commit built), styled by
`header.css` and run by `header.js`. The theme is the system's until
the toggle picks light or dark, kept in `localStorage` as
`temper-theme`, so the choice carries between the docs and the
playground. Narrower than 860 px, the sections fold behind a Menu
button. The playground's smoke test checks that a docs page's header
matches its own and that the theme carries.

Mermaid diagrams are drawn at build time, into inline SVG, so readers
get them at once, with no script: each twice, in the site's light and
dark colors, shown by the theme, with its source in a
"Diagram source" box below. site/docs/mermaid's
[`render.mjs`](../../site/docs/mermaid/render.mjs) runs mermaid in one
headless Chromium page, through playwright-core, with every request
blocked; both are pinned in its `package-lock.json`, and `build.py`
runs `npm ci` there when they change. Drawings are cached in
`site/_out/mermaid/`, so only new or changed diagrams are drawn. Wide
diagrams shrink to fit only so far, then scroll sideways.

To preview it, with Kelpto checked out beside this repository
(`../kelpto`, or `--kelpto DIR`), the blog checked out
(`git submodule update --init`), and `temper` built:

    uv run site/playground/build.py --out site/_out/site/playground   # optional
    uv run site/docs/build.py [--chromium PATH | --no-diagrams]
    python3 -m http.server -d site/_out/site

Diagrams need Node and a Chromium: `--chromium PATH`, else
`$TEMPER_CHROMIUM`, else Playwright's own, which
`npx playwright-core install --only-shell chromium` in site/docs/mermaid
installs. Without one, the build stops and says so; `--no-diagrams`
shows their source instead. The pages take about ten seconds, and
drawing every diagram, uncached, about seven more. CI
([pages.yml](../../.github/workflows/pages.yml)) does the same on each
push to `main` that changes the docs, the blog, or the playground, with
the Kelpto commit in site/docs' [`kelpto-ref`](../../site/docs/kelpto-ref); move
that forward to pick up Kelpto's fixes, or to a commit that builds with
a branch's language change (the one that branch pins Kelpto to in
`.github/nightly-libraries.json`). CI
([ci.yml](../../.github/workflows/ci.yml)) builds it too, diagrams and
link check included, on every push and pull request.

### Why Kelpto

The options were:

| | For | Against |
|---|---|---|
| **mkdocs** (Material), as before | Proven, search, navigation, and themes built in; the old site's look | A Python toolchain beside Rust; needs plugins or rewriting for GitHub alerts and `<details>`; its own Markdown dialect differs from GitHub's in places |
| **A small custom renderer** (a Rust binary, `pulldown-cmark` or `comrak`) | Fast, one toolchain; could run examples and draw grammar while rendering | We'd write and keep navigation, search, and themes; a new dependency |
| **Kelpto**, the lossless Markdown and HTML library written in Temper | Dogfooding: Temper's docs rendered by a Temper library, through `temper`, in any of seven languages; GFM conformant, with HTML sanitizing and link checks; lossless edits could keep the docs tidy (rewrite links, number the inconsistencies) | Young; navigation, search, and highlighting are ours to add; its build depends on `temper` building it |

Kelpto shows off exactly what Temper is for, and what the site adds
(heading anchors, alerts, highlighting) would help Kelpto's users too.
Still to come: search, running
`check_doc_examples.py` first, and, someday, each example's
translations, made by `temper` at build time, in place of the old tabs.

## To do

- Make the known examples zero, by fixing the compiler or the docs.
- Compare the errors after `❌`, and give the bare `✅` examples that
  are boolean their `true`, as Temper's first doc generator did.
- Make tutorial steps checkable: mark fragments `⏸️`, or run a page's
  unmarked blocks together, in order, as one literate file.
- Write the reference for what the old generator left as "TODO", such as
  `@protected` and `@public`, `await`, and the Java backend's notes.
- Reference pages for the standard library generated from its doc
  comments, or kept by hand as now.
