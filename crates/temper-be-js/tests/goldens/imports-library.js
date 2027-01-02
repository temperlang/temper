import { listedGet, type } from "@temperlang/core";
import { sum } from "modules";
import { Ratio, ratioOf } from "modules/core";
import { Tank, applied, base, filled, ruleOf, twice } from "modules/helpers";
import { Spot } from "modules/state";
import { Builtins, Checked, lambda, native } from "renamed";

/**
 * @param {number} n
 * @returns {number}
 */
export function both(n) {
  return (((sum(n) + twice(n)) | 0) + base) | 0;
}

/**
 * @param {import("modules/helpers").Rule} rule
 * @returns {number}
 */
export function viaRule(rule) {
  return applied(rule, 1);
}

class Barrel extends type(Tank) {
  /** @type {string} */
  #name;
  /** @type {number} */
  #size;
  /** @type {number} */
  #level;

  /**
   * @param {{ name: string, size: number, level: number }} props
   * @returns {Barrel}
   */
  static new(props) {
    return new Barrel(props.name, props.size, props.level);
  }

  /**
   * @param {string} name
   * @param {number} size
   * @param {number} level
   */
  constructor(name, size, level) {
    super();
    this.#name = name;
    this.#size = size;
    this.#level = level;
  }

  /** @returns {string} */
  get name() {
    return this.#name;
  }

  /** @returns {number} */
  get size() {
    return this.#size;
  }

  /** @returns {number} */
  get level() {
    return this.#level;
  }

  /** @param {number} value */
  set level(value) {
    this.#level = value;
  }

  /** @returns {number} */
  drain() {
    this.#level = (this.#level - 1) | 0;
    return this.#level;
  }
}

class Drum extends type(Tank) {
  /** @type {number} */
  #held;

  constructor() {
    super();
    this.#held = 0;
  }

  /** @returns {string} */
  get name() {
    return "d";
  }

  /** @returns {number} */
  get size() {
    return 5;
  }

  /** @returns {number} */
  get level() {
    return this.#held;
  }

  /** @param {number} newLevel */
  set level(newLevel) {
    this.#held = newLevel;
  }

  /** @returns {number} */
  drain() {
    return 0;
  }
}

console.log(`both ${both(2)}`);
const third = new Ratio(1, 3);
/** @type {boolean} */
let t$0;
{
  const left = ratioOf(2, 6);
  t$0 = left == null ? false : left.eq(third);
}
/** @type {boolean} */
let t$1;
{
  const left2 = ratioOf(1, 0);
  t$1 = left2 == null ? false : left2.eq(third);
}
console.log(`ratio ${third.eq(new Ratio(3, 9))} ${t$0} ${t$1}`);
const ruledBy = viaRule((x) => Math.imul(x, 5));
console.log(`viaRule ${ruledBy}`);
const added = ruleOf(2);
/** @type {readonly import("modules/helpers").Rule[]} */
const rules = Object.freeze([added, ruleOf(3)]);
console.log(`ruleOf ${added(1)} ${applied(listedGet(/** @type {import("modules/helpers").Rule[]} */ (rules), 1), 1)}`);
console.log(`filled ${filled(/** @type {Tank} */ (/** @type {unknown} */ (new Barrel("b", 8, 0))))} ${filled(/** @type {Tank} */ (/** @type {unknown} */ (new Drum())))}`);
const checked = new Checked(lambda(native));
console.log(`renamed ${checked.delete_()} ${checked.local} ${checked.end}`);
const b = new Builtins(4);
console.log(`builtins ${b.hash} ${b.get(1)} ${b.set(3)} ${b.map(5)} ${b.format()} ${b.int} ${b.later()}`);
console.log(b.print());
/** @type {Spot} */
let t$2;
{
  const spread = new Spot(3, 4);
  t$2 = new Spot(9, spread.y);
}
const far = t$2;
console.log(`spot far ${far.x} ${far.y}`);
