import {
  dateConstructor,
  divIntInt,
  endTest,
  listedGet,
  mapBuilderRemove,
  mapConstructor,
  mappedGet,
  mappedGetOr,
  modInt64,
  pairConstructor,
  panic,
  requireInstanceOf,
  requireNotNull,
  stringBuilderAppendCodePoint,
  stringFromCodePoint,
  stringFromCodePoints,
  type,
} from "@temperlang/core";
import { it } from "node:test";
import { Test } from "@temperlang/std/testing";

/**
 * @param {readonly number[]} ls
 * @param {number} i
 * @returns {number}
 */
function at(ls, i) {
  return listedGet(/** @type {number[]} */ (ls), i);
}

/**
 * @param {number} a
 * @param {number} b
 * @returns {number}
 */
function divide(a, b) {
  return divIntInt(a, b);
}

/**
 * @param {bigint} a
 * @param {bigint} b
 * @returns {bigint}
 */
function remainder(a, b) {
  return modInt64(a, b);
}

/**
 * @param {Shape} s
 * @returns {Square}
 */
function squared(s) {
  return requireInstanceOf(s, Square);
}

/**
 * @param {number} n
 * @returns {number}
 */
function codePoint(n) {
  return n;
}

class Shape extends type() {}

class Square extends type(Shape) {}

class Circle extends type(Shape) {}

it("passes before", async function () {
  const test = new Test();
  let failure;
  try {
    {
      const actual = at(Object.freeze([1, 2]), 1);
      const expected = 2;
      test.assert(actual === expected, () => `expected at([1, 2], 1) == (${expected}) not (${actual})`);
    }
  } catch (e) {
    failure = e;
    throw e;
  } finally {
    await endTest(test, failure);
  }
});

it("passes when the block panics", async function () {
  const test = new Test();
  let failure;
  try {
    function fn() {
      at(Object.freeze([1, 2]), 5);
    }
    test.assertPanics(fn);
    function fn2() {
      panic();
    }
    test.assertPanics(fn2);
  } catch (e) {
    failure = e;
    throw e;
  } finally {
    await endTest(test, failure);
  }
});

it("passes when division by zero or a cast panics", async function () {
  const test = new Test();
  let failure;
  try {
    function fn() {
      divide(1, 0);
    }
    test.assertPanics(fn);
    function fn2() {
      remainder(1n, 0n);
    }
    test.assertPanics(fn2);
    function fn3() {
      squared(new Circle());
    }
    test.assertPanics(fn3);
    squared(new Square());
    {
      const actual = divide(-7, 2);
      const expected = -3;
      test.assert(actual === expected, () => `expected divide(-7, 2) == (${expected}) not (${actual})`);
    }
  } catch (e) {
    failure = e;
    throw e;
  } finally {
    await endTest(test, failure);
  }
});

it("passes when builtins' bugs panic", async function () {
  const test = new Test();
  let failure;
  try {
    function fn() {
      stringFromCodePoint(codePoint(1114112));
    }
    test.assertPanics(fn);
    function fn2() {
      stringFromCodePoints(/** @type {number[]} */ (Object.freeze([65, codePoint(55296)])));
    }
    test.assertPanics(fn2);
    function fn3() {
      stringBuilderAppendCodePoint([""], codePoint(-1));
    }
    test.assertPanics(fn3);
    /** @type {Map<string, number>} */
    const m = mapConstructor(/** @type {any} */ (Object.freeze([pairConstructor("a", 1)])));
    function fn4() {
      mappedGet(m, "b");
    }
    test.assertPanics(fn4);
    /** @type {Map<string, number>} */
    const mb = new Map();
    function fn5() {
      mapBuilderRemove(mb, "b");
    }
    test.assertPanics(fn5);
    /** @type {string | null} */
    const nothing = null;
    function fn6() {
      requireNotNull(nothing);
    }
    test.assertPanics(fn6);
    function fn7() {
      dateConstructor(2023, 2, 30);
    }
    test.assertPanics(fn7);
    {
      const actual = mappedGet(m, "a");
      const expected = 1;
      test.assert(actual === expected, () => `expected m["a"] == (${expected}) not (${actual})`);
    }
    {
      const actual = mappedGetOr(m, "b", 7);
      const expected = 7;
      test.assert(actual === expected, () => `expected m.getOr("b", 7) == (${expected}) not (${actual})`);
    }
    {
      const actual = stringFromCodePoint(codePoint(65));
      const expected = "A";
      test.assert(actual === expected, () => `expected String.fromCodePoint(codePoint(0x41)) == (${expected}) not (${actual})`);
    }
  } catch (e) {
    failure = e;
    throw e;
  } finally {
    await endTest(test, failure);
  }
});

it("fails when the block returns", async function () {
  const test = new Test();
  let failure;
  try {
    function fn() {
      at(Object.freeze([1, 2]), 0);
    }
    test.assertPanics(fn);
  } catch (e) {
    failure = e;
    throw e;
  } finally {
    await endTest(test, failure);
  }
});

it("fails with its message", async function () {
  const test = new Test();
  let failure;
  try {
    function fn() {
      at(Object.freeze([1, 2]), 1);
    }
    test.assertPanics(fn, "reading index 1 panics");
  } catch (e) {
    failure = e;
    throw e;
  } finally {
    await endTest(test, failure);
  }
});

it("goes on after failing", async function () {
  const test = new Test();
  let failure;
  try {
    function fn() {
      at(Object.freeze([1, 2]), 0);
    }
    test.assertPanics(fn);
    test.assert(false, () => "went on");
  } catch (e) {
    failure = e;
    throw e;
  } finally {
    await endTest(test, failure);
  }
});

it("nests", async function () {
  const test = new Test();
  let failure;
  try {
    function fn() {
      function fn2() {
        panic();
      }
      test.assertPanics(fn2);
      function fn3() {
        at(Object.freeze([1, 2]), 0);
      }
      test.assertPanics(fn3, "inner returns");
      panic();
    }
    test.assertPanics(fn);
  } catch (e) {
    failure = e;
    throw e;
  } finally {
    await endTest(test, failure);
  }
});

it("keeps what the block changed", async function () {
  const test = new Test();
  let failure;
  try {
    let n = 0;
    function fn() {
      n = (n + 1) | 0;
      panic();
    }
    test.assertPanics(fn);
    test.assert(n === 1, () => "lost the change");
  } catch (e) {
    failure = e;
    throw e;
  } finally {
    await endTest(test, failure);
  }
});

it("fails on a panic after the block", async function () {
  const test = new Test();
  let failure;
  try {
    function fn() {
      panic();
    }
    test.assertPanics(fn);
    at(Object.freeze([1, 2]), 7);
  } catch (e) {
    failure = e;
    throw e;
  } finally {
    await endTest(test, failure);
  }
});

it("ends on a fail in the block", async function () {
  const test = new Test();
  let failure;
  try {
    function fn() {
      test.fail("failed inside");
    }
    test.assertPanics(fn);
    test.fail("swallowed");
  } catch (e) {
    failure = e;
    throw e;
  } finally {
    await endTest(test, failure);
  }
});

it("passes after", async function () {
  const test = new Test();
  let failure;
  try {
    {
      const actual = at(Object.freeze([1, 2]), 0);
      const expected = 1;
      test.assert(actual === expected, () => `expected at([1, 2], 0) == (${expected}) not (${actual})`);
    }
  } catch (e) {
    failure = e;
    throw e;
  } finally {
    await endTest(test, failure);
  }
});
