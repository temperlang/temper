# Control Flow

We [previously](02-interfaces.md) looked at classes, functions, and interfaces.
Now we actually get into programming logic. And we'll still use the Temper REPL
for now:

```sh
temper repl
```

We can also start with a variation of our types from before. You can paste this
all at once. The REPL will see it as multiple inputs:

<!-- repl: paste -->
```temper
interface Shape {
  area(): Float64;
  perimeter(): Float64;
  toString(): String;
}

class Rectangle(
  public width: Float64,
  public height: Float64,
) extends Shape {
  public area(): Float64 { width * height }
  public perimeter(): Float64 { 2.0 * (width + height) }
  public toString(): String {
    "Rectangle of size ${width} x ${height}"
  }
}

let tau = 2.0 * Float64.pi;

class Circle(
  public radius: Float64,
) extends Shape {
  public area(): Float64 { 0.5 * tau * radius * radius }
  public perimeter(): Float64 { tau * radius }
  public toString(): String { "Circle of radius ${radius}" }
}
```

## Anonymous function blocks

Let's also get ourselves some shapes to work with:

<!-- repl: paste -->
```temper
let shapes: List<Shape> = [{ width: 1.5, height: 0.5 }, { radius: 2.0 }];
```

And as we showed before, we can convert them all to strings using the [`map`
method of `List`](../../language/types.md#listedmap) (and see [issue#21](https://github.com/temperlang/temper/issues/21) for some
on return type inference):

```temper
// In this case for now, we don't yet infer block return type `String`.
$ shapes.map { (shape): String => shape.toString() }
interactive#5: ["Rectangle of size 1.5 x 0.5","Circle of radius 2.0"]
```

That `{ (shape): String => ... }` syntax differs from JS arrow functions to let
it work well as a trailing block. It's also just shorthand for an explicit
anonymous function:

```temper
// We can also spell out parameter type `fn (shape: Shape): ...` if we want.
$ shapes.map(fn (shape): String { shape.toString() })
interactive#6: ["Rectangle of size 1.5 x 0.5","Circle of radius 2.0"]
```

And a `let` function definition is the same as a `let` of an untyped `fn`
literal:

<!-- repl: paste -->
```temper
// These two forms both declare a function named `areaPerPerimeter`.
let areaPerPerimeter(shape: Shape): Float64 {
  shape.area() / shape.perimeter() orelse panic()
}
let areaPerPerimeter = fn (shape: Shape): Float64 {
  shape.area() / shape.perimeter() orelse panic()
}
```

You can also call back to function parameters in your own functions:

<!-- repl: paste -->
```temper
let mapAreas(
  shapes: List<Shape>,
  transform: Mapper<Float64, Float64>,
): List<Float64> {
  // Note the call to parameter `transform` in here.
  shapes.map { (shape): Float64 => transform(shape.area()) }
}
```

We can use that function as follows, where we also get return type inference
here from context and can omit the parens around `(area) =>` because of that:

```console
$ mapAreas(shapes) { area => 2.0 * area }
interactive#10: [1.5,25.132741228718345]
```

Or in other words, `fn` is very versatile in Temper, even though the `fn`
keyword is often unseen outside of function literals. Function types are
named, as core's `Mapper` is ([function types](05-builtin-types.md#function-types)).

In fact, anonymous implied `fn` blocks are so pervasive in Temper that the
internal handling of most common control structures is through such function
blocks. Internal control macros such as `if` or `while` transform them into
standard flow control for backend language translation. And in the future, we
plan to support user-defined macros that can also transform function blocks in
custom ways (see [issue#8](https://github.com/temperlang/temper/issues/8)). But for now, they already can easily be used as
function callbacks, such as seen in the `mapAreas` example above.

## Loops

Well, we've had a lot of fun with functional code above. Let's try out some
imperative looping instead, beginning with C-style `for` loops:

<!-- repl: paste -->
```temper
// Type `Int` can be inferred here, but be explicit so we see the type.
for (var i: Int = 0; i < shapes.length; i += 1) {
  // Don't use `console.log` for stdout, just for exploration or logging.
  console.log(shapes[i].toString());
}
```

Here's the output, given our earlier list of shapes:

<!-- repl: output -->
```
Rectangle of size 1.5 x 0.5
Circle of radius 2.0
interactive#11: void
```

First, yes Temper has C-style `for` loops at present, and they might stay. We're
currently working out a good iterator strategy and expect to support some "for
each" imperative looping capability in the future (see [issue#20](https://github.com/temperlang/temper/issues/20)).

> **Note:** `for (let x of list) { … }` loops exist now, since 0.4.0
> ([inconsistencies](../../inconsistencies.md#i18-for--of-loops)).
 Second, as
mentioned above, `console.log` isn't intended for library code but for exploring
behavior and for logging. Third, yes, Temper does have ints.

Like `Float64`, the `Int` type in Temper also has set number of bits, 32
specifically. The official name for this type is `Int32`, but alias `Int` is
also available because this type is so commonly used. There's also an `Int64`
type for when you need more bits. Both types are signed and wrap on overflow.
You can specify an `Int64` literal with suffix `i64`, such as `1i64`. You can't
mix numeric types in arithmetic.

But back to imperative loops, in addition to `for`, Temper also has `while`
loops. For now, let's just convert the loop above to `while`:

<!-- repl: paste -->
```temper
// This `do` block eases putting multiple statements in one REPL input.
do {
  // Remember, `var` lets us reassign variables.
  var i = 0;
  while (i < shapes.length) {
    console.log(shapes[i].toString());
    i += 1; // `++i` and `i++` also exist
  }
}
```

While standalone `do` blocks might be new, there's no real surprise with `while`
loop behavior. Temper also has `do ... while` loops. But to be more surprising
maybe, let's rewrite the above using explicit `fn` function blocks as described
earlier:

> **Note:** Temper now reports this `do(fn () { … })` as malformed
> ([inconsistencies](../../inconsistencies.md#i24-tutorial-examples-that-dont-run)).

<!-- repl: skip -->
```temper
do(fn () {
  var i = 0;
  // Without parameters, `()` after `fn` is optional.
  while (i < shapes.length, fn {
    console.log(shapes[i].toString());
    i += 1;
  });
});
```

Using implied trailing function blocks or explicit `fn` acts the same. Going
into Temper's built-in `while` macro, one is just syntactic sugar for the other.
Both translate to a `while` loop in Java, JS, or Python. In most cases, trailing
blocks are clearer to read and write.

To look closer at Temper's handling of various syntax forms, try using the
`describe` REPL function mentioned earlier but with `"parsed"` to see an
earlier step of processing, the parser's tree. Or try the `translate`
function, or enter `help()` for more info.

## Branches

Temper has if-else chains (which also are syntactic sugar for macro calls with
`fn` blocks):

<!-- repl: paste -->
```temper
shapes.map { (shape): String =>
  let area = shape.area();
  // Yes, if-else also is an expression with a value.
  if (area < 1.0) {
    "small"
  } else if (area < 10.0) {
    "medium"
  } else {
    "large"
  }
}
// Result: ["small","large"]
```

In place of `switch`, Temper has `when` blocks:

<!-- repl: paste -->
```temper
let lengthSuffix(length: Int): String {
  when (length) {
    1 -> "";
    0, 2 -> "s";
    // Numbers less than 0 or greater than 2 exist?
    else -> "s???";
  }
}
"I have ${shapes.length} shape${lengthSuffix(shapes.length)}"
// Result: "I have 2 shapes"
```

You can also match types by using `is` (and see [issue#25](https://github.com/temperlang/temper/issues/25) on exhaustiveness
checking):

<!-- repl: paste -->
```temper
let squaredExtent(shape: Shape): Float64 {
  when (shape) {
    // On the right side of `->`, the `shape` variable is auto downcast.
    is Circle -> shape.radius * shape.radius;
    // Use a `do` block for multiple statements in the result expression.
    is Rectangle -> do {
      let { width, height } = shape;
      (width * width + height * height) / 4.0 orelse panic()
    }
    // Because another type could be added later.
    else -> NaN;
  }
}
shapes.map { (shape): Float64 => squaredExtent(shape) }
// Result: [0.625,4.0]
```

You can include both `is` type checks with plain value checks in a `when`
block. And yes, we do intend to support full pattern matching in the future.
Just not done yet (see [issue#3](https://github.com/temperlang/temper/issues/3)).

**WARNING:** On the topic of type casts, not all backend languages have full
type tag information in all cases. For example, `Float64` and `Int` are
mostly indistinguishable on JS. Such cases are marked `@mayDowncastTo(false)` in
their definitions.

## Handling errors

There's one other important form of control flow in Temper that we should
discuss, and that's Temper's variation on error handling. Temper needs
to support languages whose standard idioms use either return values or exception
handling. To support this, a function declares the errors it may throw, and
its callers handle them. When nothing handles an error, or a program panics,
the REPL shows a simple `fail` message:

```temper
$ shapes[0]
interactive#18: {class: Rectangle, width: 1.5, height: 0.5}
$ shapes[1]
interactive#19: {class: Circle, radius: 2.0}
$ shapes[2]
Panicked: index 2 out of bounds for length 2
interactive#20: fail
```

That last one failed because there are only 2 shapes in our array. And using bad
indices causes a panic that can't be recovered in Temper, as a bug shouldn't
be. Backend languages might be able to recover, depending on the idiomatic
representation of panic in each.

However, Temper does have a way to handle errors that a program can't
easily or efficiently check in advance, as text that isn't a number, or a
map's missing key. Those throw declared errors, `ParseError` and
`MissingKey`, which `orelse` handles:

```temper
// The value after `orelse` is used when the lefthand side fails.
$ "1.5".toInt32() orelse -1
interactive#21: -1
$ new Map([new Pair("a", 1)])["b"] orelse -1
interactive#22: -1
```

(A cast, `shapes[0] as Circle`, that fails panics, so check with `is` first
where a value may be of another type.)

We can use this in our own functions as well. An error type is a class under
a sealed interface that extends `Error`. For example, we adjust our length
suffix function from earlier:

<!-- repl: paste -->
```temper
sealed interface LengthError extends Error {}
class NegativeLength(public length: Int) extends LengthError {}
// Note the `throws NegativeLength` on the type here.
let lengthSuffix(length: Int): String throws NegativeLength {
  when (length) {
    1 -> "";
    0, 2 -> "s";
    // Just weird out because we're expecting lengths here.
    else -> throw new NegativeLength(length);
  }
}
[0, 1, 2, -1].map { (n): String throws NegativeLength => try lengthSuffix(n) }
// Result: fail
```

The block declares `throws NegativeLength`, and `try` passes the error on,
so the whole map call fails because of a single error inside of it. Without
them, `{ (n): String => lengthSuffix(n) }` is a compile error: a function
that doesn't declare an error can't let one through. Let's handle that
case instead:

```console
$ [0, 1, 2, -1].map { (n): String => lengthSuffix(n) orelse "s???" }
interactive#27: ["s","","s","s???"]
```

A `catch (e)` binds the error, so a handler can read its fields:
`lengthSuffix(-1) catch (e) { "${e.length}" }`.

Also, we currently have no capabilities to handle resources other than memory,
so we don't yet have a way to manage automatic closing of resources (see
[issue#24](https://github.com/temperlang/temper/issues/24)). As for memory management itself, we'll discuss that later. It gets
interesting across backend languages, and Temper needs to handle that.

But for now, let's move out of the REPL and into source files and libraries.

## Links
- **NEXT**: [Modules & Libraries](04-modules-and-libraries.md)
- **PREVIOUS**: [Interfaces](02-interfaces.md)
- Reference: [Builtins](../../language/builtins.md),
  [Types](../../language/types.md)
