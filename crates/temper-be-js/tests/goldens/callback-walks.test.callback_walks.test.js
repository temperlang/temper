import {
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

/** @returns {Map<string, number>} */
function letters() {
  /** @type {Map<string, number>} */
  const m = new Map();
  m.set(`a${1}`, 1);
  m.set(`b${2}`, 2);
  m.set(`c${3}`, 3);
  return m;
}

it("reduce from growing", async function () {
  const test = new Test();
  let failure;
  try {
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
    const v = listedReduceFrom(/** @type {number[]} */ (g), 0, fn);
    test.assert(v === 12, () => `saw ${v}`);
  } catch (e) {
    failure = e;
    throw e;
  } finally {
    await endTest(test, failure);
  }
});

it("map shrinking", async function () {
  const test = new Test();
  let failure;
  try {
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
    const v = listedMap(/** @type {string[]} */ (w), fn).length;
    test.assert(v === 3, () => `saw ${v}`);
  } catch (e) {
    failure = e;
    throw e;
  } finally {
    await endTest(test, failure);
  }
});

it("reduce shrinking", async function () {
  const test = new Test();
  let failure;
  try {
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
    const v = !all2 ? 0 : 1;
    test.assert(v === 1, () => `saw ${v}`);
  } catch (e) {
    failure = e;
    throw e;
  } finally {
    await endTest(test, failure);
  }
});

it("filter growing", async function () {
  const test = new Test();
  let failure;
  try {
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
    const v = listedFilter(g, fn).length;
    test.assert(v === 2, () => `saw ${v}`);
  } catch (e) {
    failure = e;
    throw e;
  } finally {
    await endTest(test, failure);
  }
});

it("join growing", async function () {
  const test = new Test();
  let failure;
  try {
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
    const v = !joined ? 0 : 1;
    test.assert(v === 1, () => `saw ${v}`);
  } catch (e) {
    failure = e;
    throw e;
  } finally {
    await endTest(test, failure);
  }
});

it("for each removing", async function () {
  const test = new Test();
  let failure;
  try {
    /** @type {Map<string, number>} */
    const m = letters();
    let v = 0;
    /**
     * @param {string} k
     * @param {number} n
     */
    function fn(k, n) {
      if (m.has("c3")) {
        mapBuilderRemove(m, "c3");
      }
      v = (v + n) | 0;
    }
    mappedForEach(m, fn);
    test.assert(v === 6, () => `saw ${v}`);
  } catch (e) {
    failure = e;
    throw e;
  } finally {
    await endTest(test, failure);
  }
});

it("for each adding", async function () {
  const test = new Test();
  let failure;
  try {
    /** @type {Map<string, number>} */
    const m = letters();
    let v = 0;
    /**
     * @param {string} k
     * @param {number} n
     */
    function fn(k, n) {
      v = (v + 1) | 0;
      if (m.size < 30) {
        m.set(`k${m.size}`, 1);
      }
    }
    mappedForEach(m, fn);
    test.assert(v === 3, () => `saw ${v}`);
  } catch (e) {
    failure = e;
    throw e;
  } finally {
    await endTest(test, failure);
  }
});

it("to list with removing", async function () {
  const test = new Test();
  let failure;
  try {
    /** @type {Map<string, number>} */
    const m = letters();
    /**
     * @param {string} k
     * @param {number} n
     * @returns {number}
     */
    function fn(k, n) {
      if (m.has("c3")) {
        mapBuilderRemove(m, "c3");
      }
      return n;
    }
    const v = mappedToListWith(m, fn).length;
    test.assert(v === 3, () => `saw ${v}`);
  } catch (e) {
    failure = e;
    throw e;
  } finally {
    await endTest(test, failure);
  }
});
