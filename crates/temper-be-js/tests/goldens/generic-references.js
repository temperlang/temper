import {
  float64ToString,
  listedGet,
  listedJoin,
  listedMap,
  mapConstructor,
  mappedGetOr,
  pairConstructor,
  type,
} from "@temperlang/core";

/**
 * @template T
 * @param {T} x
 * @returns {T}
 */
export function identity(x) {
  return x;
}

/**
 * @template T
 * @param {T | null} x
 * @returns {boolean}
 */
export function isPresent(x) {
  return x != null;
}

/**
 * @template A
 * @template B
 * @param {A} a
 * @param {B} b
 * @returns {import("@temperlang/core/pair.js").Pair<A, B>}
 */
function pairOf(a, b) {
  return pairConstructor(a, b);
}

/**
 * @template T
 * @param {T} x
 * @returns {readonly T[]}
 */
export function single(x) {
  return Object.freeze([x]);
}

/**
 * @template T
 * @returns {readonly T[]}
 */
export function nothing() {
  return Object.freeze([]);
}

/**
 * @param {IntOp} f
 * @param {number} x
 * @returns {number}
 */
function apply(f, x) {
  return f(x);
}

/**
 * @template T
 * @param {(arg0: T) => T} f
 * @param {T} x
 * @returns {T}
 */
function twice(f, x) {
  return f(f(x));
}

/**
 * @template T
 * @returns {(arg0: T) => T}
 */
function sameOf() {
  return (item) => identity(item);
}

/**
 * @template T
 * @param {readonly T[]} xs
 * @returns {readonly T[]}
 */
function keepAll(xs) {
  /**
   * @param {T} item
   * @returns {T}
   */
  function f(item) {
    return identity(item);
  }
  return listedMap(/** @type {T[]} */ (xs), f);
}

/**
 * @param {((arg0: number) => number) | null} f
 * @param {number} x
 * @returns {number}
 */
function orLess(f, x) {
  if (f != null) {
    return f(x);
  } else {
    return -1;
  }
}

/**
 * @param {number} n
 * @returns {number}
 */
function incr(n) {
  return (n + 1) | 0;
}

/**
 * @param {(arg0: number) => number} f
 * @param {number} x
 * @returns {number}
 */
function lifted(f, x) {
  return f(x);
}

/**
 * @template T
 * @param {boolean} keep
 * @returns {((arg0: T) => T) | null}
 */
function maybeOf(keep) {
  if (keep) {
    return (item) => identity(item);
  } else {
    return null;
  }
}

/**
 * @template T
 * @returns {readonly ((arg0: T) => T)[]}
 */
function allOf() {
  return Object.freeze([((item) => identity(item)), ((item2) => identity(item2))]);
}

function nestedRoles() {
  /** @type {(arg0: number) => number} */
  const plus = incr;
  /** @type {readonly ((arg0: number) => number)[]} */
  const ops = Object.freeze([plus, ofInt, incr]);
  /** @type {(arg0: number) => number} */
  const first = listedGet(/** @type {((arg0: number) => number)[]} */ (ops), 0);
  /** @type {Map<string, (arg0: number) => number>} */
  const byName = mapConstructor(/** @type {any} */ (Object.freeze([pairConstructor("plus", plus), pairConstructor("same", ofInt)])));
  /** @type {(arg0: number) => number} */
  const fallback = mappedGetOr(byName, "none", plus);
  /** @type {readonly ((arg0: number) => number)[]} */
  const fromList = allOf();
  /** @type {((arg0: number) => number) | null} */
  const maybeInt = maybeOf(true);
  /** @type {((arg0: number) => number) | null} */
  const noneInt = maybeOf(false);
  /** @type {((arg0: number) => number) | null} */
  const mine = plus;
  /** @type {Pack<number>} */
  const pack = new Pack(Object.freeze([plus]), null);
  pack.last = plus;
  /** @type {Box<(arg0: number) => number>} */
  const held = new Box(plus);
  /** @type {Cell<(arg0: number) => number>} */
  const cell = new Cell(ofInt);
  cell.value = plus;
  /**
   * @param {(arg0: number) => number} f
   * @returns {number}
   */
  function lift(f) {
    return f(30);
  }
  /**
   * @param {(arg0: number) => number} f2
   * @returns {number}
   */
  function liftNamed(f2) {
    return f2(31);
  }
  /** @returns {(arg0: number) => number} */
  function give() {
    return plus;
  }
  /** @type {readonly number[]} */
  const ones = listedMap(/** @type {((arg0: number) => number)[]} */ (ops), (f3) => f3(1));
  let total = 0;
  const length = ops.length;
  let i = 0;
  while (i < length) {
    /** @type {(arg0: number) => number} */
    const f4 = listedGet(/** @type {((arg0: number) => number)[]} */ (ops), i);
    i = (i + 1) | 0;
    total = (total + f4(2)) | 0;
  }
  console.log(`nested ${listedGet(/** @type {((arg0: number) => number)[]} */ (ops), 1)(20)} ${first(21)} ${lifted(listedGet(/** @type {((arg0: number) => number)[]} */ (ops), 2), 22)} ${mappedGetOr(byName, "plus", ofInt)(23)} ${fallback(24)} ${listedGet(/** @type {((arg0: number) => number)[]} */ (fromList), 0)(25)}`);
  console.log(`nested ${orLess(maybeInt, 26)} ${orLess(noneInt, 27)} ${orLess(mine, 28)} ${listedGet(/** @type {((arg0: number) => number)[]} */ (pack.fs), 0)(29)} ${orLess(pack.last, 30)} ${held.value(33)} ${lifted(held.value, 34)}`);
  console.log(`nested ${lift(plus)} ${liftNamed(plus)} ${give()(32)} ${listedJoin(/** @type {number[]} */ (ones), ",", (n) => n.toString())} ${total} ${cell.value(35)} ${listedGet(/** @type {((arg0: number) => number)[]} */ (single(plus)), 0)(40)}`);
}

/**
 * @template T
 * @callback Same
 * @param {T} x
 * @returns {T}
 */

/**
 * @callback IntOp
 * @param {number} x
 * @returns {number}
 */

/** @template T */
class Box extends /* @__PURE__ */ type() {
  /** @type {T} */
  #value;

  /** @param {T} value */
  constructor(value) {
    super();
    this.#value = value;
  }

  /** @returns {T} */
  get value() {
    return this.#value;
  }

  /**
   * @template U
   * @param {U} other
   * @returns {import("@temperlang/core/pair.js").Pair<T, U>}
   */
  pairWith(other) {
    return pairConstructor(this.#value, other);
  }

  /**
   * @template R
   * @param {(arg0: T) => R} f
   * @returns {Box<R>}
   */
  mapped(f) {
    return new Box(f(this.#value));
  }

  /** @returns {(arg0: T) => T} */
  selfMapper() {
    return (item) => identity(item);
  }

  /**
   * @template U
   * @returns {(arg0: U) => import("@temperlang/core/pair.js").Pair<T, U>}
   */
  pairer() {
    return (item) => this.pairWith(item);
  }
}

class Boxes extends /* @__PURE__ */ type() {
  /**
   * @template U
   * @param {U} x
   * @returns {Box<U>}
   */
  static wrap(x) {
    return new Box(x);
  }
}

class Holder extends /* @__PURE__ */ type() {
  /** @type {IntOp} */
  #op;
  /** @type {Same<string>} */
  #same;

  /**
   * @param {{ op: IntOp, same: Same<string> }} props
   * @returns {Holder}
   */
  static new(props) {
    return new Holder(props.op, props.same);
  }

  /**
   * @param {IntOp} op
   * @param {Same<string>} same
   */
  constructor(op, same) {
    super();
    this.#op = op;
    this.#same = same;
  }

  /** @returns {IntOp} */
  get op() {
    return this.#op;
  }

  /** @returns {Same<string>} */
  get same() {
    return this.#same;
  }
}

/** @template T */
class Twin extends /* @__PURE__ */ type() {
  /** @type {(arg0: T) => T} */
  #f;

  /** @param {(arg0: T) => T} f */
  constructor(f) {
    super();
    this.#f = f;
  }

  /** @returns {(arg0: T) => T} */
  get f() {
    return this.#f;
  }
}

/** @template T */
class Pack extends /* @__PURE__ */ type() {
  /** @type {readonly ((arg0: T) => T)[]} */
  #fs;
  /** @type {((arg0: T) => T) | null} */
  #last;

  /**
   * @template T
   * @param {{ fs: readonly ((arg0: T) => T)[], last: ((arg0: T) => T) | null }} props
   * @returns {Pack<T>}
   */
  static new(props) {
    return new Pack(props.fs, props.last);
  }

  /**
   * @param {readonly ((arg0: T) => T)[]} fs
   * @param {((arg0: T) => T) | null} last
   */
  constructor(fs, last) {
    super();
    this.#fs = fs;
    this.#last = last;
  }

  /** @returns {readonly ((arg0: T) => T)[]} */
  get fs() {
    return this.#fs;
  }

  /** @returns {((arg0: T) => T) | null} */
  get last() {
    return this.#last;
  }

  /** @param {((arg0: T) => T) | null} value */
  set last(value) {
    this.#last = value;
  }
}

/** @template T */
class Cell extends /* @__PURE__ */ type() {
  /** @type {T} */
  #value;

  /** @param {T} value */
  constructor(value) {
    super();
    this.#value = value;
  }

  /** @returns {T} */
  get value() {
    return this.#value;
  }

  /** @param {T} value */
  set value(value) {
    this.#value = value;
  }
}

/**
 * @callback IntLift
 * @param {(arg0: number) => number} f
 * @returns {number}
 */

/** @type {(arg0: string) => string} */
const m = (item) => identity(item);
/** @type {IntOp} */
const op = (x) => identity(x);
/** @type {(arg0: number) => boolean} */
const present = (item) => isPresent(item);
/** @type {(arg0: string, arg1: number) => import("@temperlang/core/pair.js").Pair<string, number>} */
const pairs2 = (key, value) => pairOf(key, value);
/** @type {(arg0: number) => readonly number[]} */
const one = (item) => single(item);
/** @type {() => readonly string[]} */
const none = () => nothing();
/** @type {(arg0: number) => number} */
const explicit = (item) => identity(item);
/** @type {((arg0: number) => number) | null} */
const maybe = (item) => identity(item);
console.log(`lets ${m("a")} ${op(1)} ${present(2)} ${pairs2("k", 3).key} ${listedGet(/** @type {number[]} */ (one(4)), 0)} ${none().length} ${explicit(5)} ${orLess(maybe, 6)}`);
const holder = /* @__PURE__ */ new Holder(((x) => identity(x)), ((x) => identity(x)));
/** @type {readonly IntOp[]} */
const ops = /* @__PURE__ */ Object.freeze([((x) => identity(x)), op]);
console.log(`places ${apply((x) => identity(x), 7)} ${holder.op(8)} ${holder.same("h")} ${listedGet(/** @type {IntOp[]} */ (ops), 0)(9)} ${sameOf()(10)} ${twice((item) => identity(item), 11)}`);
/** @type {(arg0: number) => number} */
const ofInt = sameOf();
/** @type {(arg0: number) => number} */
const boxed = new Box(4).selfMapper();
/** @type {Twin<number>} */
const twin = /* @__PURE__ */ new Twin(ofInt);
/** @type {(arg0: number) => number} */
const fromField = twin.f;
console.log(`instantiated ${ofInt(13)} ${boxed(14)} ${twin.f(15)} ${fromField(16)} ${twice(sameOf(), 17)} ${float64ToString(new Box(2.5).selfMapper()(1.5))}`);
/** @type {readonly number[]} */
const ns = /* @__PURE__ */ Object.freeze([1, 2, 3]);
/** @type {readonly number[]} */
const same = listedMap(/** @type {number[]} */ (ns), (item) => identity(item));
/** @type {readonly string[]} */
const kept = keepAll(Object.freeze(["x", "y"]));
/** @type {readonly Box<number>[]} */
const wrapped = listedMap(/** @type {number[]} */ (ns), (item) => Boxes.wrap(item));
console.log(`generic calls ${listedJoin(/** @type {number[]} */ (same), ",", (n) => n.toString())} ${listedJoin(/** @type {string[]} */ (kept), ",", (s) => s)} ${listedGet(/** @type {Box<number>[]} */ (wrapped), 2).value}`);
/** @type {Same<string>} */
const s = (x) => identity(x);
/** @type {(arg0: string) => string} */
const back = s;
/** @type {Same<number>} */
const direct = (arg0) => identity(arg0);
/** @type {Same<boolean>} */
const inferred = (arg0) => identity(arg0);
console.log(`converted ${back("b")} ${direct(12)} ${inferred(true)}`);
/** @type {(arg0: number) => Box<number>} */
const wrap = (item) => Boxes.wrap(item);
/** @type {Box<string>} */
const box = /* @__PURE__ */ new Box("v");
/** @type {(arg0: number) => import("@temperlang/core/pair.js").Pair<string, number>} */
let t$0;
{
  /** @type {Box<string>} */
  const receiver = box;
  t$0 = (item) => receiver.pairWith(item);
}
/** @type {(arg0: number) => import("@temperlang/core/pair.js").Pair<string, number>} */
const pairs = t$0;
/** @type {(arg0: boolean) => import("@temperlang/core/pair.js").Pair<string, boolean>} */
const pairer = box.pairer();
console.log(`methods ${wrap(13).value} ${Boxes.wrap(14).value} ${pairs(15).key}${pairs(15).value} ${box.pairWith(16).value} ${box.mapped((item) => identity(item)).value} ${box.selfMapper()("w")} ${pairer(true).value}`);
nestedRoles();
