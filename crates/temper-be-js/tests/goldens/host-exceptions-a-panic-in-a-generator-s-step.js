import * as _connected from "./_connected.js";
import {
  BrokenGenerator,
  adaptAwaiter,
  listedGet,
  namedErrors,
  withCause,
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
 * @param {() => Generator<number>} make
 * @returns {Generator<number>}
 */
export function generated(make) {
  return make();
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

/**
 * @param {(p: Promise<unknown>) => void} doAwait
 * @returns {Generator<any>}
 */
function* fn(doAwait) {
  try {
    {
      /** @type {readonly number[]} */
      const ls = Object.freeze([1]);
      try {
        yield listedGet(/** @type {number[]} */ (ls), 0);
        yield listedGet(/** @type {number[]} */ (ls), 5);
        throw new Oops();
      } catch (e$) {
        if (!(e$ instanceof Oops)) throw e$;
        yield -1;
      }
      throw new Oops();
    }
  } catch (caught) {
    if (!(caught instanceof Oops)) throw caught;
    throw withCause(new BrokenGenerator(), caught);
  }
}

/** @type {Generator<number>} */
export const outOfBounds = generated(adaptAwaiter(fn));
try {
  outOfBounds.next();
} catch (e$) {
  if (!(e$ instanceof BrokenGenerator)) throw e$;
}
/** @type {IteratorResult<number, void> | null} */
export let r;
try {
  r = outOfBounds.next();
} catch (e) {
  if (!(e instanceof BrokenGenerator)) throw e;
  console.log(`caught ${/** @type {Error} */ (/** @type {unknown} */ (e)).message}`);
  r = null;
}
console.log(`after ${r == null}`);
