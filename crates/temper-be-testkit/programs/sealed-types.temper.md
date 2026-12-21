# Sealed types

Sealed interfaces as host code sees them, which Rust gives an enum of
each sealed interface's direct subtypes and an `as_enum` method, as
Kotlin's Rust backend does (`tests/host/interop.rs` matches on them): a
sealed interface whose direct subtypes are a class and a sealed
interface of its own (`Expr`, over `Lit` and `Add`), so a class two
levels down is seen as the interface between; a generic one (`Tree<T>`),
whose subtypes pass its type parameter on, and one whose subtype gives
it a type (`Pin`, a `Tree<Int>`); one with a subtype the library
doesn't export (`Token`), which hosts get no enum of; and one whose
enum's name a class already has (`Color`, beside `ColorEnum`). `when`
covers `Expr` and `Lit` without `else` (a generic function can't check
for `Pin`, so `Tree`'s has one), and a class below another sealed
interface is checked by `is` through it. The log is what the interpreter gives.

    export sealed interface Expr {}
    export sealed interface Lit extends Expr { public get text(): String; }
    export class Num(public value: Int) extends Lit {
      public get text(): String { value.toString() }
    }
    export class Str(public value: String) extends Lit {
      public get text(): String { "'${value}'" }
    }
    export class Add(public left: Expr, public right: Expr) extends Expr {}

    export let show(e: Expr): String {
      let shown = when (e) {
        is Lit -> e.text;
        is Add -> "(${show(e.left)} + ${show(e.right)})";
      };
      shown
    }

    export let litKind(lit: Lit): String {
      let kind = when (lit) {
        is Num -> "num";
        is Str -> "str";
      };
      kind
    }

    export sealed interface Tree<T> {}
    export class Leaf<T>(public value: T) extends Tree<T> {}
    export class Fork<T>(public left: Tree<T>, public right: Tree<T>) extends Tree<T> {}
    export class Pin(public at: Int) extends Tree<Int> {}

    export let leaves<T>(tree: Tree<T>): Int {
      let count = when (tree) {
        is Leaf<T> -> 1;
        is Fork<T> -> leaves(tree.left) + leaves(tree.right);
        else -> 0;
      };
      count
    }

    export sealed interface Token { public get text(): String; }
    export class Word(public text: String) extends Token {}
    class Space extends Token {
      public get text(): String { " " }
    }

    export let tokens(): List<Token> { [new Word("a"), new Space(), new Word("b")] }

    export sealed interface Color { public get name(): String; }
    export class Red extends Color {
      public get name(): String { "red" }
    }
    export class Blue extends Color {
      public get name(): String { "blue" }
    }
    export class ColorEnum(public colors: List<Color>) {}

    export let colors(): ColorEnum { new ColorEnum([new Red(), new Blue()]) }

    let sum = new Add(new Num(1), new Add(new Str("two"), new Num(3)));
    console.log(show(sum));
    console.log("${litKind(new Num(4))} ${litKind(new Str("x"))}");
    let kindOf(e: Expr): String { if (e is Lit) { "lit" } else { "other" } }
    console.log("${kindOf(new Num(5))} ${kindOf(sum)}");
    let tree = new Fork<Int>(new Leaf<Int>(1), new Fork<Int>(new Pin(2), new Leaf<Int>(3)));
    console.log("leaves ${leaves(tree)}");
    var text = "";
    for (let t of tokens()) { text = "${text}${t.text}"; }
    console.log("tokens '${text}'");
    var names = "";
    for (let c of colors().colors) { names = "${names} ${c.name}"; }
    console.log("colors${names}");

```log
(1 + ('two' + 3))
num str
lit other
leaves 2
tokens 'a b'
colors red blue
```
