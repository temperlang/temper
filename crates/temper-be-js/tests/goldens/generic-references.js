import {
  float64ToString,
  listedGet,
  listedJoin,
  listedMap,
  pairConstructor,
  type,
} from "@temperlang/core";

/**
 * @template T
 * @param {T} x
 * @returns {T}
 */
export function identity(x) {
  return x;
}

/**
 * @template T
 * @param {T | null} x
 * @returns {boolean}
 */
export function isPresent(x) {
  return x != null;
}

/**
 * @template A
 * @template B
 * @param {A} a
 * @param {B} b
 * @returns {import("@temperlang/core/pair.js").Pair<A, B>}
 */
function pairOf(a, b) {
  return pairConstructor(a, b);
}

/**
 * @template T
 * @param {T} x
 * @returns {readonly T[]}
 */
export function single(x) {
  return Object.freeze([x]);
}

/**
 * @template T
 * @returns {readonly T[]}
 */
export function nothing() {
  return Object.freeze([]);
}

/**
 * @param {IntOp} f
 * @param {number} x
 * @returns {number}
 */
function apply(f, x) {
  return f(x);
}

/**
 * @template T
 * @param {(arg0: T) => T} f
 * @param {T} x
 * @returns {T}
 */
function twice(f, x) {
  return f(f(x));
}

/**
 * @template T
 * @returns {(arg0: T) => T}
 */
function sameOf() {
  return (item) => identity(item);
}

/**
 * @template T
 * @param {readonly T[]} xs
 * @returns {readonly T[]}
 */
function keepAll(xs) {
  /**
   * @param {T} item
   * @returns {T}
   */
  function f(item) {
    return identity(item);
  }
  return listedMap(/** @type {T[]} */ (xs), f);
}

/**
 * @param {((arg0: number) => number) | null} f
 * @param {number} x
 * @returns {number}
 */
function orLess(f, x) {
  if (f != null) {
    return f(x);
  } else {
    return -1;
  }
}

/**
 * @template T
 * @callback Same
 * @param {T} x
 * @returns {T}
 */

/**
 * @callback IntOp
 * @param {number} x
 * @returns {number}
 */

/** @template T */
class Box extends type() {
  /** @type {T} */
  #value;

  /** @param {T} value */
  constructor(value) {
    super();
    this.#value = value;
  }

  /** @returns {T} */
  get value() {
    return this.#value;
  }

  /**
   * @template U
   * @param {U} other
   * @returns {import("@temperlang/core/pair.js").Pair<T, U>}
   */
  pairWith(other) {
    return pairConstructor(this.#value, other);
  }

  /**
   * @template R
   * @param {(arg0: T) => R} f
   * @returns {Box<R>}
   */
  mapped(f) {
    return new Box(f(this.#value));
  }

  /** @returns {(arg0: T) => T} */
  selfMapper() {
    return (item) => identity(item);
  }

  /**
   * @template U
   * @returns {(arg0: U) => import("@temperlang/core/pair.js").Pair<T, U>}
   */
  pairer() {
    return (item) => this.pairWith(item);
  }
}

class Boxes extends type() {
  /**
   * @template U
   * @param {U} x
   * @returns {Box<U>}
   */
  static wrap(x) {
    return new Box(x);
  }
}

class Holder extends type() {
  /** @type {IntOp} */
  #op;
  /** @type {Same<string>} */
  #same;

  /**
   * @param {{ op: IntOp, same: Same<string> }} props
   * @returns {Holder}
   */
  static new(props) {
    return new Holder(props.op, props.same);
  }

  /**
   * @param {IntOp} op
   * @param {Same<string>} same
   */
  constructor(op, same) {
    super();
    this.#op = op;
    this.#same = same;
  }

  /** @returns {IntOp} */
  get op() {
    return this.#op;
  }

  /** @returns {Same<string>} */
  get same() {
    return this.#same;
  }
}

/** @template T */
class Twin extends type() {
  /** @type {(arg0: T) => T} */
  #f;

  /** @param {(arg0: T) => T} f */
  constructor(f) {
    super();
    this.#f = f;
  }

  /** @returns {(arg0: T) => T} */
  get f() {
    return this.#f;
  }
}

/** @type {(arg0: string) => string} */
const m = (item) => identity(item);
/** @type {IntOp} */
const op = (x) => identity(x);
/** @type {(arg0: number) => boolean} */
const present = (item) => isPresent(item);
/** @type {(arg0: string, arg1: number) => import("@temperlang/core/pair.js").Pair<string, number>} */
const pairs2 = (key, value) => pairOf(key, value);
/** @type {(arg0: number) => readonly number[]} */
const one = (item) => single(item);
/** @type {() => readonly string[]} */
const none = () => nothing();
/** @type {(arg0: number) => number} */
const explicit = (item) => identity(item);
/** @type {((arg0: number) => number) | null} */
const maybe = (item) => identity(item);
console.log(`lets ${m("a")} ${op(1)} ${present(2)} ${pairs2("k", 3).key} ${listedGet(/** @type {number[]} */ (one(4)), 0)} ${none().length} ${explicit(5)} ${orLess(maybe, 6)}`);
const holder = new Holder(((x) => identity(x)), ((x) => identity(x)));
/** @type {readonly IntOp[]} */
const ops = Object.freeze([((x) => identity(x)), op]);
console.log(`places ${apply((x) => identity(x), 7)} ${holder.op(8)} ${holder.same("h")} ${listedGet(/** @type {IntOp[]} */ (ops), 0)(9)} ${sameOf()(10)} ${twice((item) => identity(item), 11)}`);
/** @type {(arg0: number) => number} */
const ofInt = sameOf();
/** @type {(arg0: number) => number} */
const boxed = new Box(4).selfMapper();
/** @type {Twin<number>} */
const twin = new Twin(ofInt);
/** @type {(arg0: number) => number} */
const fromField = twin.f;
console.log(`instantiated ${ofInt(13)} ${boxed(14)} ${twin.f(15)} ${fromField(16)} ${twice(sameOf(), 17)} ${float64ToString(new Box(2.5).selfMapper()(1.5))}`);
/** @type {readonly number[]} */
const ns = Object.freeze([1, 2, 3]);
/** @type {readonly number[]} */
const same = listedMap(/** @type {number[]} */ (ns), (item) => identity(item));
/** @type {readonly string[]} */
const kept = keepAll(Object.freeze(["x", "y"]));
/** @type {readonly Box<number>[]} */
const wrapped = listedMap(/** @type {number[]} */ (ns), (item) => Boxes.wrap(item));
console.log(`generic calls ${listedJoin(/** @type {number[]} */ (same), ",", (n) => n.toString())} ${listedJoin(/** @type {string[]} */ (kept), ",", (s) => s)} ${listedGet(/** @type {Box<number>[]} */ (wrapped), 2).value}`);
/** @type {Same<string>} */
const s = (x) => identity(x);
/** @type {(arg0: string) => string} */
const back = s;
/** @type {Same<number>} */
const direct = (arg0) => identity(arg0);
/** @type {Same<boolean>} */
const inferred = (arg0) => identity(arg0);
console.log(`converted ${back("b")} ${direct(12)} ${inferred(true)}`);
/** @type {(arg0: number) => Box<number>} */
const wrap = (item) => Boxes.wrap(item);
/** @type {Box<string>} */
const box = new Box("v");
/** @type {(arg0: number) => import("@temperlang/core/pair.js").Pair<string, number>} */
let t$0;
{
  /** @type {Box<string>} */
  const receiver = box;
  t$0 = (item) => receiver.pairWith(item);
}
/** @type {(arg0: number) => import("@temperlang/core/pair.js").Pair<string, number>} */
const pairs = t$0;
/** @type {(arg0: boolean) => import("@temperlang/core/pair.js").Pair<string, boolean>} */
const pairer = box.pairer();
console.log(`methods ${wrap(13).value} ${Boxes.wrap(14).value} ${pairs(15).key}${pairs(15).value} ${box.pairWith(16).value} ${box.mapped((item) => identity(item)).value} ${box.selfMapper()("w")} ${pairer(true).value}`);
