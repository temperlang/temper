import { type } from "@temperlang/core";

class Greeter extends /* @__PURE__ */ type() {
  /** @type {() => void} */
  greet = /** @type {any} */ (undefined);
}

class HiGreeter extends /* @__PURE__ */ type(Greeter) {
  greet() {
    console.log("Hi, virtually!");
  }
}

/** @template T */
class Wrapper extends /* @__PURE__ */ type() {
  /** @type {(item: T) => T} */
  wrap = /** @type {any} */ (undefined);
}

class Box extends /* @__PURE__ */ type() {
  /** @type {string} */
  #label;

  /** @param {string} label */
  constructor(label) {
    super();
    this.#label = label;
  }

  /** @returns {string} */
  get label() {
    return this.#label;
  }
}

class BoxWrapper extends /* @__PURE__ */ type(Wrapper) {
  /**
   * @param {Box} item
   * @returns {Box}
   */
  wrap(item) {
    item = new Box(`[${item.label}]`);
    return item;
  }
}

class IntWrapper extends /* @__PURE__ */ type(Wrapper) {
  /**
   * @param {number} item
   * @returns {number}
   */
  wrap(item) {
    return (item + 1) | 0;
  }
}

const greeter = /* @__PURE__ */ new HiGreeter();
greeter.greet();
/** @type {Wrapper<Box>} */
const boxWrapper = /* @__PURE__ */ new BoxWrapper();
/** @type {Wrapper<number>} */
const intWrapper = /* @__PURE__ */ new IntWrapper();
console.log(boxWrapper.wrap(new Box("box")).label);
console.log(intWrapper.wrap(41).toString());
