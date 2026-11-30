import * as _connected from "./_connected.js";
import { modIntInt, namedErrors } from "@temperlang/core";

/**
 * @param {number} n
 * @returns {number}
 * @throws {Oops}
 */
export function hostFails(n) {
  return _connected.hostFails(n);
}

/**
 * @param {() => number} f
 * @returns {number}
 */
export function specific(f) {
  try {
    return f();
  } catch (e$) {
    if (!(e$ instanceof Oops)) throw e$;
    return -1;
  }
}

/** @returns {Promise<number>} */
export function hostBroken() {
  return _connected.hostBroken();
}

/**
 * @param {number} n
 * @returns {number}
 * @throws {Oops}
 */
export function remainder(n) {
  if (n < 0) {
    throw new Oops();
  }
  return modIntInt(10, n);
}

export class OopsError extends Error {}

namedErrors(OopsError);

export class Oops extends OopsError {
  /** @returns {string} */
  get message() {
    return "oops";
  }
}

console.log("before");
/** @type {number} */
export let m;
try {
  m = remainder(0);
} catch (e) {
  if (!(e instanceof Oops)) throw e;
  console.log(`caught ${e.message}`);
  m = -1;
}
console.log(`after ${m}`);
