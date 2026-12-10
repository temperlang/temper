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
  mapBuilderRemove,
  mappedForEach,
  mappedToListWith,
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

/** @returns {number} */
function reduceFromGrowing() {
  /** @type {number[]} */
  const g = Object.freeze([1, 2]).slice();
  /**
   * @param {number} sum
   * @param {number} n
   * @returns {number}
   */
  function fn(sum, n) {
    if (g.length < 4) {
      g.push(9);
    }
    return (Math.imul(sum, 10) + n) | 0;
  }
  return listedReduceFrom(/** @type {number[]} */ (g), 0, fn);
}

/** @returns {number} */
function mapShrinking() {
  /** @type {string[]} */
  const w = words();
  /**
   * @param {string} s
   * @returns {string}
   */
  function fn(s) {
    if (w.length > 1) {
      listBuilderRemoveLast(w);
    }
    return s;
  }
  return listedMap(/** @type {string[]} */ (w), fn).length;
}

/** @returns {number} */
function reduceShrinking() {
  /** @type {string[]} */
  const w = words();
  /**
   * @param {string} all
   * @param {string} s
   * @returns {string}
   */
  function fn(all, s) {
    if (w.length > 1) {
      listBuilderRemoveLast(w);
    }
    return all;
  }
  const all2 = listedReduce(w, fn);
  if (!all2) {
    return 0;
  } else {
    return 1;
  }
}

/** @returns {number} */
function filterGrowing() {
  /** @type {number[]} */
  const g = Object.freeze([1, 2]).slice();
  /**
   * @param {number} n
   * @returns {boolean}
   */
  function fn(n) {
    if (g.length < 4) {
      g.push(9);
    }
    return true;
  }
  return listedFilter(g, fn).length;
}

/** @returns {number} */
function joinGrowing() {
  /** @type {number[]} */
  const g = Object.freeze([1, 2]).slice();
  /**
   * @param {number} n
   * @returns {string}
   */
  function fn(n) {
    if (g.length < 4) {
      g.push(9);
    }
    return n.toString();
  }
  const joined = listedJoin(g, ",", fn);
  if (!joined) {
    return 0;
  } else {
    return 1;
  }
}

/** @returns {Map<string, number>} */
function letters() {
  /** @type {Map<string, number>} */
  const m = new Map();
  m.set(`a${1}`, 1);
  m.set(`b${2}`, 2);
  m.set(`c${3}`, 3);
  return m;
}

/** @returns {number} */
function forEachRemoving() {
  /** @type {Map<string, number>} */
  const m = letters();
  let sum = 0;
  /**
   * @param {string} k
   * @param {number} v
   */
  function fn(k, v) {
    if (m.has("c3")) {
      try {
        mapBuilderRemove(m, "c3");
      } catch {
      }
    }
    sum = (sum + v) | 0;
  }
  mappedForEach(m, fn);
  return sum;
}

/** @returns {number} */
function forEachAdding() {
  /** @type {Map<string, number>} */
  const m = letters();
  let count = 0;
  /**
   * @param {string} k
   * @param {number} v
   */
  function fn(k, v) {
    count = (count + 1) | 0;
    if (m.size < 30) {
      m.set(`k${m.size}`, 1);
    }
  }
  mappedForEach(m, fn);
  return count;
}

/** @returns {number} */
function toListWithRemoving() {
  /** @type {Map<string, number>} */
  const m = letters();
  /**
   * @param {string} k
   * @param {number} v
   * @returns {number}
   */
  function fn(k, v) {
    if (m.has("c3")) {
      try {
        mapBuilderRemove(m, "c3");
      } catch {
      }
    }
    return v;
  }
  return mappedToListWith(m, fn).length;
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
/** @type {number} */
let t$0;
try {
  t$0 = reduceFromGrowing();
} catch {
  t$0 = -1;
}
/** @type {number} */
let t$1;
try {
  t$1 = mapShrinking();
} catch {
  t$1 = -1;
}
/** @type {number} */
let t$2;
try {
  t$2 = reduceShrinking();
} catch {
  t$2 = -1;
}
/** @type {number} */
let t$3;
try {
  t$3 = filterGrowing();
} catch {
  t$3 = -1;
}
/** @type {number} */
let t$4;
try {
  t$4 = joinGrowing();
} catch {
  t$4 = -1;
}
/** @type {number} */
let t$5;
try {
  t$5 = forEachRemoving();
} catch {
  t$5 = -1;
}
/** @type {number} */
let t$6;
try {
  t$6 = forEachAdding();
} catch {
  t$6 = -1;
}
/** @type {number} */
let t$7;
try {
  t$7 = toListWithRemoving();
} catch {
  t$7 = -1;
}
/** @type {readonly number[]} */
const walked = Object.freeze([t$0, t$1, t$2, t$3, t$4, t$5, t$6, t$7]);
console.log(`walks ${show(walked)}`);
/** @type {number[]} */
const t = Object.freeze([3, 1, 2]).slice();

/**
 * @param {number} a
 * @param {number} z
 * @returns {number}
 */
function fn3(a, z) {
  listBuilderSet(t, 0, 99);
  return (a - z) | 0;
}

listBuilderSort(t, fn3);
/** @type {number[]} */
const u = Object.freeze([3, 1, 2]).slice();

/**
 * @param {number} a
 * @param {number} z
 * @returns {number}
 */
function fn4(a, z) {
  const last = listBuilderRemoveLast(u);
  u.push((last + 10) | 0);
  return (a - z) | 0;
}

listBuilderSort(u, fn4);
console.log(`same length ${show(t)} ${show(u)}`);
/** @type {number[]} */
const s = Object.freeze([3, 1, 2]).slice();

/**
 * @param {number} a
 * @param {number} z
 * @returns {number}
 */
function fn5(a, z) {
  if (s.length < 40) {
    s.push(0);
  }
  return (a - z) | 0;
}

listBuilderSort(s, fn5);
console.log(`sorted ${s.length}`);
