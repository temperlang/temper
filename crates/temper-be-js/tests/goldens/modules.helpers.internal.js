import { greet } from "./helpers/deep.js";

/**
 * @param {number} x
 * @returns {number}
 */
export function twice(x) {
  return Math.imul(x, 2);
}

/**
 * @param {number} x
 * @returns {number}
 */
export function intDoubled(x) {
  return twice(x);
}

/**
 * @param {Rule} rule
 * @param {number} x
 * @returns {number}
 */
export function applied(rule, x) {
  return rule(x);
}

/**
 * @param {number} k
 * @returns {Rule}
 */
export function ruleOf(k) {
  return (x) => (x + k) | 0;
}

/** @returns {number} */
export function bump() {
  calls = (calls + 1) | 0;
  return calls;
}

/**
 * @param {Combine} combine
 * @param {number} k
 * @returns {string}
 */
export function combined(combine, k) {
  /**
   * @param {string} a
   * @param {number} n
   * @param {string} b
   * @returns {string}
   */
  function pad(a, n, b) {
    return combine(a, Math.imul(n, 10), b);
  }
  return pad("<", k, ">");
}

/**
 * @callback Rule
 * @param {number} x
 * @returns {number}
 */

/**
 * @callback Combine
 * @param {string} a
 * @param {number} k
 * @param {string} b
 * @returns {string}
 */

export const base = 10;
export let calls = 0;
console.log(greet("helpers"));
