# Formatting rules

`temper fmt` ([command line](cli.md#fmt)) lays out Temper code in one
standard style. It has no options and no line width: it sets the
spaces, and keeps your line breaks, except in lists and blocks. Beyond
space, it only removes extra `;`s, which are errors: those with no
statement before them, as in `f();;`. One style saves teams time,
ending debates in review over whitespace and line breaks.

## Spacing

One space goes around operators, words such as `is` and `orelse` too,
after prefix words such as `return` and `yield`, before punctuation too
(`return (x)`, `yield ()`, `is (T) ->`), after commas, semicolons, and
colons, inside `{ }` and before it (`foo {}`), between decorators
(`@a @b`), and between a closing bracket or postfix operator and a word
(`} else`, `@D(1) let`); none goes inside `( )` and `[ ]`, between a
tagged string and its tag (`raw"a"`), or before a call's `(` or an
index's `[` (`f(a)(b)`, `x[0]`, `f { x }(y)`, which call and index with
space too), except after `if`, `while`, `for`, `when`, `catch`, and
`fn`, which take one (`if (ok)`, but `f(ok)`), whatever they name. After
a `.` or `?.`, a word is a member's name, so its call hugs as any call
does (`x.if(y)`). `;;;`, a marker's `:`, empty braces (`{}`), and
the space between two `;`s (as `; ; ;` mustn't become `;;;`) stay as
written, a run of spaces and tabs becoming one.

Space next to a comment stays as written, but at least one space goes
before a `//` comment after code (`a(); // c`). Extra space before a
comment is kept, to help line up comments, but `fmt` doesn't keep them
lined up when it respaces the code before them. Space is never added or
removed where the tokens would then lex differently: `- -x` keeps its
space. A quoted name hugs its `nym`: `` nym `a` `` becomes `` nym`a` ``.

```diff
-let x:Int=f( a ,b )+1;
+let x: Int = f(a, b) + 1;
-if(ok){go()}
+if (ok) { go() }
-let p = {x:1, y :2};
+let p = { x: 1, y: 2 };
-let b = xs [i]is T;
+let b = xs[i] is T;
-return(x);
+return (x);
```

Each operator's spacing is declared in the parser's operator table:
around an infix operator, after a prefix one, before a postfix one,
inside brackets. Followers space as themselves (the `,` in `extends A,
B`). Whether space comes before `<` always stays as written, as it
decides whether `<` may be an angle bracket.

| Spacing | Operators |
|---|---|
| One space around, after, or inside | `=>`, `given`, `of`, `->`, `or`, `return`, `throw`, `yield`, `case`, `=`, `+=`, `-=`, `*=`, `/=`, `%=`, `&=`, `^=`, `\|=`, `&&=`, `\|\|=`, `<<=`, `>>=`, `>>>=`, `orelse`, `extends`, `implements`, `forbids`, `supports`, `throws`, `??`, `\|\|`, `&&`, `==`, `!=`, `===`, `!==`, `=~`, `!~`, `<`, `<=`, `>`, `>=`, `in`, `instanceof`, `is`, `as`, `\|`, `^`, `&` (infix), `<<`, `>>`, `>>>`, `+` (infix), `-` (infix), `*` (infix), `/`, `%`, `~` (infix), `**`, `await`, `{ }`, `\{ }`, `new` |
| None around, after, or inside | `@`, `< >`, `::`, `++`, `--`, `+` (prefix), `-` (prefix), `!`, `~` (prefix), `&` (prefix), `*` (prefix), `...`, `?`, `.`, `?.`, `..`, `( )`, `[ ]`, `\`, `\( )`, `${ }` |
| None before, one after | `;`, `,`, `:` (label), `:` (type) |
| As written (a run of spaces and tabs becomes one) | `;;;`, `:` (marker) |

No space goes just inside a string's `${ }`, as in Kotlin, Python's
f-strings, and JavaScript's template literals; one over several lines
keeps its line breaks. Quasi-quotes space, indent, and lay out lists as
their plain brackets do (`\(a + b)`, `\{ f(x) }`).

```diff
-"hi, ${ name }, ${ f({ a: 1 }) }"
+"hi, ${name}, ${f({ a: 1 })}"
```

## Indentation and continuations

Each bracket level indents two spaces, up to 256 levels (far past real
code); lines nested deeper indent no further. Lines `fmt` adds, as in a
list laid out one item per line, get that indentation too, so very
deeply nested code can still grow.

```diff
 if (ok) {
-go();
+  go();
 }
```

A line that continues a statement indents two spaces from the
statement's first line. One that starts a statement doesn't, as a
`{ x }` block on the line after a whole call `f(a)` does (the line break
ends the call, so the block isn't its argument), or the statement on the
line after a label (`outer:`). A line starting with `;` or `,`, as
after a multi-quoted string, lines up with the statement or item it
ends, as a close bracket lines up with its open bracket's line.

```diff
 let ready = loaded &&
-            checked;
+  checked;
 outer:
-  for (;;) { f() }
+for (;;) { f() }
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

```diff
 let parse(text: String): Int
-throws Bubble {
+    throws Bubble {
   0
 }
 if (ready &&
-  checked) {
+    checked) {
   go();
 }
```

A header in brackets indents the same, and a line break right after
`(` gives the usual two:

```temper inert
run(fn (x: Int): Int
    throws Bubble {
  x
});
if (
  ready &&
    checked
) {
  go();
}
```

## Blank lines

Blank lines stay as you wrote them, but never more than one in a row
(at a `.temper.md` code block's start and end too), none at the
start of a file, and none between the items of a list that's on one
line ([below](#lists)). Trailing spaces go, after comments too, and a file
ends with one line break, unless it has nothing but space: then it's
empty. A file's line breaks stay its own: in a file
with CRLF line breaks, the ones `fmt` adds are CRLF too.

```diff
 let a = 1;

-
 let b = 2;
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

```diff
-f(a,
-  b);
+f(a, b);

 f(
-  a,
-  b
+  a, b
 );

-f(a, b,);
+f(
+  a,
+  b,
+);

 let codes = [
-    0x41, 0x42, 0x43,
+  0x41, 0x42, 0x43,
   0x44,
 ];
```

A `when` body's arms are a list too, but one written over several
lines, with or without a trailing comma, gets one arm per line, rather
than keeping its line breaks or putting the arms together on one line.
An arm's cases (`1 or 2 or 3 -> "few",`) stay together on its line, or,
if written over lines, indented under the arm's start. With comments between arms, it keeps
its line breaks, as other lists do.

Blank lines between items go when the items join onto one line; those
before the first item and after the last stay. An empty list keeps its
line break, if it has one.

`fmt` never adds or removes a comma, so to put a list back on one line,
delete its trailing comma. To tidy a list with a trailing comma that's
written over several lines into one item per line, format it twice:
without the trailing comma (its items join onto one line), then with it
again. An item may span lines; the next item starts on the line it ends.

```diff
 foo(fn {
   body();
-},
-  b);
+}, b);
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

```diff
-let f(): Void { a();
-  b(); }
+let f(): Void {
+  a();
+  b();
+}

-run { x => a(); b()
+run { x =>
+  a();
+  b()
 }
```

This one stays as it is, as its only statement hugs its braces:

```temper inert
let g(): Int { do {
  a()
} orelse 0 }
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
- Prose in `.temper.md` files: only Temper code blocks change, the
  ones the compiler reads as code (indented, untagged, or tagged
  `temper` but not `inert`).

A doc comment over several lines, `/** ... */`, is the one exception:
its text, as the compiler reads it, stays, but its framing is `fmt`'s.
Its star gutter lines up one column past the `/`, and lines without one
gain it (` * `, or a bare ` *` on a blank line); a last line of only
stars, a box's bottom edge, stays. The compiler reads a
`*` as a gutter only where every line between the first and last has
one, lined up; any other `*` is part of the text, as a Markdown bullet
is, and stays there, after the new gutter:

```diff
 /**
-  Options:
-  * fast
-*/
+ * Options:
+ * * fast
+ */
```

A doc comment that a gutter would change, as one with text on its last
line and no lines between, moves as other block comments do, or stays
where it is if moving would change it too. A doc
comment on one line stays as it is.

```diff
 /**
-  Adds two numbers.
-
-  For example:
-      sum(1, 2)
-*/
+ * Adds two numbers.
+ *
+ * For example:
+ *     sum(1, 2)
+ */
```

## Turning it off

Lines between a `// fmt: off` and a `// fmt: on`, each a comment on a
line of its own, stay exactly as written, as for a table aligned in
columns, but for extra `;`s, which go; the two comments indent like any
other. The region ends at its `// fmt: on` or where the brackets around
it close, whichever is first, or else at the end of the file or, in
`.temper.md`, of its code block. Only those exact comments count:
`//fmt: off` and `/* fmt: off */` don't, and a `// fmt: on` with no
region to end is an ordinary comment.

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
doesn't take either). `fmt` also checks its own work: if formatting
would change a file's tokens, other than removing extra `;`s, or its
comments or parse tree, it leaves the file alone and says so. A bug that
stops formatting a file costs only that file: `fmt` reports it and goes
on.

Each file is written whole or not at all: the formatted text goes to a
new file beside it, with its permissions, which then replaces it. A
file with other hard links is written in place instead, so they all
see the change, as is one with another owner or group than a new file
would get (so it keeps them) or one in a directory where no file can be
added. On Windows, a file's own access control lists aren't kept by the
replacement (best effort). A read-only file is an
error, as is a name that isn't UTF-8 under a directory named. A file
named twice is formatted once.

## What it leaves out

Under a directory, `fmt` skips `temper.out`, `temper.keep`, hidden
directories, and what `.gitignore` and `.temperignore` files list, as
`build` does ([ignore files](cli.md#ignore-files)), and anything that
isn't a regular file, as a named pipe. It skips symbolic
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
