import * as _connected from "./_connected.js";
import {
  BrokenPromise,
  PromiseBuilder,
  adaptAwaiter,
  errorCause,
  namedErrors,
  runAsync,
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
 * @param {Error} e
 * @returns {string}
 */
export function caused(e) {
  {
    /** @type {string | null} */
    let t$0;
    {
      const subject2 = errorCause(e);
      t$0 = subject2 == null ? null : subject2.message;
    }
    const subject = t$0;
    if (subject == null) {
      return "nothing";
    } else {
      return subject;
    }
  }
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
  /** @type {Promise<number>} */
  const p = hostBroken();
  /** @type {number} */
  let first;
  try {
    first = yield doAwait(p);
  } catch (e) {
    if (!(e instanceof BrokenPromise)) throw e;
    console.log(`first caused by ${caused(/** @type {Error} */ (/** @type {unknown} */ (e)))}`);
    first = -1;
  }
  /** @type {number} */
  let again;
  try {
    again = yield doAwait(p);
  } catch (e2) {
    if (!(e2 instanceof BrokenPromise)) throw e2;
    console.log(`again caused by ${caused(/** @type {Error} */ (/** @type {unknown} */ (e2)))}`);
    again = -2;
  }
  console.log(`after ${first} ${again}`);
  /** @type {import("@temperlang/core/async.js").PromiseBuilder<number>} */
  const ours = new PromiseBuilder();
  ours.breakPromise();
  /** @type {number} */
  let o;
  try {
    o = yield doAwait(ours.promise);
  } catch (e3) {
    if (!(e3 instanceof BrokenPromise)) throw e3;
    console.log(`ours caused by ${caused(/** @type {Error} */ (/** @type {unknown} */ (e3)))}`);
    o = -3;
  }
  console.log(`after ${o}`);
  /** @type {number} */
  let m;
  try {
    m = hostFails(1);
  } catch (e$) {
    if (!(e$ instanceof Oops)) throw e$;
    m = -4;
  }
  console.log(`after ${m}`);
}

runAsync(adaptAwaiter(fn));
