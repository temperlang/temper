import {
  BrokenPromise,
  PromiseBuilder,
  adaptAwaiter,
  listBuilderToList,
  listedFilter,
  listedGet,
  listedJoin,
  listedMap,
  listedSorted,
  modIntInt,
  namedErrors,
  runAsync,
  type,
} from "@temperlang/core";

/**
 * @param {number} n
 * @returns {Promise<number>}
 */
export function later(n) {
  /** @type {import("@temperlang/core/async.js").PromiseBuilder<number>} */
  const pb = new PromiseBuilder();
  /**
   * @param {(p: Promise<unknown>) => void} doAwait
   * @returns {Generator<any>}
   */
  function* fn(doAwait) {
    pb.complete(Math.imul(n, 2));
  }
  runAsync(adaptAwaiter(fn));
  return pb.promise;
}

/**
 * @template T
 * @param {() => Generator<T>} make
 * @returns {Generator<T>}
 */
function generated(make) {
  return make();
}

/**
 * @param {number} n
 * @param {Tick} each
 * @returns {Generator<{}>}
 */
export function ticks(n, each) {
  /**
   * @param {(p: Promise<unknown>) => void} doAwait
   * @returns {Generator<any>}
   */
  function* fn(doAwait) {
    {
      let i = 0;
      while (i < n) {
        each(i);
        yield;
        i = (i + 1) | 0;
      }
    }
  }
  return generated(adaptAwaiter(fn));
}

/**
 * @param {readonly number[]} items
 * @param {(arg0: number) => boolean} test
 * @returns {readonly number[]}
 */
export function passing(items, test) {
  return listedFilter(/** @type {number[]} */ (items), test);
}

/**
 * @param {readonly number[]} items
 * @param {((arg0: number) => boolean) | null} test
 * @returns {readonly number[]}
 */
export function keptOr(items, test) {
  if (test != null) {
    return listedFilter(/** @type {number[]} */ (items), test);
  } else {
    return items;
  }
}

/**
 * @param {readonly number[]} items
 * @param {(arg0: number, arg1: number) => number} order
 * @returns {readonly number[]}
 */
export function orderedBy(items, order) {
  return listedSorted(/** @type {number[]} */ (items), order);
}

/**
 * @template TIn
 * @template TOut
 * @param {readonly TIn[]} items
 * @param {(arg0: TIn) => TOut} f
 * @returns {readonly TOut[]}
 */
export function mappedAll(items, f) {
  return listedMap(/** @type {TIn[]} */ (items), f);
}

/**
 * @param {number} n
 * @returns {(arg0: number) => boolean}
 */
export function above(n) {
  return (i) => i > n;
}

/**
 * @param {Risky} f
 * @param {number} n
 * @returns {number}
 */
export function guarded(f, n) {
  try {
    return f(n);
  } catch (e$) {
    if (!(e$ instanceof Odd)) throw e$;
    return -1;
  }
}

/**
 * @param {Wide} f
 * @returns {number}
 */
export function wideApplied(f) {
  return f(1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 16, 17);
}

/**
 * @param {readonly number[]} items
 * @param {(arg0: number) => void} f
 */
export function eachOf(items, f) {
  {
    const length = items.length;
    let i = 0;
    while (i < length) {
      const item = listedGet(/** @type {number[]} */ (items), i);
      i = (i + 1) | 0;
      f(item);
    }
  }
}

/**
 * @param {Filtering} f
 * @param {(arg0: number) => boolean} test
 * @returns {readonly number[]}
 */
function filteredBy(f, test) {
  return f(Object.freeze([1, 2, 3]), test);
}

/**
 * @template T
 * @param {number} start
 * @param {(arg0: number) => Generator<T>} make
 * @returns {Generator<T>}
 */
function startedAt(start, make) {
  return make(start);
}

/** @returns {Generator<number>} */
export function fibonacci() {
  /**
   * @param {(p: Promise<unknown>) => void} doAwait
   * @returns {Generator<any>}
   */
  function* fn(doAwait) {
    let a = 0;
    let b = 1;
    while (true) {
      yield a;
      const next = (a + b) | 0;
      a = b;
      b = next;
    }
  }
  return generated(adaptAwaiter(fn));
}

/**
 * @param {number} start
 * @returns {Generator<number>}
 */
export function collatz(start) {
  /**
   * @param {(p: Promise<unknown>) => void} doAwait
   * @param {number} first
   * @returns {Generator<any>}
   */
  function* fn(doAwait, first) {
    let n = first;
    while (true) {
      yield n;
      if (n === 1) {
        break;
      }
      if (modIntInt(n, 2) === 0) {
        n = (n / 2) | 0;
      } else {
        n = (Math.imul(3, n) + 1) | 0;
      }
    }
  }
  return startedAt(start, adaptAwaiter(fn));
}

/**
 * @param {Generator<number>} g
 * @param {number} n
 * @returns {readonly number[]}
 */
function take(g, n) {
  /** @type {number[]} */
  const taken = [];
  while (taken.length < n) {
    /** @type {IteratorResult<number, void>} */
    const r = g.next();
    if (!r.done) {
      taken.push(/** @type {IteratorYieldResult<number>} */ (/** @type {unknown} */ (r)).value);
    } else {
      break;
    }
  }
  return listBuilderToList(taken);
}

/**
 * @param {readonly number[]} ints
 * @returns {string}
 */
function shown(ints) {
  return listedJoin(/** @type {number[]} */ (ints), " ", (i) => i.toString());
}

/**
 * @param {number} n
 * @returns {number}
 * @throws {Odd}
 */
export function halve(n) {
  if (modIntInt(n, 2) !== 0) {
    throw new Odd(n);
  }
  return (n / 2) | 0;
}

/**
 * @callback Tick
 * @param {number} i
 */

export class HalveError extends Error {}

namedErrors(HalveError);

export class Odd extends HalveError {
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
    return `odd (n: ${this.#n})`;
  }
}

/**
 * @callback Risky
 * @param {number} n
 * @returns {number}
 */

/**
 * @callback Wide
 * @param {number} a1
 * @param {number} a2
 * @param {number} a3
 * @param {number} a4
 * @param {number} a5
 * @param {number} a6
 * @param {number} a7
 * @param {number} a8
 * @param {number} a9
 * @param {number} a10
 * @param {number} a11
 * @param {number} a12
 * @param {number} a13
 * @param {number} a14
 * @param {number} a15
 * @param {number} a16
 * @param {number} a17
 * @returns {number}
 */

export class Scaled extends type() {
  /** @type {number} */
  #factor;
  /** @type {(arg0: number) => number} */
  #adjust;

  /**
   * @param {{ factor: number, adjust: (arg0: number) => number }} props
   * @returns {Scaled}
   */
  static new(props) {
    return new Scaled(props.factor, props.adjust);
  }

  /**
   * @param {number} factor
   * @param {(arg0: number) => number} adjust
   */
  constructor(factor, adjust) {
    super();
    this.#factor = factor;
    this.#adjust = adjust;
  }

  /** @returns {number} */
  get factor() {
    return this.#factor;
  }

  /** @returns {(arg0: number) => number} */
  get adjust() {
    return this.#adjust;
  }

  /**
   * @param {(arg0: number) => number} f
   * @returns {number}
   */
  applied(f) {
    /** @type {(arg0: number) => number} */
    const a = this.#adjust;
    return a(f(this.#factor));
  }
}

/**
 * @callback Filtering
 * @param {readonly number[]} items
 * @param {(arg0: number) => boolean} test
 * @returns {readonly number[]}
 */

class Counter extends type() {
  /** @type {number} */
  #n;

  constructor() {
    super();
    this.#n = 0;
  }

  /** @returns {number} */
  get n() {
    return this.#n;
  }

  /** @param {number} value */
  set n(value) {
    this.#n = value;
  }

  /**
   * @param {string} tag
   * @param {number} times
   */
  bump(tag, times) {
    console.log(`${tag} start`);
    {
      let i = 0;
      while (i < times) {
        const before = this.#n;
        this.#n = (before + 1) | 0;
        i = (i + 1) | 0;
      }
    }
    console.log(`${tag} done n=${this.#n}`);
  }
}

/** @param {number} i */
function fn(i) {
  console.log(`tick ${i}`);
}

/** @type {Generator<{}>} */
const t = ticks(2, fn);
t.next();
t.next();
t.next();
/** @type {readonly number[]} */
const passed = passing(Object.freeze([1, 2, 3]), (i) => i !== 2);
console.log(`passing ${passed.length}`);
/** @type {Wide} */
export const wideSum = (a1, a2, a3, a4, a5, a6, a7, a8, a9, a10, a11, a12, a13, a14, a15, a16, a17) => (((((((((((((((((((((((((((((((a1 + a2) | 0) + a3) | 0) + a4) | 0) + a5) | 0) + a6) | 0) + a7) | 0) + a8) | 0) + a9) | 0) + a10) | 0) + a11) | 0) + a12) | 0) + a13) | 0) + a14) | 0) + a15) | 0) + a16) | 0) + a17) | 0;

/**
 * @param {number} n
 * @returns {number}
 * @throws {Odd}
 */
function fn4(n) {
  if (n > 0) {
    return Math.imul(n, 2);
  } else {
    throw new Odd(n);
  }
}

/** @type {Risky} */
const risky = fn4;
/** @type {readonly number[]} */
const down = orderedBy(Object.freeze([2, 3, 1]), (a, b) => (b - a) | 0);
/** @type {readonly string[]} */
const tagged = mappedAll(Object.freeze([1, 2]), (i) => `#${i}`);
console.log(`shapes ${keptOr(Object.freeze([1, 2, 3]), null).length} ${keptOr(Object.freeze([1, 2, 3]), above(1)).length} ${listedGet(/** @type {number[]} */ (down), 0)} ${listedGet(/** @type {string[]} */ (tagged), 1)} ${guarded(risky, 0)} ${guarded(risky, 4)} ${wideApplied(wideSum)}`);
/** @type {(arg0: number) => boolean} */
const big = above(1);
let total = 0;

/** @param {number} i */
function fn7(i) {
  total = (total + i) | 0;
}

eachOf(filteredBy(passing, big), fn7);
const scaled = new Scaled(3, ((n) => (n + 1) | 0));
console.log(`plain ${scaled.applied((n) => Math.imul(n, 2))} ${total}`);
console.log(`fibonacci ${shown(take(fibonacci(), 10))}`);
console.log(`collatz ${shown(take(collatz(6), 100))}`);
/** @type {Generator<number>} */
const fib = fibonacci();
take(fib, 5);
console.log(`then ${shown(take(fib, 3))}`);
const c = new Counter();
/** @type {import("@temperlang/core/async.js").PromiseBuilder<number>} */
const gateA = new PromiseBuilder();
/** @type {import("@temperlang/core/async.js").PromiseBuilder<number>} */
const gateB = new PromiseBuilder();

/**
 * @param {(p: Promise<unknown>) => void} doAwait
 * @returns {Generator<any>}
 */
function* fn10(doAwait) {
  c.bump("A", 10000);
  /** @type {number} */
  let k;
  try {
    k = yield doAwait(gateA.promise);
  } catch (e$) {
    if (!(e$ instanceof BrokenPromise)) throw e$;
    k = -1;
  }
  c.bump(`A${k}`, 10000);
}

runAsync(adaptAwaiter(fn10));

/**
 * @param {(p: Promise<unknown>) => void} doAwait
 * @returns {Generator<any>}
 */
function* fn11(doAwait) {
  c.bump("B", 10000);
  /** @type {number} */
  let k;
  try {
    k = yield doAwait(gateB.promise);
  } catch (e$) {
    if (!(e$ instanceof BrokenPromise)) throw e$;
    k = -1;
  }
  c.bump(`B${k}`, 10000);
}

runAsync(adaptAwaiter(fn11));

/**
 * @param {(p: Promise<unknown>) => void} doAwait
 * @returns {Generator<any>}
 */
function* fn12(doAwait) {
  console.log("opener: calling complete");
  gateA.complete(1);
  gateB.complete(2);
  console.log("opener: complete returned");
}

runAsync(adaptAwaiter(fn12));
