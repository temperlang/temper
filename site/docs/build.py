# /// script
# requires-python = ">=3.11"
# dependencies = ["pygments==2.21.1"]
# ///
"""Builds the docs site: README.md and docs/, rendered by Kelpto.

    uv run site/docs/build.py [--out DIR] [--kelpto DIR] [--temper BIN]
                              [--chromium PATH | --no-diagrams]
                              [--commit REV] [--stats DIR]

Kelpto, the Markdown and HTML library written in Temper, renders every
page, built for Python by temper itself: this copies Kelpto's four
libraries (kelpto-core, kelpto-md, kelpto-html, and kelpto) from
`--kelpto DIR` (default `../kelpto`, beside this repository; CI checks
out the commit in `site/docs/kelpto-ref`) into `site/_out/kelpto/`,
runs `temper build -b py` there, and imports the result. Nothing else
in Python is needed but Pygments, which `uv run` installs from the
script's header; diagrams need Node (below).

Each page is parsed as GitHub Flavored Markdown, with raw HTML parsed as
HTML, and rendered by Kelpto's `renderSafe`. Then this script adds what
Kelpto doesn't do (yet): GitHub's heading anchors, GitHub's alerts,
tabs (TABBED, below), highlighting (Temper with the VS Code
extension's grammar, through editors/vscode/check_grammar.py's
tokenizer, so the site and the editor agree; other languages with
Pygments, by the fence's language), and links rewritten for the site:
`.md` to `.html` (`README.md` to `index.html`), and links to
temperlang.dev (as the playground's), and the blog's links from the
site's root, to relative paths. Links to files outside
docs/ (sources in the repository) go to them on GitHub, at REPO_URL, at
the commit the site is built from: `--commit REV`, else `$GITHUB_SHA` (in
GitHub Actions), else HEAD. If the working tree has uncommitted changes,
links still go to HEAD, and the build says so.

The size and speed charts live on the `stats` branch, so pages show
them by their raw address on GitHub (STATS_URL), which GitHub's own
rendering of the Markdown shows too. With `--stats DIR`, a checkout of
that branch (pages.yml makes one), each such image is copied onto the
site, under `stats/`, and its page links that copy, so the site doesn't
load images from elsewhere; without it, they stay as they are.

Mermaid diagrams are drawn here, as inline SVG, light and dark, by
site/docs/mermaid/render.mjs: mermaid in headless Chromium, through
playwright-core, all in one browser run. It needs Node, the packages in
site/docs/mermaid/package-lock.json (installed with `npm ci` when they
change), and a Chromium: `--chromium PATH`, else `$TEMPER_CHROMIUM`,
else Playwright's own. Drawings are cached in `site/_out/mermaid/` by
mermaid's version, render.mjs, the theme, and the source, so only new
diagrams are drawn. `--no-diagrams` shows their source instead.

Kelpto's sanitizer drops what isn't safe or allowed (scripts, event
attributes, inline styles, comments). Each removal must be on the list
in site/docs/removals.txt, with its reason, or the build fails, so
content isn't lost from a page unnoticed.

Two mistakes that render without complaint fail the build too. One is
Markdown left as text (LeftoverMarkdown), as inside a raw HTML block
with no blank line after its opening tag. The other is a fence tagged
with a language neither Temper's grammars nor Pygments know, as a typo
would be; tag plain text `text`.

The blog is temperlang/temperlang-blog, a submodule at blog/ with its
own license (CC BY-NC-SA 4.0, named in its pages' footer): each post
in blog/posts/ that isn't `draft: true` in its front matter goes at the
address mkdocs-material's blog plugin gave it on temperlang.dev,
`blog/YYYY/MM/DD/SLUG/`, the slug from its title, with its date and
authors (from blog/.authors.yml); blog/index.md, then the posts, newest
first, each with its excerpt (to a `<!-- more -->` line, else its first
paragraph), make `blog/index.html`; and blog/images/ is copied.

Writes to `--out DIR` (default `site/_out/site/`): `index.html` from
README.md, `docs/…` from docs/, `blog/…`, `assets/site.css` (style.css,
then site/shared's header.css), `assets/header.js`, `assets/tabs.js`
(tabs.js), the icons in icons/ under `assets/`, and the licenses as `.txt`.
The header, the footer, and the theme toggle are site/shared's,
which the playground's build uses too. The playground goes in
`playground/` beside them, built by site/playground/build.py. Then it
checks that every link in the site leads to a page, file, and heading
that exist, and each repository link to a file or directory at that
commit, in git's own objects, with its `#L12` or `#L10-L20` within the
file and its heading in a `.md` file; it exits with 1 if not.

"""

import argparse
import hashlib
import html
import json
import os
import posixpath
import re
import shutil
import subprocess
import sys
import time
import unicodedata
from datetime import date
from html.parser import HTMLParser
from pathlib import Path
from urllib.parse import quote, unquote

HERE = Path(__file__).resolve().parent
ROOT = HERE.parents[1]
sys.dont_write_bytecode = True
sys.path.insert(0, str(HERE.parent / "shared"))
import header as shared  # noqa: E402  (site/shared/header.py: the header, footer, and theme)
from header import REPO_URL, SECTIONS, relative  # noqa: E402

DOCS = ROOT / "docs"
OUT = ROOT / "site" / "_out" / "site"
WORK = ROOT / "site" / "_out" / "kelpto"
MERMAID = HERE / "mermaid"
DRAWN = ROOT / "site" / "_out" / "mermaid"
# How small a wide diagram may shrink to fit, before it scrolls sideways.
DIAGRAM_MIN_SCALE = 0.6
# The sanitizer's removals the docs mean, with their reasons.
REMOVALS = HERE / "removals.txt"
KELPTO_LIBS = ["kelpto-core", "kelpto-md", "kelpto-html", "kelpto"]
# The site's published address, which links to it (as the README's to
# the playground) are made relative to.
SITE_URL = "https://temperlang.dev/"
# The `stats` branch's files, raw (stats.yml commits them there).
STATS_URL = "https://raw.githubusercontent.com/temperlang/temper/stats/"
# Links to the repository's files outside the site go to REPO_URL, at a
# commit; the header's sections are SECTIONS (both from site/shared).
# Files at the top of the repository published as text, for the license links.
TEXT_FILES = ["COPYRIGHT", "NOTICE", "LICENSE-APACHE", "LICENSE-MIT", "LICENSE-CC-BY-SA-4.0"]
ALERTS = {"NOTE": "Note", "TIP": "Tip", "IMPORTANT": "Important", "WARNING": "Warning", "CAUTION": "Caution"}
# TextMate scopes to the stylesheet's classes, most specific first.
SCOPE_CLASSES = [
    ("comment", "c"),
    ("punctuation.section.embedded", "e"),
    ("string", "s"),
    ("constant.numeric", "n"),
    ("constant.language", "k"),
    ("entity.name.function.decorator", "d"),
    ("entity.name.function", "f"),
    ("entity.name.type", "t"),
    ("storage", "k"),
    ("keyword.operator", "o"),
    ("keyword", "k"),
]
GRAMMARS = {"temper": "source.temper", "tempermd": "text.html.markdown.temper"}
# Pygments' token types to the same classes, for other languages, most
# specific first: a token gets the first whose type it is or is under.
TOKEN_CLASSES = [
    ("Comment", "c"),
    ("Literal.String.Interpol", "e"),
    ("Literal.String", "s"),
    ("Literal.Number", "n"),
    ("Keyword.Type", "t"),
    ("Keyword", "k"),
    ("Operator.Word", "k"),
    ("Operator", "o"),
    ("Name.Decorator", "d"),
    ("Name.Function", "f"),
    ("Name.Class", "t"),
    ("Name.Tag", "k"),
    ("Name.Builtin", "t"),
    ("Generic.Prompt", "c"),
    ("Generic.Heading", "k"),
    ("Generic.Subheading", "k"),
    ("Generic.Inserted", "s"),
    ("Generic.Deleted", "e"),
]
# The blog, a submodule, and where a post's excerpt ends: a line of its
# own, kept through rendering as a paragraph of this word.
BLOG = ROOT / "blog"
MORE = re.compile(r"^<!-- more -->[ \t]*$", re.M)
MORE_WORD = "temper-blog-more"


# Tabs

# Alternatives, such as one example in several languages, shown one at a
# time: a bulleted list in a div of class `tabbed`, blank lines apart so
# the div and the list are each their own block:
#
#     <div class="tabbed">
#
#     - Python
#
#       ```py
#       ...
#       ```
#
#     </div>
#
# Each item's first paragraph (or, in a tight list, its text before its
# first block) is a tab's label; the rest is what the tab shows. On
# GitHub, and without scripts, it's a list of labeled alternatives; here
# each item becomes a pair, label and panel, in their own elements:
#
#     <div class="tabbed"><div class="tab-pair"><div class="tab-label">
#     Python</div><div class="tab-panel"><pre>...</pre></div></div></div>
#
# and tabs.js makes them tabs. A tabbed div that isn't one bulleted list,
# or an item missing a label or a panel, is a problem.
TABBED = re.compile(r'<div class="tabbed">')
BLOCK_START = re.compile(r"<(?:p|pre|ul|ol|div|table|blockquote|h[1-6]|figure|details|hr)\b")


def element_end(html_text: str, start: int, tag: str) -> int | None:
    """Where the `tag` element whose start tag is at `start` ends (past its
    end tag), counting nested ones; None if it doesn't."""
    depth = 0
    for m in re.finditer(rf"<(/?){tag}\b[^>]*>", html_text[start:]):
        depth += -1 if m.group(1) else 1
        if depth == 0:
            return start + m.end()
    return None


def tabbed(body: str, src: str, problems: list[str]) -> str:
    """Each tabbed div's list as label and panel pairs (TABBED)."""
    out, at = [], 0
    for m in TABBED.finditer(body):
        if m.start() < at:
            continue  # in a panel of one done, and done with it
        end = element_end(body, m.start(), "div")
        inner = body[m.end() : end - len("</div>")].strip() if end else ""
        whole = element_end(inner, 0, "ul") if inner.startswith("<ul>") else None
        if whole is None or inner[whole:].strip():
            problems.append(f"{src}: a tabbed div must hold one bulleted list, and nothing else, blank lines apart")
            continue
        pairs, ok, list_inner, i = [], True, inner[len("<ul>") : whole - len("</ul>")], 0
        while (li := list_inner.find("<li>", i)) >= 0:
            li_end = element_end(list_inner, li, "li")
            item = list_inner[li + len("<li>") : li_end - len("</li>")].strip()
            i = li_end
            if item.startswith("<p>"):
                close = item.index("</p>")
                label, panel = item[len("<p>") : close], item[close + len("</p>") :]
            else:
                block = BLOCK_START.search(item)
                label, panel = (item[: block.start()], item[block.start() :]) if block else (item, "")
            name = text_of(label)
            if not name or not panel.strip():
                problems.append(f"{src}: tab {name or len(pairs) + 1!r} needs " + ("a label, its first paragraph" if not name else "something to show after its label"))
                ok = False
            pairs.append(
                f'<div class="tab-pair"><div class="tab-label">{label.strip()}</div>'
                f'<div class="tab-panel">{tabbed(panel.strip(), src, problems)}</div></div>'
            )
        if ok:
            out.append(body[at : m.start()] + '<div class="tabbed">' + "".join(pairs) + "</div>")
            at = end
    return "".join(out) + body[at:]


# Inert blocks

# A fence tagged `temper inert` is Temper that isn't compiled as part of
# its file. GFM keeps only an info string's first word, so such a fence's
# info becomes this one word before rendering; its block is highlighted as
# Temper, tinted, and labeled "inert", as the VS Code extension shows it.
INERT_LANG = "temper-inert"
INERT_TITLE = "Not compiled as part of this file"
FENCE = re.compile(r"^([ \t]*)(`{3,}|~{3,})(.*)$")


def mark_inert(text: str) -> str:
    """`text` with each `temper inert` fence's info as INERT_LANG, finding
    fences as the literate split does; fences inside other fences, as in
    docs showing Markdown, are left alone."""
    lines = text.split("\n")
    fence = None
    for i, line in enumerate(lines):
        m = FENCE.match(line)
        if fence:
            if m and m.group(2)[0] == fence[0] and len(m.group(2)) >= len(fence) and not m.group(3).strip():
                fence = None
            continue
        if not m or (m.group(2)[0] == "`" and "`" in m.group(3)):
            continue
        fence = m.group(2)
        tags = m.group(3).split()
        if tags and tags[0] == "temper" and "inert" in tags:
            lines[i] = f"{m.group(1)}{m.group(2)}{INERT_LANG}"
    return "\n".join(lines)


# Building Kelpto


def build_kelpto(src: Path, temper: Path) -> Path:
    """Kelpto's libraries, built for Python by temper, in WORK; rebuilt
    only when they or temper change."""
    missing = [lib for lib in KELPTO_LIBS if not (src / lib / "config.temper.md").is_file()]
    if missing:
        sys.exit(f"build.py: no Kelpto at {src} (missing {', '.join(missing)}); pass --kelpto DIR")
    digest = hashlib.sha256()
    for lib in KELPTO_LIBS:
        for f in sorted((src / lib).rglob("*")):
            if f.is_file():
                digest.update(f.relative_to(src).as_posix().encode() + b"\0" + f.read_bytes())
    stat = temper.stat()
    digest.update(f"{temper.resolve()} {stat.st_size} {stat.st_mtime_ns}".encode())
    stamp = WORK / "stamp"
    py = WORK / "temper.out" / "py"
    if stamp.is_file() and stamp.read_text() == digest.hexdigest() and py.is_dir():
        return py
    shutil.rmtree(WORK, ignore_errors=True)
    WORK.mkdir(parents=True)
    for lib in KELPTO_LIBS:
        shutil.copytree(src / lib, WORK / lib)
    run = subprocess.run([str(temper), "build", "-b", "py", "-w", str(WORK)], capture_output=True, text=True)
    if run.returncode != 0 or not py.is_dir():
        sys.exit(f"build.py: temper build -b py failed for Kelpto:\n{run.stdout}{run.stderr}")
    stamp.write_text(digest.hexdigest())
    return py


class Kelpto:
    """GFM with raw HTML, rendered safely, through the built Kelpto."""

    def __init__(self, py: Path):
        for lib in sorted(py.iterdir()):
            sys.path.insert(0, str(lib))
        from kelpto import ParsedRawHtml, render_safe
        from kelpto_html import SanitizerPolicy
        from kelpto_md import MarkdownParser

        self.parser = MarkdownParser.gfm.with_raw_html_handler(ParsedRawHtml())
        self.render_safe = render_safe
        # Standard, plus the README's centered header and icon table.
        self.policy = SanitizerPolicy.standard.with_attributes("p", ["align"]).with_attributes("tr", ["valign"])

    def render(self, text: str) -> tuple[str, list[str]]:
        safe = self.render_safe(self.parser.parse(text), self.policy)
        # An anchor on a line of its own (RFC 689) is a paragraph to
        # CommonMark; keep the anchor, not the paragraph's space.
        html = re.sub(r'<p>(<a id="[^"]+"></a>)</p>', r"\1", safe.html)
        return html, [f"{r.kind} {r.name}" for r in safe.removals]


# Diagrams


class Diagrams:
    """Mermaid sources drawn as SVG, light and dark, by mermaid/render.mjs,
    cached in DRAWN."""

    THEMES = ["light", "dark"]

    def __init__(self, chromium: str | None):
        self.chromium = chromium
        self.svgs: dict[str, dict[str, tuple[str, str]]] = {}  # source: theme: (id, svg)
        self.drawn = 0
        self.cached = 0
        self.seconds = 0.0

    def install(self) -> str:
        """Installs the npm packages, if they changed; gives mermaid's version."""
        if shutil.which("node") is None or shutil.which("npm") is None:
            sys.exit("build.py: Mermaid diagrams need Node and npm; install them, or pass --no-diagrams")
        lock = json.loads((MERMAID / "package-lock.json").read_text())["packages"]
        installed = MERMAID / "node_modules" / ".package-lock.json"
        want = {k: v.get("version") for k, v in lock.items() if k and not v.get("optional")}
        have = json.loads(installed.read_text())["packages"] if installed.is_file() else {}
        if any(have.get(k, {}).get("version") != v for k, v in want.items()):
            print("build.py: npm ci in site/docs/mermaid", flush=True)
            subprocess.run(
                ["npm", "ci", "--ignore-scripts", "--no-audit", "--no-fund"], cwd=MERMAID, check=True, stdout=subprocess.DEVNULL
            )
        return lock["node_modules/mermaid"]["version"]

    def draw(self, sources: set[str]) -> None:
        started = time.monotonic()
        version = self.install()
        script = (MERMAID / "render.mjs").read_bytes()
        DRAWN.mkdir(parents=True, exist_ok=True)
        jobs, keep = [], set()
        for source in sorted(sources):
            for theme in self.THEMES:
                digest = hashlib.sha256(version.encode() + b"\0" + script + b"\0" + theme.encode() + b"\0" + source.encode())
                ident = f"mermaid-{digest.hexdigest()[:16]}"
                file = DRAWN / f"{ident}.svg"
                keep.add(file.name)
                self.svgs.setdefault(source, {})[theme] = (ident, str(file))
                if not file.is_file():
                    jobs.append({"id": ident, "theme": theme, "source": source, "out": str(file)})
        self.cached = 2 * len(sources) - len(jobs)
        self.drawn = len(jobs)
        if jobs:
            (DRAWN / "jobs.json").write_text(json.dumps(jobs))
            command = ["node", str(MERMAID / "render.mjs"), str(DRAWN / "jobs.json")]
            if self.chromium:
                command += ["--chromium", self.chromium]
            run = subprocess.run(command, capture_output=True, text=True)
            if run.returncode == 3:
                sys.exit(
                    f"build.py: no Chromium to draw Mermaid diagrams with:\n{run.stderr}"
                    "Pass --chromium PATH or set TEMPER_CHROMIUM; or install Playwright's, with\n"
                    "    (cd site/docs/mermaid && npx playwright-core install --only-shell chromium)\n"
                    "or pass --no-diagrams to show their source instead."
                )
            if run.returncode != 0:
                sys.exit(f"build.py: drawing Mermaid diagrams failed:\n{run.stdout}{run.stderr}")
        for f in DRAWN.glob("*.svg"):
            if f.name not in keep:
                f.unlink()
        for source, themes in self.svgs.items():
            for theme, (ident, file) in themes.items():
                themes[theme] = (ident, Path(file).read_text())
        self.seconds = time.monotonic() - started

    @staticmethod
    def inline(svg: str, ident: str, new: str, label: str) -> str:
        """An SVG ready to go in a page: its id `new`, its other ids under
        it (mermaid leaves some bare, such as node names, and repeats them),
        an image to assistive tech, labeled, and allowed to shrink only so
        far before it scrolls."""
        svg = svg.replace(ident, new)
        # Mermaid's own bookkeeping, unused here: the edges' points as
        # base64, and markers no edge points to (it adds a dozen to each).
        svg = re.sub(r'\sdata-(?:points|id|et|edge|from|to|type)="[^"]*"', "", svg)
        for marker in re.findall(r'<marker\b[^>]*\bid="([^"]+)"', svg):
            if f"url(#{marker})" not in svg:
                svg = re.sub(r'<marker\b[^>]*\bid="' + re.escape(marker) + r'".*?</marker>', "", svg, flags=re.S)
        for bare in sorted(set(re.findall(r'\bid="([^"]+)"', svg)) - {new}):
            if bare.startswith(new):
                continue
            refs = re.compile(r'(url\(#|href="#)' + re.escape(bare) + r'(?=[)"])')
            if refs.search(svg):
                svg = refs.sub(lambda m: m.group(1) + f"{new}-{bare}", svg)
                svg = svg.replace(f'id="{bare}"', f'id="{new}-{bare}"')
            else:
                svg = re.sub(r'\sid="' + re.escape(bare) + '"', "", svg)
        root = re.match(r"<svg\b[^>]*>", svg)
        assert root, "not an SVG"
        tag = re.sub(r'\s(role|aria-roledescription)="[^"]*"', "", root.group(0))
        tag = tag[:-1] + f' role="img" aria-label="{html.escape(label)}">'
        if m := re.search(r"max-width: ([\d.]+)px;", tag):
            least = round(float(m.group(1)) * DIAGRAM_MIN_SCALE)
            tag = tag.replace(m.group(0), m.group(0) + f" min-width: {least}px;")
        return Diagrams.rounded(tag + svg[root.end() :])

    GEOMETRY = re.compile(r'(\s(?:d|transform|viewBox|points|[xy][12]?|width|height|r[xy]?|c[xy])=")([^"]*)"')

    @staticmethod
    def rounded(svg: str) -> str:
        """Coordinates to two decimals, a tenth of a pixel at most, for
        half the size."""

        def number(m: re.Match) -> str:
            text = f"{float(m.group(0)):.2f}".rstrip("0").rstrip(".")
            return "0" if text == "-0" else text

        return Diagrams.GEOMETRY.sub(lambda m: m.group(1) + re.sub(r"-?\d+\.\d{3,}", number, m.group(2)) + '"', svg)


# Highlighting


class Highlighter:
    def __init__(self) -> None:
        sys.path.insert(0, str(ROOT / "editors" / "vscode"))
        from check_grammar import Tokenizer

        self.tokenizers = {lang: Tokenizer(scope) for lang, scope in GRAMMARS.items()}

    @staticmethod
    def css_class(scopes: list[str]) -> str | None:
        for scope in reversed(scopes):
            for prefix, cls in SCOPE_CLASSES:
                if scope == prefix or scope.startswith(prefix + "."):
                    return cls
        return None

    def highlight(self, lang: str, code: str) -> str | None:
        """`code` as HTML with spans, or None to leave it plain."""
        tokenizer = self.tokenizers.get(lang)
        if tokenizer is None:
            return self.pygments(lang, code)
        try:
            tokens = tokenizer.tokenize(code)
        except Exception:  # a grammar the small tokenizer can't follow
            return None
        out, at = [], 0
        # The tokenizer drops line breaks, so put them back from the source.
        for text, scopes in tokens:
            while code.startswith("\n", at) and not code.startswith(text, at):
                out.append("\n")
                at += 1
            if not code.startswith(text, at):
                return None
            cls = self.css_class(scopes)
            escaped = html.escape(text, quote=False)
            out.append(f'<span class="{cls}">{escaped}</span>' if cls else escaped)
            at += len(text)
        if code[at:].strip("\n"):
            return None
        out.append(code[at:])
        return "".join(out)

    def knows(self, lang: str) -> bool:
        """Whether a fence tagged `lang` can be highlighted: Temper's
        grammars, else Pygments has a lexer by that name."""
        from pygments.lexers import get_lexer_by_name
        from pygments.util import ClassNotFound

        if lang in self.tokenizers:
            return True
        try:
            get_lexer_by_name(lang)
            return True
        except ClassNotFound:
            return False

    def pygments(self, lang: str, code: str) -> str | None:
        """`code` highlighted by Pygments' lexer for `lang`, or None for
        a language it doesn't know, or one with nothing to highlight."""
        from pygments.lexers import get_lexer_by_name
        from pygments.token import string_to_tokentype
        from pygments.util import ClassNotFound

        try:
            lexer = get_lexer_by_name(lang, stripnl=False, ensurenl=False) if lang else None
        except ClassNotFound:
            lexer = None
        if lexer is None:
            return None
        types = [(string_to_tokentype(name), cls) for name, cls in TOKEN_CLASSES]
        runs: list[tuple[str | None, str]] = []  # adjacent tokens of a class as one
        for token, text in lexer.get_tokens(code):
            cls = next((cls for t, cls in types if token in t), None) if text.strip() else None
            if runs and runs[-1][0] == cls:
                runs[-1] = (cls, runs[-1][1] + text)
            else:
                runs.append((cls, text))
        if "".join(text for _, text in runs) != code:  # a lexer that changed the text isn't trusted
            return None
        if all(cls is None for cls, _ in runs):
            return None
        return "".join(
            f'<span class="{cls}">{html.escape(text, quote=False)}</span>' if cls else html.escape(text, quote=False)
            for cls, text in runs
        )


# Pages


def out_path(src: str) -> str:
    """Where a Markdown file, relative to ROOT, goes in the site."""
    if src == "README.md":
        return "index.html"
    if src.endswith("/README.md"):
        return src[: -len("README.md")] + "index.html"
    return src[: -len(".md")] + ".html"


def simple_yaml(lines: list[str], indent: int = 0, at: int = 0) -> tuple[dict | list | None, int]:
    """The YAML the blog uses, by indentation: mappings, lists of scalars,
    and plain scalars (`true` and `false` as booleans). Gives the value
    and the line after it."""
    value: dict | list | None = None
    while at < len(lines):
        line = lines[at]
        depth = len(line) - len(line.lstrip())
        if not line.strip() or line.lstrip().startswith("#"):
            at += 1
            continue
        if depth < indent:
            break
        item = line.strip()
        if item.startswith("- "):
            value = value if isinstance(value, list) else []
            value.append(yaml_scalar(item[2:]))
            at += 1
            continue
        key, _, rest = item.partition(":")
        value = value if isinstance(value, dict) else {}
        if rest.strip():
            value[key.strip()] = yaml_scalar(rest)
            at += 1
        else:
            value[key.strip()], at = simple_yaml(lines, depth + 1, at + 1)
    return value, at


def yaml_scalar(text: str) -> str | bool:
    text = text.strip()
    if text in ("true", "false"):
        return text == "true"
    return text[1:-1] if len(text) > 1 and text[0] == text[-1] and text[0] in "'\"" else text


def front_matter(text: str) -> tuple[dict, str]:
    """A Markdown file's `---` front matter, and the rest."""
    m = re.match(r"---\n(.*?)\n---\n", text, re.S)
    if not m:
        return {}, text
    return simple_yaml(m.group(1).splitlines())[0] or {}, text[m.end() :]


def post_slug(title: str) -> str:
    """mkdocs-material's default slug for a post: Python-Markdown's
    toc.slugify of its title."""
    text = unicodedata.normalize("NFKD", title).encode("ascii", "ignore").decode()
    return re.sub(r"[-\s]+", "-", re.sub(r"[^\w\s-]", "", text).strip().lower())


def text_of(fragment: str) -> str:
    return html.unescape(re.sub(r"<[^>]+>", "", fragment)).strip()


def slug(text: str) -> str:
    """GitHub's heading anchor, as compat/check_anchors.py makes it."""
    return re.sub(r"[^\w\- ]", "", text.strip().lower()).replace(" ", "-")


def md_anchors(text: str) -> set[str]:
    """A Markdown file's heading anchors, as GitHub makes them and as
    compat/check_anchors.py finds them."""
    found: set[str] = set()
    counts: dict[str, int] = {}
    fenced = False
    for line in text.splitlines():
        if line.startswith("```"):
            fenced = not fenced
        elif not fenced:
            # `<a id="x"></a>` anchors, alone or in a heading (RFC 689).
            found.update(re.findall(r'<a id="([^"]+)"></a>', line))
            if not (m := re.match(r"#{1,6}\s+(.*)", line)):
                continue
            heading = re.sub(r"</?a\b[^>]*>", "", m.group(1))
            base = slug(re.sub(r"\[([^\]]*)\]\([^)]*\)", r"\1", heading))
            n = counts.get(base, 0)
            counts[base] = n + 1
            found.add(base if n == 0 else f"{base}-{n}")
    return found


class Repo:
    """The repository at the commit the site is built from. Links to its
    files that aren't on the site go to them on GitHub at that commit, and
    are checked against git's objects for it, not over the network."""

    def __init__(self, rev: str | None):
        rev = rev or "HEAD"
        found = self.git("rev-parse", "--verify", "--quiet", f"{rev}^{{commit}}")
        if found.returncode != 0:
            sys.exit(f"build.py: no commit {rev} in the repository; pass --commit REV")
        self.commit = found.stdout.decode().strip()
        head = self.git("rev-parse", "--verify", "--quiet", "HEAD").stdout.decode().strip()
        changed = self.git("status", "--porcelain", "--untracked-files=no").stdout.strip()
        # Uncommitted changes, when linking to HEAD: they aren't at the links.
        self.dirty = self.commit == head and bool(changed)
        listed = self.git("ls-tree", "-r", "-t", "-z", "--full-tree", self.commit)
        if listed.returncode != 0:
            sys.exit(f"build.py: can't list the files at {self.commit}:\n{listed.stderr.decode()}")
        self.kinds = {"": "tree"}  # path to blob or tree (or commit, for a submodule)
        for entry in listed.stdout.decode().split("\0"):
            if entry:
                meta, _, path = entry.partition("\t")
                self.kinds[path] = meta.split()[1]
        self.links: list[tuple[str, str, str]] = []  # page, path, fragment

    @staticmethod
    def git(*args: str) -> subprocess.CompletedProcess:
        return subprocess.run(["git", "-C", str(ROOT), *args], capture_output=True)

    def url(self, path: str, fragment: str, src: str) -> str:
        """The GitHub address of `path` (from the repository's root) at the
        commit, with its fragment; noted for check()."""
        path = "" if path == "." else path
        self.links.append((src, path, fragment))
        kind = "blob" if self.kinds.get(path, "blob") == "blob" else "tree"
        return f"{REPO_URL}/{kind}/{self.commit}" + (f"/{quote(path)}" if path else "") + (f"#{fragment}" if fragment else "")

    def check(self) -> list[str]:
        """Each link's path exists at the commit, a line fragment is within
        its file, and a fragment on a `.md` file names a heading in it."""
        problems = []
        texts: dict[str, str] = {}
        for src, path, fragment in self.links:
            shown = f"{src}: {path or '.'}" + (f"#{fragment}" if fragment else "")
            kind = self.kinds.get(path)
            if kind is None:
                problems.append(f"{shown}: not in the repository at {self.commit[:12]}")
                continue
            if not fragment:
                continue
            if kind != "blob":
                problems.append(f"{shown}: a fragment on a directory")
                continue
            if path not in texts:
                texts[path] = self.git("cat-file", "blob", f"{self.commit}:{path}").stdout.decode(errors="replace")
            text = texts[path]
            lines = re.fullmatch(r"L(\d+)(?:-L(\d+))?", fragment)
            if path.endswith(".md"):
                if unquote(fragment) not in md_anchors(text):
                    problems.append(f"{shown}: no such heading")
            elif lines:
                first, last = int(lines.group(1)), int(lines.group(2) or lines.group(1))
                count = len(text.splitlines())
                if not 1 <= first <= last <= count:
                    problems.append(f"{shown}: not lines of the file, which has {count}")
            else:
                problems.append(f"{shown}: neither lines (#L12, #L10-L20) nor a heading in Markdown")
        return problems


def themed_picture(m: re.Match) -> str:
    """A `<picture>` whose dark image is chosen by `prefers-color-scheme`
    (as the blog's are), as two images the site's theme picks between,
    so the header's toggle switches them too; any other picture as is."""
    dark = re.search(r'<source\b[^>]*\bsrcset="([^"]*)"[^>]*\bmedia="\(prefers-color-scheme: dark\)"', m.group(1))
    img = re.search(r"<img\b[^>]*>", m.group(1))
    if not dark or not img:
        return m.group(0)
    light = img.group(0).replace("<img", '<img class="only-light"', 1)
    darker = re.sub(r'\bsrc="[^"]*"', f'src="{dark.group(1)}"', img.group(0)).replace("<img", '<img class="only-dark"', 1)
    return f"<picture>{light}{darker}</picture>"


class Site:
    def __init__(self, kelpto: Kelpto, highlighter: Highlighter, out: Path, diagrams: Diagrams | None, repo: Repo,
                 stats: Path | None = None):
        self.kelpto = kelpto
        self.stats = stats
        self.stats_files: set[str] = set()  # the `stats` branch's files the pages show
        self.repo = repo
        self.diagrams = diagrams
        self.highlighter = highlighter
        self.out = out
        self.sources = ["README.md"] + sorted(p.relative_to(ROOT).as_posix() for p in DOCS.rglob("*.md"))
        self.outside: list[str] = []  # links outside the repository, images not on the site, unknown authors, and malformed tabs
        self.posts, self.drafts = self.blog_posts()
        self.sources += ["blog/index.md", *self.posts]
        self.out_paths = {s: out_path(s) for s in self.sources} | {s: post["page"] for s, post in self.posts.items()}
        self.removed: list[str] = []
        self.titles: dict[str, str] = {}
        self.headings: dict[str, list[tuple[str, str]]] = {}  # h2s: id, text

    def blog_posts(self) -> tuple[dict[str, dict], int]:
        """The blog's published posts, newest first, by source: each one's
        text (without its front matter), page, date, and authors; and how
        many drafts were left out."""
        if not (BLOG / "index.md").is_file():
            sys.exit("build.py: no blog in blog/ (a submodule); run `git submodule update --init`")
        authors = (simple_yaml((BLOG / ".authors.yml").read_text().splitlines())[0] or {}).get("authors", {})
        posts, drafts = [], 0
        for f in sorted((BLOG / "posts").glob("*.md")):
            meta, text = front_matter(f.read_text())
            if meta.get("draft") is True:
                drafts += 1
                continue
            src = f.relative_to(ROOT).as_posix()
            title = re.search(r"^# (.+)$", text, re.M)
            if not title or "date" not in meta:
                sys.exit(f"build.py: {src} needs a `date` in its front matter and a `# Title`")
            day = date.fromisoformat(str(meta["date"])[:10])
            names = []
            for a in meta.get("authors") or []:
                if a not in authors:
                    self.outside.append(f"{src}: author {a} isn't in blog/.authors.yml")
                    continue
                name = html.escape(authors[a].get("name", a))
                names.append(f'<a href="{html.escape(authors[a]["url"])}">{name}</a>' if authors[a].get("url") else name)
            page = f"blog/{day:%Y/%m/%d}/{post_slug(title.group(1))}/index.html"
            text = MORE.sub(f"\n{MORE_WORD}\n", text, count=1)
            posts.append((day, src, {"text": text, "page": page, "date": day, "authors": names}))
        return {src: post for _, src, post in sorted(posts, reverse=True)}, drafts

    @staticmethod
    def byline(post: dict) -> str:
        day = post["date"]
        shown = f'<time datetime="{day.isoformat()}">{day:%B} {day.day}, {day.year}</time>'
        return f'<p class="byline">{" · ".join([shown, ", ".join(post["authors"])] if post["authors"] else [shown])}</p>'

    def blog_index(self, excerpts: dict[str, str]) -> str:
        """The blog's index's list of posts, newest first, with excerpts."""
        items = []
        for src, post in self.posts.items():
            href = relative(post["page"], "blog/index.html")
            items.append(
                f'<article class="post-summary"><h2><a href="{href}">{html.escape(self.titles[src])}</a></h2>'
                f'{self.byline(post)}{excerpts[src]}<p><a href="{href}">Continue reading</a></p></article>'
            )
        return "".join(items)

    # Links

    def target(self, href: str, src: str) -> tuple[str | None, str | None]:
        """A link's site address, relative to the site's root, with its
        fragment; or None and the repository path it named, when that isn't
        on the site."""
        path, hash_, fragment = href.partition("#")
        path = posixpath.normpath(posixpath.join(posixpath.dirname(src), unquote(path)))
        if path.startswith("../"):
            return None, path
        file = ROOT / path
        if file.is_dir() and (file / "README.md").is_file() and (path == "docs" or path.startswith("docs/")):
            path = posixpath.join(path, "README.md")
            file = ROOT / path
        tail = hash_ + fragment
        if path.startswith("docs/") and file.is_file():
            return (out_path(path) if path.endswith(".md") else path) + tail, None
        if path == "README.md":
            return "index.html" + tail, None
        if path in TEXT_FILES:
            return path + ".txt" + tail, None
        if path.startswith("blog/") and file.is_file():
            return self.out_paths.get(path, path) + tail, None
        return None, path

    def rewrite_links(self, body: str, src: str, page: str) -> str:
        def site_relative(href: str, github: bool = True) -> str | None:
            """A link's new href: on the site, relative; else to the
            repository on GitHub (if `github`); else None."""
            if href.startswith("#"):
                return href
            if href.startswith("/") and not href.startswith("//"):  # the blog's images
                href = SITE_URL + href[1:]
            if href.startswith(SITE_URL):
                path, hash_, fragment = href[len(SITE_URL) :].partition("#")
                return relative(path + "index.html" if not path or path.endswith("/") else path, page) + hash_ + fragment
            if re.match(r"[A-Za-z][A-Za-z0-9+.-]*:|//", href):
                return href
            target, outside = self.target(href, src)
            if target is None:
                if outside is None or outside.startswith("../") or not github:
                    return None
                return self.repo.url(outside, href.partition("#")[2], src)
            path, hash_, fragment = target.partition("#")
            return relative(path, page) + hash_ + fragment

        def anchor(m: re.Match) -> str:
            attrs, inner = m.group(1), m.group(2)
            found = re.search(r'\bhref="([^"]*)"', attrs)
            if not found:
                return m.group(0)
            href = html.unescape(found.group(1))
            new = site_relative(href)
            if new is None:
                self.outside.append(f"{src}: {href}: outside the repository")
                return inner
            attrs = attrs.replace(found.group(0), 'href="' + html.escape(new) + '"')
            return f"<a{attrs}>{inner}</a>"

        def image(m: re.Match) -> str:
            href = html.unescape(m.group(2))
            if self.stats and href.startswith(STATS_URL):
                self.stats_files.add(href[len(STATS_URL) :])
                return f'{m.group(1)}"{html.escape(relative("stats/" + href[len(STATS_URL) :], page))}"'
            new = site_relative(href, github=False)
            if new is None:
                self.outside.append(f"{src}: {href}: an image not on the site")
                return f'{m.group(1)}""'
            return f'{m.group(1)}"{html.escape(new)}"'

        body = re.sub(r"<a\b([^>]*)>(.*?)</a>", anchor, body, flags=re.S)
        body = re.sub(r'(<(?:img|source)\b[^>]*?\b(?:src|srcset)=)"([^"]*)"', image, body)
        return re.sub(r"<picture>(.*?)</picture>", themed_picture, body, flags=re.S)

    # Blocks

    CODE_BLOCK = re.compile(r'<pre><code(?: class="language-([^"]+)")?>(.*?)</code></pre>', re.S)

    def code_blocks(self, body: str, src: str) -> str:
        """Fences highlighted, and Mermaid drawn; a fence tagged with a
        language nothing here knows is a problem (in self.outside), not
        left plain, as a typo would be. An untagged fence is plain."""
        headings = [(h.end(), text_of(h.group(1))) for h in re.finditer(r"<h[1-6][^>]*>(.*?)</h[1-6]>", body, re.S)]
        used: dict[str, int] = {}

        def diagram(m: re.Match, code: str) -> str:
            heading = next((t for end, t in reversed(headings) if end <= m.start()), "")
            label = f"Diagram: {heading}" if heading else "Diagram"
            arts = []
            for theme, (ident, svg) in self.diagrams.svgs[html.unescape(code)].items():
                n = used.get(ident, 0)
                used[ident] = n + 1
                svg = Diagrams.inline(svg, ident, ident if n == 0 else f"{ident}-{n}", label)
                arts.append(f'<div class="diagram-art diagram-{theme}">{svg}</div>')
            return (
                f'<figure class="diagram">{"".join(arts)}'
                '<details class="diagram-source"><summary>Diagram source</summary>'
                f'<pre><code class="language-mermaid">{code}</code></pre></details></figure>'
            )

        def block(m: re.Match) -> str:
            lang, code = m.group(1) or "", m.group(2)
            if lang == "mermaid" and self.diagrams:
                return diagram(m, code)
            if lang == "mermaid":
                return (
                    '<figure class="diagram"><figcaption>Diagram, as Mermaid source</figcaption>'
                    f"<pre><code>{code}</code></pre></figure>"
                )
            if lang == INERT_LANG:
                lit = self.highlighter.highlight("temper", html.unescape(code))
                label = f'<span class="inert-label" title="{INERT_TITLE}">inert</span>'
                return f'<pre class="inert">{label}<code class="language-temper">{lit if lit is not None else code}</code></pre>'
            if lang and not self.highlighter.knows(html.unescape(lang)):
                self.outside.append(f"{src}: a fence tagged {html.unescape(lang)!r}, which names no language Pygments or Temper's grammars know")
            lit =self.highlighter.highlight(lang, html.unescape(code))
            cls = f' class="language-{lang}"' if lang else ""
            return f"<pre><code{cls}>{lit if lit is not None else code}</code></pre>"

        return self.CODE_BLOCK.sub(block, body)

    @staticmethod
    def logos(body: str) -> str:
        """The Temper logo, inline, so it follows the theme the reader
        picks, not only the system's."""

        def inline(m: re.Match) -> str:
            alt = re.search(r'\balt="([^"]*)"', m.group(0))
            width = re.search(r'\bwidth="(\d+)"', m.group(0))
            label = html.unescape(alt.group(1)) if alt else "Temper"
            return shared.logo(label, width.group(1) if width else None)

        return re.sub(r'<img\b[^>]*\bsrc="[^"]*temper-logo-text-auto\.svg"[^>]*>', inline, body)

    @staticmethod
    def alerts(body: str) -> str:
        """GitHub's alerts: a block quote starting `[!NOTE]` and the like."""
        marker = re.compile(r"<blockquote>\s*<p>\[!(" + "|".join(ALERTS) + r")\]\s*")
        while m := marker.search(body):
            depth, at = 1, m.end()
            for tag in re.finditer(r"<(/?)blockquote>", body[at:]):
                depth += -1 if tag.group(1) else 1
                if depth == 0:
                    end = at + tag.start()
                    break
            else:
                break
            kind = m.group(1)
            inner = re.sub(r"^</p>\s*", "", "<p>" + body[m.end() : end])
            inner = inner.removeprefix("<p></p>")
            head = f'<div class="alert alert-{kind.lower()}"><p class="alert-title">{ALERTS[kind]}</p>'
            body = body[: m.start()] + head + inner + "</div>" + body[end + len("</blockquote>") :]
        return body

    def heading_ids(self, body: str, src: str) -> str:
        counts: dict[str, int] = {}
        h2s: list[tuple[str, str]] = []

        def heading(m: re.Match) -> str:
            level, attrs, inner = m.group(1), m.group(2), m.group(3)
            text = text_of(inner)
            if src not in self.titles and level == "1":
                self.titles[src] = text
            base = slug(text)
            n = counts.get(base, 0)
            counts[base] = n + 1
            if "id=" in attrs:
                return m.group(0)
            ident = base if n == 0 else f"{base}-{n}"
            if level == "2":
                h2s.append((ident, text))
            return f'<h{level}{attrs} id="{ident}">{inner}<a class="hash" href="#{ident}" aria-label="Link to this section">#</a></h{level}>'

        body = re.sub(r"<h([1-6])([^>]*)>(.*?)</h\1>", heading, body, flags=re.S)
        self.headings[src] = h2s
        return body

    # Navigation

    def section_of(self, src: str) -> str | None:
        parts = src.split("/")
        if len(parts) > 2 and parts[0] == "docs" and parts[1] in dict(SECTIONS):
            return parts[1]
        return None

    def section_pages(self, section: str) -> list[str]:
        """A section's pages: its README first, then in the order the
        README links them, then the rest by path."""
        index = f"docs/{section}/README.md"
        pages = [s for s in self.sources if s.startswith(f"docs/{section}/")]
        order = [index]
        for href in re.findall(r"\]\(([^)\s#]+)", (ROOT / index).read_text()):
            target, _ = self.target(href, index)
            for s in pages:
                if target and out_path(s) == target and s not in order:
                    order.append(s)
        return order + [s for s in pages if s not in order]

    def overview(self) -> list[tuple[str, list[tuple[str, str]]]]:
        """docs/README.md's groups, for the sidebar: each `##` heading
        over a bulleted list, with each item's first link, as the page it
        leads to and the link's text. Headings without a list (questions,
        the license) aren't groups."""
        if hasattr(self, "_overview"):
            return self._overview
        index = "docs/README.md"
        by_out = {out: s for s, out in self.out_paths.items()}
        groups = []
        for part in re.split(r"^## ", (ROOT / index).read_text(), flags=re.M)[1:]:
            heading, _, rest = part.partition("\n")
            items = []
            for bullet in re.findall(r"^- (.*(?:\n  .*)*)", rest, re.M):
                link = re.search(r"\[([^\]]+)\]\(([^)\s]+)\)", bullet)
                target = self.target(link.group(2), index)[0] if link else None
                src = by_out.get((target or "").partition("#")[0])
                if src:
                    items.append((src, re.sub(r"[*_`]", "", link.group(1))))
            if items:
                groups.append((heading.strip(), items))
        self._overview = groups
        return groups

    def sidebar(self, src: str, page: str) -> str:
        """The blog's posts, on its pages; else docs/README.md's groups
        (overview), with the current section's other pages under the item
        that leads to its README, and the current page's headings under
        it."""

        def item(s: str, title: str, depth: int) -> str:
            current = ' aria-current="page"' if s == src else ""
            sub = ""
            if s == src and len(self.headings.get(s, [])) > 1:
                links = "".join(f'<li><a href="#{i}">{html.escape(t)}</a></li>' for i, t in self.headings[s])
                sub = f'<ul class="toc">{links}</ul>'
            return (
                f'<li class="depth-{min(depth, 3)}"><a href="{relative(self.out_paths[s], page)}"{current}>'
                f"{html.escape(title)}</a>{sub}</li>"
            )

        if src.startswith("blog/"):
            items = "".join(item(s, self.titles.get(s, s), 0) for s in ["blog/index.md", *self.posts])
            return f'<nav class="side" aria-label="Blog"><p class="side-title">Blog</p><ul>{items}</ul></nav>'
        groups = self.overview()
        listed = {s for _, items in groups for s, _ in items}
        section = self.section_of(src)
        index = f"docs/{section}/README.md" if section else None
        parts = []
        for heading, items in groups:
            lis = []
            for s, text in items:
                lis.append(item(s, text, 0))
                if s == index:
                    for other in self.section_pages(section):
                        if other not in listed:
                            depth = other.count("/") - 2 - (1 if other.endswith("/README.md") else 0)
                            lis.append(item(other, self.titles.get(other, other), 1 + max(depth, 0)))
            parts.append(f'<p class="side-group">{html.escape(heading)}</p><ul>{"".join(lis)}</ul>')
        overview = "docs/README.md"
        current = ' aria-current="page"' if src == overview else ""
        title = f'<a href="{relative(self.out_paths[overview], page)}"{current}>Documentation</a>'
        return f'<nav class="side" aria-label="Documentation"><p class="side-title">{title}</p>{"".join(parts)}</nav>'

    def page(self, src: str, body: str) -> str:
        page = self.out_paths[src]
        title = "Temper" if src == "README.md" else f"{self.titles.get(src, src)} · Temper"
        css = relative("assets/site.css", page)
        js = relative("assets/header.js", page)
        tabs = relative("assets/tabs.js", page)
        kelpto = 'Rendered by <a href="https://github.com/temperlang/kelpto">Kelpto</a>'
        extra = (kelpto,)
        if src.startswith("blog/"):
            extra = (f'Blog posts are licensed <a href="{relative("blog/LICENSE.txt", page)}">CC BY-NC-SA 4.0</a>', kelpto)
        before, side, layout = "", self.sidebar(src, page), "layout"
        if src == "README.md":  # the landing page: the docs' pages in a drawer, closed, so the page leads
            summary = '<summary title="Documentation"><span class="drawer-icon" aria-hidden="true"></span><span class="visually-hidden">Documentation</span></summary>'
            before, side, layout = f'<details class="side-drawer">{summary}{side}</details>', "", "layout home"
        return f"""<!doctype html>
<html lang="en">
<head>
<meta charset="utf-8">
<meta name="viewport" content="width=device-width, initial-scale=1">
<meta name="color-scheme" content="light dark">
<title>{html.escape(title)}</title>
<link rel="stylesheet" href="{css}">
<script src="{js}"></script>
<script src="{tabs}" defer></script>
</head>
<body>
<a class="skip" href="#content">Skip to the content</a>
{shared.header(page, self.section_of(src) or (shared.BLOG if src.startswith(shared.BLOG + "/") else None))}
<div class="{layout}">{before}
<main id="content" class="doc">
{body}
</main>
{side}
</div>
{shared.footer(page, self.repo.commit, extra)}
</body>
</html>
"""

    # Building

    def build(self) -> int:
        bodies = {}
        for src in self.sources:
            text = self.posts[src]["text"] if src in self.posts else (ROOT / src).read_text()
            body, removed = self.kelpto.render(mark_inert(text))
            self.removed += [f"{src}: {r}" for r in removed]
            bodies[src] = body
        if self.diagrams:
            self.diagrams.draw(
                {html.unescape(m.group(2)) for b in bodies.values() for m in self.CODE_BLOCK.finditer(b) if m.group(1) == "mermaid"}
            )
        excerpts = {}
        for src, body in bodies.items():
            page = self.out_paths[src]
            body = self.code_blocks(body, src)
            body = self.alerts(body)
            body = tabbed(body, src, self.outside)
            body = self.heading_ids(body, src)
            self.outside += leftover_markdown(body, src)
            if src in self.posts:
                # The excerpt: after the title, to the marker, else the first paragraph.
                after = body.partition("</h1>")[2]
                head, more, _ = after.partition(f"<p>{MORE_WORD}</p>")
                first = re.search(r"<p>.*?</p>", after, re.S)
                excerpt = head if more else first.group(0) if first else ""
                excerpts[src] = self.rewrite_links(excerpt, src, "blog/index.html")
                body = body.replace(f"<p>{MORE_WORD}</p>", "", 1).replace("</h1>", "</h1>" + self.byline(self.posts[src]), 1)
            body = self.rewrite_links(body, src, page)
            body = self.logos(body)
            body = re.sub(r"<table>", '<div class="table-wrap"><table>', body).replace("</table>", "</table></div>")
            bodies[src] = body
        bodies["blog/index.md"] += self.blog_index(excerpts)
        if self.out.exists():
            for child in self.out.iterdir():
                if child.name != "playground":  # built by site/playground/build.py
                    shutil.rmtree(child) if child.is_dir() else child.unlink()
        self.out.mkdir(parents=True, exist_ok=True)
        for src, body in bodies.items():
            dest = self.out / self.out_paths[src]
            dest.parent.mkdir(parents=True, exist_ok=True)
            dest.write_text(self.page(src, body))
        for f in DOCS.rglob("*"):
            if f.is_file() and f.suffix != ".md" and not f.name.endswith("~"):  # Emacs' backups
                dest = self.out / f.relative_to(ROOT)
                dest.parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(f, dest)
        for path in self.stats_files:  # a missing one fails the link check
            if self.stats and (self.stats / path).is_file():
                (self.out / "stats" / path).parent.mkdir(parents=True, exist_ok=True)
                shutil.copyfile(self.stats / path, self.out / "stats" / path)
        for name in TEXT_FILES:
            shutil.copyfile(ROOT / name, self.out / f"{name}.txt")
        if (BLOG / "images").is_dir():
            shutil.copytree(BLOG / "images", self.out / "blog" / "images")
        shutil.copyfile(BLOG / "LICENSE", self.out / "blog" / "LICENSE.txt")
        (self.out / "assets").mkdir(exist_ok=True)
        (self.out / "assets" / "site.css").write_text((HERE / "style.css").read_text() + "\n" + shared.CSS.read_text())
        shutil.copyfile(shared.JS, self.out / "assets" / "header.js")
        shutil.copyfile(HERE / "tabs.js", self.out / "assets" / "tabs.js")
        for icon in (HERE / "icons").glob("*.svg"):  # style.css's url()s, which the link check doesn't follow
            shutil.copyfile(icon, self.out / "assets" / icon.name)
        return len(bodies)


# Checking


def check_removals(removed: list[str], allowed_text: str) -> list[str]:
    """Removals (`PAGE: REMOVAL`, one per removal) not on the allow-list
    (removals.txt), and lines of the list that no longer match: each says
    so, as a problem."""
    problems = []
    allowed: dict[tuple[str, str], int | None] = {}
    line_re = re.compile(r"(\S+): (.+?)(?: x(\d+))?\s+#\s*\S.*")
    for n, line in enumerate(allowed_text.splitlines(), 1):
        if not line.strip() or line.startswith("#"):
            continue
        m = line_re.fullmatch(line.strip())
        if not m or (m.group(1) == "*" and m.group(3)):
            problems.append(f"site/docs/removals.txt:{n}: not `PAGE: REMOVAL [xN]  # why`")
            continue
        allowed[(m.group(1), m.group(2))] = None if m.group(1) == "*" else int(m.group(3) or 1)
    counts: dict[tuple[str, str], int] = {}
    for r in removed:
        page, _, what = r.partition(": ")
        counts[(page, what.strip())] = counts.get((page, what.strip()), 0) + 1
    for (page, what), k in sorted(counts.items()):
        if ("*", what) in allowed:
            continue
        want = allowed.get((page, what))
        if want != k:
            listed = f"{want} listed" if want else "not listed"
            problems.append(f"{page}: Kelpto's sanitizer removed {what} x{k} ({listed} in site/docs/removals.txt)")
    for (page, what), want in sorted(allowed.items()):
        if page == "*":
            if not any(w == what for _, w in counts):
                problems.append(f"site/docs/removals.txt: `*: {what}` matches nothing removed; remove it")
        elif (page, what) not in counts:
            problems.append(f"site/docs/removals.txt: `{page}: {what}` matches nothing removed; remove it")
    return problems

class LeftoverMarkdown(HTMLParser):
    """Markdown that reached a page as text, as it does inside a raw HTML
    block (`<figure>` with no blank line after it): images, links, bold,
    code, headings, and fences. Only text outside code, scripts, styles,
    and SVG is read, never attributes, and as written: a character
    reference (`&#93;(`) is how to mean the characters themselves."""

    SKIP = {"pre", "code", "script", "style", "svg", "textarea"}
    SIGNS = [
        ("an image", re.compile(r"!\[")),
        ("a link", re.compile(r"\]\([^()\s]*\)")),
        ("bold", re.compile(r"\*\*\S[^*]*\*\*")),
        ("code", re.compile(r"`[^`\n]+`")),
        ("a heading", re.compile(r"^#{1,6} \S", re.M)),
        ("a fence", re.compile(r"^(?:```|~~~)", re.M)),
    ]

    def __init__(self) -> None:
        super().__init__(convert_charrefs=False)
        self.skipping = 0
        self.run: list[str] = []  # text since the last tag
        self.found: list[str] = []

    def flush(self) -> None:
        text, self.run = "".join(self.run), []
        for what, sign in self.SIGNS:
            if m := sign.search(text):
                line = text[text.rfind("\n", 0, m.start()) + 1 :].split("\n", 1)[0].strip()
                self.found.append(f"{what}'s Markdown, not rendered: {line[:70]}{'…' if len(line) > 70 else ''}")
                return

    def handle_starttag(self, tag: str, attrs: list) -> None:
        self.flush()
        if tag in self.SKIP:
            self.skipping += 1

    def handle_endtag(self, tag: str) -> None:
        self.flush()
        if tag in self.SKIP and self.skipping:
            self.skipping -= 1

    def handle_data(self, data: str) -> None:
        if not self.skipping:
            self.run.append(data)

    def handle_entityref(self, name: str) -> None:
        self.handle_data("\0")  # stands for the reference, which no sign matches

    def handle_charref(self, name: str) -> None:
        self.handle_data("\0")


def leftover_markdown(body: str, src: str) -> list[str]:
    """Problems: Markdown in a page's body that wasn't rendered."""
    parser = LeftoverMarkdown()
    parser.feed(body)
    parser.close()
    parser.flush()
    return [f"{src}: {f}" for f in parser.found]


def check(out: Path) -> tuple[list[str], int, list[str]]:
    """Every relative href, src, and srcset in the site leads to a file,
    and every fragment to an id in it, on the docs and blog pages and the
    playground's page (its header and About). Gives the problems, the
    links checked, and what wasn't checked (the playground, when it isn't
    built)."""
    pages = {p: p.read_text() for p in out.rglob("*.html") if "playground" not in p.relative_to(out).parts[:1]}
    if (play := out / "playground" / "index.html").is_file():
        pages[play] = play.read_text()
    ids = {p: set(re.findall(r'\bid="([^"]+)"', t)) for p, t in pages.items()}
    problems, skipped, count = [], [], 0
    for page, text in pages.items():
        where = page.relative_to(out).as_posix()
        for href in re.findall(r'\b(?:href|src|srcset)="([^"]*)"', text):
            href = html.unescape(href)
            if re.match(r"[A-Za-z][A-Za-z0-9+.-]*:|//", href):
                continue
            count += 1
            path, _, fragment = href.partition("#")
            path = path.partition("?")[0]  # the playground's cache busting
            target = (page.parent / unquote(path)).resolve() if path else page
            if target.is_dir():
                target = target / "index.html"
            if not target.is_relative_to(out.resolve()):
                problems.append(f"{where}: {href}: outside the site")
            elif not target.exists():
                if target.relative_to(out.resolve()).parts[0] == "playground":
                    skipped.append(f"{where}: {href}")
                else:
                    problems.append(f"{where}: {href}: no such file")
            elif fragment and target.suffix == ".html" and unquote(fragment) not in ids.get(target, set()):
                if target in ids or target.relative_to(out.resolve()).parts[0] != "playground":
                    problems.append(f"{where}: {href}: no such heading")
    return problems, count, skipped


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n\n")[0])
    parser.add_argument("--out", type=Path, default=OUT, help="the site's root (default site/_out/site)")
    parser.add_argument("--kelpto", type=Path, default=ROOT.parent / "kelpto", help="a Kelpto checkout")
    parser.add_argument("--temper", type=Path, help="temper (default target/release/temper, else target/small/temper)")
    parser.add_argument("--chromium", help="Chromium to draw diagrams with (default $TEMPER_CHROMIUM, else Playwright's)")
    parser.add_argument("--no-diagrams", action="store_true", help="show Mermaid diagrams' source, not drawn")
    parser.add_argument(
        "--commit", default=os.environ.get("GITHUB_SHA"), help="the commit repository links go to (default $GITHUB_SHA, else HEAD)"
    )
    parser.add_argument("--stats", type=Path, help="a checkout of the stats branch, for its charts")
    args = parser.parse_args()
    started = time.monotonic()
    temper = args.temper or next(
        (p for p in (ROOT / "target/release/temper", ROOT / "target/small/temper") if p.is_file()), None
    )
    if temper is None or not temper.is_file():
        sys.exit("build.py: no temper; run `cargo build --release -p tempest`, or pass --temper BIN")
    sys.dont_write_bytecode = True
    py = build_kelpto(args.kelpto.resolve(), temper)
    built = time.monotonic()
    diagrams = None if args.no_diagrams else Diagrams(args.chromium)
    repo = Repo(args.commit)
    site = Site(Kelpto(py), Highlighter(), args.out.resolve(), diagrams, repo, args.stats)
    n = site.build()
    rendered = time.monotonic()
    problems, count, skipped = check(args.out.resolve())
    problems = site.outside + repo.check() + check_removals(site.removed, REMOVALS.read_text()) + problems
    print(f"build.py: {n} pages in {args.out} (Kelpto {built - started:.1f} s, pages {rendered - built:.1f} s)")
    if diagrams:
        print(f"build.py: {len(diagrams.svgs)} Mermaid diagrams, light and dark: {diagrams.drawn} drawn, {diagrams.cached} cached ({diagrams.seconds:.1f} s)")
    else:
        print("build.py: Mermaid diagrams shown as source (--no-diagrams)")
    print(f"build.py: the blog's posts: {len(site.posts)} published, {site.drafts} drafts left out")
    paths = {path for _, path, _ in repo.links}
    print(f"build.py: {len(repo.links)} links to {len(paths)} repository files not on the site, to {REPO_URL} at {repo.commit[:12]}, checked in git")
    if repo.dirty:
        print(f"build.py: the working tree has uncommitted changes; repository links go to HEAD, {repo.commit[:12]}, without them")
    if site.removed:
        kinds: dict[str, int] = {}
        for r in site.removed:
            kind = r.split(": ", 1)[1].strip()
            kinds[kind] = kinds.get(kind, 0) + 1
        listed = ", ".join(f"{k} {n}" for k, n in sorted(kinds.items(), key=lambda x: -x[1]))
        print(f"build.py: Kelpto's sanitizer removed {len(site.removed)} things ({listed}), each checked against site/docs/removals.txt")
    if skipped:
        print(f"build.py: {len(skipped)} links into playground/ not checked (it isn't built here)")
    for p in problems:
        print(f"build.py: {p}", file=sys.stderr)
    print(f"build.py: {count + len(repo.links)} links checked, {len(problems)} problems")
    return 1 if problems else 0


if __name__ == "__main__":
    sys.exit(main())
