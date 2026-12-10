# Bytes

`Bytes` and `BytesBuilder` (RFC 663), each value built at run time so
backends run it rather than fold it. Each line logs bytes as lower-case
hex, or values read back.

    let toHex(b: Bytes): String {
      let out = new StringBuilder();
      for (var i = 0; i < b.length; i += 1) {
        let v = b[i];
        if (v < 16) { out.append("0"); }
        out.append(v.toString(16));
      }
      out.toString()
    }

    let built(f: Consumer<BytesBuilder>): Bytes {
      let b = new BytesBuilder();
      f(b);
      b.toBytes()
    }

Length, get, slice, concat, and equality by content: from different
builders, slices, and a concatenation.

    let abc = built { b => b.appendU8(0x61); b.appendU8(0x62); b.appendU8(0x63); };
    let same = built { b => b.appendUtf8("abc"); };
    let joined = Bytes.concat([abc.slice(0, 1), abc.slice(1, 3)]);
    console.log("${abc.length} ${abc[0]} ${abc.get(2)} ${toHex(abc.slice(1, 9))} [${toHex(abc.slice(2, 1))}]");
    console.log("${abc == same} ${abc == joined} ${abc == abc.slice(0, 2)} ${abc != same}");

A hex literal equals the bytes built.

    let literal = hex"00 ff 7F";
    console.log("${literal == built { b => b.appendU8(0); b.appendU8(255); b.appendU8(127); }} ${toHex(hex"CAfe")}");

One with every byte, more than a call's arguments can be in some
languages.

    let every = hex"000102030405060708090a0b0c0d0e0f101112131415161718191a1b1c1d1e1f202122232425262728292a2b2c2d2e2f303132333435363738393a3b3c3d3e3f404142434445464748494a4b4c4d4e4f505152535455565758595a5b5c5d5e5f606162636465666768696a6b6c6d6e6f707172737475767778797a7b7c7d7e7f808182838485868788898a8b8c8d8e8f909192939495969798999a9b9c9d9e9fa0a1a2a3a4a5a6a7a8a9aaabacadaeafb0b1b2b3b4b5b6b7b8b9babbbcbdbebfc0c1c2c3c4c5c6c7c8c9cacbcccdcecfd0d1d2d3d4d5d6d7d8d9dadbdcdddedfe0e1e2e3e4e5e6e7e8e9eaebecedeeeff0f1f2f3f4f5f6f7f8f9fafbfcfdfeff";
    console.log("${every.length} ${every[0]} ${every[127]} ${every[255]} ${every == built { b => for (var i = 0; i < 256; i += 1) { b.appendU8(i); } }}");

Builder snapshots, and backfilling a length.

    let b = new BytesBuilder();
    b.appendU8(1);
    let first = b.toBytes();
    b.setU8(0, 2);
    b.appendU16Be(0);
    b.appendUtf8("hi");
    b.setU16Be(1, b.length - 3);
    console.log("${toHex(first)} ${toHex(b.toBytes())}");

Every width, both byte orders, at their bounds.

    console.log(toHex(built { b =>
      b.appendU8(0);
      b.appendU8(255);
      b.appendI8(-128);
      b.appendI8(127);
    }));
    console.log(toHex(built { b => b.appendU16Be(0x1234); b.appendU16Le(0x1234); b.appendU16Le(65535); }));
    console.log(toHex(built { b => b.appendI16Be(-2); b.appendI16Le(-32768); b.appendI16Be(32767); }));
    let int32Min = -2147483647 - 1;
    console.log(toHex(built { b => b.appendI32Be(int32Min); b.appendI32Le(int32Min); b.appendI32Be(2147483647); }));
    console.log(toHex(built { b => b.appendU32Be(4294967295i64); b.appendU32Le(0x01020304i64); }));
    let int64Min = -9223372036854775807i64 - 1i64;
    console.log(toHex(built { b => b.appendI64Be(int64Min); b.appendI64Le(9223372036854775807i64); }));
    console.log(toHex(built { b => b.appendU64BitsBe(-1i64); b.appendU64BitsLe(0x0102030405060708i64); }));

Reads give the same values back, u32 as a non-negative `Int64`, and
u64 above `Int64`'s range as a negative one.

    let w = built { b =>
      b.appendU8(0x80);
      b.appendU16Le(0xFFFE);
      b.appendU32Be(4294967295i64);
      b.appendI64Le(int64Min);
      b.appendU64BitsBe(-1i64);
    };
    console.log("${w.getU8(0)} ${w.getI8(0)} ${w.getU16Le(1)} ${w.getI16Le(1)} ${w.getU16Be(1)}");
    console.log("${w.getU32Be(3)} ${w.getI32Be(3)} ${w.getU32Le(3)}");
    console.log("${w.getI64Le(7)} ${w.getI64Be(7)} ${w.getU64BitsBe(15)} ${w.getU64BitsLe(15)}");

f32 writes round to nearest, ties to even, and overflow to infinity:
1/3; 1 + 2^-24 and 1 + 3 * 2^-24, halfway cases; the largest finite
value, it plus a quarter and a half of its last place, the halfway point
to 2^128; -0.0, the infinities, and NaN.

    let two = 2.0;
    let largest = (two - two ** -23.0) * two ** 127.0;
    let f32s = built { b =>
      b.appendF32Be(1.0 / 3.0);
      b.appendF32Be(1.0 + two ** -24.0);
      b.appendF32Be(1.0 + 3.0 * two ** -24.0);
      b.appendF32Be(largest);
      b.appendF32Be(largest + two ** 102.0);
      b.appendF32Be(largest + two ** 103.0);
      b.appendF32Le(-0.0);
      b.appendF32Be(Infinity);
      b.appendF32Be(-Infinity);
      b.appendF32Be(NaN);
    };
    for (var i = 0; i < f32s.length; i += 4) {
      console.log(toHex(f32s.slice(i, i + 4)));
    }
    console.log("${f32s.getF32Be(0)} ${f32s.getF32Be(12) == largest} ${f32s.getF32Le(24)} ${f32s.getF32Be(36)}");
    let f64s = built { b => b.appendF64Be(1.5); b.appendF64Le(-0.0); b.appendF64Be(NaN); };
    console.log(toHex(f64s));
    console.log("${f64s.getF64Be(0)} ${f64s.getF64Le(8)} ${f64s.getF64Be(16)}");

UTF-8: 1- to 4-byte forms round-trip; overlong, surrogate, too large,
and truncated input fail strictly; Unicode's example of maximal
subparts decodes to four U+FFFD and then `A`.

    let text = "A\u{E9}\u{20AC}\u{1F600}";
    let utf8 = text.toUtf8();
    console.log("${toHex(utf8)} ${(String.fromUtf8(utf8) orelse "invalid") == text}");
    let codes(s: String): String {
      let out = new StringBuilder();
      for (let c: Int of s) { out.append(" ${c.toString(16)}"); }
      out.toString()
    }
    let bad(values: List<Int>): Bytes {
      built { b => for (let v of values) { b.appendU8(v); } }
    }
    for (let input of [[0xC0, 0xAF], [0xED, 0xA0, 0x80], [0xF4, 0x90, 0x80, 0x80], [0xE2, 0x82]]) {
      let bytes = bad(input);
      console.log("${toHex(bytes)}: ${String.fromUtf8(bytes) orelse "invalid"}${codes(String.fromUtf8Lossy(bytes))}");
    }
    let lossy = String.fromUtf8Lossy(bad([0xE1, 0x80, 0xE2, 0xF0, 0x91, 0x92, 0xF1, 0xBF, 0x41]));
    console.log("lossy:${codes(lossy)}");

A set whose offset and value are both bad panics for its offset: every
runtime checks the span first. The run ends there.

```text
@meta:arg expectRunFailure = true,
```

    let bothBad = new BytesBuilder();
    bothBad.appendU8(0);
    bothBad.setU8(5, 300);

```panic
index 5 out of bounds for length 1
```

```log
3 97 99 6263 []
true true false false
true cafe
256 0 127 255 true
01 0200026869
00ff807f
12343412ffff
fffe00807fff
80000000000000807fffffff
ffffffff04030201
8000000000000000ffffffffffffff7f
ffffffffffffffff0807060504030201
128 -128 65534 -2 65279
4294967295 -1 4294967295
-9223372036854775808 128 -1 -1
3eaaaaab
3f800000
3f800002
7f7fffff
7f7fffff
7f800000
00000080
7f800000
ff800000
7fc00000
0.3333333432674408 true -0.0 NaN
3ff800000000000000000000000000807ff8000000000000
1.5 -0.0 NaN
41c3a9e282acf09f9880 true
c0af: invalid fffd fffd
eda080: invalid fffd fffd fffd
f4908080: invalid fffd fffd fffd fffd
e282: invalid fffd
lossy: fffd fffd fffd fffd 41
```
