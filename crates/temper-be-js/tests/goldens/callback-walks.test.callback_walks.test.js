import {
  MissingKey,
  endTest,
  listBuilderRemoveLast,
  listedFilter,
  listedJoin,
  listedMap,
  listedReduce,
  listedReduceFrom,
  mapBuilderRemove,
  mappedForEach,
  mappedToListWith,
} from "@temperlang/core";
import { it } from "node:test";
import { Test } from "@temperlang/std/testing";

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
  const all2 = listedReduce(/** @type {string[]} */ (w), fn);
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
  return listedFilter(/** @type {number[]} */ (g), fn).length;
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
  const joined = listedJoin(/** @type {number[]} */ (g), ",", fn);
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
      } catch (e$) {
        if (!(e$ instanceof MissingKey)) throw e$;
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
      } catch (e$) {
        if (!(e$ instanceof MissingKey)) throw e$;
      }
    }
    return v;
  }
  return mappedToListWith(m, fn).length;
}

it("walk reduce from growing", async function () {
  const test = new Test();
  let failure;
  try {
    console.log(`reduceFrom growing ${reduceFromGrowing()}`);
  } catch (e) {
    failure = e;
    throw e;
  } finally {
    await endTest(test, failure);
  }
});

it("walk map shrinking", async function () {
  const test = new Test();
  let failure;
  try {
    console.log(`map shrinking ${mapShrinking()}`);
  } catch (e) {
    failure = e;
    throw e;
  } finally {
    await endTest(test, failure);
  }
});

it("walk reduce shrinking", async function () {
  const test = new Test();
  let failure;
  try {
    console.log(`reduce shrinking ${reduceShrinking()}`);
  } catch (e) {
    failure = e;
    throw e;
  } finally {
    await endTest(test, failure);
  }
});

it("walk filter growing", async function () {
  const test = new Test();
  let failure;
  try {
    console.log(`filter growing ${filterGrowing()}`);
  } catch (e) {
    failure = e;
    throw e;
  } finally {
    await endTest(test, failure);
  }
});

it("walk join growing", async function () {
  const test = new Test();
  let failure;
  try {
    console.log(`join growing ${joinGrowing()}`);
  } catch (e) {
    failure = e;
    throw e;
  } finally {
    await endTest(test, failure);
  }
});

it("walk for each removing", async function () {
  const test = new Test();
  let failure;
  try {
    console.log(`forEach removing ${forEachRemoving()}`);
  } catch (e) {
    failure = e;
    throw e;
  } finally {
    await endTest(test, failure);
  }
});

it("walk for each adding", async function () {
  const test = new Test();
  let failure;
  try {
    console.log(`forEach adding ${forEachAdding()}`);
  } catch (e) {
    failure = e;
    throw e;
  } finally {
    await endTest(test, failure);
  }
});

it("walk to list with removing", async function () {
  const test = new Test();
  let failure;
  try {
    console.log(`toListWith removing ${toListWithRemoving()}`);
  } catch (e) {
    failure = e;
    throw e;
  } finally {
    await endTest(test, failure);
  }
});
