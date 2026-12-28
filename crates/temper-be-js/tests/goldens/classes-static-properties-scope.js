import { type } from "@temperlang/core";

/** @returns {string} */
function readSimpleValue() {
  return Simple.value;
}

/** @returns {string} */
function readSimpleOther() {
  return Simple.other;
}

class Simple extends /* @__PURE__ */ type() {
  /** @returns {string} */
  static get value() {
    return Simple$value;
  }

  /** @returns {string} */
  static get other() {
    return Simple$other;
  }
}

/** @type {string} */
const Simple$value = "foo";
/** @type {string} */
const Simple$other = "bar";
console.log(`Simple.value is ${readSimpleValue()}`);
console.log(`Simple.other is ${readSimpleOther()}`);
