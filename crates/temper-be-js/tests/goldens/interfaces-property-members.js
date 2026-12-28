import { cmpString, listedGet, pairConstructor, type } from "@temperlang/core";

/**
 * @template {I} IT
 * @param {IT} a
 * @param {IT} b
 * @returns {IT}
 */
function leastX(a, b) {
  if (cmpString(a.x, b.x) < 0) {
    return a;
  } else {
    return b;
  }
}

export class I extends /* @__PURE__ */ type() {
  /** @type {string} */
  x = /** @type {any} */ (undefined);
}

export class J extends /* @__PURE__ */ type(I) {
  /** @type {string} */
  x = /** @type {any} */ (undefined);
}

class C extends /* @__PURE__ */ type(J) {
  /** @type {string} */
  #x;

  /** @param {string} x */
  constructor(x) {
    super();
    this.#x = x;
  }

  /** @returns {string} */
  get x() {
    return this.#x;
  }

  /** @param {string} value */
  set x(value) {
    this.#x = value;
  }
}

/** @template {I} T */
class D extends /* @__PURE__ */ type() {
  /** @type {T} */
  #thing;

  /** @param {T} thing */
  constructor(thing) {
    super();
    this.#thing = thing;
  }

  /** @returns {T} */
  get thing() {
    return this.#thing;
  }
}

/** @template {I} T */
export class SI extends /* @__PURE__ */ type() {
  /** @type {T} */
  thing = /** @type {any} */ (undefined);
}

/** @template {I} T */
class SSub extends /* @__PURE__ */ type(SI) {
  /** @type {T} */
  #thing;

  /** @param {T} thing */
  constructor(thing) {
    super();
    this.#thing = thing;
  }

  /** @returns {T} */
  get thing() {
    return this.#thing;
  }
}

/** @template T */
class Holder extends /* @__PURE__ */ type() {
  /** @type {T} */
  held = /** @type {any} */ (undefined);

  /**
   * @param {T} other
   * @returns {readonly T[]}
   */
  heldAnd(other) {
    return Object.freeze([this.held, other]);
  }
}

/**
 * @template L
 * @template T
 */
class Labeled extends /* @__PURE__ */ type(Holder) {
  /** @type {(l: L) => string} */
  label = /** @type {any} */ (undefined);
  /** @type {T} */
  held = /** @type {any} */ (undefined);
  /** @type {(other: T) => readonly T[]} */
  heldAnd = /** @type {any} */ (undefined);
}

class LabeledSub extends /* @__PURE__ */ type(Labeled) {
  /** @type {C} */
  #held;

  /** @param {C} held */
  constructor(held) {
    super();
    this.#held = held;
  }

  /** @returns {C} */
  get held() {
    return this.#held;
  }

  /**
   * @param {string} l
   * @returns {string}
   */
  label(l) {
    return `${l}: ${this.#held.x}`;
  }
}

class High extends /* @__PURE__ */ type() {
  /** @type {() => string} */
  toString = /** @type {any} */ (undefined);
  /** @type {(other: High) => boolean} */
  eq = /** @type {any} */ (undefined);
}

class Low1 extends /* @__PURE__ */ type(High) {
  /** @type {number} */
  #i;

  /** @param {number} i */
  constructor(i) {
    super();
    this.#i = i;
  }

  /** @returns {number} */
  get i() {
    return this.#i;
  }

  /** @returns {string} */
  toString() {
    return `Low1(${this.#i})`;
  }

  /**
   * @param {High} other
   * @returns {boolean}
   */
  eq(other) {
    if (other instanceof Low1) {
      return this.#i === /** @type {Low1} */ (/** @type {unknown} */ (other)).#i;
    } else {
      return false;
    }
  }
}

class Mid extends /* @__PURE__ */ type(High) {
  /** @type {() => string} */
  toString = /** @type {any} */ (undefined);
  /** @type {(other: High) => boolean} */
  eq = /** @type {any} */ (undefined);
}

class Low2 extends /* @__PURE__ */ type(Mid) {
  /** @type {string} */
  #s;

  /** @param {string} s */
  constructor(s) {
    super();
    this.#s = s;
  }

  /** @returns {string} */
  get s() {
    return this.#s;
  }

  /** @returns {string} */
  toString() {
    return `Low2(${this.#s})`;
  }

  /**
   * @param {High} other
   * @returns {boolean}
   */
  eq(other) {
    if (other instanceof Low2) {
      return this.#s === /** @type {Low2} */ (/** @type {unknown} */ (other)).#s;
    } else {
      return false;
    }
  }
}

class Low3 extends /* @__PURE__ */ type(Mid) {
  /** @returns {string} */
  toString() {
    return "Low3";
  }

  /**
   * @param {High} other
   * @returns {boolean}
   */
  eq(other) {
    return other instanceof Low3;
  }
}

const a = /* @__PURE__ */ new C("foo");
const b = /* @__PURE__ */ new C("bar");
console.log(`leastX of ${a.x} and ${b.x} is ${leastX(a, b).x}.`);
const i = a;
console.log(`As an I, a.x is ${i.x}.`);
/** @type {D<I>} */
const di = /* @__PURE__ */ new D(a);
/** @type {D<J>} */
const dj = /* @__PURE__ */ new D(a);
console.log(`Generically, x is ${di.thing.x}.`);
console.log(`Genericallier, x is still ${dj.thing.x}.`);
/** @type {SI<C>} */
const si = /* @__PURE__ */ new SSub(a);
console.log(`Sealed thing is ${si.thing.x}.`);
/** @type {Labeled<string, C>} */
const labeled = /** @type {Labeled<string, C>} */ (/** @type {unknown} */ (/* @__PURE__ */ new LabeledSub(a)));
/** @type {readonly C[]} */
const heldAnd = labeled.heldAnd(b);
console.log(`Labeled thing is ${labeled.label("first")}.`);
console.log(`Held are ${labeled.held.x} and ${listedGet(/** @type {C[]} */ (heldAnd), 1).x}.`);
const high1 = /* @__PURE__ */ new Low1(11);
const high1b = /* @__PURE__ */ new Low1(12);
const high1c = /* @__PURE__ */ new Low1(12);
const high2 = /* @__PURE__ */ new Low2("two");
const high2b = /* @__PURE__ */ new Low2("to be");
const high2c = /* @__PURE__ */ new Low2("to be");
const high3 = /* @__PURE__ */ new Low3();
const high3b = /* @__PURE__ */ new Low3();
/** @type {readonly import("@temperlang/core/pair.js").Pair<High, High>[]} */
const pairs = /* @__PURE__ */ Object.freeze([/* @__PURE__ */ pairConstructor(high1, high1b), /* @__PURE__ */ pairConstructor(high1b, high1c), /* @__PURE__ */ pairConstructor(high1, high2), /* @__PURE__ */ pairConstructor(high2, high2b), /* @__PURE__ */ pairConstructor(high2b, high2c), /* @__PURE__ */ pairConstructor(high1, high3), /* @__PURE__ */ pairConstructor(high3, high3b)]);
const length = pairs.length;
let i2 = 0;
while (i2 < length) {
  /** @type {import("@temperlang/core/pair.js").Pair<High, High>} */
  const pair = listedGet(/** @type {import("@temperlang/core/pair.js").Pair<High, High>[]} */ (pairs), i2);
  i2 = (i2 + 1) | 0;
  console.log(`${pair.key.toString()} == ${pair.value.toString()}: ${pair.key.eq(pair.value)}`);
}
