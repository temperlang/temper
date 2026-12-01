import { eqFloat64 } from "@temperlang/core";

/**
 * @param {number} n
 * @returns {number}
 */
function noted(n) {
  calls = (calls + 1) | 0;
  console.log(`noted ${n}`);
  return n;
}

/**
 * @param {number} n
 * @returns {number | null}
 */
function failing(n) {
  if (n > 2) {
    return null;
  }
  return n;
}

/**
 * @param {number} a
 * @param {number} b
 * @returns {string}
 */
function pair(a, b) {
  return `${a},${b}`;
}

/**
 * @param {number | null} a
 * @param {number | null} b
 * @returns {boolean}
 */
function sameFloat(a, b) {
  return a == null ? b == null : b != null && eqFloat64(a, b);
}

let calls = 0;
console.log(pair(noted(1), failing(3) ?? 9));
const t = true;
const f = false;
console.log((f && (failing(5) ?? 1) === 1).toString());
console.log((t && (failing(1) ?? 2) === 1).toString());
console.log((t || (failing(7) ?? 0) === 0).toString());
console.log((t ? failing(4) ?? 4 : 0).toString());
let i = 0;
while ((failing(i) ?? 100) < 3) {
  i = (i + 1) | 0;
}
console.log(i.toString());
console.log(`${sameFloat(null, null)} ${sameFloat(0.5, null)} ${sameFloat(0.5, 0.5)}`);
console.log(calls.toString());
