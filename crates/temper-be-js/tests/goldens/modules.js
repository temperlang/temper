import { type } from "@temperlang/core";
import { Ratio, ratioOf, share } from "./core.js";
import {
  applied,
  base,
  bump,
  calls,
  combined,
  intDoubled,
  twice,
} from "./helpers.js";
import { greet } from "./helpers/deep.js";
import { describe } from "./machine.js";
import { Both, Spot, Tag } from "./state.js";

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
 * @param {number} k
 * @returns {string}
 */
export function joined(k) {
  /**
   * @param {string} a
   * @param {number} n
   * @param {string} b
   * @returns {string}
   */
  function join(a, n, b) {
    return `${a}${(n + k) | 0}${b}`;
  }
  return `${join("(", 0, ")")} ${combined(join, k)}`;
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
/** @type {boolean} */
let t$0;
{
  const left = ratioOf(3, 6);
  t$0 = left == null ? false : left.eq(half);
}
/** @type {boolean} */
let t$1;
{
  const left2 = half;
  const right = ratioOf(1, 0);
  t$1 = right == null ? false : left2.eq(right);
}
console.log(`${half.eq(new Ratio(2, 4))} ${t$0} ${!t$1}`);
/** @type {Spot} */
let t$2;
{
  const spread = new Spot(1, 2);
  t$2 = new Spot(spread.x, 5);
}
const moved = t$2;
/** @type {Tag} */
let t$3;
{
  const spread2 = new Tag("t");
  t$3 = new Tag(spread2.name, 3);
}
const tag = t$3;
/** @type {Both<string | null>} */
let t$4;
{
  /** @type {Both<string | null>} */
  const spread3 = new Both(null, "b");
  t$4 = new Both(spread3.first, "c");
}
/** @type {Both<string | null>} */
const both = t$4;
const names = `${tag.name ?? "-"} ${both.first ?? "-"} ${both.second ?? "-"}`;
console.log(`spot ${moved.x} ${moved.y} ${names} ${tag.with_(1)}`);
console.log(`joined ${joined(2)}`);
