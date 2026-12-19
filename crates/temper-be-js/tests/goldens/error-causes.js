import {
  adaptAwaiter,
  errorCause,
  listedGet,
  namedErrors,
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
 * @param {string} name
 * @returns {number}
 * @throws {Wrapped}
 */
export function wrapLookup(name) {
  try {
    return lookup(name);
  } catch (failure) {
    if (!(failure instanceof NotFound)) throw failure;
    throw withCause(new Wrapped("outer", new Wrapped("inner", null)), failure);
  }
}

/**
 * @param {string} name
 * @param {number} n
 * @returns {number}
 * @throws {Retry}
 */
export function retried(name, n) {
  try {
    return lookup(name);
  } catch (failure) {
    if (!(failure instanceof NotFound)) throw failure;
    if (n > 1) {
      throw withCause(new Retry(name, n), failure);
    }
    throw withCause(new Retry(name), failure);
  }
}

/**
 * @param {string} name
 * @returns {string}
 */
function firstCause(name) {
  try {
    return wrapLookup(name).toString();
  } catch (e) {
    if (!(e instanceof Wrapped)) throw e;
    const first = e.first;
    const inner = first != null && errorCause(first) == null ? "none" : "some";
    const t$1 = e.label;
    /** @type {string | null} */
    let t$0;
    {
      const subject2 = errorCause(e);
      t$0 = subject2 == null ? null : subject2.message;
    }
    return `${t$1} ${t$0 ?? "none"}, ${(first == null ? null : first.label) ?? "-"} ${inner}`;
  }
}

/**
 * @param {string} name
 * @param {number} n
 * @returns {string}
 */
function retryCause(name, n) {
  try {
    return retried(name, n).toString();
  } catch (e) {
    if (!(e instanceof Retry)) throw e;
    const t$3 = e.reason;
    const t$4 = e.tries;
    /** @type {string | null} */
    let t$2;
    {
      const subject2 = errorCause(e);
      t$2 = subject2 == null ? null : subject2.message;
    }
    return `${t$3} ${t$4} ${t$2 ?? "none"}`;
  }
}

/**
 * @param {number} n
 * @returns {number}
 * @throws {First}
 */
function first(n) {
  throw new First(n);
}

/**
 * @returns {number}
 * @throws {Second}
 */
function second() {
  throw new Second();
}

/**
 * @returns {number}
 * @throws {First}
 */
function again() {
  try {
    return first(1);
  } catch (e) {
    if (!(e instanceof First)) throw e;
    throw e;
  }
}

/**
 * @returns {number}
 * @throws {ErrorCausesError}
 */
function wrapped() {
  try {
    return first(2);
  } catch (e) {
    if (!(e instanceof First)) throw e;
    throw withCause(new Second(), e);
  }
}

/**
 * @returns {number}
 * @throws {Second}
 */
function called() {
  try {
    return first(3);
  } catch (e$) {
    if (!(e$ instanceof First)) throw e$;
    return second();
  }
}

/**
 * @returns {number}
 * @throws {ErrorCausesError}
 */
function twice() {
  try {
    return wrapped();
  } catch (e) {
    if (!(e instanceof ErrorCausesError)) throw e;
    throw e;
  }
}

/**
 * @returns {number}
 * @throws {ErrorCausesError}
 */
function rewrapped() {
  try {
    return wrapped();
  } catch (e) {
    if (!(e instanceof ErrorCausesError)) throw e;
    throw withCause(new First(4), e);
  }
}

/**
 * @returns {number}
 * @throws {First}
 */
function thrownBefore() {
  try {
    return first(6);
  } catch (e$) {
    if (!(e$ instanceof First)) throw e$;
    throw kept;
  }
}

/**
 * @param {number} n
 * @returns {number}
 * @throws {First}
 */
function madeBefore(n) {
  try {
    return first(n);
  } catch (e$) {
    if (!(e$ instanceof First)) throw e$;
    throw fresh;
  }
}

/**
 * @param {Error} e
 * @returns {string}
 */
function chain(e) {
  const c = errorCause(e);
  if (c == null) {
    return e.message;
  } else {
    return `${e.message} <- ${chain(c)}`;
  }
}

/**
 * @param {string} name
 * @param {Error} e
 * @returns {number}
 */
function report(name, e) {
  console.log(`${name}: ${chain(e)}`);
  return 0;
}

/**
 * @param {readonly number[]} ns
 * @returns {number}
 * @throws {ErrorCausesError}
 */
function looped(ns) {
  try {
    return first(10);
  } catch (e) {
    if (!(e instanceof First)) throw e;
    {
      const length = ns.length;
      let i = 0;
      while (i < length) {
        const n = listedGet(/** @type {number[]} */ (ns), i);
        i = (i + 1) | 0;
        if (n > 12) {
          throw withCause(new First(n), e);
        }
      }
    }
    return 0;
  }
}

/**
 * @returns {number}
 * @throws {ErrorCausesError}
 */
function nested() {
  try {
    return first(11);
  } catch (e$) {
    if (!(e$ instanceof First)) throw e$;
    /** @type {number} */
    let t$5;
    try {
      t$5 = second();
    } catch (f) {
      if (!(f instanceof Second)) throw f;
      throw withCause(new First(12), f);
    }
    return t$5;
  }
}

/**
 * @returns {number}
 * @throws {ErrorCausesError}
 */
function after() {
  try {
    return first(13);
  } catch (e) {
    if (!(e instanceof First)) throw e;
    try {
      second();
    } catch (e$) {
      if (!(e$ instanceof Second)) throw e$;
    }
    throw withCause(new Second(), e);
  }
}

/**
 * @param {() => number} f
 * @returns {number}
 * @throws {Second}
 */
function calling(f) {
  return f();
}

/**
 * @returns {number}
 * @throws {ErrorCausesError}
 */
function literal() {
  try {
    return first(14);
  } catch (e$) {
    if (!(e$ instanceof First)) throw e$;
    /**
     * @returns {number}
     * @throws {Second}
     */
    function fn() {
      throw new Second();
    }
    return calling(fn);
  }
}

/**
 * @param {() => Generator<number>} make
 * @returns {Generator<number>}
 */
function made(make) {
  return make();
}

export class ErrorCausesError extends Error {}

namedErrors(ErrorCausesError);

export class NotFound extends ErrorCausesError {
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

export class Wrapped extends ErrorCausesError {
  /** @type {string} */
  #label;
  /** @type {Wrapped | null} */
  #first;

  /**
   * @param {{ label: string, first: Wrapped | null }} props
   * @returns {Wrapped}
   */
  static new(props) {
    return new Wrapped(props.label, props.first);
  }

  /**
   * @param {string} label
   * @param {Wrapped | null} first
   */
  constructor(label, first) {
    super();
    this.#label = label;
    this.#first = first;
  }

  /** @returns {string} */
  get label() {
    return this.#label;
  }

  /** @returns {Wrapped | null} */
  get first() {
    return this.#first;
  }

  /** @returns {string} */
  get message() {
    return `wrapped (label: ${this.#label}, first: ${this.#first == null ? "null" : "Wrapped"})`;
  }
}

export class Retry extends ErrorCausesError {
  /** @type {string} */
  #reason;
  /** @type {number} */
  #tries;

  /**
   * @param {{ cause: string, tries?: number | null }} props
   * @returns {Retry}
   */
  static new(props) {
    return new Retry(props.cause, props.tries);
  }

  /**
   * @param {string} cause
   * @param {number | null} [tries]
   */
  constructor(cause, tries) {
    super();
    tries ??= 1;
    this.#reason = `retry ${cause}`;
    this.#tries = tries;
  }

  /** @returns {string} */
  get reason() {
    return this.#reason;
  }

  /** @returns {number} */
  get tries() {
    return this.#tries;
  }

  /** @returns {string} */
  get message() {
    return `retry (reason: ${this.#reason}, tries: ${this.#tries})`;
  }
}

class First extends ErrorCausesError {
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
    return `first (n: ${this.#n})`;
  }
}

class Second extends ErrorCausesError {
  /** @returns {string} */
  get message() {
    return "second";
  }
}

console.log(firstCause("x"));
console.log(`${retryCause("y", 1)}; ${retryCause("z", 3)}`);
let kept = new First(0);
try {
  first(5);
} catch (e) {
  if (!(e instanceof First)) throw e;
  kept = e;
}
const fresh = new First(7);
try {
  again();
} catch (e2) {
  if (!(e2 instanceof First)) throw e2;
  report("again", e2);
}
try {
  wrapped();
} catch (e3) {
  if (!(e3 instanceof ErrorCausesError)) throw e3;
  report("wrapped", e3);
}
try {
  called();
} catch (e4) {
  if (!(e4 instanceof Second)) throw e4;
  report("called", e4);
}
try {
  twice();
} catch (e5) {
  if (!(e5 instanceof ErrorCausesError)) throw e5;
  report("twice", e5);
}
try {
  rewrapped();
} catch (e6) {
  if (!(e6 instanceof ErrorCausesError)) throw e6;
  report("rewrapped", e6);
}
try {
  thrownBefore();
} catch (e7) {
  if (!(e7 instanceof First)) throw e7;
  report("thrown before", e7);
}
try {
  madeBefore(8);
} catch (e8) {
  if (!(e8 instanceof First)) throw e8;
  report("made before", e8);
}
try {
  madeBefore(9);
} catch (e9) {
  if (!(e9 instanceof First)) throw e9;
  report("made before", e9);
}
try {
  looped(Object.freeze([15]));
} catch (e10) {
  if (!(e10 instanceof ErrorCausesError)) throw e10;
  report("looped", e10);
}
try {
  nested();
} catch (e11) {
  if (!(e11 instanceof ErrorCausesError)) throw e11;
  report("nested", e11);
}
try {
  after();
} catch (e12) {
  if (!(e12 instanceof ErrorCausesError)) throw e12;
  report("after", e12);
}
try {
  literal();
} catch (e13) {
  if (!(e13 instanceof ErrorCausesError)) throw e13;
  report("literal", e13);
}

/**
 * @param {(p: Promise<unknown>) => void} doAwait
 * @returns {Generator<any>}
 */
function* fn(doAwait) {
  try {
    try {
      first(17);
    } catch (e) {
      if (!(e instanceof First)) throw e;
      yield 1;
      throw withCause(new Second(), e);
    }
  } catch (e2) {
    if (!(e2 instanceof Second)) throw e2;
    report("yielded", e2);
  }
}

/** @type {Generator<number>} */
const g = made(adaptAwaiter(fn));
g.next();
g.next();
