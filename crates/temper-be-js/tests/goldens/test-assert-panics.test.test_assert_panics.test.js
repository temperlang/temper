import {
  divIntInt,
  endTest,
  listedGet,
  modInt64,
  namedErrors,
  panic,
  requireInstanceOf,
  stringToInt32,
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
 * @param {readonly number[]} ls
 * @param {number} i
 * @returns {number}
 * @throws {Unlucky}
 */
function lucky(ls, i) {
  if (i === 99) {
    throw new Unlucky();
  }
  return at(ls, i);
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

class AtError extends Error {}

namedErrors(AtError);

class Unlucky extends AtError {
  /** @returns {string} */
  get message() {
    return "unlucky";
  }
}

class Shape extends type() {}

class Square extends type(Shape) {}

class Circle extends type(Shape) {}

it("passes before", async function () {
  const test = new Test();
  let failure_1;
  try {
    {
      const actual = at(Object.freeze([1, 2]), 1);
      const expected = 2;
      test.assert(actual === expected, () => `expected at([1, 2], 1) == (${expected}) not (${actual})`);
    }
  } catch (e) {
    failure_1 = e;
    throw e;
  } finally {
    await endTest(test, failure_1);
  }
});

it("passes when the block panics", async function () {
  const test = new Test();
  let failure_1;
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
    failure_1 = e;
    throw e;
  } finally {
    await endTest(test, failure_1);
  }
});

it("passes when division by zero or a cast panics", async function () {
  const test = new Test();
  let failure_1;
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
    failure_1 = e;
    throw e;
  } finally {
    await endTest(test, failure_1);
  }
});

it("passes past an orelse", async function () {
  const test = new Test();
  let failure_1;
  try {
    function fn() {
      /** @type {number} */
      let n;
      try {
        n = lucky(Object.freeze([1, 2]), 5);
      } catch (e$) {
        if (!(e$ instanceof Unlucky)) throw e$;
        n = -1;
      }
      test.assert(n === -1, () => "caught by an orelse");
    }
    test.assertPanics(fn);
  } catch (e) {
    failure_1 = e;
    throw e;
  } finally {
    await endTest(test, failure_1);
  }
});

it("passes when the block panics for an error", async function () {
  const test = new Test();
  let failure_1;
  try {
    function fn() {
      try {
        lucky(Object.freeze([1, 2]), 99);
      } catch (failure) {
        if (!(failure instanceof Unlucky)) throw failure;
        panic("panic", failure);
      }
    }
    test.assertPanics(fn);
  } catch (e) {
    failure_1 = e;
    throw e;
  } finally {
    await endTest(test, failure_1);
  }
});

it("fails when the block returns", async function () {
  const test = new Test();
  let failure_1;
  try {
    function fn() {
      at(Object.freeze([1, 2]), 0);
    }
    test.assertPanics(fn);
  } catch (e) {
    failure_1 = e;
    throw e;
  } finally {
    await endTest(test, failure_1);
  }
});

it("fails with its message", async function () {
  const test = new Test();
  let failure_1;
  try {
    function fn() {
      at(Object.freeze([1, 2]), 1);
    }
    test.assertPanics(fn, "reading index 1 panics");
  } catch (e) {
    failure_1 = e;
    throw e;
  } finally {
    await endTest(test, failure_1);
  }
});

it("goes on after failing", async function () {
  const test = new Test();
  let failure_1;
  try {
    function fn() {
      at(Object.freeze([1, 2]), 0);
    }
    test.assertPanics(fn);
    test.assert(false, () => "went on");
  } catch (e) {
    failure_1 = e;
    throw e;
  } finally {
    await endTest(test, failure_1);
  }
});

it("nests", async function () {
  const test = new Test();
  let failure_1;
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
    failure_1 = e;
    throw e;
  } finally {
    await endTest(test, failure_1);
  }
});

it("keeps what the block changed", async function () {
  const test = new Test();
  let failure_1;
  try {
    let n = 0;
    function fn() {
      n = (n + 1) | 0;
      panic();
    }
    test.assertPanics(fn);
    test.assert(n === 1, () => "lost the change");
  } catch (e) {
    failure_1 = e;
    throw e;
  } finally {
    await endTest(test, failure_1);
  }
});

it("fails on a panic after the block", async function () {
  const test = new Test();
  let failure_1;
  try {
    function fn() {
      panic();
    }
    test.assertPanics(fn);
    at(Object.freeze([1, 2]), 7);
  } catch (e) {
    failure_1 = e;
    throw e;
  } finally {
    await endTest(test, failure_1);
  }
});

it("ends on a fail in the block", async function () {
  const test = new Test();
  let failure_1;
  try {
    function fn() {
      test.fail("failed inside");
    }
    test.assertPanics(fn);
    test.fail("swallowed");
  } catch (e) {
    failure_1 = e;
    throw e;
  } finally {
    await endTest(test, failure_1);
  }
});

it("fails when its body throws", async function () {
  const test = new Test();
  let failure_1;
  try {
    lucky(Object.freeze([1, 2]), 99);
  } catch (e) {
    failure_1 = e;
    throw e;
  } finally {
    await endTest(test, failure_1);
  }
});

it("fails when its body throws a core error", async function () {
  const test = new Test();
  let failure_1;
  try {
    const i = stringToInt32("x", null);
    lucky(Object.freeze([1, 2]), i);
  } catch (e) {
    failure_1 = e;
    throw e;
  } finally {
    await endTest(test, failure_1);
  }
});

it("passes after", async function () {
  const test = new Test();
  let failure_1;
  try {
    {
      const actual = lucky(Object.freeze([1, 2]), 0);
      const expected = 1;
      test.assert(actual === expected, () => `expected lucky([1, 2], 0) == (${expected}) not (${actual})`);
    }
  } catch (e) {
    failure_1 = e;
    throw e;
  } finally {
    await endTest(test, failure_1);
  }
});
