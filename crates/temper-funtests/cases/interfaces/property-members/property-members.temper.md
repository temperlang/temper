# Property Members in Interfaces

Interfaces are allowed to define properties.
When a target language's abstract, heritable type declaration does
not allow for properties, the translator should instead produce
abstract getters and setters.

    export interface I {
      public x: String;
    }

And to complicate things, add an intermediate interface we can use.

    export interface J extends I {}

Interface types can be bounds on generic type parameters.
Since the below reads `.x`, it needs the type bound.

    let leastX<IT extends I>(a: IT, b: IT): IT {
      if (a.x < b.x) { a } else { b }
    }

An interface sub-type can be used as an explicit type parameter.

    class C(
      // And make this `var` to ensure we don't mishandle readonly inheritance.
      public var x: String,
    ) extends J {}

    let a = { x: "foo" };
    let b = { x: "bar" };

    console.log("leastX of ${a.x} and ${b.x} is ${leastX<C>(a, b).x}.");

```log
leastX of foo and bar is bar.
```

Casting a C up to an I still allows reading x.

    let i: I = a;
    console.log("As an I, a.x is ${i.x}.");

```log
As an I, a.x is foo.
```

## Detour on bounds for type parameters on types

The test above already includes type parameter bounds, but we don't test bounds
on type parameters on types elsewhere, so include that here.

    class D<T extends I>(public thing: T) {}

Use both the top and intermediate interfaces here to prove we can. And store
them in intermediate variables to ensure the types are being handled correctly.

    let di = new D<I>(a as I orelse panic()); // TODO Remove cast once types delivered.
    let dj = new D<J>(a as J orelse panic()); // TODO Remove cast once types delivered.
    console.log("Generically, x is ${di.thing.x}.");
    console.log("Genericallier, x is still ${dj.thing.x}.");

```log
Generically, x is foo.
Genericallier, x is still foo.
```

## Detour on generic sealed interfaces

Also because it's in the ballpark, test generic sealed interfaces here. For
bonus fun, also make it exported.

    export sealed interface SI<T extends I> {
      public get thing(): T;
    }

But don't export the subtype. This was breaking be-rust.

    class SSub<T extends I>(public thing: T) extends SI<T> {}

    let si: SI<C> = new SSub(a);
    console.log("Sealed thing is ${si.thing.x}.");

```log
Sealed thing is foo.
```

A generic interface can also extend another generic interface, passing along
one of its own type parameters in a different position. Subtypes inherit the
members of both, including a default method, with the type arguments filled in.
Python needs the extending interface to stay generic, so its subtypes can
supply its own type arguments. A sealed interface can't have subtypes with new
type parameters, so use an unsealed one here.

    interface Holder<T> {
      public get held(): T;
      heldAnd(other: T): List<T> { [held, other] }
    }

    interface Labeled<L, T> extends Holder<T> {
      public label(l: L): String;
    }

    class LabeledSub(public held: C) extends Labeled<String, C> {
      public label(l: String): String { "${l}: ${held.x}" }
    }

    let labeled: Labeled<String, C> = new LabeledSub(a);
    let heldAnd = labeled.heldAnd(b);
    console.log("Labeled thing is ${labeled.label("first")}.");
    console.log("Held are ${labeled.held.x} and ${heldAnd[1].x}.");

```log
Labeled thing is first: foo.
Held are foo and bar.
```

Every public property is read through its getter, so a plain public
property fills an interface's getter, read directly or through the
interface, here with a default method that reads it too.

    interface Named {
      public get name(): String;
      greet(): String { "Hi, ${name}" }
    }

    class Person(public name: String) extends Named {}

    let person = new Person("Ada");
    let named: Named = person;
    console.log("${person.name}, ${named.name}, ${named.greet()}.");

```log
Ada, Ada, Hi, Ada.
```

Also a sealed interface with no subtypes. This is just here to see if backends
break. There's no way to instantiate one.

But do extend another non-sealed interface to ensure we also handle that.

    sealed interface AllAlone extends I {}

## Detour on auto equality for sealed interfaces

Also check auto equality for sealed types. Skip generic for now, although maybe
*Equatable* could help with that.

    @auto("==")
    sealed interface High {
      toString(): String;
    }

With that one root type as auto eq, this sealed hierachy should handle `==`.

    class Low1(public i: Int) extends High {
      public toString(): String { "Low1(${i})" }
    }

But we do require the entire hierarchy to be sealed.

    sealed interface Mid extends High {}

    class Low2(public s: String) extends Mid {
      public toString(): String { "Low2(${s})" }
    }

    class Low3 extends Mid {
      public toString(): String { "Low3" }
    }

Make some instances. Some equal and some not.

    let high1: High = new Low1(11);
    let high1b: High = new Low1(12);
    let high1c: High = new Low1(12);
    let high2: High = new Low2("two");
    let high2b: High = new Low2("to be");
    let high2c: High = new Low2("to be");
    let high3: High = new Low3();
    let high3b: High = new Low3();

Compare various pairs.

    let pairs = [
      new Pair(high1, high1b),
      new Pair(high1b, high1c),
      new Pair(high1, high2),
      new Pair(high2, high2b),
      new Pair(high2b, high2c),
      new Pair(high1, high3),
      new Pair(high3, high3b),
    ];
    for (let pair of pairs) {
      console.log("${pair.key} == ${pair.value}: ${pair.key == pair.value}");
    }

```log
Low1(11) == Low1(12): false
Low1(12) == Low1(12): true
Low1(11) == Low2(two): false
Low2(two) == Low2(to be): false
Low2(to be) == Low2(to be): true
Low1(11) == Low3: false
Low3 == Low3: true
```
