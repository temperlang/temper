import { divIntInt } from "@temperlang/core";

/**
 * @param {string} who
 * @returns {string}
 */
export function greet(who) {
  return `hello from ${who}`;
}

/**
 * @param {number} n
 * @param {number} d
 * @returns {number}
 */
export function share(n, d) {
  if (d === 0) {
    return 0;
  } else {
    return divIntInt(n, d);
  }
}
