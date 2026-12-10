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
  bytesBuilderSetU16Be,
  bytesBuilderSetU8,
  bytesBuilderToBytes,
  bytesConcat,
  bytesEq,
  bytesGet,
  bytesGetF64Be,
  bytesGetF64Le,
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
  bytesSlice,
  clampInt64,
  cmpFloat64,
  eqFloat64,
  float64ToInt32Unsafe,
  float64ToString,
  fromValidUtf8,
  listedGet,
  stringGet,
  stringNext,
  stringToUtf8,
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
 * @param {Uint8Array} bytes
 * @returns {string}
 */
function stringFromUtf8Lossy_(bytes) {
  const end = bytes.length;
  let bad = utf8ValidUntil(bytes, 0);
  if (bad === end) {
    return fromValidUtf8(bytes, 0, end);
  }
  const out = [""];
  let at = 0;
  while (bad < end) {
    const t$0 = fromValidUtf8(bytes, at, bad);
    out[0] += t$0;
    out[0] += "�";
    at = (bad - utf8SequenceLength(bytes, bad)) | 0;
    bad = utf8ValidUntil(bytes, at);
  }
  const t$1 = fromValidUtf8(bytes, at, end);
  out[0] += t$1;
  return out[0];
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
      const t$2 = v.toString(16);
      out[0] += t$2;
      i = (i + 1) | 0;
    }
  }
  return out[0];
}

/**
 * @param {(arg0: import("@temperlang/core/bytes.js").BytesBuilder) => void} f
 * @returns {Uint8Array}
 */
function built(f) {
  const b = bytesBuilderConstructor();
  f(b);
  return bytesBuilderToBytes(b);
}

/**
 * @param {string} s
 * @returns {string}
 */
function codes(s) {
  const out = [""];
  {
    let i = 0;
    while (s.length > i) {
      const c = stringGet(s, i);
      i = stringNext(s, i);
      const t$3 = ` ${c.toString(16)}`;
      out[0] += t$3;
    }
  }
  return out[0];
}

/**
 * @param {readonly number[]} values
 * @returns {Uint8Array}
 */
function bad(values) {
  /** @param {import("@temperlang/core/bytes.js").BytesBuilder} b */
  function fn(b) {
    {
      const length = values.length;
      let i = 0;
      while (i < length) {
        const v = listedGet(/** @type {number[]} */ (values), i);
        i = (i + 1) | 0;
        bytesBuilderAppendU8(b, v);
      }
    }
  }
  return built(fn);
}

const bytes2 = Uint8Array.of(0, 255, 127);
const bytes3 = Uint8Array.of(202, 254);
const bytes4 = Uint8Array.of(0, 1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17, 18, 19, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 33, 34, 35, 36, 37, 38, 39, 40, 41, 42, 43, 44, 45, 46, 47, 48, 49, 50, 51, 52, 53, 54, 55, 56, 57, 58, 59, 60, 61, 62, 63, 64, 65, 66, 67, 68, 69, 70, 71, 72, 73, 74, 75, 76, 77, 78, 79, 80, 81, 82, 83, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94, 95, 96, 97, 98, 99, 100, 101, 102, 103, 104, 105, 106, 107, 108, 109, 110, 111, 112, 113, 114, 115, 116, 117, 118, 119, 120, 121, 122, 123, 124, 125, 126, 127, 128, 129, 130, 131, 132, 133, 134, 135, 136, 137, 138, 139, 140, 141, 142, 143, 144, 145, 146, 147, 148, 149, 150, 151, 152, 153, 154, 155, 156, 157, 158, 159, 160, 161, 162, 163, 164, 165, 166, 167, 168, 169, 170, 171, 172, 173, 174, 175, 176, 177, 178, 179, 180, 181, 182, 183, 184, 185, 186, 187, 188, 189, 190, 191, 192, 193, 194, 195, 196, 197, 198, 199, 200, 201, 202, 203, 204, 205, 206, 207, 208, 209, 210, 211, 212, 213, 214, 215, 216, 217, 218, 219, 220, 221, 222, 223, 224, 225, 226, 227, 228, 229, 230, 231, 232, 233, 234, 235, 236, 237, 238, 239, 240, 241, 242, 243, 244, 245, 246, 247, 248, 249, 250, 251, 252, 253, 254, 255);

/** @param {import("@temperlang/core/bytes.js").BytesBuilder} b */
function fn(b) {
  bytesBuilderAppendU8(b, 97);
  bytesBuilderAppendU8(b, 98);
  bytesBuilderAppendU8(b, 99);
}

const abc = built(fn);

/** @param {import("@temperlang/core/bytes.js").BytesBuilder} b */
function fn2(b) {
  bytesBuilderAppendUtf8(b, "abc");
}

const same = built(fn2);
const joined = bytesConcat(Object.freeze([bytesSlice(abc, 0, 1), bytesSlice(abc, 1, 3)]));
console.log(`${abc.length} ${bytesGet(abc, 0)} ${bytesGet(abc, 2)} ${toHex(bytesSlice(abc, 1, 9))} [${toHex(bytesSlice(abc, 2, 1))}]`);
console.log(`${bytesEq(abc, same)} ${bytesEq(abc, joined)} ${bytesEq(abc, bytesSlice(abc, 0, 2))} ${!bytesEq(abc, same)}`);
const literal = bytes2;

/** @param {import("@temperlang/core/bytes.js").BytesBuilder} b */
function fn3(b) {
  bytesBuilderAppendU8(b, 0);
  bytesBuilderAppendU8(b, 255);
  bytesBuilderAppendU8(b, 127);
}

console.log(`${bytesEq(literal, built(fn3))} ${toHex(bytes3)}`);
const every = bytes4;

/** @param {import("@temperlang/core/bytes.js").BytesBuilder} b */
function fn4(b) {
  {
    let i = 0;
    while (i < 256) {
      bytesBuilderAppendU8(b, i);
      i = (i + 1) | 0;
    }
  }
}

console.log(`${every.length} ${bytesGet(every, 0)} ${bytesGet(every, 127)} ${bytesGet(every, 255)} ${bytesEq(every, built(fn4))}`);
const b = bytesBuilderConstructor();
bytesBuilderAppendU8(b, 1);
const first = bytesBuilderToBytes(b);
bytesBuilderSetU8(b, 0, 2);
bytesBuilderAppendU16Be(b, 0);
bytesBuilderAppendUtf8(b, "hi");
bytesBuilderSetU16Be(b, 1, (b.length - 3) | 0);
console.log(`${toHex(first)} ${toHex(bytesBuilderToBytes(b))}`);

/** @param {import("@temperlang/core/bytes.js").BytesBuilder} b */
function fn5(b) {
  bytesBuilderAppendU8(b, 0);
  bytesBuilderAppendU8(b, 255);
  bytesBuilderAppendI8(b, -128);
  bytesBuilderAppendI8(b, 127);
}

console.log(toHex(built(fn5)));

/** @param {import("@temperlang/core/bytes.js").BytesBuilder} b */
function fn6(b) {
  bytesBuilderAppendU16Be(b, 4660);
  bytesBuilderAppendU16Le(b, 4660);
  bytesBuilderAppendU16Le(b, 65535);
}

console.log(toHex(built(fn6)));

/** @param {import("@temperlang/core/bytes.js").BytesBuilder} b */
function fn7(b) {
  bytesBuilderAppendI16Be(b, -2);
  bytesBuilderAppendI16Le(b, -32768);
  bytesBuilderAppendI16Be(b, 32767);
}

console.log(toHex(built(fn7)));
const int32Min = (-2147483647 - 1) | 0;

/** @param {import("@temperlang/core/bytes.js").BytesBuilder} b */
function fn8(b) {
  bytesBuilderAppendI32Be(b, int32Min);
  bytesBuilderAppendI32Le(b, int32Min);
  bytesBuilderAppendI32Be(b, 2147483647);
}

console.log(toHex(built(fn8)));

/** @param {import("@temperlang/core/bytes.js").BytesBuilder} b */
function fn9(b) {
  bytesBuilderAppendU32Be(b, 4294967295n);
  bytesBuilderAppendU32Le(b, 16909060n);
}

console.log(toHex(built(fn9)));
const int64Min_ = clampInt64(-9223372036854775807n - 1n);

/** @param {import("@temperlang/core/bytes.js").BytesBuilder} b */
function fn10(b) {
  bytesBuilderAppendI64Be(b, int64Min_);
  bytesBuilderAppendI64Le(b, 9223372036854775807n);
}

console.log(toHex(built(fn10)));

/** @param {import("@temperlang/core/bytes.js").BytesBuilder} b */
function fn11(b) {
  bytesBuilderAppendU64BitsBe(b, -1n);
  bytesBuilderAppendU64BitsLe(b, 72623859790382856n);
}

console.log(toHex(built(fn11)));

/** @param {import("@temperlang/core/bytes.js").BytesBuilder} b */
function fn12(b) {
  bytesBuilderAppendU8(b, 128);
  bytesBuilderAppendU16Le(b, 65534);
  bytesBuilderAppendU32Be(b, 4294967295n);
  bytesBuilderAppendI64Le(b, int64Min_);
  bytesBuilderAppendU64BitsBe(b, -1n);
}

const w = built(fn12);
console.log(`${bytesGetU8(w, 0)} ${bytesGetI8(w, 0)} ${bytesGetU16Le(w, 1)} ${bytesGetI16Le(w, 1)} ${bytesGetU16Be(w, 1)}`);
console.log(`${bytesGetU32Be(w, 3).toString()} ${bytesGetI32Be(w, 3)} ${bytesGetU32Le(w, 3).toString()}`);
console.log(`${bytesGetI64Le(w, 7).toString()} ${bytesGetI64Be(w, 7).toString()} ${bytesGetU64BitsBe(w, 15).toString()} ${bytesGetU64BitsLe(w, 15).toString()}`);
const two = 2.0;
const largest = (two - two ** -23.0) * two ** 127.0;

/** @param {import("@temperlang/core/bytes.js").BytesBuilder} b */
function fn13(b) {
  bytesBuilderAppendF32Be_(b, 0.3333333333333333);
  bytesBuilderAppendF32Be_(b, 1.0 + two ** -24.0);
  bytesBuilderAppendF32Be_(b, 1.0 + 3.0 * two ** -24.0);
  bytesBuilderAppendF32Be_(b, largest);
  bytesBuilderAppendF32Be_(b, largest + two ** 102.0);
  bytesBuilderAppendF32Be_(b, largest + two ** 103.0);
  bytesBuilderAppendF32Le_(b, -0.0);
  bytesBuilderAppendF32Be_(b, Infinity);
  bytesBuilderAppendF32Be_(b, -Infinity);
  bytesBuilderAppendF32Be_(b, NaN);
}

const f32s = built(fn13);
{
  let i = 0;
  while (i < f32s.length) {
    console.log(toHex(bytesSlice(f32s, i, (i + 4) | 0)));
    i = (i + 4) | 0;
  }
}
console.log(`${float64ToString(bytesGetF32Be_(f32s, 0))} ${eqFloat64(bytesGetF32Be_(f32s, 12), largest)} ${float64ToString(bytesGetF32Le_(f32s, 24))} ${float64ToString(bytesGetF32Be_(f32s, 36))}`);

/** @param {import("@temperlang/core/bytes.js").BytesBuilder} b */
function fn14(b) {
  bytesBuilderAppendF64Be(b, 1.5);
  bytesBuilderAppendF64Le(b, -0.0);
  bytesBuilderAppendF64Be(b, NaN);
}

const f64s = built(fn14);
console.log(toHex(f64s));
console.log(`${float64ToString(bytesGetF64Be(f64s, 0))} ${float64ToString(bytesGetF64Le(f64s, 8))} ${float64ToString(bytesGetF64Be(f64s, 16))}`);
const text = "Aé€😀";
const utf8 = stringToUtf8(text);
const t$5 = toHex(utf8);
/** @type {string} */
let t$4;
try {
  t$4 = stringFromUtf8_(utf8);
} catch {
  t$4 = "invalid";
}
console.log(`${t$5} ${t$4 === text}`);
{
  /** @type {readonly (readonly number[])[]} */
  const list = Object.freeze([Object.freeze([192, 175]), Object.freeze([237, 160, 128]), Object.freeze([244, 144, 128, 128]), Object.freeze([226, 130])]);
  const length = list.length;
  let i2 = 0;
  while (i2 < length) {
    /** @type {readonly number[]} */
    const input = listedGet(/** @type {(readonly number[])[]} */ (list), i2);
    i2 = (i2 + 1) | 0;
    const bytes = bad(input);
    const t$7 = toHex(bytes);
    /** @type {string} */
    let t$6;
    try {
      t$6 = stringFromUtf8_(bytes);
    } catch {
      t$6 = "invalid";
    }
    console.log(`${t$7}: ${t$6}${codes(stringFromUtf8Lossy_(bytes))}`);
  }
}
const lossy = stringFromUtf8Lossy_(bad(Object.freeze([225, 128, 226, 240, 145, 146, 241, 191, 65])));
console.log(`lossy:${codes(lossy)}`);
const bothBad = bytesBuilderConstructor();
bytesBuilderAppendU8(bothBad, 0);
bytesBuilderSetU8(bothBad, 5, 300);
