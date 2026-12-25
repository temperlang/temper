import {
  float64ToString,
  listedFilter,
  listedGet,
  listedJoin,
  listedMap,
  stringCountBetween,
  type,
} from "@temperlang/core";

/**
 * @param {readonly number[]} x
 * @returns {string}
 */
function show(x) {
  /** @type {string[]} */
  const s = [];
  s.push("[");
  let c = "";
  {
    let i = 0;
    while (i < x.length) {
      s.push(c);
      s.push(listedGet(/** @type {number[]} */ (x), i).toString());
      c = ", ";
      i = (i + 1) | 0;
    }
  }
  s.push("]");
  return listedJoin(s, "", (v) => v);
}

/**
 * @template T
 * @param {() => T} b
 * @returns {T}
 */
function nestBlock(b) {
  return b();
}

/** @param {BlockBody} b */
function nestBlockVoid(b) {
  b();
}

/**
 * @param {readonly number[]} x
 * @param {number} a
 */
function constantCapture(x, a) {
  const b = Math.imul(a, 1);
  /** @type {readonly number[]} */
  const out = listedMap(/** @type {number[]} */ (x), (n) => (n + b) | 0);
  console.log(`constantCapture = ${show(out)}`);
}

/**
 * @param {readonly number[]} x
 * @param {number} a
 */
function constantCaptureNested(x, a) {
  const b = Math.imul(a, 1);
  /** @type {readonly number[]} */
  const out = nestBlock(() => listedMap(/** @type {number[]} */ (x), (n) => (n + b) | 0));
  console.log(`constantCaptureNested = ${show(out)}`);
}

/** @param {readonly number[]} x */
function mutableCapture(x) {
  let sum = 0;
  /**
   * @param {number} n
   * @returns {number}
   */
  function fn(n) {
    sum = (sum + n) | 0;
    return sum;
  }
  /** @type {readonly number[]} */
  const out = listedMap(/** @type {number[]} */ (x), fn);
  console.log(`mutableCapture = ${show(out)}; sum=${sum}`);
}

/** @param {readonly number[]} x */
function mutableCaptureNested(x) {
  let sum = 0;
  /** @returns {readonly number[]} */
  function fn() {
    /**
     * @param {number} n
     * @returns {number}
     */
    function fn2(n) {
      sum = (sum + n) | 0;
      return sum;
    }
    return listedMap(/** @type {number[]} */ (x), fn2);
  }
  /** @type {readonly number[]} */
  const out = nestBlock(fn);
  console.log(`mutableCaptureNested = ${show(out)}; sum=${sum}`);
}

/**
 * @param {readonly number[]} values
 * @param {number} value
 */
export function thresh(values, value) {
  value = (value + 1) | 0;
  /** @type {readonly number[]} */
  const result = listedFilter(/** @type {number[]} */ (values), (it) => it > value);
  console.log(`thresh length = ${result.length}`);
}

/**
 * @param {readonly number[]} values
 * @param {number} value
 */
export function thresh2(values, value) {
  let value2 = value;
  value2 = (value2 + 1) | 0;
  /** @type {readonly number[]} */
  const result = listedFilter(/** @type {number[]} */ (values), (it) => it > value2);
  console.log(`thresh2 length = ${result.length}`);
}

/** @param {readonly number[]} x */
function selfRecursion(x) {
  /**
   * @param {number} i
   * @param {number[]} out
   */
  function mapper(i, out) {
    if (i < x.length) {
      out.push(Math.imul(listedGet(/** @type {number[]} */ (x), i), 2));
      mapper((i + 1) | 0, out);
    }
  }
  /** @type {number[]} */
  const out2 = [];
  mapper(0, out2);
  console.log(`selfRecursion = ${show(out2)}`);
}

/** @param {readonly number[]} x */
function selfRecursionNested(x) {
  /**
   * @param {number} i
   * @param {number[]} out
   */
  function mapper(i, out) {
    function fn2() {
      if (i < x.length) {
        out.push(Math.imul(listedGet(/** @type {number[]} */ (x), i), 2));
        mapper((i + 1) | 0, out);
      }
    }
    nestBlockVoid(fn2);
  }
  /** @type {number[]} */
  const out2 = [];
  mapper(0, out2);
  console.log(`selfRecursionNested = ${show(out2)}`);
}

/** @param {readonly number[]} x */
function mutualRecursion(x) {
  /**
   * @param {number} i
   * @param {number[]} out
   */
  function walker(i, out) {
    if (i < x.length) {
      putter(i, out);
    }
  }
  /**
   * @param {number} i2
   * @param {number[]} out2
   */
  function putter(i2, out2) {
    out2.push(Math.imul(listedGet(/** @type {number[]} */ (x), i2), 2));
    walker((i2 + 1) | 0, out2);
  }
  /** @type {number[]} */
  const out3 = [];
  walker(0, out3);
  console.log(`mutualRecursion = ${show(out3)}`);
}

/**
 * @param {number} n
 * @returns {number}
 */
function sumTallies(n) {
  /**
   * @param {Tally} a
   * @param {Tally} b
   * @param {Tally} c
   * @returns {Tally}
   */
  function add(a, b, c) {
    return new Tally((((a.n + b.n) | 0) + c.n) | 0);
  }
  /**
   * @param {Tally} a2
   * @param {number} k
   * @param {Tally} b2
   * @returns {Tally}
   */
  function scale(a2, k, b2) {
    return new Tally(Math.imul((a2.n + b2.n) | 0, k));
  }
  return add(new Tally(n), scale(new Tally(n), 2, new Tally(n)), new Tally(n)).n;
}

/**
 * @template T
 * @param {T} a
 * @param {T} b
 * @param {T} c
 * @param {number} i
 * @returns {T}
 */
function pickOf(a, b, c, i) {
  /**
   * @param {T} x
   * @param {T} y
   * @param {T} z
   * @returns {T}
   */
  function pick(x, y, z) {
    if (i === 0) {
      return x;
    } else if (i === 1) {
      return y;
    } else {
      return z;
    }
  }
  return pick(a, b, c);
}

/**
 * @param {number} n
 * @returns {string}
 */
function kinds(n) {
  /** @type {string[]} */
  const out = [];
  /**
   * @param {bigint} a
   * @param {boolean} b
   * @param {number | null} c
   * @returns {string}
   */
  function describe(a, b, c) {
    return `${a.toString()} ${b} ${c == null ? -1 : c}`;
  }
  /**
   * @param {string} s
   * @param {number} i
   * @param {number} d
   * @returns {number}
   */
  function weigh(s, i, d) {
    return i * d + stringCountBetween(s, 0, s.length);
  }
  /**
   * @param {string} a2
   * @param {string} b2
   * @param {string} c2
   * @returns {boolean}
   */
  function joinsTo(a2, b2, c2) {
    return a2 + b2 === c2;
  }
  /**
   * @param {string} a3
   * @param {number} b3
   * @param {number} c3
   */
  function note(a3, b3, c3) {
    out.push(`${a3}${b3}:${float64ToString(c3)}`);
  }
  /**
   * @param {string} a4
   * @param {number} k
   */
  function noteTwo(a4, k) {
    out.push(`${a4}${k}`);
  }
  note("w", n, weigh("ab", n, 0.5));
  noteTwo("k", n);
  return `${describe(1234567890123n, n > 1, null)} ${joinsTo("a", "b", "ab")} ${listedJoin(out, " ", (x) => x)}`;
}

/**
 * @param {Hub<number>} hub
 * @returns {number[]}
 */
function gatherHandlers(hub) {
  /** @type {number[]} */
  const items = [];
  {
    let i = 0;
    while (i < 3) {
      const i2 = i;
      /** @param {number} item */
      function fn(item) {
        items.push((item + i2) | 0);
      }
      hub.onAction(fn);
      i = (i + 1) | 0;
    }
  }
  return items;
}

/**
 * @callback BlockBody
 */

class Tally extends type() {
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
}

/** @template T */
class Trio extends type() {
  /** @type {T} */
  #a;
  /** @type {T} */
  #b;
  /** @type {T} */
  #c;

  /**
   * @template T
   * @param {{ a: T, b: T, c: T }} props
   * @returns {Trio<T>}
   */
  static new(props) {
    return new Trio(props.a, props.b, props.c);
  }

  /**
   * @param {T} a
   * @param {T} b
   * @param {T} c
   */
  constructor(a, b, c) {
    super();
    this.#a = a;
    this.#b = b;
    this.#c = c;
  }

  /** @returns {T} */
  get a() {
    return this.#a;
  }

  /** @returns {T} */
  get b() {
    return this.#b;
  }

  /** @returns {T} */
  get c() {
    return this.#c;
  }

  /** @returns {T} */
  last() {
    /**
     * @param {T} x
     * @param {T} y
     * @param {T} z
     * @returns {T}
     */
    function pick(x, y, z) {
      return z;
    }
    return pick(this.#a, this.#b, this.#c);
  }
}

/**
 * @template T
 * @callback Handler
 * @param {T} item
 */

/** @template T */
class Hub extends type() {
  /** @type {Handler<T>[]} */
  #handlers;

  constructor() {
    super();
    this.#handlers = [];
  }

  /** @param {Handler<T>} handler */
  onAction(handler) {
    this.#handlers.push(handler);
  }

  /** @param {T} item */
  actionPerformed(item) {
    {
      let i = 0;
      while (i < this.#handlers.length) {
        listedGet(this.#handlers, i)(item);
        i = (i + 1) | 0;
      }
    }
  }
}

constantCapture(Object.freeze([1, 2, 3]), 1);
constantCaptureNested(Object.freeze([1, 2, 3]), 1);
mutableCapture(Object.freeze([1, 2, 3]));
mutableCaptureNested(Object.freeze([1, 2, 3]));
thresh(Object.freeze([4, 5, 6]), 4);
thresh2(Object.freeze([4, 5, 6]), 4);
selfRecursion(Object.freeze([1, 2, 3]));
selfRecursionNested(Object.freeze([1, 2, 3]));
mutualRecursion(Object.freeze([1, 2, 3]));
console.log(`sumTallies = ${sumTallies(1)}`);
console.log(`pickOf = ${pickOf("a", "b", "c", 1)}`);
console.log(`kinds = ${kinds(2)}`);
console.log(`last = ${new Trio("x", "y", "z").last()}`);
/** @type {Hub<number>} */
const hub = new Hub();
/** @type {number[]} */
const items = gatherHandlers(hub);
hub.actionPerformed(1);
