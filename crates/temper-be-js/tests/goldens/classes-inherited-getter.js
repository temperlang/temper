import { type } from "@temperlang/core";

class I extends /* @__PURE__ */ type() {
  /** @returns {string} */
  get place() {
    return "Byron Bay";
  }
}

class C extends /* @__PURE__ */ type(I) {}

const c = /* @__PURE__ */ new C();
console.log(`Goodbye, gotta run, ${/** @type {I} */ (/** @type {unknown} */ (c)).place}!`);
