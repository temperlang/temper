import { type } from "@temperlang/core";
import { Dot, RegexNode, oneOrMore } from "@temperlang/std/regex";

/** @returns {number} */
export function wheels() {
  return 4;
}

export class Wheel extends type() {
  /** @returns {number} */
  spokes() {
    return (wheels() + oneOrMore(/** @type {RegexNode} */ (/** @type {unknown} */ (Dot))).min) | 0;
  }
}
