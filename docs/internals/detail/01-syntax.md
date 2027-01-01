# Syntax in detail

[`temper-syntax`](../../../crates/temper-syntax/src/lib.rs) turns source
text into the tree the settle loop rewrites. It's the first stage, it has
no dependencies, and it knows nothing of what `let` or `if` mean. This
page is the long companion to [1. Syntax](../01-syntax.md): the decisions
behind each step, the main types and functions, the tests that pin them,
and what's weak. For Temper's syntax itself, see
the [syntax reference](../../language/syntax.md).

## Contents

- [The pipeline and its data](#the-pipeline-and-its-data)
- [Decisions](#decisions)
  - [Port Kotlin's front end step by step](#port-kotlins-front-end-step-by-step)
  - [One tree type, in flat arrays](#one-tree-type-in-flat-arrays)
  - [Two copies: the parse tree and the working tree](#two-copies-the-parse-tree-and-the-working-tree)
  - [Keywords are names, and almost everything is an operator](#keywords-are-names-and-almost-everything-is-an-operator)
  - [Token adapters as separate passes](#token-adapters-as-separate-passes)
  - [Bracket recovery](#bracket-recovery)
  - [Missing operators](#missing-operators)
  - [Errors as values, and bounded depth](#errors-as-values-and-bounded-depth)
  - [Call joins rewritten before macros](#call-joins-rewritten-before-macros)
  - [A file's tree copied into the library](#a-files-tree-copied-into-the-library)
  - [Literate files and NFKC without dependencies](#literate-files-and-nfkc-without-dependencies)
- [The steps, type by type](#the-steps-type-by-type)
- [Tests](#tests)
- [Known weaknesses and planned changes](#known-weaknesses-and-planned-changes)

## The pipeline and its data

Each step is a function from one value to the next. Nothing is shared or
global, so any step can run alone, which the small tools and the tests
rely on.

```mermaid
flowchart TD
  src["&str: source"] -->|"find_blocks (.temper.md only)"| blocks["Vec&lt;Block&gt;: code and paragraphs"]
  src --> lex["lex"]
  blocks --> lex
  lex -->|"Vec&lt;Token&gt;"| adapt["adapt: strings, brackets, ;, call joins, modifiers"]
  adapt -->|"Adapted: PTokens and comments"| parse["parse: operator precedence"]
  parse -->|"Parsed: operator Tree, never changed"| grammar["Grammar: PEG-style productions"]
  grammar -->|"events"| lift["Lift"]
  lift -->|"Ast: Call, Block, Decl, Fun, names, values"| module["build_module: block, metadata, call joins"]
  module -->|"Ast"| add["Library::add_file: copy into the library's arena"]
```

[`parse`](../../../crates/temper-syntax/src/parse.rs) runs the lexer and
the adapters itself, and
[`build_module`](../../../crates/temper-syntax/src/module.rs) runs the
grammar step, so the frontend calls just those two, in
[`add_file`](../../../crates/temper-frontend/src/library.rs).

| Step | Lines | Kotlin Temper counterpart |
|---|---|---|
| Literate split | ~820 | `MarkdownSupport`, commonmark-java |
| Lexer | ~1,530 | `lexer/Lexer.kt` |
| Token adapters and bracket recovery | ~1,320 | `parser/TokenSourceAdapter.kt` (no recovery) |
| Parser and operator table | ~1,580 | `parser/Parse.kt`, `OperatorStack.kt`, `lexer/Operator.kt` |
| Grammar step | ~4,600 | `astbuild/Grammar.kt`, `Combinator.kt`, `Lift.kt` |
| Module step | ~180 | `frontend/parse/ParseStage.kt` |

## Decisions

### Port Kotlin's front end step by step

**Chosen:** each step is a port of Kotlin Temper's, keeping its
structure: the same lexer states, the same adapters in the same order,
the same operator table and `canNest` rules, and the grammar's
productions one method each, with Kotlin's definition in the doc
comment ([`Grammar`](../../../crates/temper-syntax/src/grammar.rs)).

**Alternatives:**

- One new parser straight to the working tree, as
  [notes/size-and-speed.md](../../../notes/size-and-speed.md) first
  planned ("no separate CST, AST or grammar DSL", 4–6k lines).
- A parser generator (lalrpop, tree-sitter) or a lossless-tree library
  (rowan).

**Pros:** every step could be compared with Kotlin's on every input, so
"the same program" was checked, not hoped for: scripts and fuzzers
diffed tokens, parse trees, and grammar trees against Kotlin on all of
Temper's, Chromarite's, and Ordable's sources, and on random edits of
them, until Kotlin Temper was replaced (2026-12-07). Error messages match
Kotlin's word for word ("Expected a TopLevel here"). Kotlin's language
quirks (call joins, multi-quoted strings, modifier words) come along
without being rediscovered.

**Cons:** size. The crate is about 12.7k lines against the 4–6k
planned, and the grammar step alone is a third of it. It parses twice,
operator tree then grammar, as Kotlin does. And it copied Kotlin's
decisions along with its bugs; the two kept on purpose for the
comparisons were fixed once those ended.

**Why:** compatibility is the first requirement, and a faithful port is
the cheapest way to prove it. The grammar can be simplified later, once
Kotlin is no longer the reference, with the trees the compat scripts
print as the safety net. This compiler's choice; not something the team asked
for.

### One tree type, in flat arrays

**Chosen:** one [`Tree`](../../../crates/temper-syntax/src/tree.rs) type,
a struct of arrays: `kinds`, `spans`, `first_child`, `child_count`,
`data`, and one shared `children` array. A node is a
[`NodeId`](../../../crates/temper-syntax/src/tree.rs), a `u32`. Payloads
that only some nodes have (names, values, origins, diagnostics) live in
side tables keyed by the id or the node's `data` index.
[`NodeKind`](../../../crates/temper-syntax/src/tree.rs) covers the parse
tree (`Op`, `Token`), the grammar step (`Call`, `Block`, `Decl`, `Fun`,
names, `Value`, `Error`), and the core constructs the settle loop
reduces everything to (`Let`, `Fn`, `If`, `Loop`, and so on).

**Alternatives:** an object per node with child pointers, as Kotlin
Temper's `Tree` classes are (`fundamentals/.../value/Tree.kt`: a `Tree`
per node, a `TEdge` per child edge, back-pointers through `incoming`,
and a shared `Document`); or an enum tree with `Box`ed children.

**Pros:** few allocations, contiguous memory, no back-pointers to keep
right, and cheap copies. A rewrite ([`Tree::replace`](../../../crates/temper-syntax/src/tree.rs))
appends a new child range and leaves the old one as garbage, freed with
the arena, so a macro never frees nodes one at a time and an old
`NodeId` never dangles. Peak memory to settle every functional test is
about 12 MiB.

**Cons:** garbage builds up during settling, since replaced child ranges
are never reused. Node kinds from three stages share one enum, so a
parse-only kind can appear where the settle loop expects core
constructs; the settle loop treats that as `unreachable!`. A node has no
parent link; passes that need one build their own (typing's `parents`).

**Why:** the design's main bet on speed and memory
([notes/design.md](../../../notes/design.md), section 3). This compiler's
choice.

### Two copies: the parse tree and the working tree

**Chosen:** [`Parsed`](../../../crates/temper-syntax/src/parse.rs) keeps
the operator tree, every lexer token (comments and space included), the
adapted tokens, and the names of words, and is never changed. The grammar
step builds a second tree, the [`Ast`](../../../crates/temper-syntax/src/ast.rs),
whose every node has an *origin*, the parse node it came from.

**Alternatives:** one lossless tree that later stages annotate (rowan
style); or dropping the parse tree once the grammar step is done.

**Pros:** formatting, outlines, hover, and docs read a tree shaped like
the source, while the settle loop rewrites its copy freely. Origins give
every settled node a way back to source for spans and the editor.

**Cons:** two trees per file in memory, plus the per-library copy
([below](#a-files-tree-copied-into-the-library)), and two token lists
in each `Parsed`: the lexer's and the adapters'.

**Why:** the language server and the playground need the parse tree,
and the settle loop needs to rewrite in place. This compiler's choice,
matching Kotlin's CST and AST split in spirit.

### Keywords are names, and almost everything is an operator

**Chosen:** the lexer and parser know no keywords. The one table in
[`operators!`](../../../crates/temper-syntax/src/operator.rs) gives each
operator its precedence, arity, and token, and calls (`f(x)`), blocks
(`f { }`), and declarations (juxtaposed words) are operators too. The
grammar step then gives everything one of a few shapes, where `if` is
just a callee. What a name means comes later, from macros.

This is Temper's design, not this compiler's: Kotlin Temper parses the same
way, and the language relies on it for user-defined control flow.
This compiler keeps two small word lists Kotlin has too: modifier words such
as `public` and `var`, which the adapter turns into decorators
(`MODIFIERS` in [`adapt`](../../../crates/temper-syntax/src/adapt.rs)),
and `return`, `throw`, and `yield`, which the lexer lets precede a regex
literal.

### Token adapters as separate passes

**Chosen:** [`adapt`](../../../crates/temper-syntax/src/adapt.rs) runs
six steps in order, each over the whole token list, most returning a new
`Vec`: comment grouping, string fixing, bracket recovery, semicolon
insertion, call joins, and word pairing.

**Alternative:** Kotlin's `TokenSourceAdapter` is a streaming token
source with lookahead, one token at a time.

**Pros:** each step is short, readable, and testable on its own, and
their order is visible in one function.

**Cons:** five copies of the token vector per file. The adapters take
about 12 of the 57 ms that lexing and parsing all 815 corpus files took
(notes/size-and-speed.md, "Measured so far"), and one streaming pass is
the first idea listed there for speed.

**Why:** clarity first, while matching Kotlin exactly; speed later.

### Bracket recovery

**Chosen:** [`balance`](../../../crates/temper-syntax/src/balance.rs), an
adapter step of this compiler's own. Only when brackets don't balance, it
closes an unclosed `(` or `[` at the nearest plausible place (a line at
or left of the opener's, a `{` that starts a body, a `;` outside
`for (...)`), drops an unmatched closer, matches a `}` by indentation
when an inner one is missing, and closes a `<` or `</` still open at a
close bracket (real or added), `;`, `{`, or the end with a `>`. A `<`
touching the word on its left opens an angle bracket, never less-than.
The lexer marks a `>` as a closer when a `<` is open inside the
innermost other bracket, so the `>` in `List<f(a > b)>` is greater-than
and `>=` there stays whole. Each fix is a
[`BracketError`](../../../crates/temper-syntax/src/balance.rs), which the
grammar step turns into a diagnostic: at the `<` for an angle,
suggesting `a < b` for `a<b`, and at the gap otherwise.

**Alternatives:** none, as in Kotlin, where one missing `)` makes the
rest of the file one "Expected a TopLevel here"; or error productions
in the grammar.

**Pros:** one bad bracket stays one local error, so the rest of the
file still parses, types, and runs, which matters most while typing in
an editor. Balanced input is untouched, so it can't change a correct
program.

**Cons:** heuristics. A guess can be wrong (the closer goes in the wrong
place), and then the follow-on errors are odd. There's no fuzzer
comparing recovery with an intended fix, only properties.

**Why:** errors as values end to end. This compiler's choice (2026-11-06),
recommended for Kotlin too
([notes/kotlin-differences.md](../../../notes/kotlin-differences.md),
"Bracket recovery").

### Missing operators

**Chosen:** where an operand ends a statement or argument (a `let`'s
initializer, an assignment's right side, an argument, and after
`return`), two operands side by side with no operator between them,
as `let part = cents  100;`, keep their statement.
[`operand`](../../../crates/temper-syntax/src/grammar.rs) keeps the
first and makes the rest one error at the stray one, "Expected an
operator or `;` before `100`", in a block with the error first, so it
fails where it runs but has the first operand's type. Not after
`a<b, c>`, where `<` and `>` were likely comparisons, nor in names.

**Alternatives:** Kotlin's grammar, which drops the whole statement
("Expected a TopLevel here"), so `part` is undeclared and every later
use is another error; or the block in source order, first operand then
error, whose type would be unknown.

**Pros:** one error, where the fix goes, and later uses of `part` are
typed. Only reached where Kotlin's grammar fails, so correct input
parses as before.

**Cons:** a guess: in a formal (`let f(x Int)`, missing a `:`), the
message names an operator, and the function is still lost.

**Why:** errors as values, as for bracket recovery. This compiler's choice
(2026-11-09), recommended for Kotlin too
([notes/kotlin-differences.md](../../../notes/kotlin-differences.md),
"Missing operators").

### Errors as values, and bounded depth

**Chosen:** no step fails. A bad character is an `Error`
[`Token`](../../../crates/temper-syntax/src/lex.rs); a missing closer is
a zero-width synthetic token; an operator with too few or too many
operands stays in the tree with a
[`ParseError`](../../../crates/temper-syntax/src/parse.rs); parts the
grammar can't match become an `Error` node with a
[`Diagnostic`](../../../crates/temper-syntax/src/ast.rs). Operands nested
more than [`MAX_DEPTH`](../../../crates/temper-syntax/src/grammar.rs)
(1000) deep are an error too, and the parse tree is flattened without
recursion ([`flatten`](../../../crates/temper-syntax/src/ast.rs)). A
bare `=` used as a value (RFC 698's `assignment-values`, [below](#known-weaknesses-and-planned-changes))
still parses as an assignment, so it types on, its error reported, and
fails only where it runs.

**Pros:** every file gives a tree, so later stages always have something
to check and run. No input overflows the stack, in wasm either, where
Kotlin overflows at about 300 nested calls.

**Cons:** later passes over the working tree still recurse (typing's
checks, the interpreter), so the commands and tests run the compiler on
a thread with a 64 MiB stack. The 1000 limit covers what the grammar
builds, not what macros add later.

Where Kotlin's grammar takes exponential time on nesting such as
`((((x))))`, because an alternative parses a whole operand and then
fails after it, four productions (`prefix`, `infix`, `tagged_string`,
and `decoration`) check the failing condition first, with the same
results.

### Call joins rewritten before macros

**Chosen:** the adapter puts a synthetic `callJoin:` between a `}` and a
following word, so `} else {` continues a call. Then
[`rewrite_call_joins`](../../../crates/temper-syntax/src/module.rs), as
the rest of Kotlin's `ParseStage` does, turns what follows into a
function that passes it all on: `if (a) { b } else { c }` becomes
`if(a, fn { b }, \else, fn (f#0) { f#0(fn { c }) })`. The temporary
`f#0` comes from [`Names::temporary`](../../../crates/temper-syntax/src/names.rs),
never interned, so no source name can clash with it. For documentation
([`Genre`](../../../crates/temper-syntax/src/module.rs)), the join is
just dropped.

**Pros:** the tree matches Kotlin's after its parse stage, so macros
see what they always have.

**Cons:** the delegating function is overhead for every macro that reads
it: `if` and the others read the arguments it passes on rather than
calling it, as Kotlin does ([`macros`](../../../crates/temper-frontend/src/macros.rs),
header). A shape the grammar could give directly is built and then
taken apart.

### A file's tree copied into the library

**Chosen:** [`add_file`](../../../crates/temper-frontend/src/library.rs)
parses and builds each file's [`Ast`](../../../crates/temper-syntax/src/ast.rs)
in its own small arena, then copies every node into the library's one
[`Tree`](../../../crates/temper-syntax/src/tree.rs), shifting spans by
the file's base (so a span alone says which file it's in), re-interning
each name into the library's [`Names`](../../../crates/temper-syntax/src/names.rs),
and re-pointing values and error nodes.

**Alternative:** build the grammar step's output straight into the
library's arena, which notes/size-and-speed.md lists as an idea.

**Pros:** temper-syntax stays independent of the library (it has no
dependencies at all), and its trees are complete values the tools and
tests can print.

**Cons:** each word is interned three times: into the `Parsed`'s names,
into a clone of them in the grammar step, and into the library's. The
whole tree is copied once more. The copy is part of the 34–38 ms that
settling added for 818 files when last measured.

### Literate files and NFKC without dependencies

**Chosen:** [`find_blocks`](../../../crates/temper-syntax/src/literate.rs)
is a small CommonMark block scanner of this compiler's own, giving the same
ranges as Kotlin's commonmark-java. [`nfkc`](../../../crates/temper-syntax/src/nfkc.rs)
checks identifiers against tables generated from the JDK (Unicode
15.0.0 for Java 21), now kept as source. A word that isn't in NFKC stays
a word, so what's around it parses, with an error at it naming, as
U+XXXX, the code point from which it isn't NFKC: no table of NFKC forms
to suggest one, which would cost about 30 KB.

**Pros:** no dependencies, so the crate builds anywhere, wasm included,
and stays small. Kotlin's exact behavior, quirks included, where a crate
would differ.

**Cons:** two specs' worth of edge cases to keep right by hand. Code in
a block quote is prose here (Kotlin agreed in #632), and fenced code
that its list item or block quote ends keeps its last line, which Kotlin
takes as the closing fence; NFKC is checked for every word past ASCII,
where Kotlin skips Latin-1 ones.

## The steps, type by type

### Literate split

- [`find_blocks`](../../../crates/temper-syntax/src/literate.rs) gives a
  [`Block`](../../../crates/temper-syntax/src/literate.rs) per code block
  or paragraph, in byte ranges.
- [`is_temper_code`](../../../crates/temper-syntax/src/literate.rs)
  decides which blocks are code: untagged, or tagged `temper` and not
  `inert`, and not in a block quote.

The lexer calls it, for a [`SourceKind`](../../../crates/temper-syntax/src/lex.rs)
of `Markdown`, and lexes prose as comments, plus one synthetic doc comment
per paragraph, so prose next to a declaration can document it: the
frontend's [`docs`](../../../crates/temper-frontend/src/docs.rs) picks
what documents each declaration, as Kotlin Temper does.

### Lexer

- [`lex`](../../../crates/temper-syntax/src/lex.rs) returns a `Vec` of
  [`Token`](../../../crates/temper-syntax/src/lex.rs): a
  [`TokenKind`](../../../crates/temper-syntax/src/lex.rs), a byte span,
  an optional [`Synthetic`](../../../crates/temper-syntax/src/lex.rs) (an
  inserted closer, or a paragraph), whether it may be a bracket, and an
  optional [`LexError`](../../../crates/temper-syntax/src/lex.rs).
- A token holds no text: its text is the source in its span, so tokens
  are small and `Copy`; [`Token::text`](../../../crates/temper-syntax/src/lex.rs)
  handles the synthetic ones.
- The [`Lexer`](../../../crates/temper-syntax/src/lex.rs) is a state
  machine ([`Mode`](../../../crates/temper-syntax/src/lex.rs)) over a
  stack of open delimiters ([`Opener`](../../../crates/temper-syntax/src/lex.rs)).
  The stack decides whether the next characters are code or string
  content, through one table, [`transition`](../../../crates/temper-syntax/src/lex.rs).

### Token adapters

- [`adapt`](../../../crates/temper-syntax/src/adapt.rs) gives
  [`Adapted`](../../../crates/temper-syntax/src/adapt.rs): the parser's
  tokens ([`PToken`](../../../crates/temper-syntax/src/adapt.rs), which
  add where their text is and whether they may be prefix or infix),
  grouped [`Comment`](../../../crates/temper-syntax/src/adapt.rs)s, and
  the bracket errors.
- The steps, in order: [`fix_strings`](../../../crates/temper-syntax/src/adapt.rs),
  [`fix_brackets`](../../../crates/temper-syntax/src/adapt.rs) (calling
  [`balance`](../../../crates/temper-syntax/src/balance.rs)),
  [`insert_semicolons`](../../../crates/temper-syntax/src/adapt.rs),
  [`insert_call_joins`](../../../crates/temper-syntax/src/adapt.rs), and
  [`pair_words`](../../../crates/temper-syntax/src/adapt.rs).

### Parser

- [`parse`](../../../crates/temper-syntax/src/parse.rs) keeps a stack
  of partly built nodes. For each token,
  [`place`](../../../crates/temper-syntax/src/parse.rs) decides whether
  it continues a node (a close bracket, a follower like the `,` in
  `extends A, B`), takes the top as its left operand, starts a node, or
  joins a run of value tokens, by precedence and the special cases in
  [`can_nest`](../../../crates/temper-syntax/src/parse.rs).
- Scans down the stack skip runs of elements that look the same to
  `can_nest`, so long chains that nest to the right, like `&&` or
  `else if`, parse in linear time.
- [`check_arity`](../../../crates/temper-syntax/src/parse.rs) records a
  [`ParseError`](../../../crates/temper-syntax/src/parse.rs) for a node
  with the wrong number of operands, and keeps it.
- The table: [`Operator`](../../../crates/temper-syntax/src/operator.rs)
  and its [`Info`](../../../crates/temper-syntax/src/operator.rs), made
  by [`operators!`](../../../crates/temper-syntax/src/operator.rs).

### Grammar step

- [`build`](../../../crates/temper-syntax/src/ast.rs) flattens the parse
  tree into [`Part`](../../../crates/temper-syntax/src/grammar.rs)s (an
  open part per operator node, its tokens and children, then a close
  part), runs the [`Grammar`](../../../crates/temper-syntax/src/grammar.rs)
  from its [`root`](../../../crates/temper-syntax/src/grammar.rs)
  production, and lifts the resulting
  [`Event`](../../../crates/temper-syntax/src/grammar.rs)s into a tree
  ([`Lift`](../../../crates/temper-syntax/src/ast.rs)).
- Productions match parts PEG-style; a failed alternative truncates the
  event list ([`attempt`](../../../crates/temper-syntax/src/grammar.rs)).
  Events start a tree, add a leaf, finish a tree with its kind
  ([`Fin`](../../../crates/temper-syntax/src/grammar.rs)), swap the last
  two trees (so a callee comes first in `x + y`), or mark parts as an
  error.
- Values are [`Value`](../../../crates/temper-syntax/src/ast.rs)s:
  numbers ([`unpack_number`](../../../crates/temper-syntax/src/unpack.rs)),
  strings ([`unpack_string`](../../../crates/temper-syntax/src/unpack.rs)),
  symbols like `\word`, and the few builtins the grammar names directly
  ([`Builtin`](../../../crates/temper-syntax/src/ast.rs)), such as
  `desugarOperation` and `stringExpr`.

### Module step

- [`build_module`](../../../crates/temper-syntax/src/module.rs) wraps the
  code in a block, converts the metadata after `;;;` to
  [`Json`](../../../crates/temper-syntax/src/module.rs), and rewrites call
  joins.

### Printing

- [`write_tree`](../../../crates/temper-syntax/src/print.rs) and
  [`write_ast`](../../../crates/temper-syntax/src/print.rs) print trees as
  the overview page shows them, for tests and for the tools
  [`lex-tokens.rs`](../../../crates/temper-syntax/src/bin/lex-tokens.rs),
  [`parse-tree.rs`](../../../crates/temper-syntax/src/bin/parse-tree.rs),
  and [`ast-tree.rs`](../../../crates/temper-syntax/src/bin/ast-tree.rs).

## Tests

| What | Where | Covers |
|---|---|---|
| Lexer cases | `tests/kotlin-lexer-tests.cases` (98), `kotlin-token-cluster-tests.cases` (62), `edge-cases.cases` (45) | Tokens, many taken from Kotlin's own tests |
| Parser cases | `tests/parse/*.cases` (200) | Operator trees, adapters, multi-quoted strings |
| Grammar cases | `tests/ast/*.cases` (263) | Grammar trees and diagnostics, 194 from Kotlin's `BuildTreeTest` |
| Module cases | `tests/module/*.cases` (22) | Call joins, metadata, documentation genre |
| Property fuzzers | [`lex.rs`](../../../crates/temper-syntax/tests/lex.rs), [`parse.rs`](../../../crates/temper-syntax/tests/parse.rs), [`ast.rs`](../../../crates/temper-syntax/tests/ast.rs) | Random edits of every case: spans in bounds and covering children, every token in the tree once and in order, origins valid, no node reached twice, parsing twice gives the same tree |
| Deep input | `deep_and_nested_inputs_parse` in [`parse.rs`](../../../crates/temper-syntax/tests/parse.rs) | 400 nested calls, a 1000-term sum, and Kotlin's exponential cases, on a normal stack |
| Linear time | `parsing_time_grows_linearly` in [`linear_time.rs`](../../../crates/temper-syntax/tests/linear_time.rs), `long_lists_parse_in_linear_work` in [`parse.rs`](../../../crates/temper-syntax/src/parse.rs) | Right-nesting chains, many literate code blocks, and long lists, at two sizes |
| NFKC | `matches_the_jdk` in [`nfkc.rs`](../../../crates/temper-syntax/tests/nfkc.rs); `first_unnormalized_code_points` in [`nfkc`](../../../crates/temper-syntax/src/nfkc.rs) | The tables against the JDK's answers; the code point errors name |
| Missing operators | "missing operator" cases in `tests/ast/edge-cases.cases`; `missing_operator_keeps_the_statement` in [`settle.rs`](../../../crates/temper-frontend/tests/settle.rs); `compiles_with_a_missing_operator` in [`temper-wasm`](../../../crates/temper-wasm/src/lib.rs) | One error at the stray operand; the declaration kept and typed, its later uses no errors |
| Bracket recovery | `balance` unit tests; `bracket_recovery_stays_local` in [`settle.rs`](../../../crates/temper-frontend/tests/settle.rs); `compiles_with_narrow_syntax_errors` in [`temper-wasm`](../../../crates/temper-wasm/src/lib.rs) | Each fix's error and place; later declarations still typed and run |

Cases are snapshot tests: `UPDATE_SNAPSHOTS=1` rewrites the expected
output, to be reviewed as a diff.

**What they don't cover:**

- The property fuzzers check structure, not meaning: a wrong but
  well-formed tree passes. Only the cases catch that. (The comparisons
  with Kotlin Temper's lexer, parser, and grammar step were dropped
  with Kotlin Temper, on 2026-12-07.)
- Nothing checks that bracket recovery guesses the place a person would
  fix.

## Known weaknesses and planned changes

- **Speed is untuned.** The grammar step is a straight port of Kotlin's
  combinators, trying alternatives in turn, and costs about as much as
  the parser. Ideas, in notes/size-and-speed.md: dispatch on the next
  part's operator, keep values out of events until lifting, one
  streaming adapter pass, and building straight into the library's
  arena.
- **Size against the plan:** about 12.7k lines against 4–6k. With Kotlin
  no longer the reference, the parse tree and the grammar step could
  merge into one parser that builds the working tree, with the cases
  as the check.
- **Names interned three times** per word, and each file's tree copied
  once more into the library ([above](#a-files-tree-copied-into-the-library)).
- **Strings in the grammar's output:** symbols such as `\else` and
  `callJoin:` are interned names that later stages compare by text
  (`self.lib.names.get(n) == "label"` and the like). That's how
  decorators come to be matched by name in the settle loop
  ([settle loop, decorators](02-settle-loop.md#decorators-matched-by-name)).
- **Deliberate differences from Kotlin:** multi-quoted strings, spans
  that cover all of a node's parts, and the nesting limit, each with
  cases and described in notes/kotlin-differences.md. Object spreads
  (#694) add two, with cases:
  - **An object literal may start with a spread,** `{ ...old, a: 1 }`,
    a property `\... old` ([typing, object spread](03-typing.md#object-spread));
    Kotlin's grammar has no spread there.
  - **Each property's `:` binds as the first's does**
    ([`can_nest`](../../../crates/temper-syntax/src/parse.rs)): in
    `{ a: b, c: d }`, a `:` after a comma in `{ }` is a `LowColon`, as
    the first is, so a value may hold looser operators:
    `{ ...p, x: f() orelse -1 }`. Kotlin makes later ones `HighColon`,
    so `(x: f()) orelse -1` isn't a property and fails to parse.
  RFC 698 adds these, with cases in `ast/edge-cases.cases`:
  - **A bare `=` as a value needs parentheses** (`assignment-values`;
    [`statement`](../../../crates/temper-syntax/src/grammar.rs) and
    [`arg`](../../../crates/temper-syntax/src/grammar.rs)): `ls[i = 2]`,
    `return x = 1`, and `if (x = y)` are "Use parentheses for an
    assignment as a value: `(i = 2)`", showing the code as written, a
    target or value over 24 characters or over lines as `…`, as
    `(x = …)`. Statements, the right operand of another `=` (`a = b =
    42`, `let y = x = 5`), and a `for` header's first and last parts
    need none. Any call's argument, as `f(x = 2)`, `new C(x = 2)`,
    `g(x = 2) {}`, or a condition, `if (x = y) {}` or `else if (x =
    y)`, is its value alone, `f(2)`, so `x` reports nothing more, as
    for what Kotlin reads as a named argument. A
    parameter keeps its default where the code declares it: a word
    before its name (`let f(y = 1)`, `class C(public n = 0)`), an out
    type (`m(y = 1): Int`), or a class's or interface's member, as
    `constructor(k = 3) {}` ([`note_members`](../../../crates/temper-syntax/src/grammar.rs)).
    A `when` arm's body is left to `one-expression-arms`.
  - **Assignments and initialized declarations end in a written `;`**
    (`equals-ends-in-semicolon`): `x = 1`, `i++`, `_ = f()`, and `let x
    = 1` (a property's too) without one, last in a block or module, in
    the REPL, or after a `}` (where the token adapter's `;` doesn't
    count), are "Expected `;` after an assignment or an initialized
    declaration" at the statement's last token, with no `Error` node,
    so the statement lifts as written. A statement that doesn't parse
    has only its own error.
  - **`when` arms are separated by `,`, alternatives by `or`**
    (`when-arm-commas`, `one-expression-arms`), where Kotlin makes each
    arm a statement ending in `;`. `->` binds just more tightly than
    `,`, and `return`, `throw`, and `yield` more tightly than `->`, so
    a body ends at the next `,`. The grammar's
    [`match_list`](../../../crates/temper-syntax/src/grammar.rs) lifts a
    body to the same flat `\case` list Kotlin's `MatchBranch`es give.
    A `;` between arms, a missing `,` (a block body's too), `,` between
    alternatives, a second top-level `->`, an assignment body, `else`
    among alternatives, a stray `or`, and arms outside a `when` body
    are each one error; the arms still parse, and a body that doesn't
    parse is an error alone. `[a -> b, c -> d]` is two arrows and `(a
    -> b)` an operation, not a lifted arm; `given` guards, unsupported,
    parse differently. Kotlin can't parse the new form.
