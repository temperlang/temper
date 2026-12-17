import {
  BrokenGenerator,
  BrokenPromise,
  PromiseBuilder,
  adaptAwaiter,
  errorCause,
  listedGet,
  listedJoin,
  namedErrors,
  runAsync,
  withCause,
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
 * @param {string} k
 * @returns {number}
 */
function found(k) {
  try {
    if (lookup(k) === 1) {
      return 10;
    }
  } catch (e$) {
    if (!(e$ instanceof NotFound)) throw e$;
    console.log(`no ${k}`);
  }
  return 0;
}

/**
 * @param {string} k
 * @returns {string}
 */
function noisy(k) {
  console.log(`made ${k}`);
  return k;
}

/**
 * @param {readonly string[]} keys
 * @returns {string}
 */
function skim(keys) {
  let out = "";
  {
    let i = 0;
    while (i < keys.length) {
      const k = listedGet(/** @type {string[]} */ (keys), i);
      try {
        if (k === "z") {
          throw new NotFound(noisy(k));
        }
        if (k === "stop") {
          break;
        }
        try {
          if (k === "y") {
            throw new NotFound(noisy(k));
          }
          if (k === "skip") {
            {
              i = (i + 1) | 0;
              continue;
            }
          }
        } catch (e$) {
          if (!(e$ instanceof NotFound)) throw e$;
          out = `${out}!`;
        }
        out = out + k;
      } catch (e$) {
        if (!(e$ instanceof NotFound)) throw e$;
        console.log("fallback");
      }
      i = (i + 1) | 0;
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

/**
 * @param {number} n
 * @returns {Promise<number>}
 */
function resolved(n) {
  /** @type {import("@temperlang/core/async.js").PromiseBuilder<number>} */
  const b = new PromiseBuilder();
  b.complete(n);
  return b.promise;
}

/** @returns {Promise<number>} */
function broken() {
  /** @type {import("@temperlang/core/async.js").PromiseBuilder<number>} */
  const b = new PromiseBuilder();
  b.breakPromise();
  return b.promise;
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
console.log(`${found("x")} ${found("a")}`);
console.log(skim(Object.freeze(["a", "z", "y", "skip", "b", "stop", "c"])));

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
console.log(listedJoin(/** @type {string[]} */ (taken), " ", (s) => s));

/**
 * @param {(p: Promise<unknown>) => void} doAwait
 * @returns {Generator<any>}
 */
function* fn3(doAwait) {
  try {
    {
      try {
        yield 1;
        try {
          yield checked(5);
        } catch (e) {
          if (!(e instanceof TooBig)) throw e;
          yield -e.n | 0;
          yield checked((e.n + 1) | 0);
        }
        yield 99;
      } catch (e2) {
        if (!(e2 instanceof TooBig)) throw e2;
        yield Math.imul(e2.n, 100);
      }
      yield checked(7);
    }
  } catch (caught) {
    if (!(caught instanceof TooBig)) throw caught;
    throw withCause(new BrokenGenerator(), caught);
  }
}

/** @type {Generator<number>} */
const nested = generated(adaptAwaiter(fn3));
/** @type {string[]} */
const got = [];
while (true) {
  /** @type {IteratorResult<number, void>} */
  let r2;
  let failed2 = false;
  /** @type {BrokenGenerator | null} */
  let caught2 = null;
  /** @type {IteratorResult<number, void> | null} */
  let held2 = null;
  try {
    held2 = nested.next();
  } catch (failure) {
    if (!(failure instanceof BrokenGenerator)) throw failure;
    caught2 = failure;
    failed2 = true;
  }
  if (failed2) {
    const e = /** @type {BrokenGenerator} */ (caught2);
    const t$1 = got;
    /** @type {string | null} */
    let t$0;
    {
      const subject2 = errorCause(/** @type {Error} */ (/** @type {unknown} */ (e)));
      t$0 = subject2 == null ? null : subject2.message;
    }
    t$1.push(`broken by ${t$0 ?? "nothing"}`);
    break;
  } else {
    r2 = /** @type {IteratorResult<number, void>} */ (held2);
  }
  if (!r2.done) {
    got.push(/** @type {IteratorYieldResult<number>} */ (/** @type {unknown} */ (r2)).value.toString());
  } else {
    break;
  }
}
console.log(listedJoin(/** @type {string[]} */ (got), " ", (s) => s));

/**
 * @param {(p: Promise<unknown>) => void} doAwait
 * @returns {Generator<any>}
 */
function* fn5(doAwait) {
  {
    let i = 1;
    while (i < 9) {
      /** @type {number} */
      let v;
      /** @type {TooBig | null} */
      let caught = null;
      /** @type {number | null} */
      let held = null;
      try {
        held = checked(i);
      } catch (failure) {
        if (!(failure instanceof TooBig)) throw failure;
        caught = failure;
      }
      if (held == null) {
        const e = /** @type {TooBig} */ (caught);
        yield -e.n | 0;
        if (e.n === 3) {
          {
            i = (i + 1) | 0;
            continue;
          }
        }
        break;
      } else {
        v = held;
      }
      yield v;
      i = (i + 1) | 0;
    }
  }
  yield 100;
}

/** @type {Generator<number>} */
const leaving = generated(adaptAwaiter(fn5));
/** @type {string[]} */
const left = [];
while (true) {
  /** @type {IteratorResult<number, void>} */
  let r3;
  let failed3 = false;
  /** @type {IteratorResult<number, void> | null} */
  let held3 = null;
  try {
    held3 = leaving.next();
  } catch (e$) {
    if (!(e$ instanceof BrokenGenerator)) throw e$;
    failed3 = true;
  }
  if (failed3) {
    break;
  } else {
    r3 = /** @type {IteratorResult<number, void>} */ (held3);
  }
  if (!r3.done) {
    left.push(/** @type {IteratorYieldResult<number>} */ (/** @type {unknown} */ (r3)).value.toString());
  } else {
    break;
  }
}
console.log(listedJoin(/** @type {string[]} */ (left), " ", (s) => s));

/**
 * @param {(p: Promise<unknown>) => void} doAwait
 * @returns {Generator<any>}
 */
function* fn7(doAwait) {
  /** @type {number} */
  let a;
  try {
    /** @type {number} */
    let t$2;
    try {
      t$2 = yield doAwait(resolved(3));
    } catch (e$) {
      if (!(e$ instanceof BrokenPromise)) throw e$;
      t$2 = 0;
    }
    a = checked(t$2);
  } catch (e) {
    if (!(e instanceof TooBig)) throw e;
    /** @type {number} */
    let t$3;
    try {
      t$3 = yield doAwait(resolved(100));
    } catch (e$) {
      if (!(e$ instanceof BrokenPromise)) throw e$;
      t$3 = 0;
    }
    a = (t$3 + e.n) | 0;
  }
  /** @type {number} */
  let b;
  try {
    /** @type {number} */
    let inner;
    try {
      inner = yield doAwait(broken());
    } catch (e$) {
      if (!(e$ instanceof BrokenPromise)) throw e$;
      /** @type {number} */
      let t$4;
      try {
        t$4 = yield doAwait(resolved(7));
      } catch (e$) {
        if (!(e$ instanceof BrokenPromise)) throw e$;
        t$4 = 0;
      }
      inner = t$4;
    }
    const t$6 = inner;
    /** @type {number} */
    let t$5;
    try {
      t$5 = yield doAwait(resolved(1));
    } catch (e$) {
      if (!(e$ instanceof BrokenPromise)) throw e$;
      t$5 = 0;
    }
    b = checked((t$6 + t$5) | 0);
  } catch (e2) {
    if (!(e2 instanceof TooBig)) throw e2;
    b = -e2.n | 0;
  }
  /** @type {number} */
  let d;
  try {
    const x = yield doAwait(resolved(1));
    d = (x + (yield doAwait(broken()))) | 0;
  } catch (e$) {
    if (!(e$ instanceof BrokenPromise)) throw e$;
    d = -1;
  }
  let c = "";
  {
    let i = 1;
    while (i < 5) {
      try {
        /** @type {number} */
        let got;
        try {
          got = yield doAwait(resolved(i));
        } catch (e$) {
          if (!(e$ instanceof BrokenPromise)) throw e$;
          got = 0;
        }
        if (got === 2) {
          {
            i = (i + 1) | 0;
            continue;
          }
        }
        if (got === 4) {
          break;
        }
        c = `${c} ${checked(got)}`;
      } catch (e3) {
        if (!(e3 instanceof TooBig)) throw e3;
        /** @type {number} */
        let n;
        try {
          n = yield doAwait(resolved(-e3.n | 0));
        } catch (e$) {
          if (!(e$ instanceof BrokenPromise)) throw e$;
          n = 0;
        }
        c = `${c} ${n}`;
      }
      i = (i + 1) | 0;
    }
  }
  console.log(`${a} ${b} ${d}${c}`);
  let left = "";
  {
    let i = 1;
    while (i < 9) {
      /** @type {number} */
      let v;
      /** @type {TooBig | null} */
      let caught = null;
      /** @type {number | null} */
      let held = null;
      try {
        /** @type {number} */
        let t$7;
        try {
          t$7 = yield doAwait(resolved(i));
        } catch (e$) {
          if (!(e$ instanceof BrokenPromise)) throw e$;
          t$7 = 0;
        }
        held = checked(t$7);
      } catch (failure) {
        if (!(failure instanceof TooBig)) throw failure;
        caught = failure;
      }
      if (held == null) {
        const big = /** @type {TooBig} */ (caught);
        /** @type {number} */
        let m;
        try {
          m = yield doAwait(resolved(big.n));
        } catch (e$) {
          if (!(e$ instanceof BrokenPromise)) throw e$;
          m = 0;
        }
        left = `${left} !${m}`;
        if (m === 3) {
          {
            i = (i + 1) | 0;
            continue;
          }
        }
        break;
      } else {
        v = held;
      }
      left = `${left} ${v}`;
      i = (i + 1) | 0;
    }
  }
  console.log(`left${left}`);
}

runAsync(adaptAwaiter(fn7));
