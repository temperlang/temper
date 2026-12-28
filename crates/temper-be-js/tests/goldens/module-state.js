import { listedGet, type } from "@temperlang/core";

/** @returns {number} */
function bump() {
  count = (count + 1) | 0;
  total = (total + count) | 0;
  return count;
}

/** @param {number} n */
export function writeTicks(n) {
  ticks = n;
}

export function tick() {
  ticks = (ticks + 1) | 0;
}

/** @returns {number} */
function stepTwice() {
  steps = (steps + 1) | 0;
  const stepped = step();
  return (stepped + steps) | 0;
}

/** @returns {number} */
function step() {
  steps = (steps + 1) | 0;
  return steps;
}

/** @returns {string} */
export function report() {
  return `${greeting} ${bump()} of ${limit} ${total}`;
}

/** @type {Palette} */
let Palette$warm;

export class Palette extends type() {
  /** @type {string} */
  #name;

  /** @returns {Palette} */
  static get warm() {
    return Palette$warm;
  }

  /** @param {string} name */
  constructor(name) {
    super();
    this.#name = name;
  }

  /** @returns {string} */
  get name() {
    return this.#name;
  }

  /**
   * @param {string} n
   * @returns {Palette}
   */
  static named(n) {
    return new Palette(listedGet(/** @type {string[]} */ (prefixes), 0) + n);
  }
}

export const greeting = "hi";
let count = 0;
const limit = 3;
export let total = 10;
export let ticks = 0;
let local = 1;
/** @type {readonly string[]} */
const prefixes = Object.freeze(["p-"]);
Palette$warm = Palette.named("warm");
export const favorite = Palette.warm;
let steps = 0;
local = (local + limit) | 0;
console.log(report());
console.log(report());
console.log(`local ${local}`);
console.log(`${Palette.warm.name} ${favorite.name}`);
console.log(`then ${stepTwice()}`);
