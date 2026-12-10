# Binary layouts

`@layout` classes (RFC 664) encode their properties as bytes, with
core's `Bytes` and `BytesBuilder` (RFC 663), and decode them. Each line
logs bytes as lower-case hex, or values read back.

```text
@meta:arg expectRunFailure = true,
```

    let {
      layout, be, le, u8, i8, u16, i16, i32, u32, i64, u64, f32, f64, pad, checkedPad, count
    } = import("std/binary");

    let hex(b: Bytes): String {
      let out = new StringBuilder();
      for (var i = 0; i < b.length; i += 1) {
        let v = b[i];
        if (v < 16) { out.append("0"); }
        out.append(v.toString(16));
      }
      out.toString()
    }

    let bytesOf(values: List<Int>): Bytes {
      let b = new BytesBuilder();
      for (let v of values) { b.appendU8(v); }
      b.toBytes()
    }

Every integer width at its bounds, in both byte orders: the layout's,
big endian, and little endian where a property says so.

    @layout @be @data class Ints(
      @u8 public a: Int,
      @i8 public b: Int,
      @u16 public c: Int,
      @i16 @le public d: Int,
      @i32 public e: Int,
      @i32 @le public f: Int,
      @u32 public g: Int64,
      @u32 @le public h: Int64,
    ) {}

    let ints = new Ints(255, -128, 65535, -2, -1, 258, 4294967295i64, 16909060i64);
    let intBytes = ints.encode();
    console.log("Ints ${Ints.byteSize}: ${hex(intBytes)}");
    let intsBack = Ints.decodeExact(intBytes) orelse panic();
    console.log(
      "${intsBack.a} ${intsBack.b} ${intsBack.c} ${intsBack.d} ${intsBack.e} ${intsBack.f} ${intsBack.g} ${intsBack.h}"
    );

```log
Ints 22: ff80fffffeffffffffff02010000ffffffff04030201
255 -128 65535 -2 -1 258 4294967295 16909060
```

64-bit integers and floats: i64 and u64 at their bounds (u64's largest
is -1 as an `Int64`), f32 and f64 in both byte orders, and a `@count`
list of f32s. An f32 property is rounded at construction, as an f32
write rounds: 1/3 to the nearest f32, and a value past the largest
finite f32 by a quarter of its last place down to it; so what's decoded
equals what was made.

    @layout @le @data class Wide(
      @i64 public a: Int64,
      @u64 public b: Int64,
      @f32 public c: Float64,
      @f64 @be public d: Float64,
      @count(2) @f32 @be public e: List<Float64>,
    ) {}

    let two = 2.0;
    let largest = (two - two ** -23.0) * two ** 127.0;
    let int64Min = -9223372036854775807i64 - 1i64;
    let wide = new Wide(int64Min, -1i64, 1.0 / 3.0, 1.5, [largest + two ** 102.0, -0.0]);
    let wideBytes = wide.encode();
    console.log("Wide ${Wide.byteSize}: ${hex(wideBytes)}");
    let top = wide.e[0];
    console.log("${wide.a} ${wide.b} ${wide.c} ${wide.c == 1.0 / 3.0} ${top == largest}");
    let wideBack = Wide.decodeExact(wideBytes) orelse panic();
    console.log(
      "${wideBack.a == wide.a} ${wideBack.b} ${wideBack.c == wide.c} ${wideBack.d} ${wideBack.e[0] == wide.e[0]} ${wideBack.e[1]}"
    );

```log
Wide 36: 0000000000000080ffffffffffffffffabaaaa3e3ff80000000000007f7fffff80000000
-9223372036854775808 -1 0.3333333432674408 false true
true -1 true 1.5 true -0.0
```

NaNs encode with RFC 663's canonical bits, `7FC00000` and
`7FF8000000000000`, whatever bits they were decoded from, so encoding
again gives other bytes only there.

    let nans = new BytesBuilder();
    nans.appendI64Le(0i64);
    nans.appendU64BitsLe(0i64);
    nans.appendU32Le(0x7FC00001i64);
    nans.appendU64BitsBe(0x7FF0000000000001i64);
    nans.appendU32Be(0x7FC00001i64);
    nans.appendU32Be(0i64);
    let nanBytes = nans.toBytes();
    let nanWide = Wide.decodeExact(nanBytes) orelse panic();
    console.log("${nanWide.c} ${nanWide.d} ${nanWide.e[0]}");
    console.log(hex(nanBytes));
    console.log(hex(nanWide.encode()));
    console.log(hex(new Wide(0i64, 0i64, NaN, NaN, [NaN, 0.0]).encode()));

```log
NaN NaN NaN
000000000000000000000000000000000100c07f7ff00000000000017fc0000100000000
000000000000000000000000000000000000c07f7ff80000000000007fc0000000000000
000000000000000000000000000000000000c07f7ff80000000000007fc0000000000000
```

Booleans, padding (zeros, checked or not), a nested layout, which keeps
its own byte order, `@count` lists of layouts, numbers, and Booleans,
and `@count` Bytes.

    @layout @le @data class Point(@i16 public x: Int, @i16 public y: Int) {}

    @layout @be @checkedPad(1) @data class Shape(
      public closed: Boolean,
      @pad(2) @u16 public id: Int,
      @checkedPad(1) public origin: Point,
      @count(2) public corners: List<Point>,
      @count(3) public tag: Bytes,
      @count(3) @u16 @le public weights: List<Int>,
      @count(2) public flags: List<Boolean>,
    ) {}

    let shape = new Shape(
      true,
      258,
      new Point(-1, 2),
      [new Point(1, 0), new Point(0, -2)],
      bytesOf([65, 66, 67]),
      [1, 256, 65535],
      [false, true],
    );
    let shapeBytes = shape.encode();
    console.log("Shape ${Shape.byteSize}: ${hex(shapeBytes)}");
    let shapeBack = Shape.decode(shapeBytes, 0) orelse panic();
    console.log(
      "${shapeBack.closed} ${shapeBack.id} ${shapeBack.origin.x},${shapeBack.origin.y} ${shapeBack.corners[1].y} ${hex(shapeBack.tag)} ${shapeBack.weights[2]} ${shapeBack.flags[1]}"
    );
    console.log("again: ${shapeBack.encode() == shapeBytes}");

```log
Shape 30: 010000010200ffff0200010000000000feff41424301000001ffff000100
true 258 -1,2 -2 414243 65535 true
again: true
```

Decoding reads at an offset, and fails as data on input that's too
short (an offset at the end, too), a Boolean byte other than 0 or 1,
non-zero checked padding, and for `decodeExact`, extra bytes. Unchecked
padding is ignored, so encoding again writes zeros there. A layout of no
bytes decodes at the end.

    let tryShape(b: Bytes): String {
      let decoded = Shape.decode(b, 0) orelse null;
      if (decoded == null) { "failed" } else { hex(decoded.encode()) }
    }
    let changed(at: Int, value: Int): Bytes {
      let b = new BytesBuilder();
      b.append(shapeBytes);
      b.setU8(at, value);
      b.toBytes()
    }
    let point = Point.decode(bytesOf([9, 9, 1, 0, 2, 0]), 2) orelse panic();
    console.log("point at 2: ${point.x},${point.y}");
    console.log("short: ${tryShape(shapeBytes.slice(0, 29))}");
    console.log("at the end: ${do { Point.decode(intBytes, intBytes.length); "decoded" } orelse "failed"}");
    console.log("bad Boolean: ${tryShape(changed(0, 2))}");
    console.log("checked padding: ${tryShape(changed(5, 1))}");
    console.log("checked trailing padding: ${tryShape(changed(29, 1))}");
    console.log("unchecked padding: ${tryShape(changed(1, 7))}");
    let longer = bytesOf([1, 2, 3, 4, 5]);
    console.log("exact, extra byte: ${do { Point.decodeExact(longer); "decoded" } orelse "failed"}");
    console.log("prefix of longer: ${(Point.decode(longer, 0) orelse panic()).y}");

    @layout @be @data class Marker {}
    console.log("no bytes, at the end: ${Marker.byteSize} ${do { Marker.decode(intBytes, intBytes.length); "decoded" } orelse "failed"}");

```log
point at 2: 1,2
short: failed
at the end: failed
bad Boolean: failed
checked padding: failed
checked trailing padding: failed
unchecked padding: 010000010200ffff0200010000000000feff41424301000001ffff000100
exact, extra byte: failed
prefix of longer: 1027
no bytes, at the end: 0 decoded
```

PNG's IHDR chunk (PNG, third edition, 11.2.1: width and height as four
bytes, then bit depth, color type, compression, filter, and interlace
methods as one byte each, in network byte order), whose data here is
read from `docs/images/lang-icons/py.png`, 64 by 78, 8 bits per channel,
RGBA; and encoded again, by the layout and by hand.

    @layout @be @data class Ihdr(
      @u32 public width: Int64,
      @u32 public height: Int64,
      @u8 public bitDepth: Int,
      @u8 public colorType: Int,
      @u8 public compressionMethod: Int,
      @u8 public filterMethod: Int,
      @u8 public interlaceMethod: Int,
    ) {}

    let ihdrByHand(h: Ihdr): Bytes {
      let out = new BytesBuilder();
      out.appendU32Be(h.width);
      out.appendU32Be(h.height);
      out.appendU8(h.bitDepth);
      out.appendU8(h.colorType);
      out.appendU8(h.compressionMethod);
      out.appendU8(h.filterMethod);
      out.appendU8(h.interlaceMethod);
      out.toBytes()
    }

    let chunk = bytesOf([0, 0, 0, 64, 0, 0, 0, 78, 8, 6, 0, 0, 0]);
    let ihdr = Ihdr.decodeExact(chunk) orelse panic();
    console.log(
      "IHDR ${Ihdr.byteSize}: ${ihdr.width} x ${ihdr.height}, depth ${ihdr.bitDepth}, color type ${ihdr.colorType}, interlace ${ihdr.interlaceMethod}"
    );
    console.log("${hex(ihdr.encode())} ${ihdr.encode() == ihdrByHand(ihdr)} ${ihdr.encode() == chunk}");

```log
IHDR 13: 64 x 78, depth 8, color type 6, interlace 0
000000400000004e0806000000 true true
```

Wasm's preamble (WebAssembly core spec, binary modules: the magic `00
61 73 6D` and version `01 00 00 00`), with the magic checked by hand.

    @layout @le @data class WasmPreamble(
      @count(4) public magic: Bytes,
      @u32 public version: Int64,
    ) {}

    let wasmMagic = bytesOf([0, 0x61, 0x73, 0x6D]);
    let isWasm(b: Bytes): Boolean {
      b.length >= WasmPreamble.byteSize &&
        (WasmPreamble.decode(b, 0) orelse panic()).magic == wasmMagic
    }

    let module = bytesOf([0, 97, 115, 109, 1, 0, 0, 0, 1, 4]);
    let preamble = WasmPreamble.decode(module, 0) orelse panic();
    console.log("wasm ${isWasm(module)} ${isWasm(chunk)} version ${preamble.version}");
    console.log(hex(new WasmPreamble(preamble.magic, 1i64).encode()));

```log
wasm true false version 1
0061736d01000000
```

A nested layout declared after the layout that uses it.

    @layout @be @data class Before(@u8 public tag: Int, public after: After) {}
    @layout @be @data class After(@u16 public n: Int) {}

    let before = new Before(1, new After(2));
    let beforeBack = Before.decodeExact(before.encode()) orelse panic();
    console.log("Before ${Before.byteSize}: ${hex(before.encode())} ${beforeBack.after.n}");

```log
Before 3: 010002 2
```

Checked padding of more than a byte, which decoding reads in a loop, a
`@count` list of Booleans, and unchecked trailing padding, which
decoding ignores.

    @layout @le @pad(2) @data class Padded(@checkedPad(3) @count(2) public flags: List<Boolean>) {}

    let padded = new Padded([true, false]);
    let paddedBytes = padded.encode();
    console.log("Padded ${Padded.byteSize}: ${hex(paddedBytes)}");
    let paddedChanged(at: Int): String {
      let b = new BytesBuilder();
      b.append(paddedBytes);
      b.setU8(at, 9);
      let decoded = Padded.decode(b.toBytes(), 0) orelse null;
      if (decoded == null) { "failed" } else { hex(decoded.encode()) }
    }
    console.log("wide checked padding: ${paddedChanged(2)}");
    console.log("bad Boolean in a list: ${paddedChanged(4)}");
    console.log("unchecked trailing padding: ${paddedChanged(6)}");

```log
Padded 7: 00000001000000
wide checked padding: failed
bad Boolean in a list: failed
unchecked trailing padding: 00000001000000
```

A value outside its width's range panics where it's made, with RFC
663's message for that width, as an append of it would. A panic ends
the run, so this goes last:

    let tooWide = new Ihdr(4294967296i64, 78i64, 8, 6, 0, 0, 0);
    console.log("made ${tooWide.width}");

The run must end in that panic, as each backend's panic ends one
(testkit's `check_case`):

```panic
value 4294967296 out of range for u32
```
