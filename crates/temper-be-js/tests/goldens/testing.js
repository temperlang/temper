/**
 * @param {number} n
 * @returns {number}
 */
export function twice(n) {
  return Math.imul(n, 2);
}

/**
 * @param {Step} f
 * @param {number} n
 * @returns {number}
 */
export function stepped(f, n) {
  return f(n);
}

/**
 * @callback Step
 * @param {number} n
 * @returns {number}
 */

console.log(`init ${stepped(twice, 1)}`);
