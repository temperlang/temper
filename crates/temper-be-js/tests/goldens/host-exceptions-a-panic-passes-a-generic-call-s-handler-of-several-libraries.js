import * as _connected from "./_connected.js";
import { divIntInt, listedGet, listedMap, namedErrors } from "@temperlang/core";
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

/**
 * @param {number} n
 * @returns {number}
 * @throws {Oops}
 */
export function divided(n) {
  if (n < 0) {
    throw new Oops();
  }
  return divIntInt(10, n);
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
/** @type {readonly number[]} */
export let d;
try {
  d = listedMap(/** @type {string[]} */ (Object.freeze(["zero"])), (t) => divided(parseCount(t)));
} catch (e$) {
  if (!(e$ instanceof OopsError || e$ instanceof CountError)) throw e$;
  d = Object.freeze([-1]);
}
console.log(`after ${listedGet(/** @type {number[]} */ (d), 0)}`);
