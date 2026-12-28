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
 * @callback Rule
 * @param {number} x
 * @returns {number}
 */

export const base = 10;
export let calls = 0;
console.log(greet("helpers"));
