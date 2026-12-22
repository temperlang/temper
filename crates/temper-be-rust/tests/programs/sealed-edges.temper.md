# Sealed edges

Sealed interfaces as Rust hosts see them: an enum of each exported
sealed interface's direct subtypes and an `as_enum` method, as Kotlin's
Rust backend gives (`tests/host/interop.rs` matches on them). The
libraries program's `Shape` checks sealed interfaces on every backend;
this checks Rust's enums. The log is what the interpreter gives.

A sealed interface whose direct subtypes are a class and a sealed
interface of its own (`Expr`, over `Lit` and `Add`), so a class two
levels down is seen as the interface between. `when` covers `Expr` and
`Lit` without `else`, and a class below another sealed interface is
checked by `is` through it.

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

A generic one (`Tree<T>`), whose subtypes pass its type parameter on,
and one whose subtype gives it a type (`Pin`, a `Tree<Int>`), whose
variant is `Pin(Pin)`. A generic function can't check for `Pin`, so
`leaves` has an `else`.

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

The same with its type arguments swapped (`Swap<X, Y>` is a
`Pair<Y, X>`), and with a subtype fixing it as a list (`Ints`, a
`Holds<List<Int>>`).

    export sealed interface Pair<A, B> {}
    export class Swap<X, Y>(public x: X, public y: Y) extends Pair<Y, X> {}
    export class Keep<A, B>(public a: A, public b: B) extends Pair<A, B> {}
    export let swapped(): Pair<String, Int> { new Swap<Int, String>(1, "a") }
    export let kept(): Pair<String, Int> { new Keep<String, Int>("b", 2) }

    export sealed interface Holds<T> {}
    export class Ints(public ints: List<Int>) extends Holds<List<Int>> {}
    export class Held<T>(public held: T) extends Holds<T> {}
    export let ints(): Holds<List<Int>> { new Ints([1, 2]) }
    export let held(): Holds<String> { new Held<String>("c") }

No enum where Rust couldn't build one: a type parameter no subtype
passes on (`Unused<T>`, whose subtypes are an `Unused<Int>` and an
`Unused<String>`), and a subtype that bounds it further (`Tight`, beside
`Plain`). A sealed interface's own bound, which its subtypes repeat
(`Bounded<T extends Named>`), is the enum's, also where it names its
own type parameter (`Ranks<T extends Ranked<T>>`).

    export interface Named { public get name(): String; }
    export class Nick(public name: String) extends Named {}

    export sealed interface Unused<T> {}
    export class UsedInt(public x: Int) extends Unused<Int> {}
    export class UsedStr(public x: Int) extends Unused<String> {}
    export let usedInt(): Unused<Int> { new UsedInt(1) }
    export let usedStr(): Unused<String> { new UsedStr(2) }

    export sealed interface Loose<T> {}
    export class Plain<T>(public t: T) extends Loose<T> {}
    export class Tight<T extends Named>(public t: T) extends Loose<T> {}
    export let plain<T>(t: T): Loose<T> { new Plain<T>(t) }
    export let tight<T extends Named>(t: T): Loose<T> { new Tight<T>(t) }

    export sealed interface Bounded<T extends Named> {}
    export class Same<T extends Named>(public t: T) extends Bounded<T> {}
    export let same<T extends Named>(t: T): Bounded<T> { new Same<T>(t) }

    export interface Ranked<T> { public rank(other: T): Int; }
    export class Rank(public n: Int) extends Ranked<Rank> {
      public rank(other: Rank): Int { n - other.n }
    }
    export sealed interface Ranks<T extends Ranked<T>> {}
    export class RankOf<T extends Ranked<T>>(public t: T) extends Ranks<T> {}
    export let ranks<T extends Ranked<T>>(t: T): Ranks<T> { new RankOf<T>(t) }

A subtype the library doesn't export (`Space`), which hosts get no enum
of; and one below a nested sealed interface (`Hidden`, under `Inner`),
which only `Inner` gets none of.

    export sealed interface Token { public get text(): String; }
    export class Word(public text: String) extends Token {}
    class Space extends Token {
      public get text(): String { " " }
    }

    export let tokens(): List<Token> { [new Word("a"), new Space(), new Word("b")] }

    export sealed interface Outer {}
    export sealed interface Inner extends Outer {}
    export class Shown extends Inner {}
    class Hidden extends Inner {}
    export class Beside extends Outer {}
    export let hidden(): Outer { new Hidden() }

A diamond: `Both` is a `Left` and a `Right`, both sealed under `Top`,
and `Side` extends `Top` and `Right` directly, which `when` covers as
`Top`'s. And a plain interface
as a subtype (`Open`), whose class is its variant; and a sealed
interface nothing implements, generic too.

    export sealed interface Top {}
    export sealed interface Left extends Top {}
    export sealed interface Right extends Top {}
    export class Both extends Left, Right {}
    export class Side extends Top, Right {}

    export let topKind(t: Top): String {
      let kind = when (t) {
        is Side -> "side";
        is Left -> "left";
        is Right -> "right";
      };
      kind
    }

    export sealed interface Holder {}
    export interface Open extends Holder {}
    export class Opened extends Open {}
    export class Closed extends Holder {}

    export sealed interface Vacant {}
    export sealed interface VacantOf<T> {}
    export class Uses(public e: Vacant?, public g: VacantOf<Int>?) {}

Names: an enum's name a class already has (`Color`, beside
`ColorEnum`), and one that another sealed interface's enum takes first
(`Color_`'s, after `Color`'s); an escaped one (`Self`); and a method of
`as_enum`'s name (`asEnum`).

    export sealed interface Color { public get name(): String; }
    export class Red extends Color {
      public get name(): String { "red" }
    }
    export class Blue extends Color {
      public get name(): String { "blue" }
    }
    export class ColorEnum(public colors: List<Color>) {}

    export let colors(): ColorEnum { new ColorEnum([new Red(), new Blue()]) }

    export sealed interface Color_ { public get name(): String; }
    export class Green extends Color_ {
      public get name(): String { "green" }
    }
    export let green(): Color_ { new Green() }

    export sealed interface Self {}
    export class Me extends Self {}
    export let me(): Self { new Me() }

    export sealed interface Picked { public asEnum(): Int; }
    export class First extends Picked { public asEnum(): Int { 1 } }
    export class Second extends Picked { public asEnum(): Int { 2 } }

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
    console.log("tops ${topKind(new Both())} ${topKind(new Side())}");
    console.log("hidden ${hidden() is Inner} ${new Opened() is Holder}");
    var names = "";
    for (let c of colors().colors) { names = "${names} ${c.name}"; }
    console.log("colors${names} ${green().name}");
    console.log("picked ${new First().asEnum()} ${new Second().asEnum()}");

```log
(1 + ('two' + 3))
num str
lit other
leaves 2
tokens 'a b'
tops left side
hidden true true
colors red blue green
picked 1 2
```
