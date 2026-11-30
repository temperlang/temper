import * as _connected from "./_connected.js";
import {
  listedGet,
  namedErrors,
  requireInstanceOf,
  type,
} from "@temperlang/core";
import { CountError, parseCount } from "count-errors";

/**
 * @param {number} n
 * @returns {number}
 * @throws {Oops}
 */
export function hostFails(n) {
  return _connected.hostFails(n);
}

/**
 * @param {() => number} f
 * @returns {number}
 */
export function specific(f) {
  try {
    return f();
  } catch (e$) {
    if (!(e$ instanceof Oops)) throw e$;
    return -1;
  }
}

/** @returns {Promise<number>} */
export function hostBroken() {
  return _connected.hostBroken();
}

/**
 * @param {number} n
 * @returns {number}
 * @throws {Oops}
 */
export function checked(n) {
  if (n < 0) {
    throw new Oops();
  }
  return n;
}

export class OopsError extends Error {}

namedErrors(OopsError);

export class Oops extends OopsError {
  /** @returns {string} */
  get message() {
    return "oops";
  }
}

export class Shape extends type() {}

export class Square extends type(Shape) {
  /** @type {number} */
  #side;

  /** @param {number} side */
  constructor(side) {
    super();
    this.#side = side;
  }

  /** @returns {number} */
  get side() {
    return this.#side;
  }
}

export class Circle extends type(Shape) {}

console.log("before");
/** @type {readonly Shape[]} */
export const shapes = Object.freeze([new Square(2), new Circle()]);
/** @type {number} */
export let total;
try {
  const side = requireInstanceOf(listedGet(/** @type {Shape[]} */ (shapes), 1), Square).side;
  total = (parseCount("two") + checked(side)) | 0;
} catch (e) {
  if (!(e instanceof CountError || e instanceof OopsError)) throw e;
  console.log(`caught ${e.message}`);
  total = -1;
}
console.log(`after ${total}`);
