import * as _connected from "./_connected.js";
import { stringCountBetween, type } from "@temperlang/core";

/**
 * @param {number} a
 * @param {number} b
 * @param {number} c
 * @returns {number}
 */
export function sumOf3(a, b, c) {
  return (((a + b) | 0) + c) | 0;
}

/**
 * @param {number} i
 * @param {number} j
 * @param {number | null} [bonus]
 * @returns {number}
 */
export function sum(i, j, bonus) {
  bonus ??= 0;
  return (sumOf3(i, j, bonus) + 1000) | 0;
}

/**
 * @param {string | null} [string]
 * @returns {number}
 */
export function length(string) {
  string ??= null;
  if (string == null) {
    return 999;
  } else {
    return (stringCountBetween(string, 0, string.length) + 1000) | 0;
  }
}

/**
 * @param {number} i
 * @returns {number}
 */
export function twice(i) {
  return (Math.imul(i, 2) + 1000) | 0;
}

/**
 * @param {Hidden} hidden
 * @param {number} j
 * @returns {number}
 */
export function prod(hidden, j) {
  return _connected.prod(hidden, j);
}

export class Hidden extends /* @__PURE__ */ type() {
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
}

export class Hider extends /* @__PURE__ */ type() {
  /** @type {Hidden} */
  #hidden;

  /** @param {number} i */
  constructor(i) {
    super();
    this.#hidden = new Hidden(i);
  }

  /**
   * @param {number} j
   * @returns {number}
   */
  plus(j) {
    return sum(this.#hidden.i, j);
  }

  /**
   * @param {number} j
   * @returns {number}
   */
  times(j) {
    return prod(this.#hidden, j);
  }
}

console.log(`sum(1, 2): ${sum(1, 2)}`);
console.log(`length "" vs null vs (): ${length("")} vs ${length(null)} vs ${length()}`);
console.log(`twice(5): ${twice(5)}`);
export const isConnected = sum(1, 2) === 3;
if (isConnected) {
  console.log(`prod(new Hidden(1), 2): ${prod(new Hidden(1), 2)}`);
}
export const hider = /* @__PURE__ */ new Hider(3);
console.log(`new Hider(3).plus(4): ${hider.plus(4)}`);
if (isConnected) {
  console.log(`new Hider(3).times(4): ${hider.times(4)}`);
}
