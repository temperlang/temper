import { listedGet } from "@temperlang/core";

/** @returns {number} */
function helper() {
  return 1;
}

/** @returns {number} */
function shadowed() {
  let t = 0;
  {
    const helper2 = 5;
    t = (t + helper2) | 0;
  }
  return (t + helper()) | 0;
}

/** @returns {string} */
function redeclared() {
  let s = "";
  {
    const x = 1;
    s = `${s}${(x + 1) | 0}`;
  }
  {
    const x = "a";
    s = `${s}${x}b`;
  }
  return s;
}

/**
 * @param {number} n
 * @returns {number}
 */
function scoped(n) {
  let t = 0;
  {
    const doubled = Math.imul(n, 2);
    t = (t + doubled) | 0;
  }
  let i = 0;
  while (i < n) {
    t = (t + i) | 0;
    i = (i + 1) | 0;
  }
  t = (t + 1) | 0;
  return t;
}

/** @returns {readonly number[]} */
function counts() {
  return Object.freeze([1, 2, 3]);
}

/** @returns {number} */
function held() {
  let t = 0;
  {
    /** @type {readonly number[]} */
    const list = counts();
    const length = list.length;
    let i = 0;
    while (i < length) {
      const c = listedGet(/** @type {number[]} */ (list), i);
      i = (i + 1) | 0;
      t = (t + c) | 0;
    }
  }
  /** @type {number[]} */
  const b = [];
  while (b.length < 3) {
    t = (t + 1) | 0;
    b.push(t);
  }
  {
    /** @type {readonly number[]} */
    const list = counts();
    const length = list.length;
    let i = 0;
    outer: while (i < length) {
      const c = listedGet(/** @type {number[]} */ (list), i);
      i = (i + 1) | 0;
      /** @type {readonly number[]} */
      const list2 = counts();
      const length2 = list2.length;
      let i2 = 0;
      while (i2 < length2) {
        const d = listedGet(/** @type {number[]} */ (list2), i2);
        i2 = (i2 + 1) | 0;
        if (d > c) {
          continue outer;
        }
        if (c === 3) {
          break outer;
        }
        t = (t + d) | 0;
      }
    }
  }
  return t;
}

/**
 * @param {number} n
 * @returns {number}
 */
function chain(n) {
  /** @type {number} */
  let d;
  if (n === 0) {
    d = 10;
  } else if (n === 1) {
    d = 11;
  } else {
    d = 12;
  }
  return (d + n) | 0;
}

/**
 * @param {number} n
 * @returns {number}
 */
function again(n) {
  /** @type {number} */
  let d;
  if (n > 0) {
    d = n;
  } else {
    d = -n | 0;
  }
  d = (d + 1) | 0;
  return d;
}

/**
 * @param {number} n
 * @returns {number}
 */
function partial(n) {
  let total = 0;
  /** @type {number} */
  let d;
  if (n > 0) {
    d = n;
    total = (total + d) | 0;
  } else {
    console.log("none");
  }
  return total;
}

/**
 * @param {number} n
 * @returns {number}
 */
function unset(n) {
  /** @type {number} */
  let d;
  if (n > 0) {
    d = Math.imul(n, 2);
  } else {
    console.log("unset");
  }
  return n;
}

console.log(`shadowed ${shadowed()}`);
console.log(`redeclared ${redeclared()}`);
console.log(`scoped ${scoped(3)}`);
console.log(`held ${held()}`);
console.log(`chain ${chain(0)} ${chain(1)} ${chain(2)}`);
console.log(`again ${again(2)} ${again(-3)}`);
console.log(`partial ${partial(2)} ${partial(0)}`);
console.log(`unset ${unset(3)} ${unset(0)}`);
