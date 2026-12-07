import { summary } from "./mine.js";

/**
 * @param {number} console_
 * @returns {number}
 */
function bump(console_) {
  return (console_ + 1) | 0;
}

/** @returns {number} */
function drops() {
  let n = 0;
  /** @returns {number} */
  function counted() {
    n = (n + 1) | 0;
    return n;
  }
  counted();
  (counted() + 1) | 0;
  counted() === 3;
  Object.freeze([counted(), 4]);
  return n;
}

console.log(summary().toString());
const s = "core's string";
console.log(s);
/** @type {readonly number[]} */
const xs = Object.freeze([1, 2]);
console.log(xs.length.toString());
console.log(bump(5).toString());
console.log(drops().toString());
