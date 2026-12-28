import { listedGet, requireInstanceOf, type } from "@temperlang/core";

/** @param {AlphaInterface} instance */
function checkB(instance) {
  /** @type {string} */
  let t$0;
  try {
    requireInstanceOf(instance, BravoClass);
    t$0 = "yep";
  } catch {
    t$0 = "nope";
  }
  console.log(t$0);
}

/** @param {AlphaInterface} instance */
function checkIfB(instance) {
  console.log(instance instanceof BravoClass ? "yep" : "nope");
}

class AlphaInterface extends /* @__PURE__ */ type() {}

class BravoClass extends /* @__PURE__ */ type(AlphaInterface) {}

class CharlieClass extends /* @__PURE__ */ type(AlphaInterface) {}

checkB(new BravoClass());
checkB(new CharlieClass());
/** @type {readonly AlphaInterface[]} */
const items = /* @__PURE__ */ Object.freeze([/* @__PURE__ */ new BravoClass(), /* @__PURE__ */ new CharlieClass()]);
checkB(listedGet(/** @type {AlphaInterface[]} */ (items), 0));
checkB(listedGet(/** @type {AlphaInterface[]} */ (items), 1));
checkIfB(listedGet(/** @type {AlphaInterface[]} */ (items), 0));
checkIfB(listedGet(/** @type {AlphaInterface[]} */ (items), 1));
