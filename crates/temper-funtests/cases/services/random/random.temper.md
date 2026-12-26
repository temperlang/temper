# Random as a service

`import(Random)`, given an interface instead of a module's path, calls
the provider the environment has for it, and gives what that makes.  For std's *Random*,
that's a strong source of randomness by default.

    let { Random } = import("std/random");
    let random = import(Random);

Ten 64-bit numbers from a strong source shouldn't repeat.  The test
checks no more than that, and that the floats derived from them are in
range, since anything more would depend on what the numbers are.

    let seen = new MapBuilder<String, Boolean>();
    var repeats = 0;
    for (var i = 0; i < 10; i += 1) {
      let key = random.nextInt64().toString();
      if (seen.has(key)) {
        repeats += 1;
      }
      seen[key] = true;
    }
    console.log("repeats: ${repeats}");

    var inRange = true;
    for (var i = 0; i < 10; i += 1) {
      let f = random.nextFloat64();
      if (f < 0.0 || f >= 1.0) { inRange = false }
      let g = random.nextSignedFloat64();
      if (g < -1.0 || g >= 1.0) { inRange = false }
    }
    console.log("in range: ${inRange}");

```log
repeats: 0
in range: true
```
