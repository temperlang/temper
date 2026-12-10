// @ts-check

// Implements extension method core.type Float64.near()
import {bubble, eqFloat64, INT32_MAX, INT32_MIN, INT64_MAX, INT64_MIN} from "./core.js";

/**
 * Successor function.
 * @param {number} x
 * @returns {number}
 */
export const float64Succ = (x) => x + 1.0;

/**
 * Predecessor function.
 * @param {number} x
 * @returns {number}
 */
export const float64Pred = (x) => x - 1.0;

/**
 * Implements extension method `core.type Float64.near()`
 * @param {number} x
 * @param {number} y
 * @param {number | null} [relTol]
 * @param {number | null} [absTol]
 * @returns {boolean}
 */
export const float64Near = (x, y, relTol, absTol) => {
  if (relTol == null) {
    relTol = 1e-9;
  }
  if (absTol == null) {
    absTol = 0;
  }
  // Equal by Temper's `==`, so NaN is near NaN, or finite and within the
  // margin, which a NaN margin never is: `Math.max` keeps NaN.
  const margin = Math.max(Math.max(Math.abs(x), Math.abs(y)) * relTol, absTol);
  return eqFloat64(x, y) ||
    (Number.isFinite(x) && Number.isFinite(y) && Math.abs(x - y) <= margin);
}

/**
 * Implements extension method `core.type Float64.toInt32()`
 * @param {number} n
 * @returns {number}
 */
export const float64ToInt32 = (n) => {
  const i = float64ToInt32Unsafe(n);
  if (Math.abs(n - i) < 1) {
    return i;
  } else {
    bubble();
  }
}

/**
 * Implements extension method `core.type Float64.toInt32Unsafe()`
 * @param {number} n
 * @returns {number}
 */
export const float64ToInt32Unsafe = (n) => {
  // We are free to do whatever with NaN here.
  return isNaN(n)
    ? 0
    : Math.max(
      INT32_MIN,
      Math.min(Math.trunc(n), INT32_MAX)
    );
}

/**
 * Implements extension method `core.type Float64.toInt64()`
 * @param {number} n
 * @returns {bigint}
 */
export const float64ToInt64 = (n) => {
  // Also blocks NaNs.
  if (!(n >= Number.MIN_SAFE_INTEGER && n <= Number.MAX_SAFE_INTEGER)) {
    bubble();
  }
  return float64ToInt64Unsafe(n);
}

/**
 * Implements extension method `core.type Float64.toInt64Unsafe()`
 * @param {number} n
 * @returns {bigint}
 */
export const float64ToInt64Unsafe = (n) => {
  // We are free to do whatever with NaN here.
  return isNaN(n)
    ? 0n
    : BigInt(Math.max(
      // Avoid converting giant numbers to bigint.
      Number(INT64_MIN),
      Math.min(Math.trunc(n), Number(INT64_MAX)),
    ));
}

/**
 * Implements extension method `core.type Float64.toString()`
 * @param {number} n
 * @returns
 */
export const float64ToString = (n) => {
  // TODO(mikesamuel, issue#579): need functional test to nail down
  // double formatting thresholds.
  if (n === 0) {
    return Object.is(n, -0) ? "-0.0" : "0.0";
  } else {
    let result = n.toString();
    // Rely on eagerness and js number formatting rules here.
    const groups = /(-?[0-9]+)(\.[0-9]+)?(.+)?/.exec(result);
    if (groups === null) {
      return result;
    } else {
      // Guarantee a decimal point for floats.
      return `${groups[1]}${groups[2] || ".0"}${groups[3] || ""}`;
    }
  }
}

const f64Cell = new Float64Array(1);
const i64Cell = new BigInt64Array(f64Cell.buffer);
const f32Cell = new Float32Array(1);
const i32Cell = new Int32Array(f32Cell.buffer);

/**
 * @param {number} n
 * @returns {bigint}
 */
export const float64ToBits = (n) => {
  if (Number.isNaN(n)) {
    return 0x7FF8000000000000n;
  }
  f64Cell[0] = n;
  return i64Cell[0];
};

/**
 * @param {bigint} bits
 * @returns {number}
 */
export const float64FromBits = (bits) => {
  i64Cell[0] = bits;
  return f64Cell[0];
};

/**
 * @param {number} n
 * @returns {number}
 */
export const float64ToFloat32Bits = (n) => {
  if (Number.isNaN(n)) {
    return 0x7FC00000;
  }
  f32Cell[0] = n;
  return i32Cell[0];
};

/**
 * @param {number} bits
 * @returns {number}
 */
export const float64FromFloat32Bits = (bits) => {
  i32Cell[0] = bits;
  return f32Cell[0];
};
