# Module state

Module `let`s and `var`s that functions read or write, or that are
exported, live in statics in Rust, safe to read and write from several
threads; the rest are locals of the module's init. `tick` updates `ticks`
from `ticks` alone, under one lock, so concurrent ticks aren't lost
(`crates/temper-be-rust/tests/functional.rs` runs it from 8 threads).
`Palette.warm`'s initializer reads module state (`prefixes`), and
`favorite` reads `Palette.warm`, so they're set in the module's order
even when host code reads `Palette.warm` before anything else of the
module, as host code in the C++, C#, Java, and Rust tests does.
`stepTwice` updates `steps` and then calls `step`, which takes the
lock itself, so C++ locks around the first statement alone.
`writeTicks` writes `ticks` without reading module state, and the
threads tests call it first, so it must run the init before writing, or
the init's `ticks = 0` would undo the write later.

    export let greeting = "hi";
    var count = 0;
    let limit = 3;
    export var total = 10;
    export var ticks = 0;
    var local = 1;
    let prefixes = ["p-"];

    export class Palette(public name: String) {
      public static warm: Palette = Palette.named("warm");
      public static named(n: String): Palette { new Palette("${prefixes[0]}${n}") }
    }

    export let favorite = Palette.warm;

    let bump(): Int {
      count = count + 1;
      total = total + count;
      count
    }

    export let tick(): Void {
      ticks = ticks + 1;
    }

    export let writeTicks(n: Int): Void {
      ticks = n;
    }

    var steps = 0;

    let step(): Int {
      steps = steps + 1;
      steps
    }

    let stepTwice(): Int {
      steps = steps + 1;
      let stepped = step();
      stepped + steps
    }

    export let report(): String {
      "${greeting} ${bump().toString()} of ${limit.toString()} ${total.toString()}"
    }

    local = local + limit;
    console.log(report());
    console.log(report());
    console.log("local ${local.toString()}");
    console.log("${Palette.warm.name} ${favorite.name}");
    console.log("then ${stepTwice()}");

Expected output:

```log
hi 1 of 3 11
hi 2 of 3 13
local 4
p-warm p-warm
then 4
```
