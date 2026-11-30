import {
  BrokenGenerator,
  adaptAwaiter,
  listedGet,
  listedJoin,
  namedErrors,
} from "@temperlang/core";

/**
 * @param {string} key
 * @returns {number}
 * @throws {NotFound}
 */
export function lookup(key) {
  if (key === "a") {
    return 1;
  }
  throw new NotFound(key);
}

/**
 * @param {readonly string[]} keys
 * @returns {string}
 */
export function scan(keys) {
  let out = "";
  {
    const length = keys.length;
    let i = 0;
    while (i < length) {
      const k = listedGet(/** @type {string[]} */ (keys), i);
      i = (i + 1) | 0;
      try {
        if (k === "stop") {
          break;
        }
        out = `${out}${lookup(k)}`;
      } catch (e) {
        if (!(e instanceof NotFound)) throw e;
        out = `${out}!${e.key}`;
      }
    }
  }
  return out;
}

/**
 * @param {number} n
 * @returns {number}
 * @throws {TooBig}
 */
function checked(n) {
  if (n > 2) {
    throw new TooBig(n);
  }
  return n;
}

/**
 * @param {() => Generator<number>} make
 * @returns {Generator<number>}
 */
function generated(make) {
  return make();
}

export class ErrorJumpsError extends Error {}

namedErrors(ErrorJumpsError);

export class NotFound extends ErrorJumpsError {
  /** @type {string} */
  #key;

  /** @param {string} key */
  constructor(key) {
    super();
    this.#key = key;
  }

  /** @returns {string} */
  get key() {
    return this.#key;
  }

  /** @returns {string} */
  get message() {
    return `not found (key: ${this.#key})`;
  }
}

class TooBig extends ErrorJumpsError {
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
    return `too big (n: ${this.#n})`;
  }
}

console.log(scan(Object.freeze(["a", "x", "stop", "a"])));

/**
 * @param {(p: Promise<unknown>) => void} doAwait
 * @returns {Generator<any>}
 */
function* fn(doAwait) {
  {
    let i = 1;
    while (i < 5) {
      try {
        yield Math.imul(i, 10);
        yield checked(i);
      } catch (e) {
        if (!(e instanceof TooBig)) throw e;
        yield -e.n | 0;
      }
      i = (i + 1) | 0;
    }
  }
}

/** @type {Generator<number>} */
const caught = generated(adaptAwaiter(fn));
/** @type {string[]} */
const taken = [];
while (true) {
  /** @type {IteratorResult<number, void>} */
  let r;
  let failed = false;
  /** @type {IteratorResult<number, void> | null} */
  let held = null;
  try {
    held = caught.next();
  } catch (e$) {
    if (!(e$ instanceof BrokenGenerator)) throw e$;
    failed = true;
  }
  if (failed) {
    break;
  } else {
    r = /** @type {IteratorResult<number, void>} */ (held);
  }
  if (!r.done) {
    taken.push(/** @type {IteratorYieldResult<number>} */ (/** @type {unknown} */ (r)).value.toString());
  } else {
    break;
  }
}
console.log(listedJoin(taken, " ", (s) => s));
