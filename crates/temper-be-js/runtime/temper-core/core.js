// @ts-check

/**
 * @param {number} x
 * @param {number} y
 * @returns {number}
 */
export const divIntInt = (x, y) => {
  const result = Math.trunc(x / y);
  if (!Number.isSafeInteger(result)) {
    bubble();
  }
  /* not NaN or infinite */
  return result | 0;
};

/**
 * @param {number} x
 * @param {number} y
 * @returns {number}
 */
export const modIntInt = (x, y) => {
  const result = Math.trunc(x % y);
  // TODO: is this ever false if `Number.isSafeInteger(x)`?
  if (!Number.isSafeInteger(result)) {
    bubble();
  }
  /* not NaN or infinite */
  return result | 0;
};

/**
 * @param {string} s
 * @param {(number | bigint)?} radix
 * @returns {bigint}
 */
export const parseBigInt = (s, radix) => {
    const rdx = BigInt(radix ?? 10);
    let result = 0n;
    // TODO Definitions of whitespace? Better to check /\s/ on the fly?
    s = s.trim();
    let i = 0;
    let sign = 1n;
    if (s.startsWith("-")) {
      i++;
      sign = -1n;
    }
    for (; i < s.length; i++) {
      const c = s.charCodeAt(i);
      /** @type {bigint} */
      let digit;
      if (c >= c0 && c <= c9) {
        digit = BigInt(c - c0);
      } else if (c >= cA && c <= cZ) {
        digit = BigInt(c - cA + 10);
      } else if (c >= ca && c <= cz) {
        digit = BigInt(c - ca + 10);
      } else {
        bubble();
      }
      if (digit >= rdx) {
        bubble();
      }
      result = result * rdx + digit;
    }
    return sign * result;
};

// Module-level values are marked pure or written as literals, so
// bundlers drop those an app doesn't use.
const c0 = /* @__PURE__ */ "0".charCodeAt(0);
const c9 = /* @__PURE__ */ "9".charCodeAt(0);
const cA = /* @__PURE__ */ "A".charCodeAt(0);
const cZ = /* @__PURE__ */ "Z".charCodeAt(0);
const ca = /* @__PURE__ */ "a".charCodeAt(0);
const cz = /* @__PURE__ */ "z".charCodeAt(0);

export const INT32_MAX = 2147483647; // 2 ** 31 - 1
export const INT32_MIN = -2147483648; // -(2 ** 31)
export const INT64_MAX = 9223372036854775807n; // 2n ** 63n - 1n
export const INT64_MIN = -9223372036854775808n; // -(2n ** 63n)

// Related to int64 limits above: 1n << 64n.
const edge64 = 18446744073709551616n;

/**
 * @param {bigint} x
 * @returns {bigint}
 */
export const clampInt64 = (x) => {
  x = x % edge64;
  if (x > INT64_MAX) {
    x -= edge64;
  } else if (x < INT64_MIN) {
    x += edge64;
  }
  return x;
};

/**
 * Implements extension method `core.type Int64.max()`
 * @param {bigint} a
 * @param {bigint} b
 * @returns {bigint}
 */
export const int64Max = (a, b) => {
  return a > b ? a : b;
}

/**
 * Implements extension method `core.type Int64.min()`
 * @param {bigint} a
 * @param {bigint} b
 * @returns {bigint}
 */
export const int64Min = (a, b) => {
  return a < b ? a : b;
}

/**
 * Implements extension method `core.type Int64.toInt32()`
 * @param {bigint} n
 * @returns {number}
 */
export const int64ToInt32 = (n) => {
  if (n < INT32_MIN || n > INT32_MAX) {
    bubble();
  }
  return int64ToInt32Unsafe(n);
}

/**
 * Implements extension method `core.type Int64.toInt32Unsafe()`
 * @param {bigint} n
 * @returns {number}
 */
export const int64ToInt32Unsafe = (n) => {
  return Number(n) | 0;
}

/**
 * Implements extension method `core.type Int64.toFloat64()`
 * @param {bigint} n
 * @returns {number}
 */
export const int64ToFloat64 = (n) => {
  if (n < Number.MIN_SAFE_INTEGER || n > Number.MAX_SAFE_INTEGER) {
    bubble();
  }
  return Number(n);
}

/**
 * Implements extension method `core.type Int64.toFloat63Unsafe()`
 * @param {bigint} n
 * @returns {number}
 */
export const int64ToFloat64Unsafe = (n) => {
  return Number(n);
}

/**
 * Ternary comparison of two strings lexicographically by code-point,
 * not UTF-16.
 * @param {string} a
 * @param {string} b
 * @return {number}
 */
export const cmpString = (a, b) => {
  if (Object.is(a, b)) {
    return 0;
  }
  const aLen = a.length;
  const bLen = b.length;
  const minLen = aLen < bLen ? aLen : bLen;
  for (let i = 0; i < minLen;) {
    const ca = a.codePointAt(i);
    const cb = b.codePointAt(i);
    const d = ca - cb;
    if (d !== 0) {
      return d;
    }
    i += ca < 0x10000 ? 1 : 2;
  }
  return aLen - bLen;
};

/**
 * Ternary comparison of two numbers, treating -0 as less than +0,
 * and treating all `NaN`s as equivalent per Temper Float64 semantics.
 * @param {number} a
 * @param {number} b
 * @return {number}
 */
export const cmpFloat64 = (a, b) => {
  if (Object.is(a, b)) {
    return 0;
  }
  if (a === b) {
    // @ts-ignore
    return Object.is(a, 0) - Object.is(b, 0);
  }
  if (isNaN(a) || isNaN(b)) {
    // @ts-ignore
    return isNaN(a) - isNaN(b);
  }
  return a - b;
};

/**
 * Equality check consistent with cmpFloat64.
 * @param {number} a
 * @param {number} b
 * @return {boolean}
 */
export const eqFloat64 = (a, b) => cmpFloat64(a, b) === 0

/**
 * Ternary comparison of two Numbers representing Temper Int32s
 * which are in the JS safe-integer range.
 * @param {number} a
 * @param {number} b
 * @return {number}
 */
export const cmpInt32 = (a, b) => Math.sign(a - b);

/**
 * Ternary comparison of two `bigint`s representing Temper Int64s.
 * @param {bigint} a
 * @param {bigint} b
 * @return {-1 | 0 | 1}
 */
export const cmpInt64 = (a, b) =>
  a < b ? -1 : a === b ? 0 : 1;

/**
 * Compare two Booleans ordering false before true.
 * @param {number} a
 * @param {number} b
 * @return {number}
 */
export const cmpBoolean = (a, b) => +a - +b;

/**
 * @returns {never}
 */
export const bubble = () => {
  throw Error();
};

/**
 * TODO Distinguish panic from bubble.
 *
 * @returns {never}
 */
export const panic = bubble;

/**
 * Panics for an index out of bounds of a list or string of `length`, as
 * core's docs say reading or writing there does: an `Error` with the
 * message every backend gives for a list; for a string, in its own units
 * (UTF-16). Unlike other backends', `orelse` still catches it, as it does
 * `panic()` (notes/kotlin-differences.md).
 *
 * @param {number} index
 * @param {number} length
 * @returns {never}
 */
export const indexOutOfBounds = (index, length) => {
  throw new Error(`index ${index} out of bounds for length ${length}`);
};

/**
 * @template T
 * @param {T} a
 */
export const print = (a) => {
  console.log("%s", a);
};

/**
 * Takes a JSON adapter and a value that it can adapt.
 * This is called when JavaScript code calls JSON.stringify on a Temper type instance
 * that has a zero-argument jsonAdapter static method.
 *
 * @return any
 */
export const marshalToJsonObject = (jsonAdapter, value) => {
  /** @type {any[]} */
  const stack = [[]];
  let pendingKey = null;
  function store(value) {
    let top = stack[stack.length - 1];
    if (pendingKey !== null) {
      top[pendingKey] = value;
      pendingKey = null;
    } else if (Array.isArray(top)) {
      top.push(value);
    } else {
      throw new Error();
    }
  }
  let jsonProducer = {
    interchangeContext: { getHeader() { return null; } },

    startObject() {
      let o = {};
      store(o);
      stack.push(o);
    },
    endObject() { stack.pop(); },
    objectKey(key) { pendingKey = String(key); },

    startArray() {
      let a = [];
      store(a);
      stack.push(a);
    },
    endArray() { stack.pop(); },

    nullValue() { store(null); },
    booleanValue(b) { store(!!b); },
    int32Value(v) { store(Math.trunc(v)); },
    float64Value(v) { store(+v); },
    numericTokenValue(s) { store(+s); },
    stringValue(s) { store(`${s}`); },

    parseErrorReceiver: null,
  }
  jsonAdapter.encodeToJson(value, jsonProducer);
  return stack[0][0];
};

/** @type {{}} */
let emptySingleton = /* @__PURE__ */ Object.freeze(
  // Prototype for empty
  /* @__PURE__ */ Object.create(
    /* @__PURE__ */ Object.freeze(
      /* @__PURE__ */ Object.create(
        null,
        {
          toString: {
            value: function toString() { return "(empty)" }
          }
        }
      )
    )
  )
);

/** @return {{}} */
export function empty() { return emptySingleton }
