import { type } from "@temperlang/core";

class Bar extends /* @__PURE__ */ type() {
  /** @type {Foo | null} */
  #x;

  /** @param {Foo | null} x */
  constructor(x) {
    super();
    this.#x = x;
  }

  /** @returns {Foo | null} */
  get x() {
    return this.#x;
  }
}

class Foo extends /* @__PURE__ */ type() {
  /** @type {Bar | null} */
  #x;

  /** @param {Bar | null} x */
  constructor(x) {
    super();
    this.#x = x;
  }

  /** @returns {Bar | null} */
  get x() {
    return this.#x;
  }
}

const emptyFoo = /* @__PURE__ */ new Foo(null);
const emptyBar = /* @__PURE__ */ new Bar(null);
const nonEmptyFoo = /* @__PURE__ */ new Foo(emptyBar);
const nonEmptyBar = /* @__PURE__ */ new Bar(emptyFoo);
const stuffedBar = /* @__PURE__ */ new Bar(nonEmptyFoo);
console.log(`emptyFoo.x has Foo -> ${emptyFoo.x != null}`);
console.log(`nonEmptyFoo.x has Foo -> ${nonEmptyFoo.x != null}`);
