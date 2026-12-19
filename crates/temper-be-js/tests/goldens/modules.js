import { type } from "@temperlang/core";
import { Ratio, ratioOf, share } from "./core.js";
import { applied, base, bump, calls, intDoubled, twice } from "./helpers.js";
import { greet } from "./helpers/deep.js";
import { describe } from "./machine.js";

/**
 * @param {number} n
 * @returns {number}
 */
export function sum(n) {
  return (((twice(n) + base) | 0) + base2) | 0;
}

/**
 * @param {number} n
 * @returns {number}
 */
export function ruled(n) {
  /**
   * @param {number} x
   * @returns {number}
   */
  function rule(x) {
    return (x + 3) | 0;
  }
  return applied(rule, n);
}

/**
 * @param {Applies} a
 * @returns {string}
 */
export function viaApplies(a) {
  return a.apply((x) => `${x}1`);
}

/**
 * @param {Steps} a
 * @returns {string}
 */
export function viaSteps(a) {
  return a.apply((x) => `${x}2`);
}

/**
 * @template T
 * @param {On<T>} a
 * @param {T} f
 * @returns {string}
 */
export function viaOn(a, f) {
  return a.apply(f);
}

/**
 * @param {Again} a
 * @returns {string}
 */
export function viaAgain(a) {
  return a.apply((x) => `${x}3`);
}

/**
 * @param {Plainly} a
 * @returns {string}
 */
export function viaPlainly(a) {
  return a.apply((x) => `${x}4`);
}

class Engine extends type() {
  /** @type {string} */
  #name;

  /** @param {string} name */
  constructor(name) {
    super();
    this.#name = name;
  }

  /** @returns {string} */
  get name() {
    return this.#name;
  }
}

export class Applies extends type() {
  /** @type {(f: (arg0: string) => string) => string} */
  apply = /** @type {any} */ (undefined);
}

/** @template T */
export class On extends type() {
  /** @type {(f: T) => string} */
  apply = /** @type {any} */ (undefined);
}

export class Again extends type(On) {
  /** @type {(f: (arg0: string) => string) => string} */
  apply = /** @type {any} */ (undefined);
}

export class Plainly extends type(On) {
  /** @type {(f: (arg0: string) => string) => string} */
  apply = /** @type {any} */ (undefined);
}

export class Steps extends type() {
  /** @type {(f: (arg0: string) => string) => string} */
  apply = /** @type {any} */ (undefined);
}

export class Both extends type(Steps, On) {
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

  /**
   * @param {(arg0: string) => string} f
   * @returns {string}
   */
  apply(f) {
    return f(this.#s);
  }
}

const calls2 = calls;
const base2 = 1;
console.log(greet("modules"));
console.log(`sum ${sum(3)}`);
console.log(`share ${share(7, 2)} ${intDoubled(21)}`);
console.log(`${new Engine("own").name}, ${describe()}`);
bump();
bump();
console.log(`calls ${calls2}`);
console.log(`calls now ${bump()}`);
console.log(`ruled ${ruled(4)}`);
const half = new Ratio(1, 2);
const t$1 = half.eq(new Ratio(2, 4));
/** @type {boolean} */
let t$0;
{
  const left = ratioOf(3, 6);
  t$0 = left == null ? false : left.eq(half);
}
/** @type {boolean} */
let t$2;
{
  const left2 = half;
  const right = ratioOf(1, 0);
  t$2 = right == null ? false : left2.eq(right);
}
console.log(`${t$1} ${t$0} ${!t$2}`);
/** @type {(arg0: string) => string} */
const tripled = (x) => `${x}t`;
const paired = new Both("a");
const added = paired.apply((x) => `${x}5`);
console.log(`paired ${viaSteps(paired)} ${viaOn(paired, tripled)} ${paired.apply(tripled)} ${added}`);
