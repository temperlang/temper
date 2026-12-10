# Bytes

Binary data: the immutable `Bytes` and its builder, `BytesBuilder`.
Each host holds `Bytes` as its own bytes type.

Offsets are `Int`s from 0. A multi-byte access names its width, its
byte order, `Be` for big endian or `Le` for little endian, and gives
its value as an existing numeric type: `Int` for widths that fit it,
`Int64` for u32, i64, and u64 (whose values above `Int64`'s range read
as the negative `Int64` with the same bits), and `Float64` for f32 and
f64. An access past the end, or a value outside its width's range,
panics.

## Bytes

*Bytes* is an immutable sequence of bytes, each an `Int` from 0 to 255.

    @connected
    @imu
    @mayDowncastTo(false)
    export class Bytes extends Equatable<Bytes> {
      private constructor();

      /** How many bytes. */
      @connected
      public get length(): Int;

      /** The byte at *index*, from 0 to 255; panics past the end. */
      @connected
      public get(index: Int): Int;

      /**
       * The bytes from *begin* inclusive to *end* exclusive, each
       * clamped to `0` through `length`, as for `List.slice`. So a
       * slice past the end has fewer bytes, and is no failure; std's
       * `BytesReader.readBytes` is the read that fails.
       */
      @connected
      public slice(begin: Int, end: Int): Bytes;

      /** The parts' bytes, one after another. */
      @connected
      public static concat(parts: Listed<Bytes>): Bytes;

      /** True when both have the same length and bytes. */
      @connected
      @operator("==")
      public eq(other: Bytes): Boolean;

      @connected
      public getU8(offset: Int): Int;

      @connected
      public getI8(offset: Int): Int;

      @connected
      public getU16Be(offset: Int): Int;

      @connected
      public getU16Le(offset: Int): Int;

      @connected
      public getI16Be(offset: Int): Int;

      @connected
      public getI16Le(offset: Int): Int;

      @connected
      public getI32Be(offset: Int): Int;

      @connected
      public getI32Le(offset: Int): Int;

      @connected
      public getU32Be(offset: Int): Int64;

      @connected
      public getU32Le(offset: Int): Int64;

      @connected
      public getI64Be(offset: Int): Int64;

      @connected
      public getI64Le(offset: Int): Int64;

      @connected
      public getU64BitsBe(offset: Int): Int64;

      @connected
      public getU64BitsLe(offset: Int): Int64;

      /** An IEEE 754 binary32 value, which every `Float64` holds exactly. */
      @connected
      public getF32Be(offset: Int): Float64 {
        Float64.fromFloat32Bits(getI32Be(offset))
      }

      @connected
      public getF32Le(offset: Int): Float64 {
        Float64.fromFloat32Bits(getI32Le(offset))
      }

      @connected
      public getF64Be(offset: Int): Float64;

      @connected
      public getF64Le(offset: Int): Float64;
    }

## BytesBuilder

*BytesBuilder* appends bytes, and overwrites those it has, as for a
length or checksum known only later.

```temper inert
let b = new BytesBuilder();
b.appendU16Be(0);
b.appendUtf8("hi");
b.setU16Be(0, b.length - 2);
let bytes = b.toBytes();
console.log("${bytes.length} ${bytes.getU16Be(0)}"); //!outputs "4 2"
// ✅
```

    @connected
    @mayDowncastTo(false)
    export class BytesBuilder {
      @connected
      public constructor();

      /** How many bytes so far. */
      @connected
      public get length(): Int;

      @connected
      public append(bytes: Bytes): Void;

      /** *text* as UTF-8, a lone surrogate as U+FFFD. */
      @connected
      public appendUtf8(text: String): Void;

      /**
       * The bytes so far, which later changes to this builder don't
       * change; the builder stays usable.
       */
      @connected
      public toBytes(): Bytes;

      @connected
      public appendU8(value: Int): Void;

      @connected
      public appendI8(value: Int): Void;

      @connected
      public appendU16Be(value: Int): Void;

      @connected
      public appendU16Le(value: Int): Void;

      @connected
      public appendI16Be(value: Int): Void;

      @connected
      public appendI16Le(value: Int): Void;

      @connected
      public appendI32Be(value: Int): Void;

      @connected
      public appendI32Le(value: Int): Void;

      @connected
      public appendU32Be(value: Int64): Void;

      @connected
      public appendU32Le(value: Int64): Void;

      @connected
      public appendI64Be(value: Int64): Void;

      @connected
      public appendI64Le(value: Int64): Void;

      @connected
      public appendU64BitsBe(value: Int64): Void;

      @connected
      public appendU64BitsLe(value: Int64): Void;

      /**
       * Rounds to the nearest binary32 value, ties to even; beyond its
       * range, an infinity of the same sign. NaN is `7FC00000`.
       */
      @connected
      public appendF32Be(value: Float64): Void {
        appendI32Be(value.toFloat32Bits());
      }

      @connected
      public appendF32Le(value: Float64): Void {
        appendI32Le(value.toFloat32Bits());
      }

      /** NaN is `7FF8000000000000`. */
      @connected
      public appendF64Be(value: Float64): Void;

      @connected
      public appendF64Le(value: Float64): Void;

      @connected
      public setU8(offset: Int, value: Int): Void;

      @connected
      public setI8(offset: Int, value: Int): Void;

      @connected
      public setU16Be(offset: Int, value: Int): Void;

      @connected
      public setU16Le(offset: Int, value: Int): Void;

      @connected
      public setI16Be(offset: Int, value: Int): Void;

      @connected
      public setI16Le(offset: Int, value: Int): Void;

      @connected
      public setI32Be(offset: Int, value: Int): Void;

      @connected
      public setI32Le(offset: Int, value: Int): Void;

      @connected
      public setU32Be(offset: Int, value: Int64): Void;

      @connected
      public setU32Le(offset: Int, value: Int64): Void;

      @connected
      public setI64Be(offset: Int, value: Int64): Void;

      @connected
      public setI64Le(offset: Int, value: Int64): Void;

      @connected
      public setU64BitsBe(offset: Int, value: Int64): Void;

      @connected
      public setU64BitsLe(offset: Int, value: Int64): Void;

      @connected
      public setF32Be(offset: Int, value: Float64): Void {
        setI32Be(offset, value.toFloat32Bits());
      }

      @connected
      public setF32Le(offset: Int, value: Float64): Void {
        setI32Le(offset, value.toFloat32Bits());
      }

      @connected
      public setF64Be(offset: Int, value: Float64): Void;

      @connected
      public setF64Le(offset: Int, value: Float64): Void;
    }
