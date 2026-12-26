# Randomness

*Random* is a source of random numbers.

Get one by importing the interface, which calls the provider the
environment has for it, and gives what that makes:

```temper inert
let { Random } = import("std/random");
let random = import(Random);
```

By default, that's a strong source of randomness: unpredictable numbers
from the host's operating system, suitable for secrets.

    export interface Random {

*nextInt64* is the source of randomness that the other members build on:
64 random bits, any `Int64` being equally likely.  It's the one member an
implementation must provide.  Each call gives new bits, so these are
methods, not properties.

      public nextInt64(): Int64;

*nextFloat64* is a `Float64` in [0.0, 1.0), from the top 53 bits of a
*nextInt64*: an integer in [0, 2<sup>53</sup>) scaled by
2<sup>-53</sup>, so every value it can return is equally likely and
exactly representable.

      public nextFloat64(): Float64 {
        (nextInt64() >>> 11).toFloat64Unsafe() * twoToTheMinus53
      }

*nextSignedFloat64* is a `Float64` in [-1.0, 1.0), from the top 54 bits
of a *nextInt64*, taken as signed: an integer in [-2<sup>53</sup>,
2<sup>53</sup>) scaled by 2<sup>-53</sup>.

      public nextSignedFloat64(): Float64 {
        (nextInt64() >> 10).toFloat64Unsafe() * twoToTheMinus53
      }
    }

2<sup>-53</sup>, which scales a 53-bit integer into [0.0, 1.0).

    let twoToTheMinus53 = 1.1102230246251565e-16;

## The default implementation

*SystemStrongRandom* is what `import(Random)` gives unless the
environment provides another.  It isn't exported: get it by importing
*Random*.

    class SystemStrongRandom extends Random {
      public nextInt64(): Int64 { systemStrongRandomInt64() }
    }

The default provider makes one for each import.

    provideService(Random) { new SystemStrongRandom() }

*systemStrongRandomInt64* is each backend's own: 64 bits from the host's
strong source of randomness, such as the operating system's.

    @connected
    let systemStrongRandomInt64(): Int64;
