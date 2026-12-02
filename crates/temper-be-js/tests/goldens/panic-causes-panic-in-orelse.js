import { namedErrors, panic } from "@temperlang/core";

/**
 * @param {number} n
 * @returns {number}
 * @throws {NotPositive}
 */
function positive(n) {
  if (n <= 0) {
    throw new NotPositive(n);
  }
  return n;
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
/** @type {number} */
let p;
try {
  p = positive(-1);
} catch (failure) {
  if (!(failure instanceof NotPositive)) throw failure;
  p = panic("panic", failure);
}
console.log(`after ${p}`);
