import {
  listBuilderAddAll,
  listBuilderSort,
  listBuilderToList,
  listedFilter,
  listedGet,
  listedJoin,
  listedMap,
  listedReduce,
  listedReduceFrom,
  listedSorted,
  mapConstructor,
  mappedForEach,
  mappedToListWith,
  namedErrors,
  pairConstructor,
  panic,
  stringGet,
  stringNext,
  type,
} from "@temperlang/core";
import {
  CodePart,
  CodePoints,
  CodeRange,
  CodeSet,
  Match,
  Regex,
  RegexNode,
  Repeat,
} from "@temperlang/std/regex";

/**
 * @param {string} key
 * @returns {number}
 * @throws {Missing}
 */
function find(key) {
  if (key === "one") {
    return 1;
  }
  if (key === "two") {
    return 2;
  }
  throw new Missing(key);
}

/**
 * @template T
 * @template R
 * @param {readonly T[]} xs
 * @param {(arg0: T) => R} f
 * @returns {readonly R[]}
 */
function mapAll(xs, f) {
  /** @type {R[]} */
  const out = [];
  {
    const length = xs.length;
    let i = 0;
    while (i < length) {
      const x = listedGet(/** @type {T[]} */ (xs), i);
      i = (i + 1) | 0;
      out.push(f(x));
    }
  }
  return listBuilderToList(out);
}

/**
 * @param {readonly string[]} keys
 * @returns {readonly number[]}
 * @throws {Missing}
 */
function found(keys) {
  return mapAll(keys, (k) => find(k));
}

/**
 * @param {readonly string[]} keys
 * @returns {string}
 */
function shown(keys) {
  /** @type {readonly number[]} */
  let ns;
  /** @type {Missing | null} */
  let caught = null;
  /** @type {readonly number[] | null} */
  let held = null;
  try {
    held = found(keys);
  } catch (failure) {
    if (!(failure instanceof Missing)) throw failure;
    caught = failure;
  }
  if (held == null) {
    const e = /** @type {Missing} */ (caught);
    return `missing ${e.key}`;
  } else {
    ns = held;
  }
  return listedJoin(/** @type {number[]} */ (ns), ",", (n) => n.toString());
}

/**
 * @param {(arg0: number) => number} f
 * @param {number} n
 * @returns {number}
 * @throws {Missing}
 */
function applied(f, n) {
  return f(n);
}

/**
 * @param {(arg0: string) => number} a
 * @param {(arg0: string) => number} b
 * @param {string} key
 * @returns {number}
 */
function both(a, b, key) {
  return (a(key) + b(key)) | 0;
}

/**
 * @param {string} key
 * @returns {number}
 * @throws {Unknown}
 */
function word(key) {
  if (key === "ten") {
    return 10;
  }
  throw new Unknown(key);
}

/**
 * @param {string} key
 * @returns {string}
 */
function either(key) {
  /** @type {number} */
  let n;
  /** @type {ErrorParamsError | null} */
  let caught = null;
  /** @type {number | null} */
  let held = null;
  try {
    held = both((item) => find(item), (item2) => word(item2), key);
  } catch (failure) {
    if (!(failure instanceof ErrorParamsError)) throw failure;
    caught = failure;
  }
  if (held == null) {
    const e = /** @type {ErrorParamsError} */ (caught);
    return e instanceof Missing ? `no ${/** @type {Missing} */ (e).key}` : e instanceof Unknown ? `unknown ${/** @type {Unknown} */ (e).word}` : panic();
  } else {
    n = held;
  }
  return n.toString();
}

/**
 * @param {readonly string[]} keys
 * @returns {string}
 * @throws {Missing}
 */
function parts(keys) {
  /** @type {readonly string[]} */
  const found = listedFilter(/** @type {string[]} */ (keys), (k) => find(k) > 1);
  const total = listedReduceFrom(/** @type {string[]} */ (keys), 0, (n, k2) => (n + find(k2)) | 0);
  return `${listedJoin(/** @type {string[]} */ (found), ",", (k3) => k3)} ${total} ${listedJoin(/** @type {string[]} */ (keys), "+", (k4) => find(k4).toString())}`;
}

/**
 * @returns {string}
 * @throws {Missing}
 */
function reduced() {
  /**
   * @param {string} a
   * @param {string} b
   * @returns {string}
   * @throws {Missing}
   */
  function fn(a, b) {
    if (find(b) > 0) {
      return a + b;
    } else {
      return a;
    }
  }
  return listedReduce(/** @type {string[]} */ (ks), fn);
}

/**
 * @returns {readonly string[]}
 * @throws {Missing}
 */
function sortedByKey() {
  return listedSorted(/** @type {string[]} */ (ks), (a, b) => (find(a) - find(b)) | 0);
}

/** @throws {Missing} */
function sortedHere() {
  /** @type {string[]} */
  const b = [];
  listBuilderAddAll(b, /** @type {string[]} */ (ks));
  listBuilderSort(b, (x, y) => (find(y) - find(x)) | 0);
}

/** @throws {Missing} */
function each() {
  {
    const length = ks.length;
    let i = 0;
    while (i < length) {
      const k = listedGet(/** @type {string[]} */ (ks), i);
      i = (i + 1) | 0;
      console.log(`each ${find(k)}`);
    }
  }
}

/** @throws {Missing} */
function codes() {
  {
    const string = "ox";
    let i = 0;
    while (string.length > i) {
      const c = stringGet(string, i);
      i = stringNext(string, i);
      console.log(`code ${find(c === 111 ? "one" : "six")}`);
    }
  }
}

/** @throws {Missing} */
function entries() {
  /**
   * @param {string} k
   * @param {number} v
   */
  function fn(k, v) {
    console.log(`entry ${k} ${v}`);
  }
  mappedForEach(m, fn);
  /**
   * @param {string} k2
   * @param {number} v2
   * @throws {Missing}
   */
  function fn2(k2, v2) {
    console.log(`entry ${find(k2)} ${v2}`);
  }
  mappedForEach(m, fn2);
}

/**
 * @returns {readonly number[]}
 * @throws {Missing}
 */
function listed() {
  return mappedToListWith(m, (k, v) => (find(k) + v) | 0);
}

/**
 * @returns {number[]}
 * @throws {Missing}
 */
function built() {
  return mappedToListWith(m, (k, v) => (find(k) + v) | 0).slice();
}

/**
 * @param {string} key
 * @returns {Holder}
 * @throws {Missing}
 */
function holding(key) {
  return new Holder(find, key);
}

/**
 * @template T
 * @param {readonly T[]} xs
 * @param {(arg0: T) => T} f
 * @returns {readonly T[]}
 */
function mapTwice(xs, f) {
  /** @type {readonly T[]} */
  const once = mapAll(xs, f);
  return listedMap(/** @type {T[]} */ (once), f);
}

/**
 * @param {number} n
 * @returns {number}
 * @throws {Missing}
 */
function upToTwo(n) {
  if (n > 2) {
    throw new Missing(n.toString());
  }
  return (n + 1) | 0;
}

/**
 * @param {readonly Step[]} steps
 * @param {number} x
 * @returns {number}
 */
function runSteps(steps, x) {
  let t = 0;
  {
    const length = steps.length;
    let i = 0;
    while (i < length) {
      /** @type {Step} */
      const s = listedGet(/** @type {Step[]} */ (steps), i);
      i = (i + 1) | 0;
      t = (t + s(x)) | 0;
    }
  }
  return t;
}

/**
 * @param {Step[]} steps
 * @param {Step} f
 */
function addStep(steps, f) {
  steps.push(f);
}

/**
 * @param {PlainStep} f
 * @param {number} x
 * @returns {number}
 */
function applyPlain(f, x) {
  return f(x);
}

/**
 * @param {number} n
 * @returns {number}
 */
function plusOne(n) {
  return (n + 1) | 0;
}

/**
 * @param {string} text
 * @returns {string}
 * @throws {Missing}
 */
function keyed(text) {
  /**
   * @param {Match} m
   * @returns {string}
   * @throws {Missing}
   */
  function fn(m) {
    console.log(`seen ${m.full.value}`);
    return find(m.full.value).toString();
  }
  return new Regex(/** @type {RegexNode} */ (/** @type {unknown} */ (new Repeat(/** @type {RegexNode} */ (/** @type {unknown} */ (new CodeSet(Object.freeze([/** @type {CodePart} */ (/** @type {unknown} */ (new CodeRange(97, 122)))]), false))), 1, null, false)))).replace(text, fn);
}

/**
 * @param {Match} m
 * @returns {string}
 */
function bracketed(m) {
  return `<${m.full.value}>`;
}

class ErrorParamsError extends Error {}

namedErrors(ErrorParamsError);

class Missing extends ErrorParamsError {
  /** @type {string} */
  #key;

  /** @param {string} key */
  constructor(key) {
    super();
    this.#key = key;
  }

  /** @returns {string} */
  get key() {
    return this.#key;
  }

  /** @returns {string} */
  get message() {
    return `missing (key: ${this.#key})`;
  }
}

class Unknown extends ErrorParamsError {
  /** @type {string} */
  #word;

  /** @param {string} word */
  constructor(word) {
    super();
    this.#word = word;
  }

  /** @returns {string} */
  get word() {
    return this.#word;
  }

  /** @returns {string} */
  get message() {
    return `unknown (word: ${this.#word})`;
  }
}

class Holder extends type() {
  /** @type {number} */
  #n;

  /**
   * @param {{ f: (arg0: string) => number, key: string }} props
   * @returns {Holder}
   */
  static new(props) {
    return new Holder(props.f, props.key);
  }

  /**
   * @param {(arg0: string) => number} f
   * @param {string} key
   */
  constructor(f, key) {
    super();
    this.#n = f(key);
  }

  /** @returns {number} */
  get n() {
    return this.#n;
  }
}

/**
 * @callback Step
 * @param {number} x
 * @returns {number}
 */

/**
 * @callback PlainStep
 * @param {number} x
 * @returns {number}
 */

/** @type {readonly number[]} */
const doubled = mapAll(Object.freeze([1, 2, 3]), (n) => Math.imul(n, 2));
/** @type {(arg0: number) => number} */
const safe = (n) => (n + 1) | 0;
console.log(`${listedJoin(/** @type {number[]} */ (doubled), ",", (n) => n.toString())} ${safe(1)}`);
/** @type {readonly number[]} */
let named;
try {
  named = mapAll(Object.freeze(["two", "one"]), find);
} catch (e$) {
  if (!(e$ instanceof Missing)) throw e$;
  named = Object.freeze([]);
}
console.log(`${shown(Object.freeze(["one", "two"]))} ${shown(Object.freeze(["one", "six", "ten"]))} ${named.length}`);
/** @type {number} */
let six;
try {
  six = applied((n) => Math.imul(n, 3), 2);
} catch (e$) {
  if (!(e$ instanceof Missing)) throw e$;
  six = -1;
}
console.log(six.toString());
/** @type {number} */
let twelve;
try {
  twelve = both(find, (k) => 10, "two");
} catch (e$) {
  if (!(e$ instanceof Missing)) throw e$;
  twelve = -1;
}
/** @type {number} */
let lost;
try {
  lost = both(find, find, "six");
} catch (e) {
  if (!(e instanceof Missing)) throw e;
  console.log(`lost ${e.key}`);
  lost = -1;
}
console.log(`${twelve} ${lost}`);
console.log(`${either("one")} ${either("ten")}`);
/** @type {string} */
let t$0;
try {
  t$0 = parts(Object.freeze(["one", "two"]));
} catch (e$) {
  if (!(e$ instanceof Missing)) throw e$;
  t$0 = "?";
}
console.log(t$0);
/** @type {string} */
let t$1;
try {
  t$1 = parts(Object.freeze(["one", "six"]));
} catch (e2) {
  if (!(e2 instanceof Missing)) throw e2;
  t$1 = `missing ${e2.key}`;
}
console.log(t$1);
console.log(listedJoin(/** @type {number[]} */ (listedSorted(/** @type {number[]} */ (Object.freeze([3, 1, 2])), (a, b) => (a - b) | 0)), ",", (n) => n.toString()));
/** @type {readonly string[]} */
const ks = Object.freeze(["one", "two", "six"]);
/** @type {Map<string, number>} */
const m = mapConstructor(/** @type {any} */ (Object.freeze([pairConstructor("one", 1), pairConstructor("six", 2)])));
/** @type {number[]} */
const safeBuilt = mappedToListWith(m, (k, v) => Math.imul(v, 10)).slice();
safeBuilt.push(30);
/** @type {string} */
let t$2;
try {
  t$2 = reduced();
} catch (e$) {
  if (!(e$ instanceof Missing)) throw e$;
  t$2 = "r";
}
/** @type {number} */
let t$3;
try {
  t$3 = sortedByKey().length;
} catch (e$) {
  if (!(e$ instanceof Missing)) throw e$;
  t$3 = -1;
}
console.log(`${t$2} ${t$3}`);
try {
  sortedHere();
} catch (e$) {
  if (!(e$ instanceof Missing)) throw e$;
  console.log("sort failed");
}
try {
  each();
} catch (e$) {
  if (!(e$ instanceof Missing)) throw e$;
  console.log("each failed");
}
try {
  codes();
} catch (e$) {
  if (!(e$ instanceof Missing)) throw e$;
  console.log("codes failed");
}
try {
  entries();
} catch (e$) {
  if (!(e$ instanceof Missing)) throw e$;
  console.log("entries failed");
}
/** @type {number} */
let t$4;
try {
  t$4 = listed().length;
} catch (e$) {
  if (!(e$ instanceof Missing)) throw e$;
  t$4 = -2;
}
/** @type {number} */
let t$5;
try {
  t$5 = built().length;
} catch (e$) {
  if (!(e$ instanceof Missing)) throw e$;
  t$5 = -3;
}
console.log(`${t$4} ${t$5} ${listedJoin(/** @type {number[]} */ (safeBuilt), ",", (n) => n.toString())}`);
/** @type {Holder} */
const held = new Holder(((k) => 4), "four");
/** @type {Holder | null} */
let heldTwo;
try {
  heldTwo = holding("two");
} catch (e$) {
  if (!(e$ instanceof Missing)) throw e$;
  heldTwo = null;
}
/** @type {Holder | null} */
let heldSix;
try {
  heldSix = holding("six");
} catch (e3) {
  if (!(e3 instanceof Missing)) throw e3;
  console.log(`missing ${e3.key}`);
  heldSix = null;
}
console.log(`${held.n} ${(heldTwo == null ? null : heldTwo.n) ?? -1} ${(heldSix == null ? null : heldSix.n) ?? -1}`);
/** @type {readonly number[]} */
const bumped = listedMap(/** @type {number[]} */ (Object.freeze([1, 2])), safe);
/** @type {readonly number[]} */
const twice = mapTwice(Object.freeze([1, 2]), safe);
/** @type {readonly number[]} */
let failed;
try {
  failed = mapTwice(Object.freeze([1, 2]), upToTwo);
} catch (e4) {
  if (!(e4 instanceof Missing)) throw e4;
  console.log(`missing ${e4.key}`);
  failed = Object.freeze([]);
}
console.log(`${listedJoin(/** @type {number[]} */ (bumped), ",", (n) => n.toString())} ${listedJoin(/** @type {number[]} */ (twice), ",", (n) => n.toString())} ${failed.length}`);
/** @type {readonly Step[]} */
const stepList = Object.freeze([plusOne, ((n) => Math.imul(n, 2))]);
/** @type {Step[]} */
const stepBuilder = [];
stepBuilder.push(plusOne);
addStep(stepBuilder, (n) => Math.imul(n, 10));
console.log(`steps ${runSteps(stepList, 3)} ${runSteps(listBuilderToList(stepBuilder), 1)} ${stepBuilder.length}`);
/** @type {Step[]} */
const failingSteps = [];
addStep(failingSteps, (n) => (find("three") + n) | 0);
/** @type {number} */
let stepsFailed;
try {
  stepsFailed = runSteps(listBuilderToList(failingSteps), 0);
} catch (e5) {
  if (!(e5 instanceof Missing)) throw e5;
  console.log(`missing ${e5.key}`);
  stepsFailed = -1;
}
const firstPlain = listedGet(stepBuilder, 0);
/** @type {Step} */
const backToStep = firstPlain;
/** @type {(arg0: number) => number} */
const asMapper = firstPlain;
/** @type {readonly number[]} */
const mappedOnce = listedMap(/** @type {number[]} */ (Object.freeze([1, 2])), firstPlain);
/** @type {readonly number[]} */
const mappedKept = listedMap(/** @type {number[]} */ (Object.freeze([3])), asMapper);
const mapperPlain = asMapper;
console.log(`converted ${firstPlain(1)} ${applyPlain(firstPlain, 2)} ${backToStep(3)} ${runSteps(Object.freeze([backToStep, firstPlain]), 0)} ${stepsFailed}`);
console.log(`mapped ${listedJoin(/** @type {number[]} */ (mappedOnce), ",", (n) => n.toString())} ${listedGet(/** @type {number[]} */ (mappedKept), 0)} ${applyPlain(mapperPlain, 5)}`);
/** @type {string} */
let allKeyed;
try {
  allKeyed = keyed("one+two");
} catch (e$) {
  if (!(e$ instanceof Missing)) throw e$;
  allKeyed = "?";
}
/** @type {string} */
let noneKeyed;
try {
  noneKeyed = keyed("one+six+ten");
} catch (e6) {
  if (!(e6 instanceof Missing)) throw e6;
  noneKeyed = `missing ${e6.key}`;
}
const plain = new Regex(/** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("o")))).replace("two", (m) => "0");
console.log(`${allKeyed} ${noneKeyed} ${plain} ${new Regex(/** @type {RegexNode} */ (/** @type {unknown} */ (new CodePoints("w")))).replace("two", bracketed)}`);
