import {
  listBuilderSet,
  listBuilderToList,
  listedFilter,
  listedGet,
  listedJoin,
  listedSlice,
  mapConstructor,
  mappedForEach,
  modIntInt,
  pairConstructor,
  requireNotNull,
  type,
} from "@temperlang/core";

/**
 * @template T
 * @param {readonly T[]} ls
 * @returns {T | null}
 */
export function firstOrNull(ls) {
  if (!ls.length) {
    return null;
  } else {
    return listedGet(/** @type {T[]} */ (ls), 0);
  }
}

/**
 * @template T
 * @param {T} x
 * @param {T | null} [y]
 * @returns {T}
 */
export function withDefault(x, y) {
  y ??= x;
  return y;
}

/**
 * @template A
 * @template {Named} B
 * @param {A} a
 * @returns {import("@temperlang/core/pair.js").Pair<A, B | null>}
 */
function halfNamed(a) {
  return pairConstructor(a, null);
}

/**
 * @template T
 * @param {T | null} x
 * @returns {T}
 */
function known(x) {
  return requireNotNull(x);
}

/**
 * @param {number} n
 * @returns {number | null}
 */
function positive(n) {
  if (n > 0) {
    return n;
  } else {
    return null;
  }
}

/**
 * @template T
 * @param {T} x
 * @param {readonly (T | null)[]} ls
 * @returns {T}
 */
export function pick(x, ls) {
  {
    const subject = listedGet(/** @type {(T | null)[]} */ (ls), 0);
    if (subject == null) {
      return x;
    } else {
      return subject;
    }
  }
}

/**
 * @template T
 * @param {T} x
 * @param {(arg0: T) => T | null} f
 * @returns {T}
 */
export function tryMap(x, f) {
  {
    const subject = f(x);
    if (subject == null) {
      return x;
    } else {
      return subject;
    }
  }
}

/**
 * @template TA
 * @template TB
 * @param {TA} a
 * @param {TB} b
 * @returns {import("@temperlang/core/pair.js").Pair<TA, TB | null>}
 */
export function pairUp(a, b) {
  return pairConstructor(a, b);
}

/**
 * @template T
 * @param {readonly (T | null)[]} ls
 * @returns {readonly T[]}
 */
export function compact(ls) {
  /** @type {T[]} */
  const b = [];
  {
    const length = ls.length;
    let i = 0;
    while (i < length) {
      const x = listedGet(/** @type {(T | null)[]} */ (ls), i);
      i = (i + 1) | 0;
      if (x != null) {
        b.push(x);
      }
    }
  }
  return listBuilderToList(b);
}

/** @param {(number | null)[]} b */
export function fill(b) {
  b.push(null);
  b.push(7);
}

/**
 * @param {Map<string, number | null>} m
 * @returns {number}
 */
export function total(m) {
  let n = 0;
  /**
   * @param {string} k
   * @param {number | null} v
   */
  function fn(k, v) {
    if (v != null) {
      n = (n + v) | 0;
    }
  }
  mappedForEach(m, fn);
  return n;
}

/**
 * @template W
 * @param {Box<W>} b
 * @returns {number}
 */
function size(b) {
  return b.all().length;
}

/**
 * @template W
 * @param {W} w
 * @returns {W}
 */
function relay(w) {
  return pick(w, Object.freeze([null]));
}

/**
 * @param {number} i
 * @returns {number | null}
 */
function halve(i) {
  if (modIntInt(i, 2) === 0) {
    return (i / 2) | 0;
  } else {
    return null;
  }
}

/**
 * @param {string} s
 * @returns {string | null}
 */
function dropS(s) {
  if (s === "s") {
    return null;
  } else {
    return s;
  }
}

/**
 * @template T
 * @param {Pile<T>} p
 * @returns {number}
 */
export function present(p) {
  return compact(p.all()).length;
}

/**
 * @param {Holder<number | null>} h
 * @returns {number}
 */
function take(h) {
  {
    const subject = h.get();
    if (subject == null) {
      return 0;
    } else {
      return subject;
    }
  }
}

/** @returns {Holder<number | null>} */
function mk() {
  return /** @type {Holder<number | null>} */ (/** @type {unknown} */ (new Held(3)));
}

/**
 * @template W
 * @param {Held<W>} b
 * @returns {Holder<W | null>}
 */
function up(b) {
  return /** @type {Holder<W | null>} */ (/** @type {unknown} */ (b));
}

/**
 * @param {Holder<number | null>} h
 * @returns {string}
 */
function shown(h) {
  return (h.get() ?? -1).toString();
}

/**
 * @param {number} x
 * @param {IntMaybe} f
 * @returns {number}
 */
export function applyOr(x, f) {
  {
    const subject = f(x);
    if (subject == null) {
      return -1;
    } else {
      return subject;
    }
  }
}

/**
 * @param {number} x
 * @param {(arg0: number) => number | null} f
 * @returns {number}
 */
export function mapIntOr(x, f) {
  {
    const subject = f(x);
    if (subject == null) {
      return -1;
    } else {
      return subject;
    }
  }
}

/**
 * @template T
 * @param {T} x
 * @param {boolean} keep
 * @returns {(arg0: T) => T | null}
 */
export function maker(x, keep) {
  if (keep) {
    return (y) => x;
  } else {
    return (y) => null;
  }
}

/**
 * @param {number} x
 * @param {readonly IntMaybe[]} fs
 * @returns {number}
 */
export function applyAll(x, fs) {
  let sum = 0;
  {
    const length = fs.length;
    let i = 0;
    while (i < length) {
      const f = listedGet(/** @type {IntMaybe[]} */ (fs), i);
      i = (i + 1) | 0;
      sum = (sum + (f(x) ?? -1)) | 0;
    }
  }
  return sum;
}

/**
 * @template T
 * @param {T | null} x
 * @param {readonly Mixed<T>[]} fs
 * @returns {number}
 */
export function applyMixed(x, fs) {
  let sum = 0;
  {
    const length = fs.length;
    let i = 0;
    while (i < length) {
      /** @type {Mixed<T>} */
      const f = listedGet(/** @type {Mixed<T>[]} */ (fs), i);
      i = (i + 1) | 0;
      sum = (sum + (f(x) ?? -1)) | 0;
    }
  }
  return sum;
}

/**
 * @param {number} i
 * @returns {number | null}
 */
function halveOr(i) {
  if (modIntInt(i, 2) === 0) {
    return (i / 2) | 0;
  } else {
    return null;
  }
}

/**
 * @param {string | null} s
 * @returns {number | null}
 */
function sized(s) {
  if (s == null) {
    return null;
  } else {
    return 1;
  }
}

/**
 * @template U
 * @param {readonly (U | null)[]} ls
 * @returns {U | null}
 */
function firstOf(ls) {
  return listedGet(/** @type {(U | null)[]} */ (ls), 0);
}

/**
 * @template U
 * @param {U} x
 * @returns {U}
 */
function same(x) {
  return x;
}

/**
 * @template U
 * @param {(arg0: U | null) => number} f
 * @param {U | null} x
 * @returns {number}
 */
function callWith(f, x) {
  return f(x);
}

/**
 * @param {number} i
 * @returns {IntMaybe | null}
 */
export function makeMaybe(i) {
  if (i > 0) {
    return halveOr;
  } else {
    return null;
  }
}

/**
 * @param {IntMaybe | null} f
 * @returns {number | null}
 */
function onMaybeOr(f) {
  if (f != null) {
    return f(10);
  } else {
    return null;
  }
}

/**
 * @param {IntMaybe | null} f
 * @param {number} x
 * @returns {number}
 */
export function callOr(f, x) {
  if (f == null) {
    return -2;
  }
  {
    const subject = f(x);
    if (subject == null) {
      return -1;
    } else {
      return subject;
    }
  }
}

/**
 * @param {MaybeMaker | null} f
 * @param {number} i
 * @param {number} x
 * @returns {number}
 */
function makeOr(f, i, x) {
  if (f != null) {
    return callOr(f(i), x);
  } else {
    return -3;
  }
}

/**
 * @param {OnMaybeOr | null} f
 * @param {IntMaybe | null} g
 * @returns {number}
 */
function onOr(f, g) {
  if (f == null) {
    return -4;
  }
  {
    const subject = f(g);
    if (subject == null) {
      return -1;
    } else {
      return subject;
    }
  }
}

/**
 * @param {IntMaybe | null} g
 * @returns {number}
 */
function callSix(g) {
  return callOr(g, 6);
}

/**
 * @param {MaybeMaker | null} g
 * @returns {number}
 */
function makeFour(g) {
  return makeOr(g, 1, 4);
}

/**
 * @param {Make<number | null> | null} f
 * @param {number} x
 * @returns {number}
 */
function mapOr(f, x) {
  if (f == null) {
    return -2;
  }
  {
    const subject = f(x);
    if (subject == null) {
      return -1;
    } else {
      return subject;
    }
  }
}

/**
 * @param {number} i
 * @returns {Make<number | null> | null}
 */
function makeMapper(i) {
  if (i > 0) {
    return halveOr;
  } else {
    return null;
  }
}

/**
 * @param {Make<Make<number | null> | null> | null} f
 * @param {number} i
 * @param {number} x
 * @returns {number}
 */
function makeMapOr(f, i, x) {
  if (f != null) {
    return mapOr(f(i), x);
  } else {
    return -3;
  }
}

/**
 * @param {Make<number | null> | null} f
 * @returns {number | null}
 */
function onMapper(f) {
  if (f != null) {
    return f(10);
  } else {
    return null;
  }
}

/**
 * @param {OnOr<Make<number | null> | null> | null} f
 * @param {Make<number | null> | null} g
 * @returns {number}
 */
function onMapOr(f, g) {
  if (f == null) {
    return -4;
  }
  {
    const subject = f(g);
    if (subject == null) {
      return -1;
    } else {
      return subject;
    }
  }
}

/**
 * @param {Make<number | null> | null} g
 * @returns {number}
 */
function mapSix(g) {
  return mapOr(g, 6);
}

/**
 * @template V
 * @param {V | null} a
 * @param {V | null} b
 * @returns {V | null}
 */
export function eitherOr(a, b) {
  if (a != null) {
    return a;
  } else {
    return b;
  }
}

/**
 * @param {Cell<string>} c
 * @returns {string | null}
 */
function heldNow(c) {
  return c.held;
}

/**
 * @param {readonly number[]} ls
 * @returns {boolean}
 */
export function firstIsNull(ls) {
  return listedGet(/** @type {number[]} */ (ls), 0) == null;
}

/**
 * @template T
 * @param {readonly T[]} ls
 * @param {(arg0: T) => boolean} p
 * @returns {boolean}
 */
function someOf(ls, p) {
  {
    let i = 0;
    while (i < ls.length) {
      if (p(listedGet(/** @type {T[]} */ (ls), i))) {
        return true;
      }
      i = (i + 1) | 0;
    }
  }
  return false;
}

/**
 * @param {readonly number[]} ls
 * @returns {boolean}
 */
export function anyNull(ls) {
  return someOf(ls, (x) => x == null);
}

/**
 * @param {readonly number[]} ls
 * @returns {number}
 */
export function countNulls(ls) {
  return listedFilter(/** @type {number[]} */ (ls), (x) => x == null).length;
}

/**
 * @param {Making<number>} m
 * @returns {boolean}
 */
export function madeNull(m) {
  return m() == null;
}

/** @template T */
export class Slot extends type() {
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
   * @param {boolean} keep
   * @returns {T | null}
   */
  kept(keep) {
    if (keep) {
      return this.#value;
    } else {
      return null;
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

  /** @returns {readonly (T | null)[]} */
  all() {
    return Object.freeze([this.#item, null]);
  }
}

/** @template T */
class Holder extends type() {
  /** @type {() => T} */
  get = /** @type {any} */ (undefined);

  /** @returns {string} */
  name() {
    return "h";
  }
}

/** @template V */
class Mid extends type(Holder) {
  /** @type {() => V} */
  get = /** @type {any} */ (undefined);
  /** @type {() => string} */
  name = /** @type {any} */ (undefined);
}

/** @template T */
class Valued extends type() {
  /** @type {T} */
  value = /** @type {any} */ (undefined);
}

/** @template T */
class Sink extends type() {
  /** @type {(x: T) => void} */
  put = /** @type {any} */ (undefined);
}

/** @template U */
class Held extends type(Holder) {
  /** @type {U} */
  #item;

  /** @param {U} item */
  constructor(item) {
    super();
    this.#item = item;
  }

  /** @returns {U} */
  get item() {
    return this.#item;
  }

  /** @returns {U | null} */
  get() {
    return this.#item;
  }
}

/** @template U */
class Deep extends type(Mid) {
  /** @type {U} */
  #item;

  /** @param {U} item */
  constructor(item) {
    super();
    this.#item = item;
  }

  /** @returns {U} */
  get item() {
    return this.#item;
  }

  /** @returns {U | null} */
  get() {
    return this.#item;
  }
}

class IntBox extends type(Holder) {
  /** @type {number} */
  #item;

  /** @param {number} item */
  constructor(item) {
    super();
    this.#item = item;
  }

  /** @returns {number} */
  get item() {
    return this.#item;
  }

  /** @returns {number | null} */
  get() {
    return this.#item;
  }
}

/** @template {Named} U */
class Shelf extends type(Holder) {
  /** @type {U} */
  #item;

  /** @param {U} item */
  constructor(item) {
    super();
    this.#item = item;
  }

  /** @returns {U} */
  get item() {
    return this.#item;
  }

  /** @returns {U | null} */
  get() {
    return this.#item;
  }
}

/** @template U */
class Empty extends type(Holder) {
  /** @returns {U | null} */
  get() {
    return null;
  }
}

class IntCell extends type(Valued) {
  /** @type {number | null} */
  #value;

  /** @param {number | null} value */
  constructor(value) {
    super();
    this.#value = value;
  }

  /** @returns {number | null} */
  get value() {
    return this.#value;
  }
}

class IntSink extends type(Sink) {
  /** @type {number | null} */
  #last;

  constructor() {
    super();
    this.#last = 0;
  }

  /** @returns {number | null} */
  get last() {
    return this.#last;
  }

  /** @param {number | null} value */
  set last(value) {
    this.#last = value;
  }

  /** @param {number | null} x */
  put(x) {
    this.#last = x;
  }
}

/** @template T */
export class Pile extends type() {
  /** @type {() => readonly (T | null)[]} */
  all = /** @type {any} */ (undefined);
}

/** @template T */
export class Labeled extends type(Pile) {
  /** @type {T} */
  #top;
  /** @type {T} */
  #label;

  /**
   * @template T
   * @param {{ top: T, label: T }} props
   * @returns {Labeled<T>}
   */
  static new(props) {
    return new Labeled(props.top, props.label);
  }

  /**
   * @param {T} top
   * @param {T} label
   */
  constructor(top, label) {
    super();
    this.#top = top;
    this.#label = label;
  }

  /** @returns {T} */
  get top() {
    return this.#top;
  }

  /** @returns {T} */
  get label() {
    return this.#label;
  }

  /** @returns {readonly (T | null)[]} */
  all() {
    return Object.freeze([this.#top, null]);
  }
}

/**
 * @callback IntMaybe
 * @param {number} i
 * @returns {number | null}
 */

/**
 * @callback OnMaybe
 * @param {IntMaybe} f
 * @returns {number | null}
 */

/** @template T */
class Holds extends type() {
  /** @type {(arg0: T) => T | null} */
  #f;

  /** @param {(arg0: T) => T | null} f */
  constructor(f) {
    super();
    this.#f = f;
  }

  /** @returns {(arg0: T) => T | null} */
  get f() {
    return this.#f;
  }
}

/**
 * @template T
 * @callback Mixed
 * @param {T | null} x
 * @returns {number | null}
 */

/**
 * @callback MaybeMaker
 * @param {number} i
 * @returns {IntMaybe | null}
 */

/**
 * @callback OnMaybeOr
 * @param {IntMaybe | null} f
 * @returns {number | null}
 */

/** @template U */
class Pod extends type() {
  /** @type {U} */
  #item;
  /** @type {U | null} */
  #spare;

  /**
   * @template U
   * @param {{ item: U, spare: U | null }} props
   * @returns {Pod<U>}
   */
  static new(props) {
    return new Pod(props.item, props.spare);
  }

  /**
   * @param {U} item
   * @param {U | null} spare
   */
  constructor(item, spare) {
    super();
    this.#item = item;
    this.#spare = spare;
  }

  /** @returns {U} */
  get item() {
    return this.#item;
  }

  /** @returns {U | null} */
  get spare() {
    return this.#spare;
  }
}

/**
 * @template T
 * @callback Make
 * @param {number} i
 * @returns {T}
 */

/**
 * @template T
 * @callback OnOr
 * @param {T} f
 * @returns {number | null}
 */

/** @template U */
class Perch extends type() {
  /** @type {U | null} */
  #held;

  /** @param {U | null} held */
  constructor(held) {
    super();
    this.#held = held;
  }

  /** @returns {U | null} */
  get held() {
    return this.#held;
  }

  /** @param {U | null} value */
  set held(value) {
    this.#held = value;
  }
}

/** @template V */
export class Cell extends type() {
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
}

/**
 * @template R
 * @callback Making
 * @returns {R}
 */

/** @type {readonly string[]} */
const strings = Object.freeze(["a", "b"]);
/** @type {readonly string[]} */
const noStrings = Object.freeze([]);
/** @type {readonly number[]} */
const ints = Object.freeze([1, 2]);
const a = firstOrNull(strings);
const b = firstOrNull(noStrings);
const c = firstOrNull(ints);
console.log(`${a == null} ${b == null} ${c == null}`);
console.log(firstOrNull(Object.freeze(["x"])) ?? "none");
console.log(`${firstOrNull(listedSlice(/** @type {number[]} */ (ints), 1, 2)) ?? -1} ${firstOrNull(Object.freeze([3])) ?? -1}`);
/** @type {Slot<string>} */
const slot = new Slot("s");
console.log(`${slot.kept(true) == null} ${slot.kept(false) == null}`);
console.log(new Slot("s").kept(true) ?? "none");
/** @type {readonly Named[]} */
const nameds = Object.freeze([new Named("m")]);
/** @type {readonly Named[]} */
const noNameds = Object.freeze([]);
const n = firstOrNull(Object.freeze([new Named("n")]));
console.log(`${firstOrNull(nameds) == null} ${firstOrNull(noNameds) == null} ${(n == null ? null : n.name) ?? "none"}`);
/** @type {string | null} */
let t$0;
{
  const subject7 = firstOrNull(noNameds);
  t$0 = subject7 == null ? null : subject7.name;
}
console.log(t$0 ?? "none");
console.log(withDefault("a", "b"));
console.log(withDefault("a"));
console.log(`${withDefault(1)} ${withDefault("c")} ${withDefault(4, 5)}`);
/** @type {import("@temperlang/core/pair.js").Pair<number, Named | null>} */
const halfThree = halfNamed(3);
/** @type {import("@temperlang/core/pair.js").Pair<number, Named | null>} */
const halfMade = halfNamed(9);
console.log(`${halfThree.key} ${halfThree.value == null} ${halfMade.value == null}`);
/** @type {Named} */
let got;
try {
  got = known(halfThree.value);
} catch {
  got = new Named("bubbled");
}
/** @type {number} */
let minus;
try {
  minus = known(positive(0));
} catch {
  minus = -1;
}
console.log(`${known(new Named("n")).name} ${got.name} ${known(2)} ${minus}`);
/** @type {readonly (number | null)[]} */
const someInts = Object.freeze([null, 2]);
/** @type {readonly (string | null)[]} */
const someStrs = Object.freeze(["a", null]);
console.log(`${pick(1, someInts)} ${pick("b", someStrs)} ${relay(6)} ${relay("r")}`);
console.log(`${tryMap(8, halve)} ${tryMap(3, halve)} ${tryMap("s", dropS)} ${tryMap("t", (s) => `${s}!`)}`);
/** @type {Box<number>} */
const box = new Box(4);
/** @type {readonly (number | null)[]} */
const all = box.all();
console.log(`${all.length} ${listedGet(/** @type {(number | null)[]} */ (all), 0) ?? -1} ${listedGet(/** @type {(number | null)[]} */ (all), 1) ?? -1} ${size(new Box("s"))} ${size(box)}`);
/** @type {import("@temperlang/core/pair.js").Pair<number, string | null>} */
const pair = pairUp(1, "x");
console.log(`${pair.key} ${pair.value ?? "none"} ${pairUp("k", 2).value ?? -1}`);
/** @type {(number | null)[]} */
const built = [];
built.push(1);
fill(built);
/** @type {Map<string, number | null>} */
const counts = mapConstructor(/** @type {any} */ (Object.freeze([pairConstructor("a", null), pairConstructor("b", 3)])));
const second = listedGet(built, 1) ?? -1;
const third = listedGet(built, 2) ?? -1;
const gotA = (counts.has("a") ? /** @type {number | null} */ (counts.get("a")) : -1) ?? -2;
console.log(`${compact(someInts).length} ${listedGet(/** @type {string[]} */ (compact(someStrs)), 0)} ${built.length} ${second} ${third} ${compact(listBuilderToList(built)).length} ${total(counts)} ${gotA}`);
/** @type {Holder<number | null>} */
const held = /** @type {Holder<number | null>} */ (/** @type {unknown} */ (new Held(1)));
/** @type {readonly (Holder<number | null>)[]} */
const holders = Object.freeze([/** @type {Holder<number | null>} */ (/** @type {unknown} */ (new Held(4))), /** @type {Holder<number | null>} */ (/** @type {unknown} */ (new IntBox(5))), /** @type {Holder<number | null>} */ (/** @type {unknown} */ (new Empty())), /** @type {Holder<number | null>} */ (/** @type {unknown} */ (new Deep(6)))]);
/** @type {Mid<number | null>} */
const mid = /** @type {Mid<number | null>} */ (/** @type {unknown} */ (new Deep(7)));
/** @type {Holder<number | null>} */
const deep = /** @type {Holder<number | null>} */ (/** @type {unknown} */ (new Deep(8)));
/** @type {Holder<number | null>} */
const nine = /** @type {Holder<number | null>} */ (/** @type {unknown} */ (new Held(9)));
const fromHeld = held.get() ?? 0;
const fromMk = mk().get() ?? 0;
const fromMid = mid.get() ?? 0;
const fromDeep = deep.get() ?? 0;
console.log(`${fromHeld} ${take(/** @type {Holder<number | null>} */ (/** @type {unknown} */ (new Held(2))))} ${fromMk} ${listedJoin(/** @type {(Holder<number | null>)[]} */ (holders), ",", shown)} ${fromMid} ${fromDeep} ${nine.name()}`);
/** @type {Holder<Named | null>} */
const shelved = /** @type {Holder<Named | null>} */ (/** @type {unknown} */ (new Shelf(new Named("sh"))));
/** @type {Holder<string | null>} */
const upped = up(new Held("w"));
/** @type {Valued<number | null>} */
const valued = new IntCell(null);
const sink = new IntSink();
/** @type {Sink<number | null>} */
const asSink = sink;
asSink.put(null);
const wasNull = sink.last == null;
asSink.put(5);
/** @type {Pile<number>} */
const stack = new Labeled(1, 2);
/** @type {string | null} */
let t$1;
{
  const subject20 = shelved.get();
  t$1 = subject20 == null ? null : subject20.name;
}
const shelf = t$1 ?? "none";
const uppedOr = upped.get() ?? "none";
const valuedOr = valued.value ?? -1;
const lastOr = sink.last ?? -1;
const top = listedGet(/** @type {(number | null)[]} */ (stack.all()), 0) ?? -1;
const below = listedGet(/** @type {(number | null)[]} */ (stack.all()), 1) ?? -1;
console.log(`${shelf} ${uppedOr} ${valuedOr} ${wasNull} ${lastOr}`);
console.log(`${top} ${below} ${present(stack)}`);
/** @type {(arg0: number) => number | null} */
const keeps = maker(5, true);
/** @type {(arg0: number) => number | null} */
const drops = maker(5, false);
/** @type {(arg0: number) => number | null} */
const holdsF = new Holds(halveOr).f;
/** @type {readonly IntMaybe[]} */
const maybes = Object.freeze([halveOr, keeps]);
const firstMaybe = listedGet(/** @type {IntMaybe[]} */ (maybes), 0);
const secondMaybe = listedGet(/** @type {IntMaybe[]} */ (maybes), 1);
/** @type {OnMaybe} */
const onMaybe = (f) => f(4);
const fromHeld6 = holdsF(6) ?? -1;
const fromHeld7 = holdsF(7) ?? -1;
const fromFirst = firstMaybe(3) ?? -1;
const fromSecond = secondMaybe(0) ?? -1;
const fromOn = onMaybe(halveOr) ?? -1;
const applied = applyOr(3, halveOr);
console.log(`${applyOr(1, keeps)} ${applyOr(1, drops)} ${fromHeld6} ${fromHeld7}`);
console.log(`${fromFirst} ${fromSecond} ${fromOn} ${applied} ${mapIntOr(6, halveOr)} ${mapIntOr(5, halveOr)}`);
/** @type {readonly Mixed<string>[]} */
const mixeds = Object.freeze([sized, ((s) => null)]);
/** @type {Mixed<string>} */
const firstMixed = listedGet(/** @type {Mixed<string>[]} */ (mixeds), 0);
console.log(`${applyAll(4, maybes)} ${applyAll(3, maybes)} ${applyMixed("a", mixeds)} ${applyMixed(/** @type {string | null} */ (null), mixeds)} ${firstMixed("b") ?? -1}`);
const m2 = firstOf(Object.freeze([halveOr, null]));
const m2none = firstOf(Object.freeze([null, halveOr]));
console.log(`${callOr(m2, 8)} ${callOr(m2, 5)} ${callOr(m2none, 8)}`);
const m3 = same(makeMaybe);
/** @type {Pod<MaybeMaker>} */
const cell = new Pod(makeMaybe, /** @type {MaybeMaker | null} */ (null));
const fromCell = cell.item;
const spare = cell.spare;
console.log(`${callOr(m3(1), 6)} ${callOr(m3(1), 5)} ${callOr(m3(0), 6)} ${makeOr(fromCell, 1, 4)} ${makeOr(spare, 1, 4)}`);
const m4 = firstOf(Object.freeze([makeMaybe, null]));
const m4none = firstOf(Object.freeze([null]));
console.log(`${makeOr(m4, 1, 2)} ${makeOr(m4, 1, 3)} ${makeOr(m4, 0, 2)} ${makeOr(m4none, 1, 2)}`);
const p3 = same(onMaybeOr);
const p4 = firstOf(Object.freeze([onMaybeOr]));
console.log(`${p3(halveOr) ?? -1} ${p3(null) ?? -1} ${onOr(p4, halveOr)} ${onOr(p4, null)} ${onOr(firstOf(Object.freeze([null])), halveOr)}`);
const w2 = callWith(callSix, halveOr);
const w2none = callWith(callSix, /** @type {IntMaybe | null} */ (null));
const w4 = callWith(makeFour, makeMaybe);
const w4none = callWith(makeFour, /** @type {MaybeMaker | null} */ (null));
console.log(`${w2} ${w2none} ${w4} ${w4none}`);
/** @type {readonly MaybeMaker[]} */
const makers = Object.freeze([makeMaybe]);
/** @type {readonly (OnMaybeOr | null)[]} */
const ors = Object.freeze([onMaybeOr, null]);
const maker0 = listedGet(/** @type {MaybeMaker[]} */ (makers), 0);
console.log(`${callOr(maker0(2), 8)} ${makeOr(listedGet(/** @type {MaybeMaker[]} */ (makers), 0), 0, 8)} ${onOr(listedGet(/** @type {(OnMaybeOr | null)[]} */ (ors), 0), halveOr)} ${onOr(listedGet(/** @type {(OnMaybeOr | null)[]} */ (ors), 1), halveOr)}`);
/** @type {readonly (Make<number | null> | null)[]} */
const halves = Object.freeze([halveOr, null]);
/** @type {readonly (Make<number | null> | null)[]} */
const nullFirst = Object.freeze([null, halveOr]);
/** @type {Make<number | null> | null} */
const g2 = firstOf(halves);
/** @type {Make<number | null> | null} */
const g2none = firstOf(nullFirst);
console.log(`${mapOr(g2, 8)} ${mapOr(g2, 5)} ${mapOr(g2none, 8)}`);
/** @type {readonly (Make<Make<number | null> | null> | null)[]} */
const makers2 = Object.freeze([makeMapper, null]);
/** @type {Make<Make<number | null> | null>} */
const g3 = same(makeMapper);
/** @type {Make<Make<number | null> | null> | null} */
const g4 = firstOf(makers2);
/** @type {Make<Make<number | null> | null> | null} */
const g4none = firstOf(Object.freeze([null]));
console.log(`${mapOr(g3(1), 6)} ${mapOr(g3(0), 6)} ${makeMapOr(g4, 1, 2)} ${makeMapOr(g4, 0, 2)} ${makeMapOr(g4none, 1, 2)}`);
/** @type {readonly (OnOr<Make<number | null> | null> | null)[]} */
const onMappers = Object.freeze([onMapper]);
/** @type {OnOr<Make<number | null> | null> | null} */
const q5 = firstOf(onMappers);
const w2m = callWith(mapSix, halveOr);
const w2mNone = callWith(mapSix, /** @type {Make<number | null> | null} */ (null));
console.log(`${onMapOr(q5, halveOr)} ${onMapOr(q5, null)} ${w2m} ${w2mNone}`);
/** @type {(IntMaybe | null)[]} */
const bag = [];
bag.push(null);
bag.push(halveOr);
listBuilderSet(bag, 0, makeMaybe(1));
bag.push(makeMaybe(0));
const someMaker = makeMaybe;
/** @type {Map<string, MaybeMaker | null>} */
const byName = mapConstructor(/** @type {any} */ (Object.freeze([pairConstructor("m", someMaker), pairConstructor("n", null)])));
/** @type {Map<string, OnMaybeOr | null>} */
const onBuilder = new Map();
onBuilder.set("o", onMaybeOr);
onBuilder.set("p", null);
/** @type {Perch<MaybeMaker>} */
const perch = new Perch(makeMaybe);
perch.held = null;
const wasEmpty = makeOr(perch.held, 1, 4);
perch.held = makeMaybe;
/** @type {readonly (IntMaybe | null)[]} */
const bagged = listBuilderToList(bag);
console.log(`${callOr(listedGet(bag, 0), 6)} ${callOr(listedGet(bag, 1), 7)} ${callOr(listedGet(/** @type {(IntMaybe | null)[]} */ (bagged), 2), 6)} ${bag.length}`);
console.log(`${makeOr(byName.has("m") ? /** @type {MaybeMaker | null} */ (byName.get("m")) : null, 1, 2)} ${makeOr(byName.has("m") ? /** @type {MaybeMaker | null} */ (byName.get("m")) : null, 0, 2)} ${makeOr(byName.has("n") ? /** @type {MaybeMaker | null} */ (byName.get("n")) : null, 1, 2)}`);
console.log(`${onOr(onBuilder.has("o") ? /** @type {OnMaybeOr | null} */ (onBuilder.get("o")) : null, halveOr)} ${onOr(onBuilder.has("o") ? /** @type {OnMaybeOr | null} */ (onBuilder.get("o")) : null, null)} ${onOr(onBuilder.has("p") ? /** @type {OnMaybeOr | null} */ (onBuilder.get("p")) : null, halveOr)} ${wasEmpty} ${makeOr(perch.held, 1, 8)}`);
/** @type {(Make<number | null> | null)[]} */
const mbag = [];
mbag.push(null);
mbag.push(halveOr);
listBuilderSet(mbag, 0, makeMapper(1));
/** @type {Map<string, Make<number | null> | null>} */
const byKey = mapConstructor(/** @type {any} */ (Object.freeze([pairConstructor("h", makeMapper(1)), pairConstructor("n", null)])));
console.log(`${mapOr(listedGet(mbag, 0), 6)} ${mapOr(listedGet(mbag, 1), 7)} ${mbag.length} ${mapOr(byKey.has("h") ? /** @type {Make<number | null> | null} */ (byKey.get("h")) : null, 4)} ${mapOr(byKey.has("n") ? /** @type {Make<number | null> | null} */ (byKey.get("n")) : null, 4)}`);
const noString = /** @type {string | null} */ (null);
/** @type {Cell<string>} */
const stored = new Cell(/** @type {string | null} */ (null));
const wasHeld = stored.held;
stored.held = "c";
console.log(`${eitherOr(noString, "b") ?? "null"} ${eitherOr("a", "b") ?? "null"} ${eitherOr(noString, noString) ?? "null"} ${wasHeld ?? "null"} ${heldNow(stored) ?? "null"}`);
/** @type {readonly number[]} */
const some = Object.freeze([3, 1, 2]);
console.log(`${firstIsNull(some)} ${anyNull(some)} ${countNulls(some)} ${madeNull(() => 1)}`);
