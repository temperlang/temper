# Numbers

Booleans and numbers: `Boolean`, the integer types `Int32`, aliased as
`Int`, and `Int64`, and the floating point `Float64`. std's
`std/collections` has `BitVector`, a growable vector of bits.

## Boolean

*Boolean* is a truth value that may be used in `if` and loop conditions.

⎀ syntax/BooleanLiteral -heading

    @connected
    @imu
    @mayDowncastTo(false) // Confusable with numbers and scalars on many backends
    export class Boolean extends Equatable<Boolean> {
      private constructor();

      /**
       * For [snippet/builtin/false], the string `"false"`.
       * For [snippet/builtin/true], the string `"true"`.
       */
      @connected
      public toString(): String {
        if (this) { "true" } else { "false" }
      }

      @connected
      @operator("==")
      public eq(other: Boolean): Boolean;
    }

    export let Int = Int32;

## Int32

*Int32* is the default, general-use signed integer value type in Temper.
Because it is so frequently used, the alias *Int* is encouraged in source
code.

⎀ syntax/int32/examples

    @connected
    @mayDowncastTo(false) // Confusable with scalars on many dynlang backends
    export class Int32 extends MapKey<Int32> {
      private constructor();

      @connected
      public toFloat64(): Float64;

      @connected
      public toInt64(): Int64;

      /** Supports radix 2 through 36. Doesn't prefix `+` for positive. */
      @connected
      public toString(radix: Int = 10): String;

      @connected
      public min(other: Int): Int {
        if (this <= other) { this } else { other }
      }

      @connected
      public max(other: Int): Int {
        if (this >= other) { this } else { other }
      }

      /** `this + 1`, the successor value used by [snippet/builtin/++]. */
      @connected
      public succ(): Int32 { this + 1 }

      /** `this - 1`, the predecessor value used by [snippet/builtin/--]. */
      @connected
      public pred(): Int32 { this - 1 }

      /** `-1` if `this < 0`, `0` if `this == 0`, or otherwise `1`. */
      @connected
      public get signum(): Int32 {
        (this >> 31) | (-this >>> 31)
      }

      @connected
      @operator("==")
      public eq(other: Int32): Boolean;
    }

## Int64

*Int64* is a double wide, signed integer type.

Possible *Int64* values range from -2<sup>63</sup> to (2<sup>63</sup> - 1).
`+`, `-`, and `*` on *Int64* values wrap, modulo 2<sup>64</sup>, as two's
complement, on every backend.

⎀ syntax/int64/examples

    @connected
    @imu
    @mayDowncastTo(false) // Confusable with scalars on some dynlang backends.
    export class Int64 extends Equatable<Int64> {
      // TODO: Whether Int64 should be a MapKey, as Int32 and String are.
      private constructor();

      /** Bubbles if the result isn't within the exponent error of the original. */
      @connected
      public toFloat64(): Float64 throws Bubble;

      /** If outside bounds, returns a backend-dependent value. Use fuzz testing. */
      @connected
      public toFloat64Unsafe(): Float64;

      // TODO: Whether this should panic instead is open (temperlang/temper#164).
      /** Bubbles if the result isn't within bounds. */
      @connected
      public toInt32(): Int32 throws Bubble;

      // TODO: Define one out-of-range behavior for all lossy conversions,
      // such as wrapping (temperlang/temper#164).
      /** If outside bounds, returns a backend-dependent value. Use fuzz testing. */
      @connected
      public toInt32Unsafe(): Int32;

      /** Supports radix 2 through 36. Doesn't prefix `+` for positive. */
      @connected
      public toString(radix: Int = 10): String;

      @connected
      public min(other: Int64): Int64 {
        if (this <= other) { this } else { other }
      }

      @connected
      public max(other: Int64): Int64 {
        if (this >= other) { this } else { other }
      }

      /** `this + 1i64`, the successor value used by [snippet/builtin/++]. */
      @connected
      public succ(): Int64 { this + 1i64 }

      /** `this - 1i64`, the predecessor value used by [snippet/builtin/--]. */
      @connected
      public pred(): Int64 { this - 1i64 }

      @connected
      @operator("==")
      public eq(other: Int64): Boolean;
    }

## Float64

*Float64* is an [IEEE-754 64-bit (aka double-precision) floating point
number][FP64].

⎀ syntax/Float64Literal

⎀ syntax/float64/examples

[FP64]: https://en.wikipedia.org/wiki/Double-precision_floating-point_format

    @connected
    @imu
    @mayDowncastTo(false) // Confusable with scalars on many dynlang backends
    export class Float64 extends Equatable<Float64> {
      private constructor();

      /**
       * Truncates toward zero. Bubbles if the value isn't within 1 of Int32 limits.
       */
      @connected
      public toInt32(): Int throws Bubble;

      /** If outside bounds, returns a backend-dependent value. Use fuzz testing. */
      @connected
      public toInt32Unsafe(): Int;

      /**
       * Truncates toward zero. Bubbles if the value isn't within plus or minus
       * 0x1f_ffff_ffff_ffff, inclusive.
       */
      @connected
      public toInt64(): Int64 throws Bubble;

      /** If outside bounds, returns a backend-dependent value. Use fuzz testing. */
      @connected
      public toInt64Unsafe(): Int64;

      @connected
      public toString(): String;

      /**
       * This value's IEEE 754 binary64 bits. Every NaN gives
       * `7FF8000000000000`.
       */
      @connected
      public toBits(): Int64;

      /** The value whose IEEE 754 binary64 bits are *bits*. */
      @connected
      public static fromBits(bits: Int64): Float64;

      /**
       * The IEEE 754 binary32 bits of the nearest binary32 value, ties to
       * even; beyond binary32's range, an infinity's of the same sign.
       * Every NaN gives `7FC00000`.
       */
      @connected
      public toFloat32Bits(): Int {
        if (this == NaN) {
          return 0x7FC00000;
        }
        var sign = 0;
        var a = this;
        if (a < 0.0) {
          sign = -0x7FFFFFFF - 1;
          a = -a;
        }
        let p1 = 2.0;
        let p2 = p1 * p1;
        let p4 = p2 * p2;
        let p8 = p4 * p4;
        let p16 = p8 * p8;
        let p32 = p16 * p16;
        let p64 = p32 * p32;
        let p128 = p64 * p64;
        if (a >= p128) {
          return sign | 0x7F800000;
        }
        let whole = p32 * p16 * p4;
        if (a * p128 < p2) {
          let units = a * p128 * p16 * p4 * p1;
          return sign | ((units + whole) - whole).toInt32Unsafe();
        }
        let h1 = 0.5;
        let h2 = h1 * h1;
        let h4 = h2 * h2;
        let h8 = h4 * h4;
        let h16 = h8 * h8;
        let h32 = h16 * h16;
        let h64 = h32 * h32;
        let h128 = h64 * h64;
        var m = a * p128 * h2;
        var exponent = -126.0;
        if (m >= p128) { m *= h128; exponent += 128.0; }
        if (m >= p64) { m *= h64; exponent += 64.0; }
        if (m >= p32) { m *= h32; exponent += 32.0; }
        if (m >= p16) { m *= h16; exponent += 16.0; }
        if (m >= p8) { m *= h8; exponent += 8.0; }
        if (m >= p4) { m *= h4; exponent += 4.0; }
        if (m >= p2) { m *= h2; exponent += 2.0; }
        if (m >= p1) { m *= h1; exponent += 1.0; }
        let unit = p16 * p4 * p2 * p1;
        let significand = (m * unit + whole) - whole;
        sign | ((exponent + 126.0) * unit + significand).toInt32Unsafe()
      }

      /**
       * The value whose IEEE 754 binary32 bits are *bits*, which every
       * `Float64` holds exactly.
       */
      @connected
      public static fromFloat32Bits(bits: Int): Float64 {
        let exponent = (bits >> 23) & 0xFF;
        let fraction = (bits & 0x7FFFFF).toFloat64();
        var magnitude = Infinity;
        if (exponent == 0xFF && fraction != 0.0) {
          return NaN;
        }
        if (exponent != 0xFF) {
          let p1 = 2.0;
          let p2 = p1 * p1;
          let p4 = p2 * p2;
          let p8 = p4 * p4;
          let p16 = p8 * p8;
          let p32 = p16 * p16;
          let p64 = p32 * p32;
          let p128 = p64 * p64;
          let h1 = 0.5;
          let h4 = h1 * h1 * h1 * h1;
          let h16 = h4 * h4 * h4 * h4;
          let h128 = h16 * h16 * h16 * h16 * h16 * h16 * h16 * h16;
          var scale = exponent;
          magnitude = fraction;
          if (exponent != 0) {
            magnitude = fraction + p16 * p4 * p2 * p1;
            scale -= 1;
          }
          magnitude *= h128 * h16 * h4 * h1;
          if (scale >= 128) { magnitude *= p128; scale -= 128; }
          if (scale >= 64) { magnitude *= p64; scale -= 64; }
          if (scale >= 32) { magnitude *= p32; scale -= 32; }
          if (scale >= 16) { magnitude *= p16; scale -= 16; }
          if (scale >= 8) { magnitude *= p8; scale -= 8; }
          if (scale >= 4) { magnitude *= p4; scale -= 4; }
          if (scale >= 2) { magnitude *= p2; scale -= 2; }
          if (scale >= 1) { magnitude *= p1; }
        }
        if (bits < 0) { -magnitude } else { magnitude }
      }

      /**
       * The nearest IEEE 754 binary32 value, ties to even; beyond
       * binary32's range, an infinity of the same sign.
       */
      @connected
      public roundToFloat32(): Float64 {
        Float64.fromFloat32Bits(toFloat32Bits())
      }

      // Constants.

      @connected
      public static e = 2.718281828459045;

      @connected
      public static pi = 3.141592653589793;

      // Math ops.

      @connected
      public abs(): Float64;

      @connected
      public acos(): Float64;

      @connected
      public asin(): Float64;

      @connected
      public atan(): Float64;

      /** The y coordinate is this object. */
      @connected
      public atan2(x: Float64): Float64;

      @connected
      public ceil(): Float64;

      @connected
      public cos(): Float64;

      @connected
      public cosh(): Float64;

      @connected
      public exp(): Float64;

      @connected
      public expm1(): Float64;

      @connected
      public floor(): Float64;

      @connected
      public log(): Float64;

      @connected
      public log10(): Float64;

      @connected
      public log1p(): Float64;

      /** Result is NaN if either is NaN. */
      @connected
      public max(other: Float64): Float64;

      /** Result is NaN if either is NaN. */
      @connected
      public min(other: Float64): Float64;

      /**
       * Like Python's *math.isclose*, except NaN is near NaN, since Temper's
       * `==` treats NaN as equal to itself.
       */
      @connected
      public near(
        other: Float64,
        relTol: Float64 = 1e-9,
        absTol: Float64 = 0.0,
      ): Boolean {
        let margin = (this.abs().max(other.abs()) * relTol).max(absTol);
        // An infinity is near only itself. Temper's `<=` orders NaN above all
        // else, but a NaN margin admits nothing.
        this == other || this.abs() != Infinity && other.abs() != Infinity &&
          margin != NaN && (this - other).abs() <= margin
      }

      @connected
      public round(): Float64;

      @connected
      public sign(): Float64;

      @connected
      public sin(): Float64;

      @connected
      public sinh(): Float64;

      @connected
      public sqrt(): Float64;

      @connected
      public tan(): Float64;

      @connected
      public tanh(): Float64;

      /** `this + 1.0`, the successor value used by [snippet/builtin/++]. */
      @connected
      public succ(): Float64 { this + 1.0 }

      /** `this - 1.0`, the predecessor value used by [snippet/builtin/--]. */
      @connected
      public pred(): Float64 { this - 1.0 }

      @connected
      @operator("==")
      public eq(other: Float64): Boolean;
    }
