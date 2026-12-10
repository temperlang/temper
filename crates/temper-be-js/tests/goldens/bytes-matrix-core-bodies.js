import {
  bubble,
  bytesBuilderAppendF64Be,
  bytesBuilderAppendF64Le,
  bytesBuilderAppendI16Be,
  bytesBuilderAppendI16Le,
  bytesBuilderAppendI32Be,
  bytesBuilderAppendI32Le,
  bytesBuilderAppendI64Be,
  bytesBuilderAppendI64Le,
  bytesBuilderAppendI8,
  bytesBuilderAppendU16Be,
  bytesBuilderAppendU16Le,
  bytesBuilderAppendU32Be,
  bytesBuilderAppendU32Le,
  bytesBuilderAppendU64BitsBe,
  bytesBuilderAppendU64BitsLe,
  bytesBuilderAppendU8,
  bytesBuilderAppendUtf8,
  bytesBuilderConstructor,
  bytesBuilderToBytes,
  bytesEq,
  bytesGet,
  bytesGetF64Be,
  bytesGetF64Le,
  bytesGetI16Be,
  bytesGetI16Le,
  bytesGetI32Be,
  bytesGetI32Le,
  bytesGetI64Be,
  bytesGetI64Le,
  bytesGetI8,
  bytesGetU16Be,
  bytesGetU16Le,
  bytesGetU32Be,
  bytesGetU32Le,
  bytesGetU64BitsBe,
  bytesGetU64BitsLe,
  bytesGetU8,
  clampInt64,
  cmpFloat64,
  eqFloat64,
  float64ToInt32Unsafe,
  float64ToString,
  fromValidUtf8,
  listedGet,
  stringGet,
  stringNext,
} from "@temperlang/core";

/**
 * @param {number} float64
 * @returns {number}
 */
function float64ToFloat32Bits_(float64) {
  if (eqFloat64(float64, NaN)) {
    return 2143289344;
  }
  let sign = 0;
  let a = float64;
  if (cmpFloat64(a, 0.0) < 0) {
    sign = (-2147483647 - 1) | 0;
    a = -a;
  }
  const p1 = 2.0;
  const p2 = p1 * p1;
  const p4 = p2 * p2;
  const p8 = p4 * p4;
  const p16 = p8 * p8;
  const p32 = p16 * p16;
  const p64 = p32 * p32;
  const p128 = p64 * p64;
  if (cmpFloat64(a, p128) >= 0) {
    return sign | 2139095040;
  }
  const whole = p32 * p16 * p4;
  if (cmpFloat64(a * p128, p2) < 0) {
    const units = a * p128 * p16 * p4 * p1;
    return sign | float64ToInt32Unsafe(units + whole - whole);
  }
  const h1 = 0.5;
  const h2 = h1 * h1;
  const h4 = h2 * h2;
  const h8 = h4 * h4;
  const h16 = h8 * h8;
  const h32 = h16 * h16;
  const h64 = h32 * h32;
  const h128 = h64 * h64;
  let m = a * p128 * h2;
  let exponent = -126.0;
  if (cmpFloat64(m, p128) >= 0) {
    m = m * h128;
    exponent = exponent + 128.0;
  }
  if (cmpFloat64(m, p64) >= 0) {
    m = m * h64;
    exponent = exponent + 64.0;
  }
  if (cmpFloat64(m, p32) >= 0) {
    m = m * h32;
    exponent = exponent + 32.0;
  }
  if (cmpFloat64(m, p16) >= 0) {
    m = m * h16;
    exponent = exponent + 16.0;
  }
  if (cmpFloat64(m, p8) >= 0) {
    m = m * h8;
    exponent = exponent + 8.0;
  }
  if (cmpFloat64(m, p4) >= 0) {
    m = m * h4;
    exponent = exponent + 4.0;
  }
  if (cmpFloat64(m, p2) >= 0) {
    m = m * h2;
    exponent = exponent + 2.0;
  }
  if (cmpFloat64(m, p1) >= 0) {
    m = m * h1;
    exponent = exponent + 1.0;
  }
  const unit = p16 * p4 * p2 * p1;
  const significand = m * unit + whole - whole;
  return sign | float64ToInt32Unsafe((exponent + 126.0) * unit + significand);
}

/**
 * @param {import("@temperlang/core/bytes.js").BytesBuilder} bytesBuilder
 * @param {number} value
 */
function bytesBuilderAppendF32Be_(bytesBuilder, value) {
  bytesBuilderAppendI32Be(bytesBuilder, float64ToFloat32Bits_(value));
}

/**
 * @param {import("@temperlang/core/bytes.js").BytesBuilder} bytesBuilder
 * @param {number} value
 */
function bytesBuilderAppendF32Le_(bytesBuilder, value) {
  bytesBuilderAppendI32Le(bytesBuilder, float64ToFloat32Bits_(value));
}

/**
 * @param {number} bits
 * @returns {number}
 */
function float64FromFloat32Bits_(bits) {
  const exponent = (bits >> 23) & 255;
  const fraction = bits & 8388607;
  let magnitude = Infinity;
  if (exponent === 255 && !eqFloat64(fraction, 0.0)) {
    return NaN;
  }
  if (exponent !== 255) {
    const p1 = 2.0;
    const p2 = p1 * p1;
    const p4 = p2 * p2;
    const p8 = p4 * p4;
    const p16 = p8 * p8;
    const p32 = p16 * p16;
    const p64 = p32 * p32;
    const p128 = p64 * p64;
    const h1 = 0.5;
    const h4 = h1 * h1 * h1 * h1;
    const h16 = h4 * h4 * h4 * h4;
    const h128 = h16 * h16 * h16 * h16 * h16 * h16 * h16 * h16;
    let scale = exponent;
    magnitude = fraction;
    if (exponent !== 0) {
      magnitude = fraction + p16 * p4 * p2 * p1;
      scale = (scale - 1) | 0;
    }
    magnitude = magnitude * (h128 * h16 * h4 * h1);
    if (scale >= 128) {
      magnitude = magnitude * p128;
      scale = (scale - 128) | 0;
    }
    if (scale >= 64) {
      magnitude = magnitude * p64;
      scale = (scale - 64) | 0;
    }
    if (scale >= 32) {
      magnitude = magnitude * p32;
      scale = (scale - 32) | 0;
    }
    if (scale >= 16) {
      magnitude = magnitude * p16;
      scale = (scale - 16) | 0;
    }
    if (scale >= 8) {
      magnitude = magnitude * p8;
      scale = (scale - 8) | 0;
    }
    if (scale >= 4) {
      magnitude = magnitude * p4;
      scale = (scale - 4) | 0;
    }
    if (scale >= 2) {
      magnitude = magnitude * p2;
      scale = (scale - 2) | 0;
    }
    if (scale >= 1) {
      magnitude = magnitude * p1;
    }
  }
  if (bits < 0) {
    return -magnitude;
  } else {
    return magnitude;
  }
}

/**
 * @param {Uint8Array} bytes
 * @param {number} offset
 * @returns {number}
 */
function bytesGetF32Be_(bytes, offset) {
  return float64FromFloat32Bits_(bytesGetI32Be(bytes, offset));
}

/**
 * @param {Uint8Array} bytes
 * @param {number} offset
 * @returns {number}
 */
function bytesGetF32Le_(bytes, offset) {
  return float64FromFloat32Bits_(bytesGetI32Le(bytes, offset));
}

/**
 * @param {Uint8Array} bytes
 * @param {number} at
 * @returns {number}
 */
function utf8SequenceLength(bytes, at) {
  const lead = bytesGet(bytes, at);
  if (lead < 128) {
    return 1;
  }
  /** @type {number} */
  let length;
  let low = 128;
  let high = 191;
  if (194 <= lead && lead <= 223) {
    length = 2;
  } else if (224 <= lead && lead <= 239) {
    length = 3;
    if (lead === 224) {
      low = 160;
    } else if (lead === 237) {
      high = 159;
    }
  } else if (240 <= lead && lead <= 244) {
    length = 4;
    if (lead === 240) {
      low = 144;
    } else if (lead === 244) {
      high = 143;
    }
  } else {
    return -1;
  }
  const available = (bytes.length - at) | 0;
  if (available < 2) {
    return -1;
  }
  const second = bytesGet(bytes, (at + 1) | 0);
  if (second < low || second > high) {
    return -1;
  }
  if (length === 2) {
    return 2;
  }
  if (available < 3) {
    return -2;
  }
  const third = bytesGet(bytes, (at + 2) | 0);
  if (third < 128 || third > 191) {
    return -2;
  }
  if (length === 3) {
    return 3;
  }
  if (available < 4) {
    return -3;
  }
  const fourth = bytesGet(bytes, (at + 3) | 0);
  if (fourth < 128 || fourth > 191) {
    return -3;
  }
  return 4;
}

/**
 * @param {Uint8Array} bytes
 * @param {number} begin
 * @returns {number}
 */
function utf8ValidUntil(bytes, begin) {
  const end = bytes.length;
  let at = begin;
  while (at < end) {
    if (bytesGet(bytes, at) < 128) {
      at = (at + 1) | 0;
    } else {
      const length = utf8SequenceLength(bytes, at);
      if (length < 0) {
        return at;
      }
      at = (at + length) | 0;
    }
  }
  return end;
}

/**
 * @param {Uint8Array} bytes
 * @returns {string}
 */
function stringFromUtf8_(bytes) {
  const end = bytes.length;
  if (utf8ValidUntil(bytes, 0) < end) {
    bubble();
  }
  return fromValidUtf8(bytes, 0, end);
}

/**
 * @param {number} float64
 * @returns {number}
 */
function float64RoundToFloat32(float64) {
  return float64FromFloat32Bits_(float64ToFloat32Bits_(float64));
}

/**
 * @param {Uint8Array} b
 * @returns {string}
 */
function toHex(b) {
  const out = [""];
  {
    let i = 0;
    while (i < b.length) {
      const v = bytesGet(b, i);
      if (v < 16) {
        out[0] += "0";
      }
      const t$0 = v.toString(16);
      out[0] += t$0;
      i = (i + 1) | 0;
    }
  }
  return out[0];
}

/**
 * @param {(arg0: import("@temperlang/core/bytes.js").BytesBuilder) => void} f
 * @returns {Uint8Array}
 */
function written(f) {
  const b = bytesBuilderConstructor();
  f(b);
  return bytesBuilderToBytes(b);
}

const bytes = Uint8Array.of(0, 1, 127, 128, 255, 128, 255, 0, 1, 127);
const bytes2 = Uint8Array.of(0, 0, 0, 0, 0, 1, 1, 0, 18, 52, 52, 18, 127, 255, 255, 127, 128, 0, 0, 128, 255, 255, 255, 255);
const bytes3 = Uint8Array.of(128, 0, 0, 128, 255, 255, 255, 255, 0, 0, 0, 0, 0, 1, 1, 0, 127, 255, 255, 127);
const bytes4 = Uint8Array.of(128, 0, 0, 0, 0, 0, 0, 128, 255, 255, 255, 255, 255, 255, 255, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 0, 0, 0, 18, 52, 86, 120, 120, 86, 52, 18, 127, 255, 255, 255, 255, 255, 255, 127);
const bytes5 = Uint8Array.of(0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 0, 0, 0, 18, 52, 86, 120, 120, 86, 52, 18, 128, 0, 0, 0, 0, 0, 0, 128, 255, 255, 255, 255, 255, 255, 255, 255);
const bytes6 = Uint8Array.of(128, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 128, 128, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 128, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 1, 35, 69, 103, 137, 171, 205, 239, 239, 205, 171, 137, 103, 69, 35, 1, 1, 35, 69, 103, 137, 171, 205, 239, 239, 205, 171, 137, 103, 69, 35, 1, 127, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 127, 127, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 127);
const bytes7 = Uint8Array.of(0, 0, 0, 0, 0, 0, 0, 0, 128, 0, 0, 0, 0, 0, 0, 128, 63, 128, 0, 0, 0, 0, 128, 63, 191, 192, 0, 0, 0, 0, 192, 191, 62, 170, 170, 171, 171, 170, 170, 62, 127, 127, 255, 255, 255, 255, 127, 127, 0, 128, 0, 0, 0, 0, 128, 0, 0, 0, 0, 1, 1, 0, 0, 0, 127, 128, 0, 0, 0, 0, 128, 127, 255, 128, 0, 0, 0, 0, 128, 255, 127, 192, 0, 0, 0, 0, 192, 127);
const bytes8 = Uint8Array.of(0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 128, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 128, 63, 240, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 240, 63, 191, 248, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 248, 191, 63, 213, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 85, 213, 63, 127, 239, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 255, 239, 127, 0, 16, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 16, 0, 0, 0, 0, 0, 0, 0, 0, 1, 1, 0, 0, 0, 0, 0, 0, 0, 127, 240, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 240, 127, 255, 240, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 240, 255, 127, 248, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 248, 127);
const bytes9 = Uint8Array.of(65, 0, 127, 194, 128, 223, 191, 224, 160, 128, 237, 159, 191, 238, 128, 128, 239, 191, 189, 239, 191, 191, 240, 144, 128, 128, 244, 143, 191, 191);
const int32Min = (-2147483647 - 1) | 0;
const int64Min_ = clampInt64(-9223372036854775807n - 1n);
const two = 2.0;
/** @type {readonly number[]} */
const u8s = Object.freeze([0, 1, 127, 128, 255]);
/** @type {readonly number[]} */
const i8s = Object.freeze([-128, -1, 0, 1, 127]);
/** @type {readonly number[]} */
const u16s = Object.freeze([0, 1, 4660, 32767, 32768, 65535]);
/** @type {readonly number[]} */
const i16s = Object.freeze([-32768, -1, 0, 1, 32767]);
/** @type {readonly number[]} */
const i32s = Object.freeze([int32Min, -1, 0, 1, 305419896, 2147483647]);
/** @type {readonly bigint[]} */
const u32s = Object.freeze([0n, 1n, 305419896n, 2147483648n, 4294967295n]);
/** @type {readonly bigint[]} */
const i64s = Object.freeze([int64Min_, -1n, 0n, 1n, 81985529216486895n, 9223372036854775807n]);
/** @type {readonly number[]} */
const f32s = Object.freeze([0.0, -0.0, 1.0, -1.5, 0.3333333333333333, (two - two ** -23.0) * two ** 127.0, two ** -126.0, two ** -149.0, Infinity, -Infinity, NaN]);
/** @type {readonly number[]} */
const f64s = Object.freeze([0.0, -0.0, 1.0, -1.5, 0.3333333333333333, (two - two ** -52.0) * two ** 1023.0, two ** -1022.0, two ** -1074.0, Infinity, -Infinity, NaN]);
const text = "A\x00\x7f\x80߿ࠀ퟿�￿𐀀􏿿";

/** @param {import("@temperlang/core/bytes.js").BytesBuilder} b */
function fn(b) {
  {
    const length = u8s.length;
    let i = 0;
    while (i < length) {
      const v = listedGet(/** @type {number[]} */ (u8s), i);
      i = (i + 1) | 0;
      bytesBuilderAppendU8(b, v);
    }
  }
  {
    const length = i8s.length;
    let i = 0;
    while (i < length) {
      const v = listedGet(/** @type {number[]} */ (i8s), i);
      i = (i + 1) | 0;
      bytesBuilderAppendI8(b, v);
    }
  }
}

/** @param {import("@temperlang/core/bytes.js").BytesBuilder} b */
function fn2(b) {
  {
    const length = u16s.length;
    let i = 0;
    while (i < length) {
      const v = listedGet(/** @type {number[]} */ (u16s), i);
      i = (i + 1) | 0;
      bytesBuilderAppendU16Be(b, v);
      bytesBuilderAppendU16Le(b, v);
    }
  }
}

/** @param {import("@temperlang/core/bytes.js").BytesBuilder} b */
function fn3(b) {
  {
    const length = i16s.length;
    let i = 0;
    while (i < length) {
      const v = listedGet(/** @type {number[]} */ (i16s), i);
      i = (i + 1) | 0;
      bytesBuilderAppendI16Be(b, v);
      bytesBuilderAppendI16Le(b, v);
    }
  }
}

/** @param {import("@temperlang/core/bytes.js").BytesBuilder} b */
function fn4(b) {
  {
    const length = i32s.length;
    let i = 0;
    while (i < length) {
      const v = listedGet(/** @type {number[]} */ (i32s), i);
      i = (i + 1) | 0;
      bytesBuilderAppendI32Be(b, v);
      bytesBuilderAppendI32Le(b, v);
    }
  }
}

/** @param {import("@temperlang/core/bytes.js").BytesBuilder} b */
function fn5(b) {
  {
    const length = u32s.length;
    let i = 0;
    while (i < length) {
      const v = listedGet(/** @type {bigint[]} */ (u32s), i);
      i = (i + 1) | 0;
      bytesBuilderAppendU32Be(b, v);
      bytesBuilderAppendU32Le(b, v);
    }
  }
}

/** @param {import("@temperlang/core/bytes.js").BytesBuilder} b */
function fn6(b) {
  {
    const length = i64s.length;
    let i = 0;
    while (i < length) {
      const v = listedGet(/** @type {bigint[]} */ (i64s), i);
      i = (i + 1) | 0;
      bytesBuilderAppendI64Be(b, v);
      bytesBuilderAppendI64Le(b, v);
      bytesBuilderAppendU64BitsBe(b, v);
      bytesBuilderAppendU64BitsLe(b, v);
    }
  }
}

/** @param {import("@temperlang/core/bytes.js").BytesBuilder} b */
function fn7(b) {
  {
    const length = f32s.length;
    let i = 0;
    while (i < length) {
      const v = listedGet(/** @type {number[]} */ (f32s), i);
      i = (i + 1) | 0;
      bytesBuilderAppendF32Be_(b, v);
      bytesBuilderAppendF32Le_(b, v);
    }
  }
}

/** @param {import("@temperlang/core/bytes.js").BytesBuilder} b */
function fn8(b) {
  {
    const length = f64s.length;
    let i = 0;
    while (i < length) {
      const v = listedGet(/** @type {number[]} */ (f64s), i);
      i = (i + 1) | 0;
      bytesBuilderAppendF64Be(b, v);
      bytesBuilderAppendF64Le(b, v);
    }
  }
}

/** @param {import("@temperlang/core/bytes.js").BytesBuilder} b */
function fn9(b) {
  bytesBuilderAppendUtf8(b, text);
}

/** @type {readonly Uint8Array[]} */
const groups = Object.freeze([written(fn), written(fn2), written(fn3), written(fn4), written(fn5), written(fn6), written(fn7), written(fn8), written(fn9)]);
{
  const length = groups.length;
  let i2 = 0;
  while (i2 < length) {
    const g = listedGet(/** @type {Uint8Array[]} */ (groups), i2);
    i2 = (i2 + 1) | 0;
    console.log(toHex(g));
  }
}
/** @type {readonly Uint8Array[]} */
const goldens = Object.freeze([bytes, bytes2, bytes3, bytes4, bytes5, bytes6, bytes7, bytes8, bytes9]);
let same = true;
{
  let i = 0;
  while (i < groups.length) {
    same = same && bytesEq(listedGet(/** @type {Uint8Array[]} */ (groups), i), listedGet(/** @type {Uint8Array[]} */ (goldens), i));
    i = (i + 1) | 0;
  }
}
console.log(`same ${same}`);
const line = [""];
const g0 = listedGet(/** @type {Uint8Array[]} */ (goldens), 0);
{
  let at = 0;
  while (at < 5) {
    const t$1 = ` ${bytesGetU8(g0, at)}`;
    line[0] += t$1;
    at = (at + 1) | 0;
  }
}
{
  let at2 = 5;
  while (at2 < 10) {
    const t$2 = ` ${bytesGetI8(g0, at2)}`;
    line[0] += t$2;
    at2 = (at2 + 1) | 0;
  }
}
console.log(`u8 i8:${line[0]}`);
const g1 = listedGet(/** @type {Uint8Array[]} */ (goldens), 1);
const u16Line = [""];
{
  let at3 = 0;
  while (at3 < g1.length) {
    const t$3 = ` ${bytesGetU16Be(g1, at3)}/${bytesGetU16Le(g1, (at3 + 2) | 0)}`;
    u16Line[0] += t$3;
    at3 = (at3 + 4) | 0;
  }
}
console.log(`u16:${u16Line[0]}`);
const g2 = listedGet(/** @type {Uint8Array[]} */ (goldens), 2);
const i16Line = [""];
{
  let at4 = 0;
  while (at4 < g2.length) {
    const t$4 = ` ${bytesGetI16Be(g2, at4)}/${bytesGetI16Le(g2, (at4 + 2) | 0)}`;
    i16Line[0] += t$4;
    at4 = (at4 + 4) | 0;
  }
}
console.log(`i16:${i16Line[0]}`);
const g3 = listedGet(/** @type {Uint8Array[]} */ (goldens), 3);
const i32Line = [""];
{
  let at5 = 0;
  while (at5 < g3.length) {
    const t$5 = ` ${bytesGetI32Be(g3, at5)}/${bytesGetI32Le(g3, (at5 + 4) | 0)}`;
    i32Line[0] += t$5;
    at5 = (at5 + 8) | 0;
  }
}
console.log(`i32:${i32Line[0]}`);
const g4 = listedGet(/** @type {Uint8Array[]} */ (goldens), 4);
const u32Line = [""];
{
  let at6 = 0;
  while (at6 < g4.length) {
    const t$6 = ` ${bytesGetU32Be(g4, at6).toString()}/${bytesGetU32Le(g4, (at6 + 4) | 0).toString()}`;
    u32Line[0] += t$6;
    at6 = (at6 + 8) | 0;
  }
}
console.log(`u32:${u32Line[0]}`);
const g5 = listedGet(/** @type {Uint8Array[]} */ (goldens), 5);
const i64Line = [""];
{
  let at7 = 0;
  while (at7 < g5.length) {
    const t$7 = ` ${bytesGetI64Be(g5, at7).toString()}/${bytesGetI64Le(g5, (at7 + 8) | 0).toString()}/${bytesGetU64BitsBe(g5, (at7 + 16) | 0).toString()}/${bytesGetU64BitsLe(g5, (at7 + 24) | 0).toString()}`;
    i64Line[0] += t$7;
    at7 = (at7 + 32) | 0;
  }
}
console.log(`i64 u64:${i64Line[0]}`);
const g6 = listedGet(/** @type {Uint8Array[]} */ (goldens), 6);

/** @param {import("@temperlang/core/bytes.js").BytesBuilder} b */
function fn10(b) {
  {
    let at = 0;
    while (at < g6.length) {
      bytesBuilderAppendF32Be_(b, bytesGetF32Be_(g6, at));
      bytesBuilderAppendF32Le_(b, bytesGetF32Le_(g6, (at + 4) | 0));
      at = (at + 8) | 0;
    }
  }
}

const f32Back = written(fn10);
const g7 = listedGet(/** @type {Uint8Array[]} */ (goldens), 7);

/** @param {import("@temperlang/core/bytes.js").BytesBuilder} b */
function fn11(b) {
  {
    let at = 0;
    while (at < g7.length) {
      bytesBuilderAppendF64Be(b, bytesGetF64Be(g7, at));
      bytesBuilderAppendF64Le(b, bytesGetF64Le(g7, (at + 8) | 0));
      at = (at + 16) | 0;
    }
  }
}

const f64Back = written(fn11);
console.log(`f32 ${bytesEq(f32Back, g6)} ${float64ToString(bytesGetF32Be_(g6, 16))} ${float64ToString(bytesGetF32Le_(g6, 28))} f64 ${bytesEq(f64Back, g7)} ${float64ToString(bytesGetF64Be(g7, 48))}`);
/** @type {string} */
let decoded;
try {
  decoded = stringFromUtf8_(listedGet(/** @type {Uint8Array[]} */ (goldens), 8));
} catch {
  decoded = "invalid";
}
const codes = [""];
{
  let i3 = 0;
  while (decoded.length > i3) {
    const c = stringGet(decoded, i3);
    i3 = stringNext(decoded, i3);
    const t$8 = ` ${c.toString(16)}`;
    codes[0] += t$8;
  }
}
console.log(`utf-8 ${decoded === text}:${codes[0]}`);
const largest32 = (two - two ** -23.0) * two ** 127.0;
/** @type {readonly number[]} */
const edges = Object.freeze([0.3333333333333333, 1.0 + two ** -24.0, 1.0 + 3.0 * two ** -24.0, largest32 + two ** 102.0, largest32 + two ** 103.0, -0.0, Infinity, -Infinity, NaN]);

/** @param {import("@temperlang/core/bytes.js").BytesBuilder} b */
function fn12(b) {
  {
    const length = edges.length;
    let i = 0;
    while (i < length) {
      const x = listedGet(/** @type {number[]} */ (edges), i);
      i = (i + 1) | 0;
      bytesBuilderAppendI32Be(b, float64ToFloat32Bits_(x));
    }
  }
}

console.log(toHex(written(fn12)));

/** @param {import("@temperlang/core/bytes.js").BytesBuilder} b */
function fn13(b) {
  {
    const length = edges.length;
    let i = 0;
    while (i < length) {
      const x = listedGet(/** @type {number[]} */ (edges), i);
      i = (i + 1) | 0;
      bytesBuilderAppendF64Be(b, float64RoundToFloat32(x));
    }
  }
}

console.log(toHex(written(fn13)));
