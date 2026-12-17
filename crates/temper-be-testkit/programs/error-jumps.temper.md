# Error jumps

Handlers whose bodies jump: a `catch` whose body jumps out of its loop
or returns from its function, and generator and `async` bodies that
yield and await inside handlers' operands and blocks, nested, and in
loops, which a state machine makes jumps of too.

    export sealed interface ErrorJumpsError extends Error {}
    export class NotFound(public key: String) extends ErrorJumpsError {}

    export let lookup(key: String): Int throws NotFound {
      if (key == "a") { return 1; }
      throw new NotFound(key);
    }

    export let scan(keys: List<String>): String {
      var out = "";
      for (let k of keys) {
        do {
          if (k == "stop") { break; }
          out = "${out}${lookup(k)}";
        } catch (e) {
          out = "${out}!${e.key}";
        }
      }
      out
    }

    console.log(scan(["a", "x", "stop", "a"]));

```log
1!x
```

A body that may `return` from its function, and fails by a call rather
than a `throw`, runs in place too:

    let found(k: String): Int {
      do {
        if (lookup(k) == 1) { return 10; }
      } orelse console.log("no ${k}");
      0
    }
    console.log("${found("x")} ${found("a")}");

```log
no x
0 10
```

A `throw` in such a body makes its error first, as anywhere, whether
the handler reads the error or not:

    let noisy(k: String): String { console.log("made ${k}"); k }
    let skim(keys: List<String>): String {
      var out = "";
      for (var i = 0; i < keys.length; i += 1) {
        let k = keys[i];
        do {
          if (k == "z") { throw new NotFound(noisy(k)); }
          if (k == "stop") { break; }
          do {
            if (k == "y") { throw new NotFound(noisy(k)); }
            if (k == "skip") { continue; }
          } catch (e) {
            out = "${out}!";
          }
          out = "${out}${k}";
        } orelse console.log("fallback");
      }
      out
    }

    console.log(skim(["a", "z", "y", "skip", "b", "stop", "c"]));

```log
made z
fallback
made y
a!yb
```

A body that handles every error it may throw can't fail:

    class TooBig(public n: Int) extends ErrorJumpsError {}
    let checked(n: Int): Int throws TooBig {
      if (n > 2) { throw new TooBig(n); }
      n
    }

    let generated(make: Supplier<Generator<Int>>): Generator<Int> { make() }
    let caught = generated { (): GeneratorResult<Int> extends GeneratorFn =>
      for (var i = 1; i < 5; i += 1) {
        do {
          yield i * 10;
          yield checked(i);
        } catch (e) {
          yield -e.n;
        }
      }
    };
    let taken = new ListBuilder<String>();
    while (true) {
      let r = caught.next() orelse break;
      if (r is ValueResult<Int>) { taken.add(r.value.toString()); } else { break; }
    }
    console.log(taken.join(" ") { s => s });

```log
10 1 20 2 30 -3 40 -4
```

Handlers nested across yields: the inner one's block yields and then
throws to the outer one, whose block yields too; an error outside
every handler breaks the generator:

    let nested = generated { (): GeneratorResult<Int> throws TooBig extends GeneratorFn =>
      do {
        yield 1;
        do {
          yield checked(5);
        } catch (e) {
          yield -e.n;
          yield checked(e.n + 1);
        }
        yield 99;
      } catch (e) {
        yield e.n * 100;
      }
      yield try checked(7);
    };
    let got = new ListBuilder<String>();
    while (true) {
      let r = nested.next() catch (e) {
        got.add("broken by ${e.cause?.message ?? "nothing"}");
        break;
      };
      if (r is ValueResult<Int>) { got.add(r.value.toString()); } else { break; }
    }
    console.log(got.join(" ") { s => s });

```log
1 -5 600 broken by too big (n: 7)
```

A `catch` whose block yields and then leaves its loop, by `continue`
or `break`:

    let leaving = generated { (): GeneratorResult<Int> extends GeneratorFn =>
      for (var i = 1; i < 9; i += 1) {
        let v = checked(i) catch (e) {
          yield -e.n;
          if (e.n == 3) { continue; }
          break;
        };
        yield v;
      }
      yield 100;
    };
    let left = new ListBuilder<String>();
    while (true) {
      let r = leaving.next() orelse break;
      if (r is ValueResult<Int>) { left.add(r.value.toString()); } else { break; }
    }
    console.log(left.join(" ") { s => s });

```log
1 2 -3 -4 100
```

Handlers in an `async` block whose operands and blocks await, nested
across awaits, in a loop whose handler's body jumps out, and in one whose `catch`
block awaits and then leaves it:

    let resolved(n: Int): Promise<Int> {
      let b = new PromiseBuilder<Int>();
      b.complete(n);
      b.promise
    }
    let broken(): Promise<Int> {
      let b = new PromiseBuilder<Int>();
      b.breakPromise();
      b.promise
    }

    async { (): GeneratorResult<Empty> extends GeneratorFn =>
      let a = do { checked(await resolved(3) orelse 0) } catch (e) {
        (await resolved(100) orelse 0) + e.n
      };
      let b = do {
        let inner = await broken() orelse (await resolved(7) orelse 0);
        checked(inner + (await resolved(1) orelse 0))
      } catch (e) {
        -e.n
      };
      let d = do {
        let x = await resolved(1);
        x + await broken()
      } orelse -1;
      var c = "";
      for (var i = 1; i < 5; i += 1) {
        do {
          let got = await resolved(i) orelse 0;
          if (got == 2) { continue; }
          if (got == 4) { break; }
          c = "${c} ${checked(got)}";
        } catch (e) {
          let n = await resolved(-e.n) orelse 0;
          c = "${c} ${n}";
        }
      }
      console.log("${a} ${b} ${d}${c}");
      var left = "";
      for (var i = 1; i < 9; i += 1) {
        let v = checked(await resolved(i) orelse 0) catch (big) {
          let m = await resolved(big.n) orelse 0;
          left = "${left} !${m}";
          if (m == 3) { continue; }
          break;
        };
        left = "${left} ${v}";
      }
      console.log("left${left}");
    }

```log
103 -8 -1 1 -3
left 1 2 !3 !4
```

