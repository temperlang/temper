<p align="center">
  <img src="../images/temper-logo-text-auto.svg" width="400" alt="[Logo: flower petals fanned out] temper&trade;">
</p>

# Quick Tour of Temper

Temper is a programming language and toolchain for writing *libraries*
that other programming languages can use natively.

Temper translates a library into idiomatic types and functions for each
target language. Today those are C++, C#, Java, JavaScript, Lua,
Python, and Rust, and more are planned. Whether you work on open-source
projects or in a large organization, one Temper library can reach
every language community you work with.
[Why a new programming language?](why.md) explains why we built a new
language instead of adapting an existing one.

## Examples

The examples below are short, and some of them build on earlier ones.

### Translate

Temper lets you define data types and logic once, and translate them to
every supported language. This class records a person's birth date and
computes their age on a given day, using the `Date` type from Temper's
standard library.

<!-- sample: person -->
```temper
let { Date } = import("std/temporal");

export class Person(
  public birthDate: Date,
) {
  public ageAt(date: Date): Int {
    // Or support other definitions of age.
    Date.yearsBetween(birthDate, date)
  }
}
// ✅
```

Each translation follows its language's conventions: its naming style,
its own date type, and its way of importing a library. Here is the
class in use from several languages.

<div class="tabbed">

- C#

  ```cs
  using Snippets.Person;

  var person = new Person(new DateTime(1987, 6, 5));
  var age = person.AgeAt(new DateTime(2023, 2, 1));
  Console.WriteLine($"Age: {age}");
  ```

- Java

  ```java
  import java.time.LocalDate;
  import snippets.person.Person;

  class Use {
      public static void main(String[] args) {
          var person = new Person(LocalDate.of(1987, 6, 5));
          var age = person.ageAt(LocalDate.of(2023, 2, 1));
          System.out.printf("Age: %s%n", age);
      }
  }
  ```

- JS / TS

  ```js
  import { Person } from "snippets/person";

  // JavaScript counts months from 0.
  const person = new Person(new Date(Date.UTC(1987, 5, 5)));
  const age = person.ageAt(new Date(Date.UTC(2023, 1, 1)));
  console.log(`Age: ${age}`);
  ```

- Lua

  ```lua
  local temper = require("temper-core")
  local Person = require("snippets.person").Person

  local person = Person(temper.date_constructor(1987, 6, 5))
  local age = person:ageAt(temper.date_constructor(2023, 2, 1))
  print("Age: " .. age)
  ```

- Python

  ```py
  from datetime import date
  from snippets.person import Person

  person = Person(date(1987, 6, 5))
  age = person.age_at(date(2023, 2, 1))
  print(f"Age: {age}")
  ```

</div>

### Dispatch

Classes and interfaces work much as they do in Java, Kotlin, or
TypeScript. Here, `Rectangle` and `Circle` each implement the `Shape`
interface's `perimeter` method.

<!-- sample: shapes -->
```temper
export interface Shape {
  public perimeter(): Float64;
}

export class Rectangle(
  public width: Float64,
  public height: Float64,
) extends Shape {
  public perimeter(): Float64 { 2.0 * (width + height) }
}

let tau = 2.0 * Float64.pi;

export class Circle(
  public radius: Float64,
) extends Shape {
  public perimeter(): Float64 { tau * radius }
}
// ✅
```

### When

Instead of adding a method to every class, you can match on a value's
type with `when`. This function builds on the shapes above and computes
the area of either kind of shape. Inside each branch, `shape` has the
matched type, so the `Rectangle` branch can read `width` and `height`
directly.

<!-- sample: shapes -->
```temper
export let area(shape: Shape): Float64 {
  when (shape) {
    is Rectangle -> shape.width * shape.height;
    is Circle -> do {
      let { radius } = shape;
      0.5 * tau * radius * radius
    }
    else -> NaN; // needed until exhaustiveness checks
  }
}
// ✅
```

The `else` branch is needed for now, because Temper doesn't yet check
that a `when` covers every case.

### Test

Temper tests run in Temper, and they also translate into each
language's own testing framework, such as *[JUnit]*, *[Mocha]*, and
Python's *[unittest]*. Running the same tests on every translation
builds confidence both in your library and in each translation's
fidelity. This test checks the `Person` class from the first example.

<!-- sample: person -->
```temper
test("age") {
  let person = new Person(new Date(1987, 6, 5));
  let age = person.ageAt(new Date(2023, 2, 1));
  // A block can build the failure message.
  assert(age == 35) { "Bad age: ${age}" }
  // Or the assertion can describe itself.
  assert(age == 35);
}
// ✅
```

Without a message, a failing assertion describes itself: had the test
asserted `age == 36`, it would report `expected age == (36) not (35)`.

### Document

Temper code can live inside Markdown. A `.temper.md` file mixes prose
with indented Temper code, so a lightweight standards document can
carry its own reference implementation, and that implementation
translates to every supported language. In this example, prose even
appears in the middle of a class definition.

```tempermd
## Circle

Tau (τ) is a full turn in radians, rather than the half turn of pi (π).

    let τ = 2.0 * Float64.pi;

    export class Circle(
      public radius: Float64,
    ) {

Using `τ` rather than `π` simplifies some calculations and complicates
others.

      public perimeter(): Float64 { τ * radius }
    }
```

### Develop

Temper has a [language server][LSP] and an extension for Visual Studio
Code ([editors](../tools/editors.md)). Good tooling helps you discover
language features and iterate quickly, so we'll keep prioritizing it.
In this screenshot, the editor marks `Float`, which isn't a type, and
hovering over it explains why.

![Screenshot of VSCode with Temper code highlighted starting with red error squiggles under "Float" in `public radius: Float` and a hover box noting "No declaration for Float".  Elsewhere "Float64" appears without error squiggles.](../images/editor.png)

## Next steps

[Getting started](getting-started.md) walks you through starting a
library, building and testing it with the Temper tools, and using its
translation from your favourite programming language.

## Problems, Questions, Discussion?

- Questions? The Stack Overflow [*\[temper\]* tag](https://stackoverflow.com/questions/tagged/temper) is a great place to ask.
- Ideas, or just want to chat?  The [Temper Language Discord](https://discord.gg/TY3Be6fzwu) is a great place to share your thoughts on Temper or talk about what you've done with it.
- If you have a problem or feature request, check the [issue tracker](https://github.com/temperlang/temper/issues).

[JUnit]: https://junit.org
[Mocha]: https://mochajs.org
[unittest]: https://docs.python.org/3/library/unittest.html
[LSP]: https://microsoft.github.io/language-server-protocol/
