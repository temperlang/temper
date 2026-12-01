# Formatting rules

`temper fmt` ([command line](cli.md#fmt)) lays out Temper code in one
standard style. It has no options and no line width: it sets the
spaces, and keeps your line breaks, except in lists and blocks.

## Spacing

One space goes around operators, after commas, semicolons, and colons,
inside `{ }`, and between a `}` and a word (`} else`); none goes inside
`( )` and `[ ]`, or between a called name and `(`, except after `if`,
`while`, `for`, `when`, `catch`, and `fn`, which take one (`if (ok)`,
but `f(ok)`), whatever they name. Words such as `return` and `is` keep
their space as written, as do `;;;`, a marker's `:`, and empty braces
(`{}`), but runs of spaces and tabs become one.

```temper inert
let x:Int=f( a ,b )+1;          // before
let x: Int = f(a, b) + 1;       // after
if(ok){go()}                    // before
if (ok) { go() }                // after
let p = {x:1, y :2};            // before
let p = { x: 1, y: 2 };         // after
```

Each operator's spacing is declared in the parser's operator table:
around an infix operator, after a prefix one, before a postfix one,
inside brackets. Followers space as themselves (the `,` in `extends A,
B`). Space before `<` always stays as written, as it decides
whether `<` may be an angle bracket.

| Spacing | Operators |
|---|---|
| One space around, or inside | `=>`, `->`, `=`, `+=`, `-=`, `*=`, `/=`, `%=`, `&=`, `^=`, `\|=`, `&&=`, `\|\|=`, `<<=`, `>>=`, `>>>=`, `??`, `\|\|`, `&&`, `==`, `!=`, `===`, `!==`, `=~`, `!~`, `<`, `<=`, `>`, `>=`, `\|`, `^`, `&` (infix), `<<`, `>>`, `>>>`, `+` (infix), `-` (infix), `*` (infix), `/`, `%`, `~` (infix), `**`, `{ }`, `\{ }` |
| None around, after, or inside | `@`, `< >`, `::`, `++`, `--`, `+` (prefix), `-` (prefix), `!`, `~` (prefix), `&` (prefix), `*` (prefix), `...`, `?`, `.`, `?.`, `..`, `( )`, `[ ]`, `\`, `\( )`, `${ }` |
| None before, one after | `;`, `,`, `:` (label), `:` (type) |
| As written (a run of spaces and tabs becomes one) | `;;;`, `;;`, `:` (marker), `given`, `return`, `throw`, `yield`, `of`, `case`, `orelse`, `extends`, `implements`, `forbids`, `supports`, `throws`, `in`, `instanceof`, `is`, `as`, `await`, `new` |

No space goes just inside a string's `${ }`, as in Kotlin, Python's
f-strings, and JavaScript's template literals; one over several lines
keeps its line breaks. Quasi-quotes space, indent, and lay out lists as
their plain brackets do (`\(a + b)`, `\{ f(x) }`).

```temper inert
"hi, ${ name }, ${ f({ a: 1 }) }"   // before
"hi, ${name}, ${f({ a: 1 })}"       // after
```

## Indentation and continuations

Each bracket level indents two spaces.

```temper inert
if (ok) {
go();       // before
}
if (ok) {
  go();     // after
}
```

A line that continues a statement indents two spaces from the
statement's first line. One that starts a statement doesn't, as a
`{ x }` block on the line after a whole call `f(a)` does (the line break
ends the call, so the block isn't its argument), or the statement on the
line after a label (`outer:`). A line starting with `;` or `,`, as
after a multi-quoted string, lines up with the statement or item it
ends, as a close bracket lines up with its open bracket's line.

```temper inert
let ready = loaded &&
            checked;     // before
let ready = loaded &&
  checked;               // after
outer:
  for (;;) { f() }       // before
outer:
for (;;) { f() }         // after
```

Two kinds of continuation line indent four spaces instead, to stand
apart from what follows:

- In a header (a class's, interface's, function's, or function
  literal's, before the `{` of its body), from the line the header
  starts on. A comma between supertypes (`extends A,` then `B` on the
  next line) continues the header too.
- In parentheses whose contents start on the `(` line, as a
  condition's do, from that line. With a line break right after the
  `(`, the contents start a line of their own, and their continuations
  indent two from it, as above.

Brackets opened on such a line indent their contents from it, but a
header's body indents from the header's first line.

```temper inert
let parse(text: String): Int
throws Bubble {          // before
  0
}
let parse(text: String): Int
    throws Bubble {      // after
  0
}
run(fn (x: Int): Int
    throws Bubble {      // after, in brackets too
  x
});
if (ready &&
  checked) {             // before
  go();
}
if (ready &&
    checked) {           // after
  go();
}
if (
  ready &&
    checked              // after, with a break after `(`
) {
  go();
}
```

## Blank lines

Blank lines stay as you wrote them, but never more than one in a row
(at a `.temper.md` code block's start and end too), and none at the
start of a file. Trailing spaces go, after comments too, and a file
ends with one line break, unless it has nothing but space: then it's
empty. A file's line breaks stay its own: in a file
with CRLF line breaks, the ones `fmt` adds are CRLF too.

```temper inert
let a = 1;


let b = 2;   // before: two blank lines

let a = 1;

let b = 2;   // after: one
```

## Lists

Lists are arguments, parameters, list and object literals, and type
arguments. Grouping parentheses, as in `(a + b)`, are lists too, of one
item, as is an index in brackets, as in `items[i]`. Your line breaks and trailing comma choose their layout:

- No line break after the open bracket: all on one line.
- A line break after the open bracket: the items together on one line
  of their own.
- A trailing comma, with the items written on one line: one item per
  line. With the items written over several lines, as in a table, the
  list keeps its line breaks, with spacing and indentation tidied.

```temper inert
f(a,
  b);        // before
f(a, b);     // after

f(
  a,
  b
);           // before
f(
  a, b
);           // after

f(a, b,);    // before
f(
  a,
  b,
);           // after

let codes = [
    0x41, 0x42, 0x43,
  0x44,
];           // before
let codes = [
  0x41, 0x42, 0x43,
  0x44,
];           // after
```

`fmt` never adds or removes a comma, so to put a list back on one line,
delete its trailing comma. To tidy a list with a trailing comma that's
written over several lines into one item per line, format it twice:
without the trailing comma (its items join onto one line), then with it
again. An item may span lines; the next item starts on the line it ends.

```temper inert
foo(fn {
  body();
},
  b);        // before
foo(fn {
  body();
}, b);       // after
```

A list keeps its line breaks where moving one could change meaning, or
isn't `fmt`'s to move: with a comment, a `// fmt: off` region, or
`.temper.md` prose between its items, an item that must end its line
(a multi-quoted string, whose comma then starts the next line) or
starts with `<`, or in a string's `${ }`. Otherwise a comma starting a
line joins the item before it, as any break between items does, unless
the list keeps its line breaks for its trailing comma. What the items
are never matters. To keep a table's aligned columns, wrap it in
`// fmt: off` ([below](#turning-it-off)).

## Blocks

Brackets hold lists or blocks. A block, `{ }` holding statements, is
on one line, or puts each statement on a line of its own, so none hides
at the end of another's line. In a block over several lines, `fmt`
breaks the line:

- after the `{`, or after a function literal's `=>`, so its header stays
  where it is;
- after a `;` with the next statement on its line;
- before the `}`.

As a list's lone item may span lines between its brackets, a block's
only statement may hug its braces: starting on the `{` line (after the
header, if any) and ending on the `}` line. Object literals are lists,
and the `;`s in a `for` header don't end statements. The top level of a
file or code block over several lines puts each statement on a line of
its own too.

```temper inert
let f(): Void { a();
  b(); }               // before
let f(): Void {
  a();
  b();
}                      // after

run { x => a(); b()
}                      // before
run { x =>
  a();
  b()
}                      // after

let g(): Int { do {
  a()
} orelse 0 }           // stays: its only statement hugs
```

## What it never changes

- Line breaks, except in lists and blocks.
- Comments' text, apart from trailing spaces. A comment on its own line
  indents like the code around it. A block comment over several lines
  moves as a unit, every line by as much as its start moves (whether it
  starts its line or follows code), keeping its layout (commented-out
  code, a diagram, tabs inside it); it stays where it is if moving left
  would take from a line more indentation than all its lines share
  exactly with what's before the comment on its first line.
- Strings, `\u{ }` runs included (a space there is part of a code
  point). The space before a multi-quoted string's margins (`"`, `~`,
  `:`) is indentation, never content: margins go under a `"""` that
  starts its line, else one step past the line (`let s = """`); a `:`
  code line opening a block (`:for (...) {`) indents the lines after it
  one more step, up to the `:` line closing it (`:}`), with no space
  after a `:` margin, as what follows is code. Comments on lines of
  their own between its lines line up with its margins. The `,`, `;` or `)`
  after the string starts its own line, lined up with what it ends.
- Prose in `.temper.md` files: only Temper code blocks change.

A doc comment over several lines, `/** ... */`, is the one exception:
its text stays, but its framing is `fmt`'s. Its star gutter lines up
one column past the `/`, and lines without one gain it (` * `, or a
bare ` *` on a blank line), keeping their text after the indentation
they share, so what the doc says, and its indentation inside, doesn't
change. A `*` indented more than a line without one is a bullet, part
of the text. A doc comment on one line stays as it is.

```temper inert
/**
  Adds two numbers.

  For example:
      sum(1, 2)
*/                     // before
/**
 * Adds two numbers.
 *
 * For example:
 *     sum(1, 2)
 */                    // after
```

## Turning it off

Lines between a `// fmt: off` and a `// fmt: on`, each a comment on a
line of its own, stay exactly as written, as for a table aligned in
columns; the two comments indent like any other. The region ends at
its `// fmt: on` or where the brackets around it close, whichever is
first, or else at the end of the file or, in `.temper.md`, of its code
block. Only those exact comments count: `//fmt: off` and
`/* fmt: off */` don't, and a `// fmt: on` with no region to end is an
ordinary comment.

```temper inert
// fmt: off
let sizes = [
  "small",   1,
  "large", 100,
];
// fmt: on
```

## What it refuses

Code that doesn't parse is left as written, with an error, as is a
file with a carriage return not followed by a line feed (a line break to
some editors but not to Temper; `fmt` takes `\n` and `\r\n`), a
`.temper` file starting with a byte-order mark (which the compiler
doesn't take either), or brackets nested more than 256 levels deep
(which no real code reaches, and whose indentation would grow the
output with the square of the input). `fmt`
also checks its own work: if formatting would change a file's tokens,
comments, or parse tree, it leaves the file alone and says so. A bug
that stops formatting a file costs only that file: `fmt` reports it and
goes on.

Each file is written whole or not at all: the formatted text goes to a
new file beside it, with its permissions, which then replaces it. A
file with other hard links is written in place instead, so they all
see the change, as is one another user owns (so it stays theirs) or
one in a directory where no file can be added. A read-only file is an
error, as is a name that isn't UTF-8 under a directory named. A file
named twice is formatted once.

## What it leaves out

Under a directory, `fmt` skips `temper.out`, `temper.keep`, hidden
directories, and what `.gitignore` and `.temperignore` files list, as
`build` does ([ignore files](cli.md#ignore-files)). It skips symbolic
links too, to files as to directories, so a link in a checkout can't
make it write outside; a link named on the command line formats the
file it links to.

To keep more as written, such as a golden test's input or code that
doesn't parse on purpose, list it in a file of gitignore patterns and
name it with `--ignorefile`. A directory named that it lists is skipped
too (but not its own directory, where its patterns start); a file named
on the command line is formatted all the same. For a check in CI, with
this `.fmtignore`:

```gitignore
# Golden inputs, kept as written
tests/inputs/
# Code that doesn't parse, on purpose
/examples/errors.temper.md
```

```sh
temper fmt --check --ignorefile .fmtignore
```

## In editors

The [language server](editors.md) formats with the same code, a whole
document or the lines of a range, and the VS Code extension formats on
save by default. To turn that off, set the standard
`editor.formatOnSave` to `false` for `[temper]` (and
`[temper-markdown]`, for `.temper.md` files) in your settings. In
Restricted Mode, for a workspace you haven't trusted, the extension
doesn't run, so neither does formatting.

When it refuses a file, it leaves it as written and says why, except
for code that doesn't parse, whose syntax error already shows as a
diagnostic.
