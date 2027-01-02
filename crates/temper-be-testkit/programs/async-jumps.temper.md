# Async jumps

An `async` block that leaves from where a value would be: an `await`'s
`orelse` that returns, bubbles, or panics, perhaps after doing something
first, and a value whose branches return.

    let soon(n: Int): Promise<Int> {
      let pb = new PromiseBuilder<Int>();
      async { (): GeneratorResult<Empty> extends GeneratorFn =>
        if (n < 0) { pb.breakPromise(); } else { pb.complete(n * 2); }
      }
      pb.promise
    }

    let returning(n: Int): Void {
      async { (): GeneratorResult<Empty> extends GeneratorFn =>
        let got = await soon(n) orelse do {
          console.log("returning ${n}: broken");
          return;
        };
        console.log("returning ${n}: got ${got}");
      }
    }

    let branching(n: Int): Void {
      async { (): GeneratorResult<Empty> extends GeneratorFn =>
        let first = await soon(1) orelse -1;
        let size = if (n > first) {
          console.log("branching ${n}: big");
          return;
        } else {
          "small"
        };
        console.log("branching ${n}: ${size}");
      }
    }

    let bubbling(n: Int): Void {
      async { (): GeneratorResult<Empty> extends GeneratorFn =>
        do {
          let got = await soon(n) orelse do {
            console.log("bubbling ${n}: broken");
            bubble()
          };
          console.log("bubbling ${n}: got ${got}");
        } orelse console.log("bubbling ${n}: caught");
      }
    }

    let shown(n: Int?): String { if (n == null) { "none" } else { "${n}" } }

    let panicking(n: Int): Void {
      async { (): GeneratorResult<Empty> extends GeneratorFn =>
        let got: Int? = await soon(n) orelse do {
          console.log("unreached");
          panic()
        };
        console.log("panicking ${n}: got ${shown(got)}");
      }
    }

An `orelse` around an `await` in a loop, where two scopes declare the same
name:

    let summing(last: Int): Void {
      async { (): GeneratorResult<Empty> extends GeneratorFn =>
        var sum = 0;
        do {
          for (var i = 3; i >= last; i -= 1) {
            let got = await soon(i);
            sum += got;
          }
          if (sum > 11) {
            let got = await soon(50);
            sum += got;
          }
        } orelse do { sum = -sum; };
        console.log("summing to ${last}: ${sum}");
      }
    }

An `async` block in a method uses `this`:

    class Meter(private name: String) {
      public var total: Int = 0;
      public add(n: Int): Void {
        async { (): GeneratorResult<Empty> extends GeneratorFn =>
          let got = await soon(n) orelse 0;
          total += got;
          console.log("${name} ${total}");
        }
      }
    }

An `await` straight into a property:

    class Gauge(public var level: Int) {
      public fill(n: Int): Void {
        async { (): GeneratorResult<Empty> extends GeneratorFn =>
          level = await soon(n) orelse -1;
          console.log("gauge ${level}");
        }
      }
    }

Each call starts when the one before it has had time to end, so what's
logged is in order on every backend:

    @fun interface Step(): Void;
    let pause(): Promise<Int> { soon(1) }

    async { (): GeneratorResult<Empty> extends GeneratorFn =>
      let steps: List<Step> = [
        fn (): Void { returning(1) },
        fn (): Void { returning(-1) },
        fn (): Void { branching(1) },
        fn (): Void { branching(3) },
        fn (): Void { bubbling(1) },
        fn (): Void { bubbling(-1) },
        fn (): Void { panicking(1) },
        fn (): Void { summing(1) },
        fn (): Void { summing(-1) },
        fn (): Void { new Meter("meter").add(4) },
        fn (): Void { new Gauge(0).fill(6) },
      ];
      var turns = 0;
      for (var i = 0; i < steps.length; i += 1) {
        steps[i]();
        for (var j = 0; j < 12; j += 1) {
          let more = await pause() orelse 0;
          turns += more;
        }
      }
      console.log("after ${turns} turns");
    }

```log
returning 1: got 2
returning -1: broken
branching 1: small
branching 3: big
bubbling 1: got 2
bubbling -1: broken
bubbling -1: caught
panicking 1: got 2
summing to 1: 112
summing to -1: -12
meter 8
gauge 12
after 264 turns
```
