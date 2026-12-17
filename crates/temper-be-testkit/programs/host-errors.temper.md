# Host errors

`orelse` handles only the errors Temper declares. A builtin that
doesn't declare one but whose docs say it panics, as reading past a
list's end or a string's does, panics on every backend, whatever its
host does there: never an error that `orelse` would handle, nor a
host's own error. So does a callback a builtin runs, as a regex's
`replace` does. Each test here panics past an `orelse`, even inside a
function that may throw for other reasons, so it fails saying why;
were the panic handled, it would fail saying "caught".

    let { ... } = import("std/regex");
    let { Queue } = import("std/collections");
    sealed interface Problem extends Error {}
    class Oops extends Problem {}
    let at(i: Int): Int throws Oops {
      if (i == 99) { throw new Oops() }
      i
    }
    let built(): ListBuilder<Int> {
      let lb = new ListBuilder<Int>();
      lb.add(1);
      lb
    }

Reads, past the end, at it, and before the start:

    let read(ls: Listed<Int>, i: Int): Int throws Oops { ls[try at(i)] }

    test("list read") {
      let r = read([1, 2], 5) orelse -1;
      assert(r != -1) { "caught" };
    }

    test("list read at the end") {
      let ls = [1, 2];
      let r = read(ls, ls.length) orelse -1;
      assert(r != -1) { "caught" };
    }

    test("negative index") {
      let r = read(built(), -1) orelse -1;
      assert(r != -1) { "caught" };
    }

A `set` past the end and at it, where one backend's lists grow, and an
insert past the end; an insert at the end appends:

    let write(lb: ListBuilder<Int>, i: Int): Int throws Oops {
      lb.set(try at(i), 3);
      lb.length
    }
    let insert(lb: ListBuilder<Int>, i: Int): Int throws Oops {
      lb.add(2, try at(i));
      lb.length
    }

    test("set") {
      let r = write(built(), 5) orelse -1;
      assert(r != -1) { "caught" };
    }

    test("set at the end") {
      let lb = built();
      let r = write(lb, lb.length) orelse -1;
      assert(r != -1) { "caught" };
    }

    test("insert") {
      let r = insert(built(), 5) orelse -1;
      assert(r != -1) { "caught" };
    }

    test("insert past the end") {
      let lb = built();
      let r = insert(lb, lb.length + 1) orelse -1;
      assert(r != -1) { "caught" };
    }

    test("insert at the end appends") {
      let lb = built();
      let n = insert(lb, lb.length) orelse -1;
      assert(n == 2 && lb[1] == 2) { "didn't append" };
    }

Removing from an empty list or queue, std's, which panics as reading a
list past its end does:

    let removeLast(lb: ListBuilder<Int>, i: Int): Int throws Oops {
      try at(i);
      lb.removeLast()
    }
    let removeFirst(d: Queue<Int>, i: Int): Int throws Oops {
      try at(i);
      d.removeFirst()
    }

    test("remove last") {
      let r = removeLast(new ListBuilder<Int>(), 0) orelse -1;
      assert(r != -1) { "caught" };
    }

    test("remove first") {
      let r = removeFirst(new Queue<Int>(), 0) orelse -1;
      assert(r != -1) { "caught" };
    }

Core's `reduce` starts from `this[0]`, so an empty list panics as that
read does:

    let sum(ls: List<Int>, i: Int): Int throws Oops {
      try at(i);
      ls.reduce(fn (a: Int, b: Int): Int { a + b })
    }

    test("reduce") {
      let r = sum([], 0) orelse -1;
      assert(r != -1) { "caught" };
    }

A string's end is past its last code point (each backend counts a
string index in its own units, but ASCII's agree):

    let codeAt(s: String, i: Int): Int throws Oops {
      try at(i);
      s[s.end]
    }

    test("string read") {
      let r = codeAt("ab", 0) orelse -1;
      assert(r != -1) { "caught" };
    }

A panic in a regex's `replace` callback passes `replace` and the
`orelse` around it:

    let replaced(i: Int): String throws Oops {
      try at(i);
      /b/.replace("abc") { match => ["x"][i] }
    }

    test("replace callback") {
      let r = replaced(3) orelse "";
      assert(r != "") { "caught" };
    }

Other panics pass every handler too: integer division and remainder by
zero, which each runtime checks itself, never through a host's
exception, also past a generic call's handler of several libraries'
errors (core's and this one's), which checks their roots; a failed
cast, past a handler of several libraries' errors; and an index error
in a generator's step, which passes its `next()` as it is, and a
handler around a `yield` there:

    let divided(n: Int): Int throws Oops {
      try at(n);
      10 / n
    }

    test("division by zero") {
      let r = divided(0) orelse -1;
      assert(r != -1) { "caught" };
    }

    test("division by zero in a generic call") {
      let d = ["0"].map { t => try divided(t.toInt32()) } orelse [-1];
      assert(d[0] != -1) { "caught" };
    }

    let remainder(n: Int): Int throws Oops {
      try at(n);
      10 % n
    }

    test("remainder by zero") {
      let r = remainder(0) catch (e) { console.log("caught ${e.message}"); -1 };
      assert(r != -1) { "caught" };
    }

    interface Shape {}
    class Square(public side: Int) extends Shape {}
    class Circle extends Shape {}

    test("failed cast") {
      let shapes: List<Shape> = [new Square(2), new Circle()];
      let total = do {
        let side = (shapes[1] as Square).side;
        "2".toInt32() + at(side)
      } catch (e) {
        console.log("caught ${e.message}");
        -1
      };
      assert(total != -1) { "caught" };
    }

    let generated(make: Supplier<Generator<Int>>): Generator<Int> { make() }

    test("generator step") {
      let outOfBounds = generated { (): GeneratorResult<Int> throws Oops extends GeneratorFn =>
        let ls = [1];
        do {
          yield ls[0];
          yield ls[5];
          throw new Oops();
        } orelse do {
          yield -1;
        }
        throw new Oops();
      };
      outOfBounds.next() orelse null;
      let r = outOfBounds.next() catch (e) { console.log("caught ${e.message}"); null };
      assert(r != null) { "caught" };
    }

Each failing test, with what its failure says, never "caught":

```failures
list read: index 5 out of bounds for length 2
list read at the end: index 2 out of bounds for length 2
negative index: index -1 out of bounds for length 1
set: index 5 out of bounds for length 1
set at the end: index 1 out of bounds for length 1
insert: index 5 out of bounds for length 1
insert past the end: index 2 out of bounds for length 1
remove last: index -1 out of bounds for length 0
remove first: index 0 out of bounds for length 0
reduce: index 0 out of bounds for length 0
string read: index 2 out of bounds for length 2
replace callback: index 3 out of bounds for length 1
generator step: index 5 out of bounds for length 1
```

Division by zero says so, on Rust in its own words:

```failures ~rust
division by zero: division by zero
division by zero in a generic call: division by zero
remainder by zero: division by zero
```

```failures rust
division by zero: attempt to divide by zero
division by zero in a generic call: attempt to divide by zero
remainder by zero: attempt to calculate the remainder with a divisor of zero
```

A failed cast says so, but on Rust, whose cast unwraps a downcast:

```failures ~rust
failed cast: failed cast
```

```failures rust
failed cast: called `Option::unwrap()` on a `None` value
```
