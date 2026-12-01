import { panic } from "@temperlang/core";

/**
 * @param {number} n
 * @returns {number | null}
 */
function positive(n) {
  if (n <= 0) {
    return null;
  }
  return n;
}

console.log("before");
const k = positive(1) ?? 0;
if (k > 0) {
  panic();
} else {
  {
    const subject2 = positive(-1);
    if (subject2 == null) {
      panic();
    }
  }
  panic();
}
console.log("after");
