# Bytes across backends

RFC 663's cross-backend matrix: every width, both byte orders, at the
edges of each value's range, and a UTF-8 corpus, written by each
backend's generated code and logged as hex, so every backend's bytes
match one expected log; then the same bytes as hex literals, read back
by each backend. Every backend writes these bytes and reads them, so
each reads what every other writes.

    let toHex(b: Bytes): String {
      let out = new StringBuilder();
      for (var i = 0; i < b.length; i += 1) {
        let v = b[i];
        if (v < 16) { out.append("0"); }
        out.append(v.toString(16));
      }
      out.toString()
    }

    let written(f: Consumer<BytesBuilder>): Bytes {
      let b = new BytesBuilder();
      f(b);
      b.toBytes()
    }

    let int32Min = -2147483647 - 1;
    let int64Min = -9223372036854775807i64 - 1i64;
    let two = 2.0;
    let u8s = [0, 1, 127, 128, 255];
    let i8s = [-128, -1, 0, 1, 127];
    let u16s = [0, 1, 0x1234, 0x7FFF, 0x8000, 0xFFFF];
    let i16s = [-32768, -1, 0, 1, 32767];
    let i32s = [int32Min, -1, 0, 1, 0x12345678, 2147483647];
    let u32s = [0i64, 1i64, 0x12345678i64, 2147483648i64, 4294967295i64];
    let i64s = [int64Min, -1i64, 0i64, 1i64, 0x0123456789ABCDEFi64, 9223372036854775807i64];
    let f32s = [
      0.0, -0.0, 1.0, -1.5, 1.0 / 3.0, (two - two ** -23.0) * two ** 127.0,
      two ** -126.0, two ** -149.0, Infinity, -Infinity, NaN,
    ];
    let f64s = [
      0.0, -0.0, 1.0, -1.5, 1.0 / 3.0, (two - two ** -52.0) * two ** 1023.0,
      two ** -1022.0, two ** -1074.0, Infinity, -Infinity, NaN,
    ];
    let text = "A\u{0}\u{7F}\u{80}\u{7FF}\u{800}\u{D7FF}\u{E000}\u{FFFD}\u{FFFF}\u{10000}\u{10FFFF}";

Written, a line of hex per group.

    let groups = [
      written { b =>
        for (let v of u8s) { b.appendU8(v); }
        for (let v of i8s) { b.appendI8(v); }
      },
      written { b => for (let v of u16s) { b.appendU16Be(v); b.appendU16Le(v); } },
      written { b => for (let v of i16s) { b.appendI16Be(v); b.appendI16Le(v); } },
      written { b => for (let v of i32s) { b.appendI32Be(v); b.appendI32Le(v); } },
      written { b => for (let v of u32s) { b.appendU32Be(v); b.appendU32Le(v); } },
      written { b =>
        for (let v of i64s) {
          b.appendI64Be(v);
          b.appendI64Le(v);
          b.appendU64BitsBe(v);
          b.appendU64BitsLe(v);
        }
      },
      written { b => for (let v of f32s) { b.appendF32Be(v); b.appendF32Le(v); } },
      written { b => for (let v of f64s) { b.appendF64Be(v); b.appendF64Le(v); } },
      written { b => b.appendUtf8(text); },
    ];
    for (let g of groups) {
      console.log(toHex(g));
    }

The same bytes, as the interpreter wrote them, equal what this backend
wrote, and read back, each value's big- and little-endian copies apart.

    let goldens = [
      hex"00017f80ff80ff00017f",
      hex"0000000000010100123434127fffff7f80000080ffffffff",
      hex"80000080ffffffff00000000000101007fffff7f",
      hex"8000000000000080ffffffffffffffff0000000000000000000000010100000012345678785634127fffffffffffff7f",
      hex"0000000000000000000000010100000012345678785634128000000000000080ffffffffffffffff",
      hex"8000000000000000000000000000008080000000000000000000000000000080ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff000000000000000000000000000000000000000000000000000000000000000000000000000000010100000000000000000000000000000101000000000000000123456789abcdefefcdab89674523010123456789abcdefefcdab89674523017fffffffffffffffffffffffffffff7f7fffffffffffffffffffffffffffff7f",
      hex"000000000000000080000000000000803f8000000000803fbfc000000000c0bf3eaaaaababaaaa3e7f7fffffffff7f7f008000000000800000000001010000007f8000000000807fff800000000080ff7fc000000000c07f",
      hex"00000000000000000000000000000000800000000000000000000000000000803ff0000000000000000000000000f03fbff8000000000000000000000000f8bf3fd5555555555555555555555555d53f7fefffffffffffffffffffffffffef7f00100000000000000000000000001000000000000000000101000000000000007ff0000000000000000000000000f07ffff0000000000000000000000000f0ff7ff8000000000000000000000000f87f",
      hex"41007fc280dfbfe0a080ed9fbfee8080efbfbdefbfbff0908080f48fbfbf",
    ];
    var same = true;
    for (var i = 0; i < groups.length; i += 1) {
      same = same && groups[i] == goldens[i];
    }
    console.log("same ${same}");
    let line = new StringBuilder();
    let g0 = goldens[0];
    for (var at = 0; at < 5; at += 1) { line.append(" ${g0.getU8(at)}"); }
    for (var at = 5; at < 10; at += 1) { line.append(" ${g0.getI8(at)}"); }
    console.log("u8 i8:${line.toString()}");
    let g1 = goldens[1];
    let u16Line = new StringBuilder();
    for (var at = 0; at < g1.length; at += 4) { u16Line.append(" ${g1.getU16Be(at)}/${g1.getU16Le(at + 2)}"); }
    console.log("u16:${u16Line.toString()}");
    let g2 = goldens[2];
    let i16Line = new StringBuilder();
    for (var at = 0; at < g2.length; at += 4) { i16Line.append(" ${g2.getI16Be(at)}/${g2.getI16Le(at + 2)}"); }
    console.log("i16:${i16Line.toString()}");
    let g3 = goldens[3];
    let i32Line = new StringBuilder();
    for (var at = 0; at < g3.length; at += 8) { i32Line.append(" ${g3.getI32Be(at)}/${g3.getI32Le(at + 4)}"); }
    console.log("i32:${i32Line.toString()}");
    let g4 = goldens[4];
    let u32Line = new StringBuilder();
    for (var at = 0; at < g4.length; at += 8) { u32Line.append(" ${g4.getU32Be(at)}/${g4.getU32Le(at + 4)}"); }
    console.log("u32:${u32Line.toString()}");
    let g5 = goldens[5];
    let i64Line = new StringBuilder();
    for (var at = 0; at < g5.length; at += 32) {
      i64Line.append(" ${g5.getI64Be(at)}/${g5.getI64Le(at + 8)}/${g5.getU64BitsBe(at + 16)}/${g5.getU64BitsLe(at + 24)}");
    }
    console.log("i64 u64:${i64Line.toString()}");

Floats read back are written again and compared, bit for bit, since
hosts print the extreme ones differently.

    let g6 = goldens[6];
    let f32Back = written { b =>
      for (var at = 0; at < g6.length; at += 8) { b.appendF32Be(g6.getF32Be(at)); b.appendF32Le(g6.getF32Le(at + 4)); }
    };
    let g7 = goldens[7];
    let f64Back = written { b =>
      for (var at = 0; at < g7.length; at += 16) { b.appendF64Be(g7.getF64Be(at)); b.appendF64Le(g7.getF64Le(at + 8)); }
    };
    console.log("f32 ${f32Back == g6} ${g6.getF32Be(16)} ${g6.getF32Le(28)} f64 ${f64Back == g7} ${g7.getF64Be(48)}");
    let decoded = String.fromUtf8(goldens[8]) orelse "invalid";
    let codes = new StringBuilder();
    for (let c: Int of decoded) { codes.append(" ${c.toString(16)}"); }
    console.log("utf-8 ${decoded == text}:${codes.toString()}");

`Float64`'s binary32 members at B5's edges: 1/3, 1 + 2^-24 and 1 + 3 *
2^-24, the largest finite value plus a quarter and a half of its last
place, -0.0, the infinities, and NaN; as `toFloat32Bits` gives them, and
as `roundToFloat32`'s values' binary64 bits.

    let largest32 = (two - two ** -23.0) * two ** 127.0;
    let edges = [
      1.0 / 3.0, 1.0 + two ** -24.0, 1.0 + 3.0 * two ** -24.0, largest32 + two ** 102.0,
      largest32 + two ** 103.0, -0.0, Infinity, -Infinity, NaN,
    ];
    console.log(toHex(written { b => for (let x of edges) { b.appendI32Be(x.toFloat32Bits()); } }));
    console.log(toHex(written { b => for (let x of edges) { b.appendF64Be(x.roundToFloat32()); } }));

```log
00017f80ff80ff00017f
0000000000010100123434127fffff7f80000080ffffffff
80000080ffffffff00000000000101007fffff7f
8000000000000080ffffffffffffffff0000000000000000000000010100000012345678785634127fffffffffffff7f
0000000000000000000000010100000012345678785634128000000000000080ffffffffffffffff
8000000000000000000000000000008080000000000000000000000000000080ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff000000000000000000000000000000000000000000000000000000000000000000000000000000010100000000000000000000000000000101000000000000000123456789abcdefefcdab89674523010123456789abcdefefcdab89674523017fffffffffffffffffffffffffffff7f7fffffffffffffffffffffffffffff7f
000000000000000080000000000000803f8000000000803fbfc000000000c0bf3eaaaaababaaaa3e7f7fffffffff7f7f008000000000800000000001010000007f8000000000807fff800000000080ff7fc000000000c07f
00000000000000000000000000000000800000000000000000000000000000803ff0000000000000000000000000f03fbff8000000000000000000000000f8bf3fd5555555555555555555555555d53f7fefffffffffffffffffffffffffef7f00100000000000000000000000001000000000000000000101000000000000007ff0000000000000000000000000f07ffff0000000000000000000000000f0ff7ff8000000000000000000000000f87f
41007fc280dfbfe0a080ed9fbfee8080efbfbdefbfbff0908080f48fbfbf
same true
u8 i8: 0 1 127 128 255 -128 -1 0 1 127
u16: 0/0 1/1 4660/4660 32767/32767 32768/32768 65535/65535
i16: -32768/-32768 -1/-1 0/0 1/1 32767/32767
i32: -2147483648/-2147483648 -1/-1 0/0 1/1 305419896/305419896 2147483647/2147483647
u32: 0/0 1/1 305419896/305419896 2147483648/2147483648 4294967295/4294967295
i64 u64: -9223372036854775808/-9223372036854775808/-9223372036854775808/-9223372036854775808 -1/-1/-1/-1 0/0/0/0 1/1/1/1 81985529216486895/81985529216486895/81985529216486895/81985529216486895 9223372036854775807/9223372036854775807/9223372036854775807/9223372036854775807
f32 true 1.0 -1.5 f64 true -1.5
utf-8 true: 41 0 7f 80 7ff 800 d7ff e000 fffd ffff 10000 10ffff
3eaaaaab3f8000003f8000027f7fffff7f800000800000007f800000ff8000007fc00000
3fd55555600000003ff00000000000003ff000004000000047efffffe00000007ff000000000000080000000000000007ff0000000000000fff00000000000007ff8000000000000
```
