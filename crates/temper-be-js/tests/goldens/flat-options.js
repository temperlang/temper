import {
  empty,
  listedFilter,
  listedGet,
  listedJoin,
  listedMap,
  listedReduceFrom,
  panic,
  type,
} from "@temperlang/core";

/**
 * @template U
 * @param {readonly U[]} ls
 * @returns {U | null}
 */
function firstOrNull(ls) {
  if (!ls.length) {
    return null;
  } else {
    return listedGet(/** @type {U[]} */ (ls), 0);
  }
}

/**
 * @template {Named} U
 * @param {U} u
 * @returns {string}
 */
function notNull(u) {
  return `${true} ${false} ${u.name}`;
}

/**
 * @template {Named} U
 * @param {U} u
 * @param {U} fallback
 * @returns {string}
 */
function nameOr(u, fallback) {
  return `${u.name}/${fallback.name}`;
}

/**
 * @template {Named} U
 * @param {U} u
 * @returns {string | null}
 */
function nameOf(u) {
  {
    return u.name;
  }
}

/**
 * @template {Named} U
 * @param {U} u
 * @param {string} fallback
 * @returns {string}
 */
function nameOrElse(u, fallback) {
  return `${u.name}/${fallback}`;
}

/**
 * @template {Named} U
 * @param {U} u
 * @returns {string}
 */
function heldName(u) {
  const name = u.name;
  const empty_ = !name;
  return `${true} ${empty_} ${u.name}`;
}

/**
 * @template {Named} U
 * @param {U} u
 * @param {string} fallback
 * @returns {string}
 */
function keptName(u, fallback) {
  const declared = u.name;
  /** @type {string | null} */
  let changing = u.name;
  if (fallback === "x") {
    changing = null;
  }
  const first = declared == null ? fallback : declared;
  return `${first} ${(changing == null ? fallback : changing) ?? "null"}`;
}

/**
 * @param {number} i
 * @param {number} j
 * @returns {number}
 */
function sumOr(i, j) {
  return (i + j) | 0;
}

/** @returns {number} */
function counted() {
  console.log("counted");
  return 1;
}

/** @returns {boolean} */
function isCounted() {
  /** @type {boolean} */
  let t$0;
  {
    counted();
    t$0 = true;
  }
  return t$0;
}

/**
 * @template V
 * @param {V | null} a
 * @param {V | null} b
 * @returns {V | null}
 */
function eitherOr(a, b) {
  if (a != null) {
    return a;
  } else {
    return b;
  }
}

/**
 * @template V
 * @param {V | null} x
 * @returns {boolean}
 */
function isNull(x) {
  return x == null;
}

/**
 * @template V
 * @param {V | null} x
 * @param {V | null} y
 * @returns {V | null}
 */
function orElse(x, y) {
  {
    if (x == null) {
      return y;
    } else {
      return x;
    }
  }
}

/**
 * @template U
 * @template {U} T
 * @param {readonly (T | null)[]} ls
 * @returns {U}
 */
function firstNonNull(ls) {
  {
    const length = ls.length;
    let i = 0;
    while (i < length) {
      const el = listedGet(/** @type {(T | null)[]} */ (ls), i);
      i = (i + 1) | 0;
      if (el != null) {
        return el;
      }
    }
  }
  panic();
}

/**
 * @template {Titled & Sized} V
 * @param {V | null} v
 * @returns {string}
 */
function describe(v) {
  if (v != null) {
    return `${v.title()}: ${v.size()}`;
  } else {
    return "none";
  }
}

/**
 * @template {Titled} W
 * @template {W & Sized} V
 * @param {V | null} v
 * @returns {string}
 */
function describeBoth(v) {
  if (v != null) {
    return `${v.title()} ${v.size()}`;
  } else {
    return "none";
  }
}

/**
 * @template {Sized & Labeled} U
 * @param {U} u
 * @returns {string}
 */
function label(u) {
  return u.toString();
}

/**
 * @template {Sized & Labeled} U
 * @template {U} W
 * @param {W} w
 * @returns {string}
 */
function labelVia(w) {
  return w.toString();
}

/**
 * @template {Sized & Labeled} V
 * @param {V | null} v
 * @returns {string}
 */
function maybeLabel(v) {
  return v == null ? "null" : v.toString();
}

/**
 * @template T
 * @template {T} W
 * @template {W} X
 * @param {T} t
 * @param {W} w
 * @param {X} x
 * @returns {readonly T[]}
 */
function chain(t, w, x) {
  return Object.freeze([t, w, x]);
}

/**
 * @template {W} X
 * @template {T} W
 * @template T
 * @param {X} x
 * @param {W} w
 * @param {T} t
 * @returns {readonly T[]}
 */
function forward(x, w, t) {
  return Object.freeze([t, w, x]);
}

/**
 * @template S
 * @template T
 * @template {S & T} W
 * @param {S} s
 * @param {T} t
 * @param {W} w
 * @returns {number}
 */
function sides(s, t, w) {
  /** @type {readonly S[]} */
  const ss = Object.freeze([s, w]);
  /** @type {readonly T[]} */
  const ts = Object.freeze([t, w]);
  return (ss.length + ts.length) | 0;
}

/**
 * @param {string | null} w
 * @returns {string}
 */
function orNull(w) {
  {
    if (w == null) {
      return "null";
    } else {
      return w;
    }
  }
}

/**
 * @template T
 * @param {T} a
 * @param {T} b
 * @returns {readonly T[]}
 */
function listOf2(a, b) {
  return Object.freeze([a, b]);
}

/**
 * @template T
 * @param {readonly T[]} ls
 * @returns {T}
 */
function lastOf(ls) {
  const last = listedGet(/** @type {T[]} */ (ls), (ls.length - 1) | 0);
  return last;
}

/**
 * @template T
 * @param {T} t
 * @returns {T}
 */
function identity(t) {
  return t;
}

/**
 * @template T
 * @param {T} t
 * @returns {T}
 */
function relay(t) {
  return identity(identity(t));
}

/**
 * @template V
 * @param {V | null} x
 * @param {V | null} [y]
 * @returns {V | null}
 */
function withDefault(x, y) {
  y ??= x;
  return y;
}

/**
 * @template U
 * @param {U} x
 * @param {U | null} [y]
 * @returns {readonly U[]}
 */
function pairWith(x, y) {
  y ??= x;
  return Object.freeze([x, y]);
}

/**
 * @param {number | null} a
 * @param {number | null} b
 * @returns {number | null}
 */
function eitherInt(a, b) {
  {
    if (a == null) {
      return b;
    } else {
      return a;
    }
  }
}

export class Named extends type() {
  /** @type {string} */
  #name;

  /** @param {string} name */
  constructor(name) {
    super();
    this.#name = name;
  }

  /** @returns {string} */
  get name() {
    return this.#name;
  }
}

export class Titled extends type() {
  /** @type {() => string} */
  title = /** @type {any} */ (undefined);
}

export class Sized extends type() {
  /** @type {() => number} */
  size = /** @type {any} */ (undefined);
}

export class Crate extends type(Titled, Sized) {
  /** @returns {string} */
  title() {
    return "crate";
  }

  /** @returns {number} */
  size() {
    return 3;
  }
}

export class Labeled extends type() {
  /** @type {() => string} */
  toString = /** @type {any} */ (undefined);
}

export class Tin extends type(Sized, Labeled) {
  /** @returns {number} */
  size() {
    return 1;
  }

  /** @returns {string} */
  toString() {
    return "tin";
  }
}

/** @template T */
export class Box extends type() {
  /** @type {T} */
  #item;

  /** @param {T} item */
  constructor(item) {
    super();
    this.#item = item;
  }

  /** @returns {T} */
  get item() {
    return this.#item;
  }

  /** @returns {T} */
  get() {
    return this.#item;
  }
}

/** @template V */
class Cell extends type() {
  /** @type {V | null} */
  #held;

  /** @param {V | null} held */
  constructor(held) {
    super();
    this.#held = held;
  }

  /** @returns {V | null} */
  get held() {
    return this.#held;
  }

  /** @param {V | null} value */
  set held(value) {
    this.#held = value;
  }

  /**
   * @param {V | null} v
   * @returns {V | null}
   */
  swap(v) {
    const old = this.#held;
    this.#held = v;
    return old;
  }
}

console.log(`${firstOrNull(Object.freeze([])) ?? "null"} ${firstOrNull(Object.freeze(["foo"])) ?? "null"}`);
/** @type {readonly Named[]} */
const noNameds = Object.freeze([]);
const oneNamed = firstOrNull(Object.freeze([new Named("n")]));
/** @type {string | null} */
let t$1;
{
  const subject2 = firstOrNull(noNameds);
  t$1 = subject2 == null ? null : subject2.name;
}
console.log(`${t$1 ?? "none"} ${(oneNamed == null ? null : oneNamed.name) ?? "none"} ${firstOrNull(Object.freeze([3])) ?? -1}`);
console.log(`${notNull(new Named("n"))} ${nameOr(new Named("o"), new Named("p"))} ${nameOf(new Named("q")) ?? "none"} ${nameOrElse(new Named("r"), "s")}`);
console.log(`${heldName(new Named("t"))} ${keptName(new Named("v"), "v")} ${keptName(new Named("w"), "x")}`);
console.log(`${sumOr(1, 2)} ${isCounted()}`);
console.log(`${eitherOr(null, "b") ?? "null"} ${eitherOr("a", "b") ?? "null"} ${eitherOr(null, null) ?? -1}`);
console.log(`${isNull(null)} ${isNull("a")} ${isNull("a")}`);
console.log(`${isNull(null)} ${isNull(1)} ${isNull(1)}`);
console.log(`${isNull(null)} ${isNull(new Named("n"))}`);
console.log(`${orElse(null, "y") ?? "null"} ${orElse("x", "y") ?? "null"} ${orElse(null, 2) ?? -1}`);
console.log(`firstNonNull: ${/** @type {string} */ (firstNonNull(Object.freeze([null, null, "foo", "bar"])))}`);
/** @type {readonly (number | null)[]} */
const maybeInts = Object.freeze([null, 4]);
console.log(`${(/** @type {number} */ (firstNonNull(maybeInts)) + 1) | 0} ${/** @type {Named} */ (firstNonNull(Object.freeze([new Named("m")]))).name}`);
console.log(`${describe(new Crate())} ${describe(null)} ${describeBoth(new Crate())}`);
console.log(`${label(new Tin())} ${labelVia(new Tin())} ${maybeLabel(null)} ${maybeLabel(new Tin())}`);
const noInt = /** @type {number | null} */ (null);
/** @type {readonly (number | null)[]} */
const chained = chain(noInt, 1, 2);
/** @type {readonly (number | null)[]} */
const forwards = forward(3, 4, noInt);
const written = sides(noInt, noInt, 5);
const inferred = sides(noInt, noInt, 6);
const nulled = sides(/** @type {number | null} */ (null), noInt, 7);
console.log(`${chained.length} ${listedGet(/** @type {(number | null)[]} */ (chained), 0) ?? -1} ${listedGet(/** @type {(number | null)[]} */ (forwards), 2) ?? -1} ${written} ${inferred} ${nulled}`);
/** @type {readonly (string | null)[]} */
const words = Object.freeze(["a", null, "c"]);

/**
 * @param {string | null} w
 * @returns {string | null}
 */
function fn(w) {
  if (w == null) {
    return null;
  } else {
    return `${w}!`;
  }
}

/** @type {readonly (string | null)[]} */
const marked = listedMap(/** @type {(string | null)[]} */ (words), fn);
const shown = listedJoin(/** @type {(string | null)[]} */ (marked), ",", orNull);
const noWord = /** @type {string | null} */ (null);

/**
 * @param {string | null} acc
 * @param {string | null} w
 * @returns {string | null}
 */
function fn2(acc, w) {
  {
    if (w == null) {
      return acc;
    } else {
      return w;
    }
  }
}

const lastWord = listedReduceFrom(/** @type {(string | null)[]} */ (words), noWord, fn2);
/** @type {readonly (string | null)[]} */
const present = listedFilter(/** @type {(string | null)[]} */ (words), (w) => w != null);
console.log(`${shown} ${lastWord == null ? "null" : lastWord} ${present.length} ${/** @type {string} */ (firstNonNull(marked))}`);
/** @type {readonly (string | null)[]} */
const maybes = listOf2(/** @type {string | null} */ (null), "a");
console.log(`${maybes.length} ${lastOf(maybes) ?? "null"} ${lastOf(listOf2(1, /** @type {number | null} */ (null))) ?? -1} ${lastOf(listOf2(2, 3))}`);
/** @type {readonly {}[]} */
const empties = listOf2(empty(), empty());
const maybeEmpty = eitherOr(null, empty());
console.log(`${empties.length} ${maybeEmpty != null} ${firstOrNull(Object.freeze([])) == null} ${isNull(empty())}`);
/** @type {readonly (string | null)[]} */
const firsts = listOf2(firstOrNull(Object.freeze(["p"])), firstOrNull(Object.freeze([])));
console.log(`${firsts.length} ${relay(listedGet(/** @type {(string | null)[]} */ (firsts), 0)) ?? "null"} ${relay(listedGet(/** @type {(string | null)[]} */ (firsts), 1)) ?? "null"} ${listedGet(/** @type {(string | null)[]} */ (firsts), 1) == null}`);
console.log(eitherOr(firstOrNull(Object.freeze([])), firstOrNull(Object.freeze(["q"]))) ?? "null");
/** @type {Box<string | null>} */
const boxed = new Box(null);
/** @type {Box<string | null>} */
const innerBox = new Box(firstOrNull(Object.freeze(["r"])));
/** @type {Box<Box<string | null>>} */
const boxedBox = new Box(innerBox);
console.log(`${boxed.get() ?? "null"} ${boxedBox.get().get() ?? "null"}`);
const noString = /** @type {string | null} */ (null);
console.log(`${withDefault("a", noString) ?? "null"} ${withDefault("a", "b") ?? "null"} ${withDefault("a") ?? "null"}`);
console.log(`${withDefault(1, null) ?? -1} ${withDefault("c") ?? "null"}`);
/** @type {readonly string[]} */
const dd = pairWith("d");
/** @type {readonly string[]} */
const de = pairWith("d", "e");
/** @type {readonly string[]} */
const df = pairWith("f", null);
console.log(`${listedGet(/** @type {string[]} */ (dd), 0)}${listedGet(/** @type {string[]} */ (dd), 1)} ${listedGet(/** @type {string[]} */ (de), 0)}${listedGet(/** @type {string[]} */ (de), 1)} ${listedGet(/** @type {string[]} */ (df), 0)}${listedGet(/** @type {string[]} */ (df), 1)}`);
/** @type {readonly Cell<number>[]} */
const cells = Object.freeze([new Cell(0), new Cell(1)]);
listedGet(/** @type {Cell<number>[]} */ (cells), 0).held = null;
const old = listedGet(/** @type {Cell<number>[]} */ (cells), 1).swap(null);
/** @type {readonly (number | null)[]} */
const heldNow = listedMap(/** @type {Cell<number>[]} */ (cells), (c) => c.held);
console.log(`${old == null ? -1 : old} ${listedGet(/** @type {Cell<number>[]} */ (cells), 1).held ?? -1} ${heldNow.length} ${eitherInt(null, 3) ?? -1} ${lastOf(listOf2(2, /** @type {number | null} */ (null))) ?? -1}`);
/** @type {readonly (string | null)[]} */
const nothing = Object.freeze([null]);
console.log("before");
console.log(/** @type {string} */ (firstNonNull(nothing)));
console.log("after");
