import { type } from "@temperlang/core";

class Simple extends /* @__PURE__ */ type() {
  /** @type {string} */
  #name;

  /** @returns {Simple} */
  static get simon() {
    return Simple$simon;
  }

  /** @returns {string} */
  static get value() {
    return Simple$value;
  }

  /** @returns {number} */
  static get other() {
    return Simple$other;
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
}

class C extends /* @__PURE__ */ type() {
  static sayHi() {
    console.log(C.compose("C", "'hi.'"));
  }

  /**
   * @param {string} subject
   * @param {string} message
   * @returns {string}
   */
  static compose(subject, message) {
    return `${subject} says ${message}`;
  }
}

class I extends /* @__PURE__ */ type() {
  static sayBye() {
    console.log("I says 'bye.'");
  }
}

/** @type {Simple} */
const Simple$simon = /* @__PURE__ */ new Simple("foo");
/** @type {string} */
const Simple$value = Simple$simon.name;
/** @type {number} */
const Simple$other = 22;
console.log(`Simple.simon.name is ${Simple.simon.name}`);
console.log(`Simple.value is ${Simple.value}`);
console.log(`Simple.other is ${Simple.other}`);
C.sayHi();
I.sayBye();
