import {
  clampInt64,
  float64ToInt32Unsafe,
  float64ToString,
  int64ToInt32Unsafe,
  listBuilderAddAll,
  listBuilderSet,
  listBuilderSort,
  listBuilderToList,
  listedGet,
  listedJoin,
  listedSorted,
  modIntInt,
  panic,
  type,
} from "@temperlang/core";

/** @param {readonly number[]} ints */
function mungeInts(ints) {
  /** @type {number[]} */
  const builder = ints.slice();
  listBuilderSort(builder, (a, b) => (a - b) | 0);
  console.log(listedJoin(/** @type {number[]} */ (listedSorted(/** @type {number[]} */ (ints), (a2, b2) => (a2 - b2) | 0)), ", ", (a3) => a3.toString()));
  console.log(listedJoin(builder, ", ", (a4) => a4.toString()));
}

/** @param {readonly number[]} floats */
function mungeFloats(floats) {
  /** @type {number[]} */
  const builder = floats.slice();
  /**
   * @param {number} a
   * @param {number} b
   * @returns {number}
   */
  function compareFloats(a, b) {
    return float64ToInt32Unsafe(Math.sign(a - b));
  }
  listBuilderSort(builder, compareFloats);
  console.log(listedJoin(/** @type {number[]} */ (listedSorted(/** @type {number[]} */ (floats), compareFloats)), ", ", (a2) => float64ToString(a2)));
  console.log(listedJoin(builder, ", ", (a3) => float64ToString(a3)));
}

/**
 * @param {string} name
 * @param {number} n
 * @param {number} i
 * @param {Random} random
 * @returns {number}
 */
function shapeKey(name, n, i, random) {
  const key = name === "descending_big" ? i === ((n - 1) | 0) ? n : (((n - 1) | 0) - i) | 0 : name === "descending_rest" ? i < ((Math.imul(2, n) / 3) | 0) ? (((n - 1) | 0) - i) | 0 : random.next((n + 1) | 0) : name === "dups" ? random.next(4) : name === "equal" ? 7 : name === "nearly" ? n > 1 && i === ((n - 1) | 0) ? 0 : (i + 1) | 0 : name === "random" ? random.next((n + 1) | 0) : name === "reversed" ? (((n - 1) | 0) - i) | 0 : name === "reversed_dups" ? (((((n - 1) | 0) - i) | 0) / 3) | 0 : name === "sawtooth" ? modIntInt((i + 1) | 0, 5) : name === "sorted" ? (i + 1) | 0 : name === "sorted_tail" ? i >= ((n - 3) | 0) ? random.next((n + 1) | 0) : (i + 1) | 0 : name === "swapped" ? i === ((((n / 2) | 0) - 1) | 0) ? (i + 2) | 0 : i === ((n / 2) | 0) && i > 0 ? i : (i + 1) | 0 : panic();
  return key;
}

/**
 * @param {string} name
 * @param {number} n
 * @param {Random} random
 * @returns {readonly Item[]}
 */
function shapeItems(name, n, random) {
  /** @type {Item[]} */
  const items = [];
  {
    let i = 0;
    while (i < n) {
      items.push(new Item(shapeKey(name, n, i, random), i));
      i = (i + 1) | 0;
    }
  }
  return listBuilderToList(items);
}

/**
 * @param {readonly Item[]} items
 * @returns {readonly Item[]}
 */
function reference(items) {
  let most = 0;
  {
    const length = items.length;
    let i = 0;
    while (i < length) {
      const item = listedGet(/** @type {Item[]} */ (items), i);
      i = (i + 1) | 0;
      most = Math.max(most, item.key);
    }
  }
  /** @type {number[]} */
  const starts = [];
  {
    let k = 0;
    while (k <= ((most + 1) | 0)) {
      starts.push(0);
      k = (k + 1) | 0;
    }
  }
  {
    const length = items.length;
    let i = 0;
    while (i < length) {
      const item = listedGet(/** @type {Item[]} */ (items), i);
      i = (i + 1) | 0;
      listBuilderSet(starts, (item.key + 1) | 0, (listedGet(starts, (item.key + 1) | 0) + 1) | 0);
    }
  }
  {
    let k = 1;
    while (k <= ((most + 1) | 0)) {
      listBuilderSet(starts, k, (listedGet(starts, k) + listedGet(starts, (k - 1) | 0)) | 0);
      k = (k + 1) | 0;
    }
  }
  /** @type {Item[]} */
  const out = items.slice();
  {
    const length = items.length;
    let i = 0;
    while (i < length) {
      const item = listedGet(/** @type {Item[]} */ (items), i);
      i = (i + 1) | 0;
      listBuilderSet(out, listedGet(starts, item.key), item);
      listBuilderSet(starts, item.key, (listedGet(starts, item.key) + 1) | 0);
    }
  }
  return listBuilderToList(out);
}

/**
 * @param {readonly Item[]} got
 * @param {readonly Item[]} want
 * @returns {boolean}
 */
function sameOrder(got, want) {
  if (got.length !== want.length) {
    return false;
  }
  {
    let i = 0;
    while (i < want.length) {
      if (listedGet(/** @type {Item[]} */ (got), i).index !== listedGet(/** @type {Item[]} */ (want), i).index) {
        return false;
      }
      i = (i + 1) | 0;
    }
  }
  return true;
}

/**
 * @param {string} what
 * @param {readonly Item[]} items
 * @param {(arg0: Item, arg1: Item) => number} compare
 * @returns {boolean}
 */
function checkSorts(what, items, compare) {
  /** @type {readonly Item[]} */
  const want = reference(items);
  /** @type {Item[]} */
  const builder = items.slice();
  let ok = true;
  if (!sameOrder(listedSorted(/** @type {Item[]} */ (items), compare), want)) {
    console.log(`${what}: List sorted differs`);
    ok = false;
  }
  if (!sameOrder(listedSorted(builder, compare), want)) {
    console.log(`${what}: ListBuilder sorted differs`);
    ok = false;
  }
  if (!sameOrder(builder, items)) {
    console.log(`${what}: sorted changed its input`);
    ok = false;
  }
  listBuilderSort(builder, compare);
  if (!sameOrder(builder, want)) {
    console.log(`${what}: ListBuilder sort differs`);
    ok = false;
  }
  return ok;
}

/**
 * @param {string} label
 * @param {(arg0: Item, arg1: Item) => number} compare
 */
function bySign(label, compare) {
  let ok = true;
  {
    const length = shapeNames.length;
    let i = 0;
    while (i < length) {
      const name = listedGet(/** @type {string[]} */ (shapeNames), i);
      i = (i + 1) | 0;
      {
        /** @type {readonly number[]} */
        const list = Object.freeze([2, 13, 100, 1000]);
        const length2 = list.length;
        let i2 = 0;
        while (i2 < length2) {
          const n = listedGet(/** @type {number[]} */ (list), i2);
          i2 = (i2 + 1) | 0;
          if (!checkSorts(`${name} ${n} by ${label}`, shapeItems(name, n, random), compare)) {
            ok = false;
          }
        }
      }
    }
  }
  if (ok) {
    console.log(`by ${label} ok`);
  }
}

/**
 * @param {Item} a
 * @param {Item} b
 * @returns {number}
 */
function millionsApart(a, b) {
  return Math.imul((a.key - b.key) | 0, 1000000);
}

class Entry extends type() {
  /** @type {number} */
  #id;
  /** @type {number} */
  #group;

  /**
   * @param {{ id: number, group: number }} props
   * @returns {Entry}
   */
  static new(props) {
    return new Entry(props.id, props.group);
  }

  /**
   * @param {number} id
   * @param {number} group
   */
  constructor(id, group) {
    super();
    this.#id = id;
    this.#group = group;
  }

  /** @returns {number} */
  get id() {
    return this.#id;
  }

  /** @returns {number} */
  get group() {
    return this.#group;
  }

  /** @returns {string} */
  toString() {
    return `{ id: ${this.#id}, group: ${this.#group} }`;
  }
}

class Item extends type() {
  /** @type {number} */
  #key;
  /** @type {number} */
  #index;

  /**
   * @param {{ key: number, index: number }} props
   * @returns {Item}
   */
  static new(props) {
    return new Item(props.key, props.index);
  }

  /**
   * @param {number} key
   * @param {number} index
   */
  constructor(key, index) {
    super();
    this.#key = key;
    this.#index = index;
  }

  /** @returns {number} */
  get key() {
    return this.#key;
  }

  /** @returns {number} */
  get index() {
    return this.#index;
  }
}

class Random extends type() {
  /** @type {bigint} */
  #seed;

  /** @param {bigint} seed */
  constructor(seed) {
    super();
    this.#seed = seed;
  }

  /**
   * @param {number} limit
   * @returns {number}
   */
  next(limit) {
    this.#seed = clampInt64(this.#seed * 16807n) % 2147483647n;
    /** @type {bigint} */
    let value;
    try {
      value = this.#seed % BigInt(limit);
    } catch {
      value = panic();
    }
    return int64ToInt32Unsafe(value);
  }

  /** @returns {bigint} */
  get state() {
    return this.#seed;
  }
}

/** @type {Entry[]} */
const entries = Object.freeze([new Entry(0, 0), new Entry(1, 1), new Entry(2, 2), new Entry(3, 0), new Entry(4, 1), new Entry(5, 2), new Entry(6, 0), new Entry(7, 1), new Entry(8, 2)]).slice();
/** @type {readonly Entry[]} */
const sortedEntries = listedSorted(entries, (a, b) => (a.group - b.group) | 0);
console.log(listedJoin(/** @type {Entry[]} */ (sortedEntries), "\n", (a) => a.toString()));
console.log(listedGet(entries, 1).toString());
listBuilderSort(entries, (a, b) => (a.group - b.group) | 0);
console.log(listedJoin(entries, "\n", (a) => a.toString()));
mungeInts(Object.freeze([2, 1]));
mungeFloats(Object.freeze([3.4, 1.2]));
const first = new Random(1172n);
/** @type {number[]} */
const firstValues = [];
{
  let i = 0;
  while (i < 5) {
    firstValues.push(first.next(1000));
    i = (i + 1) | 0;
  }
}
console.log(`prng ${listedJoin(firstValues, ", ", (a) => a.toString())}`);
/** @type {readonly string[]} */
const shapeNames = Object.freeze(["descending_big", "descending_rest", "dups", "equal", "nearly", "random", "reversed", "reversed_dups", "sawtooth", "sorted", "sorted_tail", "swapped"]);
/** @type {number[]} */
const sizes = [];
{
  let n = 0;
  while (n <= 40) {
    sizes.push(n);
    n = (n + 1) | 0;
  }
}
listBuilderAddAll(sizes, /** @type {number[]} */ (Object.freeze([63, 64, 65, 100, 257, 1000, 3001])));
const random = new Random(1172n);
{
  const length = shapeNames.length;
  let i2 = 0;
  while (i2 < length) {
    const name = listedGet(/** @type {string[]} */ (shapeNames), i2);
    i2 = (i2 + 1) | 0;
    let passed = 0;
    {
      /** @type {readonly number[]} */
      const list = listBuilderToList(sizes);
      const length2 = list.length;
      let i3 = 0;
      while (i3 < length2) {
        const n2 = listedGet(/** @type {number[]} */ (list), i3);
        i3 = (i3 + 1) | 0;
        const ok = checkSorts(`${name} ${n2}`, shapeItems(name, n2, random), (a, b) => (a.key - b.key) | 0);
        if (ok) {
          passed = (passed + 1) | 0;
        }
      }
    }
    console.log(`${name}: ${passed} sizes ok`);
  }
}
bySign("Int difference * 1", (a, b) => (a.key - b.key) | 0);
bySign("Int difference * 1000000", millionsApart);
bySign("Float64 difference * 0.25", (a, b) => float64ToInt32Unsafe(Math.sign((a.key - b.key) * 0.25)));
console.log(`prng ends at ${random.state.toString()}`);
