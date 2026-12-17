import {
  listBuilderToList,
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
console.log(`${top} ${below}`);
