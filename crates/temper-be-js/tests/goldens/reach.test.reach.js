import { listedGet, type } from "@temperlang/core";
import {
  base,
  checked,
  shown,
  shownCount,
  shownCount$set,
} from "../reach.internal.js";
import { Test } from "@temperlang/std/testing";

/**
 * @param {number} n
 * @returns {number}
 */
function forTests(n) {
  return Math.imul(n, testFactor);
}

/** @param {TestShape} shape */
function addArea(shape) {
  testCount = (testCount + shape.area()) | 0;
}

class TestShape extends type() {
  /** @type {() => number} */
  area = /** @type {any} */ (undefined);
}

class TestSquare extends type(TestShape) {
  /** @type {number} */
  #side;

  /** @param {number} side */
  constructor(side) {
    super();
    this.#side = side;
  }

  /** @returns {number} */
  get side() {
    return this.#side;
  }

  /** @returns {number} */
  area() {
    return Math.imul(this.#side, this.#side);
  }
}

class TestPair extends type() {
  /** @type {number} */
  #n;
  /** @type {number} */
  #twice;

  /**
   * @param {{ n: number, twice?: number | null }} props
   * @returns {TestPair}
   */
  static new(props) {
    return new TestPair(props.n, props.twice);
  }

  /**
   * @param {number} n
   * @param {number | null} [twice]
   */
  constructor(n, twice) {
    super();
    twice ??= Math.imul(n, 2);
    this.#n = n;
    this.#twice = twice;
  }

  /** @returns {number} */
  get n() {
    return this.#n;
  }

  /** @returns {number} */
  get twice() {
    return this.#twice;
  }
}

const testFactor = Math.imul(base, 2);
let testCount = 0;
/** @type {readonly TestPair[]} */
const testPairs = Object.freeze([new TestPair(1, 2), new TestPair(3)]);
/** @type {readonly (readonly TestPair[])[]} */
const testPairGroups = Object.freeze([testPairs, Object.freeze([new TestPair(-4, -8)])]);

it("test parts", function () {
  const test = new Test();
  try {
    const shape = new TestSquare(forTests(2));
    addArea(shape);
    testCount = (testCount + shape.area()) | 0;
    {
      const actual = testCount;
      const expected = 32;
      test.assert(actual === expected, () => `expected testCount == (${expected}) not (${actual})`);
    }
    {
      const actual = checked;
      const expected = 3;
      test.assert(actual === expected, () => `expected checked == (${expected}) not (${actual})`);
    }
    {
      const actual = shownCount;
      const expected = 2;
      test.assert(actual === expected, () => `expected shownCount == (${expected}) not (${actual})`);
    }
    shownCount$set(0);
    shown(0);
    {
      const actual = shownCount;
      const expected = 1;
      test.assert(actual === expected, () => `expected shownCount == (${expected}) not (${actual})`);
    }
    let pairs = 0;
    {
      const length = testPairGroups.length;
      let i = 0;
      while (i < length) {
        /** @type {readonly TestPair[]} */
        const group = listedGet(/** @type {(readonly TestPair[])[]} */ (testPairGroups), i);
        i = (i + 1) | 0;
        {
          const length2 = group.length;
          let i2 = 0;
          while (i2 < length2) {
            const pair = listedGet(/** @type {TestPair[]} */ (group), i2);
            i2 = (i2 + 1) | 0;
            {
              const actual = pair.twice;
              const expected = Math.imul(pair.n, 2);
              test.assert(actual === expected, () => `expected pair.twice == (${expected}) not (${actual})`);
            }
            pairs = (pairs + 1) | 0;
          }
        }
      }
    }
    {
      const actual = pairs;
      const expected = 3;
      test.assert(actual === expected, () => `expected pairs == (${expected}) not (${actual})`);
    }
  } finally {
    test.softFailToHard();
  }
});
