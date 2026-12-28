import { type } from "@temperlang/core";
import { Ratio } from "./core.js";
import { State, firstId } from "./state.js";

/**
 * @param {Engine} engine
 * @returns {string}
 */
function kind(engine) {
  if (engine instanceof Diesel) {
    return `diesel ${/** @type {Diesel} */ (/** @type {unknown} */ (engine)).n}`;
  } else {
    return "other";
  }
}

/** @returns {string} */
export function garage() {
  const parts = new Ratio(1, 2);
  const state = new State(3);
  return `${kind(new Diesel((firstId + 1) | 0))} parts ${parts.d} state ${state.id}`;
}

class Engine extends /* @__PURE__ */ type() {}

class Diesel extends /* @__PURE__ */ type(Engine) {
  /** @type {number} */
  #n;

  /** @param {number} n */
  constructor(n) {
    super();
    this.#n = n;
  }

  /** @returns {number} */
  get n() {
    return this.#n;
  }
}
