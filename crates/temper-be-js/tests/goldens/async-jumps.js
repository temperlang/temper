import {
  PromiseBuilder,
  adaptAwaiter,
  bubble,
  listedGet,
  panic,
  runAsync,
  type,
} from "@temperlang/core";

/**
 * @param {number} n
 * @returns {Promise<number>}
 */
function soon(n) {
  /** @type {import("@temperlang/core/async.js").PromiseBuilder<number>} */
  const pb = new PromiseBuilder();
  /**
   * @param {(p: Promise<unknown>) => void} doAwait
   * @returns {Generator<any>}
   */
  function* fn(doAwait) {
    if (n < 0) {
      pb.breakPromise();
    } else {
      pb.complete(Math.imul(n, 2));
    }
  }
  runAsync(adaptAwaiter(fn));
  return pb.promise;
}

/** @param {number} n */
function returning(n) {
  /**
   * @param {(p: Promise<unknown>) => void} doAwait
   * @returns {Generator<any>}
   */
  function* fn(doAwait) {
    /** @type {number} */
    let got;
    /** @type {number | null} */
    let held = null;
    try {
      held = yield doAwait(soon(n));
    } catch {
    }
    if (held == null) {
      console.log(`returning ${n}: broken`);
      return;
    } else {
      got = held;
    }
    console.log(`returning ${n}: got ${got}`);
  }
  runAsync(adaptAwaiter(fn));
}

/** @param {number} n */
function branching(n) {
  /**
   * @param {(p: Promise<unknown>) => void} doAwait
   * @returns {Generator<any>}
   */
  function* fn(doAwait) {
    /** @type {number} */
    let first;
    try {
      first = yield doAwait(soon(1));
    } catch {
      first = -1;
    }
    /** @type {string} */
    let size;
    if (n > first) {
      console.log(`branching ${n}: big`);
      return;
    } else {
      size = "small";
    }
    console.log(`branching ${n}: ${size}`);
  }
  runAsync(adaptAwaiter(fn));
}

/** @param {number} n */
function bubbling(n) {
  /**
   * @param {(p: Promise<unknown>) => void} doAwait
   * @returns {Generator<any>}
   */
  function* fn(doAwait) {
    try {
      /** @type {number} */
      let got;
      try {
        got = yield doAwait(soon(n));
      } catch {
        console.log(`bubbling ${n}: broken`);
        got = bubble();
      }
      console.log(`bubbling ${n}: got ${got}`);
    } catch {
      console.log(`bubbling ${n}: caught`);
    }
  }
  runAsync(adaptAwaiter(fn));
}

/**
 * @param {number | null} n
 * @returns {string}
 */
function shown(n) {
  if (n == null) {
    return "none";
  } else {
    return n.toString();
  }
}

/** @param {number} n */
function panicking(n) {
  /**
   * @param {(p: Promise<unknown>) => void} doAwait
   * @returns {Generator<any>}
   */
  function* fn(doAwait) {
    /** @type {number} */
    let t$0;
    try {
      t$0 = yield doAwait(soon(n));
    } catch {
      console.log("unreached");
      t$0 = panic();
    }
    const got = t$0;
    console.log(`panicking ${n}: got ${shown(got)}`);
  }
  runAsync(adaptAwaiter(fn));
}

/** @param {number} last */
function summing(last) {
  /**
   * @param {(p: Promise<unknown>) => void} doAwait
   * @returns {Generator<any>}
   */
  function* fn(doAwait) {
    let sum = 0;
    try {
      let i = 3;
      while (i >= last) {
        const got = yield doAwait(soon(i));
        sum = (sum + got) | 0;
        i = (i - 1) | 0;
      }
      if (sum > 11) {
        const got = yield doAwait(soon(50));
        sum = (sum + got) | 0;
      }
    } catch {
      sum = -sum | 0;
    }
    console.log(`summing to ${last}: ${sum}`);
  }
  runAsync(adaptAwaiter(fn));
}

/** @returns {Promise<number>} */
function pause() {
  return soon(1);
}

class Meter extends type() {
  /** @type {string} */
  #name;
  /** @type {number} */
  #total;

  /** @param {string} name */
  constructor(name) {
    super();
    this.#name = name;
    this.#total = 0;
  }

  /** @returns {number} */
  get total() {
    return this.#total;
  }

  /** @param {number} value */
  set total(value) {
    this.#total = value;
  }

  /** @param {number} n */
  add(n) {
    const self = this;
    /**
     * @param {(p: Promise<unknown>) => void} doAwait
     * @returns {Generator<any>}
     */
    function* fn(doAwait) {
      /** @type {number} */
      let got;
      try {
        got = yield doAwait(soon(n));
      } catch {
        got = 0;
      }
      self.#total = (self.#total + got) | 0;
      console.log(`${self.#name} ${self.#total}`);
    }
    runAsync(adaptAwaiter(fn));
  }
}

class Gauge extends type() {
  /** @type {number} */
  #level;

  /** @param {number} level */
  constructor(level) {
    super();
    this.#level = level;
  }

  /** @returns {number} */
  get level() {
    return this.#level;
  }

  /** @param {number} value */
  set level(value) {
    this.#level = value;
  }

  /** @param {number} n */
  fill(n) {
    const self = this;
    /**
     * @param {(p: Promise<unknown>) => void} doAwait
     * @returns {Generator<any>}
     */
    function* fn(doAwait) {
      /** @type {number} */
      let t$1;
      try {
        t$1 = yield doAwait(soon(n));
      } catch {
        t$1 = -1;
      }
      self.#level = t$1;
      console.log(`gauge ${self.#level}`);
    }
    runAsync(adaptAwaiter(fn));
  }
}

/**
 * @callback Step
 */

/**
 * @param {(p: Promise<unknown>) => void} doAwait
 * @returns {Generator<any>}
 */
function* fn(doAwait) {
  function fn2() {
    returning(1);
  }
  function fn3() {
    returning(-1);
  }
  function fn4() {
    branching(1);
  }
  function fn5() {
    branching(3);
  }
  function fn6() {
    bubbling(1);
  }
  function fn7() {
    bubbling(-1);
  }
  function fn8() {
    panicking(1);
  }
  function fn9() {
    summing(1);
  }
  function fn10() {
    summing(-1);
  }
  function fn11() {
    new Meter("meter").add(4);
  }
  function fn12() {
    new Gauge(0).fill(6);
  }
  /** @type {readonly Step[]} */
  const steps = Object.freeze([fn2, fn3, fn4, fn5, fn6, fn7, fn8, fn9, fn10, fn11, fn12]);
  let turns = 0;
  let i = 0;
  while (i < steps.length) {
    listedGet(/** @type {Step[]} */ (steps), i)();
    let j = 0;
    while (j < 12) {
      /** @type {number} */
      let more;
      try {
        more = yield doAwait(pause());
      } catch {
        more = 0;
      }
      turns = (turns + more) | 0;
      j = (j + 1) | 0;
    }
    i = (i + 1) | 0;
  }
  console.log(`after ${turns} turns`);
}

runAsync(adaptAwaiter(fn));
