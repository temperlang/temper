# Tree shaking

What bundlers may drop from a library when an app uses only part of
it: each class's `extends type(…)`, and module-level values and static
fields built only from literals, lists, maps, and constructors that do
nothing but store their arguments, are marked `/* @__PURE__ */`, so an
app that imports `greet` alone keeps none of the classes. A constructor
that logs makes a value with an effect: `Noisy.instance` stays, with
its class, and so does the init block's own logging.

    export let greet(name: String): String { "hello ${name}" }

    export interface Shape {
      area(): Float64;
    }

    export class Square(public side: Float64) extends Shape {
      public area(): Float64 { side * side }
    }

    export class Circle(public radius: Float64) extends Shape {
      public area(): Float64 { 3.0 * radius * radius }
    }

    export class Unit(public symbol: String, public scale: Float64) {
      public static metre = new Unit("m", 1.0);
      public static foot = new Unit("ft", 0.3048);
      public static all = [Unit.metre, Unit.foot];
    }

    export let unitSquare = new Square(1.0);
    export let symbols = ["m", "ft"];
    export let scales = new Map([new Pair("m", 1.0), new Pair("ft", 0.3048)]);

    export class Noisy {
      public name: String;
      public static instance = new Noisy("first");
      public constructor(name: String) {
        console.log("made ${name}");
        this.name = name;
      }
    }

    console.log(greet("tree"));

```log
made first
hello tree
```
