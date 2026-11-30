import * as _connected from "./_connected.js";
import { namedErrors } from "@temperlang/core";
import { CountError, parseCount } from "count-errors";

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
export let j;
try {
  j = (parseCount("two") + hostFails(1)) | 0;
} catch (e) {
  if (!(e instanceof CountError || e instanceof OopsError)) throw e;
  console.log(`caught ${e.message}`);
  j = -1;
}
console.log(`after ${j}`);
