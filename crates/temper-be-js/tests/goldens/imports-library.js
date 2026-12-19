import { listedGet, type } from "@temperlang/core";
import {
  Again,
  Applies,
  On,
  Plainly,
  Steps,
  sum,
  viaAgain,
  viaApplies,
  viaOn,
  viaPlainly,
  viaSteps,
} from "modules";
import { Ratio, ratioOf } from "modules/core";
import { applied, base, ruleOf, twice } from "modules/helpers";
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

export class Joined extends type(Applies, On) {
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
    return `${f(this.#s)}j`;
  }
}

export class Chained extends type(Again, Applies) {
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
    return `${f(this.#s)}c`;
  }
}

export class Plain extends type(Plainly) {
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
    return `${f(this.#s)}p`;
  }
}

export class OnlySteps extends type(Steps) {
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
    return `${f(this.#s)}o`;
  }
}

console.log(`both ${both(2)}`);
const third = new Ratio(1, 3);
const t$1 = third.eq(new Ratio(3, 9));
/** @type {boolean} */
let t$0;
{
  const left = ratioOf(2, 6);
  t$0 = left == null ? false : left.eq(third);
}
/** @type {boolean} */
let t$2;
{
  const left2 = ratioOf(1, 0);
  t$2 = left2 == null ? false : left2.eq(third);
}
console.log(`ratio ${t$1} ${t$0} ${t$2}`);
const ruledBy = viaRule((x) => Math.imul(x, 5));
console.log(`viaRule ${ruledBy}`);
const added = ruleOf(2);
/** @type {readonly import("modules/helpers").Rule[]} */
const rules = Object.freeze([added, ruleOf(3)]);
console.log(`ruleOf ${added(1)} ${applied(listedGet(/** @type {import("modules/helpers").Rule[]} */ (rules), 1), 1)}`);
/** @type {(arg0: string) => string} */
const doubled = (x) => `${x}d`;
const joined = new Joined("b");
const fived = joined.apply((x) => `${x}5`);
console.log(`joined ${viaApplies(/** @type {Applies} */ (/** @type {unknown} */ (joined)))} ${viaOn(/** @type {On<(arg0: string) => string>} */ (/** @type {unknown} */ (joined)), doubled)} ${joined.apply(doubled)} ${fived}`);
const chained = new Chained("c");
console.log(`chained ${viaAgain(/** @type {Again} */ (/** @type {unknown} */ (chained)))} ${viaApplies(/** @type {Applies} */ (/** @type {unknown} */ (chained)))} ${viaOn(/** @type {On<(arg0: string) => string>} */ (/** @type {unknown} */ (chained)), doubled)} ${chained.apply(doubled)}`);
const plain = new Plain("p");
console.log(`plainly ${viaPlainly(/** @type {Plainly} */ (/** @type {unknown} */ (plain)))} ${viaOn(/** @type {On<(arg0: string) => string>} */ (/** @type {unknown} */ (plain)), doubled)} ${plain.apply(doubled)}`);
const onlySteps = new OnlySteps("o");
console.log(`steps ${viaSteps(/** @type {Steps} */ (/** @type {unknown} */ (onlySteps)))} ${onlySteps.apply(doubled)}`);
const checked = new Checked(lambda(native));
console.log(`renamed ${checked.delete_()} ${checked.local} ${checked.end}`);
const b = new Builtins(4);
console.log(`builtins ${b.hash} ${b.get(1)} ${b.set(3)} ${b.map(5)} ${b.format()} ${b.int} ${b.later()}`);
console.log(b.print());
