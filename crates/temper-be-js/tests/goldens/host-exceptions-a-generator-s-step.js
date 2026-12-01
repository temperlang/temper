import * as _connected from "./_connected.js";
import {
  BrokenGenerator,
  adaptAwaiter,
  errorCause,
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

/**
 * @param {boolean} host
 * @returns {Generator<number>}
 */
export function steps(host) {
  /**
   * @param {(p: Promise<unknown>) => void} doAwait
   * @returns {Generator<any>}
   */
  function* fn(doAwait) {
    try {
      {
        try {
          yield 0;
          if (host) {
            hostFails(1);
          }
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
  return generated(adaptAwaiter(fn));
}

/**
 * @param {Generator<number>} g
 * @returns {string}
 */
export function stepped(g) {
  try {
    g.next();
  } catch (e$) {
    if (!(e$ instanceof BrokenGenerator)) throw e$;
  }
  let failed = false;
  /** @type {BrokenGenerator | null} */
  let caught = null;
  try {
    g.next();
  } catch (failure) {
    if (!(failure instanceof BrokenGenerator)) throw failure;
    caught = failure;
    failed = true;
  }
  if (failed) {
    {
      const e = /** @type {BrokenGenerator} */ (caught);
      /** @type {boolean} */
      let t$0;
      {
        const it_ = errorCause(/** @type {Error} */ (/** @type {unknown} */ (e)));
        t$0 = it_ != null && /** @type {Error} */ (it_) instanceof Oops;
      }
      return `${/** @type {Error} */ (/** @type {unknown} */ (e)).message}, caused by an Oops: ${t$0}`;
    }
  }
  return "no error";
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
console.log(stepped(steps(false)));
console.log(stepped(steps(true)));
