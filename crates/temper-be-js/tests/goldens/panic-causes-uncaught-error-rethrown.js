import { namedErrors } from "@temperlang/core";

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

/**
 * @returns {number}
 * @throws {NotPositive}
 */
function zero() {
  throw new NotPositive(0);
}

/**
 * @param {number} n
 * @returns {number}
 * @throws {NotPositive}
 */
function again(n) {
  try {
    return positive(n);
  } catch (e) {
    if (!(e instanceof NotPositive)) throw e;
    /** @type {number} */
    let t$0;
    try {
      t$0 = zero();
    } catch (e$) {
      if (!(e$ instanceof NotPositive)) throw e$;
      throw e;
    }
    return t$0;
  }
}

/**
 * @param {number} n
 * @returns {number}
 * @throws {NotPositive}
 */
function twice(n) {
  try {
    return again(n);
  } catch (e) {
    if (!(e instanceof NotPositive)) throw e;
    throw e;
  }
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
twice(-1);
console.log("after");
