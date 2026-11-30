# Error jumps

A specification, run where backends have it (`SPECS` in the testkit):
a `catch` whose body jumps out of its loop, and a generator's body that
yields inside a handler's operand and its block, which a state machine
makes jumps of too. Rust and C++ say they don't have them yet.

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

A body that handles every error it may throw can't fail:

    class TooBig(public n: Int) extends ErrorJumpsError {}
    let checked(n: Int): Int throws TooBig {
      if (n > 2) { throw new TooBig(n); }
      n
    }

    let generated(make: fn (): Generator<Int>): Generator<Int> { make() }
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
