# Binary

Reading and writing binary data beyond core's `Bytes` and
`BytesBuilder`: a reader that takes values in order, hex, base64,
LEB128 varints and zigzag, and unsigned arithmetic on `Int64`s that
hold 64-bit unsigned values.

```temper inert
let { BytesReader, toHex, fromHex, toBase64, fromBase64 } = import("std/binary");
```

Input from outside, which may be short or malformed, is data: a read
past the end, a bad digit, or a varint too long bubbles. Misuse, which
the caller can always avoid, as a negative count or a zero divisor,
panics.

## BytesReader

*BytesReader* reads from its bytes in order, from a position that each
read moves past what it read. A read that fails leaves the position
where it was. A position past the end may come from the input, as an
offset a file stores does, so it's accepted, and every read from it
fails.

    export class BytesReader {
      private let bytes: Bytes;
      private var at: Int;

      /** Reads [bytes] from [position], which panics if it's negative. */
      public constructor(bytes: Bytes, position: Int = 0) {
        if (position < 0) {
          panic("index ${position} out of bounds for length ${bytes.length}");
        }
        this.bytes = bytes;
        at = position;
      }

      /** Where the next read starts. */
      public get position(): Int { at }

      /** How many bytes are left to read, none past the end. */
      public get remaining(): Int {
        if (at < bytes.length) { bytes.length - at } else { 0 }
      }

The offset of the next [count] bytes, moving past them, or a bubble if
fewer are left.

      private take(count: Int): Int throws Bubble {
        if (count < 0) {
          panic("count ${count} is negative");
        }
        if (count > remaining) {
          truncated();
        }
        let start = at;
        at += count;
        start
      }

      public readU8(): Int throws Bubble { bytes.getU8(take(1)) }
      public readI8(): Int throws Bubble { bytes.getI8(take(1)) }
      public readU16Be(): Int throws Bubble { bytes.getU16Be(take(2)) }
      public readU16Le(): Int throws Bubble { bytes.getU16Le(take(2)) }
      public readI16Be(): Int throws Bubble { bytes.getI16Be(take(2)) }
      public readI16Le(): Int throws Bubble { bytes.getI16Le(take(2)) }
      public readI32Be(): Int throws Bubble { bytes.getI32Be(take(4)) }
      public readI32Le(): Int throws Bubble { bytes.getI32Le(take(4)) }
      public readU32Be(): Int64 throws Bubble { bytes.getU32Be(take(4)) }
      public readU32Le(): Int64 throws Bubble { bytes.getU32Le(take(4)) }
      public readI64Be(): Int64 throws Bubble { bytes.getI64Be(take(8)) }
      public readI64Le(): Int64 throws Bubble { bytes.getI64Le(take(8)) }
      public readU64BitsBe(): Int64 throws Bubble { bytes.getU64BitsBe(take(8)) }
      public readU64BitsLe(): Int64 throws Bubble { bytes.getU64BitsLe(take(8)) }
      public readF32Be(): Float64 throws Bubble { bytes.getF32Be(take(4)) }
      public readF32Le(): Float64 throws Bubble { bytes.getF32Le(take(4)) }
      public readF64Be(): Float64 throws Bubble { bytes.getF64Be(take(8)) }
      public readF64Le(): Float64 throws Bubble { bytes.getF64Le(take(8)) }

      /** The next [count] bytes. */
      public readBytes(count: Int): Bytes throws Bubble {
        let start = take(count);
        bytes.slice(start, start + count)
      }

      /** Moves past the next [count] bytes. */
      public skip(count: Int): Void throws Bubble {
        take(count);
      }

An unsigned LEB128 varint, as `Int64` bits: seven bits a byte, the
low group first, each byte but the last with its high bit set. One
longer than ten bytes, or whose value needs more than 64 bits, bubbles.

      public readUleb128(): Int64 throws Bubble {
        var result = 0i64;
        var shift = 0;
        var next = at;
        var more = true;
        while (more) {
          if (shift > 63) {
            varintTooLong();
          }
          if (next >= bytes.length) {
            truncated();
          }
          let byte = bytes[next];
          next += 1;
          let group = (byte & 0x7F).toInt64();
          if (shift == 63 && group > 1i64) {
            varintTooLong();
          }
          result = result + (group << shift);
          shift += 7;
          more = byte >= 0x80;
        }
        at = next;
        result
      }

A zigzag varint: [readUleb128]'s value, zigzag decoded ([zigzagDecode]).

      public readZigzag(): Int64 throws Bubble {
        zigzagDecode(readUleb128())
      }
    }

## Varints

Appends [value], as unsigned `Int64` bits, as an unsigned LEB128
varint.

    export let appendUleb128(builder: BytesBuilder, value: Int64): Void {
      var rest = value;
      var more = true;
      while (more) {
        let group = (rest & 0x7Fi64).toInt32Unsafe();
        rest = rest >>> 7;
        more = rest != 0i64;
        if (more) {
          builder.appendU8(group | 0x80);
        } else {
          builder.appendU8(group);
        }
      }
    }

Appends [value] zigzag encoded, as an unsigned LEB128 varint.

    export let appendZigzag(builder: BytesBuilder, value: Int64): Void {
      appendUleb128(builder, zigzagEncode(value));
    }

Zigzag maps signed values to unsigned ones that small magnitudes keep
small: 0, -1, 1, -2, 2 to 0, 1, 2, 3, 4.

    export let zigzagEncode(value: Int64): Int64 {
      (value << 1) ^ (value >> 63)
    }

    export let zigzagDecode(value: Int64): Int64 {
      (value >>> 1) ^ -(value & 1i64)
    }

## Hex

    let hexDigits = [
      char'0', char'1', char'2', char'3', char'4', char'5', char'6', char'7',
      char'8', char'9', char'a', char'b', char'c', char'd', char'e', char'f',
    ];

[bytes] as lower-case hex digits, two a byte.

    export let toHex(bytes: Bytes): String {
      let out = new StringBuilder();
      for (var i = 0; i < bytes.length; i += 1) {
        let byte = bytes[i];
        out.appendCodePoint(hexDigits[byte >> 4]) orelse panic();
        out.appendCodePoint(hexDigits[byte & 0xF]) orelse panic();
      }
      out.toString()
    }

The bytes that hex digits, two a byte, either case, spell; anything
else, as an odd count or a space, bubbles.

    export let fromHex(text: String): Bytes throws Bubble {
      let out = new BytesBuilder();
      var high = -1;
      for (let c: Int of text) {
        let digit = hexDigit(c);
        if (digit < 0) {
          badDigit();
        }
        if (high < 0) {
          high = digit;
        } else {
          out.appendU8(high * 16 + digit);
          high = -1;
        }
      }
      if (high >= 0) {
        truncated();
      }
      out.toBytes()
    }

    let hexDigit(c: Int): Int {
      if (char'0' <= c && c <= char'9') {
        c - char'0'
      } else if (char'a' <= c && c <= char'f') {
        c - char'a' + 10
      } else if (char'A' <= c && c <= char'F') {
        c - char'A' + 10
      } else {
        -1
      }
    }

## Base64

RFC 4648's base64: its standard alphabet, padded with `=` to a multiple
of four characters, and its URL and filename safe alphabet, with `-`
and `_` for the last two values, unpadded. Decoders are strict: they
reject characters outside the alphabet, whitespace, padding other than
what encoding gives, and bits left over that aren't zero.

The character for a six-bit value, in the URL alphabet if [url].

    let base64Char(value: Int, url: Boolean): Int {
      if (value < 26) {
        char'A' + value
      } else if (value < 52) {
        char'a' + value - 26
      } else if (value < 62) {
        char'0' + value - 52
      } else if (url) {
        if (value == 62) { char'-' } else { char'_' }
      } else {
        if (value == 62) { char'+' } else { char'/' }
      }
    }

The six-bit value of a character, or -1.

    let base64Value(c: Int, url: Boolean): Int {
      if (char'A' <= c && c <= char'Z') {
        c - char'A'
      } else if (char'a' <= c && c <= char'z') {
        c - char'a' + 26
      } else if (char'0' <= c && c <= char'9') {
        c - char'0' + 52
      } else if (c == base64Char(62, url)) {
        62
      } else if (c == base64Char(63, url)) {
        63
      } else {
        -1
      }
    }

    let encodeBase64(bytes: Bytes, url: Boolean): String {
      let out = new StringBuilder();
      let length = bytes.length;
      var i = 0;
      while (i < length) {
        let left = length - i;
        let b0 = bytes[i];
        var b1 = 0;
        if (left > 1) { b1 = bytes[i + 1]; }
        var b2 = 0;
        if (left > 2) { b2 = bytes[i + 2]; }
        out.appendCodePoint(base64Char(b0 >> 2, url)) orelse panic();
        out.appendCodePoint(base64Char(((b0 & 3) << 4) | (b1 >> 4), url)) orelse panic();
        if (left > 1) {
          out.appendCodePoint(base64Char(((b1 & 0xF) << 2) | (b2 >> 6), url)) orelse panic();
        } else if (!url) {
          out.append("=");
        }
        if (left > 2) {
          out.appendCodePoint(base64Char(b2 & 0x3F, url)) orelse panic();
        } else if (!url) {
          out.append("=");
        }
        i += 3;
      }
      out.toString()
    }

    let decodeBase64(text: String, url: Boolean): Bytes throws Bubble {
      let out = new BytesBuilder();
      var group = 0;
      var tail = 0;
      var pads = 0;
      for (let c: Int of text) {
        if (!url && c == char'=') {
          pads += 1;
        } else {
          let value = base64Value(c, url);
          if (value < 0) {
            badDigit();
          }
          if (pads > 0) {
            badPadding();
          }
          group = (group << 6) | value;
          tail += 1;
          if (tail == 4) {
            out.appendU8(group >> 16);
            out.appendU8((group >> 8) & 0xFF);
            out.appendU8(group & 0xFF);
            group = 0;
            tail = 0;
          }
        }
      }
      if (tail == 1) {
        truncated();
      }
      if (!url && ((tail + pads) % 4 != 0 || pads > 2 || (pads > 0 && tail == 0))) {
        badPadding();
      }
      if (tail == 2) {
        if ((group & 0xF) != 0) {
          badPadding();
        }
        out.appendU8(group >> 4);
      } else if (tail == 3) {
        if ((group & 3) != 0) {
          badPadding();
        }
        out.appendU8(group >> 10);
        out.appendU8((group >> 2) & 0xFF);
      }
      out.toBytes()
    }

    export let toBase64(bytes: Bytes): String { encodeBase64(bytes, false) }
    export let fromBase64(text: String): Bytes throws Bubble { decodeBase64(text, false) }
    export let toBase64Url(bytes: Bytes): String { encodeBase64(bytes, true) }
    export let fromBase64Url(text: String): Bytes throws Bubble { decodeBase64(text, true) }

## Layouts

A layout declares how a class's properties are laid out as bytes, and
the compiler generates the class's codec from it: a static `byteSize`,
`encodeTo(value, out)`, `decode(bytes, offset)`, and
`decodeExact(bytes)`, and an `encode()` method.

```temper inert
let { layout, be, u8, u32 } = import("std/binary");

@layout @be @data class Ihdr(
  @u32 public width: Int64,
  @u32 public height: Int64,
  @u8 public bitDepth: Int,
  @u8 public colorType: Int,
  @u8 public compressionMethod: Int,
  @u8 public filterMethod: Int,
  @u8 public interlaceMethod: Int,
) {}

let ihdr = new Ihdr(64i64, 78i64, 8, 6, 0, 0, 0);
let bytes = ihdr.encode();
let back = Ihdr.decodeExact(bytes) orelse panic();
console.log("${Ihdr.byteSize} ${bytes.length} ${back.height}"); //!outputs "13 13 78"
// ✅
```

`@layout`, with one of `@be` and `@le` for its byte order, goes on a
`@data` class whose every property is a constructor parameter. The
bytes are the properties in the order declared, with nothing between
them but the padding written.

| Property type | Field layout | Bytes |
|---|---|---|
| `Int` | `@u8`, `@i8`, `@u16`, `@i16`, `@i32` | 1, 1, 2, 2, 4 |
| `Int64` | `@u32`, `@i64`, `@u64` (as bits) | 4, 8, 8 |
| `Float64` | `@f32`, `@f64` | 4, 8 |
| `Boolean` | none: one byte, 0 or 1 | 1 |
| another layout of the library | none: its own bytes | its `byteSize` |
| `Bytes` | `@count(n)` | `n` |
| `List<T>` | `@count(n)`, and `T`'s field layout if it takes one | `n` times `T`'s |

`@be` or `@le` on a property overrides the layout's byte order for it.
`@pad(n)` puts `n` zero bytes before a property, or on the class, after
the last; `@checkedPad(n)` also makes padding that isn't zero a decode
failure.

The constructor panics for a value its width can't hold, or a `@count`
value of another length, and rounds an `@f32` value to the nearest f32,
so every layout value encodes; an `@f32` value too large for an f32,
which would round to an infinity, panics. Decoding bubbles on input
that runs short, from an offset past the end too, a `Boolean` byte
that's neither 0 nor 1, checked padding that isn't zero, and, for
`decodeExact`, bytes left over; a negative offset panics.

The names are exported as strings until a library can export a
decorator.

    export let layout = "layout";
    export let be = "be";
    export let le = "le";
    export let u8 = "u8";
    export let i8 = "i8";
    export let u16 = "u16";
    export let i16 = "i16";
    export let i32 = "i32";
    export let u32 = "u32";
    export let i64 = "i64";
    export let u64 = "u64";
    export let f32 = "f32";
    export let f64 = "f64";
    export let pad = "pad";
    export let checkedPad = "checkedPad";
    export let count = "count";

## Unsigned Int64

Unsigned arithmetic on `Int64`s that hold 64-bit unsigned values, as a
u64 read gives them: a value of 2^63 or more is the negative `Int64`
with the same bits.

    let signBit = -9223372036854775807i64 - 1i64;

-1, 0, or 1 as [a] is less than, equal to, or greater than [b], both
unsigned.

    export let compareUnsigned(a: Int64, b: Int64): Int {
      let x = a ^ signBit;
      let y = b ^ signBit;
      if (x < y) { -1 } else if (x > y) { 1 } else { 0 }
    }

[a] divided by [b], both unsigned, rounded toward zero; a zero [b]
panics, as integer division by zero is a bug. Halving [a] first makes
it non-negative, so the signed quotient of the half, doubled, is the
answer or one less.

    export let divUnsigned(a: Int64, b: Int64): Int64 {
      if (b == 0i64) {
        panic("division by zero");
      }
      if (b < 0i64) {
        if (compareUnsigned(a, b) < 0) { 0i64 } else { 1i64 }
      } else if (a >= 0i64) {
        a / b orelse panic()
      } else {
        let quotient = ((a >>> 1) / b orelse panic()) << 1;
        let rest = a - quotient * b;
        if (compareUnsigned(rest, b) >= 0) { quotient + 1i64 } else { quotient }
      }
    }

    export let remUnsigned(a: Int64, b: Int64): Int64 {
      a - divUnsigned(a, b) * b
    }

[value], unsigned, in decimal.

    export let toUnsignedString(value: Int64): String {
      if (value >= 0i64) {
        value.toString()
      } else {
        let quotient = divUnsigned(value, 10i64);
        let digit = value - quotient * 10i64;
        "${quotient}${digit}"
      }
    }

## Failures

    let truncated(): Void throws Bubble { bubble(); }
    let badDigit(): Void throws Bubble { bubble(); }
    let badPadding(): Void throws Bubble { bubble(); }
    let varintTooLong(): Void throws Bubble { bubble(); }
