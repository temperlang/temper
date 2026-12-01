import {
  listBuilderAddAll,
  listBuilderRemoveLast,
  listBuilderSet,
  listBuilderSort,
  listBuilderSplice,
  listedFilter,
  listedJoin,
  listedMap,
  listedReduce,
  listedReduceFrom,
  listedReduceFromIndex,
} from "@temperlang/core";

/**
 * @param {readonly number[]} ls
 * @returns {string}
 */
function show(ls) {
  return listedJoin(/** @type {number[]} */ (ls), ",", (n) => n.toString());
}

/** @returns {string[]} */
function words() {
  /** @type {string[]} */
  const w = [];
  {
    let i = 0;
    while (i < 3) {
      w.push(`w${i}`);
      i = (i + 1) | 0;
    }
  }
  return w;
}

/** @type {number[]} */
const b = Object.freeze([1, 2]).slice();
listBuilderAddAll(b, /** @type {number[]} */ (b));
/** @type {number[]} */
const c = Object.freeze([1, 2]).slice();
listBuilderAddAll(c, /** @type {number[]} */ (c), 1);
/** @type {number[]} */
const d = Object.freeze([1, 2, 3]).slice();
/** @type {readonly number[]} */
const removed = listBuilderSplice(d, 1, 1, d);
console.log(`self ${show(b)} ${show(c)} ${show(d)} ${show(removed)}`);
/** @type {number[]} */
const e = Object.freeze([1, 2]).slice();
/** @type {readonly number[]} */
const kept = listedFilter(e, (n) => n > 0);
e.push(3);
console.log(`filter ${show(kept)} ${show(e)}`);
/** @type {number[]} */
const f = Object.freeze([3, 1, 2]).slice();
let peeks = 0;

/**
 * @param {number} a
 * @param {number} z
 * @returns {number}
 */
function fn2(a, z) {
  peeks = (peeks + f.length) | 0;
  return (a - z) | 0;
}

listBuilderSort(f, fn2);
console.log(`peeking ${show(f)}`);
/** @type {number[]} */
const g = Object.freeze([1, 2]).slice();

/**
 * @param {number} sum
 * @param {number} n
 * @returns {number}
 */
function fn3(sum, n) {
  if (g.length < 4) {
    g.push(9);
  }
  return (Math.imul(sum, 10) + n) | 0;
}

const grown = listedReduceFrom(/** @type {number[]} */ (g), 0, fn3);
console.log(`reduceFrom growing ${grown}`);
/** @type {string[]} */
const w = words();

/**
 * @param {string} s
 * @returns {string}
 */
function fn4(s) {
  if (w.length > 1) {
    listBuilderRemoveLast(w);
  }
  return s;
}

/** @type {readonly string[]} */
const shrunk = listedMap(/** @type {string[]} */ (w), fn4);
console.log(`map shrinking ${listedJoin(/** @type {string[]} */ (shrunk), ",", (s) => s)}`);
/** @type {string[]} */
const v = words();

/**
 * @param {string} acc
 * @param {string} s
 * @returns {string}
 */
function fn6(acc, s) {
  if (v.length > 1) {
    listBuilderRemoveLast(v);
  }
  return acc + s;
}

const all = listedReduce(v, fn6);
console.log(`reduce shrinking ${all}`);
/** @type {number[]} */
const h = Object.freeze([1, 2]).slice();

/**
 * @param {number} n
 * @returns {boolean}
 */
function fn7(n) {
  if (h.length < 4) {
    h.push(9);
  }
  return true;
}

/** @type {readonly number[]} */
const filtered = listedFilter(h, fn7);
console.log(`filter growing ${show(filtered)}`);
/** @type {number[]} */
const j = Object.freeze([1, 2]).slice();

/**
 * @param {number} n
 * @returns {string}
 */
function fn8(n) {
  if (j.length < 4) {
    j.push(9);
  }
  return n.toString();
}

const joined = listedJoin(j, ",", fn8);
console.log(`join growing ${joined}`);
/** @type {number[]} */
const k = Object.freeze([1, 2, 3]).slice();

/**
 * @param {number} n
 * @returns {number}
 */
function fn9(n) {
  if (n === 1) {
    listBuilderSet(k, 1, 7);
  }
  return n;
}

/** @type {readonly number[]} */
const seen = listedMap(/** @type {number[]} */ (k), fn9);
console.log(`map setting ${show(seen)}`);
/** @type {number[]} */
const r = Object.freeze([1, 2, 3, 4]).slice();

/**
 * @param {number} sum
 * @param {number} n
 * @returns {number}
 */
function fn10(sum, n) {
  listBuilderRemoveLast(r);
  return (Math.imul(sum, 10) + n) | 0;
}

const fromIndex = listedReduceFromIndex(/** @type {number[]} */ (r), 0, 1, fn10);
console.log(`reduceFromIndex shrinking ${fromIndex}`);
/** @type {number[]} */
const t = Object.freeze([3, 1, 2]).slice();

/**
 * @param {number} a
 * @param {number} z
 * @returns {number}
 */
function fn11(a, z) {
  listBuilderSet(t, 0, 99);
  return (a - z) | 0;
}

listBuilderSort(t, fn11);
/** @type {number[]} */
const u = Object.freeze([3, 1, 2]).slice();

/**
 * @param {number} a
 * @param {number} z
 * @returns {number}
 */
function fn12(a, z) {
  const last = listBuilderRemoveLast(u);
  u.push((last + 10) | 0);
  return (a - z) | 0;
}

listBuilderSort(u, fn12);
console.log(`same length ${show(t)} ${show(u)}`);
/** @type {number[]} */
const s = Object.freeze([3, 1, 2]).slice();

/**
 * @param {number} a
 * @param {number} z
 * @returns {number}
 */
function fn13(a, z) {
  if (s.length < 40) {
    s.push(0);
  }
  return (a - z) | 0;
}

listBuilderSort(s, fn13);
console.log(`sorted ${s.length}`);
