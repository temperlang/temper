import { listedGet, namedErrors, panic } from "@temperlang/core";

/**
 * @param {number} n
 * @returns {number}
 */
function noisy(n) {
  console.log(`made ${n}`);
  return n;
}

/**
 * @param {readonly number[]} ns
 * @returns {number}
 */
function first(ns) {
  let found = 0;
  {
    let i = 0;
    while (i < ns.length) {
      const n = listedGet(/** @type {number[]} */ (ns), i);
      try {
        if (n <= 0) {
          throw new NotPositive(noisy(n));
        }
        if (found > 0) {
          break;
        }
        found = n;
      } catch (failure) {
        if (!(failure instanceof NotPositive)) throw failure;
        panic("panic", failure);
      }
      i = (i + 1) | 0;
    }
  }
  return found;
}

class Problem extends Error {}

namedErrors(Problem);

class NotPositive extends Problem {
  /** @type {number} */
  #n;

  /** @param {number} n */
  constructor(n) {
    super();
    this.#n = n;
  }

  /** @returns {number} */
  get n() {
    return this.#n;
  }

  /** @returns {string} */
  get message() {
    return `not positive (n: ${this.#n})`;
  }
}

console.log("before");
console.log(`after ${first(Object.freeze([1, -2]))}`);
