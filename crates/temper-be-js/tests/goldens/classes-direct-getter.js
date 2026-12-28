import { type } from "@temperlang/core";

class C extends /* @__PURE__ */ type() {
  /** @returns {string} */
  get place() {
    return "Hilo, HI";
  }
}

const c = /* @__PURE__ */ new C();
console.log(`Hello, ${c.place}!`);
