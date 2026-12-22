import {
  adaptAwaiter,
  empty,
  float64Near,
  listBuilderAdd,
  listBuilderAddAll,
  listBuilderSplice,
  listBuilderToList,
  listedFilter,
  listedGet,
  listedJoin,
  listedMap,
  listedReduceFrom,
  mapConstructor,
  pairConstructor,
  panic,
  stringCountBetween,
  stringNext,
  stringToInt32,
  stringToInt64,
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
  return `${true} ${false}`;
}

/**
 * @template {Named} U
 * @param {U} u
 * @param {U} fallback
 * @returns {string}
 */
function nameOr(u, fallback) {
  return u.name;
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
  /** @type {string} */
  let t$0;
  {
    const subject = u.name;
    t$0 = subject == null ? fallback : subject;
  }
  return t$0;
}

/**
 * @template {Named} U
 * @param {U} u
 * @returns {string}
 */
function branched(u) {
  let s = u.name;
  {
    s = `${s}.`;
  }
  {
    s = `${s}!`;
  }
  while (true) {
    return `${s}~`;
  }
}

/**
 * @template U
 * @param {U} u
 * @param {U} o
 * @returns {string}
 */
function checked(u, o) {
  return `${true} ${false} ${false}`;
}

/**
 * @template {Named} U
 * @param {U} u
 * @returns {string}
 */
function heldName(u) {
  const name = u.name;
  const empty_ = name == null ? null : !name;
  return `${name != null} ${empty_ == null || empty_} ${u.name}`;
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
 * @param {string} s
 * @returns {string}
 */
function guarded(s) {
  if (s == null) {
    return "was null";
  } else {
    return s;
  }
}

/**
 * @param {number} i
 * @param {number} j
 * @returns {number}
 */
function sumOr(i, j) {
  {
    if (i == null) {
      return j;
    } else {
      return i;
    }
  }
}

/** @returns {number} */
function counted() {
  console.log("counted");
  return 1;
}

/** @returns {boolean} */
function isCounted() {
  return counted() != null;
}

/** @returns {boolean} */
function yes() {
  console.log("yes");
  return true;
}

/** @returns {boolean} */
function no() {
  console.log("no");
  return false;
}

/** @returns {boolean} */
function orCounted() {
  if (yes()) {
    return true;
  } else {
    return counted() != null;
  }
}

/** @returns {boolean} */
function andCounted() {
  if (no()) {
    return counted() == null;
  } else {
    return false;
  }
}

/**
 * @param {number} n
 * @returns {number}
 */
function countedPast(n) {
  let i = 0;
  while (counted() != null) {
    i = (i + 1) | 0;
    if (i > n) {
      return Math.imul(i, 2);
    }
  }
  console.log("past");
  return -1;
}

/**
 * @param {string} s
 * @param {number} si
 * @returns {string}
 */
function indexed(s, si) {
  const sio = si;
  return `${si == null} ${sio != null} ${stringCountBetween(s, si, s.length)}`;
}

/**
 * @param {Named} n
 * @param {number} i
 * @param {bigint} l
 * @param {number} f
 * @param {boolean} b
 * @returns {string}
 */
function reads(n, i, l, f, b) {
  return `${n.name == null} ${false} ${true} ${false} ${i != null} ${l == null} ${f != null} ${b == null}`;
}

/**
 * @param {number} i
 * @param {number} f
 * @returns {number}
 */
function looped(i, f) {
  let n = 0;
  if (i == null) {
    n = 1;
  } else {
    n = (n + 2) | 0;
  }
  if (f == null) {
    n = 30;
  }
  if (counted() == null) {
    n = 10;
  }
  while (i == null) {
    n = (n + 1) | 0;
  }
  while (counted() == null) {
    n = (n + 1) | 0;
  }
  while (i != null && i == null) {
    n = (n + 1) | 0;
  }
  if (i == null || i == null) {
    n = 20;
  }
  return n;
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
 * @template {Titled & Sized} A
 * @template {A} B
 * @param {B} b
 * @returns {string}
 */
function throughA(b) {
  return `${b.title()} ${b.size()}`;
}

/**
 * @template {Titled} W
 * @template {Sized & W} V
 * @param {V | null} v
 * @returns {string}
 */
function after(v) {
  if (v != null) {
    return `${v.size()} ${v.title()}`;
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
 * @param {() => Generator<T>} make
 * @returns {Generator<T>}
 */
function generated(make) {
  return make();
}

/** @returns {Generator<string | null>} */
function maybeWords() {
  /**
   * @param {(p: Promise<unknown>) => void} doAwait
   * @returns {Generator<any>}
   */
  function* fn(doAwait) {
    /** @type {readonly (string | null)[]} */
    const words = Object.freeze([null, "a"]);
    {
      let i = 0;
      while (i < words.length) {
        yield listedGet(/** @type {(string | null)[]} */ (words), i);
        i = (i + 1) | 0;
      }
    }
  }
  return generated(adaptAwaiter(fn));
}

/**
 * @param {IteratorResult<string | null, void>} r
 * @returns {string}
 */
function stepped(r) {
  if (!r.done) {
    {
      const subject = /** @type {IteratorYieldResult<string | null>} */ (/** @type {unknown} */ (r)).value;
      if (subject == null) {
        return "null";
      } else {
        return subject;
      }
    }
  } else {
    return "done";
  }
}

/**
 * @template {Named} U
 * @param {U} u
 * @param {string} what
 * @returns {U}
 */
function loud(u, what) {
  console.log(what);
  return u;
}

/**
 * @template {Named} U
 * @param {U} u
 * @returns {string}
 */
function folded(u) {
  /** @type {boolean} */
  let t$1;
  {
    loud(u, "subject");
    t$1 = true;
  }
  const a = t$1;
  const b = u.name;
  /** @type {string} */
  let t$2;
  {
    /** @type {string} */
    let t$3;
    {
      const subject2 = loud(u, "chain");
      t$3 = subject2.name;
    }
    const subject = t$3;
    t$2 = subject == null ? loud(u, "never").name : subject;
  }
  const c = t$2;
  return `${a} ${b} ${c}`;
}

/**
 * @template {Named} U
 * @param {U} u
 * @param {boolean} b
 * @returns {string}
 */
function shownLoud(u, b) {
  /** @type {string} */
  let t$4;
  {
    /** @type {string} */
    let t$5;
    {
      const subject2 = loud(u, "shown");
      t$5 = subject2.name;
    }
    const subject = t$5;
    t$4 = subject == null ? "none" : subject;
  }
  return `${b} ${t$4}`;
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
 * @template U
 * @param {U} x
 * @param {U | null} [y]
 * @returns {U}
 */
function maybeWith(x, y) {
  y ??= null;
  {
    if (y == null) {
      return x;
    } else {
      return y;
    }
  }
}

/**
 * @template U
 * @param {U} x
 * @param {U | null} [y]
 * @returns {U}
 */
function ignoring(x, y) {
  y ??= null;
  return x;
}

/**
 * @param {number} n
 * @returns {number | null}
 */
function maybeInt(n) {
  if (n > 0) {
    return n;
  } else {
    return null;
  }
}

/**
 * @param {number | null} i
 * @param {string} what
 * @returns {number | null}
 */
function logged(i, what) {
  console.log(what);
  return i;
}

/**
 * @param {number} n
 * @returns {string}
 */
function radixed(n) {
  /** @type {string} */
  let t$6;
  {
    const int32 = maybeInt(n);
    t$6 = int32 == null ? (5).toString() : (5).toString(int32);
  }
  return t$6;
}

/**
 * @param {number} n
 * @returns {readonly number[] | null}
 */
function maybeList(n) {
  if (n > 0) {
    return Object.freeze([8]);
  } else {
    return null;
  }
}

/**
 * @param {number} n
 * @returns {string}
 */
function added(n) {
  /** @type {number[]} */
  const b = [];
  b.push(1);
  b.push(2);
  listBuilderAdd(b, 9, maybeInt(n));
  listBuilderAdd(b, logged(7, "value") ?? 0, logged(null, "at"));
  listBuilderSplice(b, 1, 0, /** @type {readonly number[] | null} */ (/** @type {unknown} */ (maybeList(n))));
  return listedJoin(/** @type {number[]} */ (listBuilderToList(b)), ",", (i) => i.toString());
}

/**
 * @param {number} at
 * @param {number} count
 * @param {number} adding
 * @returns {string}
 */
function spliced(at, count, adding) {
  /** @type {number[]} */
  const b = [];
  b.push(1);
  b.push(2);
  b.push(3);
  /** @type {readonly number[]} */
  const removed = listBuilderSplice(b, maybeInt(at), maybeInt(count), /** @type {readonly number[] | null} */ (/** @type {unknown} */ (maybeList(adding))));
  const joined = listedJoin(/** @type {number[]} */ (listBuilderToList(b)), ",", (i) => i.toString());
  return `${joined}/${removed.length}`;
}

/**
 * @param {string} s
 * @param {number} n
 * @returns {number | null}
 */
function maybeStart(s, n) {
  if (n > 0) {
    return stringNext(s, 0);
  } else {
    return null;
  }
}

/**
 * @param {number} n
 * @returns {number | null}
 */
function maybeTolerance(n) {
  if (n > 0) {
    return 0.1;
  } else {
    return null;
  }
}

/**
 * @param {number} n
 * @returns {string | null}
 */
function maybeName(n) {
  if (n > 0) {
    return "flat";
  } else {
    return null;
  }
}

/**
 * @param {number} n
 * @returns {string}
 */
function others(n) {
  const name = maybeName(n);
  console.log(`named ${name == null ? "none" : name}`);
  /** @type {number[]} */
  const b = [];
  b.push(1);
  listBuilderAddAll(b, /** @type {number[]} */ (Object.freeze([5, 6])), maybeInt(n));
  const big = BigInt(255);
  /** @type {string} */
  let t$7;
  {
    const int32 = maybeInt(Math.imul(n, 16));
    t$7 = int32 == null ? big.toString() : big.toString(int32);
  }
  const r64 = t$7;
  /** @type {number} */
  let p32;
  try {
    p32 = stringToInt32("11", maybeInt(Math.imul(n, 2)));
  } catch {
    p32 = -1;
  }
  /** @type {bigint} */
  let p64;
  try {
    p64 = stringToInt64("11", maybeInt(Math.imul(n, 2)));
  } catch {
    p64 = big;
  }
  const s = "abab";
  /** @type {number} */
  let t$8;
  {
    const stringIndex = maybeStart(s, n);
    t$8 = stringIndex == null ? s.indexOf("a") : s.indexOf("a", stringIndex);
  }
  const found = t$8;
  const at = found >= 0 ? stringCountBetween(s, 0, /** @type {number} */ (/** @type {unknown} */ (found))) : -1;
  const near = float64Near(1.0, 1.05, maybeTolerance(n), maybeTolerance((n - 1) | 0));
  return `${listedJoin(/** @type {number[]} */ (listBuilderToList(b)), ",", (i) => i.toString())} ${r64} ${p32} ${p64.toString()} ${at} ${near}`;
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

/**
 * @template V
 * @param {Map<string, V | null>} m
 * @param {string} k
 * @param {V | null} fallback
 * @returns {V | null}
 */
function lookup(m, k, fallback) {
  return m.has(k) ? /** @type {V | null} */ (m.get(k)) : fallback;
}

/**
 * @template V
 * @param {Pick<V>} p
 * @param {V | null} a
 * @param {V | null} b
 * @returns {V | null}
 */
function picked(p, a, b) {
  return p(a, b);
}

/**
 * @template {Named} W
 * @param {Holder<W | null>} h
 * @returns {string}
 */
function nameHeld(h) {
  {
    /** @type {string | null} */
    let t$9;
    {
      const subject2 = h.get();
      t$9 = subject2 == null ? null : subject2.name;
    }
    const subject = t$9;
    if (subject == null) {
      return "none";
    } else {
      return subject;
    }
  }
}

/**
 * @template {Named} V
 * @param {Source<V>} s
 * @returns {string}
 */
function sourceName(s) {
  {
    /** @type {string | null} */
    let t$10;
    {
      const subject2 = s.get();
      t$10 = subject2 == null ? null : subject2.name;
    }
    const subject = t$10;
    if (subject == null) {
      return "none";
    } else {
      return subject;
    }
  }
}

/**
 * @template U
 * @template {U} W
 * @param {W | null} w
 * @returns {U | null}
 */
function upFormal(w) {
  return /** @type {U | null} */ (/** @type {unknown} */ (w));
}

/**
 * @template V
 * @template {V} W
 * @param {W | null} w
 * @returns {V | null}
 */
function upNullableFormal(w) {
  return /** @type {V | null} */ (/** @type {unknown} */ (w));
}

/**
 * @template {Titled} W
 * @template {W} U
 * @param {U | null} u
 * @returns {Titled | null}
 */
function upTitled(u) {
  return /** @type {Titled | null} */ (/** @type {unknown} */ (u));
}

/** @param {Slot<number | null>} s */
function setSeven(s) {
  s.value = 7;
}

/**
 * @template U
 * @param {(arg0: U) => U | null} f
 * @returns {(arg0: U) => U | null}
 */
function same(f) {
  return f;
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

/** @template U */
export class Keep extends type() {
  /** @type {U} */
  #u;

  /** @param {U} u */
  constructor(u) {
    super();
    this.#u = u;
  }

  /** @returns {U} */
  get u() {
    return this.#u;
  }

  /** @returns {boolean} */
  has() {
    return true;
  }

  /**
   * @param {U} o
   * @returns {U}
   */
  or(o) {
    {
      return this.#u;
    }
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

/**
 * @template V
 * @callback Pick
 * @param {V | null} a
 * @param {V | null} b
 * @returns {V | null}
 */

/** @template T */
class Holder extends type() {
  /** @type {() => T} */
  get = /** @type {any} */ (undefined);
}

/** @template {Named} W */
class C5 extends type(Holder) {
  /** @type {W | null} */
  #w;

  /** @param {W | null} w */
  constructor(w) {
    super();
    this.#w = w;
  }

  /** @returns {W | null} */
  get w() {
    return this.#w;
  }

  /** @returns {W | null} */
  get() {
    return this.#w;
  }
}

/** @template {Named} V */
export class Source extends type() {
  /** @type {() => V | null} */
  get = /** @type {any} */ (undefined);

  /**
   * @param {V | null} v
   * @returns {string}
   */
  put(v) {
    if (v != null) {
      return v.name;
    } else {
      return "none";
    }
  }
}

export class Fixed extends type(Source) {
  /** @type {Named | null} */
  #held;

  /** @param {Named | null} held */
  constructor(held) {
    super();
    this.#held = held;
  }

  /** @returns {Named | null} */
  get() {
    return this.#held;
  }
}

/** @template {Named} W */
export class Passing extends type(Source) {
  /** @type {W | null} */
  #held;

  /** @param {W | null} held */
  constructor(held) {
    super();
    this.#held = held;
  }

  /** @returns {W | null} */
  get() {
    return this.#held;
  }
}

class Picker extends type() {
  /**
   * @template V
   * @param {V | null} a
   * @param {V | null} b
   * @returns {V | null}
   */
  pick(a, b) {
    if (a != null) {
      return a;
    } else {
      return b;
    }
  }
}

/** @template T */
class Slot extends type() {
  /** @type {T} */
  value = /** @type {any} */ (undefined);
}

class IntSlot extends type(Slot) {
  /** @type {number | null} */
  #v;

  /** @param {number | null} v */
  constructor(v) {
    super();
    this.#v = v;
  }

  /** @returns {number | null} */
  get value() {
    return this.#v;
  }

  /** @param {number | null} x */
  set value(x) {
    this.#v = x;
  }
}

console.log(`${firstOrNull(Object.freeze([])) ?? "null"} ${firstOrNull(Object.freeze(["foo"])) ?? "null"}`);
/** @type {readonly Named[]} */
const noNameds = Object.freeze([]);
const oneNamed = firstOrNull(Object.freeze([new Named("n")]));
/** @type {string | null} */
let t$11;
{
  const subject2 = firstOrNull(noNameds);
  t$11 = subject2 == null ? null : subject2.name;
}
console.log(`${t$11 ?? "none"} ${(oneNamed == null ? null : oneNamed.name) ?? "none"} ${firstOrNull(Object.freeze([3])) ?? -1}`);
console.log(`${notNull(new Named("n"))} ${nameOr(new Named("o"), new Named("p"))} ${nameOf(new Named("q")) ?? "none"} ${nameOrElse(new Named("r"), "s")}`);
console.log(branched(new Named("b")));
console.log(`${new Keep(1).has()} ${new Keep(1).or(2)} ${checked(1, 2)} ${checked(true, false)} ${checked(1.5, 2.5)}`);
console.log(`${heldName(new Named("t"))} ${keptName(new Named("v"), "v")} ${keptName(new Named("w"), "x")}`);
console.log(`${guarded("g")} ${sumOr(1, 2)} ${isCounted()} ${orCounted()} ${andCounted()} ${countedPast(1)}`);
console.log(`${indexed("ab", 0)} ${reads(new Named("r"), 1, 2n, 2.5, true)} ${looped(1, 1.5)}`);
console.log(`${eitherOr(/** @type {string | null} */ (null), "b") ?? "null"} ${eitherOr("a", "b") ?? "null"} ${eitherOr(/** @type {number | null} */ (null), /** @type {number | null} */ (null)) ?? -1}`);
console.log(`${isNull(/** @type {string | null} */ (null))} ${isNull("a")} ${isNull("a")}`);
console.log(`${isNull(/** @type {number | null} */ (null))} ${isNull(1)} ${isNull(1)}`);
console.log(`${isNull(/** @type {Named | null} */ (null))} ${isNull(new Named("n"))}`);
console.log(`${orElse(/** @type {string | null} */ (null), "y") ?? "null"} ${orElse("x", "y") ?? "null"} ${orElse(/** @type {number | null} */ (null), 2) ?? -1}`);
console.log(`firstNonNull: ${/** @type {string} */ (firstNonNull(Object.freeze([null, null, "foo", "bar"])))}`);
/** @type {readonly (number | null)[]} */
const maybeInts = Object.freeze([null, 4]);
console.log(`${(/** @type {number} */ (firstNonNull(maybeInts)) + 1) | 0} ${/** @type {Named} */ (firstNonNull(Object.freeze([new Named("m")]))).name}`);
console.log(`${describe(new Crate())} ${describe(/** @type {Crate | null} */ (null))} ${describeBoth(new Crate())}`);
console.log(`${throughA(new Crate())} ${after(new Crate())} ${after(/** @type {Crate | null} */ (null))}`);
console.log(`${label(new Tin())} ${labelVia(new Tin())} ${maybeLabel(/** @type {Tin | null} */ (null))} ${maybeLabel(new Tin())}`);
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
/** @type {Generator<string | null>} */
const steps = maybeWords();
const step1 = stepped(steps.next());
const step2 = stepped(steps.next());
const step3 = stepped(steps.next());
console.log(`${step1} ${step2} ${step3}`);
console.log(folded(new Named("n")));
console.log(shownLoud(new Named("s"), true));
/** @type {readonly (string | null)[]} */
const maybes = listOf2(/** @type {string | null} */ (null), "a");
console.log(`${maybes.length} ${lastOf(maybes) ?? "null"} ${lastOf(listOf2(1, /** @type {number | null} */ (null))) ?? -1} ${lastOf(listOf2(2, 3))}`);
/** @type {readonly {}[]} */
const empties = listOf2(empty(), empty());
const maybeEmpty = eitherOr(/** @type {{} | null} */ (null), empty());
console.log(`${empties.length} ${maybeEmpty != null} ${firstOrNull(Object.freeze([])) == null} ${isNull(empty())}`);
/** @type {readonly (string | null)[]} */
const firsts = listOf2(firstOrNull(Object.freeze(["p"])), firstOrNull(Object.freeze([])));
console.log(`${firsts.length} ${relay(listedGet(/** @type {(string | null)[]} */ (firsts), 0)) ?? "null"} ${relay(listedGet(/** @type {(string | null)[]} */ (firsts), 1)) ?? "null"} ${listedGet(/** @type {(string | null)[]} */ (firsts), 1) == null}`);
console.log(eitherOr(firstOrNull(Object.freeze([])), firstOrNull(Object.freeze(["q"]))) ?? "null");
/** @type {Box<string | null>} */
const boxed = new Box(/** @type {string | null} */ (null));
/** @type {Box<string | null>} */
const innerBox = new Box(firstOrNull(Object.freeze(["r"])));
/** @type {Box<Box<string | null>>} */
const boxedBox = new Box(innerBox);
console.log(`${boxed.get() ?? "null"} ${boxedBox.get().get() ?? "null"}`);
const noString = /** @type {string | null} */ (null);
console.log(`${withDefault("a", noString) ?? "null"} ${withDefault("a", "b") ?? "null"} ${withDefault("a") ?? "null"}`);
console.log(`${withDefault(1, /** @type {number | null} */ (null)) ?? -1} ${withDefault("c") ?? "null"}`);
/** @type {readonly string[]} */
const dd = pairWith("d");
/** @type {readonly string[]} */
const de = pairWith("d", "e");
/** @type {readonly string[]} */
const df = pairWith("f", /** @type {string | null} */ (null));
/** @type {readonly string[]} */
const dg = pairWith("f", noString);
console.log(`${listedGet(/** @type {string[]} */ (dd), 0)}${listedGet(/** @type {string[]} */ (dd), 1)} ${listedGet(/** @type {string[]} */ (de), 0)}${listedGet(/** @type {string[]} */ (de), 1)} ${listedGet(/** @type {string[]} */ (df), 0)}${listedGet(/** @type {string[]} */ (df), 1)} ${listedGet(/** @type {string[]} */ (dg), 0)}${listedGet(/** @type {string[]} */ (dg), 1)} ${withDefault("v", noString) ?? "null"}`);
console.log(`${maybeWith("g")} ${maybeWith("g", "h")} ${maybeWith(1, /** @type {number | null} */ (null))} ${ignoring("i")} ${ignoring(2, 3)}`);
/** @type {string} */
let t$12;
{
  const int32 = logged(5, "receiver") ?? 0;
  const value = logged(null, "radix");
  t$12 = value == null ? int32.toString() : int32.toString(value);
}
console.log(`${radixed(0)} ${radixed(2)} ${t$12}`);
console.log(`${added(0)} ${added(1)}`);
console.log(`${spliced(1, -1, 1)} ${spliced(-1, 1, 1)} ${spliced(1, 1, -1)} ${spliced(2, 0, 1)}`);
console.log(`${others(0)} ${others(1)}`);
/** @type {readonly Cell<number>[]} */
const cells = Object.freeze([new Cell(/** @type {number | null} */ (null)), new Cell(1)]);
listedGet(/** @type {Cell<number>[]} */ (cells), 0).held = null;
const old = listedGet(/** @type {Cell<number>[]} */ (cells), 1).swap(null);
/** @type {readonly (number | null)[]} */
const heldNow = listedMap(/** @type {Cell<number>[]} */ (cells), (c) => c.held);
console.log(`${old == null ? -1 : old} ${listedGet(/** @type {Cell<number>[]} */ (cells), 1).held ?? -1} ${heldNow.length} ${eitherInt(null, 3) ?? -1} ${lastOf(listOf2(2, /** @type {number | null} */ (null))) ?? -1}`);
/** @type {Map<string, string | null>} */
const byKey = mapConstructor(/** @type {any} */ (Object.freeze([pairConstructor("a", null), pairConstructor("b", "x")])));
const fromA = lookup(byKey, "a", "f");
const fromB = lookup(byKey, "b", /** @type {string | null} */ (null));
const fromC = lookup(byKey, "c", "f");

/**
 * @param {string | null} a
 * @param {string | null} b
 * @returns {string | null}
 */
function fn5(a, b) {
  {
    if (a == null) {
      return b;
    } else {
      return a;
    }
  }
}

/** @type {Pick<string>} */
const firstOf = fn5;
const picked1 = picked(firstOf, /** @type {string | null} */ (null), "y");
const picked2 = picked(firstOf, "z", /** @type {string | null} */ (null));
const picked3 = picked(firstOf, /** @type {string | null} */ (null), /** @type {string | null} */ (null));
console.log(`${fromA ?? "null"} ${fromB ?? "null"} ${fromC ?? "null"} ${picked1 ?? "null"} ${picked2 ?? "null"} ${picked3 ?? "null"}`);
console.log(`${nameHeld(new C5(/** @type {Named | null} */ (null)))} ${nameHeld(new C5(new Named("w")))} ${nameHeld(new C5(new Named("v")))}`);
/** @type {Source<Named>} */
const fixedNone = /** @type {Source<Named>} */ (/** @type {unknown} */ (new Fixed(null)));
/** @type {Source<Named>} */
const fixedA = /** @type {Source<Named>} */ (/** @type {unknown} */ (new Fixed(new Named("a"))));
console.log(`${sourceName(fixedNone)} ${sourceName(fixedA)} ${fixedNone.put(null)} ${fixedA.put(new Named("b"))}`);
const picker = new Picker();
console.log(`${sourceName(/** @type {Source<Named>} */ (/** @type {unknown} */ (new Passing(/** @type {Named | null} */ (null)))))} ${sourceName(/** @type {Source<Named>} */ (/** @type {unknown} */ (new Passing(new Named("c")))))} ${picker.pick(null, 1) ?? -1} ${picker.pick("d", "e") ?? "null"}`);
const noTitled = upTitled(/** @type {Crate | null} */ (null));
const titled = upTitled(new Crate());
console.log(`${upFormal(/** @type {number | null} */ (null)) ?? -1} ${upFormal(2) ?? -1} ${upNullableFormal(/** @type {number | null} */ (null)) ?? -1} ${upNullableFormal(3) ?? -1} ${noTitled == null} ${(titled == null ? null : titled.title()) ?? "-"}`);
/** @type {Slot<number | null>} */
const slot = new IntSlot(1);
const nextInt = slot.value == null ? 1 : null;
slot.value = nextInt;
const slotted = slot.value ?? -1;
setSeven(slot);

/**
 * @param {string} s
 * @returns {string | null}
 */
function fn6(s) {
  if (!s) {
    return null;
  } else {
    return `${s}!`;
  }
}

/** @type {(arg0: string) => string | null} */
let shout = fn6;
{
  let i = 0;
  while (i < 200000) {
    shout = same(shout);
    i = (i + 1) | 0;
  }
}
console.log(`${slotted} ${slot.value ?? -1} ${shout("a") ?? "null"} ${shout("") ?? "null"}`);
/** @type {readonly (string | null)[]} */
const nothing = Object.freeze([null]);
console.log("before");
console.log(/** @type {string} */ (firstNonNull(nothing)));
console.log("after");
