import {
  clampInt64,
  cmpFloat64,
  eqFloat64,
  float64FromBits,
  float64Near,
  float64ToBits,
  float64ToInt32Unsafe,
  listedJoin,
  listedReduceFromIndex,
} from "@temperlang/core";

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
 * @param {number} float64
 * @returns {number}
 */
function float64RoundToFloat32(float64) {
  return float64FromFloat32Bits_(float64ToFloat32Bits_(float64));
}

/**
 * @param {number} index
 * @returns {number}
 */
function from_(index) {
  return listedReduceFromIndex(/** @type {number[]} */ (digits), 100, index, (s, n) => (Math.imul(s, 10) + n) | 0);
}

/**
 * @param {number} x
 * @returns {string}
 */
function bitsHex(x) {
  return float64ToBits(x).toString(16);
}

/**
 * @param {number} x
 * @returns {boolean}
 */
function backFromBits(x) {
  return eqFloat64(float64FromBits(float64ToBits(x)), x);
}

const one = 1;
const big = Math.imul(2147483647, one);
const small = Math.imul(-2147483648, one);
console.log(`${(big + 1) | 0} ${(small - 1) | 0} ${(one + 1) | 0} ${(one - 1) | 0} ${(small + 1) | 0} ${(big - 1) | 0}`);
const one64 = BigInt(one);
const big64 = clampInt64(9223372036854775807n * one64);
const small64 = clampInt64(clampInt64(-big64) - one64);
console.log(`${clampInt64(big64 + 1n).toString()} ${clampInt64(small64 - 1n).toString()} ${clampInt64(one64 - 1n).toString()}`);
console.log(`${clampInt64(big64 * clampInt64(one64 + one64)).toString()} ${clampInt64(small64 - one64).toString()} ${clampInt64(small64 * small64).toString()}`);
const zero = (one - one) | 0;
console.log(`${Math.sign(big)} ${Math.sign(small)} ${Math.sign(zero)} ${Math.sign(one)} ${Math.sign((zero - one) | 0)} ${Math.sign((small + 1) | 0)}`);
/** @type {readonly number[]} */
const digits = Object.freeze([1, 2, 3]);
console.log(`${from_(0)} ${from_(1)} ${from_(3)} ${from_(7)}`);
const inf = 1e308 * 10.0;
const nan = inf - inf;
const ninf = 0.0 - inf;
console.log(`${float64Near(nan, nan)} ${float64Near(inf, inf)} ${float64Near(ninf, ninf)} ${float64Near(nan, 1.0)} ${float64Near(1.0, nan)}`);
console.log(`${float64Near(inf, 1.0)} ${float64Near(inf, ninf)} ${float64Near(inf, 1.0, 0.0, 0.0)} ${float64Near(inf, inf, 0.0, 0.0)} ${float64Near(inf, 1.0, 1.0, inf)} ${float64Near(1.0, ninf, 1.0, inf)}`);
console.log(`${float64Near(1.0, 1.5, nan, 1.0)} ${float64Near(1.0, 1.5, 1.0, nan)} ${float64Near(1.0, 1.0, nan, nan)} ${float64Near(-0.0, 0.0, 0.0, 0.0)}`);
console.log(`${float64Near(1.0, 1.0 + 1e-10)} ${float64Near(1.0, 1.1)} ${float64Near(1.0, 1.1, 0.2)} ${float64Near(0.0, 1e-300, 1e-9, 1e-12)}`);
console.log(`${eqFloat64(Math.max(nan, 1.0), nan)} ${eqFloat64(Math.max(1.0, nan), nan)} ${eqFloat64(Math.min(nan, 1.0), nan)} ${eqFloat64(Math.min(1.0, nan), nan)}`);
/** @type {readonly number[]} */
const bitsOf = Object.freeze([1.5, -0.0, 2.0 ** -1074.0, inf]);
console.log(listedJoin(/** @type {number[]} */ (bitsOf), " ", (x) => bitsHex(x)));
console.log(listedJoin(/** @type {number[]} */ (bitsOf), " ", (x) => backFromBits(x).toString()));
const read32 = float64FromFloat32Bits_(1051372203);
const rounded32 = float64RoundToFloat32(0.3333333333333333);
console.log(`${bitsHex(read32)} ${bitsHex(rounded32)}`);
console.log(bitsHex(nan));
console.log(listedReduceFromIndex(/** @type {number[]} */ (digits), 0, -1, (s, n) => (s + 1) | 0).toString());
