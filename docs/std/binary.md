# `std/binary`: binary formats

```temper
let { BytesReader, toHex, fromHex, toBase64, fromBase64 } = import("std/binary");
```

Reading and writing binary data beyond core's
[`Bytes`](../language/types.md#class-bytes) and
[`BytesBuilder`](../language/types.md#class-bytesbuilder): a reader
that takes values in order, hex, base64, varints, unsigned arithmetic
on `Int64`s, and layouts, which declare a fixed record once. It's all
Temper, so it gives the same bytes on every backend.

Input from outside may be short or malformed, so that's a failure code
can handle: a read past the end, a bad digit, or a varint too long
bubbles. Misuse, which the caller can always avoid, as a negative
count or a zero divisor, panics.

## `BytesReader`

Reads from its bytes in order, each read moving its position past what
it read. A read that fails leaves the position where it was. A
position past the end, as an offset read from the input may be, is
accepted, and every read from it bubbles.

```temper
let { BytesReader } = import("std/binary");

let r = new BytesReader(hex"00 02 68 69 ff");
let length = r.readU16Be() orelse panic();
let text = String.fromUtf8(r.readBytes(length) orelse panic()) orelse panic();
console.log("${text} ${r.position} ${r.remaining}"); //!outputs "hi 4 1"
console.log((r.readU16Be() orelse -1).toString()); //!outputs "-1"
console.log(r.position.toString()); //!outputs "4"
// ✅
```

| Member | What it does |
|---|---|
| `new BytesReader(bytes, position = 0)` | A reader of `bytes` from `position`; panics for a negative position |
| `position`, `remaining` | Where the next read starts, and how many bytes are left, none past the end |
| `readU8()`, `readI8()` | One byte, as an `Int` |
| `readU16Be()`, `readU16Le()`, `readI16Be()`, `readI16Le()`, `readI32Be()`, `readI32Le()` | An `Int`, big or little endian |
| `readU32Be()`, `readU32Le()`, `readI64Be()`, `readI64Le()`, `readU64BitsBe()`, `readU64BitsLe()` | An `Int64`; a u64 of 2<sup>63</sup> or more is the negative `Int64` with the same bits |
| `readF32Be()`, `readF32Le()`, `readF64Be()`, `readF64Le()` | A `Float64` |
| `readBytes(count)` | The next `count` bytes; panics for a negative count |
| `skip(count)` | Moves past the next `count` bytes |
| `readUleb128()` | An unsigned LEB128 varint, as `Int64` bits; bubbles past ten bytes or 64 bits |
| `readZigzag()` | A zigzag varint, as protocol buffers' `sint64` |

## Hex and base64

```temper
let { toHex, fromHex, toBase64, fromBase64, toBase64Url } = import("std/binary");

let bytes = "hi?>".toUtf8();
console.log(toHex(bytes)); //!outputs "68693f3e"
console.log(toBase64(bytes)); //!outputs "aGk/Pg=="
console.log(toBase64Url(bytes)); //!outputs "aGk_Pg"
let back = fromHex("68693F3E") orelse panic();
console.log((back == bytes).toString()); //!outputs "true"
console.log((fromBase64("aGk/Pg") orelse hex"").length.toString()); //!outputs "0"
// ✅
```

| Function | What it does |
|---|---|
| `toHex(bytes)` | Lower-case hex digits, two a byte |
| `fromHex(text)` | The bytes that hex digits of either case spell; bubbles on anything else, as a space or an odd count |
| `toBase64(bytes)`, `fromBase64(text)` | RFC 4648's standard alphabet, padded with `=` |
| `toBase64Url(bytes)`, `fromBase64Url(text)` | Its URL and filename safe alphabet, unpadded |

The base64 decoders are strict: they bubble on characters outside the
alphabet, whitespace, padding other than what encoding gives, and
leftover bits that aren't zero.

## Varints

| Function | What it does |
|---|---|
| `appendUleb128(builder, value)` | Appends `value`, as unsigned `Int64` bits, as an unsigned LEB128 varint |
| `appendZigzag(builder, value)` | Appends `value` zigzag encoded, as a varint |
| `zigzagEncode(value)`, `zigzagDecode(value)` | Zigzag, which keeps small magnitudes small: 0, -1, 1, -2 to 0, 1, 2, 3 |

## Unsigned `Int64`

Temper has no unsigned types: a u64 read gives an `Int64` with the same
bits. These treat such values as unsigned.

```temper
let { compareUnsigned, divUnsigned, toUnsignedString } = import("std/binary");

let most = -1i64; // All 64 bits set.
console.log(toUnsignedString(most)); //!outputs "18446744073709551615"
console.log(compareUnsigned(most, 1i64).toString()); //!outputs "1"
console.log(divUnsigned(most, 10i64).toString()); //!outputs "1844674407370955161"
// ✅
```

| Function | What it does |
|---|---|
| `compareUnsigned(a, b)` | -1, 0, or 1 |
| `divUnsigned(a, b)`, `remUnsigned(a, b)` | The quotient, rounded toward zero, and the remainder; each panics for a zero divisor |
| `toUnsignedString(value)` | In decimal |

## Layouts

A layout declares how a class's properties are laid out as bytes, and
Temper generates the class's codec from it, the same bytes on every
backend.

```temper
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

| Generated member | What it does |
|---|---|
| `static byteSize` | How many bytes a value takes |
| `static encodeTo(value, out)` | Appends `value`'s bytes to a `BytesBuilder` |
| `static decode(bytes, offset)` | The value at `offset`; bubbles if the bytes run short, a `Boolean`'s byte is neither 0 nor 1, or checked padding isn't zero, at an offset past the end too; panics for a negative offset |
| `static decodeExact(bytes)` | As `decode(bytes, 0)`, but bubbles if bytes are left over |
| `encode()` | This value's bytes |

The constructor panics for a value its width can't hold ("value 256
out of range for u8"), or a `@count` value of another length, and
rounds an `@f32` value to the nearest f32, so every layout value
encodes, and a decoded value equals the one encoded; an `@f32` value
too large for an f32, which would round to an infinity, panics.

Not in a layout yet: nullable and `var` properties, type parameters,
and `String` and other variable-length types; read and write those
with a `BytesReader` and a `BytesBuilder`.

Source: [binary.temper.md](../../lib/std/binary/binary.temper.md).
