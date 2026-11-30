import * as _connected from "./_connected.js";
import {
  ParseError,
  namedErrors,
  panic,
  stringToInt32,
} from "@temperlang/core";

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
 * @param {string} text
 * @returns {number}
 * @throws {ParseError}
 */
export function parsed(text) {
  const n = stringToInt32(text, null);
  const t$1 = n;
  /** @type {number} */
  let t$0;
  try {
    t$0 = hostFails(1);
  } catch (e$) {
    if (!(e$ instanceof Oops)) throw e$;
    t$0 = panic("panic", e$);
  }
  return (t$1 + t$0) | 0;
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
export let v;
try {
  v = parsed("1");
} catch (e$) {
  if (!(e$ instanceof ParseError)) throw e$;
  v = -1;
}
console.log(`after ${v}`);
