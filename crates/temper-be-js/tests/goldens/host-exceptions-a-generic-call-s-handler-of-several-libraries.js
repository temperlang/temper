import * as _connected from "./_connected.js";
import {
  listedGet,
  listedJoin,
  listedMap,
  namedErrors,
} from "@temperlang/core";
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
export function checked(n) {
  if (n > 1) {
    throw new Oops();
  }
  return n;
}

/**
 * @param {readonly string[]} texts
 * @returns {string}
 */
export function counted(texts) {
  /** @type {readonly number[]} */
  let counts;
  try {
    counts = listedMap(/** @type {string[]} */ (texts), (t) => checked(parseCount(t)));
  } catch (e) {
    if (!(e instanceof OopsError || e instanceof CountError)) throw e;
    console.log(`caught ${e.message}`);
    counts = Object.freeze([]);
  }
  return `[${listedJoin(/** @type {number[]} */ (counts), ",", (n) => n.toString())}]`;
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
console.log(`counted ${counted(Object.freeze(["zero", "zero"]))}`);
console.log(`counted ${counted(Object.freeze(["zero", "nine"]))}`);
console.log(`counted ${counted(Object.freeze(["two"]))}`);
/** @type {readonly number[]} */
export let h;
try {
  h = listedMap(/** @type {string[]} */ (Object.freeze(["zero"])), (t) => (parseCount(t) + hostFails(1)) | 0);
} catch (e$) {
  if (!(e$ instanceof OopsError || e$ instanceof CountError)) throw e$;
  h = Object.freeze([-1]);
}
console.log(`after ${listedGet(/** @type {number[]} */ (h), 0)}`);
